use warpui::elements::{DraggableState, MouseStateHandle};
use warpui::{AppContext, SingletonEntity};

use super::FileTreeItem;
use crate::code::icon_from_file_path;
use crate::settings::CodeSettings;
use crate::ui_components::item_highlight::ImageOrIcon;
use crate::{appearance::Appearance, ui_components::icons::Icon};

/// Màu thư mục theo loại tên, gần bộ Material Icon Theme của VS Code.
/// Thư mục không thuộc loại nào dùng xám xanh mặc định, không tô ngẫu nhiên.
fn folder_color_from_name(name: &str) -> warp_core::ui::theme::Fill {
    let name_lower = name.to_lowercase();
    let rgb = |r, g, b| warpui::color::ColorU::new(r, g, b, 255);
    let color = match name_lower.as_str() {
        // Mã nguồn chính.
        "src" | "source" | "sources" | "lib" | "libs" | "crates" | "packages" | "core" => {
            rgb(102, 187, 106)
        }
        // Dependencies và môi trường: xanh lá nhạt.
        "node_modules" | "vendor" | ".venv" | "venv" | "env" | "target" | "__pycache__"
        | "bower_components" => rgb(129, 170, 98),
        // Build output: đỏ nhạt.
        "dist" | "build" | "out" | "output" | "release" | "bin" | ".next" | ".nuxt" => {
            rgb(229, 115, 115)
        }
        // Tài liệu: xanh dương.
        "docs" | "doc" | "documentation" | "wiki" | "specs" | "spec" | "plans" => {
            rgb(66, 165, 245)
        }
        // Web, tĩnh: xanh dương sáng.
        "public" | "static" | "www" | "web" | "site" => rgb(41, 182, 246),
        // Test: xanh ngọc.
        "test" | "tests" | "__tests__" | "spec_tests" | "e2e" | "playwright-report"
        | "playwright-report-regression" | "coverage" | "cypress" => rgb(38, 198, 166),
        // Script, công cụ: xám đậm.
        "scripts" | "script" | "tools" | "tooling" | "tasks" | "ci" | "docker" => {
            rgb(120, 144, 156)
        }
        // Cấu hình: tím xanh.
        "config" | "configs" | "configuration" | "settings" | ".config" | ".vscode"
        | ".idea" | ".github" | ".git" | ".gitnexus" | ".claude" | ".agent" | ".agents"
        | ".gemini" | ".cloudflare" | ".astro" => rgb(126, 134, 200),
        // Tài nguyên, ảnh, font: vàng cam.
        "assets" | "asset" | "images" | "img" | "icons" | "fonts" | "media" | "resources"
        | "res" | "styles" | "css" | "themes" => rgb(255, 183, 77),
        // Giao diện, trang, route: cam đỏ.
        "app" | "pages" | "views" | "routes" | "screens" | "layouts" | "templates" => {
            rgb(239, 108, 80)
        }
        // Thành phần, tiện ích: xanh lá ngọc.
        "components" | "component" | "ui" | "widgets" | "utils" | "util" | "helpers"
        | "shared" | "common" | "features" | "modules" | "services" => rgb(92, 184, 126),
        // Hooks, state: tím.
        "hooks" | "store" | "stores" | "state" | "context" | "contexts" | "redux" => {
            rgb(171, 130, 220)
        }
        // API, dữ liệu, server: cam.
        "api" | "apis" | "server" | "backend" | "db" | "database" | "migrations" | "data"
        | "models" | "schemas" | "functions" | "firebase" | "controllers" => rgb(255, 152, 67),
        _ => rgb(144, 164, 174),
    };
    warp_core::ui::theme::Fill::Solid(color)
}

impl FileTreeItem {
    pub(super) fn to_render_state(
        &self,
        is_expanded: Option<bool>,
        app: &AppContext,
    ) -> RenderState {
        let appearance = Appearance::as_ref(app);
        match self {
            FileTreeItem::File {
                metadata,
                mouse_state_handle,
                depth,
                draggable_state,
            } => {
                let display_name = metadata
                    .path
                    .file_name()
                    .map(ToOwned::to_owned)
                    .unwrap_or_else(|| String::from("File"));

                let icon_from_file_path =
                    icon_from_file_path(metadata.path.as_str(), appearance).map(ImageOrIcon::Image);

                RenderState {
                    display_name,
                    icon: icon_from_file_path.unwrap_or(ImageOrIcon::Icon(Icon::File)),
                    is_expanded,
                    depth: *depth,
                    mouse_state: mouse_state_handle.clone(),
                    draggable_state: draggable_state.clone(),
                    is_ignored: metadata.ignored,
                    icon_color_override: None,
                }
            }
            FileTreeItem::DirectoryHeader {
                directory,
                mouse_state_handle,
                depth,
                draggable_state,
            } => {
                let display_name = directory
                    .path
                    .file_name()
                    .map(ToOwned::to_owned)
                    .unwrap_or_else(|| String::from("Folder"));

                let enable_folder_colors = *CodeSettings::as_ref(app).enable_folder_colors;
                let icon_color_override = if enable_folder_colors {
                    Some(folder_color_from_name(&display_name))
                } else {
                    None
                };

                RenderState {
                    display_name,
                    icon: ImageOrIcon::Icon(Icon::Folder),
                    is_expanded,
                    depth: *depth,
                    mouse_state: mouse_state_handle.clone(),
                    draggable_state: draggable_state.clone(),
                    is_ignored: directory.ignored,
                    icon_color_override,
                }
            }
        }
    }
}

pub(super) struct RenderState {
    pub display_name: String,
    pub icon: ImageOrIcon,
    pub is_expanded: Option<bool>,
    pub depth: usize,
    pub mouse_state: MouseStateHandle,
    pub draggable_state: DraggableState,
    pub is_ignored: bool,
    pub icon_color_override: Option<warp_core::ui::theme::Fill>,
}
