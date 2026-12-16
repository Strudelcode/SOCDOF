//! Close-button cooldown, lock screen bar, tray buttons and the sign-in hand-over.
//!
//! These four surfaces were without visual cover: the X could end the application on a single click,
//! the lock screen had no way out, the speaker in the tray swallowed every click and the gate snapped
//! into the workspace. The scenes below compare the settled frames against their own goldens
//! (`tests/golden/chrome-*.txt`, created with `UPDATE_CHROME_SNAPSHOTS=1`), the logic tests pin the
//! reference's two second cooldown and the tray action table.

use std::fs;
use std::path::PathBuf;

use socdof_core::domain::settings::Language;
use socdof_core::store::Store;
use socdof_ui::auth::{
    auth, desktop_fade, AuthState, QuitGate, CONTROLS_COOLDOWN_MS, DESKTOP_TRANSITION_MS,
};
use socdof_ui::desktop::{
    activate_pin, taskbar_menu_entries, tray_buttons, AppId, AppMenuRow, DesktopIcon, IconGrid,
    TaskbarMenu, TaskbarMenuAction, TrayAction, Window, WindowManager, PINNED_TASKBAR,
};
use socdof_ui::focus::FocusState;
use socdof_ui::i18n::UiTexts;
use socdof_ui::icons::Icon;
use socdof_ui::snapshot::signature;
use socdof_ui::theme::{headless_context, Appearance, Theme};

const NOW: i64 = 1_000_000;

fn golden_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("golden")
        .join(name)
}

/// Compares one settled frame against its golden, creating it only when asked to.
///
/// Existing goldens stay untouched unless `UPDATE_CHROME_SNAPSHOTS=1` is set, so a regression fails
/// instead of being accepted.
fn assert_golden(name: &str, lines: &[String]) {
    let path = golden_path(name);
    let current = lines.join("\n");
    if std::env::var_os("UPDATE_CHROME_SNAPSHOTS").is_some() {
        fs::write(&path, &current).expect("write golden");
        return;
    }
    let saved = fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("missing golden {name}; run UPDATE_CHROME_SNAPSHOTS=1"));
    // A Windows checkout with `core.autocrlf` stores the golden with CRLF; the frame is written with
    // LF. Compare the content, not the checkout convention (the same rule the visual suite uses).
    let saved = saved.replace("\r\n", "\n");
    assert_eq!(saved, current, "the frame of {name} changed");
}

/// The login screen with a freshly opened account, painted twice so the layout has settled.
fn auth_frame(
    store: &Store,
    appearance: Appearance,
    state: &mut AuthState,
    transition: Option<f32>,
) -> Vec<String> {
    let ctx = headless_context();
    let theme = Theme::new(appearance, "indigo");
    let texts = UiTexts::embedded(Language::De).expect("embedded catalogue");
    let mut focus = FocusState::default();
    let mut output = None;
    for _ in 0..2 {
        output = Some(ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::Vec2::new(900.0, 820.0),
                )),
                time: Some(1.0),
                ..Default::default()
            },
            |ctx| {
                theme.apply(ctx);
                focus.begin_frame(ctx);
                auth(ctx, &theme, &texts, &mut focus, state, store, NOW);
                if let Some(progress) = transition {
                    desktop_fade(ctx, &theme, progress);
                }
                focus.finish_frame();
            },
        ));
    }
    signature(&output.expect("frame"))
}

fn signed_in_state(store: &Store) -> AuthState {
    socdof_ui::seed_users(store).expect("seed users");
    AuthState::signed_in(store, "admin", "Socdof2026!", NOW).expect("signed in")
}

/// The reference starts the cooldown with `startControlsCooldown` and clears it after 2000 ms
/// (`DesktopWindowWorkspace.tsx:1155`); the user remembered three seconds, the source is the
/// reference. A click inside the window only shows the hint, afterwards the confirmation opens.
#[test]
fn the_close_button_keeps_the_two_second_cooldown_of_the_reference() {
    assert_eq!(CONTROLS_COOLDOWN_MS, 2_000, "reference cooldown");
    let mut gate = QuitGate::new();
    gate.window_closed(NOW);
    assert!(gate.cooling(NOW), "the cooldown starts with the closing");
    assert!(
        gate.cooling(NOW + 1_999),
        "still cooling one tick before the end"
    );
    assert!(!gate.cooling(NOW + 2_000), "free again after two seconds");

    gate.request(NOW + 500);
    assert!(
        gate.prompt,
        "a click inside the window explains the cooldown"
    );
    assert!(!gate.confirm, "and does not offer the quit confirmation");

    // Turning the hint into the confirmation happens from the hint's own button, not from the X.
    gate.prompt = false;
    gate.request(NOW + 2_100);
    assert!(
        gate.confirm,
        "after the cooldown the X asks before quitting"
    );
    assert!(!gate.prompt);
}

/// Escape (or the cancel link) closes a dialog without quitting and leaves the cooldown running, so
/// the X explains itself once and is usable again after the wait.
#[test]
fn a_dialog_can_be_dismissed_without_quitting() {
    let mut gate = QuitGate::new();
    gate.request(NOW);
    assert!(gate.confirm, "a click without cooldown asks first");
    gate.dismiss();
    assert!(!gate.open(), "the dialog is gone and nothing was quit");

    gate.window_closed(NOW);
    gate.request(NOW + 10);
    assert!(gate.prompt, "a click inside the cooldown explains itself");
    gate.dismiss();
    assert!(!gate.open());
    // The dialog does not reset the wait: the button is usable once the two seconds are over.
    assert!(gate.cooling(NOW + 1_000));
    assert!(!gate.cooling(NOW + CONTROLS_COOLDOWN_MS));
}

/// The hint has to be readable: the login screen paints it instead of the confirmation.
#[test]
fn the_login_screen_paints_the_cooldown_hint() {
    let store = Store::open_in_memory().expect("store");
    for appearance in [Appearance::Light, Appearance::Dark] {
        let mut state = signed_in_state(&store);
        state.show_login();
        state.quit_gate.window_closed(NOW);
        state.quit_gate.request(NOW + 10);
        let lines = auth_frame(&store, appearance, &mut state, None);
        let hint = UiTexts::embedded(Language::De)
            .expect("catalogue")
            .get("desktop_close_cooldown_prompt")
            .to_string();
        assert!(
            lines.iter().any(|line| line.contains(&hint)),
            "the cooldown hint is painted ({appearance:?})"
        );
        let suffix = match appearance {
            Appearance::Light => "light",
            Appearance::Dark => "dark",
        };
        assert_golden(&format!("chrome-close-cooldown-{suffix}.txt"), &lines);
    }
}

/// The lock screen keeps the same bar, so its X has to cool down and explain itself as well.
#[test]
fn the_lock_screen_paints_the_cooldown_hint() {
    let store = Store::open_in_memory().expect("store");
    let texts = UiTexts::embedded(Language::De).expect("catalogue");
    for appearance in [Appearance::Light, Appearance::Dark] {
        let mut state = signed_in_state(&store);
        state.lock(NOW);
        state.quit_gate.window_closed(NOW);
        state.quit_gate.request(NOW + 10);
        let lines = auth_frame(&store, appearance, &mut state, None);
        assert!(
            lines
                .iter()
                .any(|line| line.contains(texts.get("auth_locked_title"))),
            "the lock screen itself is painted ({appearance:?})"
        );
        assert!(
            lines
                .iter()
                .any(|line| line.contains(texts.get("desktop_close_cooldown_prompt"))),
            "the lock screen explains the cooldown ({appearance:?})"
        );
        let suffix = match appearance {
            Appearance::Light => "light",
            Appearance::Dark => "dark",
        };
        assert_golden(&format!("chrome-locked-cooldown-{suffix}.txt"), &lines);
    }
}

/// Every tray icon carries an action. A host with audio gets a real sound switch that shows the
/// state it is in; a host without audio draws the speaker as unavailable instead of swallowing
/// clicks.
#[test]
fn every_tray_button_has_an_action() {
    let muted = egui::Color32::from_rgb(0x6b, 0x72, 0x80);
    let light = tray_buttons(false, false, muted, false, false);
    let dark = tray_buttons(true, true, muted, false, false);
    assert_eq!(light.len(), 3, "speaker, theme and fullscreen");
    assert_eq!(
        light.map(|(_, id, action, _)| (id, action)),
        [
            ("socdof-taskbar-sound", TrayAction::SoundUnavailable),
            ("socdof-taskbar-theme", TrayAction::ToggleTheme),
            ("socdof-taskbar-fullscreen", TrayAction::ToggleFullscreen),
        ],
        "no tray button is left without an action"
    );
    assert_eq!(
        dark.map(|(icon, _, action, _)| (icon, action)),
        [
            (
                socdof_ui::icons::Icon::SpeakerOff,
                TrayAction::SoundUnavailable
            ),
            (socdof_ui::icons::Icon::Sun, TrayAction::ToggleTheme),
            (
                socdof_ui::icons::Icon::Minimize,
                TrayAction::ToggleFullscreen
            ),
        ],
        "the icons follow the appearance and the fullscreen state"
    );

    // The browser edition plays sound, so its speaker is a switch and not a status: the icon tells
    // whether sound is on, and a click asks the host to flip it.
    let sound_on = tray_buttons(false, false, muted, true, true);
    let sound_off = tray_buttons(false, false, muted, true, false);
    assert_eq!(sound_on[0].0, socdof_ui::icons::Icon::Speaker);
    assert_eq!(sound_on[0].2, TrayAction::ToggleSound);
    assert_eq!(sound_off[0].0, socdof_ui::icons::Icon::SpeakerOff);
    assert_eq!(sound_off[0].2, TrayAction::ToggleSound);
}

/// The calendar and settings pins are buttons like every other pin, and they open their real module
/// windows: neither is a silent click and neither ends on a placeholder screen.
#[test]
fn the_calendar_and_settings_pins_open_their_apps() {
    for slug in ["calendar", "settings"] {
        assert!(
            PINNED_TASKBAR.contains(&slug),
            "{slug} is a pinned taskbar button"
        );
    }
    let icons = IconGrid::new(vec![
        DesktopIcon::new(AppId::new("calendar"), "Kalender", Icon::Calendar),
        DesktopIcon::new(AppId::new("settings"), "Einstellungen", Icon::Settings),
    ]);
    let work_area = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0));
    for (slug, icon) in [("calendar", Icon::Calendar), ("settings", Icon::Settings)] {
        let mut windows = WindowManager::new();
        let app = AppId::new(slug);
        assert_eq!(
            activate_pin(&icons, &mut windows, app, work_area, NOW),
            app,
            "the {slug} pin reports its own app instead of doing nothing"
        );
        assert!(windows.is_open(app), "the {slug} pin opens a window");
        // A second click focuses the existing window instead of stacking a copy.
        assert_eq!(activate_pin(&icons, &mut windows, app, work_area, NOW), app);
        assert_eq!(
            windows.windows().iter().filter(|w| w.app() == app).count(),
            1,
            "the {slug} pin keeps one window"
        );
        assert_eq!(
            icons
                .icons()
                .iter()
                .find(|entry| entry.app() == app)
                .map(|entry| entry.icon()),
            Some(icon),
            "the {slug} pin draws its own glyph"
        );
    }
}

/// The sign-in hands over with a cross-fade of the login backdrop, not a second screen: the
/// reference only fades its content in, and a "preparing the desktop" card between the loading
/// screen and the workspace made the hand-over read as two screens.
#[test]
fn the_sign_in_fades_into_the_desktop() {
    let handover_ms = DESKTOP_TRANSITION_MS;
    assert!(
        handover_ms <= 400,
        "the hand-over stays short ({handover_ms} ms)"
    );
    let store = Store::open_in_memory().expect("store");
    for appearance in [Appearance::Light, Appearance::Dark] {
        let mut state = signed_in_state(&store);
        let lines = auth_frame(&store, appearance, &mut state, Some(0.55));
        assert!(
            !lines
                .iter()
                .any(|line| line.contains("Desktop wird vorbereitet")),
            "the hand-over paints no screen of its own ({appearance:?})"
        );
    }
}

/// The window menu of a taskbar button has no dead entry: a closed app offers one start action, a
/// running window offers focus, minimize and close (a minimized one restore and close), and every
/// entry really changes the window.
#[test]
fn the_taskbar_window_menu_changes_the_window() {
    let texts = UiTexts::embedded(Language::De).expect("embedded catalogue");
    let actions = |rows: &[AppMenuRow]| {
        rows.iter()
            .filter_map(|row| match row {
                AppMenuRow::Entry(_, _, action) => Some(*action),
                AppMenuRow::Separator => None,
            })
            .collect::<Vec<_>>()
    };
    let closed = taskbar_menu_entries(false, false, false, true, false);
    assert_eq!(
        actions(&closed),
        [TaskbarMenuAction::Open, TaskbarMenuAction::Pin],
        "a closed app offers to open and to pin"
    );
    let running = taskbar_menu_entries(true, false, false, true, false);
    assert_eq!(
        actions(&running),
        [
            TaskbarMenuAction::Focus,
            TaskbarMenuAction::Minimize,
            TaskbarMenuAction::Close,
            TaskbarMenuAction::Pin,
        ],
        "a visible window offers focus, minimize, close and pin"
    );
    let minimized = taskbar_menu_entries(true, true, false, true, false);
    assert_eq!(
        actions(&minimized),
        [
            TaskbarMenuAction::Restore,
            TaskbarMenuAction::Close,
            TaskbarMenuAction::Pin,
        ],
        "a minimized window offers restore, close and pin"
    );
    let pinned_tile = taskbar_menu_entries(false, false, true, true, true);
    assert_eq!(
        actions(&pinned_tile),
        [
            TaskbarMenuAction::Open,
            TaskbarMenuAction::Unpin,
            TaskbarMenuAction::Hide,
        ],
        "a pinned tile offers to unpin and to leave the desktop"
    );
    let hidden_tile = taskbar_menu_entries(false, false, false, false, true);
    assert_eq!(
        actions(&hidden_tile),
        [
            TaskbarMenuAction::Open,
            TaskbarMenuAction::Pin,
            TaskbarMenuAction::Show,
        ],
        "a hidden tile offers to come back"
    );
    for row in closed
        .iter()
        .chain(running.iter())
        .chain(minimized.iter())
        .chain(pinned_tile.iter())
    {
        if let AppMenuRow::Entry(_, key, _) = row {
            assert!(
                !texts.get(key).trim().is_empty(),
                "the entry {key} resolves in German"
            );
        }
    }

    let area = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::Vec2::new(1280.0, 800.0));
    let app = AppId::new("dashboard");
    let mut windows = WindowManager::default();
    windows.open(Window::new(app, "Dashboard", area.shrink(40.0)), NOW);
    assert!(windows.is_open(app), "the app has a window");

    // Minimize hides the window behind the bar but keeps it alive.
    assert!(windows.minimize(app));
    assert!(
        windows
            .window(app)
            .map(|window| window.is_minimized())
            .unwrap_or(false),
        "minimize hides the window"
    );
    // Restore brings it back and focuses it.
    assert!(windows.restore(app));
    assert!(
        !windows
            .window(app)
            .map(|window| window.is_minimized())
            .unwrap_or(true),
        "restore shows the window again"
    );
    assert_eq!(windows.active(), Some(app), "restore focuses the window");
    // Close removes it, so the button reports as closed on its next menu.
    assert!(windows.close(app, NOW));
    assert!(!windows.is_open(app), "close removes the window");
}

/// The app menu of the bar yields to the shell overlays and to Escape, like every other menu.
#[test]
fn the_taskbar_menu_yields_to_overlays_and_escape() {
    let menu = || TaskbarMenu {
        app: AppId::new("dashboard"),
        pos: egui::Pos2::new(120.0, 700.0),
        from_tile: false,
    };
    let mut shell = socdof_ui::shell::ShellState::new();
    shell.taskbar_menu = Some(menu());
    shell.toggle_start();
    assert!(
        shell.start.is_open() && shell.taskbar_menu.is_none(),
        "the start menu closes the app menu of the bar"
    );

    shell.taskbar_menu = Some(menu());
    assert!(shell.dismiss_top_overlay(), "Escape finds the open menu");
    assert!(shell.taskbar_menu.is_none(), "Escape closes the app menu");

    shell.taskbar_menu = Some(menu());
    shell.open_palette();
    assert!(shell.taskbar_menu.is_none(), "the palette closes it too");
}
