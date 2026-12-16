//! Geometry of the roles table: the "Typ" column has to sit inside the card.
//!
//! `settings_parity` checks that the labels are painted and in order. This test reads back the
//! painted glyph boxes of one headless frame and proves the table really fits: every header and
//! every type value lies inside the clip rectangle of the card, no glyph is cut off at its right
//! edge, and the columns keep their order. The earlier grid layout put the type column at x≈1173
//! in an 1100 pt frame, where nothing could be read; this test fails for that layout.

use egui::{Context, FullOutput, Pos2, RawInput, Rect, Vec2};
use socdof_core::domain::settings::Language;
use socdof_core::store::Store;
use socdof_ui::focus::FocusState;
use socdof_ui::i18n::UiTexts;
use socdof_ui::settings::{self, SettingsState, SettingsTab};
use socdof_ui::theme::{Appearance, Theme};

const WIDTH: f32 = 1100.0;
const HEIGHT: f32 = 1500.0;

/// One painted text of the frame with its glyph box and the clip rectangle it was painted into.
struct Painted {
    box_: Rect,
    clip: Rect,
    text: String,
}

fn texts() -> UiTexts {
    UiTexts::embedded(Language::De).expect("catalogue")
}

fn frame(appearance: Appearance) -> FullOutput {
    let texts = texts();
    let store = Store::open_in_memory().expect("store");
    settings::seed_settings(&store, &texts).expect("seed");
    let mut state = SettingsState::new();
    state.refresh(&store).expect("refresh");
    state.set_tab(SettingsTab::Roles);

    let ctx: Context = socdof_ui::theme::headless_context();
    let theme = Theme::new(appearance, "indigo");
    let mut focus = FocusState::default();
    let now = socdof_ui::dashboard::SAMPLE_NOW_MS;
    let mut output = None;
    for _ in 0..2 {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(WIDTH, HEIGHT))),
            time: Some(1.0),
            ..Default::default()
        };
        output = Some(ctx.run(input, |ctx| {
            settings::settings(ctx, &theme, &texts, &mut focus, &mut state, &store, now);
        }));
    }
    output.expect("frame")
}

fn collect(shape: &egui::Shape, clip: Rect, into: &mut Vec<Painted>) {
    match shape {
        egui::Shape::Vec(shapes) => {
            for shape in shapes {
                collect(shape, clip, into);
            }
        }
        egui::Shape::Text(text) => {
            let size = text.galley.size();
            into.push(Painted {
                box_: Rect::from_min_size(text.pos, size),
                clip,
                text: text.galley.text().to_string(),
            });
        }
        _ => {}
    }
}

fn painted(output: &FullOutput) -> Vec<Painted> {
    let mut into = Vec::new();
    for clipped in &output.shapes {
        collect(&clipped.shape, clipped.clip_rect, &mut into);
    }
    into
}

fn label(key: &str) -> String {
    texts().get(key).to_string()
}

fn one<'a>(painted: &'a [Painted], needle: &str) -> &'a Painted {
    let matches: Vec<&Painted> = painted
        .iter()
        .filter(|entry| entry.text.trim() == needle)
        .collect();
    assert_eq!(
        matches.len(),
        1,
        "{needle:?} is painted {} times instead of once",
        matches.len()
    );
    matches[0]
}

#[test]
fn the_type_column_is_painted_inside_the_card() {
    for appearance in [Appearance::Light, Appearance::Dark] {
        let painted = painted(&frame(appearance));
        let name = one(&painted, &label("settings_roles_col_name"));
        let description = one(&painted, &label("settings_roles_col_description"));
        let kind = one(&painted, &label("settings_roles_col_type"));
        let action = one(&painted, &label("settings_roles_col_action"));

        // The headers share one row.
        for other in [description, kind, action] {
            assert!(
                (other.box_.center().y - name.box_.center().y).abs() < 1.0,
                "{:?}: the headers are not on one row: {:?} / {:?} / {:?} / {:?}",
                appearance,
                (name.text.clone(), name.box_),
                (description.text.clone(), description.box_),
                (kind.text.clone(), kind.box_),
                (action.text.clone(), action.box_)
            );
        }
        // Name, description and type keep their order from left to right.
        assert!(name.box_.left() < description.box_.left());
        assert!(description.box_.left() < kind.box_.left());
        assert!(kind.box_.left() < action.box_.left());

        // Every header is fully inside the frame and inside the clip rectangle of its card, so
        // nothing is cut off at the card border.
        for entry in [name, description, kind, action] {
            assert!(
                entry.box_.left() >= 0.0 && entry.box_.right() <= WIDTH,
                "{:?}: {:?} reaches past the frame: {:?}",
                appearance,
                entry.text,
                entry.box_
            );
            assert!(
                entry.clip.contains_rect(entry.box_),
                "{:?}: {:?} is cut off by its clip rectangle {:?} (glyphs {:?})",
                appearance,
                entry.text,
                entry.clip,
                entry.box_
            );
            assert!(
                entry.box_.right() < entry.clip.max.x,
                "{:?}: {:?} touches the right edge of its card",
                appearance,
                entry.text
            );
        }
    }
}

#[test]
fn the_type_values_of_the_roles_stay_inside_the_same_card() {
    let painted = painted(&frame(Appearance::Light));
    let kind_header = one(&painted, &label("settings_roles_col_type"));

    // The seeded roles carry their type in the third column. Every value there has to be visible
    // and inside the same clip rectangle as the header.
    let values: Vec<&Painted> = painted
        .iter()
        .filter(|entry| {
            (entry.box_.center().y - kind_header.box_.center().y).abs() > 4.0
                && entry.box_.left() >= kind_header.box_.left() - 1.0
                && entry.box_.right() <= kind_header.clip.max.x
                && !entry.text.trim().is_empty()
        })
        .collect();
    assert!(
        !values.is_empty(),
        "no type value was painted next to the type column"
    );
    for entry in values {
        assert!(
            entry.clip.contains_rect(entry.box_),
            "{:?} is cut off by the card",
            entry.text
        );
    }
}
