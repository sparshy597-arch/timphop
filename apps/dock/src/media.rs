//! Windows media sessions are read on a dedicated MTA worker. Event callbacks
//! only mark the state dirty and wake the worker, even during bursts.

use timphop_shell::{icons::IconImage, imagery};
use std::{
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicIsize, AtomicU8, AtomicU64, Ordering},
        mpsc::{self, Receiver, SyncSender},
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use windows::{
    Foundation::TypedEventHandler,
    Media::{
        Control::{
            GlobalSystemMediaTransportControlsSession as Session,
            GlobalSystemMediaTransportControlsSessionManager as Manager,
            GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
        },
        MediaPlaybackAutoRepeatMode,
    },
    Storage::Streams::{DataReader, IRandomAccessStreamReference},
    Win32::{
        Foundation::{HWND, LPARAM, WPARAM},
        System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize, RoUninitialize},
        UI::WindowsAndMessaging::PostMessageW,
    },
    core::RuntimeType,
};
use windows_future::IAsyncOperation;

mod local;
mod selection;
use local::LocalPlayer;
pub use local::{LOCAL_PLAYER_ID, LibrarySnapshot, LocalSong, filter_songs};
use selection::{Candidate, Selection};

const SESSION: u8 = 1;
const TRACK: u8 = 2;
const PLAYBACK: u8 = 4;
const TIMELINE: u8 = 8;
const LOCAL: u8 = 16;
const TIMEOUT: Duration = Duration::from_secs(3);

/// A local monotonic anchor, advanced without querying the player on each tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timeline {
    position: Duration,
    pub duration: Duration,
    recorded: Instant,
    rate: f64,
    seek: Option<SeekRange>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct SeekRange {
    start: i64,
    end: i64,
    minimum: i64,
    maximum: i64,
}
impl SeekRange {
    fn new(start: i64, end: i64, minimum: i64, maximum: i64) -> Option<Self> {
        end.checked_sub(start).filter(|length| *length > 0)?;
        let (minimum, maximum) = (minimum.max(start), maximum.min(end));
        (minimum < maximum).then_some(Self {
            start,
            end,
            minimum,
            maximum,
        })
    }
    fn position(self, fraction: f64) -> Option<i64> {
        if !fraction.is_finite() {
            return None;
        }
        let offset = ((self.end - self.start) as f64 * fraction.clamp(0.0, 1.0)).round() as i64;
        Some(
            self.start
                .saturating_add(offset)
                .clamp(self.minimum, self.maximum),
        )
    }
}

impl Timeline {
    fn new(start: i64, end: i64, position: i64, age: Duration, rate: f64) -> Option<Self> {
        let length = end.checked_sub(start).filter(|length| *length > 0)?;
        let duration = Duration::from_secs_f64(length as f64 / 10_000_000.0);
        let relative = position.clamp(start, end).checked_sub(start)?;
        let rate = if rate.is_finite() { rate } else { 1.0 };
        let seconds = (relative as f64 / 10_000_000.0 + age.as_secs_f64() * rate)
            .clamp(0.0, duration.as_secs_f64());
        Some(Self {
            position: Duration::from_secs_f64(seconds),
            duration,
            recorded: Instant::now(),
            rate,
            seek: None,
        })
    }

    pub fn position_at(self, now: Instant) -> Duration {
        Duration::from_secs_f64(
            (self.position.as_secs_f64()
                + now.saturating_duration_since(self.recorded).as_secs_f64() * self.rate)
                .clamp(0.0, self.duration.as_secs_f64()),
        )
    }

    pub fn advancing(self, now: Instant) -> bool {
        let position = self.position_at(now);
        (self.rate > 0.0 && position < self.duration) || (self.rate < 0.0 && !position.is_zero())
    }
    pub fn seekable(self) -> bool {
        self.seek.is_some()
    }
    pub fn same_range(self, other: Self) -> bool {
        self.duration == other.duration && self.seek == other.seek
    }
    /// Local drag feedback only; the authoritative player snapshot replaces it.
    pub fn preview(mut self, fraction: f64) -> Self {
        if let Some(position) = self.seek.and_then(|range| range.position(fraction)) {
            let start = self.seek.map_or(0, |range| range.start);
            self.position = Duration::from_secs_f64((position - start) as f64 / 10_000_000.0);
            self.recorded = Instant::now();
            self.rate = 0.0;
        }
        self
    }
}

fn timeline_age(updated: i64, now: SystemTime) -> Duration {
    const UNIX_OFFSET: u128 = 116_444_736_000_000_000;
    if updated <= 0 {
        return Duration::ZERO;
    }
    let ticks = now
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos() / 100 + UNIX_OFFSET)
        .unwrap_or(0)
        .saturating_sub(updated as u128);
    Duration::from_secs_f64(ticks as f64 / 10_000_000.0)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    Shuffle,
    Previous,
    PlayPause,
    Next,
    Repeat,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RepeatMode {
    #[default]
    Off,
    All,
    One,
}

impl RepeatMode {
    fn from_windows(mode: MediaPlaybackAutoRepeatMode) -> Self {
        match mode {
            MediaPlaybackAutoRepeatMode::List => Self::All,
            MediaPlaybackAutoRepeatMode::Track => Self::One,
            _ => Self::Off,
        }
    }

    fn to_windows(self) -> MediaPlaybackAutoRepeatMode {
        match self {
            Self::Off => MediaPlaybackAutoRepeatMode::None,
            Self::All => MediaPlaybackAutoRepeatMode::List,
            Self::One => MediaPlaybackAutoRepeatMode::Track,
        }
    }

    /// Cycles repeat modes in standard media-player order: Off -> All -> One -> Off.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Off => Self::All,
            Self::All => Self::One,
            Self::One => Self::Off,
        }
    }
}

#[derive(Clone, Default, PartialEq)]
pub struct Track {
    generation: u64,
    pub player: u64,
    pub players: Vec<Player>,
    pub title: String,
    pub artist: String,
    pub playing: bool,
    pub previous: bool,
    pub toggle: bool,
    pub next: bool,
    pub shuffle: bool,
    pub shuffle_enabled: bool,
    pub repeat: RepeatMode,
    pub repeat_enabled: bool,
    pub artwork: Option<Arc<IconImage>>,
    pub timeline: Option<Timeline>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Player {
    pub id: u64,
    pub name: String,
    pub playing: bool,
}

impl Track {
    pub fn same_item(&self, other: &Self) -> bool {
        self.generation == other.generation && self.player == other.player
    }
    pub fn seekable(&self) -> bool {
        self.timeline.is_some_and(Timeline::seekable)
    }
    pub fn same_seek_target(&self, other: &Self) -> bool {
        self.same_item(other)
            && self.seekable()
            && self
                .timeline
                .zip(other.timeline)
                .is_some_and(|(a, b)| a.same_range(b))
    }
    pub fn same_content(&self, other: &Self) -> bool {
        self.generation == other.generation
            && self.player == other.player
            && self.players == other.players
            && self.title == other.title
            && self.artist == other.artist
            && self.playing == other.playing
            && self.previous == other.previous
            && self.toggle == other.toggle
            && self.next == other.next
            && self.shuffle == other.shuffle
            && self.shuffle_enabled == other.shuffle_enabled
            && self.repeat == other.repeat
            && self.repeat_enabled == other.repeat_enabled
            && self.timeline.is_some() == other.timeline.is_some()
            && self.seekable() == other.seekable()
            && match (&self.artwork, &other.artwork) {
                (Some(a), Some(b)) => Arc::ptr_eq(a, b),
                (None, None) => true,
                _ => false,
            }
    }
    pub fn adjacent_player(&self, direction: i8) -> Option<u64> {
        let index = self
            .players
            .iter()
            .position(|player| player.id == self.player)?;
        let next = (index as isize + isize::from(direction)).rem_euclid(self.players.len() as isize)
            as usize;
        (self.players.len() > 1).then_some(self.players[next].id)
    }
}

#[cfg(test)]
impl Track {
    pub fn test_fixture() -> Self {
        Self {
            title: "A deliberately long track title for clipping".into(),
            artist: "Artist".into(),
            playing: true,
            previous: true,
            toggle: true,
            next: true,
            shuffle: false,
            shuffle_enabled: true,
            repeat: RepeatMode::Off,
            repeat_enabled: true,
            timeline: Timeline::new(0, 2_400_000_000, 420_000_000, Duration::ZERO, 1.0).map(
                |mut timeline| {
                    timeline.seek = SeekRange::new(0, 2_400_000_000, 0, 2_400_000_000);
                    timeline
                },
            ),
            ..Default::default()
        }
    }
}

/// The supplied fallback is bundled, so it works offline and after installation.
#[cfg(test)]
pub fn artwork(track: &Track) -> Option<&IconImage> {
    static FALLBACK: std::sync::OnceLock<Option<IconImage>> = std::sync::OnceLock::new();
    track.artwork.as_deref().or_else(|| {
        FALLBACK
            .get_or_init(|| {
                imagery::decode(
                    include_bytes!("../../../assets/media-fallback.png"),
                    128,
                    1_000_000,
                )
                .map(imagery::circular)
            })
            .as_ref()
    })
}

fn read_artwork(thumbnail: IRandomAccessStreamReference) -> Option<Arc<IconImage>> {
    let stream =
        complete_with_timeout(thumbnail.OpenReadAsync().ok()?, Duration::from_millis(400))?;
    let size = stream.Size().ok()?;
    // Reject oversized streams before allocating or asking Windows to decode.
    if size == 0 || size > 2 * 1024 * 1024 {
        return None;
    }
    let reader = DataReader::CreateDataReader(&stream.GetInputStreamAt(0).ok()?).ok()?;
    if complete_with_timeout(
        reader.LoadAsync(size as u32).ok()?,
        Duration::from_millis(400),
    )? != size as u32
    {
        return None;
    }
    let mut bytes = vec![0; size as usize];
    reader.ReadBytes(&mut bytes).ok()?;
    imagery::decode(&bytes, 128, 16_000_000)
        .map(imagery::circular)
        .map(Arc::new)
}

#[derive(Clone)]
struct Events {
    wake: SyncSender<()>,
    dirty: Arc<AtomicU8>,
    order: Arc<AtomicU64>,
}

impl Events {
    fn mark(&self, flags: u8) {
        self.dirty.fetch_or(flags, Ordering::Release);
        let _ = self.wake.try_send(());
    }
}

enum LocalCommand {
    Configure {
        always_visible: bool,
        folder: Option<String>,
    },
    EnsureLoaded,
    Refresh,
    PlaySong(u64),
    Pause,
    Save,
    Stop(Option<SyncSender<()>>),
}

pub struct Watch {
    window: Arc<AtomicIsize>,
    state: Arc<Mutex<Option<Track>>>,
    library: Arc<Mutex<LibrarySnapshot>>,
    events: Events,
    commands: SyncSender<(u64, Control)>,
    local_commands: SyncSender<LocalCommand>,
    seek: Arc<Mutex<SeekMailbox>>,
    progress: Arc<AtomicBool>,
    selection: Arc<Mutex<Option<(u64, u64)>>>,
}

#[derive(Clone, Copy)]
struct SeekRequest {
    generation: u64,
    fraction: f64,
    serial: u64,
}
#[derive(Default)]
struct SeekMailbox {
    pending: Option<SeekRequest>,
    serial: u64,
    completed: Option<(u64, bool)>,
}
struct Requests {
    buttons: Receiver<(u64, Control)>,
    local: Receiver<LocalCommand>,
    seek: Arc<Mutex<SeekMailbox>>,
    selection: Arc<Mutex<Option<(u64, u64)>>>,
}

impl Watch {
    #[cfg(test)]
    pub fn test_snapshot(track: Track) -> Self {
        let (wake, _inbox) = mpsc::sync_channel(1);
        let (commands, _requests) = mpsc::sync_channel(4);
        let (local_commands, _local_rx) = mpsc::sync_channel(8);
        Self {
            window: Arc::new(AtomicIsize::new(0)),
            state: Arc::new(Mutex::new(Some(track))),
            library: Arc::new(Mutex::new(LibrarySnapshot::default())),
            events: Events {
                wake,
                dirty: Arc::new(AtomicU8::new(0)),
                order: Arc::new(AtomicU64::new(0)),
            },
            commands,
            local_commands,
            seek: Arc::new(Mutex::new(SeekMailbox::default())),
            progress: Arc::new(AtomicBool::new(false)),
            selection: Arc::new(Mutex::new(None)),
        }
    }

    pub fn start(hwnd: HWND, message: u32) -> Option<Self> {
        let window = Arc::new(AtomicIsize::new(hwnd.0 as isize));
        let state = Arc::new(Mutex::new(None));
        let library = Arc::new(Mutex::new(LibrarySnapshot::default()));
        let progress = Arc::new(AtomicBool::new(false));
        let (wake, inbox) = mpsc::sync_channel(1);
        let (commands, requests) = mpsc::sync_channel(4);
        let (local_commands, local_rx) = mpsc::sync_channel(8);
        let seek = Arc::new(Mutex::new(SeekMailbox::default()));
        let selection = Arc::new(Mutex::new(None));
        let requests = Requests {
            buttons: requests,
            local: local_rx,
            seek: seek.clone(),
            selection: selection.clone(),
        };
        let events = Events {
            wake,
            dirty: Arc::new(AtomicU8::new(0)),
            order: Arc::new(AtomicU64::new(0)),
        };
        {
            let (window, state, library, events) = (
                window.clone(),
                state.clone(),
                library.clone(),
                events.clone(),
            );
            let progress = progress.clone();
            thread::Builder::new()
                .name("muelle-media".into())
                .spawn(move || {
                    // SAFETY: This is a new thread. The apartment is kept alive
                    // until all of the worker's WinRT objects have been dropped.
                    if unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.is_ok() {
                        run(
                            &window, message, &state, &library, &events, &inbox, &requests,
                            &progress,
                        );
                        unsafe { RoUninitialize() };
                    }
                })
                .ok()?;
        }
        Some(Self {
            window,
            state,
            library,
            events,
            commands,
            local_commands,
            seek,
            progress,
            selection,
        })
    }

    pub fn snapshot(&self) -> Option<Track> {
        self.state.lock().ok().and_then(|state| state.clone())
    }

    pub fn library(&self) -> LibrarySnapshot {
        self.library
            .lock()
            .map(|lib| lib.clone())
            .unwrap_or_default()
    }

    pub fn set_local_music(&self, always_visible: bool, folder: Option<String>) {
        if self
            .local_commands
            .try_send(LocalCommand::Configure {
                always_visible,
                folder,
            })
            .is_ok()
        {
            self.events.mark(LOCAL);
        }
    }

    pub fn ensure_library(&self) {
        if self
            .local_commands
            .try_send(LocalCommand::EnsureLoaded)
            .is_ok()
        {
            self.events.mark(LOCAL);
        }
    }

    pub fn refresh_library(&self) {
        if self.local_commands.try_send(LocalCommand::Refresh).is_ok() {
            self.events.mark(LOCAL);
        }
    }

    pub fn play_local(&self, id: u64) {
        if self
            .local_commands
            .try_send(LocalCommand::PlaySong(id))
            .is_ok()
        {
            if let Ok(mut mailbox) = self.seek.lock() {
                mailbox.pending = None;
            }
            self.events.mark(LOCAL);
        }
    }

    pub fn pause_local(&self) {
        if self.local_commands.try_send(LocalCommand::Pause).is_ok() {
            self.events.mark(LOCAL);
        }
    }

    /// Saves the active track & live playback position without pausing (e.g. `WM_QUERYENDSESSION`).
    pub fn save_local(&self) {
        if self.local_commands.try_send(LocalCommand::Save).is_ok() {
            self.events.mark(LOCAL);
        }
    }

    /// Stops `MediaPlayer` and flushes the latest playback position to disk synchronously
    /// (bounded to 350 ms so Windows shutdown never terminates mid-save).
    pub fn stop_local(&self) {
        let (done_tx, done_rx) = mpsc::sync_channel(1);
        if self
            .local_commands
            .try_send(LocalCommand::Stop(Some(done_tx)))
            .is_ok()
        {
            self.events.mark(LOCAL);
            let _ = done_rx.recv_timeout(Duration::from_millis(350));
        }
    }

    pub fn select(&self, player: u64) {
        if let Ok(mut selection) = self.selection.lock() {
            *selection = Some((player, self.events.order.load(Ordering::Acquire)));
        }
        self.events.mark(0);
    }

    /// Subscribe only while the music popup is visible. Closing it also stops
    /// timeline reads, independently of the existing metadata/playback watch.
    pub fn show_progress(&self, visible: bool) {
        if self.progress.swap(visible, Ordering::AcqRel) != visible {
            self.events.mark(TIMELINE);
        }
    }

    pub fn send(&self, track: &Track, control: Control) {
        if self.commands.try_send((track.generation, control)).is_ok() {
            if matches!(control, Control::Previous | Control::Next)
                && let Ok(mut mailbox) = self.seek.lock()
            {
                mailbox.pending = None;
            }
            self.events.mark(0);
        }
    }
    pub fn seek(&self, track: &Track, fraction: f64) -> Option<u64> {
        if !track.seekable() || !fraction.is_finite() {
            return None;
        }
        let serial = {
            let mut mailbox = self.seek.lock().ok()?;
            // One pending destination replaces older seeks while a player is
            // busy. No player API, artwork or allocation under this UI lock.
            mailbox.serial = mailbox.serial.wrapping_add(1);
            let serial = mailbox.serial;
            mailbox.pending = Some(SeekRequest {
                generation: track.generation,
                fraction: fraction.clamp(0.0, 1.0),
                serial,
            });
            serial
        };
        self.events.mark(0);
        Some(serial)
    }
    pub fn seek_result(&self, serial: u64) -> Option<bool> {
        self.seek
            .lock()
            .ok()
            .and_then(|mailbox| mailbox.completed)
            .filter(|(completed, _)| *completed >= serial)
            .map(|(_, accepted)| accepted)
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        // The worker can be inside a media app's asynchronous operation.
        self.window.store(0, Ordering::Release);
        self.events.mark(0);
    }
}

fn complete<T: RuntimeType>(operation: IAsyncOperation<T>) -> Option<T> {
    complete_with_timeout(operation, TIMEOUT)
}

fn complete_with_timeout<T: RuntimeType>(
    operation: IAsyncOperation<T>,
    timeout: Duration,
) -> Option<T> {
    let (send, receive) = mpsc::channel();
    operation
        .SetCompleted(&windows_future::AsyncOperationCompletedHandler::<T>::new(
            move |_, _| {
                // Only a wake-up crosses threads. Non-agile streams and all other
                // WinRT results are retrieved on the worker's original apartment.
                let _ = send.send(());
                Ok(())
            },
        ))
        .ok()?;
    match receive.recv_timeout(timeout) {
        Ok(()) => operation.GetResults().ok(),
        Err(_) => {
            let _ = operation.Cancel();
            None
        }
    }
}

/// The name of the app behind a media session, from its `id` (an AppUserModelID
/// or a program's path). An ID that is not a path is looked up among the
/// apps Start lists, as Windows names them: a desktop app can set its own,
/// and Spotify's `Chromium.XMKCWABY7LM27PKOU3VC6KPQ5E` showed as "Chromium",
/// what was left of it after its last dot (issue #130).
fn source_name(id: &str) -> String {
    if id.contains(['\\', '/', ':']) {
        return timphop_shell::names::display_name(id);
    }
    timphop_shell::names::shell_display_name(&format!("shell:AppsFolder\\{id}"))
        .unwrap_or_else(|| timphop_shell::names::display_name(id))
}

struct Current {
    session: Session,
    choice: Candidate,
    name: String,
    dirty: Arc<AtomicU8>,
    playback_order: Arc<AtomicU64>,
    track_event: Option<i64>,
    playback_event: Option<i64>,
    timeline_event: Option<i64>,
    title: String,
    artist: String,
    artwork: Option<Arc<IconImage>>,
    needs_track: bool,
}

impl Current {
    fn new(session: Session, id: u64, events: &Events) -> Self {
        let dirty = Arc::new(AtomicU8::new(TRACK | PLAYBACK));
        let playback_order = Arc::new(AtomicU64::new(0));
        let name = session
            .SourceAppUserModelId()
            .ok()
            .map(|id| source_name(&id.to_string_lossy()))
            .unwrap_or_default();
        let track = events.clone();
        let playback = events.clone();
        let track_dirty = dirty.clone();
        let playback_dirty = dirty.clone();
        let order = playback_order.clone();
        let track_event = session
            .MediaPropertiesChanged(&TypedEventHandler::new(move |_, _| {
                track_dirty.fetch_or(TRACK, Ordering::Release);
                track.mark(TRACK);
                Ok(())
            }))
            .ok();
        let playback_event = session
            .PlaybackInfoChanged(&TypedEventHandler::new(move |_, _| {
                order.fetch_max(
                    playback.order.fetch_add(1, Ordering::AcqRel) + 1,
                    Ordering::Release,
                );
                playback_dirty.fetch_or(PLAYBACK, Ordering::Release);
                playback.mark(PLAYBACK);
                Ok(())
            }))
            .ok();
        Self {
            session,
            choice: Candidate {
                id,
                ..Default::default()
            },
            name,
            dirty,
            playback_order,
            track_event,
            playback_event,
            timeline_event: None,
            title: String::new(),
            artist: String::new(),
            artwork: None,
            needs_track: true,
        }
    }

    fn update_track(&mut self) {
        // A failed read belongs to this metadata change, not to the previous
        // song. Never pair yesterday's title/artist with the current session.
        self.title.clear();
        self.artist.clear();
        self.artwork = None;
        if let Some(properties) = self
            .session
            .TryGetMediaPropertiesAsync()
            .ok()
            .and_then(complete)
        {
            self.title = properties
                .Title()
                .map(|value| value.to_string_lossy())
                .unwrap_or_default();
            self.artist = properties
                .Artist()
                .map(|value| value.to_string_lossy())
                .unwrap_or_default();
            self.artwork = properties.Thumbnail().ok().and_then(read_artwork);
        }
    }

    fn watch_timeline(&mut self, enabled: bool, events: &Events) {
        if enabled && self.timeline_event.is_none() {
            let events = events.clone();
            self.timeline_event = self
                .session
                .TimelinePropertiesChanged(&TypedEventHandler::new(move |_, _| {
                    events.mark(TIMELINE);
                    Ok(())
                }))
                .ok();
        } else if !enabled && let Some(token) = self.timeline_event.take() {
            let _ = self.session.RemoveTimelinePropertiesChanged(token);
        }
    }

    fn snapshot(&self, generation: u64, progress: bool) -> Option<Track> {
        let info = self.session.GetPlaybackInfo().ok()?;
        let status = info.PlaybackStatus().ok()?;
        if !matches!(status, Status::Playing | Status::Paused | Status::Changing) {
            return None;
        }
        let playing = matches!(status, Status::Playing | Status::Changing);
        let controls = info.Controls().ok()?;
        let timeline = progress
            .then(|| {
                let timeline = self.session.GetTimelineProperties().ok()?;
                let rate = if playing {
                    info.PlaybackRate()
                        .ok()
                        .and_then(|rate| rate.Value().ok())
                        .unwrap_or(1.0)
                } else {
                    0.0
                };
                let mut result = Timeline::new(
                    timeline.StartTime().ok()?.Duration,
                    timeline.EndTime().ok()?.Duration,
                    timeline.Position().ok()?.Duration,
                    timeline
                        .LastUpdatedTime()
                        .map(|time| timeline_age(time.UniversalTime, SystemTime::now()))
                        .unwrap_or_default(),
                    rate,
                )?;
                if status != Status::Changing
                    && controls.IsPlaybackPositionEnabled().unwrap_or(false)
                {
                    result.seek = SeekRange::new(
                        timeline.StartTime().ok()?.Duration,
                        timeline.EndTime().ok()?.Duration,
                        timeline.MinSeekTime().ok()?.Duration,
                        timeline.MaxSeekTime().ok()?.Duration,
                    );
                }
                Some(result)
            })
            .flatten();
        let shuffle = info
            .IsShuffleActive()
            .ok()
            .and_then(|value| value.Value().ok())
            .unwrap_or(false);
        let repeat = info
            .AutoRepeatMode()
            .ok()
            .and_then(|value| value.Value().ok())
            .map(RepeatMode::from_windows)
            .unwrap_or(RepeatMode::Off);
        Some(Track {
            generation,
            player: self.choice.id,
            players: Vec::new(),
            title: self.title.clone(),
            artist: self.artist.clone(),
            artwork: self.artwork.clone(),
            playing,
            timeline,
            previous: controls.IsPreviousEnabled().unwrap_or(false),
            next: controls.IsNextEnabled().unwrap_or(false),
            toggle: controls.IsPlayPauseToggleEnabled().unwrap_or(false)
                || if playing {
                    controls.IsPauseEnabled()
                } else {
                    controls.IsPlayEnabled()
                }
                .unwrap_or(false),
            shuffle,
            shuffle_enabled: controls.IsShuffleEnabled().unwrap_or(false),
            repeat,
            repeat_enabled: controls.IsRepeatEnabled().unwrap_or(false),
        })
    }

    fn command(&self, control: Control) {
        let operation = match control {
            Control::Shuffle => {
                let Ok(info) = self.session.GetPlaybackInfo() else {
                    return;
                };
                if !info
                    .Controls()
                    .and_then(|controls| controls.IsShuffleEnabled())
                    .unwrap_or(false)
                {
                    return;
                }
                let active = info
                    .IsShuffleActive()
                    .ok()
                    .and_then(|value| value.Value().ok())
                    .unwrap_or(false);
                self.session.TryChangeShuffleActiveAsync(!active)
            }
            Control::Previous => self.session.TrySkipPreviousAsync(),
            Control::Next => self.session.TrySkipNextAsync(),
            Control::PlayPause => {
                let Ok(info) = self.session.GetPlaybackInfo() else {
                    return;
                };
                if info
                    .Controls()
                    .and_then(|c| c.IsPlayPauseToggleEnabled())
                    .unwrap_or(false)
                {
                    self.session.TryTogglePlayPauseAsync()
                } else if info
                    .PlaybackStatus()
                    .is_ok_and(|status| matches!(status, Status::Playing | Status::Changing))
                {
                    self.session.TryPauseAsync()
                } else {
                    self.session.TryPlayAsync()
                }
            }
            Control::Repeat => {
                let Ok(info) = self.session.GetPlaybackInfo() else {
                    return;
                };
                if !info
                    .Controls()
                    .and_then(|controls| controls.IsRepeatEnabled())
                    .unwrap_or(false)
                {
                    return;
                }
                let mode = info
                    .AutoRepeatMode()
                    .ok()
                    .and_then(|value| value.Value().ok())
                    .map(RepeatMode::from_windows)
                    .unwrap_or(RepeatMode::Off);
                self.session
                    .TryChangeAutoRepeatModeAsync(mode.next().to_windows())
            }
        };
        if let Ok(operation) = operation {
            // Keep commands ordered even if the player acknowledges one slowly.
            let _ = complete(operation);
        }
    }
    fn seek(&self, fraction: f64) -> bool {
        // Revalidate capability and range on the media worker: both can change
        // during an advert or live stream without replacing the session.
        let position = (|| {
            let info = self.session.GetPlaybackInfo().ok()?;
            if info.PlaybackStatus().ok()? == Status::Changing {
                return None;
            }
            if !info.Controls().ok()?.IsPlaybackPositionEnabled().ok()? {
                return None;
            }
            let timeline = self.session.GetTimelineProperties().ok()?;
            SeekRange::new(
                timeline.StartTime().ok()?.Duration,
                timeline.EndTime().ok()?.Duration,
                timeline.MinSeekTime().ok()?.Duration,
                timeline.MaxSeekTime().ok()?.Duration,
            )?
            .position(fraction)
        })();
        position
            .and_then(|position| {
                self.session
                    .TryChangePlaybackPositionAsync(position)
                    .ok()
                    .and_then(complete)
            })
            .unwrap_or(false)
    }
}

impl Drop for Current {
    fn drop(&mut self) {
        if let Some(token) = self.track_event {
            let _ = self.session.RemoveMediaPropertiesChanged(token);
        }
        if let Some(token) = self.playback_event {
            let _ = self.session.RemovePlaybackInfoChanged(token);
        }
        if let Some(token) = self.timeline_event {
            let _ = self.session.RemoveTimelinePropertiesChanged(token);
        }
    }
}

fn session_is_live(manager: &Manager, session: &Session) -> bool {
    manager
        .GetSessions()
        .is_ok_and(|sessions| sessions.into_iter().any(|candidate| &candidate == session))
}

#[expect(
    clippy::too_many_arguments,
    reason = "Dedicated media worker loop owns SMTC and local library state"
)]
fn run(
    window: &AtomicIsize,
    message: u32,
    state: &Mutex<Option<Track>>,
    library: &Mutex<LibrarySnapshot>,
    events: &Events,
    inbox: &Receiver<()>,
    requests: &Requests,
    progress: &AtomicBool,
) {
    let manager = Manager::RequestAsync().ok().and_then(complete);
    let sessions_event = manager.as_ref().and_then(|manager| {
        let sessions = events.clone();
        manager
            .SessionsChanged(&TypedEventHandler::new(move |_, _| {
                sessions.mark(SESSION);
                Ok(())
            }))
            .ok()
    });
    let current_event = manager.as_ref().and_then(|manager| {
        let current_session = events.clone();
        manager
            .CurrentSessionChanged(&TypedEventHandler::new(move |_, _| {
                current_session.mark(SESSION);
                Ok(())
            }))
            .ok()
    });
    let mut players: Vec<Current> = Vec::new();
    let mut selection = Selection::default();
    let mut next_id = 0;
    let mut initialized = false;
    let mut generation: u64 = 0;

    let mut local_always_visible = false;
    let mut local_scanned = false;
    let mut local_folder_override: Option<String> = None;
    let mut local = LocalPlayer::new();
    let mut local_candidate = Candidate {
        id: LOCAL_PLAYER_ID,
        ..Default::default()
    };
    let mut scan_serial: u64 = 0;
    let (scan_tx, scan_rx) = mpsc::channel::<(u64, Option<PathBuf>, Vec<LocalSong>)>();

    let trigger_scan = |scan_serial: &mut u64,
                        local_scanned: &mut bool,
                        retry_on_empty: bool,
                        folder_override: Option<&str>,
                        local: &mut LocalPlayer,
                        events: &Events| {
        *scan_serial = scan_serial.wrapping_add(1);
        *local_scanned = true;
        let id = *scan_serial;
        let override_owned = folder_override.map(str::to_owned);
        local.set_scanning(local::resolve_music_folder(folder_override));
        let tx = scan_tx.clone();
        let wake = events.clone();
        let _ = thread::Builder::new()
            .name("muelle-music-scan".into())
            .spawn(move || {
                let (mut folder, mut songs) = local::discover_library(override_owned.as_deref());
                // At cold Windows boot, OneDrive or secondary drives may finish
                // mounting a few seconds after login: do one bounded retry if empty.
                if songs.is_empty() && retry_on_empty {
                    let _ = tx.send((id, folder.clone(), Vec::new()));
                    wake.mark(LOCAL);
                    thread::sleep(Duration::from_secs(4));
                    let retry = local::discover_library(override_owned.as_deref());
                    if !retry.1.is_empty() {
                        folder = retry.0;
                        songs = retry.1;
                    }
                }
                let _ = tx.send((id, folder, songs));
                wake.mark(LOCAL);
            });
    };

    let make_local_wake = || {
        let wake = events.clone();
        move || wake.mark(LOCAL)
    };

    events.mark(SESSION);
    while inbox.recv().is_ok() && window.load(Ordering::Acquire) != 0 {
        let dirty = events.dirty.swap(0, Ordering::AcqRel);
        let mut local_requested_focus = false;

        // 1. Drain completed background library scans.
        while let Ok((id, folder, songs)) = scan_rx.try_recv() {
            if id == scan_serial {
                local.apply_library(folder, songs);
            }
        }

        // 2. Drain local music configuration / playback commands.
        for cmd in requests.local.try_iter() {
            match cmd {
                LocalCommand::Configure {
                    always_visible,
                    folder,
                } => {
                    let folder_changed = local_folder_override != folder;
                    local_always_visible = always_visible;
                    local_folder_override = folder;
                    local.set_persist_enabled(always_visible);
                    if (folder_changed && (local_always_visible || local_scanned))
                        || (local_always_visible && !local_scanned)
                    {
                        let initial_boot_scan = !local_scanned && local_always_visible;
                        trigger_scan(
                            &mut scan_serial,
                            &mut local_scanned,
                            initial_boot_scan,
                            local_folder_override.as_deref(),
                            &mut local,
                            events,
                        );
                    }
                }
                LocalCommand::EnsureLoaded => {
                    if !local_scanned {
                        trigger_scan(
                            &mut scan_serial,
                            &mut local_scanned,
                            false,
                            local_folder_override.as_deref(),
                            &mut local,
                            events,
                        );
                    }
                }
                LocalCommand::Refresh => {
                    trigger_scan(
                        &mut scan_serial,
                        &mut local_scanned,
                        false,
                        local_folder_override.as_deref(),
                        &mut local,
                        events,
                    );
                }
                LocalCommand::PlaySong(id) => {
                    if local.play_song_by_id(id, make_local_wake()) {
                        let order = events.order.fetch_add(1, Ordering::AcqRel) + 1;
                        local_candidate.observe(true, local.is_playing(), order);
                        local_requested_focus = true;
                    }
                }
                LocalCommand::Pause => {
                    if local.is_playing() {
                        local.pause();
                        local_candidate.observe(
                            local_always_visible || local.has_loaded_song(),
                            false,
                            local_candidate.started,
                        );
                    }
                }
                LocalCommand::Save => {
                    local.save_state();
                }
                LocalCommand::Stop(ack) => {
                    local.stop_and_release();
                    local_candidate.observe(local_always_visible, false, local_candidate.started);
                    if let Some(done) = ack {
                        let _