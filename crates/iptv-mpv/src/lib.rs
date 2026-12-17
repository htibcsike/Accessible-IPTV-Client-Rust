//! libmpv playback engine, loaded at runtime (spec 0008).
//!
//! This crate is an FFI exception like `iptv-vlc`: it does not
//! forbid `unsafe_code`, because dlopen'd C calls are its whole
//! job. The surface stays small and every call is wrapped.
//!
//! libmpv is dlopen'd at first use so its absence never breaks
//! startup, and it is never bundled: the runtime comes from the
//! system (a Windows libmpv install, a distro package, Homebrew).
//! Without a window the engine is audio-only: the video
//! output is the null driver and no window is ever created.
//! Given a native parent window (Windows `wid` embedding, spec
//! 0008 section 7.1), libmpv renders video into that surface
//! while the app keeps owning layout, focus and input.
//!
//! One engine owns one libmpv client. Commands (`loadfile`,
//! `stop`, property writes) may be issued from any thread — the
//! app serializes them on its MPV ops worker, mirroring the VLC
//! transport — while a dedicated event thread reduces the native
//! event stream into the snapshot [`MpvEngine::state`] reads.

use std::ffi::{c_char, c_int, c_ulong, c_void, CStr, CString};
use std::sync::{Arc, Mutex};

use libloading::Library;

use iptv_core::playback::{StreamHeaders, DEFAULT_PLAYER_ACCEPT, DEFAULT_PLAYER_USER_AGENT};

type CreateFn = unsafe extern "C" fn() -> *mut c_void;
type InitializeFn = unsafe extern "C" fn(*mut c_void) -> c_int;
type TerminateDestroyFn = unsafe extern "C" fn(*mut c_void);
type SetStringFn = unsafe extern "C" fn(*mut c_void, *const c_char, *const c_char) -> c_int;
type SetPropertyFn = unsafe extern "C" fn(*mut c_void, *const c_char, c_int, *mut c_void) -> c_int;
type GetPropertyStringFn = unsafe extern "C" fn(*mut c_void, *const c_char) -> *mut c_char;
type FreeFn = unsafe extern "C" fn(*mut c_void);
type CommandFn = unsafe extern "C" fn(*mut c_void, *const *const c_char) -> c_int;
type WaitEventFn = unsafe extern "C" fn(*mut c_void, f64) -> *mut MpvEvent;
type ObservePropertyFn = unsafe extern "C" fn(*mut c_void, u64, *const c_char, c_int) -> c_int;
type ClientApiVersionFn = unsafe extern "C" fn() -> c_ulong;

/// `mpv_event` (client.h): the event id and error are plain
/// ints, then the reply userdata, then the event payload.
#[repr(C)]
struct MpvEvent {
    event_id: c_int,
    error: c_int,
    reply_userdata: u64,
    data: *mut c_void,
}

/// `mpv_event_property` (client.h).
#[repr(C)]
struct MpvEventProperty {
    name: *const c_char,
    format: c_int,
    data: *mut c_void,
}

/// The first two fields of `mpv_event_end_file` (client.h). The
/// struct grew more fields in later API versions; the reason and
/// error prefix has never moved.
#[repr(C)]
struct MpvEventEndFile {
    reason: c_int,
    error: c_int,
}

/// `mpv_node_list` (client.h).
#[repr(C)]
struct MpvNodeList {
    num: c_int,
    values: *mut MpvNode,
    keys: *mut *mut c_char,
}

/// `mpv_node` (client.h): a format tag plus a union the size of
/// its largest member (a pointer).
#[repr(C)]
struct MpvNode {
    value: NodeValue,
    format: c_int,
}

#[repr(C)]
union NodeValue {
    text: *mut c_char,
    list: *mut MpvNodeList,
}

// Event ids (client.h) this engine consumes.
const EVENT_SHUTDOWN: c_int = 1;
const EVENT_START_FILE: c_int = 6;
const EVENT_END_FILE: c_int = 7;
const EVENT_PLAYBACK_RESTART: c_int = 21;
const EVENT_PROPERTY_CHANGE: c_int = 22;

// `mpv_end_file_reason` values (client.h).
const END_REASON_EOF: c_int = 0;
const END_REASON_STOP: c_int = 1;
const END_REASON_QUIT: c_int = 2;
const END_REASON_ERROR: c_int = 3;
const END_REASON_REDIRECT: c_int = 4;

// Property formats (client.h).
const FORMAT_FLAG: c_int = 3;
const FORMAT_STRING: c_int = 1;
const FORMAT_NODE: c_int = 6;
const FORMAT_NODE_ARRAY: c_int = 7;

/// Whether this build offers the MPV engine at all. The first
/// slice is Windows-only (spec 0008, Brandon's scope answer):
/// elsewhere the setting is visible but the backend reports
/// itself unavailable, and [`MpvEngine::new`] fails with
/// [`MpvLoadError::Unavailable`] before any library is touched.
#[must_use]
pub fn platform_supported() -> bool {
    cfg!(windows)
}

/// Whether a libmpv library can be loaded on this machine and
/// this build offers the engine. Cheap enough for a menu or a
/// diagnostic; the engine constructor is the real check.
#[must_use]
pub fn is_available() -> bool {
    platform_supported() && load_library().is_ok()
}

/// Why an MPV load could not happen, classified the way spec
/// 0008 section 4.2 requires: the app treats `Unavailable` and
/// `Incompatible` as terminal (no retry can fix them) and
/// `Native` as an ordinary stream-level failure. The strings are
/// sanitized: library loader text and native error codes only,
/// never provider data or header values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MpvLoadError {
    /// No usable libmpv: wrong platform for this slice, or the
    /// library is not installed.
    Unavailable(String),
    /// A libmpv was found but cannot serve: wrong client API
    /// major version, or a mandatory symbol is missing.
    Incompatible(String),
    /// The client or a command failed natively (creation,
    /// initialization, or a refused `loadfile`).
    Native(String),
}

impl MpvLoadError {
    /// The user-facing one-line form of this failure.
    #[must_use]
    pub fn message(&self) -> String {
        match self {
            Self::Unavailable(detail) => format!("MPV is not available: {detail}"),
            Self::Incompatible(detail) => {
                format!("The installed libmpv is not compatible: {detail}")
            }
            Self::Native(detail) => detail.clone(),
        }
    }

    /// Terminal failures cannot be fixed by retrying the same
    /// request: the library is absent or unusable.
    #[must_use]
    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Unavailable(_) | Self::Incompatible(_))
    }
}

impl std::fmt::Display for MpvLoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message())
    }
}

impl std::error::Error for MpvLoadError {}

/// Engine states, mirroring [`iptv_vlc::VlcState`]'s vocabulary
/// so the app can poll both engines the same way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MpvState {
    Nothing,
    Opening,
    Buffering,
    Playing,
    Paused,
    Stopped,
    Ended,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Idle,
    Opening,
    Buffering,
    Playing,
    Paused,
    Stopped,
    Ended,
    Error,
}

/// The event thread's reduction of the native event stream.
/// Pure data plus pure transitions, so the mapping from libmpv
/// events to engine states is unit-testable without a runtime.
#[derive(Debug, Clone)]
struct Snapshot {
    phase: Phase,
    paused: bool,
    buffering: bool,
    restarted: bool,
    error: Option<String>,
}

impl Snapshot {
    fn new() -> Self {
        Self {
            phase: Phase::Idle,
            paused: false,
            buffering: false,
            restarted: false,
            error: None,
        }
    }

    fn state(&self) -> MpvState {
        match self.phase {
            Phase::Idle => MpvState::Nothing,
            Phase::Opening => MpvState::Opening,
            Phase::Buffering => MpvState::Buffering,
            Phase::Playing => MpvState::Playing,
            Phase::Paused => MpvState::Paused,
            Phase::Stopped => MpvState::Stopped,
            Phase::Ended => MpvState::Ended,
            Phase::Error => MpvState::Error,
        }
    }

    /// The phase the observed flags imply for a live file.
    fn live_phase(&self) -> Phase {
        if self.paused {
            Phase::Paused
        } else if self.buffering {
            Phase::Buffering
        } else if self.restarted {
            Phase::Playing
        } else {
            Phase::Opening
        }
    }

    /// A new load was issued (by us, or announced by the event
    /// stream): forget the previous file completely.
    fn load_started(&mut self) {
        self.phase = Phase::Opening;
        self.paused = false;
        self.buffering = false;
        self.restarted = false;
        self.error = None;
    }

    /// Playback actually (re)started: the first confirmed-start
    /// signal, never implied by command acceptance.
    fn playback_restarted(&mut self) {
        self.restarted = true;
        self.phase = self.live_phase();
    }

    fn end_file(&mut self, reason: c_int, error_code: c_int) {
        // A redirect hands over to a new START_FILE; nothing
        // about the current phase changes yet.
        if reason == END_REASON_REDIRECT {
            return;
        }
        match reason {
            END_REASON_EOF => self.phase = Phase::Ended,
            END_REASON_STOP | END_REASON_QUIT => self.phase = Phase::Stopped,
            END_REASON_ERROR => {
                self.phase = Phase::Error;
                self.error = Some(format!(
                    "MPV stopped with an error (native code {error_code})."
                ));
            }
            _ => {}
        }
    }

    fn property_changed(&mut self, name: &str, flag: bool) {
        match name {
            "pause" => self.paused = flag,
            "paused-for-cache" => self.buffering = flag,
            _ => return,
        }
        if !matches!(
            self.phase,
            Phase::Idle | Phase::Stopped | Phase::Ended | Phase::Error
        ) {
            self.phase = self.live_phase();
        }
    }

    fn shutdown(&mut self) {
        if !matches!(self.phase, Phase::Ended | Phase::Error) {
            self.phase = Phase::Stopped;
        }
    }
}

struct Functions {
    create: CreateFn,
    initialize: InitializeFn,
    terminate_destroy: TerminateDestroyFn,
    set_option_string: SetStringFn,
    set_property_string: SetStringFn,
    set_property: SetPropertyFn,
    get_property_string: GetPropertyStringFn,
    free: FreeFn,
    command: CommandFn,
    wait_event: WaitEventFn,
    observe_property: ObservePropertyFn,
    client_api_version: ClientApiVersionFn,
}

impl Functions {
    /// Load every symbol the engine needs. All are mandatory:
    /// a libmpv missing any of them is not one this build can
    /// drive, reported as [`MpvLoadError::Incompatible`].
    fn load(lib: &Library) -> Result<Self, MpvLoadError> {
        macro_rules! sym {
            ($name:expr, $ty:ty) => {
                *unsafe { lib.get::<$ty>($name) }.map_err(|e| {
                    MpvLoadError::Incompatible(format!(
                        "libmpv symbol {}: {e}",
                        String::from_utf8_lossy($name)
                    ))
                })?
            };
        }
        Ok(Self {
            create: sym!(b"mpv_create", CreateFn),
            initialize: sym!(b"mpv_initialize", InitializeFn),
            terminate_destroy: sym!(b"mpv_terminate_destroy", TerminateDestroyFn),
            set_option_string: sym!(b"mpv_set_option_string", SetStringFn),
            set_property_string: sym!(b"mpv_set_property_string", SetStringFn),
            set_property: sym!(b"mpv_set_property", SetPropertyFn),
            get_property_string: sym!(b"mpv_get_property_string", GetPropertyStringFn),
            free: sym!(b"mpv_free", FreeFn),
            command: sym!(b"mpv_command", CommandFn),
            wait_event: sym!(b"mpv_wait_event", WaitEventFn),
            observe_property: sym!(b"mpv_observe_property", ObservePropertyFn),
            client_api_version: sym!(b"mpv_client_api_version", ClientApiVersionFn),
        })
    }
}

/// The directory the running executable lives in, when known.
fn exe_dir() -> Option<std::path::PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(std::path::Path::to_path_buf))
}

/// Candidate library paths, most specific first, mirroring the
/// VLC loader's shape: a copy beside the executable wins, then
/// the OS loader's own search (which does not consult playlist
/// or working-directory paths we control), then the well-known
/// package locations on macOS.
fn library_candidates() -> Vec<String> {
    candidates_from(exe_dir().as_deref())
}

fn candidates_from(dir: Option<&std::path::Path>) -> Vec<String> {
    let names: &[&str] = if cfg!(windows) {
        &["libmpv-2.dll", "libmpv.dll"]
    } else if cfg!(target_os = "macos") {
        &["libmpv.dylib"]
    } else {
        &["libmpv.so.2", "libmpv.so.1", "libmpv.so"]
    };
    let mut out: Vec<String> = Vec::new();
    if let Some(dir) = dir {
        for name in names {
            out.push(dir.join(name).to_string_lossy().into_owned());
        }
    }
    out.extend(names.iter().map(|name| (*name).to_string()));
    if cfg!(target_os = "macos") {
        out.push("/opt/homebrew/lib/libmpv.dylib".to_string());
        out.push("/usr/local/lib/libmpv.dylib".to_string());
    }
    out
}

fn load_library() -> Result<Library, MpvLoadError> {
    let mut last = String::new();
    for name in library_candidates() {
        match unsafe { Library::new(&name) } {
            Ok(lib) => return Ok(lib),
            Err(error) => last = format!("{name}: {error}"),
        }
    }
    Err(MpvLoadError::Unavailable(format!(
        "the libmpv library could not be loaded ({last})"
    )))
}

/// Deterministic base options set before initialization
/// (spec 0008 section 6.1): no user configuration or scripts,
/// no native key handling, no terminal — the app owns every
/// input. `volume-max` matches the app's 0–200 slider so the
/// boost range behaves like the VLC engine's.
const BASE_OPTIONS: [(&str, &str); 8] = [
    ("config", "no"),
    ("load-scripts", "no"),
    ("osc", "no"),
    ("input-default-bindings", "no"),
    ("input-vo-keyboard", "no"),
    ("terminal", "no"),
    ("idle", "yes"),
    ("volume-max", "200"),
];

/// The full option set for one client: the deterministic base
/// plus the video arrangement. With a native parent window the
/// client embeds into it (`wid`, spec 0008 section 7.1) and the
/// default video output renders there; without one the video
/// output is the null driver, so no window is ever created and
/// the engine is audio-only. A zero handle is no handle:
/// `wid=0` has platform-specific effects and is never passed
/// through.
fn init_options(window: Option<usize>) -> Vec<(String, String)> {
    let mut options: Vec<(String, String)> = BASE_OPTIONS
        .iter()
        .map(|(name, value)| ((*name).to_string(), (*value).to_string()))
        .collect();
    match window {
        Some(handle) if handle != 0 => {
            options.push(("wid".to_string(), handle.to_string()));
        }
        _ => options.push(("vo".to_string(), "null".to_string())),
    }
    options
}

/// The header lines for one load, as `Name: value` strings for
/// the `http-header-fields` node list. The user agent travels
/// separately (see [`user_agent`]): mpv takes it as its own
/// property. Values are never logged anywhere in this crate.
fn header_list(headers: &StreamHeaders) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for name in ["Referer", "Cookie", "Origin", "Authorization"] {
        if let Some(value) = headers.get(name) {
            out.push(format!("{name}: {value}"));
        }
    }
    out.push(format!(
        "Accept: {}",
        headers.get("Accept").unwrap_or(DEFAULT_PLAYER_ACCEPT)
    ));
    for name in ["X-Forwarded-For", "Range"] {
        if let Some(value) = headers.get(name) {
            out.push(format!("{name}: {value}"));
        }
    }
    out.extend(headers.extra.iter().cloned());
    out
}

/// The user agent for one load: the stream's own, or the shared
/// player default, exactly as the VLC engine sends it.
fn user_agent(headers: &StreamHeaders) -> &str {
    headers
        .get("User-Agent")
        .unwrap_or(DEFAULT_PLAYER_USER_AGENT)
}

/// A loaded libmpv client with its event thread. The handles
/// live behind an `Arc`: transport operations run on the app's
/// serialized MPV ops worker while state reads happen wherever
/// the caller is. The raw handle never leaves this crate.
#[derive(Clone)]
pub struct MpvEngine {
    inner: Arc<EngineInner>,
}

struct EngineInner {
    _lib: Library,
    ctx: *mut c_void,
    fns: Functions,
    snapshot: Arc<Mutex<Snapshot>>,
    event_thread: Mutex<Option<std::thread::JoinHandle<()>>>,
    embedded_window: Option<usize>,
}

unsafe impl Send for EngineInner {}
unsafe impl Sync for EngineInner {}

impl Drop for EngineInner {
    fn drop(&mut self) {
        // `mpv_terminate_destroy` wakes the event thread with a
        // SHUTDOWN event; join it before the library drops so no
        // call can land in unloaded code.
        unsafe { (self.fns.terminate_destroy)(self.ctx) };
        if let Some(handle) = self
            .event_thread
            .lock()
            .ok()
            .and_then(|mut slot| slot.take())
        {
            let _ = handle.join();
        }
    }
}

/// Reduce native events into the snapshot until SHUTDOWN. Event
/// payloads are copied out before the next `mpv_wait_event`
/// call, as the API requires.
fn event_loop(ctx: *mut c_void, wait_event: WaitEventFn, snapshot: &Arc<Mutex<Snapshot>>) {
    loop {
        let event = unsafe { wait_event(ctx, -1.0) };
        if event.is_null() {
            continue;
        }
        let (event_id, data) = unsafe { ((*event).event_id, (*event).data) };
        let Ok(mut snap) = snapshot.lock() else {
            return;
        };
        match event_id {
            EVENT_SHUTDOWN => {
                snap.shutdown();
                return;
            }
            EVENT_START_FILE => snap.load_started(),
            EVENT_PLAYBACK_RESTART => snap.playback_restarted(),
            EVENT_END_FILE => {
                let (reason, error) = if data.is_null() {
                    (END_REASON_STOP, 0)
                } else {
                    let end = unsafe { &*(data.cast::<MpvEventEndFile>()) };
                    (end.reason, end.error)
                };
                snap.end_file(reason, error);
            }
            EVENT_PROPERTY_CHANGE if !data.is_null() => {
                let property = unsafe { &*(data.cast::<MpvEventProperty>()) };
                if property.format == FORMAT_FLAG && !property.name.is_null() {
                    let name = unsafe { CStr::from_ptr(property.name) }
                        .to_string_lossy()
                        .into_owned();
                    let flag = !property.data.is_null()
                        && unsafe { *(property.data.cast::<c_int>()) } != 0;
                    snap.property_changed(&name, flag);
                }
            }
            _ => {}
        }
    }
}

// The engine's command methods report success as a bool or a
// unit result that callers may legitimately ignore
// (fire-and-forget transport control), so `must_use` does not
// apply to them.
#[allow(clippy::must_use_candidate)]
impl MpvEngine {
    /// Load libmpv and create and initialize a client.
    ///
    /// `window` is the native parent surface for embedded video
    /// (a Windows HWND as an address, the surface the VLC engine
    /// renders into); `None` — or a zero handle — keeps the
    /// engine audio-only. The handle must be realized and must
    /// outlive the engine: `wid` is fixed at initialization, so
    /// a different surface needs a new engine.
    ///
    /// # Errors
    /// [`MpvLoadError::Unavailable`] when this build does not
    /// offer the engine or no library loads,
    /// [`MpvLoadError::Incompatible`] for a wrong API version or
    /// a missing mandatory symbol, and [`MpvLoadError::Native`]
    /// when client creation or initialization fails.
    pub fn new(window: Option<usize>) -> Result<Self, MpvLoadError> {
        if !platform_supported() {
            return Err(MpvLoadError::Unavailable(
                "the MPV engine is available on Windows only in this version.".to_string(),
            ));
        }
        let lib = load_library()?;
        let fns = Functions::load(&lib)?;
        let version = unsafe { (fns.client_api_version)() };
        let major = version >> 16;
        if major != 2 {
            return Err(MpvLoadError::Incompatible(format!(
                "client API {major}.x, need 2.x"
            )));
        }
        let ctx = unsafe { (fns.create)() };
        if ctx.is_null() {
            return Err(MpvLoadError::Native(
                "libmpv could not create a client.".to_string(),
            ));
        }
        // From here the client exists: every failure path must
        // destroy it before returning.
        let fail = |fns: &Functions, message: String| -> MpvLoadError {
            unsafe { (fns.terminate_destroy)(ctx) };
            MpvLoadError::Native(message)
        };
        let window = window.filter(|handle| *handle != 0);
        for (name, value) in init_options(window) {
            let Ok(c_name) = CString::new(name.as_str()) else {
                continue;
            };
            let Ok(c_value) = CString::new(value.as_str()) else {
                continue;
            };
            if unsafe { (fns.set_option_string)(ctx, c_name.as_ptr(), c_value.as_ptr()) } < 0 {
                return Err(fail(&fns, format!("libmpv rejected the {name} option.")));
            }
        }
        let rc = unsafe { (fns.initialize)(ctx) };
        if rc < 0 {
            return Err(fail(
                &fns,
                format!("libmpv initialization failed (native code {rc})."),
            ));
        }
        // Property observation drives the Paused and Buffering
        // states. Best effort: without it the engine still
        // reports start, stop, end and error faithfully.
        for name in ["pause", "paused-for-cache"] {
            if let Ok(c_name) = CString::new(name) {
                unsafe {
                    (fns.observe_property)(ctx, 0, c_name.as_ptr(), FORMAT_FLAG);
                }
            }
        }
        let snapshot = Arc::new(Mutex::new(Snapshot::new()));
        let event_thread = {
            let snap = Arc::clone(&snapshot);
            let wait_event = fns.wait_event;
            // The raw handle crosses as an integer: the client
            // outlives the thread because `EngineInner::drop`
            // destroys the client (which wakes the thread with
            // SHUTDOWN) and joins it before returning.
            let ctx_addr = ctx as usize;
            std::thread::spawn(move || event_loop(ctx_addr as *mut c_void, wait_event, &snap))
        };
        Ok(Self {
            inner: Arc::new(EngineInner {
                _lib: lib,
                ctx,
                fns,
                snapshot,
                event_thread: Mutex::new(Some(event_thread)),
                embedded_window: window,
            }),
        })
    }

    /// The native window this engine embeds video into, when it
    /// was created with one. The app compares it against the
    /// surface a new load wants and recreates the engine when
    /// they differ, because `wid` is fixed at initialization.
    #[must_use]
    pub fn embedded_window(&self) -> Option<usize> {
        self.inner.embedded_window
    }

    /// Load and play a URL with the stream's headers. Command
    /// acceptance is all this reports; confirmed start arrives
    /// through [`MpvEngine::state`], like the VLC engine.
    ///
    /// # Errors
    /// [`MpvLoadError::Native`] when the URL cannot be marshaled
    /// or libmpv refuses the load command.
    pub fn play_url(&self, url: &str, headers: &StreamHeaders) -> Result<(), MpvLoadError> {
        let c_url = CString::new(url)
            .map_err(|_| MpvLoadError::Native("URL contains a NUL byte.".into()))?;
        if let Ok(mut snap) = self.inner.snapshot.lock() {
            snap.load_started();
        }
        self.set_string_property("user-agent", user_agent(headers));
        self.set_header_fields(&header_list(headers));
        let args: [*const c_char; 4] = [
            c"loadfile".as_ptr(),
            c_url.as_ptr(),
            c"replace".as_ptr(),
            std::ptr::null(),
        ];
        let rc = unsafe { (self.inner.fns.command)(self.inner.ctx, args.as_ptr()) };
        if rc < 0 {
            if let Ok(mut snap) = self.inner.snapshot.lock() {
                snap.shutdown();
            }
            return Err(MpvLoadError::Native(format!(
                "MPV refused to load the stream (native code {rc})."
            )));
        }
        Ok(())
    }

    /// Stop playback. The end of the file is confirmed through
    /// the event stream; this is the ordered command only.
    pub fn stop(&self) {
        let args: [*const c_char; 2] = [c"stop".as_ptr(), std::ptr::null()];
        unsafe {
            (self.inner.fns.command)(self.inner.ctx, args.as_ptr());
        }
    }

    /// Set the absolute paused state (never a toggle against
    /// possibly stale native state, per spec 0008 section 4.2).
    pub fn set_paused(&self, paused: bool) {
        self.set_string_property("pause", if paused { "yes" } else { "no" });
    }

    /// Set the volume as a percentage, 0–200 like the app's
    /// slider (the engine's `volume-max` is raised to match at
    /// initialization).
    pub fn set_volume(&self, percent: i32) {
        let clamped = percent.clamp(0, 200);
        self.set_string_property("volume", &clamped.to_string());
    }

    /// Set the mute state; whether libmpv accepted it.
    pub fn set_mute(&self, muted: bool) -> bool {
        self.set_string_property("mute", if muted { "yes" } else { "no" }) == 0
    }

    /// Seek to an absolute position in milliseconds (the resume
    /// path; the interactive seek controls are a later slice).
    pub fn set_position_ms(&self, ms: i64) {
        #[allow(clippy::cast_precision_loss)] // ms to f64 seconds, as the VLC path does
        let seconds = ms as f64 / 1000.0;
        self.set_string_property("time-pos", &format!("{seconds:.3}"));
    }

    /// The current playback position in milliseconds, or -1
    /// when no position is known.
    #[must_use]
    pub fn time_pos_ms(&self) -> i64 {
        self.property_seconds("time-pos")
    }

    /// The current media duration in milliseconds, or -1 when
    /// unknown (live streams report none).
    #[must_use]
    pub fn duration_ms(&self) -> i64 {
        self.property_seconds("duration")
    }

    /// The engine's current state, reduced from its event
    /// stream by the event thread.
    #[must_use]
    pub fn state(&self) -> MpvState {
        self.inner
            .snapshot
            .lock()
            .map_or(MpvState::Nothing, |snap| snap.state())
    }

    /// The sanitized detail recorded with the Error state.
    #[must_use]
    pub fn error_detail(&self) -> Option<String> {
        self.inner
            .snapshot
            .lock()
            .ok()
            .and_then(|snap| snap.error.clone())
    }

    /// Write a string property, returning the native result
    /// code. Option-style properties parse the string in the
    /// core, so numbers and flags go through here too.
    fn set_string_property(&self, name: &str, value: &str) -> c_int {
        let (Ok(c_name), Ok(c_value)) = (CString::new(name), CString::new(value)) else {
            return -1;
        };
        unsafe {
            (self.inner.fns.set_property_string)(self.inner.ctx, c_name.as_ptr(), c_value.as_ptr())
        }
    }

    /// Write `http-header-fields` as a node array, so header
    /// values containing commas (cookies, dates) survive intact
    /// — the string form of the option is comma-split by the
    /// core and would corrupt them.
    fn set_header_fields(&self, fields: &[String]) {
        let Ok(c_name) = CString::new("http-header-fields") else {
            return;
        };
        let Ok(c_strings): Result<Vec<CString>, _> = fields
            .iter()
            .map(|field| CString::new(field.as_str()))
            .collect()
        else {
            return;
        };
        let mut nodes: Vec<MpvNode> = c_strings
            .iter()
            .map(|text| MpvNode {
                value: NodeValue {
                    text: text.as_ptr().cast_mut(),
                },
                format: FORMAT_STRING,
            })
            .collect();
        let mut list = MpvNodeList {
            num: c_int::try_from(nodes.len()).unwrap_or(0),
            values: nodes.as_mut_ptr(),
            keys: std::ptr::null_mut(),
        };
        let mut top = MpvNode {
            value: NodeValue {
                list: &raw mut list,
            },
            format: FORMAT_NODE_ARRAY,
        };
        unsafe {
            (self.inner.fns.set_property)(
                self.inner.ctx,
                c_name.as_ptr(),
                FORMAT_NODE,
                std::ptr::addr_of_mut!(top).cast::<c_void>(),
            );
        }
    }

    /// Read a property as owned text, or `None` when libmpv
    /// has no value for it.
    fn property_string(&self, name: &str) -> Option<String> {
        let c_name = CString::new(name).ok()?;
        let raw = unsafe { (self.inner.fns.get_property_string)(self.inner.ctx, c_name.as_ptr()) };
        if raw.is_null() {
            return None;
        }
        let text = unsafe { CStr::from_ptr(raw) }
            .to_string_lossy()
            .into_owned();
        unsafe { (self.inner.fns.free)(raw.cast::<c_void>()) };
        Some(text)
    }

    /// Read a seconds-valued property as milliseconds.
    fn property_seconds(&self, name: &str) -> i64 {
        self.property_string(name).map_or(-1, |text| {
            text.parse::<f64>().map_or(-1, |seconds| {
                #[allow(clippy::cast_possible_truncation)] // a media position fits an i64 of ms
                let ms = (seconds * 1000.0) as i64;
                ms
            })
        })
    }

    /// The decoded video size (width, height) in pixels, when a
    /// video track is decoded and its parameters are known.
    #[must_use]
    pub fn video_dimensions(&self) -> Option<(i64, i64)> {
        let width = self
            .property_string("video-params/w")?
            .parse::<i64>()
            .ok()?;
        let height = self
            .property_string("video-params/h")?
            .parse::<i64>()
            .ok()?;
        (width > 0 && height > 0).then_some((width, height))
    }

    /// The name of the video output driver in use
    /// (`current-vo`), for diagnostics.
    #[must_use]
    pub fn current_vo(&self) -> Option<String> {
        self.property_string("current-vo")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers_with(pairs: &[(&str, &str)]) -> StreamHeaders {
        let mut headers = StreamHeaders::default();
        for (name, value) in pairs {
            headers
                .entries
                .push(((*name).to_string(), (*value).to_string()));
        }
        headers
    }

    #[test]
    fn candidates_put_the_exe_dir_first() {
        let dir = std::path::Path::new("/opt/app");
        let candidates = candidates_from(Some(dir));
        assert!(candidates[0].starts_with("/opt/app"));
        assert!(candidates.len() >= 2);
        let bare = candidates_from(None);
        assert!(!bare.is_empty());
        assert!(
            !bare[0].starts_with('/'),
            "without an exe dir the bare loader names come first: {bare:?}"
        );
    }

    #[test]
    fn header_list_carries_the_vlc_set_without_the_user_agent() {
        let headers = headers_with(&[
            ("User-Agent", "Agent/1.0"),
            ("Referer", "https://example.com/"),
            ("Cookie", "session=abc, def"),
            ("Authorization", "Bearer token"),
        ]);
        let list = header_list(&headers);
        assert!(list.contains(&"Referer: https://example.com/".to_string()));
        assert!(list.contains(&"Cookie: session=abc, def".to_string()));
        assert!(list.contains(&"Authorization: Bearer token".to_string()));
        assert!(
            list.iter().any(|line| line.starts_with("Accept: ")),
            "the shared default Accept is always sent: {list:?}"
        );
        assert!(
            list.iter().all(|line| !line.starts_with("User-Agent:")),
            "the user agent is a property, not a header line: {list:?}"
        );
        assert_eq!(user_agent(&headers), "Agent/1.0");
        assert_eq!(
            user_agent(&StreamHeaders::default()),
            DEFAULT_PLAYER_USER_AGENT
        );
    }

    #[test]
    fn header_list_keeps_extra_lines_verbatim() {
        let mut headers = headers_with(&[]);
        headers.extra.push("X-Custom: one, two".to_string());
        assert!(header_list(&headers).contains(&"X-Custom: one, two".to_string()));
    }

    #[test]
    fn snapshot_walks_the_play_lifecycle() {
        let mut snap = Snapshot::new();
        assert_eq!(snap.state(), MpvState::Nothing);
        snap.load_started();
        assert_eq!(snap.state(), MpvState::Opening);
        snap.playback_restarted();
        assert_eq!(snap.state(), MpvState::Playing);
        snap.property_changed("paused-for-cache", true);
        assert_eq!(snap.state(), MpvState::Buffering);
        snap.property_changed("paused-for-cache", false);
        assert_eq!(snap.state(), MpvState::Playing);
        snap.property_changed("pause", true);
        assert_eq!(snap.state(), MpvState::Paused);
        snap.property_changed("pause", false);
        assert_eq!(snap.state(), MpvState::Playing);
        snap.end_file(END_REASON_EOF, 0);
        assert_eq!(snap.state(), MpvState::Ended);
    }

    #[test]
    fn snapshot_stop_and_error_are_distinct() {
        let mut snap = Snapshot::new();
        snap.load_started();
        snap.playback_restarted();
        snap.end_file(END_REASON_STOP, 0);
        assert_eq!(snap.state(), MpvState::Stopped);

        let mut snap = Snapshot::new();
        snap.load_started();
        snap.end_file(END_REASON_ERROR, -13);
        assert_eq!(snap.state(), MpvState::Error);
        assert!(snap
            .error
            .as_deref()
            .is_some_and(|text| text.contains("-13")));
    }

    #[test]
    fn snapshot_redirect_and_new_load_reset() {
        let mut snap = Snapshot::new();
        snap.load_started();
        snap.playback_restarted();
        snap.end_file(END_REASON_REDIRECT, 0);
        assert_eq!(snap.state(), MpvState::Playing);
        snap.load_started();
        assert_eq!(snap.state(), MpvState::Opening);
        assert!(snap.error.is_none());
    }

    #[test]
    fn snapshot_pause_during_opening_reports_paused() {
        let mut snap = Snapshot::new();
        snap.load_started();
        snap.property_changed("pause", true);
        assert_eq!(snap.state(), MpvState::Paused);
        snap.playback_restarted();
        assert_eq!(snap.state(), MpvState::Paused);
        snap.property_changed("pause", false);
        assert_eq!(snap.state(), MpvState::Playing);
    }

    #[test]
    fn error_classification_matches_the_app_contract() {
        assert!(MpvLoadError::Unavailable("x".into()).is_terminal());
        assert!(MpvLoadError::Incompatible("x".into()).is_terminal());
        assert!(!MpvLoadError::Native("x".into()).is_terminal());
        assert!(MpvLoadError::Unavailable("gone".into())
            .message()
            .contains("gone"));
    }

    #[cfg(not(windows))]
    #[test]
    fn new_is_unavailable_off_windows() {
        assert!(!platform_supported());
        let Err(error) = MpvEngine::new(None) else {
            panic!("the MPV engine must not construct off Windows in this slice");
        };
        assert!(matches!(error, MpvLoadError::Unavailable(_)));
        assert!(error.is_terminal());
    }

    #[test]
    fn init_options_embed_only_with_a_real_handle() {
        let embedded = init_options(Some(4242));
        assert!(embedded.iter().any(|(n, v)| n == "wid" && v == "4242"));
        assert!(!embedded.iter().any(|(n, v)| n == "vo" && v == "null"));
        for window in [None, Some(0)] {
            let plain = init_options(window);
            assert!(plain.iter().any(|(n, v)| n == "vo" && v == "null"));
            assert!(!plain.iter().any(|(n, _)| n == "wid"));
        }
    }
}
