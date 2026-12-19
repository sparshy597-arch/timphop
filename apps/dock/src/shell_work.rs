//! Slow shell actions run in disposable processes. File operations already
//! started can finish even if the dock exits; no shell extension runs on its UI.

use std::{
    env,
    io::{Read, Write},
    os::windows::{io::AsRawHandle, process::CommandExt},
    path::Path,
    process::{Command, Stdio},
    sync::{
        Arc, Mutex, OnceLock,
        mpsc::{SyncSender, sync_channel},
    },
    thread,
};

use anyhow::{Context, Result, bail};
use timphop_shell::{
    files, jumplist, launcher,
    pins::{self, unpin_from_taskbar},
    recycle_bin, tracker,
};
use serde::{Deserialize, Serialize};
use windows::Win32::{
    Foundation::{HANDLE, HWND, WAIT_TIMEOUT},
    System::{
        Com::{COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoUninitialize},
        Diagnostics::Debug::{SEM_FAILCRITICALERRORS, SEM_NOOPENFILEERRORBOX, SetErrorMode},
        Threading::WaitForSingleObject,
    },
    UI::WindowsAndMessaging::AllowSetForegroundWindow,
};

pub const FLAG: &str = "--shell-worker";

/// Where Settings opens: one of its pages, never a free-form argument.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SettingsPage {
    /// Wherever it was, or its first page.
    #[default]
    Any,
    /// The weather options of the Dock page.
    Weather,
    /// The Island page.
    Island,
}
const MAX_REQUEST_BYTES: u64 = 4 * 1024 * 1024;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    /// A fixed Settings destination; no frontend-supplied command or arguments.
    Settings {
        page: SettingsPage,
        point: (i32, i32),
    },
    Open {
        id: String,
    },
    OpenAsAdmin {
        id: String,
    },
    Reveal {
        path: String,
    },
    OpenWith {
        app: String,
        files: Vec<String>,
    },
    Recycle {
        files: Vec<String>,
    },
    Transfer {
        folder: String,
        files: Vec<String>,
        copy: bool,
    },
    EmptyBin,
    Unpin {
        id: String,
    },
    /// A jump list entry of the dock item `program` (see `jumplist::open`).
    OpenJump {
        target: jumplist::Target,
        program: String,
    },
}

impl Action {
    fn launch_timeout_ms(&self) -> Option<u32> {
        match self {
            Self::Open { .. }
            | Self::Settings { .. }
            | Self::OpenWith { .. }
            | Self::Reveal { .. }
            | Self::OpenJump { .. } => Some(30_000),
            // File progress and UAC can legitimately wait for a user decision.
            _ => None,
        }
    }

    fn modifies_files(&self) -> bool {
        matches!(
            self,
            Self::Recycle { .. } | Self::Transfer { .. } | Self::EmptyBin
        )
    }

    fn run(self) -> Result<()> {
        // The helper owns the native progress/confirmation windows. Making
        // the dock their owner would disable its input during long operations.
        let owner = HWND::default();
        match self {
            Self::Settings { page, point } => {
                let settings = env::current_exe()?.with_file_name("timphop-settings.exe");
                let mut command = Command::new(settings);
                command.arg(format!("--display-point={},{}", point.0, point.1));
                match page {
                    SettingsPage::Any => {}
                    SettingsPage::Weather => {
                        command.arg("--weather");
                    }
                    SettingsPage::Island => {
                        command.args(["--section", "island"]);
                    }
                }
                let child = command.spawn()?;
                unsafe {
                    let _ = AllowSetForegroundWindow(child.id());
                }
            }
            // Through its shortcut when it has one with arguments (issue #8).
            Self::Open { id } => {
                launcher::open(&timphop_shell::pins::launch_target(&id).unwrap_or(id))?
            }
            Self::OpenAsAdmin { id } => {
                launcher::open_as_admin(&timphop_shell::pins::launch_target(&id).unwrap_or(id))?;
            }
            Self::Reveal { path } => launcher::reveal(&path)?,
            Self::OpenWith { app, files } => launcher::open_with(&app, &files)?,
            Self::Recycle { files: paths } => {
                files::recycle(owner, &paths)?;
            }
            Self::Transfer {
                folder,
                files: paths,
                copy,
            } => {
                files::transfer(owner, &paths, &folder, copy)?;
            }
            Self::EmptyBin => recycle_bin::empty(owner),
            Self::Unpin { id } => {
                let _ = unpin_from_taskbar(&id);
            }
            Self::OpenJump { target, program } => {
                // A pinned shortcut stands for the program it opens.
                let program = if tracker::is_shortcut(&program) {
                    pins::link_target(Path::new(&program))
                } else {
                    Some(program)
                };
                jumplist::open(&target, program.as_deref())?;
            }
        }
        Ok(())
    }
}

/// Fixed worker count and bounded queue; sending never waits for a shell job.
struct Queue<T> {
    sender: SyncSender<T>,
}

impl<T: Send + 'static> Queue<T> {
    fn new(
        workers: usize,
        capacity: usize,
        run: impl Fn(T) + Send + Sync + 'static,
    ) -> Result<Self> {
        let (sender, receiver) = sync_channel::<T>(capacity);
        let receiver = Arc::new(Mutex::new(receiver));
        let run = Arc::new(run);
        for index in 0..workers {
            let receiver = Arc::clone(&receiver);
            let run = Arc::clone(&run);
            thread::Builder::new()
                .name(format!("muelle-shell-{index}"))
                .spawn(move || {
                    loop {
                        let job = {
                            let Ok(receiver) = receiver.lock() else { break };
                            receiver.recv()
                        };
                        let Ok(job) = job else { break };
                        // No shell call or process wait holds the queue lock.
                        run(job);
                    }
                })?;
        }
        Ok(Self { sender })
    }

    fn submit(&self, job: T) -> Result<()> {
        self.sender
            .try_send(job)
            .map_err(|_| anyhow::anyhow!("la cola del shell está llena o no está disponible"))
    }
}

struct Workers {
    launches: Queue<Action>,
    files: Queue<Action>,
}

impl Workers {
    fn new() -> Result<Self> {
        let execute = |action| {
            if let Err(error) = start_helper(action) {
                eprintln!("muelle: operación del shell: {error:#}");
            }
        };
        Ok(Self {
            launches: Queue::new(2, 16, execute)?,
            // Preserve file-operation order and avoid competing transfers.
            files: Queue::new(1, 4, execute)?,
        })
    }
}

pub fn dispatch(action: Action) -> Result<()> {
    static WORKERS: OnceLock<Result<Workers, String>> = OnceLock::new();
    let workers = WORKERS.get_or_init(|| Workers::new().map_err(|error| error.to_string()));
    let workers = workers
        .as_ref()
        .map_err(|error| anyhow::anyhow!("{error}"))?;
    if action.modifies_files() {
        workers.files.submit(action)
    } else {
        workers.launches.submit(action)
    }
}

/// A rejected request must be visible to the user, without blocking the UI
/// or creating a new dialog for every repeated click on a full queue.
pub fn notify_not_started() {
    notify_failure(crate::strings::text().shell_operation_failed);
}

pub fn notify_end_task_failed() {
    notify_failure(crate::strings::text().end_task_failed);
}

fn notify_failure(message: &'static str) {
    use std::sync::atomic::{AtomicBool, Ordering};
    use windows::Win32::UI::WindowsAndMessaging::{MB_ICONWARNING, MB_OK, MessageBoxW};
    static SHOWING: AtomicBool = AtomicBool::new(false);
    if SHOWING.swap(true, Ordering::AcqRel) {
        return;
    }
    let shown = thread::Builder::new()
        .name("muelle-shell-notice".into())
        .spawn(move || {
            // SAFETY: Independent native dialog; it never disables the dock.
            unsafe {
                MessageBoxW(
                    None,
                    &windows::core::HSTRING::from(message),
                    windows::core::w!("Muelle"),
                    MB_OK | MB_ICONWARNING,
                );
            }
            SHOWING.store(false, Ordering::Release);
        });
    if shown.is_err() {
        SHOWING.store(false, Ordering::Release);
    }
}

fn start_helper(action: Action) -> Result<()> {
    let timeout = action.launch_timeout_ms();
    let input = serde_json::to_vec(&action)?;
    if input.len() as u64 > MAX_REQUEST_BYTES {
        bail!("la operación contiene demasiados datos");
    }
    let mut child = Command::new(env::current_exe()?)
        .arg(FLAG)
