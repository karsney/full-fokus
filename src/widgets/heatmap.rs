use iced::alignment::{Horizontal, Vertical};
use iced::event;
use iced::font::{Font, Weight};
use iced::widget::canvas::{self, Event, Frame, Geometry, Path, Text};
use iced::{mouse, Color, Pixels, Point, Rectangle, Renderer, Size, Theme};

#[derive(Debug, Clone)]
pub struct HeatmapDay {
    pub label: String,
    pub minutes: u32,
}

pub struct ActivityHeatmap {
    pub days: Vec<HeatmapDay>, // 364 days (52 weeks x 7 days, Monday-aligned)
    pub empty_color: Color,
    pub accent_color: Color,
    pub tooltip_bg: Color,
    pub tooltip_shadow: Color,
    pub text_color: Color,
    pub muted_color: Color,
    pub hour_unit: &'static str,
    pub min_unit: &'static str,
}

fn format_compact(minutes: u32, h: &str, m: &str) -> String {
    if minutes >= 60 {
        let hrs = minutes / 60;
        let rem = minutes % 60;
        if rem == 0 {
            format!("{hrs} {h}")
        } else {
            format!("{hrs} {h} {rem} {m}")
        }
    } else {
        format!("{minutes} {m}")
    }
}

fn intensity_color(minutes: u32, empty: Color, accent: Color) -> Color {
    let a = if minutes == 0 {
        return empty;
    } else if minutes < 30 {
        0.28
    } else if minutes < 60 {
        0.52
    } else if minutes < 120 {
        0.76
    } else {
        1.0
    };
    Color { a, ..accent }
}

impl<Message> canvas::Program<Message> for ActivityHeatmap {
    type State = Option<usize>;

    fn update(
        &self,
        state: &mut Self::State,
        event: Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> (event::Status, Option<Message>) {
        match event {
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                *state = hit_test(self.days.len(), bounds, cursor);
                (event::Status::Ignored, None)
            }
            Event::Mouse(mouse::Event::CursorLeft) => {
                *state = None;
                (event::Status::Ignored, None)
            }
            _ => (event::Status::Ignored, None),
        }
    }

    fn mouse_interaction(
        &self,
        state: &Self::State,
        _bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if state.is_some() {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }

    fn draw(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Vec<Geometry<Renderer>> {
        let mut frame = Frame::new(renderer, bounds.size());
        let cols = 52usize;
        let rows = 7usize;
        let gap = 3.0f32;
        let cell_w = ((bounds.width - gap * (cols as f32 - 1.0)) / cols as f32).max(4.0);
        let cell_h = ((bounds.height - gap * (rows as f32 - 1.0)) / rows as f32).max(4.0);
        let cell = cell_w.min(cell_h).min(13.0);
        let total_w = cols as f32 * cell + (cols - 1) as f32 * gap;
        let ox = ((bounds.width - total_w) * 0.5).max(0.0);
        let oy = 4.0f32;

        let hovered = hit_test(self.days.len(), bounds, cursor).or(*state);

        for (idx, day) in self.days.iter().enumerate() {
            let col = idx / 7;
            let row = idx % 7;
            if col >= cols {
                break;
            }
            let x = ox + col as f32 * (cell + gap);
            let y = oy + row as f32 * (cell + gap);
            let fill = intensity_color(day.minutes, self.empty_color, self.accent_color);
            let rect = Path::rounded_rectangle(
                Point::new(x, y),
                Size::new(cell, cell),
                2.5.into(),
            );
            frame.fill(&rect, fill);
        }

        if let Some(idx) = hovered {
            if let Some(day) = self.days.get(idx) {
                let col = idx / 7;
                let row = idx % 7;
                let cx = ox + col as f32 * (cell + gap) + cell * 0.5;
                let cy = oy + row as f32 * (cell + gap);
                let tip_w = 138.0;
                let tip_h = 34.0;
                let tx = if cx + tip_w + 10.0 <= bounds.width {
                    cx + 10.0
                } else {
                    (cx - tip_w - 10.0).max(2.0)
                };
                let ty = (cy - tip_h - 4.0).max(0.0);

                let shadow = Path::rounded_rectangle(
                    Point::new(tx, ty + 3.0),
                    Size::new(tip_w, tip_h),
                    8.0.into(),
                );
                frame.fill(&shadow, self.tooltip_shadow);

                let card = Path::rounded_rectangle(
                    Point::new(tx, ty),
                    Size::new(tip_w, tip_h),
                    8.0.into(),
                );
                frame.fill(&card, self.tooltip_bg);

                frame.fill_text(Text {
                    content: day.label.clone(),
                    position: Point::new(tx + 10.0, ty + tip_h * 0.5),
                    color: self.muted_color,
                    size: Pixels(10.5),
                    horizontal_alignment: Horizontal::Left,
                    vertical_alignment: Vertical::Center,
                    ..Text::default()
                });
                frame.fill_text(Text {
                    content: format_compact(day.minutes, self.hour_unit, self.min_unit),
                    position: Point::new(tx + tip_w - 10.0, ty + tip_h * 0.5),
                    color: self.text_color,
                    size: Pixels(10.5),
                    font: Font {
                        weight: Weight::Semibold,
                        ..Font::DEFAULT
                    },
                    horizontal_alignment: Horizontal::Right,
                    vertical_alignment: Vertical::Center,
                    ..Text::default()
                });
            }
        }

        vec![frame.into_geometry()]
    }
}

fn hit_test(len: usize, bounds: Rectangle, cursor: mouse::Cursor) -> Option<usize> {
    let pos = cursor.position_in(bounds)?;
    let cols = 52usize;
    let rows = 7usize;
    let gap = 3.0f32;
    let cell_w = ((bounds.width - gap * (cols as f32 - 1.0)) / cols as f32).max(4.0);
    let cell_h = ((bounds.height - gap * (rows as f32 - 1.0)) / rows as f32).max(4.0);
    let cell = cell_w.min(cell_h).min(13.0);
    let total_w = cols as f32 * cell + (cols - 1) as f32 * gap;
    let ox = ((bounds.width - total_w) * 0.5).max(0.0);
    let oy = 4.0f32;

    if pos.x < ox || pos.y < oy {
        return None;
    }
    let col = ((pos.x - ox) / (cell + gap)) as usize;
    let row = ((pos.y - oy) / (cell + gap)) as usize;
    if col >= cols || row >= rows {
        return None;
    }
    let idx = col * 7 + row;
    if idx < len {
        Some(idx)
    } else {
        None
    }
}
