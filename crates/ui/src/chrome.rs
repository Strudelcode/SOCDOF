//! Application window chrome of the SOCDOF desktop applications.
//!
//! The legacy application opens every module in a Windows 11 style window: an accent frame, a title
//! bar with the application icon, the translated name, the module slug in brackets and the window
//! buttons. This module draws exactly that chrome in Rust, so a module screen looks the same inside
//! the desktop and in the browser preview.
//!
//! The title bar is a top panel, which means the module screen below it keeps its own
//! [`egui::CentralPanel`] and needs no layout changes. [`app_frame`] adds the accent border and the
//! accent line of the active window on top of the painted panels.

use egui::{
    Context, Id, Pos2, Rect, RichText, Rounding, Sense, Stroke, Ui, Vec2, WidgetInfo, WidgetType,
};

use crate::components::{badge, button, button_with_id, card, ButtonVariant, Tone};
use crate::focus::FocusState;
use crate::i18n::UiTexts;
use crate::icons::Icon;
use crate::theme::Theme;
use crate::tokens::{with_alpha, FONT_BODY, FONT_SMALL};

/// Height of the application title bar, matching the 40 pixel bar of the legacy windows.
pub const APP_TITLE_BAR_HEIGHT: f32 = 40.0;

/// Identity of one SOCDOF application: slug, catalogue key of its name and its icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppChrome {
    /// Stable slug shared with the desktop, the taskbar and the persistence keys.
    pub slug: &'static str,
    /// Catalogue key of the translated application name.
    pub title_key: &'static str,
    /// Glyph painted into the application tile.
    pub icon: Icon,
    /// Top left stop of the tile gradient on the desktop, as `0xrrggbb`.
    pub tint: u32,
    /// Middle stop of the tile gradient, for the tiles the legacy app paints with three stops.
    pub tint_mid: Option<u32>,
    /// Bottom right stop of the tile gradient, as `0xrrggbb`.
    pub tint_to: u32,
}

/// Decodes one `0xrrggbb` tile stop.
fn stop(value: u32) -> egui::Color32 {
    egui::Color32::from_rgb(
        (value >> 16) as u8,
        ((value >> 8) & 0xff) as u8,
        (value & 0xff) as u8,
    )
}

/// Tile color of an app on the desktop, matching the legacy app launcher.
pub fn tint(app: AppChrome) -> egui::Color32 {
    stop(app.tint)
}

/// Gradient stops of an app tile, top left to bottom right.
///
/// The legacy desktop tiles are `bg-gradient-to-br from-… via-… to-…`; the stops below are the
/// Tailwind palette entries those classes resolve to.
pub fn tint_stops(app: AppChrome) -> Vec<egui::Color32> {
    let mut stops = vec![stop(app.tint)];
    if let Some(middle) = app.tint_mid {
        stops.push(stop(middle));
    }
    stops.push(stop(app.tint_to));
    stops
}

/// Accent of one application inside its own window, so every app can carry its own face.
///
/// The desktop tiles already paint the legacy gradient stops of the app. The module windows all
/// drew the accent of the account, which made every app look like the same template. The settings
/// app is the first one that paints its own slate identity; the other apps keep the account accent
/// until their turn comes.
pub fn identity(app: AppChrome) -> crate::tokens::AccentPreset {
    crate::tokens::AccentPreset::custom(tint(app))
}

/// Every application of the suite, in the order of the legacy app launcher.
pub const APPS: [AppChrome; 25] = [
    AppChrome {
        slug: "dashboard",
        title_key: "app_dashboard",
        icon: Icon::Dashboard,
        tint: 0xad46ff,
        tint_mid: None,
        tint_to: 0x4f39f6,
    },
    AppChrome {
        slug: "contacts",
        title_key: "app_contacts",
        icon: Icon::Users,
        tint: 0x00bba7,
        tint_mid: None,
        tint_to: 0x0092b8,
    },
    AppChrome {
        slug: "products",
        title_key: "app_products",
        icon: Icon::Package,
        tint: 0x2b7fff,
        tint_mid: None,
        tint_to: 0x4f39f6,
    },
    AppChrome {
        slug: "invoices",
        title_key: "app_invoices",
        icon: Icon::Receipt,
        tint: 0x615fff,
        tint_mid: None,
        tint_to: 0x155dfc,
    },
    AppChrome {
        slug: "stock",
        title_key: "app_stock",
        icon: Icon::Layers,
        tint: 0xfd9b00,
        tint_mid: None,
        tint_to: 0xd08700,
    },
    AppChrome {
        slug: "accounting",
        title_key: "app_accounting",
        icon: Icon::Calculator,
        tint: 0x00bc7d,
        tint_mid: None,
        tint_to: 0x009689,
    },
    AppChrome {
        slug: "purchases",
        title_key: "app_purchases",
        icon: Icon::Cart,
        tint: 0xff6900,
        tint_mid: None,
        tint_to: 0xe17100,
    },
    AppChrome {
        slug: "pos",
        title_key: "app_pos",
        icon: Icon::Bag,
        tint: 0x8e51ff,
        tint_mid: None,
        tint_to: 0x4f39f6,
    },
    AppChrome {
        slug: "calendar",
        title_key: "app_calendar",
        icon: Icon::Calendar,
        tint: 0x2b7fff,
        tint_mid: None,
        tint_to: 0x0084d1,
    },
    AppChrome {
        slug: "support",
        title_key: "app_support",
        icon: Icon::Bell,
        tint: 0x00b8db,
        tint_mid: None,
        tint_to: 0x155dfc,
    },
    AppChrome {
        slug: "reports",
        title_key: "app_reports",
        icon: Icon::Chart,
        tint: 0xff6900,
        tint_mid: Some(0xf59e0b),
        tint_to: 0xf43f5e,
    },
    AppChrome {
        slug: "table",
        title_key: "app_table",
        icon: Icon::Grid,
        tint: 0x009966,
        tint_mid: None,
        tint_to: 0x00776f,
    },
    AppChrome {
        slug: "ios_billing",
        title_key: "app_quick_billing",
        icon: Icon::Bag,
        tint: 0x4f39f6,
        tint_mid: None,
        tint_to: 0x9810fa,
    },
    AppChrome {
        slug: "therapy",
        title_key: "app_therapy",
        icon: Icon::Sun,
        tint: 0x155dfc,
        tint_mid: None,
        tint_to: 0x432dd7,
    },
    AppChrome {
        slug: "users",
        title_key: "app_users",
        icon: Icon::Shield,
        tint: 0x6d28d9,
        tint_mid: None,
        tint_to: 0x6d28d9,
    },
    AppChrome {
        slug: "settings",
        title_key: "app_settings",
        icon: Icon::Settings,
        tint: 0x45556c,
        tint_mid: None,
        tint_to: 0x1d293d,
    },
    AppChrome {
        slug: "editor",
        title_key: "app_editor",
        icon: Icon::PenLine,
        tint: 0x155dfc,
        tint_mid: None,
        tint_to: 0x0069a8,
    },
    AppChrome {
        slug: "documentation",
        title_key: "app_documentation",
        icon: Icon::BookOpen,
        tint: 0x00a6f4,
        tint_mid: None,
        tint_to: 0x155dfc,
    },
    AppChrome {
        slug: "app-store",
        title_key: "app_app_store",
        icon: Icon::Package,
        tint: 0xe12afb,
        tint_mid: None,
        tint_to: 0xe60076,
    },
    AppChrome {
        slug: "projects",
        title_key: "app_projects",
        icon: Icon::Folder,
        tint: 0x7c3aed,
        tint_mid: None,
        tint_to: 0x7c3aed,
    },
    AppChrome {
        slug: "fleet",
        title_key: "app_fleet",
        icon: Icon::Car,
        tint: 0x0d9488,
        tint_mid: None,
        tint_to: 0x0d9488,
    },
    AppChrome {
        slug: "calculator",
        title_key: "app_calculator",
        icon: Icon::Calculator,
        tint: 0x00bc7d,
        tint_mid: None,
        tint_to: 0x00776f,
    },
    AppChrome {
        slug: "widgets",
        title_key: "app_widgets",
        icon: Icon::Widgets,
        tint: 0x8e51ff,
        tint_mid: None,
        tint_to: 0x9810fa,
    },
    AppChrome {
        slug: "restaurant",
        title_key: "app_restaurant",
        icon: Icon::Bag,
        tint: 0xfd9b00,
        tint_mid: None,
        tint_to: 0xf54a00,
    },
    AppChrome {
        slug: "feedback",
        title_key: "app_feedback",
        icon: Icon::Message,
        tint: 0x5865f2,
        tint_mid: None,
        tint_to: 0x3b82f6,
    },
];

/// Chrome of the given app slug, falling back to the settings app for unknown slugs.
pub fn app_chrome(slug: &str) -> AppChrome {
    APPS.iter()
        .copied()
        .find(|app| app.slug == slug)
        .unwrap_or_else(|| {
            *APPS
                .iter()
                .find(|app| app.slug == "settings")
                .unwrap_or(&APPS[0])
        })
}

/// Translated name of an application.
pub fn app_title(texts: &UiTexts, app: AppChrome) -> String {
    texts.get(app.title_key).to_string()
}

/// What the user asked the window to do in this frame.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WindowAction {
    /// The close button was pressed, the caller should leave the screen.
    pub close: bool,
    /// The minimize button was pressed, the caller should return to the desktop.
    pub minimize: bool,
    /// The maximize button was pressed. Screens already fill the window, so this is informational.
    pub maximize: bool,
}

/// Draws the application title bar and reports the window button that was pressed.
///
/// The bar is drawn as a top panel, so the module screen that follows it can keep using its own
/// central panel and fills exactly the remaining area.
pub fn app_title_bar(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    app: AppChrome,
) -> WindowAction {
    let mut action = WindowAction::default();
    let bar_frame = egui::Frame::none()
        .fill(theme.palette.surface)
        .stroke(Stroke::new(1.0_f32, theme.palette.border))
        .inner_margin(egui::Margin::symmetric(12.0, 0.0));

    egui::TopBottomPanel::top(Id::new(("socdof-app-title-bar", app.slug)))
        .exact_height(APP_TITLE_BAR_HEIGHT)
        .frame(bar_frame)
        .show(ctx, |ui| {
            let rect = ui.max_rect();
            ui.horizontal_centered(|ui| {
                let (tile, _) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
                ui.painter()
                    .rect(tile, Rounding::same(7.0), theme.accent.base, Stroke::NONE);
                app.icon.draw(
                    ui.painter(),
                    Rect::from_center_size(tile.center(), Vec2::splat(13.0)),
                    theme.palette.accent_on,
                    1.6,
                );
                ui.add_space(2.0);
                ui.label(
                    RichText::new(app_title(texts, app))
                        .size(FONT_BODY)
                        .strong()
                        .color(theme.palette.text),
                );
                // The theme zeroes the item spacing, so the badge needs an explicit gap to read
                // as "Dashboard [DASHBOARD]" instead of running into the title.
                ui.add_space(6.0);
                ui.label(
                    RichText::new(format!("[{}]", app.slug.to_uppercase()))
                        .size(10.0)
                        .monospace()
                        .color(theme.palette.text_muted),
                );
            });

            let mut right = rect.right();
            let close = title_button(
                ui,
                theme,
                focus,
                TitleButton {
                    id: Id::new(("socdof-app-close", app.slug)),
                    center: Pos2::new(right - 14.0, rect.center().y),
                    icon: Icon::Close,
                    label: texts.get("window_close"),
                    hover_fill: Some(theme.palette.danger),
                },
            );
            right -= 30.0;
            let maximize = title_button(
                ui,
                theme,
                focus,
                TitleButton {
                    id: Id::new(("socdof-app-maximize", app.slug)),
                    center: Pos2::new(right - 14.0, rect.center().y),
                    icon: Icon::Maximize,
                    label: texts.get("window_maximize"),
                    hover_fill: None,
                },
            );
            right -= 30.0;
            let minimize = title_button(
                ui,
                theme,
                focus,
                TitleButton {
                    id: Id::new(("socdof-app-minimize", app.slug)),
                    center: Pos2::new(right - 14.0, rect.center().y),
                    icon: Icon::Minimize,
                    label: texts.get("window_minimize"),
                    hover_fill: None,
                },
            );
            right -= 30.0;
            let search = title_button(
                ui,
                theme,
                focus,
                TitleButton {
                    id: Id::new(("socdof-app-search", app.slug)),
                    center: Pos2::new(right - 14.0, rect.center().y),
                    icon: Icon::Search,
                    label: texts.get("titlebar_search"),
                    hover_fill: None,
                },
            );
            if search {
                crate::shell::request_palette(ctx);
            }

            action.close = close;
            action.minimize = minimize;
            action.maximize = maximize;
        });

    action
}

/// Paints the accent border and the active accent line of the window around the screen.
///
/// Call this after the module screen has been drawn, so the frame sits above the content.
pub fn app_frame(ctx: &Context, theme: &Theme) {
    let screen = ctx.screen_rect();
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        Id::new("socdof-app-frame"),
    ));
    painter.rect_stroke(
        screen.shrink(0.5),
        Rounding::same(0.0),
        Stroke::new(1.0_f32, theme.accent.base),
    );
    painter.rect_filled(
        Rect::from_min_size(screen.min, Vec2::new(screen.width(), 2.0)),
        Rounding::same(0.0),
        theme.accent.base,
    );
}

/// Draws the title bar, the module screen and the window frame in one call.
///
/// Returns the requested window action so the caller can leave the screen when it was closed or
/// minimized. The screen itself is drawn by `body`, which keeps its own central panel.
pub fn app_window(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    app: AppChrome,
    body: impl FnOnce(&mut FocusState),
) -> WindowAction {
    let action = app_title_bar(ctx, theme, texts, focus, app);
    body(focus);
    app_frame(ctx, theme);
    action
}

/// Compact toolbar card shared by the app screens.
///
/// The reference draws one flat toolbar per module (`SettingsModule.tsx`, `InvoicesModule.tsx`):
/// a card with 12 points of padding and a single row of controls. Settings puts its app mark,
/// title, section and search inside; Invoices puts its status tabs, search and actions inside. The
/// shell is shared so both screens keep identical radius, border, shadow and padding.
pub fn compact_toolbar<R>(
    ui: &mut Ui,
    theme: &Theme,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    crate::components::card_padded(ui, theme, 12.0, add_contents).inner
}

/// Title, subtitle, icon and optional status chip of a module header.
#[derive(Debug, Clone, Copy)]
pub struct ModuleHeader<'a> {
    /// Application the header belongs to, which supplies the icon.
    pub app: AppChrome,
    /// Translated screen title.
    pub title: &'a str,
    /// Translated one line description.
    pub subtitle: &'a str,
    /// Optional status chip next to the title.
    pub status: Option<(&'a str, Tone)>,
}

/// Draws the header card that every module screen shows above its content.
///
/// It carries the accent icon tile, the translated title, an optional status badge, the subtitle
/// and the back button, which is the same layout the legacy toolbars use.
/// One tab action of a module header, drawn at the right of the title row like the reference.
pub struct HeaderAction<'a> {
    /// Stable widget id, so pointer tests can press the same button.
    pub id: Id,
    /// Caller key reported back when the action is pressed.
    pub key: &'a str,
    /// Translation key of the button label.
    pub label_key: &'a str,
    /// Primary (accent) or secondary (outlined) button, as in the reference.
    pub primary: bool,
}

/// Draws the header card of a module.
pub fn module_header(
    ui: &mut Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    header: ModuleHeader<'_>,
    back: &mut bool,
) -> bool {
    module_header_with_actions(ui, theme, texts, focus, header, back, &[], &mut |_| {})
}

/// Draws the header card with the tab actions of the reference inside the card, next to the back
/// button, instead of a separate row below it.
#[allow(clippy::too_many_arguments)]
pub fn module_header_with_actions(
    ui: &mut Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    header: ModuleHeader<'_>,
    back: &mut bool,
    actions: &[HeaderAction<'_>],
    on_action: &mut dyn FnMut(&str),
) -> bool {
    let ModuleHeader {
        app,
        title,
        subtitle,
        status,
    } = header;
    let mut clicked_back = false;
    // The parity run reads the open screen from this rectangle: `slug|title` is exactly the target
    // the reference shows in its own header after the same click.
    crate::parity::record(
        "header",
        &format!("{}|{}", app.slug, title),
        ui.available_rect_before_wrap(),
    );
    card(ui, theme, |ui| {
        let narrow = ui.available_width() < crate::components::FORM_STACK_WIDTH;
        if narrow {
            // On a 360 px phone the reserved back button left the title ~150 px; "Benutzerkonto"
            // and the admin badges then painted under the button. The header stacks instead.
            // The card keeps the full panel width: without the minimum it shrank to the length of
            // the title and left an empty band to the right whenever the subtitle was short.
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                let (tile, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
                ui.painter().rect(
                    tile,
                    Rounding::same(14.0),
                    theme.accent.light,
                    Stroke::new(1.0_f32, with_alpha(theme.accent.base, 40)),
                );
                app.icon.draw(
                    ui.painter(),
                    Rect::from_center_size(tile.center(), Vec2::splat(22.0)),
                    theme.accent_text(),
                    1.7,
                );
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(title)
                                    .size(22.0)
                                    .strong()
                                    .color(theme.palette.text),
                            )
                            .wrap(true),
                        );
                        if let Some((label, tone)) = status {
                            badge(ui, theme, label, tone);
                        }
                    });
                    ui.add(
                        egui::Label::new(
                            RichText::new(subtitle)
                                .size(FONT_SMALL)
                                .color(theme.palette.text_muted),
                        )
                        .wrap(true),
                    );
                });
            });
            ui.horizontal_wrapped(|ui| {
                for action in actions {
                    let variant = if action.primary {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Secondary
                    };
                    if button_with_id(
                        ui,
                        theme,
                        focus,
                        action.id,
                        texts.get(action.label_key),
                        variant,
                    )
                    .activated
                    {
                        on_action(action.key);
                    }
                }
            });
            let activated = button(
                ui,
                theme,
                focus,
                texts.get("module_back"),
                ButtonVariant::Secondary,
            );
            crate::parity::record("back", app.slug, activated.response.rect);
            if activated.activated {
                clicked_back = true;
            }
        } else {
            ui.horizontal(|ui| {
                let (tile, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
                ui.painter().rect(
                    tile,
                    Rounding::same(14.0),
                    theme.accent.light,
                    Stroke::new(1.0_f32, with_alpha(theme.accent.base, 40)),
                );
                app.icon.draw(
                    ui.painter(),
                    Rect::from_center_size(tile.center(), Vec2::splat(22.0)),
                    theme.accent_text(),
                    1.7,
                );
                ui.add_space(4.0);
                // The text column keeps exactly the space the Back button needs. Inside a plain
                // horizontal row the label saw an unbounded width, did not wrap, and ran under the
                // button and out of the card on a narrow window; a guessed reserve would also wrap
                // subtitles that still fit.
                let back_label = texts.get("module_back");
                let back_galley = ui.painter().layout_no_wrap(
                    back_label.to_owned(),
                    egui::FontId::proportional(crate::tokens::FONT_BODY),
                    theme.palette.text,
                );
                let mut reserve = back_galley.size().x + 28.0 + 8.0;
                for action in actions {
                    let galley = ui.painter().layout_no_wrap(
                        texts.get(action.label_key).to_owned(),
                        egui::FontId::proportional(crate::tokens::FONT_BODY),
                        theme.palette.text,
                    );
                    reserve += galley.size().x + 28.0 + 8.0;
                }
                let text_width = (ui.available_width() - reserve).max(120.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(text_width, 0.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(title)
                                    .size(22.0)
                                    .strong()
                                    .color(theme.palette.text),
                            );
                            if let Some((label, tone)) = status {
                                badge(ui, theme, label, tone);
                            }
                        });
                        ui.add(
                            egui::Label::new(
                                RichText::new(subtitle)
                                    .size(FONT_SMALL)
                                    .color(theme.palette.text_muted),
                            )
                            .wrap(true),
                        );
                    },
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let activated = button(
                        ui,
                        theme,
                        focus,
                        texts.get("module_back"),
                        ButtonVariant::Secondary,
                    );
                    crate::parity::record("back", app.slug, activated.response.rect);
                    if activated.activated {
                        clicked_back = true;
                    }
                    for action in actions.iter().rev() {
                        let variant = if action.primary {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Secondary
                        };
                        if button_with_id(
                            ui,
                            theme,
                            focus,
                            action.id,
                            texts.get(action.label_key),
                            variant,
                        )
                        .activated
                        {
                            on_action(action.key);
                        }
                    }
                });
            });
        }
    });
    if clicked_back {
        *back = true;
    }
    clicked_back
}

/// Draws one window button of the title bar at a fixed position.
/// One window button of the title bar.
struct TitleButton<'a> {
    id: Id,
    center: Pos2,
    icon: Icon,
    label: &'a str,
    hover_fill: Option<egui::Color32>,
}

fn title_button(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    button: TitleButton<'_>,
) -> bool {
    let TitleButton {
        id,
        center,
        icon,
        label,
        hover_fill,
    } = button;
    let rect = Rect::from_center_size(center, Vec2::splat(26.0));
    let focused = focus.register(id);
    let response = ui.interact(rect, id, Sense::click());
    if response.clicked() {
        focus.set_focus(Some(id));
    }
    let activated = response.clicked() || focus.activate(id);
    let hovered = response.hovered() || focused;
    let t = if activated {
        1.0
    } else {
        crate::motion::hover_t(ui.ctx(), id, hovered)
    };
    let target_fill = hover_fill.unwrap_or(theme.accent.light);
    if t > 0.0 {
        ui.painter().rect(
            rect,
            Rounding::same(7.0),
            crate::motion::mix(egui::Color32::TRANSPARENT, target_fill, t),
            Stroke::NONE,
        );
    }
    let target_color = if hover_fill.is_some() {
        crate::theme::contrast_text(target_fill)
    } else {
        theme.accent_text()
    };
    let color = crate::motion::mix(theme.palette.text_muted, target_color, t);
    icon.draw(
        ui.painter(),
        Rect::from_center_size(rect.center(), Vec2::splat(13.0)),
        color,
        1.5,
    );
    if focused {
        focus.ring(ui, theme, rect);
    }
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, label));
    activated
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_app_has_a_title_key_and_a_slug() {
        for app in APPS {
            assert!(!app.slug.is_empty());
            assert!(app.title_key.starts_with("app_"));
        }
    }

    #[test]
    fn unknown_slugs_fall_back_to_settings() {
        assert_eq!(app_chrome("no-such-app").slug, "settings");
        assert_eq!(app_chrome("pos").icon, Icon::Bag);
    }
}
