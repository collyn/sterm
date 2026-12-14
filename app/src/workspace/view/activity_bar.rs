//! VS Code style activity bar: a narrow icon column at the left edge that switches the side
//! panel between explorer and search and toggles code review.

use warp_core::ui::Icon;
use warpui::{
    elements::{
        ConstrainedBox, Container, CrossAxisAlignment, Element, Flex, MainAxisSize,
        MouseStateHandle, ParentElement, Rect,
    },
    platform::Cursor,
    ui_components::components::{Coords, UiComponent, UiComponentStyles},
};

use crate::{
    appearance::Appearance,
    ui_components::buttons::icon_button,
    workspace::{view::left_panel::ToolPanelView, WorkspaceAction},
};

/// Width of the activity bar column, as in VS Code.
pub const ACTIVITY_BAR_WIDTH: f32 = 48.;
const ACTIVE_MARKER_WIDTH: f32 = 2.;
const ICON_BUTTON_SIZE: f32 = 32.;

/// What the left panel should show after the user clicks `clicked`: clicking the view that is
/// already open collapses the panel, any other click opens that view.
pub fn next_left_panel_state(
    current: Option<ToolPanelView>,
    clicked: ToolPanelView,
) -> Option<ToolPanelView> {
    if current == Some(clicked) {
        None
    } else {
        Some(clicked)
    }
}

/// One icon in the activity bar.
pub struct ActivityBarItem {
    pub icon: Icon,
    pub tooltip: String,
    pub action: WorkspaceAction,
    pub is_active: bool,
    pub mouse_state: MouseStateHandle,
}

pub fn render_activity_bar(
    items: Vec<ActivityBarItem>,
    appearance: &Appearance,
) -> Box<dyn Element> {
    let theme = appearance.theme();
    let active_color = theme.foreground().into_solid();
    let inactive_color = theme.sub_text_color(theme.activity_bar()).into_solid();

    let mut column = Flex::column()
        .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
        .with_main_axis_size(MainAxisSize::Max);

    for item in items {
        let color = if item.is_active {
            active_color
        } else {
            inactive_color
        };
        let tooltip = appearance
            .ui_builder()
            .tool_tip(item.tooltip.clone())
            .build()
            .finish();
        let action = item.action;
        let button = icon_button(appearance, item.icon, item.is_active, item.mouse_state)
            .with_tooltip(move || tooltip)
            .with_style(UiComponentStyles {
                font_color: Some(color),
                height: Some(ICON_BUTTON_SIZE),
                width: Some(ICON_BUTTON_SIZE),
                padding: Some(Coords::uniform(6.)),
                ..Default::default()
            })
            .build()
            .on_click(move |ctx, _, _| ctx.dispatch_typed_action(action.clone()))
            .with_cursor(Cursor::PointingHand)
            .finish();

        let marker = ConstrainedBox::new(
            Rect::new()
                .with_background_color(if item.is_active {
                    theme.focus_border()
                } else {
                    warpui::color::ColorU::transparent_black()
                })
                .finish(),
        )
        .with_width(ACTIVE_MARKER_WIDTH)
        .finish();

        column.add_child(
            ConstrainedBox::new(
                Flex::row()
                    .with_cross_axis_alignment(CrossAxisAlignment::Center)
                    .with_child(marker)
                    .with_child(
                        Container::new(button)
                            .with_horizontal_margin(
                                (ACTIVITY_BAR_WIDTH - ACTIVE_MARKER_WIDTH - ICON_BUTTON_SIZE) / 2.,
                            )
                            .finish(),
                    )
                    .finish(),
            )
            .with_height(ACTIVITY_BAR_WIDTH)
            .finish(),
        );
    }

    ConstrainedBox::new(
        Container::new(column.finish())
            .with_background(theme.activity_bar())
            .finish(),
    )
    .with_width(ACTIVITY_BAR_WIDTH)
    .finish()
}

#[cfg(test)]
#[path = "activity_bar_tests.rs"]
mod tests;
