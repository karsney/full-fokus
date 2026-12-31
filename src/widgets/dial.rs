use iced::widget::canvas::{self, Frame, Geometry, LineCap, Path, Stroke};
use iced::{mouse, Color, Point, Radians, Rectangle, Renderer, Theme};

pub struct FocusDial {
    pub progress: f32,
    pub overrun: bool,
    pub running: bool,
    pub track_color: Color,
    pub tick_color: Color,
    pub accent_color: Color,
    pub surface_color: Color,
}

impl<Message> canvas::Program<Message> for FocusDial {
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
        let ring_r = side * 0.44;
        let ring_w = 4.5;

        // Subtle inner dial plate
        let plate = Path::circle(center, ring_r - 12.0);
        frame.fill(&plate, self.surface_color);

        // 60 studio bezel ticks
        let tick_outer = ring_r - 16.0;
        for i in 0..60 {
            let is_major = i % 5 == 0;
            let angle = (i as f32 / 60.0) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
            let len = if is_major { 8.0 } else { 4.0 };
            let r_in = tick_outer - len;
            let p1 = Point::new(center.x + r_in * angle.cos(), center.y + r_in * angle.sin());
            let p2 = Point::new(
                center.x + tick_outer * angle.cos(),
                center.y + tick_outer * angle.sin(),
            );
            let alpha = if is_major { 0.42 } else { 0.18 };
            let tick_path = Path::line(p1, p2);
            frame.stroke(
                &tick_path,
                Stroke::default()
                    .with_color(Color {
                        a: alpha,
                        ..self.tick_color
                    })
                    .with_width(if is_major { 1.5 } else { 1.0 })
                    .with_line_cap(LineCap::Round),
            );
        }

        // Base track circle
        let track = Path::circle(center, ring_r);
        frame.stroke(
            &track,
            Stroke::default()
                .with_color(self.track_color)
                .with_width(ring_w),
        );

        // Progress arc
        let start = -std::f32::consts::FRAC_PI_2;
        if self.overrun {
            let full = Path::circle(center, ring_r);
            frame.stroke(
                &full,
                Stroke::default()
                    .with_color(self.accent_color)
                    .with_width(ring_w + 1.0),
            );
        } else {
            let clamped = self.progress.clamp(0.0, 1.0);
            if clamped > 0.002 {
                let sweep = clamped * std::f32::consts::TAU;
                let end = start + sweep;
                let arc = Path::new(|b| {
                    b.arc(canvas::path::Arc {
                        center,
                        radius: ring_r,
                        start_angle: Radians(start),
                        end_angle: Radians(end),
                    });
                });
                frame.stroke(
                    &arc,
                    Stroke::default()
                        .with_color(self.accent_color)
                        .with_width(ring_w)
                        .with_line_cap(LineCap::Round),
                );

                // Leading indicator dot
                if self.running {
                    let dot_pos = Point::new(center.x + ring_r * end.cos(), center.y + ring_r * end.sin());
                    let dot = Path::circle(dot_pos, 5.5);
                    frame.fill(&dot, self.accent_color);
                    let core = Path::circle(dot_pos, 2.3);
                    frame.fill(&core, self.surface_color);
                }
            }
        }

        vec![frame.into_geometry()]
    }
}
