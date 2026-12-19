mod headsets;
mod io;
pub(super) mod protocol;

use super::{WorkerJob, worker::Event};
use anyhow::{Context, Result, ensure};
use timphop_shell::accessories::{Device, Kind};
use protocol::{Model, Reading};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{Read, Write},
    os::windows::{io::AsRawHandle, process::CommandExt},
    process::{Child, Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, SyncSender},
    },
    thread,
    time::{Duration, Instant},
};
use windows::{
    Devices::HumanInterfaceDevice::HidDevice,
    Win32::{
        Foundation::{HANDLE, WAIT_OBJECT_0},
        System::{JobObjects::AssignProcessToJobObject, Threading::WaitForSingleObject},
    },
};

pub const FLAG: &str = "--accessory-usb-query";
const INTERVAL: Duration = Duration::from_secs(60);
const LIMIT: usize = 8;
/// A device behind a receiver stops answering while it sleeps: a G305 does
/// after a few seconds without movement, which is most of the time someone
/// types. Its last reading stays this long, as the reference monitor does
/// (`graceSec = 1800` for receiver devices), so the indicator does not come
/// and go with every query. Unplugging the receiver still clears it at once.
const RECEIVER_GRACE: Duration = Duration::from_secs(30 * 60);
// A transport error is not proof that a directly attached headset disconnected.
// A successful protocol-level disconnected result still clears it immediately.
const TRANSPORT_GRACE: Duration = Duration::from_secs(180);
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Request {
    paths: Vec<String>,
}

pub fn query_main() -> Result<()> {
    let mut input = String::new();
    std::io::stdin().take(4097).read_to_string(&mut input)?;
    ensure!(input.len() <= 4096, "USB request too large");
    let request: Request = serde_json::from_str(&input)?;
    let readings =
        io::query(&request.paths).map_err(|error| super::diagnostic(&format!("{error:#}")));
    serde_json::to_writer(std::io::stdout().lock(), &readings)?;
    Ok(())
}

pub fn selector() -> Result<String> {
    let mut selectors = Vec::new();
    for profile in protocol::PROFILES {
        if profile.page == 0 {
            // Only the two exact HyperX revisions whose usage is not fixed in
            // their protocol notes. No global HID enumeration or vendor-wide IO.
            selectors.push(format!("System.Devices.InterfaceClassGuid:=\"{{4d1e55b2-f16f-11cf-88cb-001111000030}}\" AND System.DeviceInterface.Hid.VendorId:={} AND System.DeviceInterface.Hid.ProductId:={} AND System.DeviceInterface.Hid.UsagePage:>=65280", profile.vendor, profile.product));
            continue;
        }
        selectors.push(
            HidDevice::GetDeviceSelectorVidPid(
                profile.page,
                profile.usage,
                profile.vendor,
                profile.product,
            )?
            .to_string(),
        );
        if profile.model == Model::Logitech {
            selectors.push(
                HidDevice::GetDeviceSelectorVidPid(
                    profile.page,
                    1,
                    profile.vendor,
                    profile.product,
                )?
                .to_string(),
            );
        }
    }
    Ok(selectors
        .iter()
        .map(|query| format!("({query})"))
        .collect::<Vec<_>>()
        .join(" OR "))
}

fn probe(paths: &[String]) -> Result<Vec<Reading>> {
    let job = WorkerJob::new()?;
    let mut child = Command::new(std::env::current_exe()?)
        .arg(FLAG)
        .creation_flags(0x0800_0000)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    // The non-inherited job also cleans up if the watcher process crashes.
    unsafe {
        if let Err(error) = AssignProcessToJobObject(job.0, HANDLE(child.as_raw_handle())) {
            let _ = child.kill();
            return Err(error.into());
        }
    }
    query_child(&mut child, paths, 4000)
}

fn query_child(child: &mut Child, paths: &[String], timeout: u32) -> Result<Vec<Reading>> {
    if let Some(mut input) = child.stdin.take() {
        serde_json::to_writer(
            &mut input,
            &Request {
                paths: paths.to_vec(),
            },
        )?;
        input.flush()?;
    }
    ensure!(
        unsafe { WaitForSingleObject(HANDLE(child.as_raw_handle()), timeout) } == WAIT_OBJECT_0,
        "USB provider exceeded process deadline"
    );
    ensure!(child.wait()?.success(), "USB provider failed");
    let mut output = Vec::new();
    child
        .stdout
        .take()
        .context("USB output unavailable")?
        .take(4097)
        .read_to_end(&mut output)?;
    decode_response(&output, paths)
}

fn decode_response(output: &[u8], paths: &[String]) -> Result<Vec<Reading>> {
    ensure!(output.len() <= 4096, "USB output too large");
    let readings: std::result::Result<Vec<Reading>, String> = serde_json::from_slice(output)?;
    let readings =
        readings.map_err(|error| anyhow::anyhow!("USB query: {}", super::diagnostic(&error)))?;
    let profile = paths
        .first()
        .and_then(|path| protocol::profile_path(path))
        .context("unknown USB response target")?;
    let mut slots = std::collections::BTreeSet::new();
    ensure!(
        readings.len() <= 6
            && readings.iter().all(|r| slots.insert(r.slot)
                && r.percent.is_none_or(|n| n <= 100)
                && match profile.model {
                    Model::Logitech => (1..=profile.slots).contains(&r.slot),
                    Model::Compx => r.slot == 1 && r.kind == Kind::Mouse,
                    _ => r.slot == 0 && r.kind == Kind::Headset,
                }),
        "invalid USB response"
    );
    Ok(readings)
}

pub(super) struct Completed {
    pub path: String,
    pub generation: u64,
    pub result: Result<Vec<Reading>>,
}
struct Job {
    path: String,
    paths: Vec<String>,
    generation: u64,
}
struct Entry {
    id: String,
    paths: BTreeSet<String>,
    generation: u64,
    next: Instant,
    failures: u8,
    devices: Vec<Held>,
}
/// One device's last reading and when its receiver last reported it.
struct Held {
    slot: u8,
    seen: Instant,
    device: Device,
}
#[derive(Default)]
pub struct Sources {
    entries: BTreeMap<String, Entry>,
    generation: u64,
    in_flight: Option<(String, u64)>,
    pool: Option<SyncSender<Job>>,
}
impl Sources {
    pub fn add(&mut self, path: String, id: String) {
        let Some(key) = protocol::receiver_key(&path) else {
            return;
        };
        let path = path.to_ascii_lowercase();
        if let Some(entry) = self.entries.get_mut(&key) {
            if entry.paths.contains(&path) || entry.paths.len() >= 2 {
                return;
            }
            self.generation = self.generation.wrapping_add(1);
            entry.paths.insert(path);
            entry.generation = self.generation;
            if entry.devices.is_empty() {
                entry.next = Instant::now();
            }
            return;
        }
        if self.entries.len() >= LIMIT {
            return;
        }
        self.generation = self.generation.wrapping_add(1);
        self.entries.insert(
            key,
            Entry {
                id,
                paths: BTreeSet::from([path]),
                generation: self.generation,
                next: Instant::now(),
                failures: 0,
                devices: Vec::new(),
            },
        );
    }
    pub fn remove(&mut self, path: &str) {
        if let Some(key) = protocol::receiver_key(path)
            && let Some(entry) = self.entries.get_mut(&key)
            && entry.paths.remove(&path.to_ascii_lowercase())
        {
            if entry.paths.is_empty() {
                self.entries.remove(&key);
            } else {
                self.generation = self.generation.wrapping_add(1);
                entry.generation = self.generation;
                if entry.devices.is_empty() {
                    entry.next = Instant::now();
                }
            }
        }
        if self.entries.is_empty() && self.in_flight.is_none() {
            self.pool = None;
        }
    }
    pub fn schedule(&mut self, tx: &SyncSender<Event>, full: &Arc<AtomicBool>) -> Result<()> {
        // Start no thread or USB query process unless an allowlisted interface exists.
        if self.entries.is_empty() {
            if self.in_flight.is_none() {
                self.pool = None;
            }
            return Ok(());
        }
        if self.pool.is_none() {
            let (jobs, receive) = mpsc::sync_channel::<Job>(1);
            let (tx, full) = (tx.clone(), full.clone());
            thread::Builder::new()
                .name("muelle-usb-query".into())
                .spawn(move || {
                    while let Ok(job) = receive.recv() {
                        let result = probe(&job.paths);
                        if tx
                            .try_send(Event::Usb(Completed {
                                path: job.path,
                                generation: job.generation,
                                result,
                            }))
                            .is_err()
                        {
                            full.store(true, Ordering::Release);
                            break;
                        }
                    }
                })?;
            self.pool = Some(jobs);
        }
        // Exactly one in-flight operation. Neither hotplug nor metadata noise
        // can create an unbounded work queue or override its rate limit.
        if self.in_flight.is_some() {
            return Ok(());
        }
        if let Some((path, entry)) = self
            .entries
            .iter_mut()
            .filter(|(_, entry)| entry.next <= Instant::now())
            .min_by_key(|(_, entry)| entry.next)
            && let Some(pool) = &self.pool
        {
            pool.try_send(Job {
                path: path.clone(),
                paths: entry.paths.iter().cloned().collect(),
                generation: entry.generation,
            })?;
            self.in_flight = Some((path.clone(), entry.generation));
        }
        Ok(())
    }
    pub fn deadline(&self) -> Option<Instant> {
        if self.in_flight.is_some() {
            None
        } else {
            self.entries.values().map(|entry| entry.next).min()
        }
    }
    pub fn expiry_deadline(&self) -> Option<Instant> {
        self.entries
            .values()
            .flat_map(|entry| &entry.devices)
            .map(|held| {
                held.seen
                    + if held.slot == 0 {
                        TRANSPORT_GRACE
                    } else {
                        RECEIVER_GRACE
                    }
            })
            .min()
    }
    pub fn expire(&mut self) -> bool {
        let now = Instant::now();
        let mut changed = false;
        for entry in self.entries.values_mut() {
            let before = entry.devices.len();
            entry.devices.retain(|held| {
                now.saturating_duration_since(held.seen)
                    < if held.slot == 0 {
                        TRANSPORT_GRACE
                    } else {
                        RECEIVER_GRACE
                    }
            });
            changed |= before != entry.devices.len();
        }
        changed
    }
    pub fn clear(&mut self) {
        // Keep the sequence and in-flight operation: an old result must neither
        // alias a rediscovered receiver nor let two probes run simultaneously.
        self.entries.clear();
        if self.in_flight.is_none() {
            self.pool = None;
        }
    }
    pub fn complete(&mut self, response: Completed) -> Option<String> {
        if self.in_flight.as_ref().is_some_and(|(path, generation)| {
            *path == response.path && *generation == response.generation
        }) {
            self.in_flight = None;
        }
        if self.entries.is_empty() && self.in_flight.is_none() {
            self.pool = None;
        }
        let entry = self
            .entries
            .get_mut(&response.path)
            .filter(|entry| entry.generation == response.generation)?;
        let now = Instant::now();
        let previous = std::mem::take(&mut entry.devices);
        let failed = response.result.is_err();
        let mut diagnostic = None;
        match response.result {
            Ok(readings) => {
                if entry.failures != 0 {
                    diagnostic = Some("USB accessory query recovered".into());
                }
                entry.failures = 0;
                let compx = protocol::profile_path(&response.path)
                    .is_some_and(|profile| profile.model == Model::Compx);
                entry.devices = readings
