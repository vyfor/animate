#![cfg(feature = "ratatui")]

use crate::interpolate::Interpolate;
use crate::math;
use crate::spring::{Distance, Integrate, SpringSpec};
use ratatui::style::{Color, Style};

impl Interpolate for Style {
    fn lerp(start: &Style, end: &Style, t: f32) -> Style {
        if t <= 0.0 {
            return *start;
        }
        if t >= 1.0 {
            return *end;
        }

        let fg = match (start.fg, end.fg) {
            (Some(s), Some(e)) => Some(Color::lerp(&s, &e, t)),
            _ => start.fg,
        };

        let bg = match (start.bg, end.bg) {
            (Some(s), Some(e)) => Some(Color::lerp(&s, &e, t)),
            _ => start.bg,
        };

        let underline_color = match (start.underline_color, end.underline_color) {
            (Some(s), Some(e)) => Some(Color::lerp(&s, &e, t)),
            _ => start.underline_color,
        };

        Style {
            fg,
            bg,
            underline_color,
            add_modifier: start.add_modifier,
            sub_modifier: start.sub_modifier,
        }
    }
}

impl Integrate for Style {
    type Velocity = [f32; 6];

    fn integrate(
        &self,
        target: &Style,
        velocity: &[f32; 6],
        params: SpringSpec,
        dt: f32,
    ) -> (Style, [f32; 6]) {
        let fg_vel = [velocity[0], velocity[1], velocity[2]];
        let bg_vel = [velocity[3], velocity[4], velocity[5]];

        let (fg, [nvr, nvg, nvb]) = match (self.fg, target.fg) {
            (Some(c), Some(t)) => {
                let (next, next_vel) = c.integrate(&t, &fg_vel, params, dt);
                (Some(next), next_vel)
            }
            _ => (target.fg, [0.0; 3]),
        };

        let (bg, [nbr, nbg, nbb]) = match (self.bg, target.bg) {
            (Some(c), Some(t)) => {
                let (next, next_vel) = c.integrate(&t, &bg_vel, params, dt);
                (Some(next), next_vel)
            }
            _ => (target.bg, [0.0; 3]),
        };

        (
            Style {
                fg,
                bg,
                underline_color: self.underline_color,
                add_modifier: self.add_modifier,
                sub_modifier: self.sub_modifier,
            },
            [nvr, nvg, nvb, nbr, nbg, nbb],
        )
    }
}

impl Distance for Style {
    #[inline]
    fn distance(&self, other: &Style) -> f32 {
        let d_fg = match (self.fg, other.fg) {
            (Some(a), Some(b)) => a.distance(&b),
            _ => 0.0,
        };
        let d_bg = match (self.bg, other.bg) {
            (Some(a), Some(b)) => a.distance(&b),
            _ => 0.0,
        };
        math::sqrt(d_fg * d_fg + d_bg * d_bg)
    }

    #[inline]
    fn is_distance_within(&self, other: &Style, epsilon: f32) -> bool {
        if epsilon <= 0.0 || epsilon.is_nan() {
            return false;
        }
        if epsilon.is_infinite() {
            return true;
        }
        let sq_fg = match (self.fg, other.fg) {
            (Some(a), Some(b)) => super::color::color_distance_sq(&a, &b),
            _ => 0.0,
        };
        let sq_bg = match (self.bg, other.bg) {
            (Some(a), Some(b)) => super::color::color_distance_sq(&a, &b),
            _ => 0.0,
        };
        let sum_sq = sq_fg + sq_bg;
        if sum_sq == 0.0 {
            return true;
        }
        if epsilon <= 1.0 {
            return false;
        }
        let e64 = epsilon as f64;
        if (sum_sq as f64) * (1.0 - 1e-6) >= e64 * e64 {
            return false;
        }
        self.distance(other) < epsilon
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::layout::{Margin, Rect};
    use ratatui::widgets::Padding;

    #[test]
    fn ratatui_is_distance_within_matches_distance() {
        let epsilons = [-1.0, 0.0, 0.001, 0.5, 1.0, 1.5, 10.0, 500.0, f32::INFINITY];
        let r1 = Rect::new(10, 20, 30, 40);
        let rects = [r1, Rect::new(10, 20, 30, 41), Rect::new(13, 24, 30, 40)];
        for &e in &epsilons {
            for r2 in &rects {
                assert_eq!(r1.is_distance_within(r2, e), r1.distance(r2) < e);
            }
        }
        let m1 = Margin::new(1, 2);
        let m2 = Margin::new(2, 4);
        let p1 = Padding::new(1, 2, 3, 4);
        let p2 = Padding::new(2, 3, 4, 5);
        let s1 = Style::default()
            .fg(Color::Rgb(10, 20, 30))
            .bg(Color::Rgb(40, 50, 60));
        let styles = [
            s1,
            Style::default()
                .fg(Color::Rgb(10, 20, 31))
                .bg(Color::Rgb(40, 50, 60)),
            Style::default()
                .fg(Color::Rgb(100, 120, 140))
                .bg(Color::Rgb(200, 10, 5)),
        ];
        for &e in &epsilons {
            assert_eq!(m1.is_distance_within(&m1, e), m1.distance(&m1) < e);
            assert_eq!(m1.is_distance_within(&m2, e), m1.distance(&m2) < e);
            assert_eq!(p1.is_distance_within(&p1, e), p1.distance(&p1) < e);
            assert_eq!(p1.is_distance_within(&p2, e), p1.distance(&p2) < e);
            for s2 in &styles {
                assert_eq!(s1.is_distance_within(s2, e), s1.distance(s2) < e);
            }
        }
    }
}
