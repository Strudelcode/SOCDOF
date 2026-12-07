//! Structure of the settings screen against the reference module.
//!
//! The reference (`SettingsModule.tsx`) groups its sections in six navigation groups, shows the
//! overview above every caption, carries a breadcrumb with a section search in its toolbar and has
//! no position badge. Every entry of the navigation opens a working section; the reference areas
//! this host cannot offer (Google/iCal connections, the Windows desktop app) are not listed at all.
//! These tests pin that structure, the texts every entry resolves, the personalisation controls and
//! the reset section, and the fact that each section renders with its own description.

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
            let NavEntry::Tab(tab) = entry;
            assert!(
                seen.iter().all(|other| other != tab),
                "{tab:?} is listed twice"
            );
            seen.push(*tab);
        }
    }
    assert_eq!(seen, sections);
}

#[test]
fn every_navigation_entry_opens_a_section_and_none_is_a_placeholder() {
    let texts = texts();
    let mut entries = 0;
    for (_, group) in settings::settings_nav() {
        for entry in group {
            let NavEntry::Tab(tab) = entry;
            entries += 1;
            assert!(
                !texts.get(tab.label_key()).is_empty(),
                "{tab:?} has no label"
            );
            assert!(
                !texts.get(tab.desc_key()).is_empty(),
                "{tab:?} has no description"
            );
        }
    }
    assert_eq!(entries, SettingsTab::ALL.len());
    // The reference reset section is part of the navigation and really resets.
    assert!(settings::settings_sections().contains(&SettingsTab::Reset));
}

#[test]
fn the_overview_lists_every_section_and_the_navigation_prints_all_groups() {
    let texts = texts();
    let (store, mut state) = seeded_store(&texts);
    state.set_tab(SettingsTab::Home);
    let frame = painted(&render(Appearance::Light, &mut state, &store, &texts));

    // The overview group has no caption in the sidebar; its hero prints the reference eyebrow
    // instead, which must not be confused with a group heading.
    for (caption, _) in settings::settings_nav() {
        if caption == "settings_group_overview" {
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
    assert!(
        frame.contains(texts.get("settings_tab_reset")),
        "the reset section is missing from the sidebar"
    );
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
        SettingsTab::Home => ("settings_home_workspace", "settings_home_workspace_desc"),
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
        SettingsTab::Reset => ("settings_reset_card_title", "settings_reset_card_desc"),
    }
}

/// First field labels of every section in the order the reference module prints them. Each entry
/// names the catalogue key, or the literal text where the reference uses a fixed caption.
fn field_order(tab: SettingsTab) -> Vec<&'static str> {
    match tab {
        SettingsTab::Home => vec![
            "settings_home_eyebrow",
            "settings_home_workspace",
            "settings_home_workspace_desc",
            "settings_home_offline",
            "settings_home_din",
            "settings_home_edit_profile",
            "settings_home_shortcuts",
            "settings_home_shortcuts_desc",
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
        SettingsTab::Reset => vec!["settings_reset_scope", "settings_reset_action"],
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
            // The removed page heading painted the section description; no section may print its
            // navigation tooltip a second time.
            let tooltip = texts.get(tab.desc_key());
            assert_eq!(
                frame.matches(&flat(tooltip)).count(),
                0,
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

#[test]
fn stored_policies_are_loaded_and_painted_after_a_reload() {
    use socdof_core::settings_service::{self, UpdateChannel};

    let texts = texts();
    let (store, _state) = seeded_store(&texts);
    // Write through the same core services the screen saves with, then build the screen the host
    // builds after a reload: nothing of the drafts may survive in memory.
    let mut updates = settings_service::update_settings(&store).expect("update policy");
    updates.channel = UpdateChannel::Beta;
    updates.automatic_download = true;
    settings_service::save_update_settings(&store, &updates).expect("save update policy");
    let mut portable = settings_service::portable_settings(&store).expect("portable policy");
    portable.enabled = true;
    portable.data_folder = r"D:\SOCDOF-Daten".to_string();
    settings_service::save_portable_settings(&store, &portable).expect("save portable policy");
    store
        .put_setting(
            "native_display_settings_v1",
            &serde_json::json!({
                "scale_percent": "125",
                "night_light_enabled": true,
                "night_light_temperature": "4200",
            }),
        )
        .expect("display settings");

    let mut reloaded = SettingsState::new();
    reloaded.refresh(&store).expect("refresh");

    // The display effects are read without opening their tab, so a reload applies them.
    assert_eq!(reloaded.ui_scale_factor(), 1.25);
    assert!(reloaded.night_light_overlay().is_some());
    let scale = reloaded.ui_scale_factor();
    assert!((scale - 1.25).abs() < 0.001);

    reloaded.set_tab(SettingsTab::Updates);
    let painted_updates = painted(&render(Appearance::Light, &mut reloaded, &store, &texts));
    assert!(
        painted_updates.contains(texts.get("settings_channel_beta")),
        "the saved beta channel is not painted"
    );

    reloaded.set_tab(SettingsTab::Portable);
    let painted_portable = painted(&render(Appearance::Light, &mut reloaded, &store, &texts));
    assert!(
        painted_portable.contains(r"D:\\SOCDOF-Daten"),
        "the saved portable folder is not painted"
    );
    assert!(
        painted_portable.contains(texts.get("settings_folder_portable_badge")),
        "the saved portable folder lost its badge"
    );

    reloaded.set_tab(SettingsTab::Display);
    let painted_display = painted(&render(Appearance::Light, &mut reloaded, &store, &texts));
    assert!(
        painted_display.contains("125"),
        "the saved display scale is not painted"
    );
}

#[test]
fn the_appearance_section_paints_the_personalisation_controls_of_the_reference() {
    use socdof_ui::settings::MAX_FONT_SCALE;

    let texts = texts();
    let (store, mut state) = seeded_store(&texts);
    state.set_tab(SettingsTab::Appearance);
    let frame = painted(&render_at(
        1100.0,
        2600.0,
        Appearance::Light,
        &mut state,
        &store,
        &texts,
    ));

    // `Personalisierung & Farben` keeps the reference order: wallpaper blur, start menu blur,
    // taskbar finish and font scale, each with its own help line.
    let labels = [
        "settings_personalization_effects",
        "settings_wallpaper_blur",
        "settings_wallpaper_blur_desc",
        "settings_start_menu_blur",
        "settings_start_menu_blur_desc",
        "settings_taskbar_tint",
        "settings_font_scale",
        "settings_font_scale_desc",
        "settings_tint_default",
        "settings_tint_accent",
        "settings_tint_glass",
        "settings_tint_dark",
    ];
    for key in labels {
        assert!(
            frame.contains(texts.get(key)),
            "the personalisation control {key} is not painted"
        );
    }
    // Defaults of the reference: no blur, the neutral bar and 100 % font, with the wallpaper
    // presets of the reference module available next to the slider.
    for preset in ["0 px", "6 px", "14 px", "24 px"] {
        assert!(
            frame.contains(preset),
            "the wallpaper preset {preset} is not painted"
        );
    }
    assert_eq!(MAX_FONT_SCALE, 130);
    assert!(
        frame.contains("100 %"),
        "the default font scale is not shown"
    );
}

#[test]
fn the_reset_section_asks_before_it_writes_the_defaults() {
    let texts = texts();
    let (store, mut state) = seeded_store(&texts);
    state.set_tab(SettingsTab::Reset);
    let idle = painted(&render_at(
        1100.0,
        2400.0,
        Appearance::Light,
        &mut state,
        &store,
        &texts,
    ));
    assert!(
        idle.contains(texts.get("settings_reset_scope")),
        "the reset section does not warn about its scope"
    );
    assert!(
        idle.contains(texts.get("settings_reset_portable_note")),
        "the reset section does not say that the data folder survives"
    );
    assert!(
        idle.contains(texts.get("settings_reset_action")),
        "the reset action is missing"
    );
    assert!(
        !idle.contains(texts.get("settings_reset_confirm_action")),
        "the reset can be triggered without the confirmation step"
    );
    assert!(
        !idle.contains(texts.get("settings_reset_confirm")),
        "the confirmation is shown before the action is requested"
    );

    state.dispatch(
        socdof_ui::settings::SettingsIntent::RequestFactoryReset,
        &store,
    );
    let asking = painted(&render_at(
        1100.0,
        2400.0,
        Appearance::Light,
        &mut state,
        &store,
        &texts,
    ));
    assert!(
        asking.contains(texts.get("settings_reset_confirm")),
        "the confirmation does not warn before it writes"
    );
    assert!(
        asking.contains(texts.get("settings_reset_confirm_action")),
        "the confirmation does not offer the irreversible action"
    );

    // The confirmed reset really writes the defaults back into the database, from a previously
    // scaled and blurred state.
    store
        .put_setting(
            "native_display_settings_v1",
            &serde_json::json!({ "scale_percent": "125" }),
        )
        .expect("display settings");
    store
        .put_setting(
            "native_personalization_settings_v1",
            &serde_json::json!({
                "wallpaper_blur": 24,
                "start_menu_blur": 12,
                "taskbar_tint": "dark",
                "font_scale": 130,
            }),
        )
        .expect("personalization");
    // `refresh` loads once per state, so the scaled values are read by a fresh state.
    let mut loaded = SettingsState::new();
    loaded.refresh(&store).expect("refresh");
    assert!(loaded.combined_scale() > 1.5);
    // Only the display scale owns the canvas zoom, the font scale stays a text scale.
    assert!((loaded.ui_scale_factor() - 1.25).abs() < 0.001);
    assert!((loaded.font_scale_factor() - 1.3).abs() < 0.001);
    loaded.dispatch(
        socdof_ui::settings::SettingsIntent::ConfirmFactoryReset,
        &store,
    );
    let mut reloaded = SettingsState::new();
    reloaded.refresh(&store).expect("refresh");
    assert!((reloaded.combined_scale() - 1.0).abs() < 0.001);
    assert_eq!(reloaded.wallpaper_blur(), 0);
}
