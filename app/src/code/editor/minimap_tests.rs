use super::*;

fn red() -> ColorU {
    ColorU::new(255, 0, 0, 255)
}

#[test]
fn whitespace_is_skipped_and_runs_are_split_by_it() {
    let data = build_minimap_data("ab  cd", &[]);
    assert_eq!(
        data.lines,
        vec![vec![
            Run {
                column: 0,
                len: 2,
                color: None
            },
            Run {
                column: 4,
                len: 2,
                color: None
            },
        ]]
    );
}

#[test]
fn colored_ranges_split_runs_and_apply_across_lines() {
    // "ab\ncd": màu đỏ cho ký tự chỉ số 1 ("b") và chỉ số 3 ("c").
    let colors = vec![(1..2, red()), (3..4, red())];
    let data = build_minimap_data("ab\ncd", &colors);
    assert_eq!(
        data.lines[0],
        vec![
            Run {
                column: 0,
                len: 1,
                color: None
            },
            Run {
                column: 1,
                len: 1,
                color: Some(red())
            },
        ]
    );
    assert_eq!(
        data.lines[1],
        vec![
            Run {
                column: 0,
                len: 1,
                color: Some(red())
            },
            Run {
                column: 1,
                len: 1,
                color: None
            },
        ]
    );
}

#[test]
fn columns_past_the_limit_are_dropped() {
    let text = "x".repeat(200);
    let data = build_minimap_data(&text, &[]);
    assert_eq!(
        data.lines[0],
        vec![Run {
            column: 0,
            len: MAX_COLUMNS as u16,
            color: None
        }]
    );
}

#[test]
fn empty_lines_are_kept_so_line_numbers_line_up() {
    let data = build_minimap_data("a\n\nb", &[]);
    assert_eq!(data.lines.len(), 3);
    assert!(data.lines[1].is_empty());
}

fn minimap(lines: usize, scroll_top: f32) -> Minimap {
    let data = MinimapData {
        lines: vec![Vec::new(); lines],
    };
    // 100 dòng code cao 20px mỗi dòng, khung nhìn 400px.
    Minimap::new(
        Arc::new(data),
        red(),
        red(),
        scroll_top,
        lines as f32 * 20.,
        400.,
    )
}

#[test]
fn short_file_does_not_scroll_the_minimap() {
    let m = minimap(50, 300.);
    assert_eq!(m.content_offset(600.), 0.);
}

#[test]
fn long_file_scrolls_minimap_in_proportion() {
    // 1000 dòng: minimap cao 2000px, khung 600px, cuộn hết cỡ thì dịch 1400px.
    let top = minimap(1000, 0.);
    assert_eq!(top.content_offset(600.), 0.);
    let end = minimap(1000, 1000. * 20. - 400.);
    assert!((end.content_offset(600.) - 1400.).abs() < 0.01);
}

#[test]
fn clicking_centres_the_viewport_on_the_clicked_line_and_clamps() {
    let m = minimap(100, 0.);
    // 100 dòng * 2px = 200px. Bấm ở y=100 (giữa file) → giữa nội dung 2000px = 1000, trừ nửa khung.
    assert!((m.scroll_top_for(100., 600.) - 800.).abs() < 0.01);
    assert_eq!(m.scroll_top_for(0., 600.), 0.);
    assert_eq!(m.scroll_top_for(10_000., 600.), 100. * 20. - 400.);
}

#[test]
fn empty_text_builds_no_runs() {
    let data = build_minimap_data("", &[]);
    assert!(data.lines.iter().all(|line| line.is_empty()));
}
