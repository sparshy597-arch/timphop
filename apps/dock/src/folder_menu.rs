//! The shortcuts folder's menu: the folder's contents as a native Windows
//! menu, with a submenu for each folder inside, like a Windows 10 taskbar
//! toolbar. Each submenu is listed only when it opens, so nesting costs
//! nothing; names and icons come from the shell, as in Explorer.

use std::{cell::RefCell, ffi::c_void, ptr};

use timphop_config::FolderSort;
use timphop_shell::{
    folder::{self, FolderItem},
    icons::IconImage,
    system,
};
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, POINT, RECT, WPARAM},
        Graphics::Gdi::{
            BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateDIBSection, DIB_RGB_COLORS, DeleteObject,
            HBITMAP,
        },
        UI::WindowsAndMessaging::{
            CreatePopupMenu, DestroyMenu, GetForegroundWindow, GetMenuItemCount, HMENU,
            InsertMenuItemW, MENUINFO, MENUITEMINFOW, MFS_DISABLED, MIIM_BITMAP, MIIM_ID,
            MIIM_STATE, MIIM_STRING, MIIM_SUBMENU, MIM_MAXHEIGHT, PostMessageW,
            SetForegroundWindow, SetMenuInfo, TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenuEx,
            WM_NULL,
        },
    },
    core::{HSTRING, PWSTR},
};

use crate::{menu::Placement, strings::text};

/// Items listed per folder; past this, a huge folder would make its menu
/// slow to open and too long to use.
const MAX_ITEMS: usize = 500;
/// Longest name shown; longer ones end in "…".
const NAME_CHARS: usize = 64;

/// The menu being shown.
#[derive(Default)]
struct Open {
    /// Submenus not listed yet, with their folder.
    pending: Vec<(isize, String)>,
    /// What each item opens, by command id minus one.
    commands: Vec<String>,
    /// The items' icons, freed when the menu closes.
    bitmaps: Vec<HBITMAP>,
    /// Tallest each list may be, in pixels (see [`room`]); 0 for no limit.
    max_height: u32,
    sort: FolderSort,
}

impl Drop for Open {
    fn drop(&mut self) {
        for bitmap in &self.bitmaps {
            // SAFETY: Our own bitmaps; the menu that drew them is destroyed.
            unsafe {
                let _ = D