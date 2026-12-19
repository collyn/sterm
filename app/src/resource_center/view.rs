use warpui::{
    elements::{
        Align, ConstrainedBox, Container, CrossAxisAlignment, Element, Flex, ParentElement,
        SavePosition, Shrinkable,
    },
    fonts::Weight,
    platform::Cursor,
    presenter::ChildView,
    ui_components::components::{UiComponent, UiComponentStyles},
    windowing::{StateEvent, WindowManager},
    AppContext, Entity, FocusContext, SingletonEntity, TypedActionView, View, ViewContext,
    ViewHandle, WindowId,
};

use super::{
    constants::HEADER_FONT_SIZE,
    keybindings_page::{KeybindingsEvent, KeybindingsView},
};
use crate::ui_components::{buttons::icon_button, window_focus_dimming::WindowFocusDimming};
use crate::{
    appearance::Appearance,
    workspace::{WorkspaceAction, PANEL_HEADER_HEIGHT},
};
use warpui::elements::MouseStateHandle;

pub enum ResourceCenterEvent {
    Close,
    Escape,
}

/// Right-side panel that lists keyboard shortcuts.
pub struct ResourceCenterView {
    close_mouse_state: MouseStateHandle,
    header_dimming_mouse_state: MouseStateHandle,
    keybindings_view: ViewHandle<KeybindingsView>,
    window_id: WindowId,
}

#[derive(Debug, Clone)]
pub enum ResourceCenterAction {
    Close,
}

impl ResourceCenterView {
    pub fn new(ctx: &mut ViewContext<Self>) -> Self {
        let keybindings_view = ctx.add_typed_action_view(KeybindingsView::new);
        ctx.subscribe_to_view(&keybindings_view, move |me, _, event, ctx| {
            me.handle_keybindings_event(event, ctx);
        });

        // Subscribe to window state changes for focus dimming updates
        let state_handle = WindowManager::handle(ctx);
        ctx.subscribe_to_model(&state_handle, |_me, _, event, ctx| match &event {
            StateEvent::ValueChanged { current, previous } => {
                if WindowManager::did_window_change_focus(ctx.window_id(), current, previous) {
                    ctx.notify();
                }
            }
        });

        Self {
            close_mouse_state: Default::default(),
            header_dimming_mouse_state: Default::default(),
            keybindings_view,
            window_id: ctx.window_id(),
        }
    }

    fn handle_keybindings_event(&mut self, event: &KeybindingsEvent, ctx: &mut ViewContext<Self>) {
        match event {
            KeybindingsEvent::Escape => {
                ctx.emit(ResourceCenterEvent::Escape);
            }
        }
    }

    fn focus(&self, ctx: &mut ViewContext<Self>) {
        ctx.focus(&self.keybindings_view);
    }

    /// Focuses the keyboard shortcuts list.
    pub fn show(&mut self, ctx: &mut ViewContext<Self>) {
        self.focus(ctx);
        ctx.notify();
    }

    pub fn close(&mut self, ctx: &mut ViewContext<Self>) {
        ctx.notify();
        ctx.emit(ResourceCenterEvent::Close)
    }

    fn render_close_button(&self, appearance: &Appearance) -> Box<dyn Element> {
        SavePosition::new(
            icon_button(
                appearance,
                crate::ui_components::icons::Icon::X,
                false,
                self.close_mouse_state.clone(),
            )
            .build()
            .on_click(|ctx, _, _| ctx.dispatch_typed_action(WorkspaceAction::ToggleKeybindingsPage))
            .with_cursor(Cursor::PointingHand)
            .finish(),
            "resource_center_close_button",
        )
        .finish()
    }

    fn render_header(&self, appearance: &Appearance, app: &AppContext) -> Box<dyn Element> {
        const HEADER_VERTICAL_PADDING: f32 = 5.;
        const HEADER_HORIZONTAL_PADDING: f32 = 6.;

        let title = Shrinkable::new(
            1.0,
            Align::new(
                Container::new(
                    appearance
                        .ui_builder()
                        .wrappable_text(crate::t!("resource-center-keyboard-shortcuts"), false)
                        .with_style(UiComponentStyles {
                            font_family_id: Some(appearance.ui_font_family()),
                            font_size: Some(HEADER_FONT_SIZE),
                            font_weight: Some(Weight::Semibold),
                            ..Default::default()
                        })
                        .build()
                        .finish(),
                )
                .with_padding_left(6.)
                .finish(),
            )
            .left()
            .finish(),
        )
        .finish();

        let header_element = ConstrainedBox::new(
            Container::new(
                Flex::row()
                    .with_children([title, self.render_close_button(appearance)])
                    .with_cross_axis_alignment(CrossAxisAlignment::Center)
                    .finish(),
            )
            .with_padding_left(HEADER_HORIZONTAL_PADDING)
            .with_padding_right(HEADER_HORIZONTAL_PADDING)
            .with_padding_top(HEADER_VERTICAL_PADDING)
            .with_padding_bottom(HEADER_VERTICAL_PADDING)
            .finish(),
        )
        .with_height(PANEL_HEADER_HEIGHT)
        .finish();

        // Apply dimming if window is not focused
        WindowFocusDimming::apply_panel_header_dimming(
            header_element,
            self.header_dimming_mouse_state.clone(),
            PANEL_HEADER_HEIGHT,
            appearance.theme().surface_1().into(),
            self.window_id,
            app,
        )
    }
}

impl Entity for ResourceCenterView {
    type Event = ResourceCenterEvent;
}

impl TypedActionView for ResourceCenterView {
    type Action = ResourceCenterAction;

    fn handle_action(&mut self, action: &ResourceCenterAction, ctx: &mut ViewContext<Self>) {
        match action {
            ResourceCenterAction::Close => self.close(ctx),
        }
    }
}

impl View for ResourceCenterView {
    fn ui_name() -> &'static str {
        "ResourceCenter"
    }

    fn on_focus(&mut self, focus_ctx: &FocusContext, ctx: &mut ViewContext<Self>) {
        if focus_ctx.is_self_focused() {
            self.focus(ctx);
        }
    }

    fn render(&self, app: &AppContext) -> Box<dyn Element> {
        let appearance = Appearance::as_ref(app);
        Flex::column()
            .with_child(self.render_header(appearance, app))
            .with_child(
                Shrinkable::new(1., ChildView::new(&self.keybindings_view).finish()).finish(),
            )
            .finish()
    }
}
