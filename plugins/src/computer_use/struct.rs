use super::*;

/// Structured metadata for one running desktop application exposed by the OS accessibility tree.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ComputerUseAppInfo {
    /// Human-readable application name.
    pub(crate) name: String,
    /// Operating system process identifier when available.
    #[get(type(copy))]
    pub(crate) pid: Option<u32>,
    /// Number of accessible top-level windows currently exposed.
    #[get(type(copy))]
    pub(crate) window_count: usize,
}

/// Structured accessibility tree node captured from a desktop application without screenshots.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ComputerUseNodeInfo {
    /// Depth relative to the inspected application root (`0` = root).
    #[get(type(copy))]
    pub(crate) depth: usize,
    /// Normalized accessibility role (e.g. `button`, `text_field`, `window`).
    pub(crate) role: String,
    /// Human-readable accessible name / label.
    pub(crate) name: String,
    /// Optional current text value or placeholder summary.
    pub(crate) value: String,
    /// Advertised native OS accessibility actions on this element.
    pub(crate) actions: Vec<String>,
    /// Active accessibility state flags (e.g. `focused`, `enabled`, `editable`).
    pub(crate) states: Vec<String>,
}

/// Unified structured report returned by `ComputerUsePlugin` commands and LLM tools.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ComputerUseReport {
    /// Whether the accessibility operation succeeded.
    #[get(type(copy))]
    pub(crate) ok: bool,
    /// Active OS accessibility backend label.
    pub(crate) backend: String,
    /// Target application name when scoped to a single application.
    pub(crate) target_app: String,
    /// Human-readable summary or error message.
    pub(crate) summary: String,
    /// Listed running accessible applications (populated by `list_apps` / `status`).
    pub(crate) apps: Vec<ComputerUseAppInfo>,
    /// Captured or matched accessibility elements (populated by `inspect_tree` / `find_elements`).
    pub(crate) nodes: Vec<ComputerUseNodeInfo>,
    /// Whether capture output was truncated by depth or node budgets.
    #[get(type(copy))]
    pub(crate) truncated: bool,
    /// Compact 1-line-per-node accessibility tree with stable short refs (`e1..`).
    #[new(skip)]
    #[serde(default)]
    pub(crate) compact_tree: String,
    /// Post-action semantic diff (`~/+/-`) against the previous cached snapshot.
    #[new(skip)]
    #[serde(default)]
    pub(crate) diff_text: String,
    /// Count of omitted diff or tree lines when output was truncated.
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) remaining_count: usize,
    /// `true` when a 3-boundary safety guard paused execution pending explicit confirmation.
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) requires_confirmation: bool,
    /// Structured safety escalation details when `requires_confirmation` is `true`.
    #[new(skip)]
    #[get(skip)]
    #[serde(default)]
    pub(crate) escalation: Option<ComputerUseEscalation>,
    /// Resolved operating system process identifier of the inspected target application.
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) target_pid: Option<u32>,
}

/// Live desktop accessibility and screen-recording permission posture for the current host process.
#[derive(Clone, Copy, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ComputerUsePermissionStatus {
    /// Whether OS accessibility trust is currently granted to this process.
    #[get(type(copy))]
    pub(crate) accessibility_trusted: bool,
    /// Whether OS screen-recording trust is currently granted to this process.
    #[get(type(copy))]
    pub(crate) screen_recording_trusted: bool,
    /// Whether the host OS version requires screen-recording trust for accessibility tree reads (macOS 26+).
    #[get(type(copy))]
    pub(crate) screen_recording_required: bool,
    /// Detected macOS major version (`0` on non-macOS targets or when unavailable).
    #[get(type(copy))]
    pub(crate) macos_major_version: u32,
}

/// Compact accessibility node assigned a stable short reference (`e1`, `e2`, ...) within a cached window snapshot.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ComputerUseCompactNode {
    /// Short stable element reference within the owning snapshot entry.
    pub(crate) ref_id: String,
    /// Depth relative to the inspected application root.
    #[get(type(copy))]
    pub(crate) depth: usize,
    /// Normalized lowercase accessibility role.
    pub(crate) role: String,
    /// Human-readable accessible name or label.
    pub(crate) name: String,
    /// Bounded current text value.
    pub(crate) value: String,
    /// Filtered decision-relevant accessibility states.
    pub(crate) states: Vec<String>,
    /// Stable structural fingerprint `(depth, role, name, occurrence_idx)` used to preserve `ref_id`.
    pub(crate) fingerprint: String,
}

/// Single semantic change entry between two consecutive accessibility snapshots.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ComputerUseDiffEntry {
    /// Change category (`Added`, `Removed`, or `Changed`).
    #[get(type(copy))]
    pub(crate) kind: ComputerUseDiffKind,
    /// Stable short reference of the affected element.
    pub(crate) ref_id: String,
    /// Compact rendered diff line beginning with `+`, `-`, or `~`.
    pub(crate) line: String,
}

/// Bounded semantic accessibility diff produced when updating a [`ComputerUseSnapshotCache`] entry.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ComputerUseSemanticDiff {
    /// Emitted diff entries (capped to `max_lines`).
    pub(crate) entries: Vec<ComputerUseDiffEntry>,
    /// Newline-joined diff text (empty when unchanged or on initial capture).
    pub(crate) text: String,
    /// `true` when additional diff entries were omitted due to `max_lines`.
    #[get(type(copy))]
    pub(crate) truncated: bool,
    /// Number of diff entries omitted beyond `max_lines`.
    #[get(type(copy))]
    pub(crate) remaining_count: usize,
}

/// Cached compact accessibility snapshot keyed by `(pid, window_key)`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ComputerUseSnapshotEntry {
    /// Owning process identifier (`0` when scoped solely by name).
    #[get(type(copy))]
    pub(crate) pid: u32,
    /// Normalized lowercase application or window key.
    pub(crate) window_key: String,
    /// Next monotonic numeric suffix for newly assigned `e<n>` refs.
    #[get(type(copy))]
    pub(crate) next_ref_seq: usize,
    /// Ordered compact nodes from the most recent capture.
    pub(crate) nodes: Vec<ComputerUseCompactNode>,
}

/// Bounded FIFO snapshot cache retaining compact accessibility trees for semantic diffing and ref resolution.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ComputerUseSnapshotCache {
    /// Maximum number of `(pid, window_key)` entries retained simultaneously.
    #[get(type(copy))]
    pub(crate) max_entries: usize,
    /// Stored snapshot entries ordered oldest-to-newest for FIFO eviction.
    pub(crate) entries: Vec<ComputerUseSnapshotEntry>,
}

/// Structured safety-boundary escalation returned instead of executing an unconfirmed high-risk UI action.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ComputerUseEscalation {
    /// Triggered confirmation boundary category.
    #[get(type(copy))]
    pub(crate) boundary: ComputerUseSafetyBoundary,
    /// Machine-readable status string (`"requires_confirmation"`).
    pub(crate) status: String,
    /// Matched keyword that triggered the escalation.
    pub(crate) matched_keyword: String,
    /// Target accessibility selector or ref being inspected.
    pub(crate) selector: String,
    /// Requested action verb name.
    pub(crate) action: String,
    /// Human-readable explanation of why confirmation is required.
    pub(crate) reason: String,
}

/// One sequential action step inside a `computer_use_batch` request.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ComputerUseBatchStep {
    /// Explicit CSS-like accessibility selector (optional when `ref_id` is supplied).
    pub(crate) selector: String,
    /// Optional compact snapshot reference (e.g. `"e2"`) resolved when `selector` is empty.
    pub(crate) ref_id: String,
    /// Native OS accessibility action verb.
    #[get(type(copy))]
    pub(crate) action: ComputerUseActionKind,
    /// Optional text payload for `SetValue` or `TypeText`.
    #[new(skip)]
    #[get(skip)]
    #[serde(default)]
    pub(crate) value: Option<String>,
    /// Optional requested post-step delay hint in milliseconds.
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) wait_ms: u64,
    /// Whether the user explicitly confirmed a 3-boundary safety escalation for this step.
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) confirmed: bool,
}

/// Per-step execution record emitted by [`ComputerUsePlugin::execute_batch_with`].
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ComputerUseBatchStepOutcome {
    /// Zero-based index of this step within the input batch.
    #[get(type(copy))]
    pub(crate) index: usize,
    /// Resolved selector executed or evaluated for this step.
    pub(crate) selector: String,
    /// Action verb name for this step.
    pub(crate) action: String,
    /// `true` when this step executed successfully.
    #[get(type(copy))]
    pub(crate) ok: bool,
    /// `true` when this step halted due to a 3-boundary safety escalation.
    #[get(type(copy))]
    pub(crate) requires_confirmation: bool,
    /// Concise per-step diagnostic or confirmation message.
    pub(crate) message: String,
}

/// Aggregated outcome of a sequential `computer_use_batch` execution with stop-on-first-failure.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ComputerUseBatchOutcome {
    /// `true` when every step in the batch succeeded without error or escalation.
    #[get(type(copy))]
    pub(crate) ok: bool,
    /// Number of steps actually attempted before completion or halt.
    #[get(type(copy))]
    pub(crate) executed_count: usize,
    /// Total number of steps supplied in the batch request.
    #[get(type(copy))]
    pub(crate) total_count: usize,
    /// `true` when the batch halted on a step requiring explicit user confirmation.
    #[get(type(copy))]
    pub(crate) requires_confirmation: bool,
    /// Recorded outcomes for steps up to and including any failing or escalating step.
    pub(crate) outcomes: Vec<ComputerUseBatchStepOutcome>,
    /// Trailing semantic accessibility diff text captured after the batch ran.
    pub(crate) diff_text: String,
    /// `true` when the trailing semantic diff exceeded its line budget.
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) diff_truncated: bool,
    /// Number of diff lines omitted from `diff_text`.
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) diff_remaining_count: usize,
    /// Zero-based index of the first failing or escalating step, if any.
    #[new(skip)]
    #[get(skip)]
    #[serde(default)]
    pub(crate) failed_index: Option<usize>,
    /// Safety escalation payload when `requires_confirmation` is `true`.
    #[new(skip)]
    #[get(skip)]
    #[serde(default)]
    pub(crate) escalation: Option<ComputerUseEscalation>,
}

/// Bounds-clamped zoom crop rectangle and magnified output dimensions with reverse coordinate mapping.
#[derive(Clone, Copy, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ComputerUseZoomBounds {
    /// Clamped crop left offset in source frame pixels.
    #[get(type(copy))]
    pub(crate) x: u32,
    /// Clamped crop top offset in source frame pixels.
    #[get(type(copy))]
    pub(crate) y: u32,
    /// Clamped crop width in source frame pixels.
    #[get(type(copy))]
    pub(crate) width: u32,
    /// Clamped crop height in source frame pixels.
    #[get(type(copy))]
    pub(crate) height: u32,
    /// Magnified output width in pixels (`width * scale`).
    #[get(type(copy))]
    pub(crate) output_width: u32,
    /// Magnified output height in pixels (`height * scale`).
    #[get(type(copy))]
    pub(crate) output_height: u32,
    /// Effective integer magnification factor (`1..=4`).
    #[get(type(copy))]
    pub(crate) scale: u32,
    /// Total source frame width in pixels.
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) frame_width: u32,
    /// Total source frame height in pixels.
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) frame_height: u32,
}

/// Optional first-party plugin providing cross-platform OS Accessibility Computer Use via `xa11y`.
#[derive(Clone, Data, Debug)]
pub struct ComputerUsePlugin {
    /// Immutable plugin manifest describing views, commands, and LLM tools.
    pub(crate) manifest: PluginManifest,
    /// Most recent accessibility operation report for workbench inspection.
    #[get(skip)]
    pub(crate) last_report: Option<ComputerUseReport>,
    /// Bounded snapshot cache enabling stable short refs and post-action semantic diffs.
    pub(crate) snapshot_cache: ComputerUseSnapshotCache,
}
