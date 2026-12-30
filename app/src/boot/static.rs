use super::*;

thread_local! {
    /// Idempotent mount guard preventing duplicate WebAssembly canvas and listener attachment.
    pub(crate) static WEB_AGENT_MOUNTED: Cell<bool> = const { Cell::new(false) };
    /// Persistent live WebAssembly `(App, AgentClientState)` receiving browser DOM canvas events.
    pub(crate) static WEB_AGENT_RUNTIME: RefCell<Option<(App, AgentClientState)>> = const { RefCell::new(None) };
    /// Coalesced dirty flag set by DOM events and reactive wakeups and drained once per `requestAnimationFrame`.
    pub(crate) static WEB_AGENT_NEEDS_FRAME: Cell<bool> = const { Cell::new(true) };
    /// Hidden DOM `<input>` element bridging browser soft keyboards and CJK/IME composition.
    pub(crate) static WEB_AGENT_IME_ELEMENT: RefCell<Option<HtmlElement>> = const { RefCell::new(None) };
    /// Retained DOM event listeners attached to the hidden browser IME proxy element.
    pub(crate) static WEB_AGENT_IME_LISTENERS: RefCell<Vec<WebEventCallback>> = const { RefCell::new(Vec::new()) };
    /// Tracks whether a browser IME composition session is currently in progress.
    pub(crate) static WEB_AGENT_IME_COMPOSING: Cell<bool> = const { Cell::new(false) };
    /// Tracks whether the hidden browser IME proxy `<input>` is currently focused.
    pub(crate) static WEB_AGENT_IME_ACTIVE: Cell<bool> = const { Cell::new(false) };
    /// Retained browser `requestAnimationFrame` callback cancelled on background and restarted on foreground.
    pub(crate) static WEB_AGENT_RAF_CALLBACK: RefCell<Option<WebRafCallback>> = const { RefCell::new(None) };
    /// Active browser `requestAnimationFrame` handle (`None` while idle or background-frozen so 0 frames fire).
    pub(crate) static WEB_AGENT_RAF_ID: Cell<Option<i32>> = const { Cell::new(None) };
    /// Last browser rAF timestamp in milliseconds (`0.0` on boot or resume to prevent `dt` spikes).
    pub(crate) static WEB_AGENT_RAF_LAST_TS: Cell<f64> = const { Cell::new(0.0) };
    /// Cached canvas geometry `(left, top, css_w, css_h, dpr)` maintained by resize and DPR listeners.
    pub(crate) static WEB_AGENT_CACHED_VIEWPORT: Cell<(f64, f64, f64, f64, f32)> = const { Cell::new((0.0, 0.0, 1280.0, 800.0, 1.0)) };
    /// Last CSS rectangle `(left, top, css_w, css_h)` applied to the `<canvas>` element style.
    pub(crate) static WEB_AGENT_APPLIED_VIEWPORT_RECT: Cell<(f64, f64, f64, f64)> = const { Cell::new((0.0, 0.0, 0.0, 0.0)) };
    /// Exact integer physical canvas dimensions `(phys_w, phys_h)` reported by `ResizeObserver`.
    pub(crate) static WEB_AGENT_OBSERVED_PHYS_SIZE: Cell<(u32, u32)> = const { Cell::new((0, 0)) };
    /// Dirty flag raised when `WEB_AGENT_CACHED_VIEWPORT` must be applied to the `<canvas>` and `App`.
    pub(crate) static WEB_AGENT_VIEWPORT_DIRTY: Cell<bool> = const { Cell::new(false) };
    /// Coalesced flag set by resize/visualViewport/ResizeObserver/DPR events and drained once per rAF.
    pub(crate) static WEB_AGENT_PENDING_RESIZE: Cell<bool> = const { Cell::new(false) };
    /// Set once `ResizeObserver` supplies exact CSS dimensions so resize ticks avoid synchronous reflows.
    pub(crate) static WEB_AGENT_OBSERVER_HAS_RECT: Cell<bool> = const { Cell::new(false) };
    /// Single rAF-drained pending pointer-move slot coalescing high-frequency pointer streams.
    pub(crate) static WEB_AGENT_PENDING_POINTER_MOVE: Cell<Option<PointerEvent>> = const { Cell::new(None) };
    /// Single rAF-drained accumulated wheel scroll slot `(pos_x, pos_y, sum_dx, sum_dy)`.
    pub(crate) static WEB_AGENT_PENDING_SCROLL: Cell<Option<(f32, f32, f32, f32)>> = const { Cell::new(None) };
    /// Lock-free mirror of `App::should_pump_frames()` readable without borrowing `WEB_AGENT_RUNTIME`.
    pub(crate) static WEB_AGENT_SHOULD_PUMP: Cell<bool> = const { Cell::new(true) };
    /// DOM timestamp in milliseconds of the latest touch contact used to suppress synthetic mouse hovers.
    pub(crate) static WEB_AGENT_LAST_TOUCH_TS_MS: Cell<f64> = const { Cell::new(-10_000.0) };
    /// FIFO queue preserving browser events that arrived while `WEB_AGENT_RUNTIME` was mutably borrowed.
    pub(crate) static WEB_AGENT_DEFERRED_EVENTS: RefCell<VecDeque<WebAgentDeferredEvent>> = const { RefCell::new(VecDeque::new()) };
    /// Latest connected `<canvas>` element tracked across `WebPlatform` WebGL2-to-Canvas2D handoffs.
    pub(crate) static WEB_AGENT_ACTIVE_CANVAS: RefCell<Option<HtmlCanvasElement>> = const { RefCell::new(None) };
    /// Retained browser `ResizeObserver` instance attached to the active `<canvas>` element.
    pub(crate) static WEB_AGENT_RESIZE_OBSERVER: RefCell<Option<JsValue>> = const { RefCell::new(None) };
    /// Retained browser `matchMedia` DPR change listener pair.
    pub(crate) static WEB_AGENT_DPR_WATCHER: WebDprWatcher = const { RefCell::new(None) };
    /// Consecutive `step_game_frame` render errors used for bounded backoff and recovery.
    pub(crate) static WEB_AGENT_CONSECUTIVE_RENDER_ERRORS: Cell<u32> = const { Cell::new(0) };
    /// Last `(swap_generation, guest_identity, GuestUpdaterSyncState)` pushed from the Web host shell into the active dynamic guest WASM module.
    pub(crate) static WEB_AGENT_LAST_GUEST_UPDATER_SYNC: RefCell<Option<(u64, String, GuestUpdaterSyncState)>> = const { RefCell::new(None) };
}
