use super::*;

/// Explicit cross-platform boot configuration for Desktop, Mobile (iOS/Android/HarmonyOS), and Headless verification hosts.
#[derive(Clone, Data, Debug, New)]
pub struct AgentBootSpec {
    /// Host operating system backend to emulate or run.
    #[get(type(copy))]
    pub(crate) platform: PlatformKind,
    /// Initial rendering pipeline mode (`Auto`, `Software`, `Hardware`, or `Hybrid`).
    #[get(type(copy))]
    pub(crate) mode: RenderMode,
    /// Initial logical viewport width in logical pixels / dp.
    #[get(type(copy))]
    pub(crate) logical_width: u32,
    /// Initial logical viewport height in logical pixels / dp.
    #[get(type(copy))]
    pub(crate) logical_height: u32,
    /// Active workspace root directory path.
    pub(crate) workspace_root: PathBuf,
    /// Initial execution permission posture (`AskAlways` .. `Yolo`).
    #[get(type(copy))]
    pub(crate) permission_mode: PermissionMode,
    /// Display scale factor / device pixel ratio (`1.0` default).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) initial_scale: f32,
    /// Hardware notch / home indicator safe-area insets.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) safe_area: SafeAreaInsets,
}
