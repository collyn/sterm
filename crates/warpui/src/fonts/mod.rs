#[cfg(native)]
#[cfg_attr(not(macos), allow(dead_code))]
pub mod font_kit;

#[cfg(test)]
#[path = "text_layout_test.rs"]
mod text_layout_tests;

pub use warpui_core::fonts::*;

#[cfg(test)]
pub(crate) use text_layout_tests::{collect_glyph_indices, init_fonts};

#[cfg(all(test, target_os = "macos"))]
pub(crate) use text_layout_tests::collect_line_caret_position_starts;

/// Bật hoặc tắt ligature và dáng chữ thay thế của font đơn cách. Không làm gì trên nền tảng
/// không dùng bộ xếp chữ winit.
pub fn set_font_ligatures(enabled: bool) {
    #[cfg(winit)]
    crate::windowing::winit::fonts::set_font_ligatures(enabled);
    #[cfg(not(winit))]
    let _ = enabled;
}
