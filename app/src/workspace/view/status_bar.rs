//! VS Code style status bar along the bottom edge of the window.

use warpui::elements::{
    ConstrainedBox, Container, CrossAxisAlignment, Element, Flex, Hoverable, MainAxisAlignment,
    MainAxisSize, MouseStateHandle, ParentElement, Text,
};
use warpui::platform::Cursor;

use crate::workspace::WorkspaceAction;

use crate::appearance::Appearance;

pub const STATUS_BAR_HEIGHT: f32 = 22.;
const ITEM_SPACING: f32 = 12.;
const HORIZONTAL_PADDING: f32 = 10.;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusItem {
    pub text: String,
    /// Opens the Source Control view when clicked.
    pub opens_source_control: bool,
}

impl StatusItem {
    fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            opens_source_control: false,
        }
    }

    fn source_control(text: impl Into<String>) -> Self {
        Self {
            opens_source_control: true,
            ..Self::new(text)
        }
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct StatusBarItems {
    pub left: Vec<StatusItem>,
    pub right: Vec<StatusItem>,
}

/// What the status bar knows about the active tab. Missing data hides its item.
#[derive(Clone, Debug, Default)]
pub struct StatusContext {
    pub git_branch: Option<String>,
    pub git_changes: Option<usize>,
    pub language: Option<String>,
    pub is_terminal: bool,
    /// 1-based line, 1-based column and whether the file uses CRLF.
    pub cursor: Option<(usize, usize, bool)>,
    /// Number of syntax errors in the open file; hidden when zero.
    pub syntax_errors: Option<usize>,
}

/// Terminal tabs show the branch and change count; file tabs add the language.
pub fn build_items(context: StatusContext) -> StatusBarItems {
    let mut items = StatusBarItems::default();
    if let Some(branch) = context
        .git_branch
        .filter(|branch| !branch.trim().is_empty())
    {
        items.left.push(StatusItem::source_control(branch));
    }
    if let Some(changes) = context.git_changes.filter(|changes| *changes > 0) {
        // Fluent wraps arguments in invisible bidi isolates, which text layout may draw as boxes.
        let text = crate::t!("status-bar-files-changed", count = changes)
            .replace(['\u{2068}', '\u{2069}'], "");
        items.left.push(StatusItem::source_control(text));
    }
    if !context.is_terminal {
        if let Some(count) = context.syntax_errors.filter(|count| *count > 0) {
            let text = crate::t!("status-bar-syntax-errors", count = count)
                .replace(['\u{2068}', '\u{2069}'], "");
            items.left.push(StatusItem::new(text));
        }
        if let Some((line, column, crlf)) = context.cursor {
            items
                .right
                .push(StatusItem::new(format!("Ln {line}, Col {column}")));
            items.right.push(StatusItem::new("UTF-8"));
            items
                .right
                .push(StatusItem::new(if crlf { "CRLF" } else { "LF" }));
        }
        if let Some(language) = context.language {
            items.right.push(StatusItem::new(language));
        }
    }
    items
}

pub fn render_status_bar(
    items: StatusBarItems,
    mouse_states: &[MouseStateHandle; 2],
    appearance: &Appearance,
) -> Box<dyn Element> {
    let theme = appearance.theme();
    let text_color = theme.status_bar_foreground();
    let ui_font = appearance.ui_font_family();
    let font_size = appearance.ui_font_size();

    // The branch and the change count are the only clickable items, one mouse state each.
    let mut next_state = 0;
    let mut render_group = |group: Vec<StatusItem>| -> Box<dyn Element> {
        Flex::row()
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_spacing(ITEM_SPACING)
            .with_main_axis_size(MainAxisSize::Min)
            .with_children(group.into_iter().map(|item| {
                let label = item.text;
                let text = move || {
                    Text::new_inline(label.clone(), ui_font, font_size)
                        .with_color(text_color)
                        .finish()
                };
                match mouse_states.get(next_state) {
                    Some(state) if item.opens_source_control => {
                        next_state += 1;
                        Hoverable::new(state.clone(), move |_| text())
                            .on_click(|ctx, _, _| {
                                ctx.dispatch_typed_action(WorkspaceAction::ToggleSourceControl)
                            })
                            .with_cursor(Cursor::PointingHand)
                            .finish()
                    }
                    _ => text(),
                }
            }))
            .finish()
    };

    let row = Flex::row()
        .with_cross_axis_alignment(CrossAxisAlignment::Center)
        .with_main_axis_alignment(MainAxisAlignment::SpaceBetween)
        .with_main_axis_size(MainAxisSize::Max)
        .with_child(render_group(items.left))
        .with_child(render_group(items.right))
        .finish();

    ConstrainedBox::new(
        Container::new(row)
            .with_background(theme.status_bar())
            .with_horizontal_padding(HORIZONTAL_PADDING)
            .finish(),
    )
    .with_height(STATUS_BAR_HEIGHT)
    .finish()
}

#[cfg(test)]
#[path = "status_bar_tests.rs"]
mod tests;
