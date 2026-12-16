use super::{color_for_name, crc8, hsl_to_color, NameColors};
use warpui::color::ColorU;

#[test]
fn crc8_matches_the_standard_check_value() {
    assert_eq!(crc8(b"123456789"), 0xF4);
}

#[test]
fn hsl_primary_colors() {
    assert_eq!(hsl_to_color(0., 1., 0.5), ColorU::new(255, 0, 0, 255));
    assert_eq!(hsl_to_color(120., 1., 0.5), ColorU::new(0, 255, 0, 255));
    assert_eq!(hsl_to_color(240., 1., 0.5), ColorU::new(0, 0, 255, 255));
}

#[test]
fn same_name_same_color_different_names_differ() {
    let colors = NameColors {
        saturation: 65.,
        lightness: 65.,
    };
    assert_eq!(color_for_name(b"count", colors), color_for_name(b"count", colors));
    assert_ne!(color_for_name(b"count", colors), color_for_name(b"total", colors));
}
