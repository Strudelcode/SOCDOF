//! Shared motion: easing helpers, hover transitions and the fade between desktop views.
//!
//! The desktop shell already fades a finished sign-in into the desktop. This module gives the rest
//! of the interface the same quiet language: control hover states ease in instead of snapping, and
//! opening, switching or leaving a module fades the new screen in from the window background over
//! a short interval. The first painted frame of a view is always fully opaque, so single-frame
//! renders and visual snapshots never catch a half-faded screen.

use std::time::Duration;

use egui::{Color32, Context, Id};

/// Shared motion set: every animation picks one of these three durations and one curve.
/// Fast for small state changes (hover, focus), base for dialogs and popups, slow for numbers and
/// charts that move on first show.
pub const DURATION_FAST: f32 = 0.12;
/// Base duration for dialogs and pickers, in seconds.
pub const DURATION_BASE: f32 = 0.18;
/// Slow duration for counting values and growing charts, in seconds.
pub const DURATION_SLOW: f32 = 0.24;

/// Duration of the fade when the active desktop view changes, in seconds.
pub const VIEW_FADE_SECONDS: f64 = DURATION_BASE as f64;

/// Duration of a hover or focus color transition, in seconds.
pub const HOVER_SECONDS: f32 = DURATION_FAST;

/// Duration of a dialog or picker entrance.
pub const DIALOG_SECONDS: f32 = DURATION_BASE;

/// Duration of the count-up of totals and KPIs.
pub const COUNT_SECONDS: f32 = DURATION_SLOW;

/// Duration of growing bars and drawn chart lines.
pub const CHART_SECONDS: f32 = DURATION_SLOW;

/// Reads the operating system's "reduce motion" preference once.
///
/// Linux checks GNOME's `enable-animations`, Windows the `MinAnimate` desktop setting and macOS
/// the accessibility `reduceMotion` flag. The environment variable `SOCDOF_REDUCE_MOTION=1`
/// overrides the probe. On the web the host reads `prefers-reduced-motion` directly.
pub fn detect_system_reduced_motion() -> bool {
    use std::sync::OnceLock;
    static DETECTED: OnceLock<bool> = OnceLock::new();
    *DETECTED.get_or_init(|| {
        if let Ok(value) = std::env::var("SOCDOF_REDUCE_MOTION") {
            if matches!(value.trim(), "1" | "true" | "yes" | "on") {
                return true;
            }
        }
        #[cfg(target_os = "linux")]
        {
            let output = std::process::Command::new("gsettings")
                .args(["get", "org.gnome.desktop.interface", "enable-animations"])
                .output();
            if let Ok(output) = output {
                if output.status.success()
                    && String::from_utf8_lossy(&output.stdout)
                        .trim()
                        .eq_ignore_ascii_case("false")
                {
                    return true;
                }
            }
            false
        }
        #[cfg(target_os = "windows")]
        {
            let output = std::process::Command::new("reg")
                .args([
                    "query",
                    r"HKCU\Control Panel\Desktop\WindowMetrics",
                    "/v",
                    "MinAnimate",
                ])
                .output();
            if let Ok(output) = output {
                let text = String::from_utf8_lossy(&output.stdout);
                if text.split_whitespace().last() == Some("0") {
                    return true;
                }
            }
            false
        }
        #[cfg(target_os = "macos")]
        {
            let output = std::process::Command::new("defaults")
                .args(["read", "com.apple.universalaccess", "reduceMotion"])
                .output();
            if let Ok(output) = output {
                if output.status.success() && String::from_utf8_lossy(&output.stdout).trim() == "1"
                {
                    return true;
                }
            }
            false
        }
        #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
        {
            false
        }
    })
}

/// Cubic ease-out curve: fast start, soft landing. Used by every animation.
pub fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Shared easing alias for all motion helpers.
pub fn ease_out(t: f32) -> f32 {
    ease_out_cubic(t)
}

const REDUCED_KEY: &str = "socdof-motion-reduced";

/// Enables or disables all animation for this context (system preference or settings switch).
pub fn set_reduced(ctx: &Context, reduced: bool) {
    ctx.data_mut(|data| data.insert_temp(Id::new(REDUCED_KEY), reduced));
}

/// Whether motion is reduced: animations are skipped and everything appears at its final state.
pub fn reduced(ctx: &Context) -> bool {
    ctx.data(|data| data.get_temp::<bool>(Id::new(REDUCED_KEY)))
        .unwrap_or(false)
}

#[derive(Clone, Copy, Default)]
struct AppearState {
    started: f64,
}

/// Eased progress (`0.0` .. `1.0`) of an element that appears for the first time under `id`.
///
/// The first call records the start time at `0.0` and asks the host for the next frame. Once the
/// duration has passed the value settles at exactly `1.0`. With reduced motion the result is `1.0`
/// at once. Call [`forget`] when an element closes, so opening it again starts a fresh entrance.
pub fn appear(ctx: &Context, id: Id, seconds: f32) -> f32 {
    if reduced(ctx) {
        forget_appear(ctx, id);
        return 1.0;
    }
    let now = ctx.input(|input| input.time);
    let key = id.with("motion-appear");
    let started = match ctx.data(|data| data.get_temp::<AppearState>(key)) {
        Some(state) => state.started,
        None => {
            ctx.data_mut(|data| {
                data.insert_temp(key, AppearState { started: now });
            });
            now
        }
    };
    let elapsed = ((now - started) as f32).max(0.0);
    if elapsed >= seconds.max(f32::EPSILON) {
        return 1.0;
    }
    ctx.request_repaint_after(Duration::from_millis(16));
    ease_out(elapsed / seconds)
}

/// Drops the entrance clock of `id`.
pub fn forget_appear(ctx: &Context, id: Id) {
    let key = id.with("motion-appear");
    ctx.data_mut(|data| data.remove_temp::<AppearState>(key));
}

/// Drops the entrance and count clocks of an element that closed.
pub fn forget(ctx: &Context, id: Id) {
    forget_appear(ctx, id);
    let key = id.with("motion-count");
    ctx.data_mut(|data| data.remove_temp::<CountState>(key));
}

/// Eased progress (`0.0` .. `1.0`) of a dialog or picker entrance.
pub fn appear_dialog(ctx: &Context, title: &str) -> f32 {
    appear(
        ctx,
        Id::new(("socdof-dialog-appear", title)),
        DIALOG_SECONDS,
    )
}

/// Drops the entrance clock of a dialog that closed, so its next opening animates again.
pub fn forget_dialog(ctx: &Context, title: &str) {
    forget(ctx, Id::new(("socdof-dialog-appear", title)));
}

#[derive(Clone, Copy, Default)]
struct ExitState {
    started: f64,
    from: f32,
    seconds: f32,
}

/// Starts the exit clock of an element that closes under `id`.
///
/// The exit remembers the opacity it starts from, so a dialog closed while it is still fading in
/// continues from that opacity instead of jumping to fully opaque. Calling this again while the
/// exit is already running does not restart it, so held Escape keys cannot keep a card alive.
pub fn begin_exit(ctx: &Context, id: Id, from: f32) {
    let key = id.with("motion-exit");
    if ctx.data(|data| data.get_temp::<ExitState>(key)).is_some() {
        return;
    }
    let now = ctx.input(|input| input.time);
    ctx.data_mut(|data| {
        data.insert_temp(
            key,
            ExitState {
                started: now,
                from: from.clamp(0.0, 1.0),
                seconds: DIALOG_SECONDS,
            },
        );
    });
}

/// Remaining opacity (`1.0` .. `0.0`) of an element that is fading out, or `None` if it is not
/// closing.
///
/// The returned value is `Some(0.0)` on the frame the exit finishes; the clock is then removed.
/// With reduced motion the exit is skipped and `Some(0.0)` is returned at once, so callers clean
/// up in the same frame and see the same end state as without motion.
pub fn exit_remaining(ctx: &Context, id: Id) -> Option<f32> {
    let key = id.with("motion-exit");
    let state = ctx.data(|data| data.get_temp::<ExitState>(key))?;
    if reduced(ctx) {
        ctx.data_mut(|data| data.remove_temp::<ExitState>(key));
        return Some(0.0);
    }
    let now = ctx.input(|input| input.time);
    let elapsed = ((now - state.started) as f32).max(0.0);
    let seconds = state.seconds.max(f32::EPSILON);
    if elapsed >= seconds {
        ctx.data_mut(|data| data.remove_temp::<ExitState>(key));
        return Some(0.0);
    }
    ctx.request_repaint_after(Duration::from_millis(16));
    Some(state.from * (1.0 - ease_out(elapsed / seconds)))
}

/// Drops a running exit clock.
pub fn clear_exit(ctx: &Context, id: Id) {
    let key = id.with("motion-exit");
    ctx.data_mut(|data| data.remove_temp::<ExitState>(key));
}

/// Whether an exit clock is currently running under `id`.
pub fn is_exiting(ctx: &Context, id: Id) -> bool {
    let key = id.with("motion-exit");
    ctx.data(|data| data.get_temp::<ExitState>(key).is_some())
}

/// Starts the shared exit clock of a foreground dialog with this title.
///
/// The clock key matches [`dialog_exit_remaining`], so the dialog helper and callers that close
/// on Escape share the same fade.
pub fn begin_dialog_close(ctx: &Context, title: &str) {
    begin_exit(ctx, Id::new(("socdof-dialog-exit", title)), 1.0);
}

/// Remaining opacity of the shared exit clock of a foreground dialog with this title.
pub fn dialog_exit_remaining(ctx: &Context, title: &str) -> Option<f32> {
    exit_remaining(ctx, Id::new(("socdof-dialog-exit", title)))
}

/// Drops the shared exit and entrance clocks of a foreground dialog.
pub fn forget_dialog_exit(ctx: &Context, title: &str) {
    clear_exit(ctx, Id::new(("socdof-dialog-exit", title)));
    forget_dialog(ctx, title);
    clear_dialog_confirm(ctx, title);
}

/// Remembers that the closing dialog with this title wants to run its confirm action after the
/// fade has finished. Call [`take_dialog_confirm`] when the dialog reports `false`.
pub fn mark_dialog_confirm(ctx: &Context, title: &str) {
    let key = Id::new(("socdof-dialog-confirm", title));
    ctx.data_mut(|data| data.insert_temp(key, true));
}

/// Drops a pending confirm marker without running it.
pub fn clear_dialog_confirm(ctx: &Context, title: &str) {
    let key = Id::new(("socdof-dialog-confirm", title));
    ctx.data_mut(|data| data.remove_temp::<bool>(key));
}

/// Takes and clears the pending confirm marker of a dialog that finished its fade.
pub fn take_dialog_confirm(ctx: &Context, title: &str) -> bool {
    let key = Id::new(("socdof-dialog-confirm", title));
    let marked = ctx.data(|data| data.get_temp::<bool>(key)).unwrap_or(false);
    ctx.data_mut(|data| data.remove_temp::<bool>(key));
    marked
}

/// Cancels a close that started for a dialog whose validation failed, so the card stays open
/// and interactive on the next frame.
pub fn cancel_dialog_close(ctx: &Context, title: &str) {
    clear_exit(ctx, Id::new(("socdof-dialog-exit", title)));
    clear_dialog_confirm(ctx, title);
}

#[derive(Clone, Copy, Default)]
struct CountState {
    target: f64,
    from: f64,
    started: f64,
}

fn count_value(state: CountState, now: f64, seconds: f32) -> f64 {
    let seconds = seconds.max(f32::EPSILON) as f64;
    let t = ((now - state.started) / seconds).clamp(0.0, 1.0) as f32;
    let eased = ease_out(t) as f64;
    state.from + (state.target - state.from) * eased
}

/// Counts a number from `0` (or its previous value) to `target` after the element appears.
///
/// The value settles exactly on `target` after `seconds`; with reduced motion it is `target`
/// immediately. Requests animation frames only while the number is still moving.
pub fn count_up(ctx: &Context, id: Id, target: f64, seconds: f32) -> f64 {
    if reduced(ctx) {
        return target;
    }
    let now = ctx.input(|input| input.time);
    let key = id.with("motion-count");
    let state = match ctx.data(|data| data.get_temp::<CountState>(key)) {
        Some(mut state) if (state.target - target).abs() > f64::EPSILON => {
            state.from = count_value(state, now, seconds);
            state.target = target;
            state.started = now;
            state
        }
        Some(state) => state,
        None => CountState {
            target,
            from: 0.0,
            started: now,
        },
    };
    if !target.is_finite() {
        return target;
    }
    let elapsed = now - state.started;
    ctx.data_mut(|data| data.insert_temp(key, state));
    if elapsed < f64::from(seconds.max(f32::EPSILON)) {
        ctx.request_repaint_after(Duration::from_millis(16));
    }
    if elapsed >= f64::from(seconds.max(f32::EPSILON)) {
        state.target
    } else {
        count_value(state, now, seconds)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct NumberFormat {
    decimals: usize,
    decimal_sep: Option<char>,
    group_sep: Option<char>,
    negative: bool,
}

/// Finds the first formatted number in `text` and returns its byte range and format.
fn find_number(text: &str) -> Option<(usize, usize, f64, NumberFormat)> {
    let mut start = None;
    for (index, ch) in text.char_indices() {
        if ch.is_ascii_digit() {
            start = Some(index);
            break;
        }
        if ch == '-' && text[index + 1..].starts_with(|next: char| next.is_ascii_digit()) {
            start = Some(index);
            break;
        }
    }
    let start = start?;
    let mut end = start;
    for (offset, ch) in text[start..].char_indices() {
        let is_number_char =
            ch.is_ascii_digit() || matches!(ch, '.' | ',' | '\'' | '\u{202f}' | '\u{a0}');
        if is_number_char {
            end = start + offset + ch.len_utf8();
        } else {
            break;
        }
    }
    let token = &text[start..end];
    let negative = token.starts_with('-');
    let unsigned = token.trim_start_matches('-');
    let separator_kinds: Vec<char> = unsigned.chars().filter(|ch| !ch.is_ascii_digit()).collect();
    let unique: Vec<char> = {
        let mut seen = Vec::new();
        for ch in &separator_kinds {
            if !seen.contains(ch) {
                seen.push(*ch);
            }
        }
        seen
    };
    let (decimal_sep, group_sep, decimals) = if unique.is_empty() {
        (None, None, 0)
    } else if unique.len() == 1 {
        let sep = unique[0];
        let last = unsigned.rfind(sep).unwrap_or(0);
        let after = unsigned[last + sep.len_utf8()..].chars().count();
        let occurrences = unsigned.matches(sep).count();
        if after == 1 || after == 2 || (occurrences > 1 && after != 3) {
            (Some(sep), None, after)
        } else {
            (None, Some(sep), 0)
        }
    } else {
        let last_dot = unsigned.rfind('.').unwrap_or(0);
        let last_comma = unsigned.rfind(',').unwrap_or(0);
        let (decimal, group) = if last_comma > last_dot {
            (',', '.')
        } else {
            ('.', ',')
        };
        let last = unsigned.rfind(decimal).unwrap_or(0);
        let after = unsigned[last + 1..]
            .chars()
            .filter(|ch| ch.is_ascii_digit())
            .count();
        (Some(decimal), Some(group), after)
    };
    let mut cleaned: String = unsigned
        .chars()
        .filter(|ch| ch.is_ascii_digit() || Some(*ch) == decimal_sep)
        .collect();
    if let Some(sep) = decimal_sep {
        cleaned = cleaned.replace(sep, ".");
    }
    let value: f64 = cleaned.parse().ok()?;
    let value = if negative { -value } else { value };
    Some((
        start,
        end,
        value,
        NumberFormat {
            decimals,
            decimal_sep,
            group_sep,
            negative,
        },
    ))
}

fn format_number(value: f64, format: NumberFormat) -> String {
    let decimals = format.decimals;
    let mut body = format!("{:.*}", decimals, value.abs());
    let (integer, fraction) = match body.split_once('.') {
        Some((integer, fraction)) => (integer.to_string(), Some(fraction.to_string())),
        None => (body.clone(), None),
    };
    let mut grouped = String::new();
    if let Some(sep) = format.group_sep {
        let chars: Vec<char> = integer.chars().collect();
        for (index, ch) in chars.iter().enumerate() {
            if index > 0 && (chars.len() - index) % 3 == 0 {
                grouped.push(sep);
            }
            grouped.push(*ch);
        }
    } else {
        grouped.push_str(&integer);
    }
    if let Some(sep) = format.decimal_sep {
        if let Some(fraction) = fraction {
            grouped.push(sep);
            grouped.push_str(&fraction);
        }
    }
    let _ = &mut body;
    if format.negative {
        format!("-{grouped}")
    } else {
        grouped
    }
}

/// Animates the first formatted number inside `target` and keeps prefix, suffix and formatting.
///
/// For example `"1.234,56 €"` counts from `"0,00 €"` to `"1.234,56 €"` and settles on the exact
/// input string. Strings without a number are returned unchanged. With reduced motion the input
/// string is returned as is.
pub fn count_text(ctx: &Context, id: Id, target: &str, seconds: f32) -> String {
    if reduced(ctx) {
        return target.to_owned();
    }
    let Some((start, end, number, format)) = find_number(target) else {
        return target.to_owned();
    };
    let value = count_up(ctx, id, number, seconds);
    if value == number {
        return target.to_owned();
    }
    let formatted = format_number(value, format);
    format!("{}{}{}", &target[..start], formatted, &target[end..])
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

    #[test]
    fn the_shared_motion_set_has_fixed_durations_and_one_curve() {
        assert_eq!(DURATION_FAST, 0.12);
        assert_eq!(DURATION_BASE, 0.18);
        assert_eq!(DURATION_SLOW, 0.24);
        assert_eq!(HOVER_SECONDS, DURATION_FAST);
        assert_eq!(DIALOG_SECONDS, DURATION_BASE);
        assert_eq!(COUNT_SECONDS, DURATION_SLOW);
        assert_eq!(CHART_SECONDS, DURATION_SLOW);
        assert_eq!(ease_out(0.0), 0.0);
        assert_eq!(ease_out(1.0), 1.0);
    }

    #[test]
    fn reduced_motion_skips_every_animation_and_settles_at_once() {
        let ctx = crate::theme::headless_context();
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 300.0));
        let mut appeared = 0.0;
        let mut counted = 0.0;
        let mut text = String::new();
        let _ = ctx.run(
            RawInput {
                screen_rect: Some(screen),
                time: Some(1.0),
                ..Default::default()
            },
            |ctx| {
                set_reduced(ctx, true);
                appeared = appear(ctx, Id::new("reduced"), DIALOG_SECONDS);
                counted = count_up(ctx, Id::new("reduced-count"), 865.73, COUNT_SECONDS);
                text = count_text(ctx, Id::new("reduced-text"), "1.234,56 €", COUNT_SECONDS);
            },
        );
        assert_eq!(appeared, 1.0);
        assert_eq!(counted, 865.73);
        assert_eq!(text, "1.234,56 €");
    }

    #[test]
    fn an_entrance_fades_in_and_settles_exactly() {
        let ctx = crate::theme::headless_context();
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 300.0));
        let mut values = Vec::new();
        for time in [1.0, 1.06, 1.10, 1.25] {
            let mut value = 0.0;
            let _ = ctx.run(
                RawInput {
                    screen_rect: Some(screen),
                    time: Some(time),
                    ..Default::default()
                },
                |ctx| {
                    set_reduced(ctx, false);
                    value = appear(ctx, Id::new("entrance"), DIALOG_SECONDS);
                },
            );
            values.push(value);
        }
        assert_eq!(values[0], 0.0);
        assert!(values[1] > 0.0 && values[1] < 1.0);
        assert!(values[2] > values[1] && values[2] < 1.0);
        assert_eq!(values[3], 1.0);
    }

    #[test]
    fn numbers_count_up_and_end_on_the_exact_target_string() {
        let ctx = crate::theme::headless_context();
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 300.0));
        let mut first = String::new();
        let mut middle = String::new();
        let mut settled = String::new();
        for (time, slot) in [(1.0, 0), (1.10, 1), (1.30, 2)] {
            let _ = ctx.run(
                RawInput {
                    screen_rect: Some(screen),
                    time: Some(time),
                    ..Default::default()
                },
                |ctx| {
                    set_reduced(ctx, false);
                    let text = count_text(ctx, Id::new("total"), "1.234,56 €", COUNT_SECONDS);
                    match slot {
                        0 => first = text,
                        1 => middle = text,
                        _ => settled = text,
                    }
                },
            );
        }
        assert_eq!(first, "0,00 €");
        assert_ne!(middle, first);
        assert_ne!(middle, "1.234,56 €");
        assert!(middle.ends_with(" €"));
        assert!(middle.contains(','));
        assert_eq!(settled, "1.234,56 €");
        assert_eq!(
            count_text(&ctx, Id::new("plain"), "ohne Zahl", COUNT_SECONDS),
            "ohne Zahl"
        );
    }

    #[test]
    fn exit_fades_out_then_finishes_and_never_restarts() {
        let ctx = crate::theme::headless_context();
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 300.0));
        let id = Id::new("closing-card");
        let mut values: Vec<Option<f32>> = Vec::new();
        for time in [1.0, 1.09, 1.30, 1.31] {
            let _ = ctx.run(
                RawInput {
                    screen_rect: Some(screen),
                    time: Some(time),
                    ..Default::default()
                },
                |ctx| {
                    set_reduced(ctx, false);
                    if time == 1.0 {
                        begin_exit(ctx, id, 0.8);
                    } else if time == 1.09 {
                        // A repeated close request must not restart or lengthen the fade.
                        begin_exit(ctx, id, 0.2);
                    }
                    values.push(exit_remaining(ctx, id));
                },
            );
        }
        assert_eq!(values[0], Some(0.8));
        let mid = values[1].expect("still fading");
        assert!(mid > 0.0 && mid < 0.8, "mid opacity was {mid}");
        assert_eq!(values[2], Some(0.0), "the fade finishes exactly once");
        assert_eq!(values[3], None, "the finished clock is removed");
        assert!(!is_exiting(&ctx, id));
    }

    #[test]
    fn reduced_motion_closes_an_exit_in_the_same_frame() {
        let ctx = crate::theme::headless_context();
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 300.0));
        let id = Id::new("reduced-exit");
        let mut remaining = None;
        let mut exiting_after = true;
        let _ = ctx.run(
            RawInput {
                screen_rect: Some(screen),
                time: Some(1.0),
                ..Default::default()
            },
            |ctx| {
                set_reduced(ctx, true);
                begin_exit(ctx, id, 1.0);
                remaining = exit_remaining(ctx, id);
                exiting_after = is_exiting(ctx, id);
            },
        );
        assert_eq!(remaining, Some(0.0));
        assert!(!exiting_after);
    }
}
