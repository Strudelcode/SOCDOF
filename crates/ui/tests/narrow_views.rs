//! Narrow-width rendering of the therapy dashboard and the calendar quick-create sheet.
//!
//! Both screens are phone-only: the calendar shows its quick-create button and bottom sheet below
//! 480 points, and the therapy practice opens on its dashboard. These tests render them at
//! 432 × 768 with the real headless egui context and lock the layout with goldens. They also
//! assert the two properties that were broken before the layout fixes: the sheet keeps its full
//! height (the form reaches down to the location field) and the therapy key figures sit two per
//! row with full-width cards.

use std::fs;
use std::path::PathBuf;

use egui::{Context, Pos2, RawInput, Rect, Vec2};
use socdof_core::domain::settings::Language;
use socdof_core::store::Store;
use socdof_ui::appointments::{self, AppointmentsState};
use socdof_ui::calendar::CalendarState;
use socdof_ui::focus::FocusState;
use socdof_ui::i18n::UiTexts;
use socdof_ui::snapshot::signature;
use socdof_ui::theme::{Appearance, Theme};
use socdof_ui::therapie::{self, TherapieState};

/// Width of the phone viewport; below the 480-point quick-sheet threshold.
const WIDTH: f32 = 432.0;
/// Height of the phone viewport.
const HEIGHT: f32 = 768.0;

fn golden_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("golden")
        .join(name)
}

fn texts() -> UiTexts {
    UiTexts::embedded(Language::De).expect("catalogue")
}

fn theme(appearance: Appearance) -> Theme {
    Theme::new(appearance, "indigo")
}

/// Renders two frames at the phone size (the second frame is the settled layout) and returns the
/// painted signature lines.
fn render(mut draw: impl FnMut(&Context)) -> Vec<String> {
    let ctx = socdof_ui::theme::headless_context();
    let mut output = None;
    for _ in 0..2 {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(WIDTH, HEIGHT))),
            time: Some(1.0),
            ..Default::default()
        };
        output = Some(ctx.run(input, |ctx| draw(ctx)));
    }
    signature(&output.expect("frame"))
}

fn assert_golden(name: &str, lines: &[String]) {
    let painted = lines.join("\n");
    let path = golden_path(name);
    if std::env::var_os("UPDATE_SNAPSHOTS").is_some() {
        fs::write(&path, format!("{painted}\n")).expect("write golden");
        return;
    }
    let expected = fs::read_to_string(&path).unwrap_or_else(|_| {
        panic!(
            "missing narrow golden {name}; run UPDATE_SNAPSHOTS=1 cargo test -p socdof-ui --test narrow_views"
        )
    });
    let expected = expected.replace("\r\n", "\n");
    assert_eq!(
        expected.trim_end(),
        painted.trim_end(),
        "narrow golden mismatch: {name}"
    );
}

fn therapy_overview(appearance: Appearance) -> Vec<String> {
    let store = Store::open_in_memory().expect("store");
    let texts = texts();
    therapie::seed_sample(&store, &texts).expect("therapy seed");
    let mut state = TherapieState::new();
    state.reset_for_open(&store).expect("open overview");
    let theme = theme(appearance);
    let mut focus = FocusState::default();
    let now = therapie::SAMPLE_NOW_MS;
    render(|ctx| {
        therapie::therapie(ctx, &theme, &texts, &mut focus, &mut state, &store, now);
    })
}

fn therapy_appointments(appearance: Appearance) -> Vec<String> {
    let store = Store::open_in_memory().expect("store");
    let texts = texts();
    therapie::seed_sample(&store, &texts).expect("therapy seed");
    let mut state = TherapieState::new();
    state.reset_for_open(&store).expect("open overview");
    state.open_appointments(&store).expect("open appointments");
    let theme = theme(appearance);
    let mut focus = FocusState::default();
    let now = therapie::SAMPLE_NOW_MS;
    render(|ctx| {
        therapie::therapie(ctx, &theme, &texts, &mut focus, &mut state, &store, now);
    })
}

fn calendar_quick_sheet(appearance: Appearance) -> Vec<String> {
    let store = Store::open_in_memory().expect("store");
    let texts = texts();
    let now = appointments::SAMPLE_NOW_MS;
    appointments::seed_appointments(&store, &texts).expect("appointment seed");
    let mut state = AppointmentsState::new();
    // Pin the focused day so the prefill does not depend on the day the test runs.
    state.calendar = CalendarState::from_millis(now);
    state.refresh(&store).expect("refresh");
    state.start_quick_sheet(now);
    let theme = theme(appearance);
    let mut focus = FocusState::default();
    render(|ctx| {
        appointments::appointments(ctx, &theme, &texts, &mut focus, &mut state, &store, now);
    })
}

/// Finds the paint position of a text label in a signature.
fn text_positions(lines: &[String], needle: &str) -> Vec<(f32, f32)> {
    let quoted = format!("{needle:?}");
    let mut positions = Vec::new();
    for line in lines {
        if !line.contains(&quoted) {
            continue;
        }
        let Some(start) = line.find("text(") else {
            continue;
        };
        let rest = &line[start + "text(".len()..];
        let fields: Vec<&str> = rest.splitn(3, ',').collect();
        if fields.len() < 2 {
            continue;
        }
        if let (Ok(x), Ok(y)) = (
            fields[0].trim().parse::<f32>(),
            fields[1].trim().parse::<f32>(),
        ) {
            positions.push((x, y));
        }
    }
    positions
}

fn text_position(lines: &[String], needle: &str) -> Option<(f32, f32)> {
    text_positions(lines, needle).into_iter().next()
}

#[test]
fn narrow_therapy_dashboard_and_quick_sheet_match_their_goldens() {
    for appearance in [Appearance::Light, Appearance::Dark] {
        let key = match appearance {
            Appearance::Light => "light",
            Appearance::Dark => "dark",
        };
        assert_golden(
            &format!("narrow-{key}-de-therapy-overview.txt"),
            &therapy_overview(appearance),
        );
        assert_golden(
            &format!("narrow-{key}-de-therapy-appointments.txt"),
            &therapy_appointments(appearance),
        );
        assert_golden(
            &format!("narrow-{key}-de-calendar-quick-sheet.txt"),
            &calendar_quick_sheet(appearance),
        );
    }
}

#[test]
fn the_therapy_dashboard_sets_two_key_figures_per_row_on_a_phone() {
    let lines = therapy_overview(Appearance::Light);
    let texts = texts();
    let hours = text_position(&lines, texts.get("therapie_kpi_hours"))
        .expect("hours key figure is painted");
    let open =
        text_position(&lines, texts.get("therapie_kpi_open")).expect("open key figure is painted");
    let billed = text_position(&lines, texts.get("therapie_kpi_billed"))
        .expect("billed key figure is painted");
    assert!(
        (hours.1 - open.1).abs() < 2.0,
        "hours and open key figures must share one row: {hours:?} vs {open:?}"
    );
    assert!(
        open.0 > hours.0 + 100.0,
        "the second key figure must sit in the right column: {hours:?} vs {open:?}"
    );
    assert!(
        billed.1 > hours.1 + 40.0,
        "the fifth key figure wraps to the next row: {billed:?} vs {hours:?}"
    );
    assert!(
        open.0 < WIDTH - 24.0 && hours.0 > 24.0,
        "key figures stay inside the phone panel: {hours:?} vs {open:?}"
    );
}

#[test]
fn the_calendar_quick_sheet_keeps_its_form_height_on_a_phone() {
    let lines = calendar_quick_sheet(Appearance::Light);
    let texts = texts();
    // The quick-create button at the end of the calendar shares the title key; the sheet title is
    // the occurrence inside the visible panel.
    let title = text_positions(&lines, texts.get("appointments_quick_add"))
        .into_iter()
        .find(|(_, y)| *y < HEIGHT)
        .expect("sheet title is painted inside the phone panel");
    let date = text_positions(&lines, texts.get("appointments_date"))
        .into_iter()
        .find(|(_, y)| *y < HEIGHT)
        .expect("date field is painted inside the phone panel");
    let location = text_positions(&lines, texts.get("appointments_location"))
        .into_iter()
        .find(|(_, y)| *y < HEIGHT)
        .expect("location field is painted inside the phone panel");
    // The sheet is anchored at the bottom: its title sits in the upper part of the panel and the
    // scrollable form reaches past the date field down to the location field. A bottom-anchored
    // area without an explicit height collapsed to its header and cut the form off at the screen
    // edge.
    assert!(
        title.1 > 60.0 && title.1 < HEIGHT * 0.45,
        "quick-sheet title must sit at the top of the bottom sheet: {title:?}"
    );
    assert!(
        date.1 > title.1 && location.1 > date.1 + 150.0,
        "the quick-sheet form must extend down the panel: {date:?} vs {location:?}"
    );
    assert!(
        location.1 < HEIGHT - 16.0,
        "the location field has to be visible without scrolling: {location:?}"
    );
    // Both date fields start on the focused day.
    let focused = CalendarState::from_millis(appointments::SAMPLE_NOW_MS).formatted();
    let quoted = format!("{focused:?}");
    let painted_dates = lines
        .iter()
        .filter(|line| line.contains("text(") && line.contains(&quoted))
        .count();
    assert!(
        painted_dates >= 2,
        "start and end date must both show the focused day {focused}: painted {painted_dates}"
    );
}
