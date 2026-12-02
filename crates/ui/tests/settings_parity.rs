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
    render_at(1100.0, 1500.0, appearance, state, store, texts)
}

/// Paints the settings screen twice at the given viewport and returns the settled signature.
fn render_at(
    width: f32,
    height: f32,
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
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(width, height))),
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

/// Card header of every section: the reference title and description keys.
fn card_header(tab: SettingsTab) -> (&'static str, &'static str) {
    match tab {
        SettingsTab::Home => ("settings_tab_home", "settings_desc_home"),
        SettingsTab::Display => ("settings_display_card_title", "settings_display_hint"),
        SettingsTab::General => ("settings_general_card_title", "settings_general_card_desc"),
        SettingsTab::Payments => (
            "settings_payments_card_title",
            "settings_payments_card_desc",
        ),
        SettingsTab::Letterhead => ("settings_letterhead_card_title", "settings_letterhead_hint"),
        SettingsTab::Appearance => (
            "settings_personalization_card_title",
            "settings_personalization_card_desc",
        ),
        SettingsTab::Language => (
            "settings_language_card_title",
            "settings_language_card_desc",
        ),
        SettingsTab::Shortcuts => (
            "settings_shortcuts_card_title",
            "settings_shortcuts_card_desc",
        ),
        SettingsTab::Audio => ("settings_audio_card_title", "settings_audio_card_desc"),
        SettingsTab::Users => ("settings_users_card_title", "settings_users_card_desc"),
        SettingsTab::Roles => ("settings_roles_card_title", "settings_roles_card_desc"),
        SettingsTab::Security => (
            "settings_security_card_title",
            "settings_security_card_desc",
        ),
        SettingsTab::Updates => ("settings_updates_card_title", "settings_updates_card_desc"),
        SettingsTab::Backup => ("settings_backup_card_title", "settings_backup_card_desc"),
        SettingsTab::Portable => ("settings_portable_card_title", "settings_portable_hint"),
    }
}

/// First field labels of every section in the order the reference module prints them. Each entry
/// names the catalogue key, or the literal text where the reference uses a fixed caption.
fn field_order(tab: SettingsTab) -> Vec<&'static str> {
    match tab {
        SettingsTab::Home => vec![
            "settings_home_workspace",
            "settings_home_workspace_desc",
            "settings_tab_display",
        ],
        SettingsTab::Display => vec![
            "settings_display_detect",
            "settings_display_no_monitors",
            "settings_display_scale",
        ],
        SettingsTab::General => GENERAL_FIELDS.to_vec(),
        SettingsTab::Payments => vec![
            "settings_bank_name",
            "settings_bank_holder",
            "settings_iban",
            "settings_bic",
        ],
        SettingsTab::Letterhead => vec!["settings_letterhead_logo", "settings_letterhead_subject"],
        SettingsTab::Appearance => vec!["settings_accent", "settings_theme", "settings_startup"],
        SettingsTab::Language => vec![
            "settings_language",
            "settings_currency_label",
            "settings_date_format",
            "settings_time_seconds",
            "settings_timezone",
        ],
        SettingsTab::Shortcuts => vec![
            "settings_shortcut_help",
            "settings_shortcut_palette",
            "settings_shortcut_start",
            "settings_shortcut_task_view",
            "settings_shortcut_lock",
            "settings_shortcut_fullscreen",
            "settings_shortcut_close_window",
            "settings_shortcut_snap",
        ],
        SettingsTab::Audio => vec!["settings_audio_desc", "settings_audio_volume"],
        SettingsTab::Users => vec![
            "settings_users_col_name",
            "settings_users_col_username",
            "settings_users_col_role",
            "settings_users_col_active",
        ],
        SettingsTab::Roles => vec![
            "settings_roles_col_name",
            "settings_roles_col_description",
            "settings_roles_col_type",
        ],
        SettingsTab::Security => vec![
            "settings_new_password",
            "settings_password_confirm",
            "settings_password_save",
            "settings_policy_title",
        ],
        SettingsTab::Updates => vec![
            "settings_update_channel",
            "settings_check_on_start",
            "settings_auto_download",
        ],
        SettingsTab::Backup => vec![],
        SettingsTab::Portable => vec!["settings_portable_enabled", "settings_portable_folder"],
    }
}

/// Collapses whitespace so wrapped labels compare as one string.
fn flat(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn every_section_carries_the_reference_card_header_in_both_themes() {
    let texts = texts();
    let (store, mut state) = seeded_store(&texts);
    for tab in SettingsTab::ALL {
        let (title_key, desc_key) = card_header(tab);
        for appearance in [Appearance::Light, Appearance::Dark] {
            state.set_tab(tab);
            let frame = flat(&painted(&render(appearance, &mut state, &store, &texts)));
            assert!(
                frame.contains(&flat(texts.get(title_key))),
                "{tab:?} does not print its card title {title_key} in {appearance:?}"
            );
            assert!(
                frame.contains(&flat(texts.get(desc_key))),
                "{tab:?} does not print its card description {desc_key} in {appearance:?}"
            );
            // The removed page heading painted the section description; only the overview keeps
            // its own description in the card head, so no section may print it a second time.
            let tooltip = texts.get(tab.desc_key());
            let expected = usize::from(tab == SettingsTab::Home);
            assert_eq!(
                frame.matches(&flat(tooltip)).count(),
                expected,
                "{tab:?} still repeats the page heading description in {appearance:?}"
            );
        }
    }
}

#[test]
fn every_section_prints_the_reference_fields_in_order() {
    let texts = texts();
    let (store, mut state) = seeded_store(&texts);
    for tab in SettingsTab::ALL {
        let order = field_order(tab);
        if order.is_empty() {
            continue;
        }
        for appearance in [Appearance::Light, Appearance::Dark] {
            state.set_tab(tab);
            let frame = flat(&painted(&render(appearance, &mut state, &store, &texts)));
            let mut cursor = 0;
            for key in &order {
                // Block captions print upper case; field labels keep the catalogue casing.
                let plain = flat(texts.get(key));
                let label = if frame[cursor..].contains(&plain) {
                    plain
                } else {
                    flat(&texts.get(key).to_uppercase())
                };
                let offset = frame[cursor..].find(&label).unwrap_or_else(|| {
                    panic!("{tab:?}: {key} ({label}) is missing or out of order in {appearance:?}")
                });
                cursor += offset + label.len();
            }
        }
    }
}

/// Field rectangles of a frame: 34 pt tall (the measured `FIELD_HEIGHT`) and wide enough to hold a
/// value.
fn field_rects(lines: &[String]) -> Vec<Rect> {
    let mut rects = Vec::new();
    for line in lines {
        let Some(start) = line.find("rect(") else {
            continue;
        };
        let rest = &line[start + 5..];
        let Some(end) = rest.find(')') else { continue };
        let values: Vec<f32> = rest[..end]
            .split(',')
            .take(4)
            .filter_map(|part| part.trim().parse().ok())
            .collect();
        if values.len() != 4 {
            continue;
        }
        let rect = Rect::from_min_max(
            Pos2::new(values[0], values[1]),
            Pos2::new(values[2], values[3]),
        );
        if (rect.height() - socdof_ui::tokens::FIELD_HEIGHT).abs() <= 1.0 && rect.width() >= 90.0 {
            rects.push(rect);
        }
    }
    rects
}

/// Two field rectangles that start on the same line, i.e. the row is drawn in columns.
fn same_row_pairs(rects: &[Rect]) -> usize {
    let mut pairs = 0;
    for (index, first) in rects.iter().enumerate() {
        for second in &rects[index + 1..] {
            if (first.min.y - second.min.y).abs() < 2.0 {
                pairs += 1;
            }
        }
    }
    pairs
}

#[test]
fn the_measured_settings_tokens_match_the_reference() {
    use socdof_ui::tokens::*;
    // Values and their derivation live in `tokens.rs` next to `SettingsModule.tsx` line numbers.
    assert_eq!(
        FIELD_HEIGHT, 34.0,
        "px-3 py-2 text-xs = 8 + 16 + 8 + border"
    );
    assert_eq!(
        FIELD_PADDING.x, 12.0,
        "px-3 = 12 pt of left and right padding"
    );
    assert_eq!(
        FIELD_PADDING.y, 8.0,
        "py-2 = 8 pt of top and bottom padding"
    );
    assert_eq!(SETTINGS_CARD_PADDING, 24.0, "p-4 sm:p-6");
    assert_eq!(
        SETTINGS_HEADER_GAP, 24.0,
        "p-6 of the header and form block"
    );
    assert_eq!(SETTINGS_GROUP_GAP, 16.0, "space-y-4");
    assert_eq!(SETTINGS_ROW_GAP, 16.0, "gap-4 between rows");
    assert_eq!(SETTINGS_COLUMN_GAP, 16.0, "gap-4 between columns");
    assert_eq!(SETTINGS_LABEL_GAP, 4.0, "mb-1 below the label");
    assert_eq!(SETTINGS_HELP_GAP, 4.0, "mt-1 above the help line");
    assert_eq!(SETTINGS_FIELD_STACK, 640.0, "sm breakpoint of the grids");
    assert_eq!(SETTINGS_SECTION_GAP, 24.0, "space-y-5 sm:space-y-6");
    assert_eq!(
        socdof_ui::components::FORM_STACK_WIDTH,
        SETTINGS_FIELD_STACK,
        "form rows stack at the reference breakpoint"
    );
}

#[test]
fn every_section_stacks_its_fields_in_the_phone_panel() {
    let texts = texts();
    let (store, mut state) = seeded_store(&texts);
    for tab in SettingsTab::ALL {
        state.set_tab(tab);
        let lines = render_at(432.0, 2400.0, Appearance::Light, &mut state, &store, &texts);
        let rects = field_rects(&lines);
        assert_eq!(
            same_row_pairs(&rects),
            0,
            "{tab:?} still paints two fields side by side at 432 pt"
        );
    }
}

#[test]
fn every_section_keeps_the_reference_columns_on_the_desktop() {
    let texts = texts();
    let (store, mut state) = seeded_store(&texts);
    let mut columns = 0;
    for tab in SettingsTab::ALL {
        state.set_tab(tab);
        let lines = render_at(
            1100.0,
            2400.0,
            Appearance::Light,
            &mut state,
            &store,
            &texts,
        );
        columns += same_row_pairs(&field_rects(&lines));
    }
    assert!(
        columns >= 8,
        "the wide card lost its field columns: only {columns} pairs share a row"
    );
}
