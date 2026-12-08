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
