//! Breadcrumb row shown above a file's editor.

use std::path::Path;

use warpui::elements::{
    ConstrainedBox, Container, CrossAxisAlignment, Element, Flex, Hoverable, MainAxisSize,
    MouseStateHandle, ParentElement, Text,
};
use warpui::platform::Cursor;

use crate::appearance::Appearance;
use crate::workspace::WorkspaceAction;

const BREADCRUMB_HEIGHT: f32 = 22.;
const SEPARATOR: &str = "›";
const FALLBACK_SEGMENT_COUNT: usize = 3;

/// Path segments to show: relative to the project root when the file is inside it, otherwise the
/// last three components.
pub fn breadcrumb_segments(path: &Path, root: Option<&Path>) -> Vec<String> {
    let relative = root.and_then(|root| path.strip_prefix(root).ok());
    let components: Vec<String> = match relative {
        Some(relative) => relative
            .components()
            .filter_map(|component| component.as_os_str().to_str())
            .map(str::to_string)
            .collect(),
        None => {
            let all: Vec<String> = path
                .components()
                .filter_map(|component| component.as_os_str().to_str())
                .filter(|name| *name != "/" && *name != "\\")
                .map(str::to_string)
                .collect();
            let start = all.len().saturating_sub(FALLBACK_SEGMENT_COUNT);
            all[start..].to_vec()
        }
    };
    components
}

/// Clicking the row reveals the project explorer.
pub fn render_breadcrumbs(
    segments: Vec<String>,
    mouse_state: MouseStateHandle,
    appearance: &Appearance,
) -> Box<dyn Element> {
    let theme = appearance.theme();
    let ui_font = appearance.ui_font_family();
    let font_size = appearance.ui_font_size();
    let muted = theme.sub_text_color(theme.editor_background()).into_solid();
    let emphasized = theme.foreground().into_solid();
    let last = segments.len().saturating_sub(1);

    let mut row = Flex::row()
        .with_cross_axis_alignment(CrossAxisAlignment::Center)
        .with_main_axis_size(MainAxisSize::Min)
        .with_spacing(6.);
    for (index, segment) in segments.into_iter().enumerate() {
        let color = if index == last { emphasized } else { muted };
        row.add_child(
            Text::new_inline(segment, ui_font, font_size)
                .with_color(color)
                .finish(),
        );
        if index != last {
            row.add_child(
                Text::new_inline(SEPARATOR, ui_font, font_size)
                    .with_color(muted)
                    .finish(),
            );
        }
    }

    let row = Hoverable::new(mouse_state, |_| row.finish())
        .on_click(|ctx, _, _| ctx.dispatch_typed_action(WorkspaceAction::RevealProjectExplorer))
        .with_cursor(Cursor::PointingHand)
        .finish();

    ConstrainedBox::new(
        Container::new(row)
            .with_horizontal_padding(12.)
            .with_background(theme.editor_background())
            .finish(),
    )
    .with_height(BREADCRUMB_HEIGHT)
    .finish()
}

#[cfg(test)]
#[path = "breadcrumbs_tests.rs"]
mod tests;
