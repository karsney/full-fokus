use iced::alignment::{Horizontal, Vertical};
use iced::event;
use iced::font::{Font, Weight};
use iced::widget::canvas::{self, Event, Frame, Geometry, Path, Stroke, Text};
use iced::{mouse, Color, Pixels, Point, Rectangle, Renderer, Size, Theme};

#[derive(Debug, Clone)]
pub struct ChartSegment {
    pub subject: String,
    pub minutes: u32,
    pub color: Color,
}

#[derive(Debug, Clone)]
pub struct ChartBucket {
    pub label: String,
    pub tooltip_title: String,
    pub segments: Vec<ChartSegment>,
    pub is_current: bool,
}

impl ChartBucket {
    pub fn total_minutes(&self) -> u32 {
        self.segments.iter().map(|s| s.minutes).sum()
    }
}

pub struct AnalyticsChart {
    pub buckets: Vec<ChartBucket>,
    pub track_color: Color,
    pub hover_band_color: Color,
    pub grid_color: Color,
    pub label_color: Color,
    pub value_color: Color,
    pub tooltip_bg: Color,
    pub tooltip_shadow: Color,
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

fn truncate_text(s: &str, max_chars: usize) -> String {
    let count = s.chars().count();
    if count <= max_chars {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        out.push('.');
        out
    }
}

fn nice_max(raw_max: u32) -> u32 {
    if raw_max <= 30 {
        30
    } else if raw_max <= 60 {
        60
    } else if raw_max <= 120 {
        120
    } else {
        raw_max.div_ceil(60) * 60
    }
}

impl<Message> canvas::Program<Message> for AnalyticsChart {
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
                let count = self.buckets.len().max(1);
                let left_pad = 66.0;
                let right_pad = 12.0;
                let chart_w = (bounds.width - left_pad - right_pad).max(1.0);
                let slot_w = chart_w / count as f32;

                let next = cursor.position_in(bounds).and_then(|pos| {
                    if pos.x >= left_pad && pos.x <= left_pad + chart_w {
                        let idx = ((pos.x - left_pad) / slot_w) as usize;
                        if idx < self.buckets.len() {
                            Some(idx)
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                });
                *state = next;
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
        let count = self.buckets.len().max(1);

        let left_pad = 66.0;
        let right_pad = 12.0;
        let top_pad = 18.0;
        let bottom_pad = 28.0;
        let chart_w = (bounds.width - left_pad - right_pad).max(20.0);
        let chart_h = (bounds.height - top_pad - bottom_pad).max(40.0);
        let slot_w = chart_w / count as f32;
        let bar_w = (slot_w * 0.56).clamp(6.0, 32.0);

        let max_raw = self
            .buckets
            .iter()
            .map(ChartBucket::total_minutes)
            .max()
            .unwrap_or(0);
        let max_val = nice_max(max_raw) as f32;

        // Subtle horizontal reference lines (50% and 100%)
        for frac in [0.5f32, 1.0f32] {
            let y = top_pad + chart_h * (1.0 - frac);
            let line = Path::line(Point::new(left_pad, y), Point::new(left_pad + chart_w, y));
            frame.stroke(
                &line,
                Stroke::default()
                    .with_color(self.grid_color)
                    .with_width(1.0),
            );
            let ref_min = (max_val * frac).round() as u32;
            frame.fill_text(Text {
                content: format_compact(ref_min, self.hour_unit, self.min_unit),
                position: Point::new(left_pad - 8.0, y),
                color: self.label_color,
                size: Pixels(10.0),
                horizontal_alignment: Horizontal::Right,
                vertical_alignment: Vertical::Center,
                ..Text::default()
            });
        }

        // Resolve hovered index from either live cursor or stored state
        let hovered = cursor
            .position_in(bounds)
            .and_then(|pos| {
                if pos.x >= left_pad && pos.x <= left_pad + chart_w {
                    let idx = ((pos.x - left_pad) / slot_w) as usize;
                    if idx < self.buckets.len() {
                        Some(idx)
                    } else {
                        None
                    }
                } else {
                    None
                }
            })
            .or(*state);

        // Draw bars
        for (i, bucket) in self.buckets.iter().enumerate() {
            let sx = left_pad + slot_w * i as f32;
            let cx = sx + slot_w * 0.5;
            let bx = cx - bar_w * 0.5;

            if hovered == Some(i) {
                let band = Path::rounded_rectangle(
                    Point::new(sx + 1.0, top_pad - 4.0),
                    Size::new((slot_w - 2.0).max(4.0), chart_h + 8.0),
                    8.0.into(),
                );
                frame.fill(&band, self.hover_band_color);
            }

            // Subtle slot background
            let track = Path::rounded_rectangle(
                Point::new(bx, top_pad),
                Size::new(bar_w, chart_h),
                (bar_w * 0.25).min(6.0).into(),
            );
            frame.fill(&track, self.track_color);

            // Stacked color-coded segments
            let total = bucket.total_minutes();
            if total > 0 {
                let mut cur_y = top_pad + chart_h;
                let seg_gap = if bucket.segments.len() > 1 { 2.0 } else { 0.0 };
                for (si, seg) in bucket.segments.iter().enumerate() {
                    if seg.minutes == 0 {
                        continue;
                    }
                    let raw_h = (seg.minutes as f32 / max_val) * chart_h;
                    let draw_h = raw_h.max(4.0);
                    let y = (cur_y - draw_h).max(top_pad);
                    let actual_h = (cur_y - y).max(2.0);
                    let r = (bar_w * 0.25).min(6.0).min(actual_h * 0.5);
                    let rect = Path::rounded_rectangle(
                        Point::new(bx, y),
                        Size::new(bar_w, actual_h),
                        r.into(),
                    );
                    frame.fill(&rect, seg.color);
                    if si + 1 < bucket.segments.len() {
                        cur_y = y - seg_gap;
                    } else {
                        cur_y = y;
                    }
                }
            }

            if !bucket.label.is_empty() {
                frame.fill_text(Text {
                    content: bucket.label.clone(),
                    position: Point::new(cx, top_pad + chart_h + 15.0),
                    color: if bucket.is_current || hovered == Some(i) {
                        self.value_color
                    } else {
                        self.label_color
                    },
                    size: Pixels(11.0),
                    horizontal_alignment: Horizontal::Center,
                    vertical_alignment: Vertical::Center,
                    ..Text::default()
                });
            }
        }

        // Draw floating hover tooltip
        if let Some(idx) = hovered {
            if let Some(bucket) = self.buckets.get(idx) {
                let total = bucket.total_minutes();
                let mut segs = bucket.segments.clone();
                segs.sort_by_key(|a| std::cmp::Reverse(a.minutes));
                let visible_rows = segs.len().min(5);

                let tip_w = 196.0;
                let tip_h = if visible_rows == 0 {
                    52.0
                } else {
                    44.0 + visible_rows as f32 * 19.0
                };

                let bar_cx = left_pad + slot_w * (idx as f32 + 0.5);
                let tx = if bar_cx + tip_w + 18.0 <= bounds.width {
                    bar_cx + 14.0
                } else {
                    (bar_cx - tip_w - 14.0).max(4.0)
                };
                let ty = (top_pad + 6.0).min((bounds.height - tip_h - 4.0).max(4.0));

                // Soft shadow rect
                let shadow = Path::rounded_rectangle(
                    Point::new(tx, ty + 4.0),
                    Size::new(tip_w, tip_h),
                    12.0.into(),
                );
                frame.fill(&shadow, self.tooltip_shadow);

                // Card background
                let card = Path::rounded_rectangle(
                    Point::new(tx, ty),
                    Size::new(tip_w, tip_h),
                    12.0.into(),
                );
                frame.fill(&card, self.tooltip_bg);

                // Header title + total
                frame.fill_text(Text {
                    content: bucket.tooltip_title.clone(),
                    position: Point::new(tx + 12.0, ty + 18.0),
                    color: self.label_color,
                    size: Pixels(11.0),
                    horizontal_alignment: Horizontal::Left,
                    vertical_alignment: Vertical::Center,
                    ..Text::default()
                });

                frame.fill_text(Text {
                    content: format_compact(total, self.hour_unit, self.min_unit),
                    position: Point::new(tx + tip_w - 12.0, ty + 18.0),
                    color: self.value_color,
                    size: Pixels(11.5),
                    font: Font {
                        weight: Weight::Semibold,
                        ..Font::DEFAULT
                    },
                    horizontal_alignment: Horizontal::Right,
                    vertical_alignment: Vertical::Center,
                    ..Text::default()
                });

                // Subject rows
                for (ri, seg) in segs.iter().take(visible_rows).enumerate() {
                    let ry = ty + 40.0 + ri as f32 * 19.0;
                    let dot = Path::circle(Point::new(tx + 16.0, ry), 4.0);
                    frame.fill(&dot, seg.color);

                    frame.fill_text(Text {
                        content: truncate_text(&seg.subject, 17),
                        position: Point::new(tx + 26.0, ry),
                        color: self.value_color,
                        size: Pixels(11.0),
                        horizontal_alignment: Horizontal::Left,
                        vertical_alignment: Vertical::Center,
                        ..Text::default()
                    });

                    frame.fill_text(Text {
                        content: format_compact(seg.minutes, self.hour_unit, self.min_unit),
                        position: Point::new(tx + tip_w - 12.0, ry),
                        color: self.label_color,
                        size: Pixels(11.0),
                        horizontal_alignment: Horizontal::Right,
                        vertical_alignment: Vertical::Center,
                        ..Text::default()
                    });
                }
            }
        }

        vec![frame.into_geometry()]
    }
}
