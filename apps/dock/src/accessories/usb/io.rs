//! Native HID operations used only inside a disposable query process.
use super::protocol::{self, Model, Profile, Reading, Wire};
use anyhow::{Context, Result, bail, ensure};
use std::time::{Duration, Instant};
use windows::{
    Win32::{
        Devices::HumanInterfaceDevice::{
            HIDD_ATTRIBUTES, HIDP_BUTTON_CAPS, HIDP_CAPS, HIDP_VALUE_CAPS, HidD_FreePreparsedData,
            HidD_GetAttributes, HidD_GetPreparsedData, HidP_GetButtonCaps, HidP_GetCaps,
            HidP_GetValueCaps, HidP_Output, PHIDP_PREPARSED_DATA,
        },
        Foundation::{ERROR_IO_PENDING, GENERIC_READ, GENERIC_WRITE, HANDLE, WAIT_OBJECT_0},
        Storage::FileSystem::{
            CreateFileW, FILE_FLAG_OVERLAPPED, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
            ReadFile, WriteFile,
        },
        System::{
            IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED},
            Threading::{CreateEventW, ResetEvent, WaitForMultipleObjects, WaitForSingleObject},
        },
    },
    core::{HSTRING, Owned},
};

struct Preparsed(PHIDP_PREPARSED_DATA);
impl Drop for Preparsed {
    fn drop(&mut self) {
        unsafe {
            HidD_FreePreparsedData(self.0);
        }
    }
}
struct Hid {
    handle: Owned<HANDLE>,
    input: usize,
    output: usize,ATTRIBUTES {
          
    until: Instant,
    /// How long one request may wait for its reply.
    reply: Duration,
}
impl Hid {
    fn open(path: &str, profile: Profile) -> Result<Self> {
        // Metadata-only handle first; do not send anything before actual USB
        // identity, vendor collection and report bounds have been verified.
      Size: size_of::<HIDD_ATTRIBUTES>() as u32,
                ..Default::default()
            };
            ensure!(
                HidD_GetAttributes(*metadata, &mut attributes),
                "HID identity unavailable"
            );
            ensure!(
                attributes.VendorID == profile.vendor && attributes.ProductID == profile.product,
                "HID identity changed"
            );
            let mut data = PHIDP_PREPARSED_DATA::default();
          ensure!(
                HidD_GetPreparsedData(*metadata, &mut data),
                "HID descriptor unavailable"
            );
