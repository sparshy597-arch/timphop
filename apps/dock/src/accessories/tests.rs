use super::*;
use std::time::{Duration, Instant};
use windows::{
    Win32::{
        Foundation::WAIT_OBJECT_0,
        System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject},
    },
    core::Owned,
};

fn ready_monitor() -> Result<(Monitor, Owned<HANDLE>)> {
    // Explicitly provided executable: never launch a full dock in unit tests.
    let path = PathBuf::from(
        env::var_os("MUELLE_ACCESSORY_TEST_EXE")
            .context("Build muelle and set MUELLE_ACCESSORY_TEST_EXE to its absolute path")?,
    );
    ensure!(
        path.is_absolute() && path.is_file(),
        "test executable missing"
    );
    let monitor = Monitor::start(0, 0, path, true)?;
    let started = Instant::now();
    while monitor.snapshot().state == State::Loading && started.elapsed() < Duration::from_secs(7) {
        thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(monitor.snapshot().state, State::Ready);
    let child = monitor
        .shared
        .child
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let pid = child.as_ref().context("reader exited before test")?.id();
    // SAFETY: Own synchronization-only handle, valid even after reader cleanup.
    let process = unsafe { Owned::new(OpenProcess(PROCESS_SYNCHRONIZE, false, pid)?) };
    drop(child);
    Ok((monitor, process))
