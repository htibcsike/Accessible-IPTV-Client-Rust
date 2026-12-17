# Optional embedded MPV playback backend

**Status:** Proposed for maintainer review, 2026-12-17  
**Target:** Accessible IPTV Client Rust, desktop only  
**Reviewed baseline:** `eea59202adb40e7eaa5cc1cc13d1719e5cd2eb00` (Rust app 0.4.64)  
**Related discussion:** [Brandon's response to the embedded MPV proposal][discussion]  
**Behavioral reference:** [Python v1.152.14][python-ref], `64efe0f2a4b12855d00b63e7246f5bc87a1a44e6`, as pinned by the Rust PR validation workflow at the reviewed revision.

## 1. Decision requested

Offer libmpv as an experimental, explicitly selected **built-in playback engine** in the Rust port. Keep the existing libVLC-backed built-in player as the default. Keep the current external MPV launch and its subtitle IPC session distinct. All built-in playback remains controlled through the existing accessible wxDragon player interface.

Brandon establishes the architectural boundaries and reviews the first small vertical slice. This document proposes those boundaries for discussion. Implementation, distribution, replacement of Python, and changes to the default engine require separate decisions.

The first implementation should demonstrate a reversible backend selection, one owned libmpv playback session, basic start and stop, and audio track selection if it fits without widening the change. A successful demonstration is only the beginning of experimental support. Further integration and release decisions remain subject to the feature-specific evidence and the existing [replacement gate][adr4]. For the initial review, sections 1–5, the first implementation row in section 11, and the decisions in section 13 summarize what needs approval. The remaining detail records engineering safeguards and future compatibility questions so it is available when needed.

### Why explore this?

An embedded engine can expose MPV's documented client API while keeping navigation, keyboard commands and spoken status inside Accessible IPTV Client. The intended benefit is greater choice for people whose live streams or device configurations work differently across decoders, with room to evaluate buffering, track and subtitle capabilities over time. Relative stability, sound quality, latency, resource use and supported content have to be measured with matched fixtures. This proposal makes no performance or audio-quality guarantee.

### Review decisions at a glance

| Decision | Proposed starting point |
| --- | --- |
| Product | Rust port only. Python remains the behavioral reference. |
| Default | The present built-in libVLC behavior, including the existing basic-player fallback. |
| Opt-in selection | A separate built-in-engine preference, independent of the external-player preference. |
| Integration | Use the existing playback request, session policy and UI. A narrow common engine adapter dispatches native operations in one place. |
| Native dependency | Candidate libmpv 0.42.0 with its published C headers. Runtime loading through the existing workspace dependency `libloading`; no automatic installation or packaging change in the first slice. |
| Initial media | A local audio fixture and a local deterministic HTTP audio/video stream. Windows embedded video only after native-handle and focus checks; otherwise keep that part gated. |
| Recovery | Existing session policy remains authoritative; never launch another engine silently for an experimental request. |
| Acceptance | Automated evidence, native playback evidence and owner-heard accessibility evidence recorded separately. |

## 2. Source findings and architectural constraints

These are source observations at the pinned Rust revision. The design has not been compiled or run against libmpv. The core playback policy is already engine-independent, while the desktop transport and many native operations remain directly coupled to VLC.

| Current seam | Observation and relevance |
| --- | --- |
| [Core request and cache plan][core-request] | `PlaybackRequest` carries clean URL, title, `StreamHeaders`, optional resume position in milliseconds, live classification and buffer bypass. `CachePlan` already contains the quick-start/retry/rollover rules. These remain the source of playback policy. |
| [Core player selection][core-choice] | `PlayerChoice::BuiltIn`, `Named` and `Custom` classify the established `media_player` values. The named MPV option is an external executable. Its argument construction is separate from internal playback. |
| [Core launch and session policy][core-session] | `LaunchGate`, `PlaybackSession`, `SessionState`, `EngineEvent` and `EngineAction` already provide generation-based cancellation, bounded recovery and deterministic time injection. This is the existing policy abstraction to preserve. |
| [Application state][app-state] | `ActiveEngine` currently contains `Fallback` and `Vlc`. `PlayerState` holds a concrete `Option<VlcEngine>`, VLC load/stop channels, track IDs, player window, session and pending work. There is no complete backend-neutral transport trait at this seam today. |
| [Native VLC worker][app-worker] | Initialisation, queued load, stop, load completion and final release are already separated from the UI thread through `spawn_vlc_loader`, `spawn_vlc_ops`, `queue_vlc_load`, `queue_vlc_stop` and `release_engine_off_thread`. Preserve these semantics for the default engine. |
| [Built-in open and recovery][app-open] | `play_builtin` performs channel preparation, live-buffer interception, optional HLS rendition selection, per-channel audio/volume setup, session creation and engine loading. `engine_load` and `drive_session` handle retries. MPV must receive the already-prepared request rather than replacing these steps. |
| [Native video and menus][app-window] | `ensure_player_window` creates a wxDragon `MediaCtrl` in a distinct video panel, plus accessible sliders, track choice, labels and buttons. `apply_engine_to_playback_menu` currently distinguishes the full VLC engine from the basic player. A capability check will be needed here. |
| [Poll, stop and track paths][app-poll] | `player_tick`, `poll_vlc_state`, `player_stop`, `choose_audio_track`, `apply_vlc_tracks`, `player_set_volume`, `position_length` and other handlers call VLC directly. A small transport adapter can centralize the required operations without scattering MPV branches through menus, subtitles or browsing. |
| [Existing external MPV][app-external] | `launch_external` starts the executable and creates an app-owned per-session endpoint for subtitle observations. [`iptv-core/src/mpv_ipc.rs`][ipc] serves this path. Embedded libmpv should use its C API within the process and should not start a child MPV or connect to its IPC endpoints. |
| [Config storage and UI][config] | JSON configuration retains unknown keys, normalizes values and saves atomically. `build_options_menu` and `menu_radio_action` currently expose a 32-entry player radio range. Add a separate, non-overlapping setting to preserve external-player compatibility. |
| [VLC crate and packaging][vlc] | `iptv-vlc` owns unsafe dynamic native bindings and its library lifetime. The app crate denies unsafe code. Published packages currently include VLC and FFmpeg. MPV must not make those dependencies or clean installations less reliable. |

The [workspace ADR][adr2], [wxDragon ADR][adr3], [playback parity specification][playback-spec], [project glossary][glossary] and [agents.md][agents] govern this design. In particular, keep the core wx-free, use the existing toolkit, avoid extraneous abstractions, preserve parity and treat owner-heard validation as its own gate. The small native crate pattern follows the existing workspace separation and `iptv-vlc`; no additional GUI toolkit is proposed.

## 3. Boundaries and first-slice scope

### 3.1 Required first vertical slice

1. Introduce a Rust-specific built-in engine preference and an accessible setting. Reopening or restarting the app preserves the choice. Existing configurations still select libVLC.
2. Keep the same playback entry point and the same player frame. Choose the active built-in backend once for each accepted request. Support an audio-only local fixture and a deterministic local direct HTTP stream, with an explicit indication of the active engine.
3. Isolate loading and FFI in a small native adapter. Implement load, confirmed start, ordered stop and safe cleanup, with asynchronous results tagged by the current request and load attempt. An unavailable or incompatible library presents a clear, localized failure and leaves the application usable.
4. Keep basic keyboard transport usable: pause/resume and volume/mute should route through the selected engine or be explicitly unavailable while it is opening. They are small but essential for an audible prototype. No operation may inadvertently control an inactive VLC or wxMediaCtrl instance.
5. Where feasible in the same scope, enumerate and select audio tracks through the existing accessible choice/menu. If reliable publication and confirmation cannot be achieved in this slice, defer track selection and report it as unavailable for the experiment.
6. Demonstrate video embedded in the same frame on Windows using a verified native surface. If this requires a larger render API integration, the first review can instead accept the audio-only backend and the video integration can be its own follow-up. Never advertise embedded video before the native test succeeds.
7. Prove restoration of the ordinary libVLC path, preservation of external MPV selection, and absence of duplicate playback or background announcements at stop/switch.

The document is a proposal for a reviewable vertical slice rather than a commitment to deliver full parity in one PR. In the first prototype, expose MPV only on platforms and media paths actually supported by that build. An unsupported request receives actionable feedback before a stream is opened, with the option for the user to select libVLC. Keep the preference available to revert even when MPV cannot load. Do not trap a user on an inaccessible experimental backend.

### 3.2 Subsequent work, explicitly excluded from the first implementation

- Full VOD/catch-up/time-shift and recording playback parity, resume/queue semantics, automatic next episode, chapters, playback-rate controls for local recordings, and excerpt export.
- MPV-specific buffer calibration, long-running live recovery, complete provider/proxy/header behavior, all platform renderers, native output-device selection, and hardware-decoder tuning.
- Embedded subtitle selection and speech, subtitle timing/review/sidecar parity, device-loss and application speech behavior across engines.
- Cross-platform signed installer/runtime integration, updater assets, and final clean-install or product-replacement approval.
- Any changes to Python, recording/casting architecture, external player protocols, toolkit, workflows, release versions or tokens/credentials.

These are dependency and compatibility considerations, not requests to implement them now. Where existing features use the same path, either prove the existing behavior survives or keep the feature unavailable to the experimental backend; the libVLC path must remain fully operational.

## 4. Engine separation

### 4.1 Proposed placement of responsibilities

- **`iptv-core`** retains the widget-free `PlaybackRequest`, `StreamHeaders`, session events/actions, launch gate, cache plan, preferred tracks and typed configuration. Backend choice can be represented as a small value type and parsed from config here. Keep engine-native handles, render APIs and libloading out of the core. Reuse existing types first.
- **`iptv-vlc`** remains the VLC C binding and implementation. Keep its dynamic lookup, native options and behavior intact. Any adapter should forward the existing operations without changing their meaning.
- **Proposed `crates/iptv-mpv`** owns libmpv library discovery, API-version checking, required symbol loading, C data conversions, engine lifecycle, commands, observations, resource cleanup and sanitized native error classification. This crate exposes only safe Rust data/operations. Use `libloading` already in workspace dependencies. Native `unsafe` is contained and documented there; no new native dependency is required to build the VLC-only configuration.
- **`iptv-app`** owns the selected engine, worker request delivery, common event dispatch, native wx surface ownership, keyboard, menus, state announcements and focus. A small adapter or focused module owns backend dispatch. `WxMediaCtrl` fallback is still application-owned and its widget operations stay on the GUI thread.
- **External MPV** retains its existing IPC module and launch behavior. An embedded session is not an external process or a third player window.

The existing interface consults the core playback policy and uses one application transport adapter. The adapter dispatches to VLC, optional libmpv, or the pre-existing basic player and feeds normalized results back to the same core session. External player launching remains separate.

Use a concrete enum/adapter if that is the smallest legible implementation. A Rust trait may be justified by testability or native ownership, but a full engine plug-in framework, a new policy state machine, and broad rewrites of `main.rs` are outside the first review. Brandon should choose the final adapter shape. Localize backend-specific branches to it and its construction/teardown code; ordinary UI handlers should consume common operations and capability data.

### 4.2 Minimal contract at the seam (names are proposals)

| Operation or observation | Cross-engine meaning |
| --- | --- |
| `prepare` / load | Construct the explicitly selected engine off the GUI thread. Load the immutable, preprocessed request and options. Distinguish queue acceptance, native command acknowledgement, media readiness and actual start. |
| `stop` / shutdown | Cancel the current generation immediately at the policy/UI boundary; order native stop after any in-flight load; signal completion only once the engine relinquishes its request. Final native destruction occurs off the GUI thread, respecting render-thread lifetime. |
| `set_paused(bool)` | Absolute pause/resume state rather than a toggle against possibly stale native state. Pausing an opening request has defined deferred behavior. User pause is distinct from buffering. |
| `set_volume`, `set_muted` | Existing logical volume and mute controls, with a truthful backend range/capability. Apply before or at confirmed playback as appropriate; never alter system master volume or the screen reader. |
| snapshot / normalized events | Session generation, load sequence, phase, confirmed start, natural end/error/stop, buffering, position and duration if available, seekability, capabilities and track snapshot only as supported. A property that is unavailable remains unknown. |
| track selection (conditional) | Request an opaque engine-local audio track ID for the current load, then confirm the selected ID. Common labels and existing preference policy remain the app's responsibility. |
| render target (where supported) | Native surface token and visibility supplied by the app. No wx object or GUI operation is owned by the core or the C client worker. |

The common result should be an owned Rust value with a small explicit error classification (unavailable, incompatible runtime, unsupported operation, invalid source, open failed, interrupted, native failure). Translated messages belong to the application. Do not propagate raw library or provider strings directly to user-facing text. Use existing abstractions and terminology wherever possible.

## 5. Settings and backward compatibility

Suggested storage key `internal_player_backend` with stable string values `"vlc"` and `"mpv"`. The exact key and labels are subject to maintainer approval. Keep the established `media_player: "Built-in Player"`, `"MPV"` (external) and custom executable path unchanged. Never store a translated UI string as the new value.

- Absent, null, malformed or unrecognized values resolve to VLC. Respect an explicit valid MPV preference even when the binary is absent, so the user can understand and change it. Consider preserving unknown future values during ordinary load/save while using VLC as the effective fallback.
- Add a dedicated radio submenu or setting under Options, for example “Built-in playback engine”, “VLC (default)” and “MPV (experimental)”. Use non-conflicting menu IDs outside the existing 32-value player range. The checked state represents the saved preference; a separate localized status reflects the active engine, availability and whether a change is pending.
- Changing the preference affects the next accepted built-in playback, including entry points that explicitly request built-in playback. Do not reload the current channel, change a recording job, modify external-player selection, or steal focus merely because a setting changes. Announce when the new choice will take effect. On stop and next play, use the new choice only after the previous engine's ownership has settled.
- Use the existing transactional checked save pattern ([`Persist::set_and_save_checked`][checked-save]) or its maintainer-approved equivalent. If disk save fails, restore the previous selection and announce the failure. No partial config reset.
- Review settings backup/import and portable/installed behavior in [`settings_backup.rs`][backup]. When appropriate, include this Rust-specific preference in the supported settings round trip; imported Python settings without the key continue to use VLC. Test upgrade, downgrade to a reader that ignores unknown keys, corrupt configuration recovery, and missing library without losing unrelated preferences.
- No automatic download of a binary, modification of system PATH or external-player executable path reuse. Startup may warm the selected internal engine on a worker. Default VLC startup/preloading behavior stays unchanged, and an unselected MPV library is never loaded.

## 6. libmpv client and native lifetime

### 6.1 Versioned dynamic loading

At review time the latest published upstream release is [mpv v0.42.0][mpv-release]; its pinned client header declares client API **2.6**. Treat this as a candidate reference, not a proven platform or minimum-version matrix. Select and document a tested runtime/architecture/API-version floor before implementing. Use the actual pinned headers, not layout guesses or an unversioned Rust wrapper. Compare the major ABI and the minimum minor version required by the symbols/features used; reject incompatible ABI or missing mandatory symbols without panicking. An optional missing capability must be represented explicitly.

Prefer the existing `libloading` style. Resolve an app-controlled absolute runtime path from a trusted installation/package location first, then a clearly specified, supported system library location. Windows may use `libmpv-2.dll`, Linux the matching `libmpv.so.2`, and macOS the matching dylib, subject to the selected distribution. Do not search the current working directory, playlist paths, arbitrary URL locations or user-supplied executable names for DLLs. Verify dependency search behavior, architecture, provenance and version. Retain the loaded library until every client, renderer, native callback and function pointer is dead. Do not fetch a DLL or attempt to repair it during startup.

Use a small auditable C ABI wrapper with correct `#[repr(C)]` layouts and widths from [client.h at v0.42.0][mpv-client]. Check `mpv_create` for null, initialize options in the documented phase, check `mpv_initialize` and every fallible command, and pair allocations with the documented free functions. Copy event data before the next `mpv_wait_event`, including nested property nodes. Do not free API-owned event pointers. Convert strings safely, reject embedded NUL when marshaling, validate optional node formats and lengths, and keep borrowed pointers from crossing threads. Handle initialization failure even before a client has fully started. The safe wrapper never exposes the pointer, raw event buffers or unsanitized native log payloads to the rest of the app.

Set deterministic options before initialization, such as disabling automatic configuration/script loading and native/default key handling where supported by the selected version. Disable a standalone window unless an approved video target is valid. Use application commands for transport. This prevents a personal mpv configuration from unexpectedly running scripts or overriding backend choices. Do not enable terminal logging or an externally reachable IPC server for libmpv. Document any specific capability that cannot be disabled or supplied by the selected binary, and test that the app does not inherit unsafe settings.

### 6.2 Threading, sequencing and cancellation

Follow the current worker pattern rather than performing native initialization, network opening, blocking commands or termination inside a wx handler. For libmpv, prefer one native client/event owner thread with bounded command/message delivery. It processes command requests and drains events with no busy spin. A finite event wait or a wake mechanism based on the documented client API can service the command queue with bounded latency. If using a wake callback, it only signals readiness; no GUI access, reentrant libmpv calls or ownership transfer occurs inside it. Asynchronous API reply IDs correlate commands and results. Events are copied to managed values and posted through the existing app worker delivery mechanism. Coalesce frequently changing snapshots (position, cache) while keeping terminal events and command replies reliable; on queue overflow, resynchronize state or fail the active request safely. Never infer media readiness from a dropped event.

Use `PlaybackSession::generation()` for play/stop and a per-native-load attempt identifier for reconnect or replacement within the same session. Capture both at enqueue time. Each accepted MPV `loadfile` command belongs to one active attempt; retain the libmpv playlist entry identity from START_FILE/END_FILE events where available. Do not label events with whatever generation is current when they are received. Either serialize replacement through the old END_FILE boundary and track the new START_FILE identity, or isolate attempts so delayed native events cannot become part of a newer attempt. New selection invalidates old observers and pending track replies. Stale or duplicate events may settle their own native ownership but must not publish UI, affect history, enable controls, reconnect, or set a bookmark.

- Stop during native initialization or load invalidates the request immediately. When the worker finishes, it retires the canceled handle without ever starting obsolete media. The user can keep browsing meanwhile.
- Stop and subsequent start must be ordered; a slow stop still counts toward provider connection limits until the engine actually settles. Retain the existing stop-ownership accounting (including the `vlc_stop_done` principle). Failed queue send, dead worker and missing acknowledgement are distinct from a completed stop.
- Switch engines on the next play only after the prior active engine is quiescent or the request is visibly waiting/fails cleanly. Avoid two streams, two audio outputs, or an accidental provider-slot overrun. Close, repeated stop, quit, suspend/resume and a failed loader should be idempotent.
- No waits on worker termination or native stop while the UI holds a `RefCell` borrow. Release renderer resources on their owner thread before the native handle is destroyed. Keep render surface ownership valid until native rendering stops; disconnect callbacks, wake/drain the event loop, terminate/destroy according to the C API, then release the library. Prevent callback-after-drop. If a native call hangs, retain its ownership and keep the UI responsive with a clear error; do not force-free live pointers or hard-kill threads. In-process native failures cannot be fully isolated from the application process, which is an experimental risk compared with external MPV.
- Keep the existing low-frequency player tick and subtitle sampling policy. Do not add a per-frame GUI polling loop for status. Use the active backend's snapshots and bounded deliveries.

### 6.3 Map C API events to the existing session semantics

The C API distinguishes command results from real playback. The following mapping is provisional until the exact behavior is observed with the pinned runtime and fixtures.

| MPV input | Adapter meaning / existing policy |
| --- | --- |
| Accepted async `loadfile`, command reply success, START_FILE | Acknowledgement/opening. No `EngineEvent::Started` yet. Pending operations and buffer/start deadline remain owned by the current attempt. |
| FILE_LOADED | Media opened, properties may become available. Still insufficient by itself to prove audible playback. |
| PLAYBACK_RESTART plus consistent active-media state/progress | Candidate confirmation for the current initial load. Establish evidence from actual clock/active decoding and appropriate pause/seeking/cache flags. Emit `Started` once for an attempt that really starts. Later seek/restart events update state only. For a paused-at-start request, define explicit confirmed-ready/paused semantics and test the transition. |
| `pause`, `paused-for-cache`, `seeking` observations | User pause, cache buffering and seek are separate conditions. Feed buffering into `note_buffering` only with evidence for the current playback attempt. Never treat a user pause as a stalled stream. |
| END_FILE with EOF | Evaluate the existing live/expected-TS rollover path and on-demand end semantics. EOF can also occur on incomplete network content. Classify using the request and actual state, not the reason alone. |
| END_FILE due to explicit stop or superseded replacement | Finish the native ownership of that attempt. Never trigger an unexpected-stop recovery or announce failure for a user stop. |
| END_FILE error / rejected command | Deliver a sanitized typed error for the relevant request. Loader/ABI failures are availability failures; media failures follow the existing bounded session policy where supported. |
| Redirect, shutdown, unknown or event overflow | Correlate generation and entry identity; distinguish deliberate teardown, internal media redirection and unexpected failure. Recover state from the active native snapshot where possible; otherwise stop with actionable feedback. |

The reviewed session constants already specify a 30-second startup deadline, six reconnect attempts and a separate six-rollover budget; delays/backoff are implemented in the core. Keep a single owner of recovery. No extra auto-reopen loop in the native adapter. Exact MPV internal network retry behavior needs verification so that the app's retry limits and provider connection accounting remain valid. For the prototype, an unsupported recovery case stops safely and is documented, while VLC behavior is unchanged.

At the reviewed Rust revision, [the built-in live launch][history] records recent history when the app returns from `play_builtin`, with deduplicated confirmation as a backstop, even when play confirmation is not available. The pending recording queue separately requires confirmation. Avoid silently changing existing libVLC history behavior. For MPV, agree with Brandon on a narrow rule that a failed experimental start cannot create a false history entry or consume a queue ticket. Prefer recording successful MPV playback only on confirmed start; if this requires a wider history-policy change, defer unsupported history/queue integration until separately reviewed.

## 7. Video embedding, audio, privacy and capability gates

### 7.1 Video presentation

Upstream [client.h][mpv-client] and [render.h][mpv-render] describe two integration routes. Neither creates native wx accessibility or automatically solves focus.

| Route | Advantages and limitations | Recommendation |
| --- | --- | --- |
| Native window embedding via `wid` | Smaller on Win32 and X11. MPV creates/controls a native video child, which requires correct pointer-width/handle conversion, event and focus handling, and child lifetime checks. A zero/invalid handle can have platform-specific effects. Wayland is not covered by this path. | Consider a Windows-only first visual prototype in the frame's existing video panel, with verified parent handle, visibility and keyboard handling. |
| libmpv render API | More control over the application-owned surface. Needs compatible graphics context/renderer, update callbacks, context/thread ownership and correct render/display synchronization; OpenGL is one documented route. | Preferred candidate for a broader cross-platform visual implementation after the first review, particularly where window embedding is unsafe. |
| Audio-only | Native library plays sound, while the app owns keyboard/status UI; no video renderer enters the first slice. | Useful initial bridge if the video surface is not yet validated. Clearly limit the supported path and keep video playback available through VLC. |

For a `wid` candidate, supply a validated wx-owned native parent before playback/VO creation and use the exact platform conversion documented by upstream. Never feed an invalid/unrealized handle or `wid=0` as a generic hide command. Prefer a dedicated video child that does not compete with wxMediaCtrl for rendering; retain the existing fallback's widget without loading media into it when MPV owns the request. The app continues to control layout, window close, fullscreen and keyboard focus. Verify resize, maximize, DPI scaling, hide/show, minimize/restore and surface destruction on the selected platform. Hidden/audio-only use disables video rather than creating a detached MPV window. Do not expose native on-screen controls as accessibility controls.

For a render API candidate, create the render context before first VO creation, keep any graphics context current on its owning thread, and signal frame updates without calling unrelated client functions inside the rendering callback. Schedule drawing with the host's supported wx graphics surface. Ensure the renderer is freed before client teardown, including on exceptional paths. Assess D3D/OpenGL/software support against the selected build and current wxDragon capabilities; no second toolkit. OpenGL context creation, GPU interoperability and Wayland/macOS behavior remain implementation-validation tasks, not established support.

### 7.2 Audio and audio tracks

Use MPV's software `volume` and `mute` properties, not `ao-volume` or platform system controls. Preserve the existing app range (0–200) only if the chosen MPV configuration safely supports it, including an explicit checked `volume-max`. Otherwise expose an honest bounded experimental range and preserve the user's stored VLC preference without overwriting it. Apply saved audio volume and mute request atomically enough to prevent a loud transient on first output, reconnect or track change. Do not introduce normalization, EQ, resampling policy, pass-through or automatic audio-device switching as part of this slice. Compare matched playback at equal perceived levels. No claims that MPV inherently sounds better.

Audio tracks are candidates for the first slice: observe `track-list` using structured node data and map audio entries (including ID, language, title, selection and any documented useful track metadata). Treat an absent/pending list distinctly from an empty list. Values may change after media opens or on a live stream update. Use the native ID as a checked, load-local token, never a global persisted ID or presumed zero-based index. Reuse [preferred audio selection][tracks] where it can be expressed using common labels/slots. Include human-readable fallbacks for missing language/title, and avoid treating all language tracks as audio description. Confirm `aid` after requesting a selection before announcing success or writing remembered selection. On refusal or stale track response, keep the real selected track and previously saved preference. Do not let rapid track-list refresh re-read unchanged items or replace the focused menu selection. Defer audio-device selection until backend-specific mapped device IDs, unavailable-device handling and real USB/Bluetooth tests are agreed; never pass a saved VLC-specific device token unchanged to libmpv.

### 7.3 Stream request handling and secrets

Preserve the application-resolved `PlaybackRequest` URL and `StreamHeaders`. Use structured C command arguments (`mpv_command_node_async`, or a verified equivalent), not a shell command string or unescaped config fragments. Use documented per-file options for header and network parameters where available and ensure their lifetimes end with the request. Candidate properties/options include `user-agent`, `referrer`, `http-header-fields` and `http-proxy`. Treat option values as structured data with the required list encoding for the pinned API; verify precedence, exact request bytes and the reset contract. See [mpv input commands and properties][mpv-input] and [options][mpv-options]. Exact supported options and structured list syntax must be proven on the candidate runtime.

Handle the canonical User-Agent, Referer, Origin, Cookie, Authorization and extra headers without leaking, double-escaping, or reusing one provider's credentials for another. Reject malformed or injection-prone header data (CR/LF, NUL) and preserve the existing precedence and policy. Clear all request-specific options, including headers, start position and proxy, on replacement. Test URLs with spaces, Unicode and punctuation, multiple headers, commas, authenticated streams and redirects; check headers arrive exactly once at the intended local test endpoint and are not forwarded inappropriately across origins. Test HTTP/HTTPS proxy and TLS verification behavior on the actual build, because backend support differs. Never disable certificate validation to make a stream play. In the prototype, allow only explicitly exercised request categories and report unsupported required headers/proxy selections before attempting playback. Do not silently drop mandatory authentication or fall back to another engine that could send a duplicate request.

Use redacted diagnostic categories, native version, platform, attempt token, timings, state and sanitized error codes. Raw provider URLs, query strings, tokens, cookies, headers and local usernames/file paths stay out of spoken messages, issue attachments and ordinary logs. Native logs must be filtered or disabled by default; diagnostics are opt-in and sanitized before sharing. Respect existing application logging behavior. Experimental support does not change playlist fetching, authentication, CA trust, redirect policies or provider session ownership.

## 8. Parity inventory for later slices

The adapter should make future extension possible without growing MPV-specific paths in the rest of the app. Do not claim parity until each supported behavior is exercised.

| Feature | Integration requirement / evidence |
| --- | --- |
| Live streaming and recovery | Preserve `CachePlan`, the 500 ms quick-start target, saved base/max (defaults 25/30 s), Dispatcharr exception, no playback-rate manipulation, gradual retry adjustment and expected-TS rollover. Candidate mpv options `cache`, `cache-secs`, `cache-pause`, `cache-pause-wait`, `cache-pause-initial` and demuxer caps have different semantics from VLC. Measure first audible output and steady-state cushion with a local paced/stalled stream, including short files and byte-cap limitations. Do not equate configured seconds with measured buffer. |
| Live buffer / time-shift / HLS cap | Reuse the app's interception, relay/buffer-view and HLS rendition resolution. Preserve buffer bypass and provider connection accounting. Never open the original stream a second time when the local buffer owns it; avoid an independent native disk-cache substitute for the existing rewind feature. |
| Seek, resume, recordings, VOD and queue | Map seconds/double positions to checked integer milliseconds only when finite and valid; unknown/unsupported duration or seek remains unknown. Respect seekability, resume guard, position checkpointing, stable identities, natural end, auto-next, queue ownership and per-media rate policy. Live speed remains 1.0; local rate support is a separately tested feature. |
| Subtitles and speech | Initially capability-gate unavailable features. Later use documented timed-text/track properties where tested (`sub-text`, `sub-start`, `sub-end`, track identity, media clock). Preserve one cue manager, repeated identical cue text, generation/seek clears, sidecar behavior, current/previous cue review and TTS privacy/device policy. Distinguish timed text from bitmap/unknown/unverified formats. Property notifications can coalesce; validate short cues and never double-speak. Existing external MPV IPC and VLC subtitle paths remain unchanged. |
| Player controls, fullscreen, status, preferences | Route existing app actions through the active engine. Unsupported controls must emit one clear accessible explanation or be disabled with an explanation in the existing menu/help. Use capability-based checks, not a blanket assumption that every non-basic engine supports everything. Keep sleep fade, volume/mute, channel history, keyboard shortcuts, F1 help and focus semantics. |
| Recording/DVR, casting, archive downloads, exports | Keep current FFmpeg and cast logic independent of the playback engine; a player change must not interrupt a scheduled recording, mutate its format, change the stream owner, or duplicate provider connections. Test the existing shared player actions and background jobs. |
| Cross-platform and updates | Validate native video, audio output, accessibility and libmpv runtime distribution separately on each supported OS and architecture before claiming support. Retain existing signed asset/update rules and VLC/FFmpeg behavior. |

Do not expand the first PR to close this inventory. Keep an explicit list of unsupported paths while the experimental backend remains opt-in.

## 9. Accessibility and localization

Use wxDragon's established native menu/choice/slider controls. Both video and audio-only users stay in the application-owned player frame. From the main channel list, Enter starts playback and normal keyboard browsing remains responsive throughout preparation, recovery and error. The initial setting's label and checked state must identify the backend and experimental status with a screen reader. An available/unavailable state is spoken or discoverable as text, not conveyed solely by an icon, disabled control or color. Tab and Shift+Tab traverse real controls in a logical order, Space and existing key bindings work from expected controls, Escape returns to the previous focus target according to the current player behavior. A video surface must not intercept shortcuts intended for the host or create a keyboard trap. Preserve the visible state, accessible name/role and logical ordering when menus are repopulated. Avoid unrequested focus changes when a background loader publishes results, status changes, or a reconnect begins.

Use existing status/live-region priority and announcement settings. Announce preparation, confirmed playback, user stop, and actionable failures once for the current request. Cache/clock sampling is not a continuous speech stream. No stale speech from previous media, no duplicate modal error and live-region announcements. User-controlled volume is separate from screen reader and optional application-owned speech. Preserve high-contrast, scaling and reduced-motion behavior.

Route new static text through the existing patois catalogues and `tr`/`trf` patterns. Use consistent full messages with placeholders; avoid concatenating translated fragments. Add a concise F1 help note at the existing built-in player topic when the feature becomes user-visible, describing experimental limits, default engine and how to revert. Candidate English strings (subject to naming review):

| English intent | Suggested Hungarian |
| --- | --- |
| Built-in playback engine | Beépített lejátszómotor |
| VLC (default) | VLC (alapértelmezett) |
| MPV (experimental) | MPV (kísérleti) |
| The playback engine will change the next time you start playback. | Az új lejátszómotor a következő lejátszás indításakor lép működésbe. |
| The embedded MPV engine is unavailable. Choose VLC in Options or install a supported libmpv runtime. | A beépített MPV-lejátszómotor nem érhető el. Válassza a VLC-t a beállításokban, vagy telepítsen támogatott libmpv futtatókörnyezetet. |
| Audio track selection is unavailable with this playback engine. | Ezzel a lejátszómotorral nem választható hangsáv. |

Translations here are provisional review input rather than catalogue changes. Follow the established English message conventions and review Hungarian wording in the actual context. The app must remain usable in all existing localized languages using its current fallback rules; update catalogues only when actual strings are finalized.

## 10. Distribution, security, and release boundaries

The workspace declares MIT OR Apache-2.0; the native VLC crate declares MIT. MPV's [upstream Copyright and build options][mpv-license] describe default GPL builds and LGPL-capable builds, with dependencies and disabled features affecting the actual result. The application cannot assume that dynamic linkage or a flag such as `-Dgpl=false` alone resolves distribution obligations. Before bundling anything, Brandon should approve the precise library build, licensing/notice/source obligations, ABI and dependency inventory (including FFmpeg, codec and GPU components), reproducible source/version, platform architecture, and checksums from a trusted source. Development tests can use a documented, already available libmpv runtime whose provenance is recorded. Do not commit binaries, add a downloader, or change build workflows in a design or first experimental PR.

Use version-pinned native artifacts only after release review. Test standard and portable installations with and without system libmpv, missing transitive libraries, wrong architecture, a conflicting system version and clean PATH. On supported Linux distributions confirm dependencies/SONAMEs and dynamic loader behavior; on macOS confirm architecture, dylib rpaths and compatible signed distribution; on Windows verify DLL dependency lookup from the intended installation directory and architecture. Prevent duplicate or conflicting native dependency loads between VLC and MPV; measure both coexisting or unload one before using the other as required by the validated build. Treat plugin/codecs discovery and GPU initialization as possible native crash risks. Keep existing FFmpeg resolver, libVLC package and updater manifest behavior unchanged. No workflow edits without Brandon's direct approval; no tag, release, installer or update publication from this work.

## 11. Proposed implementation sequence

| PR or review step | Deliverable | Exit condition |
| --- | --- | --- |
| Design review (this document) | Agreement on boundary, initial platform/media, failure policy, and candidate API/build. | Brandon reviews decisions and identifies the acceptable minimum first implementation scope. |
| First small implementation | Backend preference, minimal isolated engine adapter, worker ordering, safe load/start/stop, existing interface controls, local audio/direct-stream fixture; verified Windows video only if within scope. Add conditional audio tracks if ready. Commit structure should allow review of the preference/adapter/tests without unrelated churn. | New tests pass; default VLC/external paths unchanged; unsupported MPV features are honestly gated; real native and owner-heard evidence recorded for the experimental path. |
| Separate follow-ups as agreed | Video/render completion, track and header compatibility, cache/recovery, subtitle and speech capabilities, other parity and distribution gates. | Each slice has focused tests, source references and human evidence where required. No automatic expansion of the initial PR. |

If a small boundary extraction is necessary before the engine implementation, split that into a behavior-preserving commit (or its own PR at Brandon's preference). Review the VLC forwarding path before extending it. New code should follow repository formatting, lint, dependency pinning, nearby tests and accessible naming conventions. Existing workflows and data remain intact.

Proposed collaboration: Brandon defines and reviews the engine boundary and first implementation foundation; subsequent contributions can be divided into narrowly agreed tasks. I (Tibor) can assist with JAWS and NVDA listening/keyboard tests on Windows, Hungarian localization, focused source reviews and targeted improvements against the approved design. Agree on the responsibilities and scope before substantial implementation.

## 12. Verification plan and acceptance criteria

### 12.1 Deterministic automated and integration tests

Use unit tests next to the code, a fake native adapter or deterministic event trace for session behavior, fake clocks for deadlines, and synthetic media on a private local test server. No paid IPTV account, credentials, internet stream or installed native runtime should be required for ordinary workspace tests. Native tests have explicit prerequisites and report skip/blocked status separately. Do not weaken existing CI.

| ID | Test and observable pass condition |
| --- | --- |
| CFG-1 | No key, malformed key, existing config, external MPV and Custom choices retain documented defaults. Explicit MPV is opt-in. Save/restart/import round trip and failed-save rollback preserve other settings. |
| LOAD-1 | MPV unselected with missing/wrong library: no MPV load; existing VLC behavior unchanged. MPV selected with missing dependency/symbol/ABI: one localized actionable failure, responsive UI, no phantom start, no saved-setting/reset or hidden fallback. |
| LOAD-2 | Successful native init followed by local fixture load. Command result alone does not confirm playback; event sequence and active media confirm once. Wrong source, invalid URL/file or native init error has a clear outcome. |
| RACE-1 | Load A, select B while A opens, receive A's reply/end/track update after B. Only B may publish state; A cannot play, restart, overwrite settings, queue or history after retirement. |
| RACE-2 | Stop during init/load/retry; repeat Stop; close and quit while stop waits. Previous request cannot reappear; completion and library/surface lifetime are safe. Delayed stop retains provider ownership until native termination is known. |
| RACE-3 | Same stream rapid activation, backend switch, load send error, dead worker, stale reply, queue overflow. Existing debounce/limits preserved and no duplicate streams. Immediate retry of a known failed launch is possible. |
| PLAY-1 | Local 15–30 s synthetic tone and short A/V fixture start and stop, pause/resume and mute/volume behave accurately when supported. Audio-only playback never creates a detached window. UI reports actual engine/state. |
| PLAY-2 | Direct local HTTP fixture using a controlled server; test disconnects, error, short content, redirect, repeated play/stop. For any supported live recovery path verify bounded retry and test stop cancellation. Unimplemented path fails clearly without runaway connection. |
| TRACK-1 (conditional) | Fixture with two distinct audio tracks, late publication, duplicate names, unavailable/stale track, and selection failure. Selection changes heard audio only after native confirmation; no false persistence, stale menu or focus theft. |
| A11Y-1 | Native menu IDs, checked values, labels, accessible names and stable choices. Test UI event dispatch, state announcements, control capabilities and no duplicate/stale events through fake transports. |
| REG-1 | Default and external player paths, existing libVLC fallback without runtime, recording/casting/playlist and provider limits unaffected. Run existing core and app tests, including player recovery, hidden video, config and queue regression cases. |
| SEC-1 | Logs/status redaction; invalid header controls/NUL; structured arguments; no implicit library search in current working directory or playlist path; no script/config or external IPC side effects. Test unique request-scoped headers with a controlled endpoint if headers are admitted in the first scope. |
| NATIVE-1 | Candidate runtime architecture/API version, actual symbol availability, resource cleanup and repeat cycles. Observe active audio/video in the supported environment and compare with VLC using the same fixture. |

Suggested local validation matches the current [PR workflow][ci] and README. Use the repository-pinned Rust toolchain and native build prerequisites.

```text
cargo fmt --all -- --check
cargo check --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
git diff --check
```

Run the pinned Python reference parity check used by the existing workflow where the Python checkout is available. If Windows native build fails because its environment is missing wxDragon/MSVC/SDK/CMake/LLVM prerequisites, record that accurately and retest on the required environment. A design-only document changes no executable code, so these implementation commands and all native/manual playback tests remain unrun by this proposal.

### 12.2 Manual Windows evidence (JAWS and NVDA)

Test the same build and deterministic fixtures with JAWS and NVDA separately, using keyboard only. Record toolchain/build commit, OS and screen-reader versions, libmpv runtime and audio device, expected versus actual speech, audible playback, focus destination and evidence of the stop/retry. Keep real provider credentials out of recordings and issue text.

| Scenario | Listener-observable acceptance |
| --- | --- |
| Default/opt-in menu | Existing users remain on VLC. Reach and read the engine setting, recognize MPV as experimental, change it and hear when it applies. Reopen app and revert using only keyboard. No unrelated setting changes. |
| Start, play, pause and stop | Hear preparation once, actual fixture audio, meaningful confirmed start, correct pause/resume/stop feedback, expected volume and mute. Closing or stopping returns focus as in the current built-in player. No ghost audio or delayed obsolete announcement. |
| Rapid channel changes and unavailable library | Navigate while a slow open is pending, stop or switch before completion, then play another fixture. Only the current request is audible. Unavailable library/error is announced once and the user can return to VLC without sighted help. |
| Tracks (if included) | Use existing choice/menu or shortcut to switch between fixture tracks with distinguishable audio. Hear correct names and states, actual selected audio, and refusal if the track disappears. No unwanted re-reading of unchanged choices. |
| Video (if included) | Open/close, resize, maximize and fullscreen using keyboard; retain Tab/Shift+Tab order and logical focus; no detached window, inaccessible keyboard trap or unexpected focus shift. A sighted/physical renderer check separately confirms video is inside the frame. |
| Background features | Browse and use the guide during playback, check that background updates do not repeatedly speak or steal focus. Confirm a recording in progress remains unaffected by backend selection where applicable. |

Add extended owner-heard Windows tests and native Linux/macOS, Orca and VoiceOver tests when those platform paths are introduced. A manual screen-reader test cannot certify video placement, native memory safety or network correctness. Automated tests cannot certify actual speech, perceived audio, physical focus or real-device behavior. Keep the [replacement gate][adr4] separate from this experimental feature review.

### 12.3 Performance and evidence of readiness

Compare against unchanged VLC behavior for playlist-navigation responsiveness during open/recovery, key-to-action latency, first audible sound, stop latency, CPU (idle and active), memory, native resource/handle growth over repeated cycles, double-playback and UI stalls. Use identical input, hardware and measurement conditions; record medians, slow cases and machine/device context. Baseline the Windows loader, loopback HTTP and audio-only cases before setting quantitative thresholds. Use the repository's existing responsiveness budgets and [player tick evidence][tick-note] as regression guardrails; do not claim a fixed throughput or universal startup time. Rapid state updates should be bounded and coalesced, and the GUI thread should not perform blocking native calls.

For each later PR record pass/fail/unrun/blocked separately; provide test names, command output summary, runtime and platform. Any owner-approved waiver follows the existing ADR, with rationale and retest conditions. No automated green result substitutes for owner-heard NVDA acceptance or tested native playback. Do not ship or enable MPV by default from a successful prototype.

## 13. Questions for Brandon

1. Do you prefer extending the existing application transport seam with a small enum/adapter, or extracting a minimal common interface first? The proposed engine crate keeps the core policy and wx GUI independent in either case.
2. Is an independent `internal_player_backend` setting and next-play switching behavior acceptable? Should unavailable MPV fail explicitly (recommended) or offer an explicit one-time user-confirmed VLC fallback? Existing default VLC fallback remains unchanged.
3. Should the first experimental scope be Windows audio/direct HTTP with optional embedded Win32 video, or should Windows video embedding be required in the initial slice? Should other OSes see the setting as unavailable until supported?
4. Which libmpv build/runtime and API floor would you want us to validate? Is runtime-provided, non-bundled libmpv acceptable for the first developer experiment while licensing/package review is deferred?
5. Is first-slice audio track selection desirable if reliable confirmation can be included? Should successful live history for MPV be recorded only on confirmed playback, preserving existing VLC semantics?
6. Which ownership and implementation tasks would you like to take first? I propose reviewing this note and agreeing on one small native/adapter foundation before extending it with focused contributions, accessibility tests and localization.

Feedback on these decisions is welcome. I would like to keep the initial change small enough to review carefully and to prevent any unintended effect on the shipping Python product or current Rust VLC users.

## References and evidence limits

**Source inspected:** the GitHub Rust snapshot above, its workspace/crates, configuration, core playback state machine, app player and worker paths, MPV IPC and track preference modules, existing specification/ADRs and packaging/validation documents. The pinned Python reference's internal player/configuration were also consulted for the parity boundary. Recheck the authoritative Forgejo branch and current revisions before implementation, since the GitHub mirror and Forgejo may diverge. This is a source-level proposal. No application code, tests, native library, workflow or release has been modified. No runtime or implementation tests have been executed for this design.

[discussion]: https://github.com/serrebidev/Accessible-IPTV-Client/issues/126#issuecomment-7808592373
[python-ref]: https://github.com/serrebidev/Accessible-IPTV-Client/tree/64efe0f2a4b12855d00b63e7246f5bc87a1a44e6
[adr2]: https://github.com/serrebidev/Accessible-IPTV-Client-Rust/blob/eea59202adb40e7eaa5cc1cc13d1719e5cd2eb00/docs/adr/0002-workspace-and-accessibility-boundaries.md
[adr3]: https://github.com/serrebidev/Accessible-IPTV-Client-Rust/blob/eea59202adb40e7eaa5cc1cc13d1719e5cd2eb00/docs/adr/0003-wxdragon-first-toolkit.md
[adr4]: https://github.com/serrebidev/Accessible-IPTV-Client-Rust/blob/eea59202adb40e7eaa5cc1cc13d1719e5cd2eb00/docs/adr/0004-replacement-readiness-threshold.md
[glossary]: https://github.com/serrebidev/Accessible-IPTV-Client-Rust/blob/eea59202adb40e7eaa5cc1cc13d1719e5cd2eb00/GLOSSARY.md
[agents]: https://github.com/serrebidev/Accessible-IPTV-Client-Rust/blob/eea59202adb40e7eaa5cc1cc13d1719e5cd2eb00/agents.md
[playback-spec]: https://github.com/serrebidev/Accessible-IPTV-Client-Rust/blob/eea59202adb40e7eaa5cc1cc13d1719e5cd2eb00/docs/specs/0002-playback.md
[core-request]: https://github.com/serrebidev/Accessible-IPTV-Client-Rust/blob/eea59202adb40e7eaa5cc1cc13d1719e5cd2eb00/crates/iptv-core/src/playback.rs#L270-L398
[core-choice]: https://github.com/serrebidev/Accessible-IPTV-Client-Rust/blob/eea59202adb40e7eaa5cc1cc13d1719e5cd2eb00/crates/iptv-core/src/playback.rs#L644-L704
[core-session]: https://github.com/serrebidev/Accessible-IPTV-Client-Rust/blob/eea59202adb40e7eaa5cc1cc13d1719e5cd2eb00/crates/iptv-core/src/playback.rs#L903-L1156
[app-state]: https://github.com/serrebidev/Accessible-IPTV-Client-Rust/blob/eea59202adb40e7eaa5cc1cc13d1719e5cd2eb00/crates/iptv-app/src/main.rs#L910-L1088
[app-worker]: https://github.com/serrebidev/Accessible-IPTV-Client-Rust/blob/eea59202adb40e7eaa5cc1cc13d1719e5cd2eb00/crates/iptv-app/src/main.rs#L12831-L13094
[app-open]: https://github.com/serrebidev/Accessible-IPTV-Client-Rust/blob/eea59202adb40e7eaa5cc1cc13d1719e5cd2eb00/crates/iptv-app/src/main.rs#L13098-L13520
[app-window]: https://github.com/serrebidev/Accessible-IPTV-Client-Rust/blob/eea59202adb40e7eaa5cc1cc13d1719e5cd2eb00/crates/iptv-app/src/main.rs#L13522-L13701
[app-poll]: https://github.com/serrebidev/Accessible-IPTV-Client-Rust/blob/eea59202adb40e7eaa5cc1cc13d1719e5cd2eb00/crates/iptv-app/src/main.rs#L17029-L17498
[app-external]: https://github.com/serrebidev/Accessible-IPTV-Client-Rust/blob/eea59202adb40e7eaa5cc1cc13d1719e5cd2eb00/crates/iptv-app/src/main.rs#L12750-L12800
[ipc]: https://github.com/serrebidev/Accessible-IPTV-Client-Rust/blob/eea59202adb40e7eaa5cc1cc13d1719e5cd2eb00/crates/iptv-core/src/mpv_ipc.rs
[config]: https://github.com/serrebidev/Accessible-IPTV-Client-Rust/blob/eea59202adb40e7eaa5cc1cc13d1719e5cd2eb00/crates/iptv-core/src/config.rs
[checked-save]: https://github.com/serrebidev/Accessible-IPTV-Client-Rust/blob/eea59202adb40e7eaa5cc1cc13d1719e5cd2eb00/crates/iptv-app/src/main.rs#L1282-L1304
[backup]: https://github.com/serrebidev/Accessible-IPTV-Client-Rust/blob/eea59202adb40e7eaa5cc1cc13d1719e5cd2eb00/crates/iptv-core/src/settings_backup.rs
[vlc]: https://github.com/serrebidev/Accessible-IPTV-Client-Rust/blob/eea59202adb40e7eaa5cc1cc13d1719e5cd2eb00/crates/iptv-vlc/src/lib.rs
[history]: https://github.com/serrebidev/Accessible-IPTV-Client-Rust/blob/eea59202adb40e7eaa5cc1cc13d1719e5cd2eb00/crates/iptv-app/src/main.rs#L12568-L12595
[tracks]: https://github.com/serrebidev/Accessible-IPTV-Client-Rust/blob/eea59202adb40e7eaa5cc1cc13d1719e5cd2eb00/crates/iptv-core/src/audiotracks.rs
[tick-note]: https://github.com/serrebidev/Accessible-IPTV-Client-Rust/blob/eea59202adb40e7eaa5cc1cc13d1719e5cd2eb00/docs/validation/0071-player-engine-cpu-and-ticks.md
[ci]: https://github.com/serrebidev/Accessible-IPTV-Client-Rust/blob/eea59202adb40e7eaa5cc1cc13d1719e5cd2eb00/.github/workflows/pull-request.yml
[mpv-release]: https://github.com/mpv-player/mpv/releases/tag/v0.42.0
[mpv-client]: https://github.com/mpv-player/mpv/blob/v0.42.0/include/mpv/client.h
[mpv-render]: https://github.com/mpv-player/mpv/blob/v0.42.0/include/mpv/render.h
[mpv-input]: https://github.com/mpv-player/mpv/blob/v0.42.0/DOCS/man/input.rst
[mpv-options]: https://github.com/mpv-player/mpv/blob/v0.42.0/DOCS/man/options.rst
[mpv-license]: https://github.com/mpv-player/mpv/blob/v0.42.0/Copyright
