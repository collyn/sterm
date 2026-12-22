use super::inline_action_icons::icon_size;
use warpui::elements::Container;
use warpui::{AppContext, Element};

/// Horizontal padding of a content item.
pub(crate) const CONTENT_HORIZONTAL_PADDING: f32 = 20.;

/// The space in between each content item.
pub(crate) const CONTENT_ITEM_VERTICAL_MARGIN: f32 = 16.;

pub(crate) trait WithContentItemSpacing {
    /// Returns a [`Container`] with standard margin and padding values applied to be rendered as a
    /// "content item".
    fn with_content_item_spacing(self) -> Container;

    /// Like [`Self::with_content_item_spacing`], with additional left margin to align with
    /// the icon column.
    fn with_agent_output_item_spacing(self, app: &AppContext) -> Container;
}

impl WithContentItemSpacing for Box<dyn Element> {
    fn with_content_item_spacing(self) -> Container {
        Container::new(self)
            .with_horizontal_margin(CONTENT_HORIZONTAL_PADDING)
            .with_margin_bottom(CONTENT_ITEM_VERTICAL_MARGIN)
    }

    fn with_agent_output_item_spacing(self, app: &AppContext) -> Container {
        let left_margin = CONTENT_HORIZONTAL_PADDING + icon_size(app) + 16.;
        Container::new(self)
            .with_margin_left(left_margin)
            .with_margin_right(CONTENT_HORIZONTAL_PADDING)
            .with_margin_bottom(CONTENT_ITEM_VERTICAL_MARGIN)
    }
}
