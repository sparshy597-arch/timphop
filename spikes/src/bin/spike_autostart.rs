//! Registers Timphop's logon task through the Task Scheduler API (what
//! `autostart::set` now does) for the given timphop.exe, and reports.
//! `spike_autostart <path to timphop.exe>` or `spike_autostart off`.

fn main() -> anyhow::Result<()> {
    let arg = std::env::args()
        .nth(1)
        .ok_or_else(|| anyhow::anyhow!("usage: spike_autostart <timphop.exe path | off>"))?;
    let target = (arg != "off").then_some(arg.as_str());
    match timphop_shell::autostart::set(target) {
        Ok(()) => println!("ok; is_enabled = {}", timphop_shell::autostart::is_enabled()),
        Err(error) => return Err(error.into()),
    }
    Ok(())
}
