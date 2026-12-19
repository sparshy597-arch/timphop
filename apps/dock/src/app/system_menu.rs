//! The menu under the menu bar's circle, as macOS's Apple menu: this PC and
//! its settings, recent apps, Force Quit, and sleeping, restarting, shutting
//! down, locking and signing out.
//!
//! Whatever can lose unsaved work asks first, with "No" selected.

use std::{
    collections::HashSet,
    env,
    sync::atomic::{AtomicBool, Ordering},
    thread,
};

use anyhow::Result;
use timphop_shell::{
    browser_profiles,
    end_task::PreparedEndTask,
    icon_cache::IconCache,
    icons::IconImage,
    session, system,
    tracker::{self, TrackedWindow},
};
use windows::{
    Win32::{
        Foundation::{HWND, POINT, RECT},
        UI::WindowsAndMessaging::{
            IDYES, MB_DEFBUTTON2, MB_ICONWARNING, MB_SETFOREGROUND, MB_SYSTEMMODAL, MB_YESNO,
            MessageBoxW,
        },
    },
    core::{HSTRING, w},
};

use crate::{
    appearance,
    assets::fallback_name,
