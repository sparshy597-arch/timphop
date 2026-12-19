//! Read-only plan quota snapshots for locally active AI clients.

//!
//! One file per provider (`claude`, `codex`, `opencode`, `zai`, `gemini`);
//! `clients` finds the running AI clients and `monitor` runs the queries in a
//! short-lived worker process. This file holds the shared types.

mod auth;
mod claude;
mod clients;
mod codex;
mod desktop;
mod gemini;
mod monitor;
mod opencode;
mod zai;

#[cfg(test)]
mod auth_tests;
#[cfg(test)]
mod tests;

pub(crate) use desktop::LocalAccount;
pub use monitor::{Monitor, worker_main};

use std::{env, path::PathBuf, time::SystemTime};

use chrono::{DateTime, Local, Utc};
use timphop_shell::icons::IconImage;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum State {
    Loading,
    Ready,
    SignIn,
    Unavailable,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Window {
    #[serde(default)]
    pub label: Option<String>,
    pub minutes: i64,
    pub used_percent: u8,
    pub resets_at: Option<DateTime<Utc>>,
}
