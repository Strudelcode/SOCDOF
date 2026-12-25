//! First-run wizard and sign-in screens.
//!
//! The layout follows the TypeScript edition screen by screen: the compact language card, the
//! five wizard steps inside the large card (welcome, account, appearance, apps, finish) and the
//! clock/avatar sign-in screen. State and core calls stay in [`crate::auth`]; this module paints and
//! reports what the user asked for.

use egui::{Align, FontFamily, FontId, Layout, Pos2, Rect, RichText, Sense, Ui, Vec2};
use socdof_core::domain::settings::{Language, ThemeMode};
use socdof_core::domain::user::User;
use socdof_core::store::Store;
use uuid::Uuid;

use crate::auth::{
    language_label, messages, AuthState, RecoveryChoice, SetupAccountType, SetupTemplate,
    SETUP_STEPS,
};
use crate::auth_kit as kit;
use crate::focus::FocusState;
use crate::i18n::UiTexts;
use crate::icons::Icon;
use crate::theme::Theme;
use crate::tokens::with_alpha;

/// Built-in languages of the first-run screen: language, three letter badge, subtitle key.
/// Space between the band's border and its message.
const ERROR_BAND_PADDING: f32 = 8.0;
/// Clear space between the scrolled body and the band: a row that is cut off at the body edge keeps
/// this distance, so no line ever sits on the band's border.
const ERROR_BAND_GAP: f32 = 16.0;

/// Catalogue ids of the eight recovery questions offered by the wizard, in the order of the
/// TypeScript `RECOVERY_QUESTIONS` list.
pub const RECOVERY_QUESTION_IDS: [&str; 8] = [
    "setup_recovery_q1",
    "setup_recovery_q2",
    "setup_recovery_q3",
    "setup_recovery_q4",
    "setup_recovery_q5",
    "setup_recovery_q6",
    "setup_recovery_q7",
    "setup_recovery_q8",
];

/// Modules the TypeScript setup hides for a personal account.
pub const BUSINESS_ONLY_MODULES: [&str; 5] =
    ["invoices", "accounting", "purchases", "pos", "support"];

/// Curated app list of the setup apps step, in the order of the reference
/// (`SETUP_MODULE_OPTIONS`).
///
/// Every entry maps to the app slug Rust actually ships: `calculator` and `widgets` are desktop
/// apps, `therapy` is the practice module and `reports` is the tile the reference labels
/// "Reports". The reference's `stock` entry has no Rust counterpart (stock lives inside Products).
const SETUP_MODULE_TILES: [(&str, &str, &str); 13] = [
    (
        "invoices",
        "settings_module_invoices",
        "setup_module_desc_invoices",
    ),
    (
        "accounting",
        "settings_module_accounting",
        "setup_module_desc_accounting",
    ),
    (
        "contacts",
        "settings_module_contacts",
        "setup_module_desc_contacts",
    ),
    (
        "products",
        "settings_module_products",
        "setup_module_desc_products",
    ),
    (
        "purchases",
        "settings_module_purchases",
        "setup_module_desc_purchases",
    ),
    (
        "calendar",
        "settings_module_calendar",
        "setup_module_desc_calendar",
    ),
    (
        "calculator",
        "app_calculator",
        "setup_module_desc_calculator",
    ),
    (
        "therapy",
        "setup_module_practice",
        "setup_module_desc_therapy",
    ),
    (
        "support",
        "settings_module_support",
        "setup_module_desc_support",
    ),
    ("pos", "settings_module_pos", "setup_module_desc_pos"),
    ("widgets", "app_widgets", "setup_module_desc_widgets"),
    (
        "reports",
        "settings_module_reports",
        "setup_module_desc_reports",
    ),
    ("stock", "setup_module_stock", "setup_module_desc_stock"),
];

const LANGUAGES: [(Language, &str, &str); 4] = [
    (Language::De, "DE", "setup_lang_de_subtitle"),
    (Language::En, "US", "setup_lang_en_subtitle"),
    (Language::Fr, "FR", "setup_lang_fr_subtitle"),
    (Language::Es, "ES", "setup_lang_es_subtitle"),
];

/// The four app templates of the wizard: template, icon, title key, description key, tint.
const TEMPLATES: [(SetupTemplate, Icon, &str, &str, u32); 4] = [
    (
        SetupTemplate::Personal,
        Icon::User,
        "setup_account_type_personal",
        "setup_template_personal_desc",
        0x6366f1,
    ),
    (
        SetupTemplate::Business,
        Icon::Building,
        "setup_account_type_business",
        "setup_template_business_desc",
        0x7c3aed,
    ),
    (
        SetupTemplate::Practice,
        Icon::Shield,
        "setup_template_practice",
        "setup_template_practice_desc",
        0xe11d48,
    ),
    (
        SetupTemplate::Retail,
        Icon::Bag,
        "setup_template_retail",
        "setup_template_retail_desc",
        0xf59e0b,
    ),
];

/// Module a curated tile of the apps step switches.
///
/// The reference lists "Inventory" next to "Products"; the Rust edition keeps stock movements
/// inside the products module, so that tile selects the products module instead of a module of its
/// own and the desktop never receives an app slug it cannot open.
fn tile_module(slug: &str) -> &str {
    if slug == "stock" {
        "products"
    } else {
        slug
    }
}

/// Whether the setup shows a module for the chosen account type.
///
/// The TypeScript wizard hides invoices, accounting, purchases, POS and support services while the
/// account is personal (`SETUP_BUSINESS_ONLY_MODULES`).
pub fn module_visible_for(account_type: SetupAccountType, slug: &str) -> bool {
    account_type == SetupAccountType::Business || !BUSINESS_ONLY_MODULES.contains(&slug)
}

/// Desktop apps of a template for the chosen account type.
pub fn template_apps_for(
    template: SetupTemplate,
    account_type: SetupAccountType,
) -> Vec<&'static str> {
    template_apps(template)
        .into_iter()
        .filter(|slug| module_visible_for(account_type, slug))
        .collect()
}

/// Catalogue label of a stored recovery question, localized at paint time.
///
/// Custom questions are stored as their free text and come back unchanged.
pub fn recovery_question_label(texts: &UiTexts, question: &str) -> String {
    if RECOVERY_QUESTION_IDS.contains(&question) {
        texts.get(question).to_owned()
    } else {
        question.to_owned()
    }
}

/// Catalogue key of the wizard step chip, `None` for the language card.
fn wizard_step_key(step: usize) -> Option<&'static str> {
    match step {
        1 => Some("setup_step_welcome"),
        2 => Some("setup_step_account"),
        3 => Some("setup_step_appearance"),
        4 => Some("setup_step_apps"),
        _ => None,
    }
}

/// Next step, skipping the appearance and apps steps when the user turned setup off.
pub fn next_step(state: &AuthState) -> usize {
    match state.setup_step {
        2..=4 if state.setup_skip_extras => SETUP_STEPS - 1,
        step => (step + 1).min(SETUP_STEPS - 1),
    }
}

/// Previous step, skipping the appearance and apps steps when setup is turned off.
pub fn previous_step(state: &AuthState) -> usize {
    match state.setup_step {
        5 if state.setup_skip_extras => 2,
        step => step.saturating_sub(1),
    }
}

/// Desktop apps of a template, in reading order.
pub fn template_apps(template: SetupTemplate) -> Vec<&'static str> {
    match template {
        SetupTemplate::Personal => vec![
            "dashboard",
            "contacts",
            "calendar",
            "documentation",
            "settings",
        ],
        SetupTemplate::Business => vec![
            "dashboard",
            "invoices",
            "accounting",
            "contacts",
            "products",
            "purchases",
            "calendar",
            "reports",
            "settings",
        ],
        SetupTemplate::Practice => vec![
            "dashboard",
            "therapy",
            "contacts",
            "calendar",
            "invoices",
            "accounting",
            "settings",
        ],
        SetupTemplate::Retail => vec![
            "dashboard",
            "pos",
            "products",
            "purchases",
            "accounting",
            "contacts",
            "invoices",
            "settings",
        ],
        SetupTemplate::All => Vec::new(),
    }
}

fn tint(value: u32) -> egui::Color32 {
    egui::Color32::from_rgb(
        (value >> 16) as u8,
        ((value >> 8) & 0xff) as u8,
        (value & 0xff) as u8,
    )
}

/// Shortens a lock screen caption until it fits `max_width`, appending an ellipsis.
fn lock_caption(
    painter: &egui::Painter,
    text: &str,
    size: f32,
    color: egui::Color32,
    max_width: f32,
) -> std::sync::Arc<egui::Galley> {
    let font = FontId::proportional(size);
    let mut label = text.to_owned();
    let mut galley = painter.layout_no_wrap(label.clone(), font.clone(), color);
    while galley.size().x > max_width && !label.is_empty() {
        label.pop();
        galley = painter.layout_no_wrap(format!("{label}…"), font.clone(), color);
    }
    galley
}

/// Draws the lock screen password pill and its submit square at the measured reference geometry.
///
/// The reference pill is 368 x 50 points with a 16 point radius, a 14 point placeholder and a
/// 36 x 36 submit square of 12 point radius inset six points from the right edge.
fn lock_password_field(
    ui: &mut Ui,
    theme: &Theme,
    texts: &UiTexts,
    state: &mut AuthState,
    rect: Rect,
    remaining: i64,
    sign_in: &mut bool,
) {
    let painter = ui.painter().clone();
    painter.rect(
        rect,
        egui::Rounding::same(16.0),
        egui::Color32::from_black_alpha(115),
        egui::Stroke::new(1.0_f32, egui::Color32::from_white_alpha(51)),
    );
    let arrow = Rect::from_center_size(
        Pos2::new(rect.right() - 24.0, rect.center().y),
        Vec2::splat(36.0),
    );
    let edit_rect = Rect::from_min_max(
        Pos2::new(rect.left() + 16.0, rect.top() + 13.0),
        Pos2::new(arrow.left() - 12.0, rect.bottom() - 13.0),
    );
    let id = egui::Id::new("socdof-lock-password");
    if ui.memory(|memory| memory.has_focus(id)) {
        painter.rect_stroke(
            rect.expand(1.0),
            egui::Rounding::same(17.0),
            egui::Stroke::new(2.0_f32, egui::Color32::from_white_alpha(102)),
        );
    }
    // `Ui::put` scopes the editor to the measured rectangle; a plain child UI would let egui
    // treat the field as clipped and drop the typed characters.
    let response = ui.put(
        edit_rect,
        egui::TextEdit::singleline(&mut state.password)
            .id(id)
            .password(true)
            .hint_text(
                RichText::new(texts.get("auth_password"))
                    .size(14.0)
                    .color(with_alpha(theme.palette.text, 130)),
            )
            .frame(false)
            .desired_width(f32::INFINITY)
            .font(FontId::proportional(14.0))
            .text_color(theme.palette.text),
    );
    // The reference focuses the field as soon as the screen appears.
    if state.password.is_empty()
        && !response.has_focus()
        && ui.memory(|memory| memory.focused().is_none())
    {
        ui.memory_mut(|memory| memory.request_focus(id));
    }
    let submit = ui.interact(arrow, ui.id().with("socdof-lock-submit"), Sense::click());
    let enabled = remaining == 0;
    if submit.hovered() && enabled {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    painter.rect(
        arrow,
        egui::Rounding::same(12.0),
        egui::Color32::from_white_alpha(if !enabled {
            20
        } else if submit.hovered() {
            72
        } else {
            51
        }),
        egui::Stroke::NONE,
    );
    Icon::ChevronRight.draw(
        &painter,
        Rect::from_center_size(arrow.center(), Vec2::splat(16.0)),
        egui::Color32::from_white_alpha(if enabled { 255 } else { 90 }),
        1.8,
    );
    if submit.clicked() && enabled {
        *sign_in = true;
    }
    if enabled && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
        *sign_in = true;
    }
}

/// Draws the sign-in screen and reports the chosen action through the state.
#[allow(clippy::too_many_arguments)]
pub fn login(
    ui: &mut Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut AuthState,
    store: &Store,
    now: i64,
    submit: bool,
) {
    let users = store.list_users().unwrap_or_default();
    let active: Vec<User> = users.into_iter().filter(|user| user.active).collect();
    // The legacy form preselects the first account unless the user opened the "other user" mode.
    if state.username.is_empty() && !state.other_user {
        if let Some(first) = active.first() {
            state.username = first.username.clone();
        }
    }
    let selected = if state.other_user {
        None
    } else {
        active
            .iter()
            .find(|user| user.username == state.username)
            .cloned()
    };
    let mut sign_in = false;
    let mut recover = false;
    let mut switch_to: Option<String> = None;
    let mut clear_user = false;
    let security = socdof_core::auth_security::load(store).unwrap_or_default();
    // The reference lock screen never advertises auto-login; the setting only affects the boot.
    let _ = &security;
    let account_avatars: Vec<(Uuid, Option<crate::wallpaper::CustomWallpaper>)> = active
        .iter()
        .map(|user| (user.id, state.avatar_for(store, user.id)))
        .collect();
    let selected_avatar = selected.as_ref().and_then(|user| {
        account_avatars
            .iter()
            .find(|(id, _)| *id == user.id)
            .and_then(|(_, avatar)| avatar.clone())
    });
    let continue_label = selected
        .as_ref()
        .filter(|user| user.passwordless)
        .map(|user| {
            texts
                .get("auth_continue_as")
                .replace("{name}", &user.display_name)
        });
    // The legacy form disables the field and shows a per-second countdown while the store lockout
    // is running.
    let remaining = state.lockout_seconds(now);

    // Geometry measured on the reference lock screen at 896 x 961 (CSS points): clock line 60,
    // date 132, avatar 349, display name 463, password pill 515.5 x 368 x 50, recovery link 613.5
    // and the account strip 845 high, 32 above the bottom edge. Anchoring every block to the
    // screen keeps the centres and gaps identical instead of letting flow spacing drift.
    let screen = ui.ctx().screen_rect();
    let scale = (screen.height() / 961.0).clamp(0.7, 1.0);
    let mid = screen.center().x;
    let slot = |top: f32, width: f32, height: f32| {
        egui::Rect::from_min_size(
            Pos2::new(mid - width * scale * 0.5, screen.top() + top * scale),
            Vec2::new(width * scale, height * scale),
        )
    };
    ui.allocate_ui_at_rect(slot(60.0, 520.0, 72.0), |ui| {
        ui.with_layout(Layout::top_down(Align::Center), |ui| {
            ui.label(
                RichText::new(state.clock.sign_in_time(now))
                    .size(60.0 * scale)
                    .family(crate::theme::light())
                    .color(theme.palette.text),
            );
        });
    });
    ui.allocate_ui_at_rect(slot(130.0, 520.0, 24.0), |ui| {
        ui.with_layout(Layout::top_down(Align::Center), |ui| {
            ui.label(
                RichText::new(state.clock.sign_in_date(now))
                    .size(16.0 * scale)
                    .family(crate::theme::semibold())
                    .color(crate::tokens::with_alpha(theme.palette.text, 217)),
            );
        });
    });
    let (name, initials) = match &selected {
        Some(user) => (user.display_name.clone(), kit::initials(&user.display_name)),
        None => (texts.get("auth_other_user").to_string(), String::new()),
    };
    ui.allocate_ui_at_rect(slot(349.0, 96.0, 92.0), |ui| {
        ui.with_layout(Layout::top_down(Align::Center), |ui| {
            kit::avatar(
                ui,
                theme,
                selected_avatar.as_ref().or(state.avatar.as_ref()),
                &initials,
                92.0 * scale,
            );
        });
    });
    ui.allocate_ui_at_rect(slot(461.0, 520.0, 34.0), |ui| {
        ui.with_layout(Layout::top_down(Align::Center), |ui| {
            ui.label(
                RichText::new(&name)
                    .size(24.0 * scale)
                    .family(crate::theme::semibold())
                    .color(theme.palette.text),
            );
            if selected.is_none() {
                ui.label(
                    RichText::new(texts.get("auth_other_user_desc"))
                        .size(12.0)
                        .color(with_alpha(theme.palette.text, 166)),
                );
            }
        });
    });
    if state.other_user {
        ui.allocate_ui_at_rect(slot(404.0, 260.0, 34.0), |ui| {
            ui.add(
                egui::TextEdit::singleline(&mut state.username)
                    .id(egui::Id::new("socdof-lock-username"))
                    .hint_text(texts.get("auth_username"))
                    .desired_width(f32::INFINITY),
            );
        });
    }
    if let Some(label) = continue_label.as_deref() {
        // A passwordless account has no password field; the reference shows one button instead.
        ui.allocate_ui_at_rect(slot(515.0, 368.0, 50.0), |ui| {
            ui.with_layout(Layout::top_down(Align::Center), |ui| {
                if kit::primary_button(ui, theme, focus, label) {
                    sign_in = true;
                }
            });
        });
    } else {
        lock_password_field(
            ui,
            theme,
            texts,
            state,
            slot(515.0, 368.0, 50.0),
            remaining,
            &mut sign_in,
        );
    }
    // Fixed-height slot: the countdown or the wrong-password message appears where the reference
    // keeps its status line, without moving the recovery link.
    ui.allocate_ui_at_rect(slot(576.0, 368.0, 22.0), |ui| {
        ui.with_layout(Layout::top_down(Align::Center), |ui| {
            if remaining > 0 {
                ui.label(
                    RichText::new(format!("{} {}s", texts.get("auth_retry"), remaining))
                        .size(12.0)
                        .color(theme.palette.warning),
                );
            } else if let Some(key) = state.error {
                ui.label(
                    RichText::new(texts.get(key))
                        .size(14.0)
                        .color(theme.palette.danger),
                );
            }
        });
    });
    ui.allocate_ui_at_rect(slot(616.0, 520.0, 28.0), |ui| {
        ui.with_layout(Layout::top_down(Align::Center), |ui| {
            let link_color = if crate::auth_kit::dark(theme) {
                with_alpha(theme.palette.text, 191)
            } else {
                theme.accent_text()
            };
            if kit::link_colored(
                ui,
                theme,
                focus,
                texts.get("auth_forgot_password"),
                link_color,
            ) {
                recover = true;
            }
        });
    });

    // Account strip along the bottom edge: 84 point tiles, 32 above the bottom, 20 from the left
    // and a 10 point gap, exactly like the reference. Captions are truncated, never clipped.
    let strip_bottom = screen.bottom() - 32.0 * scale;
    let tile_height = 84.0 * scale;
    let mut strip_x = screen.left() + 20.0 * scale;
    for (index, user) in active.iter().enumerate() {
        let selected_tile = !state.other_user && selected.as_ref().map(|u| u.id) == Some(user.id);
        let tile_width = 104.0 * scale;
        let rect = egui::Rect::from_min_size(
            Pos2::new(strip_x, strip_bottom - tile_height),
            Vec2::new(tile_width, tile_height),
        );
        let response = ui.interact(
            rect,
            ui.id().with(("socdof-login-account", user.id, index)),
            Sense::click(),
        );
        if selected_tile || response.hovered() {
            ui.painter().rect(
                rect,
                egui::Rounding::same(16.0 * scale),
                if selected_tile {
                    egui::Color32::from_white_alpha(64)
                } else {
                    crate::tokens::with_alpha(theme.palette.text_muted, 10)
                },
                egui::Stroke::new(
                    1.0_f32,
                    if selected_tile {
                        egui::Color32::from_white_alpha(51)
                    } else {
                        kit::hairline_color(theme)
                    },
                ),
            );
        }
        if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let avatar_rect = egui::Rect::from_min_size(
            Pos2::new(rect.center().x - 22.0 * scale, rect.top() + 8.0 * scale),
            Vec2::splat(44.0 * scale),
        );
        let avatar = account_avatars
            .iter()
            .find(|(id, _)| *id == user.id)
            .and_then(|(_, avatar)| avatar.as_ref());
        kit::draw_avatar(
            ui,
            theme,
            avatar_rect,
            avatar,
            &kit::initials(&user.display_name),
        );
        let caption = lock_caption(
            ui.painter(),
            &user.display_name,
            12.0 * scale,
            theme.palette.text,
            tile_width - 8.0 * scale,
        );
        ui.painter().galley(
            Pos2::new(
                rect.center().x - caption.size().x * 0.5,
                rect.bottom() - 25.0 * scale,
            ),
            caption,
            theme.palette.text,
        );
        if response.clicked() {
            switch_to = Some(user.username.clone());
        }
        strip_x += tile_width + 10.0 * scale;
    }
    {
        let rect = egui::Rect::from_min_size(
            Pos2::new(strip_x, strip_bottom - tile_height),
            Vec2::new(126.0 * scale, tile_height),
        );
        let response = ui.interact(
            rect,
            ui.id().with("socdof-login-other-user"),
            Sense::click(),
        );
        if response.hovered() {
            ui.painter().rect(
                rect,
                egui::Rounding::same(16.0 * scale),
                crate::tokens::with_alpha(theme.palette.text_muted, 10),
                egui::Stroke::new(1.0_f32, kit::hairline_color(theme)),
            );
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let tile = egui::Rect::from_min_size(
            Pos2::new(rect.center().x - 22.0 * scale, rect.top() + 8.0 * scale),
            Vec2::splat(44.0 * scale),
        );
        ui.painter().circle(
            tile.center(),
            22.0 * scale,
            egui::Color32::TRANSPARENT,
            egui::Stroke::new(1.4_f32, kit::hairline_color(theme)),
        );
        Icon::User.draw(
            ui.painter(),
            egui::Rect::from_center_size(tile.center(), Vec2::splat(20.0 * scale)),
            theme.palette.text_muted,
            1.5,
        );
        let caption = lock_caption(
            ui.painter(),
            texts.get("auth_other_user"),
            12.0 * scale,
            theme.palette.text_muted,
            rect.width() - 8.0 * scale,
        );
        ui.painter().galley(
            Pos2::new(
                rect.center().x - caption.size().x * 0.5,
                rect.bottom() - 25.0 * scale,
            ),
            caption,
            theme.palette.text_muted,
        );
        if response.clicked() {
            clear_user = true;
        }
    }

    window_controls(ui, theme, texts, focus, state, screen, now);
    if let Some(username) = switch_to {
        state.other_user = false;
        state.begin_switch(&username);
    }
    if clear_user {
        state.other_user = true;
        state.username.clear();
        state.password.clear();
        state.error = None;
    }
    if sign_in || submit {
        match selected.as_ref().filter(|user| user.passwordless) {
            Some(user) => {
                let _ = state.quick_switch_to(store, user.id, now);
            }
            None => state.begin_sign_in(now),
        }
    }
    if recover {
        state.begin_recovery(store);
    }
    quit_gate_modal(ui.ctx(), theme, texts, focus, &mut state.quit_gate);
}

/// Asks before the close button of the sign-in or the lock screen ends the application.
pub(crate) fn quit_gate_modal(
    ctx: &egui::Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    gate: &mut crate::auth::QuitGate,
) {
    if !gate.open() {
        return;
    }
    // The cooldown hint is the reference's `desktop.close_cooldown_prompt`: it explains why the X did
    // not close anything and offers the confirmation anyway, like the legacy prompt.
    let prompt = gate.prompt;
    let title = if prompt {
        texts.get("desktop_close_cooldown_prompt")
    } else {
        texts.get("desktop_quit_confirm_title")
    };
    let area_id = if prompt {
        "socdof-cooldown-prompt"
    } else {
        "socdof-quit-confirm"
    };
    let screen = ctx.screen_rect();
    let mut close_app = false;
    let mut open_confirm = false;
    let mut dismiss = false;
    // Enter confirms the dialog, so the keyboard alone can finish the shutdown.
    let enter = ctx.input(|input| input.key_pressed(egui::Key::Enter));
    egui::Area::new(egui::Id::new(area_id))
        .fixed_pos(screen.min)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            ui.allocate_ui_with_layout(
                Vec2::new(screen.width(), 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.painter().rect_filled(
                        screen,
                        egui::Rounding::ZERO,
                        egui::Color32::from_black_alpha(140),
                    );
                    ui.vertical_centered(|ui| {
                        ui.add_space((screen.height() * 0.36).max(40.0));
                        kit::card(ui, theme, 340.0, 18.0, |ui| {
                            ui.label(
                                RichText::new(title)
                                    .size(14.0)
                                    .family(crate::theme::semibold())
                                    .color(theme.palette.text),
                            );
                            ui.add_space(12.0);
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if kit::small_button(
                                    ui,
                                    theme,
                                    focus,
                                    Icon::Close,
                                    texts.get("desktop_quit_confirm_yes"),
                                ) {
                                    if prompt {
                                        open_confirm = true;
                                    } else {
                                        close_app = true;
                                    }
                                }
                                if kit::link(ui, theme, focus, texts.get("desktop_quit_confirm_no"))
                                {
                                    dismiss = true;
                                }
                            });
                        });
                    });
                },
            );
        });
    if enter {
        if prompt {
            open_confirm = true;
        } else {
            close_app = true;
        }
    }
    if dismiss {
        gate.prompt = false;
        gate.confirm = false;
    }
    if open_confirm {
        gate.prompt = false;
        gate.confirm = true;
    }
    if close_app {
        gate.confirm = false;
        // The browser has no native window; the host paints its shutdown screen from this flag.
        crate::CLOSE_REQUESTED.store(true, std::sync::atomic::Ordering::Relaxed);
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

/// Window controls and the language selector in the top right corner.
///
/// The sign-in screen and the lock screen share the bar: both are full-screen gates where the only
/// way out is minimising, going fullscreen or closing the application. The legacy screens keep the
/// same three buttons in the same corner, and the lock screen without them left a locked workstation
/// that could not be quit at all.
pub(crate) fn window_controls(
    ui: &mut Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut AuthState,
    screen: Rect,
    now: i64,
) {
    // The language chip grows with its translation and the combo box paints wider than it reserves,
    // so it owns a fixed slot at the right edge and the controls start left of that slot. Sharing
    // one row let the chip slide over the close button of the lock screen.
    const CHIP_SLOT: f32 = 150.0;
    const MARGIN: f32 = 24.0;
    const GAP: f32 = 8.0;
    const CONTROLS_WIDTH: f32 = 3.0 * crate::tokens::CONTROL_HEIGHT + 2.0 * GAP;
    egui::Area::new(egui::Id::new("socdof-login-controls"))
        .fixed_pos(Pos2::new(
            screen.right() - MARGIN - CHIP_SLOT - GAP - CONTROLS_WIDTH,
            screen.top() + 16.0,
        ))
        .order(egui::Order::Foreground)
        .show(ui.ctx(), |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = GAP;
                if crate::components::icon_button(
                    ui,
                    theme,
                    focus,
                    Icon::Minimize,
                    texts.get("desktop_minimize_app"),
                )
                .activated
                {
                    ui.ctx()
                        .send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                }
                if crate::components::icon_button(
                    ui,
                    theme,
                    focus,
                    Icon::Maximize,
                    texts.get("desktop_enter_fullscreen"),
                )
                .activated
                {
                    crate::desktop::toggle_fullscreen(ui.ctx());
                }
                // The close button asks before it ends the application.
                let close = crate::components::icon_button(
                    ui,
                    theme,
                    focus,
                    Icon::Close,
                    texts.get("desktop_close_app"),
                );
                crate::parity::record("auth-window", "close", close.response.rect);
                if close.activated {
                    state.quit_gate.request(now);
                }
            });
        });
    egui::Area::new(egui::Id::new("socdof-login-language"))
        .fixed_pos(Pos2::new(
            screen.right() - MARGIN - CHIP_SLOT,
            screen.top() + 16.0,
        ))
        .order(egui::Order::Foreground)
        .show(ui.ctx(), |ui| {
            ui.allocate_ui_with_layout(
                Vec2::new(CHIP_SLOT, crate::tokens::CONTROL_HEIGHT),
                Layout::right_to_left(Align::Center),
                |ui| language_selector(ui, theme, texts, state),
            );
        });
}

fn wizard_body(
    ui: &mut Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut AuthState,
    store: &Store,
    now: i64,
) {
    // egui would add its own gap on top of every explicit space below.
    ui.spacing_mut().item_spacing.y = 0.0;
    match state.setup_step {
        1 => kit::paragraph(
            ui,
            texts.get("setup_wizard_welcome_body"),
            14.0,
            22.75,
            theme.palette.text_muted,
        ),
        2 => account_step(ui, theme, texts, focus, state),
        3 => appearance_step(ui, theme, texts, focus, state),
        4 => apps_step(ui, theme, texts, focus, state, store),
        _ => {}
    }
    // The gap above the action row is part of the card chrome, not of the body, and the reference
    // puts the error box straight after the last field (`space-y-3.5`), so no extra space here.
    messages(ui, theme, texts, state, now, false);
}

/// Height the wizard body needs at `width` before any scrolling happens.
///
/// The probe paints into an offscreen child with an empty clip rectangle, so nothing of it reaches
/// the screen, and it runs on clones of the form and focus state, so no hover, click or keyboard
/// focus of the copy can change the real wizard.
#[allow(clippy::too_many_arguments)]
fn measure_wizard_body(
    ui: &mut Ui,
    theme: &Theme,
    texts: &UiTexts,
    state: &AuthState,
    store: &Store,
    now: i64,
    width: f32,
) -> f32 {
    let anchor = ui.max_rect();
    let rect = Rect::from_min_size(
        Pos2::new(anchor.left() - 10_000.0, anchor.top() - 10_000.0),
        Vec2::new(width, 10_000.0),
    );
    let mut probe = ui.child_ui(rect, Layout::top_down(Align::Min));
    let mut probe_state = state.clone();
    let mut probe_focus = FocusState::default();
    probe_focus.set_measuring(true);
    wizard_body(
        &mut probe,
        theme,
        texts,
        &mut probe_focus,
        &mut probe_state,
        store,
        now,
    );
    probe.min_rect().height()
}

/// Draws the first-run wizard and reports what the user asked for through the state.
#[allow(clippy::too_many_arguments)]
pub fn setup(
    ui: &mut Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut AuthState,
    store: &Store,
    now: i64,
    submit: bool,
) {
    if state.language_choice.is_none() {
        state.language_choice = Some(texts.language());
    }
    // The browser picker of the avatar upload hands the bytes over on the next frame.
    if let Some(picked) = crate::file_pick::take_picked_image() {
        match picked {
            Ok(bytes) => apply_avatar(state, &bytes),
            Err(()) => state.error = Some("setup_wallpaper_invalid"),
        }
    }
    if state.setup_step == 0 {
        language_step(ui, theme, texts, focus, state);
        return;
    }

    let mut next = false;
    let mut back = false;
    let mut create = false;
    // The legacy wizard card grows with its content and only caps at the viewport
    // (`max-w-lg p-7 max-h-[calc(100vh-3rem)] overflow-y-auto my-auto`). Its fixed height left a
    // large empty block on the short steps, so the body is measured first and the card is built at
    // its real height; only content taller than the viewport makes it scroll.
    let padding = kit::card_padding(ui);
    let page_width = kit::page_width(ui);
    let width = kit::WIZARD_CARD_WIDTH.min(page_width);
    let inner_width = (width - padding * 2.0).max(160.0);
    // The scrolling body keeps the width of the rail free: the rail is painted over the body, and
    // without the reservation it cut the right border off every field of the account step.
    const BODY_RAIL: f32 = 12.0;
    let body_width = (inner_width - BODY_RAIL).max(160.0);
    // `sm:max-h-[calc(100vh-3rem)]`: the reference leaves 48 px of page above and below.
    let max_height = (ui.ctx().screen_rect().height() - 48.0).max(320.0);
    // Everything around the scrolling body, measured from the reference at 1280x800: the chip row
    // with its 14 px padding and hairline (41), its 16 px margin, the 44 px shield, 12, the 32 px
    // title line, 4, the 16 px legend line, 16, the 14 px gap and the 48 px action row.
    const WIZARD_CHROME: f32 = 41.0 + 16.0 + 44.0 + 12.0 + 32.0 + 4.0 + 16.0 + 16.0 + 14.0 + 48.0;
    let body_height = measure_wizard_body(ui, theme, texts, state, store, now, body_width);
    let height = (padding * 2.0 + WIZARD_CHROME + body_height).min(max_height);
    let top = ((ui.available_height() - height) * 0.5).max(4.0);
    ui.add_space(top);
    kit::card_sized(ui, theme, width, padding, height, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        // The legacy wizard header carries the step chip on the left and the language selector
        // on the right (`auth.wizardStep.N` and the compact select).
        let header = ui.horizontal(|ui| {
            if let Some(step_key) = wizard_step_key(state.setup_step) {
                kit::chip(ui, theme, texts.get(step_key));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                language_selector(ui, theme, texts, state);
            });
        });
        // `pb-3.5 mb-4 border-b border-slate-100`: the hairline separates header and content.
        // The row itself is as tall as the combo box egui measures, so the padding absorbs the
        // difference and the hairline keeps the reference's 41 px from the card's inner top.
        let row_height = header.response.rect.height();
        ui.add_space((42.0 - row_height - 1.0).max(0.0));
        kit::divider(ui, theme);
        ui.add_space(16.0);
        kit::icon_tile(ui, Icon::Shield, 44.0, theme.accent.base);
        ui.add_space(12.0);
        kit::heading_sized(ui, theme, texts.get("setup_wizard_welcome_title"), 32.0);
        ui.add_space(4.0);
        // `flex items-center justify-between`: the step line takes the space that is left once
        // the required-fields notice on the right is reserved, so the two never overlap.
        // Only the account step marks mandatory fields with an asterisk, so only that step
        // carries the legend; the other steps have no required field to explain.
        // The reference marks the required fields on every wizard step, not only on the
        // account step that carries the asterisks.
        let notice = texts.get("setup_required_notice");
        // The step chip above names the current step; the line under the title keeps the
        // constant `auth.accountSetup · auth.stepAccount` pairing of the legacy wizard.
        let step = format!(
            "{} · {}",
            texts.get("setup_account_heading"),
            texts.get("setup_chip_account")
        );
        let notice_galley = ui.painter().layout_no_wrap(
            notice.to_owned(),
            egui::FontId::new(12.0, crate::theme::semibold()),
            theme.palette.danger,
        );
        // The setup card draws its text a little larger than the layout reports, so the notice gets
        // more room than its measured width; the painter below also clips the step line.
        let left_width = (ui.available_width() - notice_galley.size().x * 1.6 - 8.0).max(80.0);
        // The step line is shortened with an ellipsis instead of wrapping or overflowing: a wrapped
        // line needs a second row, and the unwrapped line ran under the required-fields notice.
        let step_font = egui::FontId::proportional(12.0);
        let mut step_galley =
            ui.painter()
                .layout_no_wrap(step.clone(), step_font.clone(), theme.palette.text_muted);
        if step_galley.size().x > left_width {
            let chars: Vec<char> = step.chars().collect();
            for keep in (1..chars.len()).rev() {
                let mut candidate: String = chars[..keep].iter().collect();
                candidate.push('\u{2026}');
                let galley = ui.painter().layout_no_wrap(
                    candidate,
                    step_font.clone(),
                    theme.palette.text_muted,
                );
                if galley.size().x <= left_width {
                    step_galley = galley;
                    break;
                }
            }
        }
        // `text-xs` line of the reference: 16 px, whatever the galley measures.
        let line_height = 16.0_f32
            .max(step_galley.size().y)
            .max(notice_galley.size().y);
        let (row, _) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), line_height),
            egui::Sense::hover(),
        );
        let painter = ui.painter();
        let step_clip = Rect::from_min_max(
            row.min,
            Pos2::new(
                (row.right() - notice_galley.size().x * 1.6 - 4.0).max(row.left() + 40.0),
                row.bottom(),
            ),
        );
        painter
            .with_clip_rect(step_clip)
            .galley(row.min, step_galley, theme.palette.text_muted);
        painter.galley(
            Pos2::new(
                row.right() - notice_galley.size().x,
                row.center().y - notice_galley.size().y / 2.0,
            ),
            notice_galley,
            theme.palette.danger,
        );
        ui.add_space(16.0);

        // Body and footer get disjoint rectangles instead of an arithmetic reservation: the
        // scroll area then cannot paint past the band the footer keeps, which is what made the
        // last row overlap the buttons and swallow their clicks.
        let full = ui.available_rect_before_wrap();
        // `py-3` on a 24 px line: the single action of the welcome step is 48 px high and 14 px
        // above it; the two-button rows of the later steps measure 50 px in the reference.
        let footer_height = if state.setup_step == 1 { 48.0 } else { 50.0 };
        let footer_top = (full.bottom() - footer_height).max(full.top());
        let mut body_bottom = (footer_top - 14.0).max(full.top());
        // A rejected "Continue" has to be readable without scrolling. The message owns a band
        // between the scrolling body and the footer instead of trailing the scrolled fields,
        // where a full form pushed it below the fold and the click looked like nothing.
        let mut error_band = None;
        if let Some(key) = state.error {
            let galley = ui.painter().layout(
                texts.get(key).to_owned(),
                egui::FontId::proportional(crate::tokens::FONT_SMALL),
                theme.palette.danger,
                (full.width() - 28.0).max(80.0),
            );
            let band = (galley.size().y + ERROR_BAND_PADDING * 2.0)
                .min((body_bottom - full.top()).max(0.0));
            let top = body_bottom - band;
            error_band = Some((
                Rect::from_min_max(
                    Pos2::new(full.left(), top),
                    Pos2::new(full.right(), body_bottom),
                ),
                galley,
            ));
            body_bottom = (top - ERROR_BAND_GAP).max(full.top());
        }
        let body_rect = Rect::from_min_max(full.min, Pos2::new(full.right(), body_bottom));
        let footer_rect = Rect::from_min_max(Pos2::new(full.left(), footer_top), full.max);
        if let Some((rect, galley)) = error_band {
            let painter = ui.painter();
            painter.rect(
                rect,
                egui::Rounding::same(10.0),
                with_alpha(theme.palette.danger, 12),
                egui::Stroke::new(1.0_f32, with_alpha(theme.palette.danger, 45)),
            );
            painter.galley(
                Pos2::new(
                    rect.left() + 14.0,
                    rect.top() + ERROR_BAND_PADDING.max((rect.height() - galley.size().y) * 0.5),
                ),
                galley,
                theme.palette.danger,
            );
        }
        ui.allocate_ui_at_rect(body_rect, |ui| {
            egui::ScrollArea::vertical()
                .max_height(body_rect.height())
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width(body_width);
                    wizard_body(ui, theme, texts, focus, state, store, now);
                });
        });

        ui.allocate_ui_at_rect(footer_rect, |ui| {
            if state.setup_step == 1 {
                if kit::primary_button_h(ui, theme, focus, texts.get("setup_next"), 48.0) {
                    next = true;
                }
            } else {
                // `flex items-center gap-2` with two `flex-1` buttons: both halves share the row,
                // so each one is drawn at its computed width instead of the full row width.
                let gap = 8.0;
                // `flex-1`: both halves share the visible row, so derive them from its width.
                let inner = footer_rect.width();
                let width = ((inner - gap) * 0.5).max(80.0);
                let last = state.setup_step + 1 == SETUP_STEPS;
                let label = if last {
                    texts.get("setup_create_account")
                } else {
                    texts.get("setup_next")
                };
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    if kit::secondary_button_sized_h(
                        ui,
                        theme,
                        focus,
                        texts.get("setup_step_back"),
                        width,
                        48.0,
                    ) {
                        back = true;
                    }
                    if kit::primary_button_sized_h(ui, theme, focus, label, width, 48.0) {
                        if last {
                            create = true;
                        } else {
                            next = true;
                        }
                    }
                });
            }
        });
    });

    if back && state.setup_step > 0 {
        state.setup_step = previous_step(state);
        state.error = None;
    }
    if next && state.setup_step + 1 < SETUP_STEPS {
        if state.setup_step == 2 {
            if let Some(problem) = validate_account(state) {
                state.error = Some(problem);
                return;
            }
        }
        state.setup_step = next_step(state);
        state.error = None;
    }
    if create || (submit && state.setup_step + 1 == SETUP_STEPS) {
        let _ = state.create_first_admin(store, now);
        if state.error.is_some() {
            state.setup_step = 2;
        } else {
            state.wizard_completed = true;
        }
    }
}

/// Checks the account step before the wizard moves on, mirroring the legacy validation order.
fn validate_account(state: &AuthState) -> Option<&'static str> {
    use socdof_core::security::MIN_PASSWORD_LENGTH;
    if state.display_name.trim().is_empty() {
        return Some("auth_error_display_name");
    }
    if state.username.trim().chars().count() < 3 {
        return Some("auth_error_username_short");
    }
    if state.password.chars().count() < MIN_PASSWORD_LENGTH {
        return Some("auth_error_password_short");
    }
    if state.password != state.password_confirm {
        return Some("auth_error_password_mismatch");
    }
    if state.account_type == SetupAccountType::Business
        && !state.setup_business_skipped
        && state.company_name.trim().is_empty()
    {
        return Some("setup_error_company_required");
    }
    None
}

/// Step 0: the compact language card of the very first start.
fn language_step(
    ui: &mut Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut AuthState,
) {
    let selected = state.language_choice.unwrap_or_else(|| texts.language());
    // The legacy card keeps a fixed `h-[610px]` so header and footer stay put while the language
    // list scrolls between them.
    let height = (ui.ctx().screen_rect().height() - 32.0).min(610.0);
    let top = ((ui.available_height() - height) * 0.5).max(4.0);
    ui.add_space(top);
    kit::card_sized(
        ui,
        theme,
        kit::LANGUAGE_CARD_WIDTH,
        kit::language_card_padding(ui),
        height,
        |ui| {
            // The legacy card stacks its blocks with explicit Tailwind margins; egui would add its
            // own row spacing on top of every `add_space`, which drifted the rows apart.
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.horizontal(|ui| {
                kit::icon_tile(ui, Icon::Languages, 48.0, theme.accent.base);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    kit::chip(ui, theme, texts.get("setup_chip_language"));
                });
            });
            ui.add_space(14.0);
            // `text-2xl font-bold tracking-tight`: the language card titles at 24 even on the
            // compact layout, unlike the wizard card, which uses `text-xl`.
            ui.label(
                RichText::new(texts.get("setup_language_title"))
                    .size(24.0)
                    .family(crate::theme::semibold())
                    .color(theme.palette.text),
            );
            ui.add_space(4.0);
            // `mt-1 leading-relaxed h-11`: the subtitle keeps a fixed 44 px block, so a one-line
            // and a two-line subtitle both leave the list at the same height.
            kit::muted_block(ui, theme, texts.get("setup_language_subtitle"), 44.0);
            // Disjoint bands taken from the card geometry, like the legacy flex column: the header
            // is one `shrink-0` block (48 + 14 + 30 + 4 + 44 + 14 = 155 px), the list fills the
            // middle and the button keeps its own strip, so a row can never reach the button.
            const LANGUAGE_HEADER: f32 = 155.0;
            let content = ui.max_rect();
            let list_top = content.top() + LANGUAGE_HEADER;
            let footer_top = (content.bottom() - 48.0).max(list_top);
            // `pr-1`: the scroll rail keeps 4 px off the rows, `mt-4` above the button.
            let list_rect = Rect::from_min_max(
                Pos2::new(content.left(), list_top),
                Pos2::new(
                    (content.right() - 4.0).max(content.left()),
                    (footer_top - 16.0).max(list_top),
                ),
            );
            let footer_rect =
                Rect::from_min_max(Pos2::new(content.left(), footer_top), content.max);
            ui.allocate_ui_at_rect(list_rect, |ui| {
                // The comment above describes a scrolling list; without the scroll area the rows
                // below the band were cut off in a short window and the wheel moved nothing.
                egui::ScrollArea::vertical()
                    .max_height(list_rect.height())
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for (language, badge, subtitle_key) in LANGUAGES {
                            if kit::language_row(
                                ui,
                                theme,
                                focus,
                                badge,
                                language_label(language),
                                texts.get(subtitle_key),
                                selected == language,
                                texts.get("setup_current_selection"),
                            ) {
                                state.language_choice = Some(language);
                            }
                            // `space-y-2.5` between rows only, never after the last one.
                            if language != LANGUAGES[LANGUAGES.len() - 1].0 {
                                ui.add_space(10.0);
                            }
                        }
                    });
            });
            ui.allocate_ui_at_rect(footer_rect, |ui| {
                if kit::primary_button_h(ui, theme, focus, texts.get("setup_next"), 48.0) {
                    state.setup_step = 1;
                }
            });
        },
    );
}

/// Step 2: account, profile picture, business header, password and recovery.
fn account_step(
    ui: &mut Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut AuthState,
) {
    // `space-y-3.5` of the reference is expressed with the explicit gaps below; egui's own vertical
    // item spacing would add roughly 8 points between every label, field and panel and made the
    // step about 70 points taller than the template.
    ui.spacing_mut().item_spacing.y = 0.0;
    kit::field_label(ui, theme, texts.get("auth_display_name"), true);
    ui.add_space(4.0);
    // `input(…, hint_text, label)`: the hint is the placeholder inside the field and the label
    // names the field for its id. Swapping them printed the label as the placeholder and left the
    // real hint unused.
    kit::input(
        ui,
        theme,
        focus,
        &mut state.display_name,
        texts.get("auth_display_name_hint"),
        texts.get("auth_display_name"),
    );
    ui.add_space(14.0);
    kit::field_label(ui, theme, texts.get("auth_username"), true);
    ui.add_space(4.0);
    kit::input(
        ui,
        theme,
        focus,
        &mut state.username,
        texts.get("auth_username_hint"),
        texts.get("auth_username"),
    );
    ui.add_space(14.0);
    kit::field_label(ui, theme, texts.get("setup_account_type"), false);
    ui.add_space(6.0);
    kit::columns(ui, 10.0, 2, |ui, index, _| {
        let kind = if index == 0 {
            SetupAccountType::Personal
        } else {
            SetupAccountType::Business
        };
        let label = if index == 0 {
            texts.get("setup_account_type_personal")
        } else {
            texts.get("setup_account_type_business")
        };
        if kit::choice(
            ui,
            theme,
            focus,
            &format!("account-type-{index}"),
            label,
            state.account_type == kind,
        ) {
            // The legacy form resets the app selection to the template of the clicked type, so a
            // personal account cannot keep business modules from an earlier click.
            state.account_type = kind;
            state.template_choice = if kind == SetupAccountType::Personal {
                SetupTemplate::Personal
            } else {
                SetupTemplate::Business
            };
            state.setup_apps = template_apps_for(state.template_choice, kind)
                .iter()
                .map(|slug| (*slug).to_owned())
                .collect();
        }
    });
    ui.add_space(14.0);
    kit::field_label(ui, theme, texts.get("setup_profile_picture"), false);
    ui.add_space(6.0);
    egui::Frame::none()
        .fill(kit::inset_fill(theme))
        .stroke(egui::Stroke::new(1.0_f32, kit::hairline_color(theme)))
        .rounding(egui::Rounding::same(kit::ROW_RADIUS))
        .inner_margin(egui::Margin::same(12.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 14.0;
                kit::avatar(
                    ui,
                    theme,
                    state.avatar.as_ref(),
                    &kit::initials(&state.display_name),
                    56.0,
                );
                ui.vertical(|ui| {
                    let ctx = ui.ctx().clone();
                    if kit::small_button(
                        ui,
                        theme,
                        focus,
                        Icon::Upload,
                        texts.get("setup_upload_image"),
                    ) {
                        choose_avatar(&ctx, state);
                    }
                    // The legacy form offers a remove action next to the upload button while a
                    // picture is set, so an accidental upload can be undone without reopening the
                    // file picker.
                    if state.avatar.is_some()
                        && kit::small_button(
                            ui,
                            theme,
                            focus,
                            Icon::Trash,
                            texts.get("setup_remove_image"),
                        )
                    {
                        state.avatar = None;
                    }
                    ui.add_space(4.0);
                    kit::hint(ui, theme, texts.get("setup_profile_picture_hint"));
                });
            });
        });
    for file in ui.ctx().input(|input| input.raw.dropped_files.clone()) {
        if let Some(bytes) = dropped_bytes(&file) {
            apply_avatar(state, &bytes);
        }
    }
    if state.account_type == SetupAccountType::Business {
        ui.add_space(12.0);
        business_panel(ui, theme, texts, focus, state);
    }

    ui.add_space(14.0);
    let (strength_key, strength_color) = strength_label(theme, &state.password);
    match strength_key {
        Some(key) => kit::field_label_with_hint(
            ui,
            theme,
            texts.get("auth_password"),
            &format!("{}: {}", texts.get("setup_strength_label"), texts.get(key)),
            strength_color,
        ),
        None => kit::field_label(ui, theme, texts.get("auth_password"), true),
    }
    ui.add_space(4.0);
    kit::password_input(
        ui,
        theme,
        focus,
        &mut state.password,
        texts.get("auth_password_hint"),
        texts.get("auth_password"),
        kit::PasswordField {
            reveal: Some(&mut state.password_visible),
            ..Default::default()
        },
    );
    password_strength(ui, theme, texts, &state.password);
    ui.add_space(14.0);
    kit::field_label(ui, theme, texts.get("auth_password_confirm"), true);
    ui.add_space(4.0);
    kit::password_input(
        ui,
        theme,
        focus,
        &mut state.password_confirm,
        texts.get("auth_password_hint"),
        texts.get("auth_password_confirm"),
        kit::PasswordField {
            reveal: Some(&mut state.password_visible),
            ..Default::default()
        },
    );
    // The legacy form reports a difference while the user is still typing the confirmation
    // instead of waiting for the next click on "Continue".
    if !state.password_confirm.is_empty() && state.password != state.password_confirm {
        ui.add_space(3.0);
        ui.label(
            RichText::new(texts.get("auth_error_password_mismatch"))
                .size(11.0)
                .color(theme.palette.warning),
        );
    }
    // The reference states the password rules once, as the muted line under the strength meter; an
    // extra amber band here doubled that text and made the step taller than the template.

    // `auth.offlineNotice`: the reference explains the missing server right above the security
    // question, because that is where the recovery decision is taken.
    ui.add_space(12.0);
    warning(ui, theme, texts.get("setup_offline_notice"));
    // `auth.securityQuestionsTitle` + one select + answer of the legacy setup form; the reference
    // packs this tail with 8 point gaps instead of the 14 of the field groups above.
    ui.add_space(8.0);
    kit::field_label(ui, theme, texts.get("setup_recovery_title"), false);
    ui.add_space(8.0);
    recovery_choice_selector(ui, theme, texts, state);
    if state.recovery_choice == RecoveryChoice::Custom {
        ui.add_space(8.0);
        kit::input(
            ui,
            theme,
            focus,
            &mut state.recovery_custom_question,
            texts.get("setup_recovery_custom"),
            texts.get("setup_recovery_custom"),
        );
    }
    if state.recovery_choice != RecoveryChoice::None {
        // `auth.answer` label of the reference sits above the field like every other label.
        ui.add_space(8.0);
        kit::field_label(ui, theme, texts.get("setup_answer"), true);
        ui.add_space(8.0);
        kit::input(
            ui,
            theme,
            focus,
            &mut state.recovery_answer_one,
            texts.get("setup_answer"),
            texts.get("setup_answer"),
        );
    }
}

/// Compact select of the recovery question: the eight catalogue questions, a custom question and
/// the explicit "no question" choice of the TypeScript setup.
fn recovery_choice_selector(ui: &mut Ui, theme: &Theme, texts: &UiTexts, state: &mut AuthState) {
    let presets: Vec<&str> = RECOVERY_QUESTION_IDS
        .iter()
        .map(|id| texts.get(id))
        .collect();
    let labels: Vec<&str> = presets
        .iter()
        .copied()
        .chain([
            texts.get("setup_recovery_custom"),
            texts.get("setup_recovery_none"),
        ])
        .collect();
    let custom_index = RECOVERY_QUESTION_IDS.len();
    let selected = match state.recovery_choice {
        RecoveryChoice::Preset => state.recovery_preset.min(custom_index - 1),
        RecoveryChoice::Custom => custom_index,
        RecoveryChoice::None => custom_index + 1,
    };
    let rounding = egui::Rounding::same(12.0);
    let width = ui.available_width();
    ui.scope(|ui| {
        let style = ui.style_mut();
        style.spacing.interact_size.y = 44.0;
        style.spacing.button_padding = Vec2::new(10.0, 6.0);
        style.text_styles.insert(
            egui::TextStyle::Button,
            egui::FontId::new(12.5, crate::theme::semibold()),
        );
        for widget in [
            &mut style.visuals.widgets.inactive,
            &mut style.visuals.widgets.hovered,
            &mut style.visuals.widgets.active,
            &mut style.visuals.widgets.open,
        ] {
            widget.rounding = rounding;
            widget.expansion = 0.0;
            widget.bg_fill = theme.palette.surface;
            widget.bg_stroke = egui::Stroke::new(1.0_f32, kit::hairline_color(theme));
            widget.fg_stroke.color = theme.palette.text;
        }
        style.visuals.widgets.hovered.bg_fill = theme.palette.surface_muted;
        style.visuals.widgets.active.bg_fill = theme.palette.surface_muted;
        egui::ComboBox::from_id_source("socdof-setup-recovery")
            .selected_text(labels[selected])
            .width(width - 8.0)
            .show_ui(ui, |ui| {
                for (index, label) in labels.iter().enumerate() {
                    if ui.selectable_label(selected == index, *label).clicked() {
                        if index < custom_index {
                            state.recovery_choice = RecoveryChoice::Preset;
                            state.recovery_preset = index;
                        } else if index == custom_index {
                            state.recovery_choice = RecoveryChoice::Custom;
                        } else {
                            state.recovery_choice = RecoveryChoice::None;
                        }
                    }
                }
            });
    });
}

/// Strength label of the setup password: the key and colour of the current password.
///
/// The scoring follows the TypeScript wizard ([`computePasswordStrength`] in `AuthGate.tsx`):
/// length 8, length 12, mixed case, digits and symbols are the five points that move the label.
fn strength_label(theme: &Theme, password: &str) -> (Option<&'static str>, egui::Color32) {
    let length = password.chars().count();
    if length == 0 {
        return (None, theme.palette.text_muted);
    }
    let mut points = 0;
    if length >= 8 {
        points += 1;
    }
    if length >= 12 {
        points += 1;
    }
    if password.chars().any(char::is_lowercase) && password.chars().any(char::is_uppercase) {
        points += 1;
    }
    if password.chars().any(|c| c.is_ascii_digit()) {
        points += 1;
    }
    if password.chars().any(|c| !c.is_alphanumeric()) {
        points += 1;
    }
    if length < 6 {
        (Some("setup_strength_very_weak"), tint(0xf43f5e))
    } else if points <= 2 {
        (Some("setup_strength_weak"), tint(0xf59e0b))
    } else if points == 3 {
        (Some("setup_strength_ok"), tint(0xeab308))
    } else if points == 4 {
        (Some("setup_strength_strong"), tint(0x10b981))
    } else {
        (Some("setup_strength_very_strong"), tint(0x059669))
    }
}

/// Percentage the reference fills for the scored password.
fn strength_percent(password: &str) -> f32 {
    let length = password.chars().count();
    if length == 0 {
        0.0
    } else if length < 6 {
        20.0
    } else {
        match strength_label(
            &crate::theme::Theme::new(crate::theme::Appearance::Light, "indigo"),
            password,
        )
        .0
        {
            Some("setup_strength_weak") => 40.0,
            Some("setup_strength_ok") => 65.0,
            Some("setup_strength_strong") => 85.0,
            Some("setup_strength_very_strong") => 100.0,
            _ => 20.0,
        }
    }
}

/// Strength bar and tips under the password field (`mt-2 space-y-1` of the reference).
fn password_strength(ui: &mut Ui, theme: &Theme, texts: &UiTexts, password: &str) {
    let (key, color) = strength_label(theme, password);
    let Some(_) = key else {
        return;
    };
    ui.add_space(8.0);
    let (track, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 6.0), egui::Sense::hover());
    ui.painter().rect(
        track,
        egui::Rounding::same(3.0),
        kit::inset_fill(theme),
        egui::Stroke::NONE,
    );
    let filled = Rect::from_min_size(
        track.min,
        Vec2::new(
            track.width() * strength_percent(password) / 100.0,
            track.height(),
        ),
    );
    ui.painter()
        .rect(filled, egui::Rounding::same(3.0), color, egui::Stroke::NONE);
    ui.add_space(4.0);
    // The reference wraps the tips into two 14 point lines (`text-[11px] leading-tight` in a 464
    // point column); the block keeps that height so the fields below do not shift.
    ui.allocate_ui_with_layout(
        Vec2::new(ui.available_width(), 28.0),
        Layout::top_down(Align::Min),
        |ui| {
            ui.set_height(28.0);
            ui.label(
                RichText::new(texts.get("setup_password_tips"))
                    .size(11.0)
                    .color(theme.palette.text_muted),
            );
        },
    );
}

/// Amber note of the legacy account form (`bg-amber-50 border-amber-200`).
fn warning(ui: &mut Ui, theme: &Theme, text: &str) {
    let fill = if kit::dark(theme) {
        egui::Color32::from_rgba_unmultiplied(120, 53, 15, 40)
    } else {
        egui::Color32::from_rgb(0xff, 0xfb, 0xeb)
    };
    egui::Frame::none()
        .fill(fill)
        .stroke(egui::Stroke::new(
            1.0_f32,
            crate::tokens::with_alpha(theme.palette.warning, 55),
        ))
        .rounding(egui::Rounding::same(12.0))
        .inner_margin(egui::Margin::same(12.0))
        .show(ui, |ui| {
            // Four wrapped rows of the reference's `text-[11px]` notice plus its 24 points of
            // padding: this keeps the block at the height the reference measures in the live DOM.
            ui.set_height(80.0);
            // A label inside a horizontal row sees an unbounded width and does not wrap, so the
            // warning ran out of the card in a narrow window. The text gets its own column, which
            // wraps at the width the icon leaves over.
            let text_width = (ui.available_width() - 16.0 - 8.0).max(40.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(16.0), egui::Sense::hover());
                Icon::Info.draw(ui.painter(), rect, theme.palette.warning, 1.5);
                ui.allocate_ui_with_layout(
                    Vec2::new(text_width, 0.0),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.add(
                            egui::Label::new(RichText::new(text).size(12.0).color(
                                if kit::dark(theme) {
                                    theme.palette.warning
                                } else {
                                    egui::Color32::from_rgb(0x92, 0x40, 0x0e)
                                },
                            ))
                            .wrap(true),
                        );
                    },
                );
            });
        });
}

/// Company header panel of the business account type.
fn business_panel(
    ui: &mut Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut AuthState,
) {
    kit::panel(ui, theme, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            kit::icon_tile(ui, Icon::Building, 36.0, theme.accent.base);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(texts.get("setup_company_panel_title"))
                        .size(14.5)
                        .family(crate::theme::semibold())
                        .color(theme.palette.text),
                );
                kit::hint(ui, theme, texts.get("setup_company_panel_subtitle"));
            });
            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                if kit::link(ui, theme, focus, texts.get("setup_company_fill_later")) {
                    state.setup_business_skipped = !state.setup_business_skipped;
                }
            });
        });
        if state.setup_business_skipped {
            return;
        }
        ui.add_space(12.0);
        kit::field_label(ui, theme, texts.get("setup_company_name"), true);
        ui.add_space(4.0);
        kit::input(
            ui,
            theme,
            focus,
            &mut state.company_name,
            texts.get("setup_company_name_hint"),
            texts.get("setup_company_name"),
        );
        ui.add_space(3.0);
        kit::hint(ui, theme, texts.get("setup_company_name_note"));
        ui.add_space(10.0);
        kit::columns(ui, 10.0, 2, |ui, index, _| {
            if index == 0 {
                kit::field_label(ui, theme, texts.get("setup_company_street"), false);
                ui.add_space(4.0);
                kit::input(
                    ui,
                    theme,
                    focus,
                    &mut state.company_street,
                    texts.get("setup_company_street_hint"),
                    texts.get("setup_company_street"),
                );
            } else {
                kit::field_label(ui, theme, texts.get("setup_company_zip"), false);
                ui.add_space(4.0);
                kit::input(
                    ui,
                    theme,
                    focus,
                    &mut state.company_zip_city,
                    texts.get("setup_company_zip_hint"),
                    texts.get("setup_company_zip"),
                );
            }
        });
        ui.add_space(10.0);
        kit::field_label(ui, theme, texts.get("setup_company_currency"), false);
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            for symbol in ["€", "$", "CHF", "£"] {
                if kit::currency_choice(ui, theme, focus, symbol, state.company_currency == symbol)
                {
                    state.company_currency = symbol.to_string();
                }
            }
        });
        ui.add_space(10.0);
        kit::columns(ui, 10.0, 2, |ui, index, _| {
            if index == 0 {
                kit::field_label(ui, theme, texts.get("setup_company_email"), false);
                ui.add_space(4.0);
                kit::input(
                    ui,
                    theme,
                    focus,
                    &mut state.company_email,
                    texts.get("setup_company_email_hint"),
                    texts.get("setup_company_email"),
                );
            } else {
                kit::field_label(ui, theme, texts.get("setup_company_tax"), false);
                ui.add_space(4.0);
                kit::input(
                    ui,
                    theme,
                    focus,
                    &mut state.company_tax_id,
                    texts.get("setup_company_tax_hint"),
                    texts.get("setup_company_tax"),
                );
            }
        });
    });
}

/// Step 3: accent, appearance and desktop background.
fn appearance_step(
    ui: &mut Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut AuthState,
) {
    // `p-3.5 sm:p-4 space-y-3.5` panel: `p-2 rounded-xl` accent tile, title block and skip link.
    kit::panel(ui, theme, |ui| {
        // `space-y-3.5` of the legacy panel is expressed with the explicit gaps below; egui's own
        // vertical item spacing would add roughly 8 points on top of every gap.
        ui.spacing_mut().item_spacing.y = 0.0;
        let width = ui.available_width();
        // The reference wraps the appearance and the apps step in the same workspace panel, header
        // and skip link included, so both steps carry the header block.
        workspace_panel_header(ui, theme, texts, focus, state);
        ui.add_space(14.0);
        section_label(ui, theme, Icon::Palette, texts.get("accent_title"));
        ui.add_space(8.0);

        // `grid grid-cols-5 sm:grid-cols-9 gap-2`, every swatch `h-9 rounded-xl border-2`.
        let current = state
            .accent_choice
            .clone()
            .unwrap_or_else(|| theme.accent.id.clone());
        let columns: usize = if kit::compact(ui) { 5 } else { 9 };
        let gap = 8.0;
        let cell = ((width - gap * (columns - 1) as f32) / columns as f32).max(26.0);
        let ids: Vec<&str> = crate::tokens::preset_ids().collect();
        let mut rows_left = ids.len().div_ceil(columns);
        for row in ids.chunks(columns) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for id in row {
                    let preset = crate::tokens::AccentPreset::resolve(id);
                    let selected = current == *id;
                    let (rect, response) =
                        ui.allocate_exact_size(Vec2::new(cell, 36.0), egui::Sense::click());
                    if response.clicked() {
                        state.accent_choice = Some((*id).to_string());
                    }
                    if selected {
                        ui.painter().rect(
                            rect.expand(2.0),
                            egui::Rounding::same(14.0),
                            egui::Color32::TRANSPARENT,
                            egui::Stroke::new(1.6_f32, theme.accent.base),
                        );
                    }
                    ui.painter().rect(
                        rect,
                        egui::Rounding::same(10.0),
                        preset.base,
                        egui::Stroke::new(2.0_f32, egui::Color32::WHITE),
                    );
                    if selected {
                        Icon::Check.draw(
                            ui.painter(),
                            egui::Rect::from_center_size(rect.center(), Vec2::splat(16.0)),
                            egui::Color32::WHITE,
                            2.0,
                        );
                    }
                }
            });
            rows_left -= 1;
            if rows_left > 0 {
                ui.add_space(4.0);
            }
        }
        ui.add_space(14.0);
        section_label(ui, theme, Icon::Sun, texts.get("setup_display_mode"));
        ui.add_space(8.0);
        let mode = state
            .theme_mode_choice
            .unwrap_or(if theme.appearance.is_dark() {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            });
        let selected = match mode {
            ThemeMode::Light => 0,
            ThemeMode::Dark => 1,
            ThemeMode::System => 2,
        };
        ui.allocate_ui_with_layout(Vec2::new(width, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(width);
            if let Some(index) = kit::segmented(
                ui,
                theme,
                focus,
                "setup-mode",
                &[
                    (Icon::Sun, texts.get("setup_appearance_light")),
                    (Icon::Moon, texts.get("setup_appearance_dark")),
                    (Icon::Monitor, texts.get("setup_appearance_system")),
                ],
                selected,
            ) {
                state.theme_mode_choice = Some(match index {
                    0 => ThemeMode::Light,
                    1 => ThemeMode::Dark,
                    _ => ThemeMode::System,
                });
            }
        });
        ui.add_space(14.0);
        section_label(ui, theme, Icon::Monitor, texts.get("wallpaper_title"));
        ui.add_space(8.0);
        // `p-2.5` row with a `h-12 w-20` preview thumbnail.
        egui::Frame::none()
            .fill(kit::inset_fill(theme))
            .stroke(egui::Stroke::new(1.0_f32, kit::hairline_color(theme)))
            .rounding(egui::Rounding::same(12.0))
            .inner_margin(egui::Margin::symmetric(10.0, 10.0))
            .show(ui, |ui| {
                // `h-12 w-20` thumbnail and one hint line: the row is 70 points tall in the
                // reference, so the copy column never grows past the thumbnail.
                ui.set_height(48.0);
                let width = ui.available_width();
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    let (thumb, _) =
                        ui.allocate_exact_size(Vec2::new(80.0, 48.0), egui::Sense::hover());
                    // `border border-dashed`: the empty preview is a dashed drop target, not a box.
                    let dash = egui::Stroke::new(1.0_f32, kit::hairline_color(theme));
                    let corners = [
                        thumb.left_top(),
                        thumb.right_top(),
                        thumb.right_bottom(),
                        thumb.left_bottom(),
                        thumb.left_top(),
                    ];
                    for pair in corners.windows(2) {
                        ui.painter().add(egui::Shape::dashed_line(
                            &[pair[0], pair[1]],
                            dash,
                            4.0,
                            3.0,
                        ));
                    }
                    Icon::Grid.draw(
                        ui.painter(),
                        egui::Rect::from_center_size(thumb.center(), Vec2::splat(18.0)),
                        theme.palette.text_muted,
                        1.5,
                    );
                    let text_width = (width - 80.0 - 12.0).max(120.0);
                    // `p-2.5` row with a `h-12 w-20` thumbnail; the reference's row is 70 px.
                    ui.allocate_ui_with_layout(
                        Vec2::new(text_width, 0.0),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_width(text_width);
                            ui.allocate_ui_with_layout(
                                Vec2::new(text_width, 16.0),
                                Layout::top_down(Align::Min),
                                |ui| {
                                    ui.set_height(16.0);
                                    ui.label(
                                        RichText::new(texts.get("setup_wallpaper_hint"))
                                            .size(11.0)
                                            .color(theme.palette.text_muted),
                                    );
                                },
                            );
                            ui.add_space(2.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 12.0;
                                if kit::link(ui, theme, focus, texts.get("setup_wallpaper_choose"))
                                {
                                    if let Some(data) = pick_png() {
                                        apply_wallpaper(state, &data);
                                    }
                                }
                                // `auth.setupWallpaperRemove`: resets the choice to the plain
                                // gradient, which the host applies as the persistent wallpaper.
                                if state.wallpaper_picked
                                    && kit::link(ui, theme, focus, texts.get("setup_remove_image"))
                                {
                                    state.wallpaper_custom = None;
                                    state.wallpaper_picked = false;
                                    state.wallpaper_choice =
                                        Some(crate::wallpaper::Wallpaper::Plain);
                                }
                            });
                        },
                    );
                });
            });
        for file in ui.ctx().input(|input| input.raw.dropped_files.clone()) {
            if let Some(bytes) = dropped_bytes(&file) {
                apply_wallpaper(state, &bytes);
            }
        }
    });
}

/// Step 4: template cards and the individual app selection.
fn apps_step(
    ui: &mut Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut AuthState,
    _store: &Store,
) {
    if state.setup_skip_extras {
        // The reference ends the wizard on this step; with the optional steps skipped it only says
        // that everything is ready instead of offering the apps it was asked to leave out.
        kit::paragraph(
            ui,
            texts.get("setup_wizard_finish_body"),
            14.0,
            22.75,
            theme.palette.text_muted,
        );
        ui.add_space(10.0);
        kit::panel(ui, theme, |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(16.0), egui::Sense::hover());
                Icon::Info.draw(ui.painter(), rect, theme.palette.text_muted, 1.5);
                let text_width = (ui.available_width() - 4.0).max(80.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(text_width, 0.0),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.label(
                            RichText::new(texts.get("setup_skip_notice"))
                                .size(11.5)
                                .color(theme.palette.text_muted),
                        );
                        if kit::link(ui, theme, focus, texts.get("setup_enable_extras")) {
                            state.setup_skip_extras = false;
                            state.setup_step = 3;
                        }
                    },
                );
            });
        });
        return;
    }
    if state.setup_apps.is_empty() {
        state.setup_apps = template_apps_for(state.template_choice, state.account_type)
            .iter()
            .map(|slug| (*slug).to_owned())
            .collect();
    }
    // The legacy apps step lives in the `p-3.5 sm:p-4` workspace panel that carries the header
    // and the skip link.
    kit::panel(ui, theme, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        workspace_panel_header(ui, theme, texts, focus, state);
        ui.add_space(10.0);
        // `auth.setupTemplate`: the reference labels the template row above the two cards.
        section_row(ui, theme, texts.get("setup_apps_panel_title"), None);
        ui.add_space(6.0);
        // The legacy cards hide business and retail for a personal account.
        let templates: Vec<_> = TEMPLATES
            .iter()
            .filter(|(template, ..)| {
                state.account_type == SetupAccountType::Business
                    || matches!(template, SetupTemplate::Personal | SetupTemplate::Practice)
            })
            .collect();
        for row in templates.chunks(2) {
            kit::columns(ui, 10.0, 2, |ui, index, _| {
                if let Some((template, icon, title_key, description_key, color)) =
                    row.get(index).copied()
                {
                    if kit::template_tile(
                        ui,
                        theme,
                        focus,
                        &format!("template-{:?}", template),
                        *icon,
                        tint(*color),
                        texts.get(title_key),
                        texts.get(description_key),
                        state.template_choice == *template,
                    ) {
                        state.template_choice = *template;
                        state.setup_apps = template_apps_for(*template, state.account_type)
                            .iter()
                            .map(|slug| (*slug).to_owned())
                            .collect();
                    }
                }
            });
            ui.add_space(10.0);
        }
        ui.add_space(2.0);
        section_row(
            ui,
            theme,
            texts.get("setup_apps_select"),
            Some(texts.get("setup_apps_hint")),
        );
        ui.add_space(8.0);
        // The reference offers a curated list (`SETUP_MODULE_OPTIONS`) instead of the whole module
        // catalogue, in this order. "stock" has no Rust counterpart because stock lives inside
        // Products; the reference's "feedback" tile is labelled "Reports" and maps to that module.
        let rows: Vec<_> = SETUP_MODULE_TILES
            .iter()
            .filter(|(slug, ..)| module_visible_for(state.account_type, slug))
            .collect();
        for row in rows.chunks(2) {
            kit::columns(ui, 8.0, 2, |ui, index, _| {
                if let Some((slug, title_key, description_key)) = row.get(index).copied() {
                    let module = tile_module(slug);
                    let chrome = crate::chrome::app_chrome(module);
                    let selected = state.setup_apps.iter().any(|item| item == module);
                    if kit::module_tile(
                        ui,
                        theme,
                        focus,
                        slug,
                        chrome.icon,
                        crate::chrome::tint(chrome),
                        texts.get(title_key),
                        texts.get(description_key),
                        selected,
                    ) {
                        if selected {
                            state.setup_apps.retain(|item| item != module);
                        } else {
                            state.setup_apps.push(module.to_string());
                        }
                    }
                }
            });
            ui.add_space(8.0);
        }
    });
}

/// Draws the workspace panel header: accent tile, title, subtitle and the skip link.
///
/// The legacy markup keeps `auth.setupSkip` inside this header, so the link sits on the appearance
/// and apps steps; it leaves both optional steps out and continues on the last step.
fn workspace_panel_header(
    ui: &mut Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut AuthState,
) {
    let width = ui.available_width();
    let link_width = 84.0;
    let text_width = (width - 32.0 - 10.0 - link_width).max(120.0);
    // `flex items-start`: the skip link sits on the title's first line, not in the middle of the
    // whole text block.
    ui.with_layout(Layout::left_to_right(Align::Min), |ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let (tile, _) = ui.allocate_exact_size(Vec2::splat(32.0), egui::Sense::hover());
        ui.painter().rect(
            tile,
            egui::Rounding::same(12.0),
            theme.accent.base,
            egui::Stroke::NONE,
        );
        Icon::Palette.draw(
            ui.painter(),
            egui::Rect::from_center_size(tile.center(), Vec2::splat(16.0)),
            egui::Color32::WHITE,
            1.6,
        );
        ui.add_space(8.0);
        ui.allocate_ui_with_layout(
            Vec2::new(text_width, 0.0),
            Layout::top_down(Align::Min),
            |ui| {
                ui.set_width(text_width);
                ui.label(
                    RichText::new(texts.get("setup_workspace_panel_title"))
                        .size(14.0)
                        .family(crate::theme::semibold())
                        .color(theme.palette.text),
                );
                ui.label(
                    RichText::new(texts.get("setup_workspace_panel_subtitle"))
                        .size(11.0)
                        .color(theme.palette.text_muted),
                );
            },
        );
        if kit::link(ui, theme, focus, texts.get("setup_skip_extras")) {
            state.setup_skip_extras = true;
            state.setup_step = SETUP_STEPS - 1;
        }
    });
}

/// Paints a section heading with an optional hint.
///
/// The hint sits on the right of the same row while both texts and a 24 point gap fit into the
/// panel; on a phone it moves below the heading instead of being painted over it.
fn section_row(ui: &mut Ui, theme: &Theme, label: &str, hint: Option<&str>) {
    let label_width = ui
        .painter()
        .layout_no_wrap(
            label.to_owned(),
            FontId::new(13.0, crate::theme::semibold()),
            theme.palette.text,
        )
        .size()
        .x;
    let side_by_side = hint.is_some_and(|hint| {
        let hint_width = ui
            .painter()
            .layout_no_wrap(
                hint.to_owned(),
                FontId::new(12.0, FontFamily::Proportional),
                theme.palette.text_muted,
            )
            .size()
            .x;
        // `flex items-center justify-between`: the hint keeps a readable column on the heading row
        // and wraps inside it. Requiring the full unwrapped hint width would stack the hint inside
        // the apps panel, where the card plus panel padding leave less room than the card alone.
        let column = hint_width.min(200.0);
        label_width + column + 24.0 <= ui.available_width()
    });
    if let (true, Some(hint)) = (side_by_side, hint) {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(label)
                    .size(13.0)
                    .family(crate::theme::semibold())
                    .color(theme.palette.text),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                kit::hint(ui, theme, hint);
            });
        });
    } else {
        ui.label(
            RichText::new(label)
                .size(13.0)
                .family(crate::theme::semibold())
                .color(theme.palette.text),
        );
        if let Some(hint) = hint {
            kit::hint(ui, theme, hint);
        }
    }
}

/// Small icon and label heading inside a panel.
fn section_label(ui: &mut Ui, theme: &Theme, icon: Icon, label: &str) {
    // `text-xs font-semibold` with a 14 point icon on a single 16 point line.
    let (rect, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 16.0), egui::Sense::hover());
    icon.draw(
        ui.painter(),
        egui::Rect::from_min_size(Pos2::new(rect.left(), rect.top() + 1.0), Vec2::splat(14.0)),
        theme.palette.text_muted,
        1.4,
    );
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        egui::FontId::new(12.0, crate::theme::semibold()),
        theme.palette.text,
    );
    ui.painter().galley(
        Pos2::new(rect.left() + 20.0, rect.center().y - galley.size().y * 0.5),
        galley,
        theme.palette.text,
    );
}

/// Compact language dropdown of the wizard header.
pub(crate) fn language_selector(
    ui: &mut Ui,
    theme: &Theme,
    texts: &UiTexts,
    state: &mut AuthState,
) {
    let current = state.language_choice.unwrap_or_else(|| texts.language());
    let mut selected = current;
    // The legacy header uses a compact `text-xs` select (`rounded-xl border px-2.5 py-1`), so the
    // scoped style shrinks egui's default combo box to the same 28 point row.
    let rounding = egui::Rounding::same(12.0);
    ui.scope(|ui| {
        let style = ui.style_mut();
        style.spacing.interact_size.y = 28.0;
        style.spacing.button_padding = Vec2::new(10.0, 4.0);
        style.text_styles.insert(
            egui::TextStyle::Button,
            egui::FontId::new(12.0, crate::theme::semibold()),
        );
        for widget in [
            &mut style.visuals.widgets.inactive,
            &mut style.visuals.widgets.hovered,
            &mut style.visuals.widgets.active,
            &mut style.visuals.widgets.open,
        ] {
            widget.rounding = rounding;
            widget.expansion = 0.0;
            widget.bg_fill = theme.palette.surface;
            widget.bg_stroke = egui::Stroke::new(1.0_f32, crate::auth_kit::hairline_color(theme));
            widget.fg_stroke.color = theme.palette.text;
        }
        style.visuals.widgets.hovered.bg_fill = theme.palette.surface_muted;
        style.visuals.widgets.active.bg_fill = theme.palette.surface_muted;
        egui::ComboBox::from_id_source("socdof-setup-language")
            .selected_text(language_label(current))
            .width(68.0)
            .show_ui(ui, |ui| {
                for language in socdof_core::i18n::EMBEDDED_LANGUAGES {
                    if ui
                        .selectable_label(current == language, language_label(language))
                        .clicked()
                    {
                        selected = language;
                    }
                }
            });
    });
    if selected != current {
        state.language_choice = Some(selected);
    }
}

fn dropped_bytes(file: &egui::DroppedFile) -> Option<Vec<u8>> {
    match (&file.bytes, &file.path) {
        (Some(bytes), _) => Some(bytes.to_vec()),
        (None, Some(path)) => std::fs::read(path).ok(),
        _ => None,
    }
}

/// Decodes a PNG and masks it into a circle so the avatar needs no clip path.
fn avatar_image(data: &[u8], revision: u64) -> Option<crate::wallpaper::CustomWallpaper> {
    let (width, height, mut rgba) = crate::wallpaper::decode_png(data).ok()?;
    let center_x = width as f32 * 0.5;
    let center_y = height as f32 * 0.5;
    let radius = center_x.min(center_y);
    for y in 0..height {
        for x in 0..width {
            let dx = x as f32 + 0.5 - center_x;
            let dy = y as f32 + 0.5 - center_y;
            let distance = (dx * dx + dy * dy).sqrt();
            if distance > radius {
                rgba[(y * width + x) * 4 + 3] = 0;
            } else if distance > radius - 1.5 {
                let alpha = ((radius - distance) / 1.5).clamp(0.0, 1.0);
                rgba[(y * width + x) * 4 + 3] =
                    (rgba[(y * width + x) * 4 + 3] as f32 * alpha) as u8;
            }
        }
    }
    Some(crate::wallpaper::CustomWallpaper {
        width,
        height,
        pixels: std::sync::Arc::new(rgba),
        revision,
    })
}

fn apply_avatar(state: &mut AuthState, data: &[u8]) {
    match avatar_image(data, 1) {
        Some(image) => state.avatar = Some(image),
        None => state.error = Some("setup_wallpaper_invalid"),
    }
}

fn apply_wallpaper(state: &mut AuthState, data: &[u8]) {
    match crate::wallpaper::decode_png(data) {
        Ok((width, height, rgba)) => {
            state.wallpaper_custom = Some(crate::wallpaper::CustomWallpaper {
                width,
                height,
                pixels: std::sync::Arc::new(rgba),
                revision: 0,
            });
            state.wallpaper_picked = true;
        }
        Err(_) => state.error = Some("setup_wallpaper_invalid"),
    }
}

/// Opens the avatar picker: the browser file input in the wasm build, `rfd` natively.
fn choose_avatar(ctx: &egui::Context, state: &mut AuthState) {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = &state;
        crate::file_pick::pick_image_file(ctx, "setup-avatar", "image/png");
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = ctx;
        if let Some(data) = pick_png() {
            apply_avatar(state, &data);
        }
    }
}

#[cfg(feature = "dialogs")]
fn pick_png() -> Option<Vec<u8>> {
    rfd::FileDialog::new()
        .add_filter("PNG", &["png"])
        .pick_file()
        .and_then(|path| std::fs::read(path).ok())
}

#[cfg(not(feature = "dialogs"))]
fn pick_png() -> Option<Vec<u8>> {
    None
}
