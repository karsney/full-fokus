use crate::theme::ThemeId;
use iced::widget::canvas::{self, Frame, Geometry, LineCap, LineJoin, Path, Stroke};
use iced::{mouse, window, Color, Point, Radians, Rectangle, Renderer, Size, Theme};

fn sdf_round_box(px: f32, py: f32, half: f32, radius: f32) -> f32 {
    let dx = px.abs() - half + radius;
    let dy = py.abs() - half + radius;
    let ox = dx.max(0.0);
    let oy = dy.max(0.0);
    (ox * ox + oy * oy).sqrt() + dx.max(dy).min(0.0) - radius
}

fn blend(dst: [f32; 4], src: [f32; 3], alpha: f32) -> [f32; 4] {
    let a = alpha.clamp(0.0, 1.0);
    let out_a = a + dst[3] * (1.0 - a);
    if out_a <= 1e-6 {
        return [0.0, 0.0, 0.0, 0.0];
    }
    [
        (src[0] * a + dst[0] * dst[3] * (1.0 - a)) / out_a,
        (src[1] * a + dst[1] * dst[3] * (1.0 - a)) / out_a,
        (src[2] * a + dst[2] * dst[3] * (1.0 - a)) / out_a,
        out_a,
    ]
}

pub fn window_icon_for(theme: ThemeId) -> Option<window::Icon> {
    let size = 64u32;
    let samples = 4u32;
    let rgb = theme.accent_rgb();
    let base = [rgb[0] as f32 / 255.0, rgb[1] as f32 / 255.0, rgb[2] as f32 / 255.0];
    let bg_top = [
        (base[0] * 1.06).min(1.0),
        (base[1] * 1.06).min(1.0),
        (base[2] * 1.06).min(1.0),
    ];
    let bg_bot = [base[0] * 0.86, base[1] * 0.86, base[2] * 0.86];
    let fg = [250.0 / 255.0, 248.0 / 255.0, 244.0 / 255.0];
    let mut out = vec![0u8; (size * size * 4) as usize];

    let ring_r = 0.47f32;
    let ring_half_w = 0.098f32;
    let gap_center = -std::f32::consts::FRAC_PI_4;
    let gap_half = 0.44f32;
    let cap1 = gap_center + gap_half;
    let cap2 = gap_center - gap_half;
    let c1x = ring_r * cap1.cos();
    let c1y = ring_r * cap1.sin();
    let c2x = ring_r * cap2.cos();
    let c2y = ring_r * cap2.sin();

    for y in 0..size {
        for x in 0..size {
            let mut acc = [0.0f32; 4];
            for sy in 0..samples {
                for sx in 0..samples {
                    let fx = (x as f32 + (sx as f32 + 0.5) / samples as f32) / size as f32;
                    let fy = (y as f32 + (sy as f32 + 0.5) / samples as f32) / size as f32;
                    let px = fx * 2.0 - 1.0;
                    let py = fy * 2.0 - 1.0;

                    let mut col = [0.0f32; 4];
                    if sdf_round_box(px, py, 0.90, 0.46) <= 0.0 {
                        let t = fy.clamp(0.0, 1.0);
                        let bg = [
                            bg_top[0] + (bg_bot[0] - bg_top[0]) * t,
                            bg_top[1] + (bg_bot[1] - bg_top[1]) * t,
                            bg_top[2] + (bg_bot[2] - bg_top[2]) * t,
                        ];
                        col = blend(col, bg, 1.0);
                    }

                    let r = (px * px + py * py).sqrt();
                    let angle = py.atan2(px);
                    let mut diff = angle - gap_center;
                    while diff > std::f32::consts::PI {
                        diff -= std::f32::consts::TAU;
                    }
                    while diff < -std::f32::consts::PI {
                        diff += std::f32::consts::TAU;
                    }

                    let in_ring = (r - ring_r).abs() <= ring_half_w && diff.abs() > gap_half;
                    let d1 = ((px - c1x).powi(2) + (py - c1y).powi(2)).sqrt();
                    let d2 = ((px - c2x).powi(2) + (py - c2y).powi(2)).sqrt();
                    if in_ring || d1 <= ring_half_w || d2 <= ring_half_w || r <= 0.145 {
                        col = blend(col, fg, 1.0);
                    }

                    acc[0] += col[0];
                    acc[1] += col[1];
                    acc[2] += col[2];
                    acc[3] += col[3];
                }
            }

            let inv = 1.0 / (samples * samples) as f32;
            let idx = ((y * size + x) * 4) as usize;
            out[idx] = (acc[0] * inv * 255.0).round() as u8;
            out[idx + 1] = (acc[1] * inv * 255.0).round() as u8;
            out[idx + 2] = (acc[2] * inv * 255.0).round() as u8;
            out[idx + 3] = (acc[3] * inv * 255.0).round() as u8;
        }
    }

    window::icon::from_rgba(out, size, size).ok()
}

pub struct BrandMark {
    pub accent: Color,
    pub glyph: Color,
}

impl<Message> canvas::Program<Message> for BrandMark {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry<Renderer>> {
        let mut frame = Frame::new(renderer, bounds.size());
        let side = bounds.width.min(bounds.height);
        let center = Point::new(bounds.width * 0.5, bounds.height * 0.5);

        let bg = Path::rounded_rectangle(
            Point::new((bounds.width - side) * 0.5, (bounds.height - side) * 0.5),
            Size::new(side, side),
            (side * 0.28).into(),
        );
        frame.fill(&bg, self.accent);

        let ring = Path::new(|b| {
            b.arc(canvas::path::Arc {
                center,
                radius: side * 0.255,
                start_angle: Radians(-std::f32::consts::FRAC_PI_4 + 0.48),
                end_angle: Radians(-std::f32::consts::FRAC_PI_4 + std::f32::consts::TAU - 0.48),
            });
        });
        frame.stroke(
            &ring,
            Stroke::default()
                .with_color(self.glyph)
                .with_width(side * 0.105)
                .with_line_cap(LineCap::Round),
        );

        let dot = Path::circle(center, side * 0.088);
        frame.fill(&dot, self.glyph);

        vec![frame.into_geometry()]
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Glyph {
    Mini,
    Expand,
    Minimize,
    Maximize,
    Close,
    Panel,
    Check,
    SoundOn,
    SoundOff,
    Play,
    Pause,
    Trash,
    Pin,
    Promote,
}

pub struct GlyphIcon {
    pub glyph: Glyph,
    pub color: Color,
}

impl<Message> canvas::Program<Message> for GlyphIcon {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry<Renderer>> {
        let mut frame = Frame::new(renderer, bounds.size());
        let s = bounds.width.min(bounds.height);
        let ox = (bounds.width - s) * 0.5;
        let oy = (bounds.height - s) * 0.5;
        let pt = |x: f32, y: f32| Point::new(ox + x * s, oy + y * s);

        let stroke = Stroke::default()
            .with_color(self.color)
            .with_width((s * 0.11).max(1.3))
            .with_line_cap(LineCap::Round)
            .with_line_join(LineJoin::Round);

        match self.glyph {
            Glyph::Minimize => {
                let p = Path::line(pt(0.2, 0.52), pt(0.8, 0.52));
                frame.stroke(&p, stroke);
            }
            Glyph::Maximize => {
                let p = Path::rounded_rectangle(
                    pt(0.2, 0.2),
                    Size::new(0.6 * s, 0.6 * s),
                    (s * 0.12).into(),
                );
                frame.stroke(&p, stroke);
            }
            Glyph::Close => {
                let l1 = Path::line(pt(0.24, 0.24), pt(0.76, 0.76));
                let l2 = Path::line(pt(0.76, 0.24), pt(0.24, 0.76));
                frame.stroke(&l1, stroke);
                frame.stroke(&l2, stroke);
            }
            Glyph::Mini => {
                let outer = Path::rounded_rectangle(
                    pt(0.14, 0.18),
                    Size::new(0.72 * s, 0.64 * s),
                    (s * 0.14).into(),
                );
                frame.stroke(&outer, stroke);
                let inner = Path::rounded_rectangle(
                    pt(0.46, 0.48),
                    Size::new(0.28 * s, 0.22 * s),
                    (s * 0.06).into(),
                );
                frame.fill(&inner, self.color);
            }
            Glyph::Expand => {
                let p = Path::new(|b| {
                    b.move_to(pt(0.56, 0.20));
                    b.line_to(pt(0.80, 0.20));
                    b.line_to(pt(0.80, 0.44));
                    b.move_to(pt(0.80, 0.20));
                    b.line_to(pt(0.52, 0.48));
                    b.move_to(pt(0.44, 0.80));
                    b.line_to(pt(0.20, 0.80));
                    b.line_to(pt(0.20, 0.56));
                    b.move_to(pt(0.20, 0.80));
                    b.line_to(pt(0.48, 0.52));
                });
                frame.stroke(&p, stroke);
            }
            Glyph::Panel => {
                let outer = Path::rounded_rectangle(
                    pt(0.14, 0.18),
                    Size::new(0.72 * s, 0.64 * s),
                    (s * 0.14).into(),
                );
                frame.stroke(&outer, stroke);
                let split = Path::line(pt(0.60, 0.20), pt(0.60, 0.80));
                frame.stroke(&split, stroke);
            }
            Glyph::Check => {
                let p = Path::new(|b| {
                    b.move_to(pt(0.22, 0.52));
                    b.line_to(pt(0.42, 0.72));
                    b.line_to(pt(0.78, 0.30));
                });
                frame.stroke(&p, stroke);
            }
            Glyph::SoundOn => {
                let body = Path::new(|b| {
                    b.move_to(pt(0.18, 0.40));
                    b.line_to(pt(0.36, 0.40));
                    b.line_to(pt(0.56, 0.22));
                    b.line_to(pt(0.56, 0.78));
                    b.line_to(pt(0.36, 0.60));
                    b.line_to(pt(0.18, 0.60));
                    b.close();
                });
                frame.fill(&body, self.color);
                let wave = Path::new(|b| {
                    b.arc(canvas::path::Arc {
                        center: pt(0.58, 0.50),
                        radius: s * 0.22,
                        start_angle: Radians(-0.85),
                        end_angle: Radians(0.85),
                    });
                });
                frame.stroke(&wave, stroke);
            }
            Glyph::SoundOff => {
                let body = Path::new(|b| {
                    b.move_to(pt(0.18, 0.40));
                    b.line_to(pt(0.36, 0.40));
                    b.line_to(pt(0.56, 0.22));
                    b.line_to(pt(0.56, 0.78));
                    b.line_to(pt(0.36, 0.60));
                    b.line_to(pt(0.18, 0.60));
                    b.close();
                });
                frame.fill(&body, self.color);
                let x1 = Path::line(pt(0.68, 0.38), pt(0.88, 0.62));
                let x2 = Path::line(pt(0.88, 0.38), pt(0.68, 0.62));
                frame.stroke(&x1, stroke);
                frame.stroke(&x2, stroke);
            }
            Glyph::Play => {
                let tri = Path::new(|b| {
                    b.move_to(pt(0.28, 0.18));
                    b.line_to(pt(0.82, 0.50));
                    b.line_to(pt(0.28, 0.82));
                    b.close();
                });
                frame.fill(&tri, self.color);
            }
            Glyph::Pause => {
                let left = Path::rounded_rectangle(
                    pt(0.24, 0.20),
                    Size::new(0.18 * s, 0.60 * s),
                    (s * 0.06).into(),
                );
                let right = Path::rounded_rectangle(
                    pt(0.58, 0.20),
                    Size::new(0.18 * s, 0.60 * s),
                    (s * 0.06).into(),
                );
                frame.fill(&left, self.color);
                frame.fill(&right, self.color);
            }
            Glyph::Trash => {
                let top = Path::line(pt(0.22, 0.28), pt(0.78, 0.28));
                frame.stroke(&top, stroke);
                let lid = Path::line(pt(0.40, 0.20), pt(0.60, 0.20));
                frame.stroke(&lid, stroke);
                let body = Path::rounded_rectangle(
                    pt(0.28, 0.32),
                    Size::new(0.44 * s, 0.48 * s),
                    (s * 0.08).into(),
                );
                frame.stroke(&body, stroke);
            }
            Glyph::Pin => {
                let head = Path::circle(pt(0.50, 0.33), s * 0.16);
                frame.stroke(&head, stroke);
                let stem = Path::line(pt(0.50, 0.49), pt(0.50, 0.84));
                frame.stroke(&stem, stroke);
            }
            Glyph::Promote => {
                let p = Path::new(|b| {
                    b.move_to(pt(0.78, 0.50));
                    b.line_to(pt(0.24, 0.50));
                    b.move_to(pt(0.44, 0.28));
                    b.line_to(pt(0.22, 0.50));
                    b.line_to(pt(0.44, 0.72));
                });
                frame.stroke(&p, stroke);
            }
        }

        vec![frame.into_geometry()]
    }
}
