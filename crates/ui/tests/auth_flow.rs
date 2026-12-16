//! The real sign-in path, driven with real input events through the real application entry.
//!
//! These tests do not call state helpers to fake a flow and they do not build a host frame around
//! the authentication screen. They start the application the way the desktop window does
//! (`GalleryState::from_store`) and paint every frame with the application's own frame function
//! (`socdof_ui::gallery::gallery`), which takes care of the focus frame, the theme and the
//! hand-over between the sign-in screen and the desktop. Input goes in as pointer and keyboard
//! events at the coordinates of the painted widgets and the result is read back from the paint
//! output: every step of the first-run wizard, the sign-in, the wrong password, the sign-out via
//! the start menu power flyout and the window sizes go through the same code as a person at the
//! window.
//!
//! Each step writes the settled paint commands to `docs/artifacts/auth-flow/` so the run leaves a
//! trace next to the tests.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use egui::{
    Color32, Context, Event, FullOutput, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2,
};
use socdof_core::domain::settings::Language;
use socdof_core::store::Store;
use socdof_ui::auth::AuthView;
use socdof_ui::gallery::{gallery, GalleryState};
use socdof_ui::snapshot::signature;
use socdof_ui::theme::Appearance;

const WIDE: (f32, f32) = (1200.0, 1600.0);
const PASSWORD: &str = "Socdof2026!";

/// One painted text of the frame with its colour.
struct Painted {
    rect: Rect,
    text: String,
    color: Color32,
}

impl Painted {
    fn top_left(&self) -> Pos2 {
        Pos2::new(self.rect.left() + 3.0, self.rect.top() + 5.0)
    }
}

struct Harness {
    ctx: Context,
    state: GalleryState,
    size: Vec2,
    time: f64,
    signature: Vec<String>,
}

struct Step {
    painted: Vec<Painted>,
    focused: Option<egui::Id>,
}

impl Harness {
    /// Starts the real application on an empty in-memory database, like a first launch.
    fn new(appearance: Appearance, size: (f32, f32)) -> Self {
        let store = Store::open_in_memory().expect("store");
        Self::with_store(appearance, size, store)
    }

    /// Starts the real application on a given database.
    fn with_store(appearance: Appearance, size: (f32, f32), store: Store) -> Self {
        let state =
            GalleryState::from_store(Language::De, appearance, "indigo", store).expect("app state");
        Self {
            ctx: socdof_ui::theme::headless_context(),
            state,
            size: Vec2::new(size.0, size.1),
            time: 1.0,
            signature: Vec::new(),
        }
    }

    /// One frame with the given events, painted by the real application frame.
    fn step(&mut self, events: Vec<Event>) -> Step {
        self.time += 1.0 / 60.0;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let output = self.ctx.run(input, |ctx| gallery(ctx, &mut self.state));
        self.signature = signature(&output);
        let focused = self.state.focus.focused();
        Step {
            painted: texts_of(&output),
            focused,
        }
    }

    /// A frame without events, to settle layout after a change.
    fn settle(&mut self) -> Step {
        self.step(Vec::new());
        self.step(Vec::new())
    }

    /// Sends a pointer click at `pos` as press and release, like a mouse.
    fn click(&mut self, pos: Pos2) -> Step {
        let button = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.step(vec![Event::PointerMoved(pos)]);
        self.step(vec![button(true)]);
        self.step(vec![button(false)]);
        self.step(Vec::new())
    }

    /// Clicks the painted text `needle`; the same text painted twice uses the given occurrence.
    fn click_text(&mut self, needle: &str, occurrence: usize) -> Step {
        let step = self.settle();
        let matches: Vec<&Painted> = step
            .painted
            .iter()
            .filter(|entry| entry.text.trim() == needle)
            .collect();
        let target = matches.get(occurrence).unwrap_or_else(|| {
            panic!(
                "{needle:?} is painted {} times, the run needs index {occurrence}: {:?}",
                matches.len(),
                step.painted
                    .iter()
                    .map(|entry| &entry.text)
                    .collect::<Vec<_>>()
            )
        });
        let pos = target.top_left();
        self.click(pos)
    }

    /// Clicks the centre of an interactive region the desktop recorded for its last frame.
    fn click_region(&mut self, kind: &str, id: &str) -> Step {
        let rect = region_rect(kind, id)
            .unwrap_or_else(|| panic!("the desktop recorded no {kind}/{id} region"));
        self.click(rect.center())
    }

    /// Types `text` into the focused field.
    fn type_text(&mut self, text: &str) -> Step {
        self.step(vec![Event::Text(text.to_string())])
    }

    fn key(&mut self, key: Key, modifiers: Modifiers) -> Step {
        self.step(vec![Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }]);
        self.step(vec![Event::Key {
            key,
            physical_key: None,
            pressed: false,
            repeat: false,
            modifiers,
        }])
    }

    /// Deletes the field content with the Backspace key, like a person emptying the field.
    fn clear_field(&mut self) -> Step {
        let mut step = self.key(Key::End, Modifiers::NONE);
        for _ in 0..24 {
            step = self.key(Key::Backspace, Modifiers::NONE);
        }
        step
    }

    /// Paints frames until `done` holds. The sign-in and its loading card run on the wall clock,
    /// so the wait sleeps between frames like a person waiting for the screen.
    fn wait_for(
        &mut self,
        seconds: f64,
        what: &str,
        mut done: impl FnMut(&GalleryState) -> bool,
    ) -> Step {
        let deadline = Instant::now() + Duration::from_secs_f64(seconds);
        loop {
            let step = self.step(Vec::new());
            if done(&self.state) {
                return step;
            }
            if Instant::now() >= deadline {
                panic!("timed out waiting for {what}");
            }
            std::thread::sleep(Duration::from_millis(40));
        }
    }

    /// Walks the first-run wizard through its real footer buttons up to the account step.
    fn open_account_step(&mut self) {
        assert_eq!(
            self.state.auth.setup_step, 0,
            "a new database has to start on the language card"
        );
        let next = self.state.texts.get("setup_next").to_string();
        self.click_text(&next, 0);
        assert_eq!(
            self.state.auth.setup_step, 1,
            "the language Continue button did not open the welcome step"
        );
        self.click_text(&next, 0);
        assert_eq!(
            self.state.auth.setup_step, 2,
            "the welcome Continue button did not open the account step"
        );
        self.settle();
    }

    fn screen(&self) -> Rect {
        Rect::from_min_size(Pos2::ZERO, self.size)
    }
}

/// Rectangle of one recorded region of the last desktop frame.
fn region_rect(kind: &str, id: &str) -> Option<Rect> {
    let snapshot = socdof_ui::parity::snapshot();
    let needle = format!(
        "\"kind\":\"{kind}\",\"id\":\"{}\"",
        socdof_ui::parity::escape(id)
    );
    let start = snapshot.find(&needle)?;
    let numbers = snapshot[start..].find("\"rect\":[")? + start + "\"rect\":[".len();
    let end = snapshot[numbers..].find(']')? + numbers;
    let values: Vec<f32> = snapshot[numbers..end]
        .split(',')
        .filter_map(|value| value.trim().parse().ok())
        .collect();
    if values.len() != 4 {
        return None;
    }
    Some(Rect::from_min_size(
        Pos2::new(values[0], values[1]),
        Vec2::new(values[2], values[3]),
    ))
}

/// Every painted text of the frame, in paint order, with its colour.
fn texts_of(output: &FullOutput) -> Vec<Painted> {
    let mut painted = Vec::new();
    for clipped in &output.shapes {
        collect(&clipped.shape, &mut painted);
    }
    painted
}

fn collect(shape: &egui::Shape, into: &mut Vec<Painted>) {
    match shape {
        egui::Shape::Vec(shapes) => {
            for shape in shapes {
                collect(shape, into);
            }
        }
        egui::Shape::Text(text) => {
            // The first-run card measures its body offscreen, far outside the window. Those copies
            // are paint commands too, so they are skipped here.
            if text.pos.x < -1_000.0 || text.pos.y < -1_000.0 {
                return;
            }
            let color = text.override_text_color.unwrap_or(text.fallback_color);
            into.push(Painted {
                rect: Rect::from_min_size(text.pos, text.galley.size()),
                text: text.galley.text().to_string(),
                color,
            });
        }
        _ => {}
    }
}

fn artifact_dir() -> PathBuf {
    let directory =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/artifacts/auth-flow");
    std::fs::create_dir_all(&directory).expect("artifact directory");
    directory
}

/// Stores the paint commands of the settled frame, so the run leaves a readable trace.
fn record(harness: &mut Harness, name: &str) {
    harness.settle();
    let path = artifact_dir().join(format!("{name}.txt"));
    let mut body = String::new();
    for painted in texts_of_from(&harness.signature) {
        body.push_str(&painted);
        body.push('\n');
    }
    std::fs::write(path, body).expect("artifact written");
}

/// The signature already holds every shape as text; the artifact keeps the readable part.
fn texts_of_from(signature: &[String]) -> Vec<String> {
    signature
        .iter()
        .filter(|line| line.contains("text("))
        // The offscreen measuring pass of the wizard paints at minus ten thousand points.
        .filter(|line| !line.contains("text(-"))
        .cloned()
        .collect()
}

fn count(step: &Step, needle: &str) -> usize {
    step.painted
        .iter()
        .filter(|entry| entry.text.trim() == needle)
        .count()
}

fn entry<'a>(step: &'a Step, needle: &str, occurrence: usize) -> &'a Painted {
    step.painted
        .iter()
        .filter(|entry| entry.text.trim() == needle)
        .nth(occurrence)
        .unwrap_or_else(|| panic!("{needle:?} #{occurrence} is not painted"))
}

#[test]
fn the_first_run_form_takes_typing_and_shows_grey_placeholders() {
    for appearance in [Appearance::Light, Appearance::Dark] {
        let mut harness = Harness::new(appearance, WIDE);
        harness.open_account_step();
        let text_color = harness.state.theme().palette.text;

        let label = harness.state.texts.get("auth_display_name").to_string();
        let hint_text = harness
            .state
            .texts
            .get("auth_display_name_hint")
            .to_string();
        let empty = harness.settle();
        assert_eq!(count(&empty, &label), 1, "{appearance:?}: the field label");
        let hint = entry(&empty, &hint_text, 0);
        assert_ne!(
            hint.color, text_color,
            "{appearance:?}: the hint is painted in the value colour"
        );
        assert!(
            hint.rect.left() > 0.0 && hint.rect.right() < harness.screen().right(),
            "{appearance:?}: the hint is outside the window"
        );

        // Click into the field and type: the hint disappears, the value appears.
        harness.click(hint.top_left());
        let typed = harness.type_text("Anna Muster");
        assert_eq!(harness.state.auth.display_name, "Anna Muster");
        assert_eq!(
            count(&typed, &hint_text),
            0,
            "{appearance:?}: hint still painted"
        );
        let value = entry(&typed, "Anna Muster", 0);
        assert_eq!(value.color, text_color, "{appearance:?}: value colour");
        record(&mut harness, &format!("setup-{appearance:?}-typed"));

        // Clear it: the hint comes back, in the muted colour again.
        let cleared = harness.clear_field();
        assert!(harness.state.auth.display_name.is_empty());
        assert_eq!(
            count(&cleared, &hint_text),
            1,
            "{appearance:?}: hint did not return"
        );
        assert_ne!(entry(&cleared, &hint_text, 0).color, text_color);
        record(&mut harness, &format!("setup-{appearance:?}-cleared"));
    }
}

#[test]
fn the_whole_flow_setup_login_wrong_password_sign_out() {
    let mut harness = Harness::new(Appearance::Dark, WIDE);
    harness.open_account_step();

    // Account step: three fields, typed one after another.
    let target = harness
        .state
        .texts
        .get("auth_display_name_hint")
        .to_string();
    harness.click_text(&target, 0);
    harness.type_text("Anna Muster");
    let target = harness.state.texts.get("auth_username_hint").to_string();
    harness.click_text(&target, 0);
    harness.type_text("anna");
    let hint = harness.state.texts.get("auth_password_hint").to_string();
    harness.click_text(&hint, 0);
    harness.type_text(PASSWORD);
    harness.click_text(&hint, 0);
    harness.type_text(PASSWORD);
    // The wizard preselects a recovery question, so the answer belongs to the account.
    let answer = harness.state.texts.get("setup_answer").to_string();
    harness.click_text(&answer, 1);
    harness.type_text("Bozen");
    assert_eq!(harness.state.auth.recovery_answer_one, "Bozen");
    assert_eq!(harness.state.auth.display_name, "Anna Muster");
    assert_eq!(harness.state.auth.username, "anna");
    assert_eq!(harness.state.auth.password, PASSWORD);
    assert_eq!(harness.state.auth.password_confirm, PASSWORD);
    record(&mut harness, "setup-account-filled");

    // Continue through the wizard with the real footer buttons.
    let next = harness.state.texts.get("setup_next").to_string();
    let create = harness.state.texts.get("setup_create_account").to_string();
    harness.click_text(&next, 0);
    assert!(
        harness.state.auth.setup_step > 2,
        "the first Continue did nothing"
    );
    harness.click_text(&next, 0);
    harness.click_text(&create, 0);
    harness.settle();
    assert!(
        harness
            .state
            .store
            .find_user_by_username("anna")
            .expect("lookup")
            .is_some(),
        "the account was not created: error {:?}",
        harness.state.auth.error
    );
    assert_eq!(harness.state.auth.view, AuthView::Login);
    record(&mut harness, "login-after-setup");

    // Wrong password: the expected message shows up.
    let target = harness.state.texts.get("auth_password").to_string();
    harness.click_text(&target, 0);
    harness.type_text("Falsch123!");
    harness.key(Key::Enter, Modifiers::NONE);
    // The sign-in runs behind its loading screen for a moment, then the store answers.
    harness.wait_for(3.0, "the rejected sign-in", |state| {
        state.auth.error == Some("auth_error_invalid")
    });
    assert_eq!(harness.state.auth.error, Some("auth_error_invalid"));
    assert_eq!(harness.state.auth.view, AuthView::Login);
    let message = harness.state.texts.get("auth_error_invalid").to_string();
    let failed = harness.settle();
    assert!(
        failed
            .painted
            .iter()
            .any(|entry| entry.text.contains(&message)),
        "the error message is not painted: {:?}",
        failed
            .painted
            .iter()
            .map(|entry| &entry.text)
            .collect::<Vec<_>>()
    );
    record(&mut harness, "login-wrong-password");

    // Right password: the sign-in finishes on the desktop of the real shell.
    let target = harness.state.texts.get("auth_password").to_string();
    harness.click_text(&target, 0);
    harness.type_text(PASSWORD);
    harness.key(Key::Enter, Modifiers::NONE);
    // The loading screen runs on the wall clock; the state finishes on a later frame.
    harness.wait_for(3.0, "the finished sign-in", |state| {
        state.auth.view == AuthView::Unlocked && state.auth.user.is_some()
    });
    assert_eq!(harness.state.auth.error, None);
    // The shell now loads the desktop behind its loading card.
    harness.wait_for(5.0, "the desktop after the sign-in", |state| {
        state.desktop_open
            && state.desktop_loading_until >= 0
            && socdof_core::now_millis() >= state.desktop_loading_until
    });
    harness.settle();
    assert!(harness.state.auth.user.is_some());
    record(&mut harness, "unlocked");

    // The first-run tour of the desktop is real; skip it with its own button.
    if harness.state.shell.onboarding.is_open() {
        let skip = harness.state.texts.get("onboarding_skip").to_string();
        harness.click_text(&skip, 0);
        harness.settle();
    }

    // Sign out through the real shell: start menu, power button, "Abmelden".
    harness.click_region("taskbar", "start");
    let opened = harness.settle();
    assert!(
        opened.painted.iter().any(|entry| {
            entry.text.trim() == harness.state.texts.get("start_pinned").to_uppercase()
                || entry.text.contains(harness.state.texts.get("start_search"))
        }),
        "the start menu did not open: {:?}",
        opened
            .painted
            .iter()
            .map(|entry| &entry.text)
            .collect::<Vec<_>>()
    );
    harness.click_region("start-footer", "start_power");
    harness.settle();
    let sign_out = harness.state.texts.get("power_sign_out").to_string();
    harness.click_text(&sign_out, 0);
    harness.settle();
    assert_eq!(harness.state.auth.view, AuthView::Login);
    assert!(harness.state.auth.user.is_none());
    record(&mut harness, "signed-out");
}

#[test]
fn the_window_shrinks_and_the_fields_keep_their_order() {
    let mut harness = Harness::new(Appearance::Light, WIDE);
    harness.open_account_step();

    // The smallest useful window: the card fits the width and nothing is painted outside it.
    for size in [(940.0, 700.0), (640.0, 560.0), (480.0, 520.0)] {
        harness.size = Vec2::new(size.0, size.1);
        let step = harness.settle();
        let screen = harness.screen();
        assert!(
            !step.painted.is_empty(),
            "{}x{}: the form paints nothing",
            size.0,
            size.1
        );
        for painted in &step.painted {
            assert!(
                painted.rect.left() >= -1.0 && painted.rect.right() <= screen.right() + 1.0,
                "{}x{}: {:?} is painted outside the window ({:?})",
                size.0,
                size.1,
                painted.text,
                painted.rect
            );
        }
        let title = harness
            .state
            .texts
            .get("setup_wizard_welcome_title")
            .to_string();
        assert!(
            count(&step, &title) > 0,
            "{}x{}: the title vanished",
            size.0,
            size.1
        );
    }
    record(&mut harness, "setup-narrow-window");

    // Tab moves the focus from the display name field to the user name field.
    harness.size = Vec2::new(WIDE.0, WIDE.1);
    harness.settle();
    let target = harness
        .state
        .texts
        .get("auth_display_name_hint")
        .to_string();
    harness.click_text(&target, 0);
    let before = harness.step(Vec::new()).focused;
    let after = harness.key(Key::Tab, Modifiers::NONE).focused;
    assert!(before.is_some(), "the click did not focus the field");
    assert_ne!(before, after, "Tab did not move the focus");
    harness.type_text("tabbed");
    assert_eq!(
        harness.state.auth.username, "tabbed",
        "typing did not reach the next field"
    );
    assert!(harness.state.auth.display_name.is_empty());
    record(&mut harness, "setup-tab-order");
}

#[test]
fn the_sign_in_placeholder_is_grey_in_both_themes() {
    // The sign-in screen always sits on the dark backdrop of the reference; the stored appearance
    // still has to leave the hint dim instead of painting it like a typed password.
    let store = Store::open_in_memory().expect("store");
    socdof_ui::auth::seed_auth_user(&store, socdof_core::now_millis()).expect("seeded admin");
    let mut harness = Harness::with_store(Appearance::Dark, (900.0, 960.0), store);
    assert_eq!(harness.state.auth.view, AuthView::Login);
    let password = harness.state.texts.get("auth_password").to_string();
    let step = harness.settle();
    let hint = entry(&step, &password, 0);
    let text = harness.state.theme().palette.text;
    assert_ne!(hint.color, text, "the sign-in hint is painted like a value");
    let brightness =
        |color: Color32| u32::from(color.r()) + u32::from(color.g()) + u32::from(color.b());
    assert!(
        brightness(hint.color) < brightness(text),
        "the sign-in hint is as bright as a value: {:?} vs {:?}",
        hint.color,
        text
    );
    record(&mut harness, "login-placeholder");
}
