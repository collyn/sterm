//! Minimap kiểu VS Code: bản thu nhỏ của file ở mép phải editor, có khung đánh dấu vùng đang xem.
//! Bấm hoặc kéo trên minimap để cuộn.

use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use pathfinder_color::ColorU;
use pathfinder_geometry::rect::RectF;
use pathfinder_geometry::vector::{vec2f, Vector2F};
use warpui::elements::Fill;
use warpui::event::DispatchedEvent;
use warpui::{
    AfterLayoutContext, AppContext, Element, Event, EventContext, LayoutContext, PaintContext,
    SizeConstraint,
};

use crate::code::editor::view::CodeEditorViewAction;

/// Rộng của minimap, tính bằng pixel. Mỗi ký tự chiếm 1 pixel ngang như VS Code.
pub const MINIMAP_WIDTH: f32 = 96.;
/// Số cột tối đa được vẽ.
const MAX_COLUMNS: usize = 90;
/// Cao của một dòng trên minimap.
const LINE_HEIGHT: f32 = 2.;

/// Một đoạn ký tự liền nhau cùng màu trên một dòng.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Run {
    pub column: u16,
    pub len: u16,
    /// `None` là màu chữ mặc định của theme.
    pub color: Option<ColorU>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct MinimapData {
    pub lines: Vec<Vec<Run>>,
}

/// Dựng dữ liệu minimap từ text và các khoảng màu (chỉ số ký tự, đã sắp xếp theo vị trí).
pub fn build_minimap_data(text: &str, colors: &[(Range<usize>, ColorU)]) -> MinimapData {
    let mut lines = Vec::new();
    let mut color_index = 0;
    let mut offset = 0usize;
    for line in text.split('\n') {
        let mut runs: Vec<Run> = Vec::new();
        for (column, ch) in line.chars().enumerate() {
            let at = offset + column;
            if column < MAX_COLUMNS && !ch.is_whitespace() {
                while color_index < colors.len() && colors[color_index].0.end <= at {
                    color_index += 1;
                }
                let color = colors
                    .get(color_index)
                    .filter(|(range, _)| range.start <= at)
                    .map(|(_, color)| *color);
                match runs.last_mut() {
                    Some(last)
                        if last.color == color && last.column + last.len == column as u16 =>
                    {
                        last.len += 1;
                    }
                    _ => runs.push(Run {
                        column: column as u16,
                        len: 1,
                        color,
                    }),
                }
            }
        }
        offset += line.chars().count() + 1;
        lines.push(runs);
    }
    MinimapData { lines }
}

/// Cột đặt vạch trên minimap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkColumn {
    Left,
    Right,
}

/// Vạch màu cạnh minimap, tỉ lệ theo cả file: thay đổi git ở trái, lỗi cú pháp ở phải.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MinimapMark {
    /// Dòng (đếm từ 0) bị đánh dấu.
    pub lines: Range<usize>,
    pub color: ColorU,
    pub column: MarkColumn,
}

/// Rộng của vạch.
const MARK_WIDTH: f32 = 3.;

type ScrollCallback = Box<dyn Fn(&mut EventContext, f32)>;

pub struct Minimap {
    data: Arc<MinimapData>,
    default_color: ColorU,
    slider_color: ColorU,
    scroll_top: f32,
    content_height: f32,
    viewport_height: f32,
    dragging: Rc<Cell<bool>>,
    marks: Vec<MinimapMark>,
    on_scroll: Option<ScrollCallback>,
    size: Option<Vector2F>,
    origin: Option<warpui::elements::Point>,
}

impl Minimap {
    pub fn new(
        data: Arc<MinimapData>,
        default_color: ColorU,
        slider_color: ColorU,
        scroll_top: f32,
        content_height: f32,
        viewport_height: f32,
    ) -> Self {
        Self {
            data,
            default_color,
            slider_color,
            scroll_top,
            content_height,
            viewport_height,
            dragging: Rc::new(Cell::new(false)),
            marks: Vec::new(),
            on_scroll: None,
            size: None,
            origin: None,
        }
    }

    pub fn marks(mut self, marks: Vec<MinimapMark>) -> Self {
        self.marks = marks;
        self
    }

    /// Trạng thái kéo dùng chung với view, vì element được dựng lại sau mỗi lần cuộn.
    pub fn drag_state(mut self, dragging: Rc<Cell<bool>>) -> Self {
        self.dragging = dragging;
        self
    }

    /// Gọi khi người dùng bấm hoặc kéo, kèm `scroll_top` mới của editor.
    pub fn on_scroll(mut self, callback: ScrollCallback) -> Self {
        self.on_scroll = Some(callback);
        self
    }

    fn total_height(&self) -> f32 {
        self.data.lines.len() as f32 * LINE_HEIGHT
    }

    /// Dịch dọc của nội dung minimap khi file dài hơn khung, tỉ lệ với vị trí cuộn.
    fn content_offset(&self, view_height: f32) -> f32 {
        let overflow = (self.total_height() - view_height).max(0.);
        let scrollable = (self.content_height - self.viewport_height).max(1.);
        overflow * (self.scroll_top / scrollable).clamp(0., 1.)
    }

    fn scroll_top_for(&self, local_y: f32, view_height: f32) -> f32 {
        let minimap_y = local_y + self.content_offset(view_height);
        let ratio = minimap_y / self.total_height().max(1.);
        let target = ratio * self.content_height - self.viewport_height / 2.;
        target.clamp(0., (self.content_height - self.viewport_height).max(0.))
    }
}

impl Element for Minimap {
    fn layout(
        &mut self,
        constraint: SizeConstraint,
        _ctx: &mut LayoutContext,
        _app: &AppContext,
    ) -> Vector2F {
        let size = vec2f(MINIMAP_WIDTH, constraint.max.y());
        self.size = Some(size);
        size
    }

    fn after_layout(&mut self, _ctx: &mut AfterLayoutContext, _app: &AppContext) {}

    fn paint(&mut self, origin: Vector2F, ctx: &mut PaintContext, _app: &AppContext) {
        self.origin = Some(warpui::elements::Point::from_vec2f(
            origin,
            ctx.scene.z_index(),
        ));
        let size = self.size.unwrap_or_default();
        let offset = self.content_offset(size.y());
        let first_line = (offset / LINE_HEIGHT).floor() as usize;
        let last_line =
            (((offset + size.y()) / LINE_HEIGHT).ceil() as usize).min(self.data.lines.len());

        for line in first_line..last_line {
            let y = line as f32 * LINE_HEIGHT - offset;
            for run in &self.data.lines[line] {
                let color = run.color.unwrap_or(self.default_color);
                // Mờ đi một chút để minimap không lấn át code.
                let color = ColorU::new(color.r, color.g, color.b, 150);
                ctx.scene
                    .draw_rect_with_hit_recording(RectF::new(
                        origin + vec2f(run.column as f32, y),
                        vec2f(run.len as f32, LINE_HEIGHT - 0.5),
                    ))
                    .with_background(Fill::Solid(color));
            }
        }

        // Vạch git và lỗi, thu cả file vào chiều cao minimap nếu file dài.
        let total_height = self.total_height().max(LINE_HEIGHT);
        let scale = if total_height > size.y() {
            size.y() / total_height
        } else {
            1.
        };
        for mark in &self.marks {
            let top = mark.lines.start as f32 * LINE_HEIGHT * scale;
            let bottom = mark.lines.end as f32 * LINE_HEIGHT * scale;
            let x = match mark.column {
                MarkColumn::Left => 0.,
                MarkColumn::Right => size.x() - MARK_WIDTH,
            };
            ctx.scene
                .draw_rect_with_hit_recording(RectF::new(
                    origin + vec2f(x, top),
                    vec2f(MARK_WIDTH, (bottom - top).max(2.)),
                ))
                .with_background(Fill::Solid(mark.color));
        }

        // Khung vùng đang xem.
        let total = self.total_height();
        let slider_top = self.scroll_top / self.content_height.max(1.) * total - offset;
        let slider_height = (self.viewport_height / self.content_height.max(1.) * total)
            .min(size.y())
            .max(8.);
        ctx.scene
            .draw_rect_with_hit_recording(RectF::new(
                origin + vec2f(0., slider_top.max(0.)),
                vec2f(size.x(), slider_height),
            ))
            .with_background(Fill::Solid(self.slider_color));
    }

    fn dispatch_event(
        &mut self,
        event: &DispatchedEvent,
        ctx: &mut EventContext,
        _app: &AppContext,
    ) -> bool {
        let (Some(origin), Some(size), Some(z_index)) = (self.origin, self.size, self.z_index())
        else {
            return false;
        };
        let bounds = RectF::new(origin.xy(), size);
        let Some(event) = event.at_z_index(z_index, ctx) else {
            return false;
        };
        let target = match event {
            Event::LeftMouseDown { position, .. } if bounds.contains_point(*position) => {
                self.dragging.set(true);
                Some(*position)
            }
            Event::LeftMouseDragged { position, .. } if self.dragging.get() => Some(*position),
            Event::LeftMouseUp { .. } if self.dragging.get() => {
                self.dragging.set(false);
                return true;
            }
            _ => None,
        };
        let Some(position) = target else {
            return false;
        };
        let new_top = self.scroll_top_for(position.y() - origin.y(), size.y());
        if let Some(callback) = &self.on_scroll {
            callback(ctx, new_top);
        }
        true
    }

    fn size(&self) -> Option<Vector2F> {
        self.size
    }

    fn origin(&self) -> Option<warpui::elements::Point> {
        self.origin
    }
}

/// Hành động gửi về view khi người dùng bấm hoặc kéo trên minimap.
pub fn scroll_action(scroll_top: f32) -> CodeEditorViewAction {
    CodeEditorViewAction::MinimapScrollTo(scroll_top)
}

#[cfg(test)]
#[path = "minimap_tests.rs"]
mod tests;
