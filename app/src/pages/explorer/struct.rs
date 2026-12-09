use super::*;

/// Decoded embedded official `vscode-icons` bundle holding the parsed theme, raw manifest JSON, and all 1,664 SVG payloads.
#[derive(Clone, Data, Debug)]
pub struct AgentEmbeddedVscodeIconsBundle {
    /// Parsed `VscodeIconTheme` containing all `iconDefinitions`, `light` overrides, and VS Code language mappings.
    pub(crate) theme: Arc<VscodeIconTheme>,
    /// Raw UTF-8 `vsicons-icon-theme.json` manifest extracted from the compiled-in bundle.
    pub(crate) manifest_json: String,
    /// Map from SVG basename (e.g. `"file_type_rust.svg"`) to raw UTF-8 SVG payload bytes.
    pub(crate) svg_by_name: HashMap<String, Vec<u8>>,
    /// Materialization directory where lazily written `.svg` icons reside on native targets.
    pub(crate) icons_dir: PathBuf,
}

/// Declarative `euv` component rendering the right VS Code Explorer directory tree pane.
#[component]
#[derive(Clone, CustomDebug, Data, Props)]
pub struct CodeTreePane {
    /// Shared reactive agent client state backing workspace directory entries.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) state: Option<AgentClientState>,
    /// Active theme tokens snapshot for this render pass.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
}

/// Declarative `euv` component rendering the code viewer and syntax-highlighted editor surface.
#[component]
#[derive(Clone, CustomDebug, Data, Props)]
pub struct CodeEditorSurface {
    /// Shared reactive agent client state backing open file content.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) state: Option<AgentClientState>,
    /// Active theme tokens snapshot for this render pass.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// `true` when rendered inside a compact mobile full-screen sheet.
    #[get(type(copy))]
    pub(crate) is_mobile: bool,
}

/// Declarative `euv` component rendering the full-screen Mobile code viewer modal overlay.
#[component]
#[derive(Clone, CustomDebug, Data, Props)]
pub struct CodeViewerModal {
    /// Shared reactive agent client state backing the code viewer overlay.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) state: Option<AgentClientState>,
    /// Active theme tokens snapshot for this render pass.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
}

/// Declarative `euv` component rendering the right-anchored Mobile/Tablet Files Explorer slide-over drawer.
#[component]
#[derive(Clone, CustomDebug, Data, Props)]
pub struct MobileFilesDrawer {
    /// Shared reactive agent client state backing the files drawer.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) state: Option<AgentClientState>,
    /// Active theme tokens snapshot for this render pass.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
}
