//! libmpv playback engine, loaded at runtime (spec 0008).
//!
//! This crate is an FFI exception like `iptv-vlc`: it does not
//! forbid `unsafe_code`, because dlopen'd C calls are its whole
//! job. The surface stays small and every call is wrapped.
//!
//! libmpv is dlopen'd at first use so its absence never breaks
//! startup, and it is never bundled: the runtime comes from the
//! system (a Windows libmpv install, a distro package, Homebrew).
//! Without a surface the engine is audio-only: the video
//! output is the null driver and no window is ever created.
//! Video reaches the app's player window three ways, chosen by
//! the app per platform (spec 0008 section 7.1): `wid`
//! embedding into a native parent window (Windows HWND; an X11
//! window under Linux/X11), and the libmpv render API (macOS,
//! and Linux under Wayland, where `wid` cannot work). The
//! render API runs in its software form (`MPV_RENDER_API_TYPE_SW`,
//! `vo=libmpv`): libmpv renders frames into memory the app
//! owns and blits onto its video panel. The OpenGL form of the
//! render API is not usable with the libmpv builds those
//! platforms ship (Homebrew's macOS libmpv has no OpenGL at
//! all: `gpu-api=opengl` is rejected and an OpenGL render
//! context crashes), so software rendering is the mechanism
//! that actually works there. In every case the app keeps
//! owning layout, focus and input.
//!
//! One engine owns one libmpv client. Commands (`loadfile`,
//! `stop`, property writes) may be issued from any thread — the
//! app serializes them on its MPV ops worker, mirroring the VLC
//! transport — while a dedicated event thread reduces the native
//! event stream into the snapshot [`MpvEngine::state`] reads.

use std::ffi::{c_char, c_int, c_ulong, c_void, CStr, CString};
use std::sync::{Arc, Mutex};

use libloading::Library;

use iptv_core::equalizer::EqualizerSettings;
use iptv_core::playback::{StreamHeaders, DEFAULT_PLAYER_ACCEPT, DEFAULT_PLAYER_USER_AGENT};

type CreateFn = unsafe extern "C" fn() -> *mut c_void;
type InitializeFn = unsafe extern "C" fn(*mut c_void) -> c_int;
type TerminateDestroyFn = unsafe extern "C" fn(*mut c_void);
type SetStringFn = unsafe extern "C" fn(*mut c_void, *const c_char, *const c_char) -> c_int;
type SetPropertyFn = unsafe extern "C" fn(*mut c_void, *const c_char, c_int, *mut c_void) -> c_int;
type GetPropertyFn = unsafe extern "C" fn(*mut c_void, *const c_char, c_int, *mut c_void) -> c_int;
type FreeNodeContentsFn = unsafe extern "C" fn(*mut MpvNode);
type GetPropertyStringFn = unsafe extern "C" fn(*mut c_void, *const c_char) -> *mut c_char;
type FreeFn = unsafe extern "C" fn(*mut c_void);
type CommandFn = unsafe extern "C" fn(*mut c_void, *const *const c_char) -> c_int;
type WaitEventFn = unsafe extern "C" fn(*mut c_void, f64) -> *mut MpvEvent;
type ObservePropertyFn = unsafe extern "C" fn(*mut c_void, u64, *const c_char, c_int) -> c_int;
type ClientApiVersionFn = unsafe extern "C" fn() -> c_ulong;
type RenderContextCreateFn =
    unsafe extern "C" fn(*mut *mut c_void, *mut c_void, *mut RenderParam) -> c_int;
type RenderContextFreeFn = unsafe extern "C" fn(*mut c_void);
type RenderContextRenderFn = unsafe extern "C" fn(*mut c_void, *mut RenderParam) -> c_int;
type RenderContextUpdateFn = unsafe extern "C" fn(*mut c_void) -> u64;
type RenderSetUpdateCallbackFn =
    unsafe extern "C" fn(*mut c_void, RenderUpdateCallback, *mut c_void);
type RenderUpdateCallback = extern "C" fn(*mut c_void);

/// `mpv_render_param` (render.h): a type tag plus an untyped
/// payload pointer, in a zero-type-terminated array.
#[repr(C)]
struct RenderParam {
    param_type: c_int,
    data: *mut c_void,
}

// `mpv_render_param_type` values (render.h) this engine uses.
const RENDER_PARAM_INVALID: c_int = 0;
const RENDER_PARAM_API_TYPE: c_int = 1;
const RENDER_PARAM_SW_SIZE: c_int = 17;
const RENDER_PARAM_SW_FORMAT: c_int = 18;
const RENDER_PARAM_SW_STRIDE: c_int = 19;
const RENDER_PARAM_SW_POINTER: c_int = 20;

/// `MPV_RENDER_API_TYPE_SW` (render.h): the software renderer.
const RENDER_API_TYPE_SW: &[u8] = b"sw\0";

/// The software renderer's pixel format: one byte each of red,
/// green, blue and alpha per pixel, in that order in memory,
/// which is exactly the layout `wxdragon::Bitmap::from_rgba`
/// consumes on the app side.
const RENDER_SW_FORMAT_RGBA: &[u8] = b"rgba\0";

/// `MPV_RENDER_UPDATE_FRAME` (render.h): a new frame is ready
/// to be drawn.
const RENDER_UPDATE_FRAME: u64 = 1 << 0;

/// The update callback for a render context: all it may do is
/// flag that a frame is pending — it runs on libmpv's own
/// threads, never the UI thread. `ctx` points at the engine's
/// frame-pending flag (stable for the engine's life).
extern "C" fn render_update_callback(ctx: *mut c_void) {
    if !ctx.is_null() {
        let flag = unsafe { &*ctx.cast::<std::sync::atomic::AtomicBool>() };
        flag.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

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
    flag: c_int,
    int: i64,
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
const FORMAT_INT64: c_int = 4;
const FORMAT_NODE: c_int = 6;
const FORMAT_NODE_ARRAY: c_int = 7;
const FORMAT_NODE_MAP: c_int = 8;

/// Whether this build offers the MPV engine at all: every
/// desktop platform the app ships (Windows, Linux, macOS).
/// Platform support only says the engine may be attempted;
/// [`MpvEngine::new`] still fails with
/// [`MpvLoadError::Unavailable`] when no usable libmpv loads.
#[must_use]
pub fn platform_supported() -> bool {
    cfg!(any(windows, target_os = "linux", target_os = "macos"))
}

/// Whether the current Linux session is a Wayland session, in
/// which case `wid` embedding cannot work and the app must use
/// the render-API surface. The toolkit's own backend choice is
/// the guide: an explicit `GDK_BACKEND` wins, then the session
/// type, then the presence of the Wayland display socket name.
#[must_use]
pub fn wayland_session() -> bool {
    wayland_session_from(|name| std::env::var(name).ok())
}

/// The pure core of [`wayland_session`], split out so the
/// precedence rules are unit-testable without touching the
/// process environment.
fn wayland_session_from(get: impl Fn(&str) -> Option<String>) -> bool {
    if let Some(backend) = get("GDK_BACKEND") {
        let mut parts = backend.split(',').map(str::trim);
        if let Some(first) = parts.next() {
            if first == "wayland" {
                return true;
            }
            if first == "x11" {
                return false;
            }
        }
    }
    if let Some(session) = get("XDG_SESSION_TYPE") {
        if session == "wayland" {
            return true;
        }
        if session == "x11" {
            return false;
        }
    }
    get("WAYLAND_DISPLAY").is_some_and(|value| !value.is_empty())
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
    /// No usable libmpv: a platform this build does not offer
    /// the engine on, or the library is not installed.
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

/// How one engine presents video, fixed at creation (the
/// native arrangement cannot change under a live client).
/// Chosen by the app per platform and per play: a play that
/// shows no video is always [`MpvSurface::AudioOnly`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MpvSurface {
    /// No video surface: the video output is the null driver
    /// and no window is ever created.
    AudioOnly,
    /// `wid` embedding into a native parent window: a Windows
    /// HWND, or under Linux/X11 the X11 window id of the app's
    /// video widget (the app resolves its GTK widget handle
    /// through [`x11_window_id`] on the UI thread before the
    /// load). Unsupported on macOS (the render API is the
    /// macOS mechanism) and under Wayland.
    Window(usize),
    /// The libmpv render API in its software form: libmpv
    /// renders frames into a pixel buffer the app supplies to
    /// [`MpvEngine::render_frame`], and the app blits the
    /// buffer onto its video panel.
    Render,
}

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
    get_property: GetPropertyFn,
    free_node_contents: FreeNodeContentsFn,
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
            get_property: sym!(b"mpv_get_property", GetPropertyFn),
            free_node_contents: sym!(b"mpv_free_node_contents", FreeNodeContentsFn),
            get_property_string: sym!(b"mpv_get_property_string", GetPropertyStringFn),
            free: sym!(b"mpv_free", FreeFn),
            command: sym!(b"mpv_command", CommandFn),
            wait_event: sym!(b"mpv_wait_event", WaitEventFn),
            observe_property: sym!(b"mpv_observe_property", ObservePropertyFn),
            client_api_version: sym!(b"mpv_client_api_version", ClientApiVersionFn),
        })
    }
}

/// The render-API symbols, loaded only for a render-API
/// engine: a libmpv too old to export them cannot serve that
/// surface (reported as [`MpvLoadError::Incompatible`]), while
/// window and audio-only engines never look at them.
struct RenderFunctions {
    context_create: RenderContextCreateFn,
    context_free: RenderContextFreeFn,
    context_render: RenderContextRenderFn,
    context_update: RenderContextUpdateFn,
    set_update_callback: RenderSetUpdateCallbackFn,
}

impl RenderFunctions {
    fn load(lib: &Library) -> Result<Self, MpvLoadError> {
        macro_rules! sym {
            ($name:expr, $ty:ty) => {
                *unsafe { lib.get::<$ty>($name) }.map_err(|e| {
                    MpvLoadError::Incompatible(format!(
                        "libmpv render symbol {}: {e}",
                        String::from_utf8_lossy($name)
                    ))
                })?
            };
        }
        Ok(Self {
            context_create: sym!(b"mpv_render_context_create", RenderContextCreateFn),
            context_free: sym!(b"mpv_render_context_free", RenderContextFreeFn),
            context_render: sym!(b"mpv_render_context_render", RenderContextRenderFn),
            context_update: sym!(b"mpv_render_context_update", RenderContextUpdateFn),
            set_update_callback: sym!(
                b"mpv_render_context_set_update_callback",
                RenderSetUpdateCallbackFn
            ),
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
        &["libmpv.dylib", "libmpv.2.dylib"]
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
    if cfg!(target_os = "linux") {
        // The bare names already go through the loader's cache,
        // which covers the distro multiarch directories; the
        // explicit paths are belt and braces for loaders whose
        // cache was never regenerated after the package landed.
        for dir in [
            "/usr/lib/x86_64-linux-gnu",
            "/usr/lib/aarch64-linux-gnu",
            "/usr/lib64",
            "/usr/lib",
        ] {
            for name in ["libmpv.so.2", "libmpv.so.1"] {
                out.push(format!("{dir}/{name}"));
            }
        }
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
/// plus the video arrangement for its surface. A window surface
/// embeds into the native parent (`wid`, spec 0008 section
/// 7.1) and the default video output renders there; the render
/// surface selects the `libmpv` video output, which the
/// render context then drives; with no surface the video
/// output is the null driver, so no window is ever created and
/// the engine is audio-only. A zero window handle is no handle:
/// `wid=0` has platform-specific effects and is never passed
/// through.
fn init_options(surface: MpvSurface, wid: Option<usize>) -> Vec<(String, String)> {
    let mut options: Vec<(String, String)> = BASE_OPTIONS
        .iter()
        .map(|(name, value)| ((*name).to_string(), (*value).to_string()))
        .collect();
    match surface {
        MpvSurface::Window(_) => match wid {
            Some(handle) if handle != 0 => {
                options.push(("wid".to_string(), handle.to_string()));
                // The GPU outputs refuse software-rendered GL
                // contexts (llvmpipe in a VM or a headless X
                // server) unless software rendering is allowed
                // explicitly; without this the load falls back
                // down the VO chain to outputs that do not embed
                // at all. Hardware setups are unaffected.
                #[cfg(target_os = "linux")]
                options.push(("gpu-sw".to_string(), "yes".to_string()));
            }
            _ => options.push(("vo".to_string(), "null".to_string())),
        },
        MpvSurface::Render => {
            options.push(("vo".to_string(), "libmpv".to_string()));
        }
        MpvSurface::AudioOnly => options.push(("vo".to_string(), "null".to_string())),
    }
    options
}

/// The `wid` value for a window surface: the handle the app
/// supplies already IS the embed id (a Windows HWND, or a
/// Linux X11 window id it resolved through [`x11_window_id`]
/// on the UI thread — GTK calls belong there, not on the
/// engine's worker thread). macOS has no `wid` mechanism.
fn resolve_wid(surface: MpvSurface) -> Option<usize> {
    let MpvSurface::Window(handle) = surface else {
        return None;
    };
    if handle == 0 {
        return None;
    }
    if cfg!(any(windows, target_os = "linux")) {
        Some(handle)
    } else {
        None
    }
}

/// The X11 window id of a GTK widget's `GdkWindow`, or `None`
/// when the GTK/GDK X11 libraries cannot be loaded, the widget
/// cannot be realized, or its window is not an X11 window. The
/// widget is realized first: a just-shown widget may not own a
/// window yet, and an unrealized one never does. The `GType`
/// check runs before the XID call: `gdk_x11_window_get_xid`
/// on a Wayland window would be a type error, not a clean
/// zero. Resolved through the `GTK`/`GDK` libraries the app
/// already runs on (loaded here, never linked, so a machine
/// without them just fails the resolution).
///
/// Call on the UI thread only: GTK is single-threaded, which
/// is why the engine does not do this itself.
#[cfg(target_os = "linux")]
#[must_use]
pub fn x11_window_id(widget: usize) -> Option<usize> {
    type GtkWidgetGetWindowFn = unsafe extern "C" fn(*mut c_void) -> *mut c_void;
    type GtkWidgetRealizeFn = unsafe extern "C" fn(*mut c_void);
    type GtkWidgetGetToplevelFn = unsafe extern "C" fn(*mut c_void) -> *mut c_void;
    type GtkWidgetGetAllocatedFn = unsafe extern "C" fn(*mut c_void) -> c_int;
    type GdkWindowGetSizeFn = unsafe extern "C" fn(*mut c_void) -> c_int;
    type GdkX11WindowGetTypeFn = unsafe extern "C" fn() -> usize;
    type GTypeInstanceIsAFn = unsafe extern "C" fn(*mut c_void, usize) -> c_int;
    type GdkX11WindowGetXidFn = unsafe extern "C" fn(*mut c_void) -> std::ffi::c_ulong;
    let gtk = unsafe { Library::new("libgtk-3.so.0") }.ok()?;
    let gdk = unsafe { Library::new("libgdk-3.so.0") }.ok()?;
    let gobject = unsafe { Library::new("libgobject-2.0.so.0") }.ok()?;
    let get_window = *unsafe { gtk.get::<GtkWidgetGetWindowFn>(b"gtk_widget_get_window") }.ok()?;
    let realize = *unsafe { gtk.get::<GtkWidgetRealizeFn>(b"gtk_widget_realize") }.ok()?;
    let get_toplevel =
        *unsafe { gtk.get::<GtkWidgetGetToplevelFn>(b"gtk_widget_get_toplevel") }.ok()?;
    let get_alloc_width =
        *unsafe { gtk.get::<GtkWidgetGetAllocatedFn>(b"gtk_widget_get_allocated_width") }.ok()?;
    let get_alloc_height =
        *unsafe { gtk.get::<GtkWidgetGetAllocatedFn>(b"gtk_widget_get_allocated_height") }.ok()?;
    let win_width = *unsafe { gdk.get::<GdkWindowGetSizeFn>(b"gdk_window_get_width") }.ok()?;
    let win_height = *unsafe { gdk.get::<GdkWindowGetSizeFn>(b"gdk_window_get_height") }.ok()?;
    let x11_type = *unsafe { gdk.get::<GdkX11WindowGetTypeFn>(b"gdk_x11_window_get_type") }.ok()?;
    let is_a = *unsafe { gobject.get::<GTypeInstanceIsAFn>(b"g_type_check_instance_is_a") }.ok()?;
    let get_xid = *unsafe { gdk.get::<GdkX11WindowGetXidFn>(b"gdk_x11_window_get_xid") }.ok()?;
    let widget = widget as *mut c_void;
    // Realize the whole hierarchy from the toplevel down: a
    // widget inside a not-yet-realized player window has no
    // window of its own yet, and get_window would silently
    // return an ancestor's window (mpv would render into the
    // frame and the toolkit would paint over it).
    let toplevel = unsafe { get_toplevel(widget) };
    if !toplevel.is_null() {
        unsafe { realize(toplevel) };
    }
    unsafe { realize(widget) };
    let window = unsafe { get_window(widget) };
    if window.is_null() {
        return None;
    }
    if unsafe { is_a(window, x11_type()) } == 0 {
        return None;
    }
    // The window must be the widget's own: if it is larger
    // than the widget's allocation it is an ancestor's window,
    // which is not an embed surface.
    let alloc_w = unsafe { get_alloc_width(widget) };
    let alloc_h = unsafe { get_alloc_height(widget) };
    if alloc_w > 0 && alloc_h > 0 {
        let ww = unsafe { win_width(window) };
        let wh = unsafe { win_height(window) };
        if (ww - alloc_w).abs() > 4 || (wh - alloc_h).abs() > 4 {
            return None;
        }
    }
    let xid = unsafe { get_xid(window) };
    if xid == 0 {
        return None;
    }
    usize::try_from(xid).ok()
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

/// One demuxer track kind from libmpv's `track-list`
/// property (`audio`, `video` or `sub`); other kinds the
/// demuxer may report (data, attachments) are not surfaced.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackKind {
    Audio,
    Video,
    Subtitle,
}

/// One track of the current file, copied out of libmpv's
/// `track-list` node tree. The id is libmpv's track id, the
/// same value the `sid`/`aid` selection properties take.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MpvTrack {
    pub id: i64,
    pub kind: TrackKind,
    pub title: String,
    pub lang: String,
    pub selected: bool,
    pub external: bool,
}

impl MpvTrack {
    /// The display name: the track's title, else its
    /// language tag, else empty (the caller numbers the
    /// track, like the VLC engine's callers do).
    #[must_use]
    pub fn name(&self) -> String {
        if self.title.is_empty() {
            self.lang.clone()
        } else {
            self.title.clone()
        }
    }
}

/// Read a string field out of a node.
fn node_text(node: &MpvNode) -> Option<String> {
    if node.format != FORMAT_STRING {
        return None;
    }
    let raw = unsafe { node.value.text };
    if raw.is_null() {
        return None;
    }
    Some(
        unsafe { CStr::from_ptr(raw) }
            .to_string_lossy()
            .into_owned(),
    )
}

/// Read an integer field out of a node.
fn node_int(node: &MpvNode) -> Option<i64> {
    if node.format != FORMAT_INT64 {
        return None;
    }
    Some(unsafe { node.value.int })
}

/// Read a flag field out of a node.
fn node_flag(node: &MpvNode) -> Option<bool> {
    if node.format != FORMAT_FLAG {
        return None;
    }
    Some(unsafe { node.value.flag } != 0)
}

/// One named field of a node map, or None when the node is
/// not a map or has no such key.
fn map_value<'a>(node: &'a MpvNode, key: &str) -> Option<&'a MpvNode> {
    if node.format != FORMAT_NODE_MAP {
        return None;
    }
    let list = unsafe { &*node.value.list };
    if list.values.is_null() || list.keys.is_null() {
        return None;
    }
    let count = usize::try_from(list.num).unwrap_or(0);
    for i in 0..count {
        let name = unsafe { *list.keys.add(i) };
        if name.is_null() {
            continue;
        }
        if unsafe { CStr::from_ptr(name) }.to_str() == Ok(key) {
            return Some(unsafe { &*list.values.add(i) });
        }
    }
    None
}

/// One track entry of `track-list`: a map with an integer
/// `id` and a known `type`. Entries without either are not
/// selectable tracks and are skipped.
fn track_from_map(node: &MpvNode) -> Option<MpvTrack> {
    let id = node_int(map_value(node, "id")?)?;
    let kind = match map_value(node, "type").and_then(node_text).as_deref() {
        Some("audio") => TrackKind::Audio,
        Some("video") => TrackKind::Video,
        Some("sub") => TrackKind::Subtitle,
        _ => return None,
    };
    Some(MpvTrack {
        id,
        kind,
        title: map_value(node, "title")
            .and_then(node_text)
            .unwrap_or_default(),
        lang: map_value(node, "lang")
            .and_then(node_text)
            .unwrap_or_default(),
        selected: map_value(node, "selected")
            .and_then(node_flag)
            .unwrap_or(false),
        external: map_value(node, "external")
            .and_then(node_flag)
            .unwrap_or(false),
    })
}

/// Walk a `track-list` node (an array of track maps) into
/// owned tracks. Any other node shape yields no tracks.
fn tracks_from_node(node: &MpvNode) -> Vec<MpvTrack> {
    if node.format != FORMAT_NODE_ARRAY {
        return Vec::new();
    }
    let list = unsafe { &*node.value.list };
    if list.values.is_null() {
        return Vec::new();
    }
    let count = usize::try_from(list.num).unwrap_or(0);
    let mut out = Vec::new();
    for i in 0..count {
        if let Some(track) = track_from_map(unsafe { &*list.values.add(i) }) {
            out.push(track);
        }
    }
    out
}

/// Parse a track-selection property value (`sid`/`aid`): a
/// track id, -1 for `no` (off), -2 for anything else. The
/// vocabulary mirrors libVLC's selected-track getter, so the
/// app layer can treat both engines the same way.
fn parse_track_selection(text: &str) -> i32 {
    if text == "no" {
        return -1;
    }
    text.parse::<i32>().unwrap_or(-2)
}

/// Parse the `sub-delay` property (seconds) into
/// milliseconds; zero when unparseable, like libVLC's delay
/// getter.
fn parse_delay_ms(text: &str) -> i64 {
    #[allow(clippy::cast_possible_truncation)]
    text.parse::<f64>()
        .map_or(0, |seconds| (seconds * 1000.0).round() as i64)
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
    surface: MpvSurface,
    render: Option<RenderState>,
}

/// The render-API half of an engine: its symbols, its render
/// context, and the stable address libmpv's update callback
/// points at (the frame-pending flag). All live inside the
/// engine's heap allocation, and the render context is freed
/// in `EngineInner::drop` before the client is destroyed, so
/// the callback pointer can never dangle.
struct RenderState {
    fns: RenderFunctions,
    /// Behind a mutex because `render_frame` (the app's UI
    /// thread) and the drop path (any thread) must never touch
    /// the context at the same time.
    context: Mutex<Option<*mut c_void>>,
    frame_pending: std::sync::atomic::AtomicBool,
}

unsafe impl Send for EngineInner {}
unsafe impl Sync for EngineInner {}

impl Drop for EngineInner {
    fn drop(&mut self) {
        // The render context dies before the client: it drives
        // the client's video output, and its update callback
        // points into this allocation.
        if let Some(render) = &self.render {
            if let Ok(mut slot) = render.context.lock() {
                if let Some(context) = slot.take() {
                    unsafe { (render.fns.context_free)(context) };
                }
            }
        }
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
    /// Load libmpv and create and initialize a client for one
    /// video surface.
    ///
    /// A window handle must be realized and must outlive the
    /// engine: `wid` is fixed at initialization, so a different
    /// surface needs a new engine. The render surface's render
    /// context is created here, before any load can start the
    /// video output, and frames are drawn later through
    /// [`MpvEngine::render_frame`].
    ///
    /// # Errors
    /// [`MpvLoadError::Unavailable`] when this build does not
    /// offer the engine or no library loads,
    /// [`MpvLoadError::Incompatible`] for a wrong API version or
    /// a missing mandatory symbol, and [`MpvLoadError::Native`]
    /// when client creation or initialization fails.
    #[allow(clippy::too_many_lines)] // one linear creation sequence: gate, load, verify, initialize, observe, thread, render context
    pub fn new(surface: MpvSurface) -> Result<Self, MpvLoadError> {
        if !platform_supported() {
            return Err(MpvLoadError::Unavailable(
                "the MPV engine is not offered on this platform.".to_string(),
            ));
        }
        if cfg!(target_os = "macos") && matches!(surface, MpvSurface::Window(_)) {
            return Err(MpvLoadError::Native(
                "Window embedding is not a macOS mechanism; the render surface is used there."
                    .to_string(),
            ));
        }
        let wid = resolve_wid(surface);
        let lib = load_library()?;
        let fns = Functions::load(&lib)?;
        let version = unsafe { (fns.client_api_version)() };
        let major = version >> 16;
        if major != 2 {
            return Err(MpvLoadError::Incompatible(format!(
                "client API {major}.x, need 2.x"
            )));
        }
        let render_fns = match surface {
            MpvSurface::Render => Some(RenderFunctions::load(&lib)?),
            _ => None,
        };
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
        for (name, value) in init_options(surface, wid) {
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
        let render = render_fns.map(|fns| RenderState {
            fns,
            context: Mutex::new(None),
            frame_pending: std::sync::atomic::AtomicBool::new(false),
        });
        let engine = Self {
            inner: Arc::new(EngineInner {
                _lib: lib,
                ctx,
                fns,
                snapshot,
                event_thread: Mutex::new(Some(event_thread)),
                surface,
                render,
            }),
        };
        // The render context is created before any load: the
        // `libmpv` video output only presents through a render
        // context that exists when video initializes.
        if let Some(render) = &engine.inner.render {
            let mut params = [
                RenderParam {
                    param_type: RENDER_PARAM_API_TYPE,
                    data: RENDER_API_TYPE_SW.as_ptr().cast_mut().cast::<c_void>(),
                },
                RenderParam {
                    param_type: RENDER_PARAM_INVALID,
                    data: std::ptr::null_mut(),
                },
            ];
            let mut context: *mut c_void = std::ptr::null_mut();
            let rc = unsafe {
                (render.fns.context_create)(&raw mut context, engine.inner.ctx, params.as_mut_ptr())
            };
            if rc < 0 || context.is_null() {
                // Dropping the engine destroys the client and
                // joins the event thread.
                return Err(MpvLoadError::Native(format!(
                    "libmpv could not create a render context (native code {rc})."
                )));
            }
            unsafe {
                (render.fns.set_update_callback)(
                    context,
                    render_update_callback,
                    std::ptr::addr_of!(render.frame_pending)
                        .cast_mut()
                        .cast::<c_void>(),
                );
            }
            if let Ok(mut slot) = render.context.lock() {
                *slot = Some(context);
            }
        }
        Ok(engine)
    }

    /// The video surface this engine was created with. The app
    /// compares it against the surface a new load wants and
    /// recreates the engine when they differ, because the
    /// surface arrangement is fixed at initialization.
    #[must_use]
    pub fn surface(&self) -> MpvSurface {
        self.inner.surface
    }

    /// Whether this engine presents video through the render
    /// API (the app must pump [`MpvEngine::render_frame`] for
    /// pictures to appear).
    #[must_use]
    pub fn uses_render_api(&self) -> bool {
        self.inner.render.is_some()
    }

    /// Whether libmpv has flagged a new frame ready since the
    /// last call, consuming the flag. Render-API engines only;
    /// always false for the other surfaces, whose video libmpv
    /// presents itself.
    #[must_use]
    pub fn take_frame_pending(&self) -> bool {
        self.inner.render.as_ref().is_some_and(|render| {
            render
                .frame_pending
                .swap(false, std::sync::atomic::Ordering::Relaxed)
        })
    }

    /// Render the current frame into `pixels` with the
    /// software renderer, at `width` by `height` in the
    /// `rgba` layout (four bytes per pixel, row stride
    /// `width * 4`; `pixels` must hold at least
    /// `width * height * 4` bytes). True when a frame was
    /// rendered. False when no new frame is ready (unless
    /// `force` is set, e.g. after a resize), the size or the
    /// buffer is empty, or this engine has no render context.
    /// Must be called from one thread at a time (the app's UI
    /// thread), never concurrently with the engine's drop.
    #[must_use]
    pub fn render_frame(&self, pixels: &mut [u8], width: i32, height: i32, force: bool) -> bool {
        let Some(render) = &self.inner.render else {
            return false;
        };
        let (Ok(width_u), Ok(height_u)) = (u32::try_from(width), u32::try_from(height)) else {
            return false;
        };
        if width_u == 0 || height_u == 0 {
            return false;
        }
        let stride = width_u as usize * 4;
        let needed = stride.saturating_mul(height_u as usize);
        if pixels.len() < needed {
            return false;
        }
        let Ok(slot) = render.context.lock() else {
            return false;
        };
        let Some(context) = *slot else {
            return false;
        };
        if unsafe { (render.fns.context_update)(context) } & RENDER_UPDATE_FRAME == 0 && !force {
            return false;
        }
        let mut size = [width, height];
        let mut stride_value = stride;
        let mut params = [
            RenderParam {
                param_type: RENDER_PARAM_SW_SIZE,
                data: std::ptr::addr_of_mut!(size).cast::<c_void>(),
            },
            RenderParam {
                param_type: RENDER_PARAM_SW_FORMAT,
                data: RENDER_SW_FORMAT_RGBA.as_ptr().cast_mut().cast::<c_void>(),
            },
            RenderParam {
                param_type: RENDER_PARAM_SW_STRIDE,
                data: std::ptr::addr_of_mut!(stride_value).cast::<c_void>(),
            },
            RenderParam {
                param_type: RENDER_PARAM_SW_POINTER,
                data: pixels.as_mut_ptr().cast::<c_void>(),
            },
            RenderParam {
                param_type: RENDER_PARAM_INVALID,
                data: std::ptr::null_mut(),
            },
        ];
        let rc = unsafe { (render.fns.context_render)(context, params.as_mut_ptr()) };
        rc == 0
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

    /// Apply the equalizer settings through the `af` filter
    /// chain. Disabled or flat settings clear the chain. The
    /// property persists across loads, so applying before a
    /// load and applying live during playback are the same
    /// call. This replaces the whole `af` chain; the app sets
    /// no other audio filters. False when libmpv refuses, so
    /// the caller can announce it instead of claiming success.
    pub fn set_equalizer(&self, settings: &EqualizerSettings) -> bool {
        self.set_string_property("af", &settings.mpv_filter()) == 0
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

    /// The current file's tracks, copied out of the
    /// `track-list` property: every audio, video and
    /// subtitle track in demuxer order. Empty before a file
    /// loads and when libmpv cannot report the list.
    #[must_use]
    pub fn tracks(&self) -> Vec<MpvTrack> {
        let Ok(name) = CString::new("track-list") else {
            return Vec::new();
        };
        let mut node = MpvNode {
            value: NodeValue {
                text: std::ptr::null_mut(),
            },
            format: 0,
        };
        let code = unsafe {
            (self.inner.fns.get_property)(
                self.inner.ctx,
                name.as_ptr(),
                FORMAT_NODE,
                std::ptr::addr_of_mut!(node).cast::<c_void>(),
            )
        };
        if code < 0 {
            return Vec::new();
        }
        let tracks = tracks_from_node(&node);
        unsafe { (self.inner.fns.free_node_contents)(&raw mut node) };
        tracks
    }

    /// The audio tracks as (id, name) pairs, the same shape
    /// the VLC engine returns; the name is the track's title
    /// or language and may be empty.
    #[must_use]
    pub fn audio_tracks(&self) -> Vec<(i32, String)> {
        self.track_pairs(TrackKind::Audio)
    }

    /// The subtitle tracks as (id, name) pairs, the same
    /// shape the VLC engine returns.
    #[must_use]
    pub fn subtitle_tracks(&self) -> Vec<(i32, String)> {
        self.track_pairs(TrackKind::Subtitle)
    }

    fn track_pairs(&self, kind: TrackKind) -> Vec<(i32, String)> {
        self.tracks()
            .into_iter()
            .filter(|track| track.kind == kind)
            .filter_map(|track| {
                i32::try_from(track.id)
                    .ok()
                    .filter(|id| *id >= 0)
                    .map(|id| (id, track.name()))
            })
            .collect()
    }

    /// The selected subtitle track id: -1 when subtitles
    /// are off, -2 when libmpv cannot say. Mirrors the VLC
    /// engine's getter.
    #[must_use]
    pub fn subtitle_track(&self) -> i32 {
        self.track_selection("sid")
    }

    /// Select a subtitle track by id, or -1 to turn
    /// subtitles off. The set is confirmed by reading the
    /// selection back from libmpv: true only when the engine
    /// reports the requested selection afterwards. This
    /// read-back is what makes the selection reportable
    /// honestly (the deferral in validation 0130/0131 was
    /// for lack of exactly this confirmation).
    pub fn set_subtitle_track(&self, id: i32) -> bool {
        self.select_track("sid", id)
    }

    /// The selected audio track id, mirroring the VLC
    /// engine's getter (-2 when libmpv cannot say).
    #[must_use]
    pub fn audio_track(&self) -> i32 {
        self.track_selection("aid")
    }

    /// Select an audio track by id, confirmed by the same
    /// read-back as [`MpvEngine::set_subtitle_track`].
    pub fn set_audio_track(&self, id: i32) -> bool {
        self.select_track("aid", id)
    }

    fn track_selection(&self, property: &str) -> i32 {
        self.property_string(property)
            .map_or(-2, |text| parse_track_selection(&text))
    }

    fn select_track(&self, property: &str, id: i32) -> bool {
        let value = if id < 0 {
            "no".to_string()
        } else {
            id.to_string()
        };
        if self.set_string_property(property, &value) < 0 {
            return false;
        }
        self.track_selection(property) == id
    }

    /// The subtitle delay in milliseconds (libmpv's
    /// `sub-delay` property is in seconds). Zero when
    /// libmpv cannot say, like the VLC engine's getter.
    #[must_use]
    pub fn subtitle_delay_ms(&self) -> i64 {
        self.property_string("sub-delay")
            .map_or(0, |text| parse_delay_ms(&text))
    }

    /// Set the subtitle delay in milliseconds, confirmed by
    /// reading the applied delay back from libmpv.
    pub fn set_subtitle_delay_ms(&self, ms: i64) -> bool {
        #[allow(clippy::cast_precision_loss)]
        let seconds = ms as f64 / 1000.0;
        if self.set_string_property("sub-delay", &format!("{seconds:.3}")) < 0 {
            return false;
        }
        self.subtitle_delay_ms() == ms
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

    #[test]
    fn platform_support_covers_the_shipped_desktops() {
        assert_eq!(
            platform_supported(),
            cfg!(any(windows, target_os = "linux", target_os = "macos"))
        );
    }

    #[test]
    fn init_options_follow_the_surface() {
        let embedded = init_options(MpvSurface::Window(4242), Some(4242));
        assert!(embedded.iter().any(|(n, v)| n == "wid" && v == "4242"));
        assert!(!embedded.iter().any(|(n, v)| n == "vo" && v == "null"));
        #[cfg(target_os = "linux")]
        assert!(embedded.iter().any(|(n, v)| n == "gpu-sw" && v == "yes"));
        // No surface, an unresolved window, and a zero handle
        // are all audio-only: the null driver, never a window.
        for (surface, wid) in [
            (MpvSurface::AudioOnly, None),
            (MpvSurface::Window(4242), None),
            (MpvSurface::Window(0), Some(0)),
        ] {
            let plain = init_options(surface, wid);
            assert!(plain.iter().any(|(n, v)| n == "vo" && v == "null"));
            assert!(!plain.iter().any(|(n, _)| n == "wid"));
        }
        let render = init_options(MpvSurface::Render, None);
        assert!(render.iter().any(|(n, v)| n == "vo" && v == "libmpv"));
        assert!(!render.iter().any(|(n, _)| n == "gpu-api" || n == "wid"));
        assert!(!render.iter().any(|(n, _)| n == "wid"));
    }

    fn env_lookup(pairs: &[(&str, &str)], name: &str) -> Option<String> {
        pairs
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| (*value).to_string())
    }

    #[test]
    fn wayland_detection_prefers_the_toolkit_backend() {
        // An explicit GDK_BACKEND beats the session type.
        assert!(wayland_session_from(|name| env_lookup(
            &[("GDK_BACKEND", "wayland"), ("XDG_SESSION_TYPE", "x11")],
            name,
        )));
        assert!(!wayland_session_from(|name| env_lookup(
            &[("GDK_BACKEND", "x11"), ("XDG_SESSION_TYPE", "wayland")],
            name,
        )));
        // Then the session type.
        assert!(wayland_session_from(|name| env_lookup(
            &[("XDG_SESSION_TYPE", "wayland")],
            name,
        )));
        assert!(!wayland_session_from(|name| env_lookup(
            &[
                ("XDG_SESSION_TYPE", "x11"),
                ("WAYLAND_DISPLAY", "wayland-1")
            ],
            name,
        )));
        // Then the display socket name alone.
        assert!(wayland_session_from(|name| env_lookup(
            &[("WAYLAND_DISPLAY", "wayland-1")],
            name,
        )));
        assert!(!wayland_session_from(|name| env_lookup(&[], name)));
        assert!(!wayland_session_from(|name| env_lookup(
            &[("WAYLAND_DISPLAY", "")],
            name,
        )));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_candidates_cover_the_distro_library_dirs() {
        let candidates = candidates_from(None);
        for path in [
            "/usr/lib/x86_64-linux-gnu/libmpv.so.2",
            "/usr/lib/aarch64-linux-gnu/libmpv.so.2",
            "/usr/lib64/libmpv.so.2",
            "/usr/lib/libmpv.so.2",
        ] {
            assert!(
                candidates.iter().any(|candidate| candidate == path),
                "missing {path}: {candidates:?}"
            );
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_candidates_cover_homebrew() {
        let candidates = candidates_from(None);
        assert!(candidates
            .iter()
            .any(|candidate| candidate == "/opt/homebrew/lib/libmpv.dylib"));
        assert!(candidates
            .iter()
            .any(|candidate| candidate == "libmpv.2.dylib"));
    }

    // Node-tree fixtures for the track-list walker. The
    // allocations are leaked on purpose: the walker only
    // borrows, and a test process may keep them.
    fn leak_text(text: &str) -> *mut c_char {
        CString::new(text).unwrap().into_raw()
    }

    fn string_node(text: &str) -> MpvNode {
        MpvNode {
            value: NodeValue {
                text: leak_text(text),
            },
            format: FORMAT_STRING,
        }
    }

    fn int_node(value: i64) -> MpvNode {
        MpvNode {
            value: NodeValue { int: value },
            format: FORMAT_INT64,
        }
    }

    fn flag_node(value: bool) -> MpvNode {
        MpvNode {
            value: NodeValue {
                flag: c_int::from(value),
            },
            format: FORMAT_FLAG,
        }
    }

    fn map_node(entries: Vec<(&str, MpvNode)>) -> MpvNode {
        let mut values: Vec<MpvNode> = Vec::new();
        let mut keys: Vec<*mut c_char> = Vec::new();
        for (key, value) in entries {
            keys.push(leak_text(key));
            values.push(value);
        }
        let list = Box::new(MpvNodeList {
            num: c_int::try_from(values.len()).unwrap_or(0),
            values: values.as_mut_ptr(),
            keys: keys.as_mut_ptr(),
        });
        std::mem::forget(values);
        std::mem::forget(keys);
        MpvNode {
            value: NodeValue {
                list: Box::leak(list),
            },
            format: FORMAT_NODE_MAP,
        }
    }

    fn array_node(entries: Vec<MpvNode>) -> MpvNode {
        let mut values = entries;
        let list = Box::new(MpvNodeList {
            num: c_int::try_from(values.len()).unwrap_or(0),
            values: values.as_mut_ptr(),
            keys: std::ptr::null_mut(),
        });
        std::mem::forget(values);
        MpvNode {
            value: NodeValue {
                list: Box::leak(list),
            },
            format: FORMAT_NODE_ARRAY,
        }
    }

    #[test]
    fn track_list_walks_the_node_tree() {
        let list = array_node(vec![
            map_node(vec![
                ("id", int_node(0)),
                ("type", string_node("video")),
                ("selected", flag_node(true)),
            ]),
            map_node(vec![
                ("id", int_node(1)),
                ("type", string_node("audio")),
                ("title", string_node("English")),
                ("selected", flag_node(true)),
            ]),
            map_node(vec![
                ("id", int_node(2)),
                ("type", string_node("audio")),
                ("lang", string_node("hu")),
            ]),
            map_node(vec![
                ("id", int_node(3)),
                ("type", string_node("sub")),
                ("title", string_node("English subtitles")),
                ("lang", string_node("en")),
            ]),
            map_node(vec![
                ("id", int_node(4)),
                ("type", string_node("sub")),
                ("lang", string_node("hu")),
                ("external", flag_node(true)),
            ]),
            // No id: not selectable, skipped.
            map_node(vec![("type", string_node("sub"))]),
            // Unknown kind: skipped.
            map_node(vec![("id", int_node(9)), ("type", string_node("data"))]),
        ]);
        let tracks = tracks_from_node(&list);
        assert_eq!(tracks.len(), 5);
        assert_eq!(tracks[0].kind, TrackKind::Video);
        assert!(tracks[0].selected);
        assert_eq!(tracks[1].kind, TrackKind::Audio);
        assert_eq!(tracks[1].name(), "English");
        assert_eq!(tracks[2].name(), "hu");
        assert!(!tracks[2].selected);
        assert_eq!(tracks[3].kind, TrackKind::Subtitle);
        assert_eq!(tracks[3].name(), "English subtitles");
        assert!(!tracks[3].external);
        assert_eq!(tracks[4].name(), "hu");
        assert!(tracks[4].external);
        // A non-array root yields nothing.
        assert!(tracks_from_node(&string_node("x")).is_empty());
        assert!(tracks_from_node(&map_node(vec![])).is_empty());
    }

    #[test]
    fn track_selection_parses_the_property_vocabulary() {
        assert_eq!(parse_track_selection("no"), -1);
        assert_eq!(parse_track_selection("0"), 0);
        assert_eq!(parse_track_selection("12"), 12);
        assert_eq!(parse_track_selection("auto"), -2);
        assert_eq!(parse_track_selection(""), -2);
    }

    #[test]
    fn delay_parses_seconds_to_milliseconds() {
        assert_eq!(parse_delay_ms("0"), 0);
        assert_eq!(parse_delay_ms("0.5"), 500);
        assert_eq!(parse_delay_ms("-1.25"), -1250);
        assert_eq!(parse_delay_ms("junk"), 0);
    }
}
