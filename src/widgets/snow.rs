use iced::mouse;
use iced::widget::canvas::{self, Frame, Geometry, Path, Stroke};
use iced::{Color, Point, Rectangle, Renderer, Theme};
use std::f32::consts::TAU;

pub struct SnowField {
    pub time_secs: f32,
}

#[inline]
fn hash01(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let word = ((x >> ((x >> 28).wrapping_add(4))) ^ x).wrapping_mul(277_803_737);
    x = (word >> 22) ^ word;
    (x as f32) / (u32::MAX as f32)
}

impl<Message> canvas::Program<Message> for SnowField {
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
        let w = bounds.width.max(1.0);
        let h = bounds.height.max(1.0);
        let t = self.time_secs;

        // Subtle periodic winter breeze gust that adds a gentle swirling eddy ("topac" drift)
        let gust = 0.5 + 0.5 * (t * 0.24).sin();

        // Two soft translucent snowdrift layers along the bottom edge
        for (layer_idx, base_h, amp, freq, phase, alpha) in [
            (0usize, 26.0f32, 7.0f32, 1.35f32, 0.4f32, 0.08f32),
            (1usize, 15.0f32, 5.0f32, 2.1f32, 1.8f32, 0.13f32),
        ] {
            let steps = 40usize;
            let color = if layer_idx == 0 {
                Color::from_rgba(0.86, 0.93, 1.0, alpha)
            } else {
                Color::from_rgba(0.95, 0.98, 1.0, alpha)
            };
            let drift = Path::new(|b| {
                b.move_to(Point::new(0.0, h));
                for s in 0..=steps {
                    let u = s as f32 / steps as f32;
                    let x = u * w;
                    let wave = (u * TAU * freq + phase).sin() * amp
                        + (u * TAU * freq * 2.1 - phase * 0.7).cos() * (amp * 0.35);
                    let y = h - base_h + wave;
                    b.line_to(Point::new(x, y));
                }
                b.line_to(Point::new(w, h));
                b.close();
            });
            frame.fill(&drift, color);
        }

        // 72 deterministic snowflakes across 3 parallax depth layers
        const FLAKE_COUNT: u32 = 72;
        for i in 0..FLAKE_COUNT {
            let layer = i % 3; // 0: far, 1: mid, 2: near
            let r1 = hash01(i * 17 + 1);
            let r2 = hash01(i * 17 + 5);
            let r3 = hash01(i * 17 + 9);
            let r4 = hash01(i * 17 + 13);
            let r5 = hash01(i * 17 + 21);

            let (speed_min, speed_max, radius_min, radius_max, base_alpha) = match layer {
                0 => (16.0, 26.0, 1.1, 1.9, 0.24 + r4 * 0.14),
                1 => (28.0, 44.0, 1.9, 3.0, 0.38 + r4 * 0.18),
                _ => (42.0, 66.0, 2.8, 4.4, 0.56 + r4 * 0.22),
            };

            let fall_speed = speed_min + r2 * (speed_max - speed_min);
            let y_raw = (r3 * (h + 40.0) + t * fall_speed) % (h + 40.0);
            let y = y_raw - 20.0;

            let wind_base = (8.0 + layer as f32 * 5.0) * (0.4 + 0.6 * gust);
            let x_linear = r1 * (w + 60.0) + t * wind_base;

            // Gentle sinusoidal sway + swirling spiral eddy on mid & near flakes
            let sway_freq = 0.55 + r4 * 0.9;
            let sway_amp = (12.0 + layer as f32 * 9.0) * (0.65 + 0.35 * r5);
            let sway = (t * sway_freq + r5 * TAU).sin() * sway_amp;
            let swirl = if layer >= 1 && r5 > 0.45 {
                let orbit_r = (5.0 + layer as f32 * 4.5) * (0.5 + 0.5 * gust);
                (t * (1.8 + r4 * 1.4) + r2 * TAU).cos() * orbit_r
            } else {
                0.0
            };

            let mut x = (x_linear + sway + swirl) % (w + 60.0);
            if x < 0.0 {
                x += w + 60.0;
            }
            x -= 30.0;

            let radius = radius_min + r5 * (radius_max - radius_min);
            let color = Color::from_rgba(0.92, 0.96, 1.0, base_alpha);
            frame.fill(&Path::circle(Point::new(x, y), radius), color);

            // Delicate rotating 6-ray crystal glint on the largest near flakes
            if layer == 2 && r5 > 0.72 {
                let spin = t * (0.9 + r4 * 0.8) + r1 * TAU;
                let ray_len = radius * 1.9;
                let stroke = Stroke::default()
                    .with_color(Color::from_rgba(0.84, 0.94, 1.0, base_alpha * 0.62))
                    .with_width(0.9);
                for arm in 0..3 {
                    let ang = spin + arm as f32 * (TAU / 6.0);
                    let dx = ang.cos() * ray_len;
                    let dy = ang.sin() * ray_len;
                    frame.stroke(
                        &Path::line(Point::new(x - dx, y - dy), Point::new(x + dx, y + dy)),
                        stroke,
                    );
                }
            }
        }

        vec![frame.into_geometry()]
    }
}
