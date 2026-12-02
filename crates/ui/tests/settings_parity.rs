//! Structure of the settings screen against the reference module.
//!
//! The reference (`SettingsModule.tsx`) groups its sections in six navigation groups, shows the
//! overview above every caption, carries a breadcrumb with a section search in its toolbar and has
//! no position badge. Sections it offers but this edition cannot deliver (Google/iCal connections,
//! the Windows desktop app and the system reset) are part of the navigation as dimmed entries
//! without a click path. These tests pin that structure, the texts every entry resolves and the
//! fact that each section renders with its own description in light and dark.

use egui::{Pos2, RawInput, Rect, Vec2};
use socdof_core::domain::settings::Language;
use socdof_core::store::Store;
use socdof_ui::focus::FocusState;
use socdof_ui::i18n::UiTexts;
use socdof_ui::settings::{self, NavEntry, SettingsState, SettingsTab};
use socdof_ui::snapshot::signature;
use socdof_ui::theme::{Appearance, Theme};

/// The reference sidebar order of the captions; the overview group prints none.
const REFERENCE_GROUPS: [&str; 6] = [
    "settings_group_overview",
    "settings_group_display",
    "settings_group_company",
    "settings_group_system",
    "settings_group_accounts",
    "settings_group_admin",
];

/// Reference sections this host cannot offer, with the reason each one is missing.
const UNAVAILABLE: [(&str, &str); 3] = [
    (
        "settings_nav_connections",
        "Google Calendar sync needs an OAuth round trip the WASM host does not run",
    ),
    (
        "settings_nav_windows",
        "the desktop app settings describe the native Windows build",
    ),
    (
        "settings_nav_reset",
        "the factory reset of the reference is not implemented here",
    ),
];

fn texts() -> UiTexts {
    UiTexts::embedded(Language::De).expect("catalogue")
}

/// Paints the settings screen twice at a desktop size and returns the settled signature.
fn render(
    appearance: Appearance,
    state: &mut SettingsState,
    store: &Store,
    texts: &UiTexts,
) -> Vec<String> {
    let ctx = socdof_ui::theme::headless_context();
    let theme = Theme::new(appearance, "indigo");
    let mut focus = FocusState::default();
    let now = socdof_ui::dashboard::SAMPLE_NOW_MS;
    let mut output = None;
    for _ in 0..2 {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1100.0, 1500.0))),
            time: Some(1.0),
            ..Default::default()
        };
        output = Some(ctx.run(input, |ctx| {
            settings::settings(ctx, &theme, texts, &mut focus, state, store, now);
        }));
    }
    signature(&output.expect("frame"))
}

/// All painted text of a frame, joined for containment checks.
fn painted(lines: &[String]) -> String {
    lines.join("\n")
}

fn seeded_store(texts: &UiTexts) -> (Store, SettingsState) {
    let store = Store::open_in_memory().expect("store");
    settings::seed_settings(&store, texts).expect("seed");
    let mut state = SettingsState::new();
    state.refresh(&store).expect("refresh");
    (store, state)
}

#[test]
fn the_navigation_uses_the_reference_groups_in_order() {
    let nav = settings::settings_nav();
    let captions: Vec<&str> = nav.iter().map(|(caption, _)| *caption).collect();
    assert_eq!(captions, REFERENCE_GROUPS);

    // The overview entry sits above every caption and therefore has a group of its own.
    assert_eq!(nav[0].1, &[NavEntry::Tab(SettingsTab::Home)]);
}

#[test]
fn every_section_appears_exactly_once_in_navigation_order() {
    let sections = settings::settings_sections();
    assert_eq!(sections.len(), SettingsTab::ALL.len());
    assert_eq!(sections, SettingsTab::ALL.to_vec());

    let mut seen = Vec::new();
    for (_, entries) in settings::settings_nav() {
        for entry in entries {
            if let NavEntry::Tab(tab) = entry {
                assert!(
                    seen.iter().all(|other| other != tab),
                    "{tab:?} is listed twice"
                );
                seen.push(*tab);
            }
        }
    }
    assert_eq!(seen, sections);
}

#[test]
fn the_unavailable_sections_are_navigation_entries_without_a_click_path() {
    let texts = texts();
    let mut unavailable = Vec::new();
    for (_, entries) in settings::settings_nav() {
        for entry in entries {
            if let NavEntry::Unavailable(key) = entry {
                unavailable.push(*key);
            }
        }
    }
    let expected: Vec<&str> = UNAVAILABLE.iter().map(|(key, _)| *key).collect();
    assert_eq!(unavailable, expected);

    for (key, reason) in UNAVAILABLE {
        // The entry names itself in every catalogue, so the dimmed row is readable.
        assert!(!texts.get(key).is_empty(), "{key} has no text ({reason})");
        // No section carries that label, so the entry cannot be reached by any other route.
        assert!(
            SettingsTab::ALL
                .iter()
                .all(|tab| texts.get(tab.label_key()) != texts.get(key)),
            "{key} duplicates a section label"
        );
        assert!(SettingsTab::ALL.iter().all(|tab| tab.desc_key() != key));
    }
}

#[test]
fn the_overview_lists_every_section_and_the_navigation_prints_all_groups() {
    let texts = texts();
    let (store, mut state) = seeded_store(&texts);
    state.set_tab(SettingsTab::Home);
    let frame = painted(&render(Appearance::Light, &mut state, &store, &texts));

    // Every caption is printed except the overview's: the reference keeps that entry above the
    // first caption, so its own group is never labelled.
    for (caption, _) in settings::settings_nav() {
        if caption == "settings_group_overview" {
            assert!(
                !frame.contains(&texts.get(caption).to_uppercase()),
                "the overview group must not print a caption"
            );
            continue;
        }
        assert!(
            frame.contains(&texts.get(caption).to_uppercase()),
            "caption {caption} is missing from the sidebar"
        );
    }
    for tab in SettingsTab::ALL {
        assert!(
            frame.contains(texts.get(tab.label_key())),
            "{tab:?} is missing from the overview or the sidebar"
        );
    }
    for (key, _) in UNAVAILABLE {
        assert!(
            frame.contains(texts.get(key)),
            "the unavailable entry {key} is not drawn"
        );
    }
}

/// Field labels of the reference's `general` section, in the order the module prints them
/// (`SettingsModule.tsx`, section `general`).
const GENERAL_FIELDS: [&str; 20] = [
    "settings_profile_name",
    "settings_profile_legal_form",
    "settings_profile_street",
    "settings_profile_zip_city",
    "settings_profile_country",
    "settings_profile_email",
    "settings_profile_phone",
    "settings_bank_section_title",
    "settings_profile_tax_id",
    "settings_currency_label",
    "settings_payments_link_title",
    "settings_sdi_section_title",
    "settings_sdi_transmitter",
    "settings_sdi_fiscal_code",
    "settings_sdi_regime",
    "settings_sdi_recipient",
    "settings_sdi_pec",
    "settings_support_section_title",
    // The right-to-left cluster paints the expanded choice first, the collapsed one left of it.
    "settings_support_chatter_expanded",
    "settings_support_chatter_collapsed",
];

#[test]
fn the_company_section_carries_the_reference_fields_in_order() {
    let texts = texts();
    let (store, mut state) = seeded_store(&texts);
    state.set_tab(SettingsTab::General);
    for appearance in [Appearance::Light, Appearance::Dark] {
        // Long labels wrap, so the frame is compared with collapsed whitespace.
        let frame = painted(&render(appearance, &mut state, &store, &texts))
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let mut cursor = 0;
        for key in GENERAL_FIELDS {
            let rendered = texts.get(key);
            // Block headings print upper case; field labels keep the catalogue casing.
            let heading = matches!(
                key,
                "settings_bank_section_title"
                    | "settings_sdi_section_title"
                    | "settings_support_section_title"
            );
            let label = if heading {
                rendered.to_uppercase()
            } else {
                rendered.to_owned()
            };
            let label = label.split_whitespace().collect::<Vec<_>>().join(" ");
            let offset = frame[cursor..].find(&label).unwrap_or_else(|| {
                panic!("{key} ({label}) is missing from the company section in {appearance:?}")
            });
            cursor += offset + label.len();
        }

        // The clock and currency formats live in the reference's `Sprache` block, not here.
        for key in ["settings_date_format", "settings_timezone"] {
            assert!(
                !frame.contains(texts.get(key)),
                "{key} still sits in the company section"
            );
        }
    }
}

#[test]
fn every_section_renders_with_its_own_description_in_both_themes() {
    let texts = texts();
    let (store, mut state) = seeded_store(&texts);
    for appearance in [Appearance::Light, Appearance::Dark] {
        for tab in SettingsTab::ALL {
            state.set_tab(tab);
            let frame = painted(&render(appearance, &mut state, &store, &texts));
            assert!(
                frame.contains(texts.get(tab.label_key())),
                "{tab:?} does not name itself in {appearance:?}"
            );
            assert!(
                frame.contains(texts.get(tab.desc_key())),
                "{tab:?} does not show its description in {appearance:?}"
            );
        }
    }
}
