use warpui::assets::asset_cache::AssetSource;
use warpui::elements::{CacheOption, DraggableState, Image, MouseStateHandle};
use warpui::{AppContext, Element, SingletonEntity};

use super::FileTreeItem;
use crate::code::icon_from_file_path;
use crate::code::material_folder_icons::get_folder_icon;
use crate::settings::CodeSettings;
use crate::ui_components::item_highlight::ImageOrIcon;
use crate::{appearance::Appearance, ui_components::icons::Icon};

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

                // Icon theo tên thư mục như Material Icon Theme; tắt công tắc thì dùng icon thư mục chung.
                let icon = if *CodeSettings::as_ref(app).enable_folder_colors {
                    let (closed, open) = get_folder_icon(&display_name).unwrap_or((
                        "bundled/svg/material/folder.svg",
                        "bundled/svg/material/folder-open.svg",
                    ));
                    let path = if is_expanded == Some(true) {
                        open
                    } else {
                        closed
                    };
                    ImageOrIcon::Image(
                        Image::new(AssetSource::Bundled { path }, CacheOption::BySize).finish(),
                    )
                } else {
                    ImageOrIcon::Icon(Icon::Folder)
                };

                RenderState {
                    display_name,
                    icon,
                    is_expanded,
                    depth: *depth,
                    mouse_state: mouse_state_handle.clone(),
                    draggable_state: draggable_state.clone(),
                    is_ignored: directory.ignored,
                    icon_color_override: None,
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
