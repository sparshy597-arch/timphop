//! Synthetic Desktop directories only; never inspect an installed app/account.
use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};

const ACCOUNT: &str = "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa";
const OTHER: &str = "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb";
const ORG: &str = "cccccccc-cccc-cccc-cccc-cccccccccccc";
const OTHER_ORG: &str = "dddddddd-dddd-dddd-dddd-dddddddddddd";

struct Fixture {
    base: PathBuf,
    root: PathBuf,
    now: SystemTime,
}
impl Fixture {
    fn new() -> anyhow::Result<Self> {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let base = std::env::temp_dir().join(format!(
            "muelle-desktop-quota-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(base.join("home/.claude"))?;
        let mut fixture = Self {
            root: base.join(