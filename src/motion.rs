//! Motion helpers: easing, color interpolation, presence transitions, pulse and skeleton loaders.

use std::time::Duration;

use egui::{pos2, vec2, Color32, Context, CornerRadius, Id, Rect, Response, Sense, Ui, Vec2};

use crate::theme::tokens;

/// Cubic ease-out: fast start, gentle landing.
pub fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Quintic ease-out: snappier than cubic.
pub fn ease_out_quint(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(5)
}

/// Cubic ease-in-out.
pub fn ease_in_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

/// Linear interpolation for scalars.
pub fn lerp_f32(a: f32, b: f32, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    a + (b - a) * t
}

/// Linear interpolation for colors (RGBA).
pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let inv = 1.0 - t;
    Color32::from_rgba_unmultiplied(
        (a.r() as f32 * inv + b.r() as f32 * t).round() as u8,
        (a.g() as f32 * inv + b.g() as f32 * t).round() as u8,
        (a.b() as f32 * inv + b.b() as f32 * t).round() as u8,
        (a.a() as f32 * inv + b.a() as f32 * t).round() as u8,
    )
}

/// Animated 0..1 value for a boolean state (hover, focus, toggle).
pub fn animate_bool(ctx: &Context, id: Id, value: bool, duration: f32) -> f32 {
    ctx.animate_bool_with_time(id, value, duration)
}

/// Mount/unmount presence transition helper.
///
/// Returns `Some(t)` while opening, open, or closing (with `t` in `0..=1`),
/// and `None` once the close transition has fully finished.
pub fn presence(ctx: &Context, id: Id, open: bool, duration: f32) -> Option<f32> {
    let t = ctx.animate_bool_with_time(id, open, duration);
    if open || t > 0.0 {
        Some(t)
    } else {
        None
    }
}

/// Renders a pulsing status dot with an expanding halo while `active` is true.
pub fn pulse_dot(ui: &mut Ui, color: Color32, active: bool, radius: f32) -> Response {
    let desired_size = Vec2::splat(radius * 4.0);
    let (rect, response) = ui.allocate_exact_size(desired_size, Sense::hover());
    let center = rect.center();

    if active {
        let time = ui.ctx().input(|i| i.time) as f32;
        // Wave cycle from 0.0 to 1.0 roughly every 1.4 seconds.
        let t = (time * 0.72).fract();
        let ease = ease_out_cubic(t);

        let halo_radius = radius + radius * 1.4 * ease;
        let halo_alpha = ((1.0 - t) * 110.0) as u8;
        let halo_color =
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), halo_alpha);

        ui.painter().circle_filled(center, halo_radius, halo_color);
        ui.ctx().request_repaint_after(Duration::from_millis(16));
    }

    ui.painter().circle_filled(center, radius, color);
    response
}

/// Renders a shimmering placeholder block for loading states.
pub fn skeleton_block(ui: &mut Ui, width: f32, height: f32) -> Response {
    let tokens = tokens(ui.ctx());
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::hover());

    let radius = CornerRadius::same(tokens.radius_md);
    ui.painter().rect_filled(rect, radius, tokens.bg_elevated);

    let time = ui.ctx().input(|i| i.time) as f32;
    let phase = (time * 1.1).fract();
    let band_width = (rect.width() * 0.35).max(24.0);
    let sweep_x = rect.left() + (rect.width() + band_width) * phase - band_width;
    let band = Rect::from_min_max(
        pos2(sweep_x, rect.top()),
        pos2(sweep_x + band_width, rect.bottom()),
    )
    .intersect(rect);
    if band.is_positive() {
        let highlight = Color32::from_rgba_unmultiplied(255, 255, 255, 18);
        ui.painter()
            .rect_filled(band, CornerRadius::same(2), highlight);
    }

    ui.ctx().request_repaint_after(Duration::from_millis(16));
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easing_endpoints() {
        assert!((ease_out_cubic(0.0) - 0.0).abs() < 1e-6);
        assert!((ease_out_cubic(1.0) - 1.0).abs() < 1e-6);
        assert!((ease_out_quint(0.0) - 0.0).abs() < 1e-6);
        assert!((ease_out_quint(1.0) - 1.0).abs() < 1e-6);
        assert!((ease_in_out_cubic(0.0) - 0.0).abs() < 1e-6);
        assert!((ease_in_out_cubic(1.0) - 1.0).abs() < 1e-6);
        assert!((ease_in_out_cubic(0.5) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn easing_is_monotonic_and_clamped() {
        let mut prev = 0.0;
        for i in 0..=20 {
            let t = i as f32 / 20.0;
            let e = ease_out_cubic(t);
            assert!(e >= prev);
            assert!((0.0..=1.0).contains(&e));
            prev = e;
        }
        assert_eq!(ease_out_cubic(-1.0), 0.0);
        assert_eq!(ease_out_cubic(2.0), 1.0);
    }

    #[test]
    fn lerp_endpoints_and_midpoint() {
        assert_eq!(lerp_f32(10.0, 20.0, 0.0), 10.0);
        assert_eq!(lerp_f32(10.0, 20.0, 1.0), 20.0);
        assert_eq!(lerp_f32(10.0, 20.0, 0.5), 15.0);

        let a = Color32::from_rgb(0, 100, 200);
        let b = Color32::from_rgb(200, 0, 100);
        assert_eq!(lerp_color(a, b, 0.0), a);
        assert_eq!(lerp_color(a, b, 1.0), b);
        assert_eq!(lerp_color(a, b, 0.5), Color32::from_rgb(100, 50, 150));
    }
}
