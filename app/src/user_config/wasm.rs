use std::path::Path;

use warpui::ModelContext;

use crate::themes::theme::WarpThemeConfig;

impl super::WarpConfig {
    pub fn new(_ctx: &mut ModelContext<Self>) -> Self {
        Self {
            theme_config: WarpThemeConfig::new(),
        }
    }
}

/// Loads all themes relative to the `workflow_path`.
pub fn load_theme_configs(_theme_path: &Path) -> WarpThemeConfig {
    // There's no local filesystem for wasm, so we'll never be able to retrieve
    // themes from any path.
    Default::default()
}
