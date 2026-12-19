//! Muelle: a macOS-style dock for Windows 11.
//!
//! Usage:
//! - `muelle`                     starts or recovers the dock
//! - `muelle --quit`              closes the running dock
//! - `muelle --restore`           restores the Windows taskbar
//! - `muelle --autostart on|off`  enables or disables startup with Windows
//! - `muelle --guard <pid>`       internal watchdog process
//! - `muelle --usage-worker`      internal one-shot quota reader
//! - `muelle --shell-worker`      internal one-shot shell action
//! - `muelle --search-worker <pid>` internal search window process

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod accessories;
mod app;
mod appearance;
mod assets;
mod bluetooth;
mod claude;
mod clock;
mod drop;
mod edge_watch;
mod flight;
mod folder_menu;
mod folder_stack_view;
mod gfx;
mod group_view;
mod guard;
mod mascot;
mod media;
mod menu;
mod menubar;
mod moments;
mod multi_window_view;
mod overlays;
mod recovery;
mod scene;
mod search_worker;
mod shell_work;
mod strings;
mod thumbnails;
use timphop_shell::tiles;
mod tray;
mod usage;
mod weather;

use std::env;

use anyhow::{Context, Result, bail};
use timphop_shell::{autostart, taskbar};
use windows::{
    Win32::{
        Foundation::{ERROR_ALREADY_EXISTS, GetLastError},
        System::{
            Diagnostics::Debug::{SEM_FAILCRITICALERRORS, SEM_NOOPENFILEERRORBOX, SetErrorMode},
            Threading::CreateMutexW,
            WinRT::{
                CreateDispatcherQueueController, DQTAT_COM_STA, DQTYPE_THREAD_CURRENT,
                DispatcherQueueOptions,
            },
        },
        UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext},
    },
    core::{Owned, w},
};

fn main() -> Result<()> {
    // Suppress system modal error dialogs (missing DLLs, missing ordinals in 3rd-party shell extensions).
    // SAFETY: Affects process-level error mode without side effects on memory or concurrency.
    unsafe {
        let _ = SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOOPENFILEERRORBOX);
    }
    leave_working_folder();
    let args: Vec<String> = env::args().skip(1).collect();
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        [] => run_dock(false),
        [claude::REMOVE_FLAG] => {
            claude::remove_settings();
            Ok(())
        }
        [claude::FLAG] => {
            claude::hook_main();
            Ok(())
        }
        [recovery::RECOVERED_FLAG] => run_dock(true),
        ["--quit"] => {
            app::request_quit();
            Ok(())
        }
        ["--restore"] => {
            app::request_quit();
            if !taskbar::give_back() {
                bail!(
                    "no se confirmó la restauración de la barra de Windows; se conserva el respaldo"
                );
            }
            Ok(())
        }
        ["--autostart", "on"] => {
            let exe = env::current_exe().context("no se pudo localizar muelle.exe")?;
            Ok(autostart::set(Some(&exe.to_string_lossy()))?)
        }
        ["--autostart", "off"] => Ok(autostart::set(None)?),
        [guard::FLAG, pid] => guard::run(pid.parse().context("pid no válido")?, false),
        [guard::FLAG, pid, recovery::RECOVERED_FLAG] => {
            guard::run(pid.parse().context("pid no válido")?, true)
        }
        [guard::LAUNCH_FLAG, pid] => {
            guard::launch_detached(pid.parse().context("pid no válido")?, false)
        }
        [guard::LAUNCH_FLAG, pid, recovery::RECOVERED_FLAG] => {
            guard::launch_detached(pid.parse().context("pid no válido")?, true)
        }
        ["--usage-worker"] => usage::worker_main(),
        [accessories::FLAG] => accessories::worker_main(None),
        [accessories::FLAG, visibility] => accessories::worker_main(Some(visibility)),
        [accessories::USB_FLAG] => accessories::usb_worker_main(),
        [shell_work::FLAG] => shell_work::worker_main(),
        [timphop_search::FLAG, dock] => {
            Ok(timphop_search::run(dock.parse().context("pid no válido")?)?)
        }
        _ => bail!("uso: muelle [--quit | --restore | --autostart on|off]"),
    }
}

fn run_dock(recovered: bool) -> Result<()> {
    // SAFETY: The static name is valid; the handle is released when the process exits.
    let _single = unsafe { Owned::new(CreateMutexW(None, false, w!("Local\\Muelle.Dock"))?) };
    // SAFETY: Reads the thread's last error immediately after the call.
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        guard::recover_existing()?;
        return Ok(());
    }

    recovery::configure(recovered);
    let startup = std::time::Instant::now();
    timphop_shell::log::line(&format!(
        "proceso iniciado, versión {}; Windows lo creó hace {} ms",
        env!("CARGO_PKG_VERSION"),
        launch_delay_ms().map_or_else(|| "?".to_owned(), |ms| ms.to_string())
    ));
    // Wait for Explorer (`Local\ShellReadyEvent`, `Progman`, `Shell_TrayWnd`)
    // before spawning the watchdog, allocating D3D/D2D/Compositor resources or
    // touching the taskbar. Uses 0% CPU during logon and returns immediately on
    // warm launches (issue #189).
    let (shell_state, shell_wait) = timphop_shell::system::wait_for_shell_ready();
    match shell_state {
        timphop_shell::system::ShellWaitOutcome::ShuttingDown => {
            timphop_shell::log::line("sesión cerrándose durante la espera al shell; salida limpia");
            timphop_shell::log::flush();
            return Ok(());
        }
