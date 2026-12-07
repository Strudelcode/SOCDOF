//! Right-click menu of a taskbar app button.
//!
//! The menu is painted into the canvas, so a click at guessed coordinates proves nothing. These tests
//! drive the real widget tree with egui input events: they right-click the pin, read the entry
//! rectangles from the parity hook and click the entries, then read the window state back. A dead
//! entry (one that shows but changes nothing) fails here.

use egui::{Context, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
use socdof_core::domain::settings::Language;
use socdof_core::store::Store;
use socdof_ui::auth::QuitGate;
use socdof_ui::desktop::{
    desktop, AppId, DesktopAppearance, DesktopFrame, DesktopIcon, DesktopOutcome, IconGrid, Window,
    WindowManager, PINNED_TASKBAR,
};
use socdof_ui::focus::FocusState;
use socdof_ui::i18n::UiTexts;
use socdof_ui::icons::Icon;
use socdof_ui::shell::{Onboarding, ShellState};
use socdof_ui::theme::{headless_context, Appearance, Theme};

const NOW: i64 = 1_000_000;

/// One interactive desktop: the state a frame needs plus the click helpers of the test.
struct Harness {
    ctx: Context,
    focus: FocusState,
    theme: Theme,
    texts: UiTexts,
    shell: ShellState,
    icons: IconGrid,
    windows: WindowManager,
    store: Store,
    quit_gate: QuitGate,
    now: i64,
}

impl Harness {
    fn new() -> Self {
        let texts = UiTexts::embedded(Language::De).expect("embedded catalogue");
        let mut shell = ShellState::new();
        // The first-run tour is modal and would cover the bar.
        shell.onboarding = Onboarding::restore(true);
        let app = AppId::new("settings");
        let icons = IconGrid::new(vec![DesktopIcon::new(app, "Einstellungen", Icon::Settings)])
            .pinned(&PINNED_TASKBAR);
        let mut windows = WindowManager::default();
        windows.open(
            Window::new(
                app,
                "Einstellungen",
                Rect::from_min_size(Pos2::new(80.0, 80.0), Vec2::new(640.0, 480.0)),
            ),
            NOW,
        );
        Self {
            ctx: headless_context(),
            focus: FocusState::default(),
            theme: Theme::new(Appearance::Light, "indigo"),
            texts,
            shell,
            icons,
            windows,
            store: Store::open_in_memory().expect("in-memory store"),
            quit_gate: QuitGate::new(),
            now: NOW,
        }
    }

    /// Paints one frame with the given input events and hands back what the desktop asked for.
    fn frame(&mut self, events: Vec<Event>) -> DesktopOutcome {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 800.0))),
            events,
            time: Some(self.now as f64 / 1_000.0),
            ..Default::default()
        };
        let mut outcome = DesktopOutcome::default();
        let Self {
            ctx,
            focus,
            theme,
            texts,
            shell,
            icons,
            windows,
            store,
            quit_gate,
            now,
        } = self;
        let _ = ctx.run(input, |ctx| {
            theme.apply(ctx);
            focus.begin_frame(ctx);
            outcome = desktop(
                ctx,
                DesktopFrame {
                    appearance: DesktopAppearance::default(),
                    theme,
                    texts,
                    shell,
                    store,
                    current_user: None,
                    quit_gate,
                },
                focus,
                icons,
                windows,
                *now,
            );
            focus.finish_frame();
        });
        outcome
    }

    /// Presses and releases one pointer button, which is what egui needs to report a click.
    fn click(&mut self, pos: Pos2, button: PointerButton) {
        for pressed in [true, false] {
            self.frame(vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ]);
        }
    }

    fn right_click(&mut self, kind: &str, id: &str) -> Pos2 {
        // egui anchors the areas with the viewport of the previous pass, so the rectangles of the
        // very first painted frame are still off; one more frame settles them.
        self.frame(Vec::new());
        let rect = region_rect(kind, id).unwrap_or_else(|| panic!("{kind} {id} is recorded"));
        let pos = Pos2::new(rect.center().x, rect.center().y);
        self.click(pos, PointerButton::Secondary);
        // The area knows its size only after the pass in which it opened, so the entries of the
        // first pass are still laid out below the bar. One more frame settles them.
        self.frame(Vec::new());
        pos
    }

    /// Presses and releases one pointer button and hands back the outcome of the release frame,
    /// which is the frame the entry acts in.
    fn click_capturing(&mut self, pos: Pos2, button: PointerButton) -> DesktopOutcome {
        self.frame(vec![Event::PointerMoved(pos)]);
        self.frame(vec![Event::PointerButton {
            pos,
            button,
            pressed: true,
            modifiers: Modifiers::NONE,
        }]);
        self.frame(vec![Event::PointerButton {
            pos,
            button,
            pressed: false,
            modifiers: Modifiers::NONE,
        }])
    }

    fn click_entry(&mut self, label: &str) {
        let rect =
            region_rect("menu-entry", label).unwrap_or_else(|| panic!("the menu offers {label}"));
        self.click(rect.center(), PointerButton::Primary);
    }
}

/// Rectangle of one recorded region of the last frame.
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

/// A running window offers minimize and close, and both entries really change the window.
#[test]
fn the_taskbar_menu_minimizes_and_restores_the_window() {
    let mut harness = Harness::new();
    let texts = UiTexts::embedded(Language::De).expect("catalogue");
    let app = AppId::new("settings");
    harness.frame(Vec::new());

    // Right click on the pin opens the menu of the running window.
    harness.right_click("pin", "settings");
    assert!(
        harness.shell.taskbar_menu.is_some(),
        "the right click opens the window menu"
    );
    assert!(
        region_rect("menu-entry", texts.get("window_minimize")).is_some(),
        "a visible window offers minimize"
    );
    assert!(
        region_rect("menu-entry", texts.get("window_restore")).is_none(),
        "a visible window does not offer restore"
    );

    // Minimize hides it behind the bar and closes the menu.
    harness.click_entry(texts.get("window_minimize"));
    harness.frame(Vec::new());
    assert!(
        harness
            .windows
            .window(app)
            .map(|window| window.is_minimized())
            .unwrap_or(false),
        "the minimize entry minimized the window"
    );
    assert!(
        harness.shell.taskbar_menu.is_none(),
        "picking an entry closes the menu"
    );

    // The minimized window offers restore, which brings it back and focuses it.
    harness.right_click("pin", "settings");
    harness.click_entry(texts.get("window_restore"));
    harness.frame(Vec::new());
    assert!(
        !harness
            .windows
            .window(app)
            .map(|window| window.is_minimized())
            .unwrap_or(true),
        "the restore entry shows the window again"
    );
    assert_eq!(harness.windows.active(), Some(app), "restore focuses it");
}

/// A second running window can be raised with the menu entry, which changes the active window.
#[test]
fn the_taskbar_menu_focuses_another_window() {
    let mut harness = Harness::new();
    let texts = UiTexts::embedded(Language::De).expect("catalogue");
    let settings = AppId::new("settings");
    let contacts = AppId::new("contacts");
    harness.icons = IconGrid::new(vec![
        DesktopIcon::new(settings, "Einstellungen", Icon::Settings),
        DesktopIcon::new(contacts, "Kontakte", Icon::User),
    ])
    .pinned(&PINNED_TASKBAR);
    harness.windows.open(
        Window::new(
            contacts,
            "Kontakte",
            Rect::from_min_size(Pos2::new(240.0, 160.0), Vec2::new(520.0, 400.0)),
        ),
        NOW,
    );
    assert_eq!(
        harness.windows.active(),
        Some(contacts),
        "the new window is active"
    );
    harness.frame(Vec::new());

    // The settings window is behind the contacts window, so its menu offers to raise it.
    harness.right_click("pin", "settings");
    assert!(
        region_rect("menu-entry", texts.get("window_focus")).is_some(),
        "a visible window offers to be focused"
    );
    harness.click_entry(texts.get("window_focus"));
    harness.frame(Vec::new());
    assert_eq!(
        harness.windows.active(),
        Some(settings),
        "the focus entry raised the settings window"
    );
    assert!(
        harness
            .windows
            .window(contacts)
            .map(|window| !window.is_minimized())
            .unwrap_or(false),
        "focusing one window leaves the other one visible"
    );
}

/// Closing through the menu removes the window; the pin then offers to open the app again.
#[test]
fn the_taskbar_menu_closes_the_window_and_opens_it_again() {
    let mut harness = Harness::new();
    let texts = UiTexts::embedded(Language::De).expect("catalogue");
    let app = AppId::new("settings");
    harness.frame(Vec::new());

    harness.right_click("pin", "settings");
    harness.click_entry(texts.get("window_close"));
    harness.frame(Vec::new());
    assert!(!harness.windows.is_open(app), "close removes the window");

    // The app has no window now, so the menu offers exactly the start action.
    harness.right_click("pin", "settings");
    assert!(
        region_rect("menu-entry", texts.get("window_close")).is_none(),
        "a closed app has nothing to close"
    );
    assert!(
        region_rect("menu-entry", texts.get("desktop_open_app")).is_some(),
        "a closed app offers to open"
    );
    // The reopen cooldown of the window manager has to pass before the entry opens again.
    harness.now = NOW + 20_000;
    harness.click_entry(texts.get("desktop_open_app"));
    let outcome = harness.frame(Vec::new());
    assert!(
        harness.windows.is_open(app) || outcome.open_app == Some(app),
        "the open entry starts the app again"
    );
}

/// The menu closes on Escape, on a click on the wallpaper and when another overlay opens.
#[test]
fn the_taskbar_menu_closes_like_every_other_menu() {
    let mut harness = Harness::new();
    harness.frame(Vec::new());

    harness.right_click("pin", "settings");
    assert!(harness.shell.taskbar_menu.is_some());
    let outcome = harness.frame(vec![Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }]);
    harness.frame(Vec::new());
    assert!(
        harness.shell.taskbar_menu.is_none(),
        "Escape closes the window menu"
    );
    assert!(
        !outcome.back,
        "Escape only closes the menu, it does not leave the desktop"
    );
    assert!(
        harness.windows.is_open(AppId::new("settings")),
        "Escape closes the menu and leaves the window behind it open"
    );

    harness.right_click("pin", "settings");
    assert!(harness.shell.taskbar_menu.is_some());
    harness.click(Pos2::new(1000.0, 300.0), PointerButton::Primary);
    harness.frame(Vec::new());
    assert!(
        harness.shell.taskbar_menu.is_none(),
        "a click on the wallpaper closes the window menu"
    );

    harness.right_click("pin", "settings");
    assert!(harness.shell.taskbar_menu.is_some());
    let start = region_rect("taskbar", "start").expect("the start button is recorded");
    harness.click(start.center(), PointerButton::Primary);
    harness.frame(Vec::new());
    assert!(
        harness.shell.taskbar_menu.is_none() && harness.shell.start.is_open(),
        "the start button replaces the menu instead of stacking on it"
    );
}

/// The wallpaper menu of the desktop is live as well: its entries reach the desktop.
#[test]
fn the_desktop_menu_entries_are_live() {
    let mut harness = Harness::new();
    let texts = UiTexts::embedded(Language::De).expect("catalogue");
    harness.frame(Vec::new());
    harness.frame(Vec::new());
    // Right click on the wallpaper, away from the window and the bar.
    harness.click(Pos2::new(1000.0, 300.0), PointerButton::Secondary);
    // The area learns its size in the pass it opens in, so its rows settle one frame later.
    harness.frame(Vec::new());
    harness.frame(Vec::new());
    let rect = region_rect("menu-entry", texts.get("desktop_menu_widgets"))
        .expect("the wallpaper menu offers the widgets entry");
    harness.click(rect.center(), PointerButton::Primary);
    harness.frame(Vec::new());
    assert!(
        harness.windows.is_open(AppId::new("widgets")),
        "the wallpaper entry opens the app"
    );
}

/// The menu is already in its place in the first frame that shows it: it never starts below the bar
/// and jumps up one pass later.
#[test]
fn the_taskbar_menu_opens_above_the_bar_immediately() {
    let mut harness = Harness::new();
    harness.frame(Vec::new());
    harness.frame(Vec::new());
    let pin = region_rect("pin", "settings").expect("the pin is recorded");
    let bar = region_rect("taskbar", "start").expect("the bar is recorded");
    harness.click(pin.center(), PointerButton::Secondary);
    // egui lays a new area out invisibly in the pass it appears in, so the first card with a height
    // is the first frame the menu is visible.
    let mut visible = None;
    for _ in 0..3 {
        if let Some(card) = region_rect("taskbar-menu-card", "card") {
            if card.height() > 1.0 {
                visible = Some(card);
                break;
            }
        }
        harness.frame(Vec::new());
    }
    let first = visible.expect("the menu becomes visible");
    harness.frame(Vec::new());
    let settled = region_rect("taskbar-menu-card", "card").expect("the menu stays open");
    assert_eq!(
        first, settled,
        "the menu is in its place in the first visible frame and does not jump afterwards"
    );
    assert!(
        first.bottom() <= bar.top(),
        "the menu floats above the bar instead of covering its buttons"
    );
}

/// The desktop tile opens the same menu: a running app can be minimized from its icon, which
/// previously did nothing at all.
#[test]
fn the_desktop_tile_menu_minimizes_the_running_app() {
    let mut harness = Harness::new();
    let texts = UiTexts::embedded(Language::De).expect("catalogue");
    let app = AppId::new("settings");
    harness.frame(Vec::new());
    assert!(
        harness.shell.taskbar_menu.is_none(),
        "no menu is up before the right click"
    );

    harness.right_click("tile", "settings");
    assert!(
        harness.shell.taskbar_menu.is_some(),
        "the right click on a desktop tile opens the app menu"
    );
    assert!(
        region_rect("menu-entry", texts.get("window_minimize")).is_some(),
        "the tile menu of a running window offers minimize"
    );
    harness.click_entry(texts.get("window_minimize"));
    harness.frame(Vec::new());
    assert!(
        harness
            .windows
            .window(app)
            .map(|window| window.is_minimized())
            .unwrap_or(false),
        "the tile menu minimized the window"
    );
    assert!(
        harness.shell.taskbar_menu.is_none(),
        "picking an entry closes the tile menu"
    );
}

/// A tile without a window offers to open the app, which really starts it.
#[test]
fn the_desktop_tile_menu_opens_a_closed_app() {
    let mut harness = Harness::new();
    let texts = UiTexts::embedded(Language::De).expect("catalogue");
    let dashboard = AppId::new("dashboard");
    harness.icons = IconGrid::new(vec![
        DesktopIcon::new(AppId::new("settings"), "Einstellungen", Icon::Settings),
        DesktopIcon::new(dashboard, "Dashboard", Icon::Dashboard),
    ])
    .pinned(&PINNED_TASKBAR);
    harness.frame(Vec::new());
    assert!(!harness.windows.is_open(dashboard), "the app has no window");

    harness.right_click("tile", "dashboard");
    assert!(
        region_rect("menu-entry", texts.get("desktop_open_app")).is_some(),
        "a closed app offers to open from its tile"
    );
    assert!(
        region_rect("menu-entry", texts.get("window_close")).is_none(),
        "a closed app has nothing to close"
    );
    harness.click_entry(texts.get("desktop_open_app"));
    let outcome = harness.frame(Vec::new());
    assert!(
        harness.windows.is_open(dashboard) || outcome.open_app == Some(dashboard),
        "the tile menu started the app"
    );
}

/// A start-menu tile opens the same app menu, and running an entry closes the start menu.
#[test]
fn the_start_menu_tile_opens_the_app_menu() {
    let mut harness = Harness::new();
    let texts = UiTexts::embedded(Language::De).expect("catalogue");
    let app = AppId::new("settings");
    harness.shell.start.open();
    harness.frame(Vec::new());
    harness.frame(Vec::new());

    harness.right_click("start-tile", "settings");
    assert!(
        harness.shell.taskbar_menu.is_some(),
        "the right click on a start tile opens the app menu"
    );
    assert!(
        region_rect("menu-entry", texts.get("window_minimize")).is_some(),
        "the start tile menu of a running window offers minimize"
    );
    harness.click_entry(texts.get("window_minimize"));
    harness.frame(Vec::new());
    assert!(
        harness
            .windows
            .window(app)
            .map(|window| window.is_minimized())
            .unwrap_or(false),
        "the start tile menu minimized the window"
    );
    assert!(
        !harness.shell.start.is_open(),
        "running an entry closes the start menu behind the card"
    );
}

/// Pinning appends a real button to the bar, the button's own menu releases it again, and both
/// steps are reported to the host that stores the bar.
#[test]
fn the_pin_entry_pins_and_releases_the_taskbar_button() {
    let mut harness = Harness::new();
    let texts = UiTexts::embedded(Language::De).expect("catalogue");
    // `products` is not in the fixed table, so it starts without a button.
    let products = AppId::new("products");
    harness.icons = IconGrid::new(vec![
        DesktopIcon::new(AppId::new("settings"), "Einstellungen", Icon::Settings),
        DesktopIcon::new(products, "Produkte", Icon::Package),
    ]);
    harness.frame(Vec::new());
    assert!(
        !harness.shell.taskbar_pinned(products),
        "products starts without a bar button"
    );
    assert!(
        region_rect("pin", "products").is_none(),
        "the bar shows no button for it"
    );

    harness.right_click("tile", "products");
    let pin = region_rect("menu-entry", texts.get("desktop_pin_taskbar"))
        .expect("the tile menu offers to pin the app");
    let outcome = harness.click_capturing(pin.center(), PointerButton::Primary);
    harness.frame(Vec::new());
    assert!(
        harness.shell.taskbar_pinned(products),
        "the pin entry put the app on the bar"
    );
    assert!(
        outcome.taskbar_pins_changed,
        "the host is told to store the bar"
    );
    assert!(
        region_rect("pin", "products").is_some(),
        "the bar paints the new button"
    );

    // The button itself offers the release; picking it drops the button from the bar.
    harness.right_click("pin", "products");
    assert!(
        region_rect("menu-entry", texts.get("desktop_pin_taskbar")).is_none(),
        "a pinned app offers no second pin"
    );
    harness.click_entry(texts.get("desktop_unpin_taskbar"));
    harness.frame(Vec::new());
    assert!(
        !harness.shell.taskbar_pinned(products),
        "the release entry removed the app from the bar"
    );
    assert!(
        region_rect("pin", "products").is_none(),
        "the bar dropped the button"
    );
}

/// The tile menu hides the tile from the desktop, a start-menu tile offers it back, and the host is
/// asked to store the hide list in both directions.
#[test]
fn the_remove_entry_hides_the_tile_and_adds_it_back() {
    let mut harness = Harness::new();
    let texts = UiTexts::embedded(Language::De).expect("catalogue");
    let dashboard = AppId::new("dashboard");
    harness.icons = IconGrid::new(vec![
        DesktopIcon::new(AppId::new("settings"), "Einstellungen", Icon::Settings),
        DesktopIcon::new(dashboard, "Dashboard", Icon::Dashboard),
    ]);
    harness.frame(Vec::new());
    assert!(
        region_rect("tile", "dashboard").is_some(),
        "the tile is on the desktop"
    );

    harness.right_click("tile", "dashboard");
    assert!(
        region_rect("menu-entry", texts.get("desktop_remove_from_desktop")).is_some(),
        "the tile menu offers to remove the tile"
    );
    let remove = region_rect("menu-entry", texts.get("desktop_remove_from_desktop"))
        .expect("the remove entry is live");
    let outcome = harness.click_capturing(remove.center(), PointerButton::Primary);
    // The release frame still painted the tile before the entry ran; the next frame shows the grid.
    harness.frame(Vec::new());
    assert!(harness.icons.is_hidden(dashboard), "the tile is hidden");
    assert!(
        outcome.hidden_icons_changed,
        "the host is told to store the hidden tiles"
    );
    assert!(
        region_rect("tile", "dashboard").is_none(),
        "the desktop paints no tile for it any more"
    );

    // The start menu still lists the app, and its menu offers to put the tile back.
    harness.shell.start.open();
    harness.frame(Vec::new());
    harness.frame(Vec::new());
    harness.right_click("start-tile", "dashboard");
    assert!(
        region_rect("menu-entry", texts.get("desktop_remove_from_desktop")).is_none(),
        "a hidden tile offers no second remove"
    );
    harness.click_entry(texts.get("desktop_add_to_desktop"));
    harness.frame(Vec::new());
    assert!(!harness.icons.is_hidden(dashboard), "the tile is back");
    harness.shell.close_overlays();
    harness.frame(Vec::new());
    assert!(
        region_rect("tile", "dashboard").is_some(),
        "the desktop paints the tile again"
    );
}

/// A folder created from the wallpaper menu is a real tile, the folder menu can hide it, and the
/// wallpaper menu offers the way back. Both steps ask the host to store the folder list.
#[test]
fn the_folder_menu_hides_the_tile_and_shows_it_again() {
    let mut harness = Harness::new();
    let texts = UiTexts::embedded(Language::De).expect("catalogue");
    harness.windows.close(AppId::new("settings"), NOW);
    harness.frame(Vec::new());
    harness.frame(Vec::new());

    harness.click(Pos2::new(1000.0, 300.0), PointerButton::Secondary);
    harness.frame(Vec::new());
    harness.frame(Vec::new());
    let create = region_rect("menu-entry", texts.get("desktop_new_folder"))
        .expect("the wallpaper menu offers a new folder");
    let outcome = harness.click_capturing(create.center(), PointerButton::Primary);
    harness.frame(Vec::new());
    assert!(
        outcome.folders_changed,
        "the host is told to store the folder"
    );
    assert_eq!(harness.shell.folders.len(), 1, "the folder exists");
    let folder = harness.shell.folders.folders()[0].id().to_owned();
    harness.shell.close_overlays();
    harness.shell.folders.close();
    harness.frame(Vec::new());
    assert!(
        region_rect("folder", &folder).is_some(),
        "the desktop paints the folder tile"
    );

    harness.right_click("folder", &folder);
    let hide = region_rect("menu-entry", texts.get("desktop_remove_from_desktop"))
        .expect("the folder menu offers the remove entry");
    let outcome = harness.click_capturing(hide.center(), PointerButton::Primary);
    harness.frame(Vec::new());
    assert!(outcome.folders_changed, "the hide is stored as well");
    assert!(
        harness.shell.folders.is_hidden(&folder),
        "the folder is hidden"
    );
    assert!(
        region_rect("folder", &folder).is_none(),
        "the desktop paints no tile for the hidden folder"
    );

    // The wallpaper menu offers the way back, and only while a folder is hidden.
    harness.click(Pos2::new(1000.0, 300.0), PointerButton::Secondary);
    harness.frame(Vec::new());
    harness.frame(Vec::new());
    let show = region_rect("menu-entry", texts.get("desktop_show_hidden_folders"))
        .expect("the wallpaper menu offers to show the hidden folder");
    harness.click_capturing(show.center(), PointerButton::Primary);
    harness.frame(Vec::new());
    assert!(
        !harness.shell.folders.is_hidden(&folder),
        "the folder is back"
    );
    assert!(
        region_rect("folder", &folder).is_some(),
        "the desktop paints the folder tile again"
    );
}
