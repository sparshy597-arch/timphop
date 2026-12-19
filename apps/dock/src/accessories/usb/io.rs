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