//! Shared motion: easing helpers, hover transitions and the fade between desktop views.
//!
//! The desktop shell already fades a finished sign-in into the desktop. This module gives the rest
//! of the interface the same quiet language: control hover states ease in instead of snapping, and
//! opening, switching or leaving a module fades the new screen in from the window background over
//! a short interval. The first painted frame of a view is always fully opaque, so single-frame
//! renders and visual snapshots never catch a half-faded screen.

use egui::{Color32, Context, Id};

/// Duration of the fade when the active desktop view changes, in seconds.
pub const VIEW_FADE_SECONDS: f64 = 0.18;

/// Duration of a hover or focus color transition, in seconds.
pub const HOVER_SECONDS: f32 = 0.10;

/// Cubic ease-out curve: fast start, soft landing.
pub fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Linear interpolation between two premultiplied colours.
pub fn mix(from: Color32, to: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    if t <= 0.0 {
        return from;
    }
    if t >= 1.0 {
        return to;
    }
    let channel = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * t).round() as u8;
    Color32::from_rgba_premultiplied(
        channel(from.r(), to.r()),
        channel(from.g(), to.g()),
        channel(from.b(), to.b()),
        channel(from.a(), to.a()),
    )
}

/// Animated hover/focus weight of a control: `0.0` idle, `1.0` hovered or focused.
///
/// The animation is stored under the control id, so the host repaints while it runs and the value
/// settles at the exact endpoint.
pub fn hover_t(ctx: &Context, id: Id, active: bool) -> f32 {
    ctx.animate_bool_with_time(id.with("hover"), active, HOVER_SECONDS)
}

/// Tracks the active desktop view and returns the fade progress of a just-opened view.
#[derive(Debug, Clone, Default)]
pub struct ViewTransition {
    key: String,
    started: Option<f64>,
}

impl ViewTransition {
    /// Reports the eased fade-in progress (`0.0` new view, `1.0` settled) of `current`.
    ///
    /// The first view of a session is not faded: its key is recorded and `None` is returned, so
    /// snapshots of a fresh state stay crisp. A later change starts the fade and asks the host for
    /// the next animation frame until it has finished.
    pub fn progress(&mut self, ctx: &Context, current: &str) -> Option<f32> {
        if self.key.is_empty() {
            self.key = current.to_owned();
            return None;
        }
        let now = ctx.input(|input| input.time);
        if self.key != current {
            self.key = current.to_owned();
            self.started = Some(now);
        }
        let start = self.started?;
        let elapsed = (now - start).max(0.0);
        if elapsed >= VIEW_FADE_SECONDS {
            self.started = None;
            return None;
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
        Some(ease_out_cubic((elapsed / VIEW_FADE_SECONDS) as f32))
    }

    /// Forgets the current view, so the next screen is painted without a fade.
    pub fn reset(&mut self) {
        self.key.clear();
        self.started = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Pos2, RawInput, Rect, Vec2};

    #[test]
    fn the_easing_lands_exactly_on_both_ends() {
        assert_eq!(ease_out_cubic(0.0), 0.0);
        assert_eq!(ease_out_cubic(1.0), 1.0);
        let mid = ease_out_cubic(0.5);
        assert!(
            mid > 0.5 && mid < 1.0,
            "ease-out is ahead in the middle: {mid}"
        );
        assert!(ease_out_cubic(0.2) < mid);
        assert_eq!(ease_out_cubic(-1.0), 0.0);
        assert_eq!(ease_out_cubic(2.0), 1.0);
    }

    #[test]
    fn mixing_colours_returns_the_endpoints_and_blends_between_them() {
        let dark = Color32::from_rgb(10, 20, 30);
        let light = Color32::from_rgb(110, 220, 230);
        assert_eq!(mix(dark, light, 0.0), dark);
        assert_eq!(mix(dark, light, 1.0), light);
        assert_eq!(mix(dark, light, 0.5), Color32::from_rgb(60, 120, 130));
        // A transparent idle fill keeps its alpha while it fades in.
        let faded = mix(
            Color32::TRANSPARENT,
            Color32::from_rgba_premultiplied(10, 20, 30, 30),
            0.5,
        );
        assert_eq!(faded.a(), 15);
    }

    #[test]
    fn a_fresh_view_does_not_fade_and_a_switch_does() {
        let ctx = crate::theme::headless_context();
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 600.0));
        let mut transition = ViewTransition::default();
        let mut first = None;
        let _ = ctx.run(
            RawInput {
                screen_rect: Some(screen),
                time: Some(1.0),
                ..Default::default()
            },
            |ctx| first = transition.progress(ctx, "desktop"),
        );
        assert_eq!(
            first, None,
            "the first screen of a session is painted crisp"
        );

        let mut started = None;
        let _ = ctx.run(
            RawInput {
                screen_rect: Some(screen),
                time: Some(1.02),
                ..Default::default()
            },
            |ctx| started = transition.progress(ctx, "invoices"),
        );
        assert_eq!(started, Some(0.0), "a new view starts at the background");

        let mut middle = None;
        let _ = ctx.run(
            RawInput {
                screen_rect: Some(screen),
                time: Some(1.11),
                ..Default::default()
            },
            |ctx| middle = transition.progress(ctx, "invoices"),
        );
        let middle = middle.expect("the fade is still running halfway");
        assert!(middle > 0.5 && middle < 1.0, "progress was {middle}");

        let mut done = None;
        let _ = ctx.run(
            RawInput {
                screen_rect: Some(screen),
                time: Some(1.30),
                ..Default::default()
            },
            |ctx| done = transition.progress(ctx, "invoices"),
        );
        assert_eq!(done, None, "the fade ends after its interval");
    }
}
