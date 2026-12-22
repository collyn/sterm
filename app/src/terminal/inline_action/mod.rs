//! Rendering helpers for inline actions (requested scripts and commands) that are not yet
//! [`warpui::View`] components. Used by SSH Warpification.

pub(crate) mod content_item_spacing;
pub(crate) mod inline_action_header;
pub(crate) mod inline_action_icons;
pub(crate) mod keyboard_navigable_buttons;
pub(crate) mod requested_action;
pub(crate) mod requested_script;
