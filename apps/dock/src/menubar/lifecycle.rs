//! Creating and destroying the bar, its copies on other displays, and the
//! settings that turn its parts on and off.

use anyhow::Result;
use timphop_shell::{
    appbar::AppBar,
    status::{self, AudioWatch, Network, NetworkWatch, Privacy, TaskbarButtons},
    system,
    watch::RegistryWatch,
};
use std::{
    sync::atomic::Ordering,
