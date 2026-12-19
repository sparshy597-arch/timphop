//! Deduplicates transient launcher/splash stubs (issue #178) and filters
//! installers, uninstallers, and updaters out of Recent Apps (issue #203).
//!
//! Some Windows apps start a short-lived splash or bootstrapper executable
//! (for example 3uTools' splash stub or Squirrel's `Update.exe`) that closes
//! as soon as the main binary opens inside the same install directory. Without
//! reconciliation, the temporary binary lands in Recent Apps alongside the live
//! main app, showing two identical icons in the Dock.
//!
//! Likewise, one-shot installers, uninstallers, and updaters should appear in
//! the Dock while they are running, then vanish immediately on exit without
//! landing in Recent Apps or evicting the user's real recent apps.

use std::{
    collections::HashMap,
    path::Path,
    sync::OnceLock,
    time::{Duration, Instant},
};

use timphop_core::roster::Roster;
use timphop_shell::tracker::{is_program, is_shortcut};

/// Maximum lifetime of an unpinned process to still count as a transient
/// splash/launcher stub when it hands off to another binary in the same app.
const STUB_MAX_LIFETIME: Duration = Duration::from_secs(15);

/// How long after a transient stub closes a newly opened binary in the same
/// install directory can still evict it (covers UAC prompt pauses).
const HANDOFF_WINDOW: Duration = Duration::from_secs(20);

/// Maximum directory hops above each binary's folder when looking for a shared
/// app install root (covers sibling `launcher/` + `bin/` and Squirrel `app-x/`).
const MAX_ANCESTOR_DEPTH: usize = 2;

const MAX_TRANSIENT_RECORDS: usize = 8;

/// Lightweight in-memory tracker for unpinned `.exe` lifetimes and recent
/// transient closures. Runs only on `App::sync` / `App::assets_ready`; 0% idle
/// CPU, no syscalls and no disk I/O.
#[derive(Debug, Default)]
pub(super) struct RecentDedup {
    opened_at: HashMap<String, Instant>,
    transient_closed: Vec<(String, Instant)>,
}

impl RecentDedup {
    /// Updates running `.exe` open timestamps and records short-lived closures.
    pub(super) fn observe<'a>(&mut self, running: impl IntoIterator<Item = &'a str>, now: Instant) {
        let mut current: Vec<&'a str> = Vec::new();
        for id in running {
            if is_program(id) && !current.contains(&id) {
                current.push(id);
            }
        }
        let mut closed = Vec::new();
        self.opened_at.retain(|id, &mut opened| {
            if current.contains(&id.as_str()) {
                return true;
            }
            if now.saturating_duration_since(opened) <= STUB_MAX_LIFETIME {
                closed.push(id.clone());
            }
            false
        });
        for id in current {
            if !self.opened_at.contains_key(id) {
                self.opened_at.insert(id.to_owned(), now);
            }
        }
        self.transient_closed.retain(|(id, closed_at)| {
            now.saturating_duration_since(*closed_at) <= HANDOFF_WINDOW
                && !self.opened_at.contains_key(id)
        });
        for id in closed {
            self.transient_closed.retain(|(seen, _)| *seen != id);
            self.transient_closed.push((id, now));
        }
        if self.transient_closed.len() > MAX_TRANSIENT_RECORDS {
            let excess = self.transient_closed.len() - MAX_TRANSIENT_RECORDS;
            self.transient_closed.drain(..excess);
        }
    }

    /// Returns IDs currently in `roster.recent()` that are duplicate stubs or
    /// alternate binaries of an already running, pinned, or newer recent app.
    pub(super) fn duplicates_to_forget<'a>(
        &self,
        roster: &Roster,
        now: Instant,
        mut display_name: impl FnMut(&str) -> Option<&'a str>,
    ) -> Vec<String> {
        let recent = roster.recent();
        if recent.is_empty() {
            return Vec::new();
        }
        let mut active: Vec<String> = roster
            .pinned_apps()
            .into_iter()
            .filter(|id| is_program(id))
            .collect();
        for app in roster.apps() {
            if app.running && is_program(&app.id) && !active.contains(&app.id) {
                active.push(app.id);
            }
        }
        let mut forget = Vec::new();
        for (index, candidate) in recent.iter().enumerate() {
            let candidate_name = display_name(candidate)
                .map(str::trim)
                .filter(|s| !s.is_empty());
            if is_installer_or_updater(candidate, candidate_name) {
                forget.push(candidate.clone());
                continue;
            }
            if !is_program(candidate) {
                continue;
            }
            let is_transient = self.is_recent_transient(candidate, now);
            let superseded_by_active = active.iter().any(|other| {
                other != candidate
                    && same_app_install_root(candidate, other)
                    && (same_display_name(candidate_name, display_name(other))
                        || (is_transient
                            && roster.is_running(other)
                            && looks_like_related_stub(candidate, other)))
            });
            let superseded_by_newer_recent = !superseded_by_active
                && recent[..index].iter().any(|newer| {
                    newer != candidate
                        && is_program(newer)
                        && same_app_install_root(candidate, newer)
                        && same_display_name(candidate_name, display_name(newer))
                });
            if superseded_by_active || superseded_by_newer_recent {
                forget.push(candidate.clone());
            }
        }
        forget
    }

    fn is_recent_transient(&self, id: &str, now: Instant) -> bool {
        self.transient_closed.iter().any(|(seen, closed_at)| {
            seen == id && now.saturating_duration_since(*closed_at) <= HANDOFF_WINDOW
        })
    }
}

impl super::App {
    /// Removes transient launcher/splash stubs and same-app duplicate binaries
    /// from Recent Apps, returning `true` if any recent entry was pruned.
    pub(super) fn prune_duplicate_recent(&mut self, now: Instant) -> bool {
        let icons = &self.icons;
        let names = &self.names;
        let to_forget = self
            .recent_dedup
            .duplicates_to_forget(&self.roster, now, |id| {
                icons
                    .peek(id, "")
                    .map(|visual| visual.name.as_str())
                    .or_else(|| names.get(id).map(String::as_str))
            });
        let mut changed = false;
        for id in to_forget {
            changed |= self.roster.forget_recent(&id);
        }
        changed
    }
}

fn same_display_name(a: Option<&str>, b: Option<&str>) -> bool {
    let (Some(a), Some(b)) = (a, b.map(str::trim).filter(|s| !s.is_empty())) else {
        return false;
    };
    a.eq_ignore_ascii_case(b)
}

/// Returns `true` when two `.exe` paths belong to the same non-generic app
/// installation directory (at most `MAX_ANCESTOR_DEPTH` levels above each
/// binary's parent folder).
fn same_app_install_root(a: &str, b: &str) -> bool {
    let (Some(dir_a), Some(dir_b)) = (parent_components(a), parent_components(b)) else {
        return false;
    };
    let shared = dir_a
        .iter()
        .zip(&dir_b)
        .take_while(|(left, right)| left.eq_ignore_ascii_case(right))
        .count();
    if shared == 0 {
        return false;
    }
