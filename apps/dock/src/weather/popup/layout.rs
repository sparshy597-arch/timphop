use timphop_core::frame::DockEdge;
use windows::Win32::Foundation::{POINT, RECT};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    Day(usize),
    Hour(usize),
    PreviousHours,
    NextHours,
}

#[derive(Clone, Copy, Debug, PartialEq)]
