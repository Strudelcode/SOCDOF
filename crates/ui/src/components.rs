//! Component kit for the Rust UI.
//!
//! Every control is drawn from the design tokens instead of the egui defaults, so the Rust screens
//! and the legacy screens share one visual language. The kit is deliberately free of business
//! logic: labels and values come from the caller.
//!
//! All interactive controls take a [`FocusState`], register themselves in reading order and draw
//! their focus ring from the accent tokens. Mouse and keyboard share one activation path: pressing
//! Enter or Space on a focused control reports the same activation as a click.

use egui::{
    Align2, Color32, Context, FontId, Id, InnerResponse, Pos2, Rect, Response, RichText, Rounding,
    Sense, Stroke, TextEdit, Ui, Vec2, WidgetInfo, WidgetType,
};

use crate::focus::FocusState;
use crate::icons::Icon;
use crate::theme::Theme;
use crate::tokens::{
    adjust, shadow_layers, with_alpha, ShadowStrength, CARD_PADDING, CONTROL_HEIGHT, FIELD_HEIGHT,
    FIELD_PADDING, FONT_BODY, FONT_SMALL, RADIUS_CARD, RADIUS_CONTROL, RADIUS_DIALOG,
};

/// Visual weight of a button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    /// Filled with the accent color. One per screen area.
    Primary,
    /// Surface with a hairline border.
    Secondary,
    /// Text only until hovered.
    Ghost,
    /// Filled with the destructive color.
    Danger,
    /// Filled with the warning color, for the secondary high emphasis action of a module.
    Warning,
}

/// Semantic color of a badge or toast.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// Draft, disabled or informational.
    Neutral,
    /// Completed or paid.
    Success,
    /// Open or due soon.
    Warning,
    /// Overdue or destructive.
    Danger,
    /// New or highlighted.
    Accent,
}

impl Tone {
    /// Foreground color of the tone in the given theme.
    pub fn color(self, theme: &Theme) -> Color32 {
        match self {
            Tone::Neutral => theme.palette.text_muted,
            Tone::Success => theme.palette.success,
            Tone::Warning => theme.palette.warning,
            Tone::Danger => theme.palette.danger,
            Tone::Accent => theme.accent_text(),
        }
    }
}

/// Result of a control: the egui response plus whether it was activated by mouse or keyboard.
#[derive(Debug)]
pub struct Activated {
    /// Raw egui response, for hover text and layout.
    pub response: Response,
    /// Whether the control was clicked or activated with Enter/Space.
    pub activated: bool,
}

impl Activated {
    /// Adds a tooltip without losing the activation state.
    pub fn on_hover_text(mut self, text: impl Into<egui::WidgetText>) -> Self {
        self.response = self.response.on_hover_text(text);
        self
    }
}

/// State of a custom-drawn control that runs on the shared hover, focus and keyboard tracks.
///
/// Use it for painted rows, tiles, chips and icon controls that cannot use [`button`] directly.
/// The caller draws its own surface with `hover_t` and calls [`FocusState::ring`] when `focused` is
/// true; pointer and keyboard activation both arrive in `activated`.
#[derive(Debug)]
pub struct CustomControl {
    /// Raw egui response, for hover text and layout.
    pub response: Response,
    /// Whether the control was clicked or activated with Enter/Space.
    pub activated: bool,
    /// Whether the control currently owns keyboard focus.
    pub focused: bool,
    /// Current hover/focus blend in `0..=1`, driven by the shared motion timing.
    pub hover_t: f32,
}

/// Draws a custom control and returns its shared interaction state.
pub fn custom_control(
    ui: &mut Ui,
    focus: &mut FocusState,
    id: Id,
    rect: Rect,
    sense: Sense,
) -> CustomControl {
    let focused = focus.register(id);
    let response = ui.interact(rect, id, sense);
    if response.clicked() {
        focus.set_focus(Some(id));
    }
    let activated = response.clicked() || focus.activate(id);
    let hover_t = crate::motion::hover_t(ui.ctx(), id, response.hovered() || focused);
    CustomControl {
        response,
        activated,
        focused,
        hover_t,
    }
}

/// Draws a button and returns its response.
pub fn button(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    label: &str,
    variant: ButtonVariant,
) -> Activated {
    let id = ui.next_auto_id();
    button_with_id(ui, theme, focus, id, label, variant)
}

/// Draws a button under a caller-chosen id, so pointer tests can address it.
pub fn button_with_id(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    id: Id,
    label: &str,
    variant: ButtonVariant,
) -> Activated {
    let focused = focus.register(id);
    let (fill, stroke, text) = match variant {
        ButtonVariant::Primary => (theme.accent.base, Stroke::NONE, theme.palette.accent_on),
        ButtonVariant::Danger => (
            theme.palette.danger,
            Stroke::NONE,
            crate::theme::contrast_text(theme.palette.danger),
        ),
        ButtonVariant::Warning => (
            theme.palette.warning,
            Stroke::NONE,
            crate::theme::contrast_text(theme.palette.warning),
        ),
        ButtonVariant::Secondary => (
            theme.palette.surface,
            Stroke::new(1.0_f32, theme.palette.border),
            theme.palette.text,
        ),
        ButtonVariant::Ghost => (Color32::TRANSPARENT, Stroke::NONE, theme.palette.text),
    };

    let galley =
        ui.painter()
            .layout_no_wrap(label.to_owned(), FontId::proportional(FONT_BODY), text);
    let size = Vec2::new(galley.size().x + 28.0, CONTROL_HEIGHT);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let response = ui.interact(rect, id, Sense::click());
    if response.clicked() {
        focus.set_focus(Some(id));
    }
    let keyboard = focus.activate(id);
    let activated = response.clicked() || keyboard;

    let (fill, stroke) = if !ui.is_enabled() {
        (with_alpha(theme.palette.text_muted, 12), Stroke::NONE)
    } else if activated {
        match variant {
            ButtonVariant::Primary => (theme.accent.hover, stroke),
            ButtonVariant::Danger => (adjust(theme.palette.danger, -20), stroke),
            ButtonVariant::Warning => (adjust(theme.palette.warning, -20), stroke),
            ButtonVariant::Secondary => {
                (theme.accent.light, Stroke::new(1.0_f32, theme.accent.base))
            }
            ButtonVariant::Ghost => (theme.accent.light, stroke),
        }
    } else {
        let (hover_fill, hover_stroke) = match variant {
            ButtonVariant::Primary => (theme.accent.hover, stroke),
            ButtonVariant::Danger => (adjust(theme.palette.danger, -20), stroke),
            ButtonVariant::Warning => (theme.palette.warning, stroke),
            ButtonVariant::Secondary => (
                theme.accent.light,
                Stroke::new(1.0_f32, theme.accent.border),
            ),
            ButtonVariant::Ghost => (theme.accent.light, stroke),
        };
        let t = crate::motion::hover_t(ui.ctx(), id, response.hovered() || focused);
        (
            crate::motion::mix(fill, hover_fill, t),
            Stroke::new(
                stroke.width,
                crate::motion::mix(stroke.color, hover_stroke.color, t),
            ),
        )
    };

    let painter = ui.painter();
    painter.rect(rect, Rounding::same(RADIUS_CONTROL), fill, stroke);
    painter.galley(rect.center() - galley.size() / 2.0, galley, text);
    if focused {
        focus.ring(ui, theme, rect);
    }
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, label));
    Activated {
        response,
        activated,
    }
}

/// Draws an icon-only button with a tooltip and an accessible label.
pub fn icon_button(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    icon: Icon,
    label: &str,
) -> Activated {
    let id = ui.next_auto_id();
    icon_button_with_id(ui, theme, focus, id, icon, label)
}

/// Draws an icon button under a caller-chosen id, so pointer tests can address it.
pub fn icon_button_with_id(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    id: Id,
    icon: Icon,
    label: &str,
) -> Activated {
    let focused = focus.register(id);
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(CONTROL_HEIGHT), Sense::hover());
    let response = ui.interact(rect, id, Sense::click());
    if response.clicked() {
        focus.set_focus(Some(id));
    }
    let keyboard = focus.activate(id);
    let activated = response.clicked() || keyboard;
    let t = if activated {
        1.0
    } else {
        crate::motion::hover_t(ui.ctx(), id, response.hovered() || focused)
    };
    let fill = crate::motion::mix(Color32::TRANSPARENT, theme.accent.light, t);
    if t > 0.0 {
        ui.painter()
            .rect(rect, Rounding::same(RADIUS_CONTROL), fill, Stroke::NONE);
    }
    let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(18.0));
    let color = crate::motion::mix(theme.palette.text, theme.accent_text(), t);
    icon.draw(ui.painter(), icon_rect, color, 1.6);
    if focused {
        focus.ring(ui, theme, rect);
    }
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, label));
    let result = Activated {
        response,
        activated,
    };
    if label.is_empty() {
        result
    } else {
        result.on_hover_text(label)
    }
}

/// Paints the soft drop shadow of a surface below it, widest layer first.
pub fn shadow(
    painter: &egui::Painter,
    theme: &Theme,
    rect: Rect,
    rounding: f32,
    strength: ShadowStrength,
) {
    for layer in shadow_layers(rect, rounding, strength, theme.accent.base) {
        painter.rect_filled(layer.rect, Rounding::same(layer.rounding), layer.color);
    }
}

/// Draws a card with the shared surface, border, padding and soft shadow.
pub fn card<R>(
    ui: &mut Ui,
    theme: &Theme,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    card_padded(ui, theme, CARD_PADDING, add_contents)
}

/// A card with an explicit inner padding. The settings sections measure 24 pt (`p-4 sm:p-6` of
/// `SettingsModule.tsx`), while tiles and small panels keep the 16 pt default.
pub fn card_padded<R>(
    ui: &mut Ui,
    theme: &Theme,
    padding: f32,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    // The shadow belongs below the frame, but its rectangle is only known once the frame was laid
    // out. Reserve a paint slot first and fill it when the card size is final.
    let slot = ui.painter().add(egui::Shape::Noop);
    let response = egui::Frame::none()
        .fill(theme.palette.surface)
        .stroke(Stroke::new(1.0_f32, theme.palette.border))
        .rounding(Rounding::same(RADIUS_CARD))
        .inner_margin(egui::Margin::same(padding))
        .show(ui, add_contents);
    // A neutral shadow keeps the card edge calm; an accent coloured one turns every card into a
    // violet halo, which the reference design does not have.
    let shapes: Vec<egui::Shape> = shadow_layers(
        response.response.rect,
        RADIUS_CARD,
        ShadowStrength::Card,
        Color32::BLACK,
    )
    .into_iter()
    .map(|layer| egui::Shape::rect_filled(layer.rect, Rounding::same(layer.rounding), layer.color))
    .collect();
    ui.painter().set(slot, egui::Shape::Vec(shapes));
    response
}

/// Draws KPI cards in explicit, width-aware rows (four columns on wide windows, two below 900 px).
///
/// A plain wrapped row hands the last card whatever strip is left over and squeezes its label into
/// a single-character column at narrow widths, so the rows are laid out explicitly.
pub fn kpi_cards(ui: &mut Ui, theme: &Theme, entries: &[(String, String)]) {
    // German KPI labels are single compound words ("Kilometerpauschale") that cannot wrap, so a
    // two-column row needs more than the phone panel offers. Below the stacking width each card
    // takes a full row and its label stays readable.
    let columns = if ui.available_width() >= 900.0 {
        4
    } else if ui.available_width() >= FORM_STACK_WIDTH {
        2
    } else {
        1
    };
    kpi_cards_columns(ui, theme, entries, columns);
}

/// Draws KPI cards in rows of `columns` cards, for screens whose count does not fit four per row.
///
/// Six KPIs in a four-column grid left a row of two cards next to a wide gap; a three-column grid
/// gives two even rows instead.
pub fn kpi_cards_columns(ui: &mut Ui, theme: &Theme, entries: &[(String, String)], columns: usize) {
    let columns = if ui.available_width() < FORM_STACK_WIDTH {
        1
    } else {
        columns.clamp(1, 6)
    };
    // `horizontal` already inserts `item_spacing` between the cards; counting it twice made the row
    // wider than the panel (four cards + three gaps overflowed by 24 px at 1000 px).
    //
    // The slot is the width a card occupies in the row. The card frame adds `CARD_PADDING` on both
    // sides on top of the content width, so the content has to be that much narrower — otherwise
    // the two phone columns plus their frames grew the panel from 432 to 448 px.
    let gap = ui.spacing().item_spacing.x;
    let slot_width =
        ((ui.available_width() - gap * (columns as f32 - 1.0)) / columns as f32).max(120.0);
    let card_width = (slot_width - 2.0 * CARD_PADDING).max(96.0);
    for row in entries.chunks(columns) {
        ui.horizontal(|ui| {
            for (label, value) in row {
                let shown = crate::motion::count_text(
                    ui.ctx(),
                    Id::new(("kpi-count", label.as_str())),
                    value,
                    crate::motion::COUNT_SECONDS,
                );
                ui.scope(|ui| {
                    // The frame paints around its content, so the content itself has to carry the
                    // minimum width; a minimum on the outer scope only pads the row afterwards and
                    // left cards of different widths that still grew past the panel.
                    card(ui, theme, |ui| {
                        ui.set_min_width(card_width);
                        ui.set_max_width(card_width);
                        // Label and value on one line, like the reference stat pills. The
                        // fixed-width inner ui keeps every card at the same slot width: a
                        // content-sized row let long values grow their card past the slot.
                        ui.allocate_ui_with_layout(
                            egui::vec2(card_width, 24.0),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                ui.set_min_width(card_width);
                                ui.set_max_width(card_width);
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(label)
                                            .size(FONT_SMALL)
                                            .color(theme.palette.text_muted),
                                    )
                                    .truncate(true),
                                );
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(shown)
                                            .size(18.0)
                                            .strong()
                                            .color(theme.palette.text),
                                    )
                                    .truncate(true),
                                );
                            },
                        );
                    });
                });
            }
        });
        ui.add_space(gap);
    }
}

/// Draws a rounded progress bar whose fill grows with `progress` (`0.0` .. `1.0`).
///
/// The numeric value is always shown by the caller at its final value; only the painted share
/// grows, so the animation never changes the reported number.
pub fn animated_bar(ui: &mut Ui, theme: &Theme, ratio: f32, progress: f32, height: f32) {
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), height),
        egui::Sense::hover(),
    );
    let rounding = Rounding::same(height / 2.0);
    ui.painter()
        .rect_filled(rect, rounding, theme.palette.surface_muted);
    let filled = rect.width() * ratio.clamp(0.0, 1.0) * progress.clamp(0.0, 1.0);
    if filled > 0.0 {
        let bar = Rect::from_min_size(rect.min, egui::vec2(filled, height));
        ui.painter()
            .rect_filled(bar, rounding, Tone::Accent.color(theme));
    }
}

/// Height of one row of a virtualised table, including its padding.
pub const TABLE_ROW_HEIGHT: f32 = 36.0;

/// Splits `total` into the given fractions, keeping `gap` pixels between the columns.
pub fn table_columns(total: f32, fractions: &[f32], gap: f32) -> Vec<f32> {
    let gaps = gap * fractions.len().saturating_sub(1) as f32;
    let usable = (total - gaps).max(0.0);
    fractions
        .iter()
        .map(|fraction| (usable * fraction).max(48.0))
        .collect()
}

/// Lays out one fixed-size cell of a virtualised table row.
pub fn table_cell<R>(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    // A plain `allocate_ui_with_layout` shrinks to the content, which would let every row find its
    // own column positions. The explicit rect keeps header and rows on the same grid.
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(width, TABLE_ROW_HEIGHT), egui::Sense::hover());
    let mut cell = ui.child_ui(rect, egui::Layout::left_to_right(egui::Align::Center));
    add(&mut cell)
}

/// Glyph for a dish or product tile whose stored icon is an emoji.
///
/// The catalogue keeps emoji in `emoji` and `image_emoji`, but the bundled font has no emoji set:
/// printing them drew an empty box (`□`) in the tiles. A plain ASCII icon is kept, everything else
/// becomes the first letter of the name.
pub fn tile_glyph(stored: &str, name: &str) -> String {
    let stored = stored.trim();
    if !stored.is_empty() && stored.chars().all(|glyph| glyph.is_ascii_alphanumeric()) {
        return stored.to_string();
    }
    name.chars()
        .next()
        .map(|first| first.to_uppercase().to_string())
        .unwrap_or_else(|| "•".to_string())
}

/// Draws a compact status badge.
pub fn badge(ui: &mut Ui, theme: &Theme, label: &str, tone: Tone) -> Response {
    let color = tone.color(theme);
    // Long messages (validation errors, import summaries) used to grow the pill past the panel:
    // the text wraps at the width that is left, and the pill grows in height instead.
    let text_width = (ui.available_width() - 20.0).max(24.0);
    let font = FontId::proportional(FONT_SMALL);
    let single = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), color);
    // Short badges keep their single-line pill; only a label that does not fit wraps, so wide
    // layouts and every existing golden stay byte-identical.
    let narrow = ui.ctx().screen_rect().width() < FORM_STACK_WIDTH;
    let wrapped = narrow && single.size().x > text_width;
    let galley = if wrapped {
        ui.painter()
            .layout(label.to_owned(), font, color, text_width)
    } else {
        single
    };
    let height = if wrapped {
        (galley.size().y + 12.0).max(22.0)
    } else {
        22.0
    };
    let size = Vec2::new(galley.size().x + 20.0, height);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());

    let painter = ui.painter();
    painter.rect(
        rect,
        Rounding::same(11.0),
        with_alpha(color, 14),
        Stroke::NONE,
    );
    painter.galley(rect.center() - galley.size() / 2.0, galley, color);
    response
}

/// Draws a compact clickable state pill, used for on/off flags such as dish availability.
pub fn toggle_pill(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    id: Id,
    label: &str,
    on: bool,
) -> Activated {
    let focused = focus.register(id);
    let color = if on {
        theme.palette.success
    } else {
        theme.palette.text_muted
    };
    let galley =
        ui.painter()
            .layout_no_wrap(label.to_owned(), FontId::proportional(FONT_SMALL), color);
    let size = Vec2::new(galley.size().x + 22.0, 26.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let response = ui.interact(rect, id, Sense::click());
    if response.clicked() {
        focus.set_focus(Some(id));
    }
    let keyboard = focus.activate(id);
    let activated = response.clicked() || keyboard;
    // A soft fill with an outline keeps the label readable on both appearances; a strong tint
    // swallowed the bright success text on the dark surfaces.
    let fill = if on {
        with_alpha(theme.palette.success, 10)
    } else {
        with_alpha(theme.palette.text_muted, 6)
    };
    let outline = if on { 55 } else { 30 };
    let stroke = if response.hovered() || focused || activated {
        Stroke::new(1.0_f32, with_alpha(color, (outline + 35).min(100)))
    } else {
        Stroke::new(1.0_f32, with_alpha(color, outline))
    };
    // Rounding below half the height: an exact stadium outline leaves a hairline through the
    // middle of the tessellated path on the offscreen rasteriser.
    let painter = ui.painter();
    painter.rect(rect, Rounding::same(size.y / 2.0 - 2.0), fill, stroke);
    painter.galley(rect.center() - galley.size() / 2.0, galley, color);
    if focused {
        focus.ring(ui, theme, rect);
    }
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, label));
    Activated {
        response,
        activated,
    }
}

/// Draws a segmented tab bar and reports whether the selection changed.
pub fn tabs(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    labels: &[&str],
    selected: &mut usize,
) -> bool {
    let mut changed = false;
    // A tab row that cannot fit keeps the remaining tabs on a second line instead of pushing
    // them past the right edge of the window.
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (index, label) in labels.iter().enumerate() {
            let variant = if index == *selected {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Ghost
            };
            if button(ui, theme, focus, label, variant).activated && index != *selected {
                *selected = index;
                changed = true;
            }
        }
    });
    changed
}

/// Draws a single line search field that fills the available width.
pub fn search_field(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    value: &mut String,
    hint: &str,
) -> Activated {
    search_field_reserved(ui, theme, focus, value, hint, 0.0)
}

/// Panel width below which a module toolbar splits into a search line and an action line.
///
/// A single row only fits while the search field keeps a usable width next to the actions; the
/// narrowest supported panel (432 points) leaves about 384 points, so the two-row layout applies
/// there and every action keeps its full label.
pub const TOOLBAR_STACK_WIDTH: f32 = 560.0;

/// Width below which a form row stacks its fields instead of placing them side by side.
///
/// The labelled text fields of the entry forms grow to the available width, so a row of quantity,
/// price, tax and the remove button only fits while all four have room. Below this width each field
/// takes its own row instead of squeezing the price and tax columns out of the panel. The value is
/// the reference's `sm` breakpoint (640 pt): its form grids switch from `grid-cols-1` to
/// `sm:grid-cols-2` there (`SettingsModule.tsx:2077`), so every wider row keeps two columns and
/// every narrower one stacks.
pub const FORM_STACK_WIDTH: f32 = crate::tokens::SETTINGS_FIELD_STACK;

/// Narrowest usable column of a horizontal form row.
pub const MIN_FORM_COLUMN_WIDTH: f32 = 120.0;

/// Widths of the field columns of a horizontal form row.
///
/// A labelled text field fills whatever width it is given, so a row of fields needs explicit widths:
/// the trailing action keeps its room and every column keeps at least [`MIN_FORM_COLUMN_WIDTH`].
pub fn form_column_widths(
    available: f32,
    spacing: f32,
    columns: usize,
    action_width: f32,
) -> Vec<f32> {
    // Twelve points of slack: field borders and rounding otherwise push the last column of the row
    // onto the next line, which staggers the labels.
    let room = available - action_width - spacing * columns as f32 - 12.0;
    let width = (room / columns as f32).max(MIN_FORM_COLUMN_WIDTH);
    vec![width; columns]
}

/// Widths of the field columns of a horizontal form row, measured in `ui`.
pub fn form_columns(ui: &egui::Ui, columns: usize, action_width: f32) -> Vec<f32> {
    form_column_widths(
        ui.available_width(),
        ui.spacing().item_spacing.x,
        columns,
        action_width,
    )
}

/// Draws a module toolbar: the search field and the actions next to it.
///
/// On a wide panel the search field shares the row with the actions (`reserve` points stay free for
/// them, exactly like before). On a narrow panel the field takes its own line and the actions wrap
/// below it, so no control or label is pushed out of the panel.
pub fn toolbar<R>(
    ui: &mut Ui,
    focus: &mut FocusState,
    reserve: f32,
    search: impl FnOnce(&mut Ui, &mut FocusState, f32),
    actions: impl FnOnce(&mut Ui, &mut FocusState) -> R,
) -> R {
    if ui.available_width() < TOOLBAR_STACK_WIDTH {
        search(ui, focus, 0.0);
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| actions(ui, focus)).inner
    } else {
        let mut result = None;
        ui.horizontal_wrapped(|ui| {
            search(ui, focus, reserve);
            result = Some(actions(ui, focus));
        });
        result.expect("toolbar actions ran")
    }
}

/// Draws a single line search field that leaves `reserve` points for the controls next to it.
///
/// Module toolbars place a primary action to the right of the search field; without the reservation
/// the infinite width of the field pushes that action out of the window.
pub fn search_field_reserved(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    value: &mut String,
    hint: &str,
    reserve: f32,
) -> Activated {
    let width = (ui.available_width() - reserve).max(160.0);
    // Same height and inner padding as every labelled field so the search rows line up with the
    // form rows they sit above.
    let response = ui.add_sized(
        Vec2::new(width, FIELD_HEIGHT),
        TextEdit::singleline(value)
            .hint_text(RichText::new(hint).color(theme.palette.text_muted))
            .margin(FIELD_PADDING)
            .desired_width(f32::INFINITY)
            .text_color(theme.palette.text),
    );
    focus_text_edit(ui, theme, focus, &response, hint);
    Activated {
        response,
        activated: false,
    }
}

/// Registers a text edit with the focus system and forwards the egui focus while it is active.
fn focus_text_edit(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    response: &Response,
    label: &str,
) {
    let focused = focus.register(response.id);
    if response.clicked() {
        focus.set_focus(Some(response.id));
    }
    if focused {
        ui.memory_mut(|memory| memory.request_focus(response.id));
    } else {
        ui.memory_mut(|memory| memory.surrender_focus(response.id));
    }
    if focused {
        focus.ring(ui, theme, response.rect);
    }
    response.widget_info(|| WidgetInfo::labeled(WidgetType::TextEdit, label));
}

/// Draws a centered empty state.
pub fn empty_state(ui: &mut Ui, theme: &Theme, title: &str, hint: &str) {
    // A toolbar row that is wider than the panel (see the open toolbar decision in
    // NEXT_STEPS_AI.md) grows the parent's minimum width. Without the clamp the card would then be
    // painted wider than the viewport and the hint would be cut off at the right edge.
    // `clip_rect` is the viewport, so subtract the current left inset (frame padding included) and
    // the right padding of the card to stay inside the panel.
    let limit = ui.clip_rect().right() - ui.cursor().min.x - 2.0 * CARD_PADDING;
    ui.set_max_width(ui.available_width().min(limit.max(160.0)));
    ui.vertical_centered(|ui| {
        ui.add_space(12.0);
        ui.label(
            RichText::new("∅")
                .size(28.0)
                .color(with_alpha(theme.palette.text_muted, 60)),
        );
        ui.label(RichText::new(title).strong());
        ui.label(
            RichText::new(hint)
                .size(FONT_SMALL)
                .color(theme.palette.text_muted),
        );
        ui.add_space(12.0);
    });
}

/// Draws a centered empty state with one action button and returns its activation.
///
/// Use this when the tab has a clear way out: create the first entry, or reset the active filter.
pub fn empty_state_action(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    title: &str,
    hint: &str,
    action: &str,
) -> Activated {
    let limit = ui.clip_rect().right() - ui.cursor().min.x - 2.0 * CARD_PADDING;
    ui.set_max_width(ui.available_width().min(limit.max(160.0)));
    // A reset action swaps the empty state to the create action at the same spot. Give both
    // buttons distinct ids so the release of the reset click cannot trigger the new button.
    let action_id = ui.make_persistent_id(("empty-state-action", title, action));
    let mut hit = None;
    ui.vertical_centered(|ui| {
        ui.add_space(12.0);
        ui.label(
            RichText::new("∅")
                .size(28.0)
                .color(with_alpha(theme.palette.text_muted, 60)),
        );
        ui.label(RichText::new(title).strong());
        ui.label(
            RichText::new(hint)
                .size(FONT_SMALL)
                .color(theme.palette.text_muted),
        );
        ui.add_space(8.0);
        hit = Some(button_with_id(
            ui,
            theme,
            focus,
            action_id,
            action,
            ButtonVariant::Primary,
        ));
        ui.add_space(12.0);
    });
    hit.expect("empty state action button")
}

/// Sort state of a table, kept by the caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SortState {
    /// Sorted column index, `None` for insertion order.
    pub column: Option<usize>,
    /// Whether the sort is ascending.
    pub ascending: bool,
}

impl Default for SortState {
    fn default() -> Self {
        Self {
            column: None,
            ascending: true,
        }
    }
}

impl SortState {
    /// Sorts by a column: the first click sorts ascending, the next click flips the direction.
    pub fn toggle(&mut self, column: usize) {
        if self.column == Some(column) {
            self.ascending = !self.ascending;
        } else {
            self.column = Some(column);
            self.ascending = true;
        }
    }

    /// Arrow shown in a sortable header.
    pub fn indicator(&self, column: usize) -> &'static str {
        match self.column {
            Some(active) if active == column => {
                if self.ascending {
                    "▲"
                } else {
                    "▼"
                }
            }
            _ => "",
        }
    }
}

/// Draws a clickable table header cell.
pub fn sort_header(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    label: &str,
    column: usize,
    sort: &mut SortState,
) -> Response {
    let text = if sort.column == Some(column) {
        format!("{label} {}", sort.indicator(column))
    } else {
        label.to_string()
    };
    let variant = if sort.column == Some(column) {
        ButtonVariant::Secondary
    } else {
        ButtonVariant::Ghost
    };
    let hit = button(ui, theme, focus, &text, variant);
    if hit.activated {
        sort.toggle(column);
    }
    hit.response
}

/// Draws a modal dialog while `open` is true.
///
/// The window close button clears `open`. The content closure returns `true` when it wants the
/// dialog to close, for example after a confirm button was clicked. The function returns whether
/// the dialog is still open and writes that back to `open`.
pub fn modal(
    ctx: &Context,
    theme: &Theme,
    open: &mut bool,
    title: &str,
    add_contents: impl FnOnce(&mut Ui) -> bool,
) -> bool {
    let mut visible = *open;
    if !visible {
        crate::motion::forget(ctx, Id::new(("socdof-modal-appear", title)));
        return false;
    }
    let appear = crate::motion::appear(
        ctx,
        Id::new(("socdof-modal-appear", title)),
        crate::motion::DIALOG_SECONDS,
    );
    modal_scrim_fade(ctx, appear);
    let response = egui::Window::new(title)
        .open(&mut visible)
        .collapsible(false)
        .resizable(false)
        // Confirmation bodies are one long sentence; without a limit the auto-sized window grew
        // to 363 px on a 360 px screen and its left edge left the panel.
        .max_width((ctx.screen_rect().width() - 24.0).max(240.0))
        .anchor(Align2::CENTER_CENTER, Vec2::new(0.0, (1.0 - appear) * 8.0))
        .frame(
            egui::Frame::none()
                .fill(theme.palette.surface)
                .stroke(Stroke::new(1.0_f32, theme.palette.border))
                .rounding(Rounding::same(RADIUS_DIALOG))
                .inner_margin(egui::Margin::same(CARD_PADDING)),
        )
        .show(ctx, |ui| {
            ui.set_opacity(appear);
            if ctx.screen_rect().width() < FORM_STACK_WIDTH {
                // The window's own auto-size ignored `max_width` for a long confirmation body; a
                // constrained content width makes the label wrap inside the frame instead.
                ui.set_max_width((ctx.screen_rect().width() - 48.0).max(240.0));
            }
            add_contents(ui)
        });
    let close_requested = response.and_then(|inner| inner.inner).unwrap_or(false);
    let still_open = visible && !close_requested;
    *open = still_open;
    if !still_open {
        crate::motion::forget(ctx, Id::new(("socdof-modal-appear", title)));
    }
    still_open
}

/// Modal dialog of a module window, painted above the desktop window layer.
///
/// Module windows live in `egui::Order::Foreground`, while [`modal`] is an `egui::Window` in
/// `Order::Middle` and ends up behind the window that opened it. This variant keeps the dialog
/// card look, takes a maximum width and scrolls its body when the content is taller than the
/// screen.
pub fn modal_foreground(
    ctx: &Context,
    theme: &Theme,
    open: &mut bool,
    title: &str,
    max_width: f32,
    add_contents: impl FnOnce(&mut Ui) -> bool,
) -> bool {
    let exit_id = Id::new(("socdof-dialog-exit", title));
    let mut closing = crate::motion::exit_remaining(ctx, exit_id);
    if closing == Some(0.0) {
        crate::motion::forget_dialog_exit(ctx, title);
        *open = false;
        return false;
    }
    if closing.is_none() && !*open {
        crate::motion::forget_dialog_exit(ctx, title);
        return false;
    }
    let screen = ctx.screen_rect();
    let width = (screen.width() - 48.0).clamp(240.0, max_width.max(240.0));
    // Entrance: a short fade plus a small upward slide. Input is not delayed: scrim and card are
    // interactive on the first frame, Escape and clicks work while the fade still runs.
    // Exit: the card fades out while sliding a little downward. While it closes, the card is
    // disabled (clicks do nothing) and the caller keeps its state until the fade has finished.
    let interactive = closing.is_none();
    let appear = if interactive {
        crate::motion::appear_dialog(ctx, title)
    } else {
        1.0
    };
    let progress = closing.unwrap_or(appear);
    let slide = if interactive {
        -((1.0 - appear) * 10.0)
    } else {
        (1.0 - progress) * 10.0
    };
    let scrim_alpha = (150.0 * progress).round().clamp(0.0, 255.0) as u8;
    // The scrim is unique per dialog and always shown and hidden together with its card.
    // A shared scrim id let egui's stable layer sort move the scrim above a reopened dialog:
    // while a dialog was hidden it lost its "on top" mark, sorted before the shared scrim, and
    // on reopen both kept that order - the scrim then swallowed every pointer click.
    egui::Area::new(Id::new(("socdof-modal-foreground-scrim", title)))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (scrim, _) = ui.allocate_exact_size(screen.size(), Sense::click());
            ui.painter().rect_filled(
                scrim,
                Rounding::same(0.0),
                Color32::from_black_alpha(scrim_alpha),
            );
        });
    let mut close_requested = false;
    egui::Area::new(Id::new(("socdof-modal-foreground", title)))
        .order(egui::Order::Foreground)
        .anchor(Align2::CENTER_CENTER, Vec2::new(0.0, slide))
        .show(ctx, |ui| {
            ui.set_opacity(progress);
            egui::Frame::none()
                .fill(theme.palette.surface)
                .stroke(Stroke::new(1.0_f32, theme.palette.border))
                .rounding(Rounding::same(RADIUS_DIALOG))
                .inner_margin(egui::Margin::same(CARD_PADDING))
                .show(ui, |ui| {
                    ui.set_width(width);
                    ui.label(
                        RichText::new(title)
                            .size(14.0)
                            .family(crate::theme::semibold())
                            .color(theme.palette.text),
                    );
                    ui.add_space(10.0);
                    egui::ScrollArea::vertical()
                        .max_height((screen.height() - 220.0).max(160.0))
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            // Dense report rows: keep label rows compact while buttons and inputs
                            // keep their fixed control height.
                            ui.spacing_mut().interact_size.y = 20.0;
                            ui.spacing_mut().item_spacing.y = 6.0;
                            if interactive {
                                close_requested = add_contents(ui);
                            } else {
                                let _ = ui.add_enabled_ui(false, add_contents);
                            }
                        });
                });
        });
    if interactive {
        if close_requested {
            if crate::motion::reduced(ctx) {
                crate::motion::forget_dialog_exit(ctx, title);
                *open = false;
                return false;
            }
            let from = crate::motion::appear_dialog(ctx, title);
            crate::motion::begin_exit(ctx, exit_id, from);
        }
        // Keep the caller's state while the exit clock runs; the card is drawn again next frame
        // until `exit_remaining` returns `Some(0.0)` and the caller cleans up.
        *open = true;
        true
    } else {
        *open = true;
        let _ = &mut closing;
        true
    }
}

/// Like [`modal`], but painted above the desktop window layer.
///
/// The desktop windows live in `egui::Order::Foreground`, while an `egui::Window` paints in
/// `egui::Order::Middle`. A close prompt drawn with [`modal`] therefore sat behind the very window
/// it asked about: its buttons were visible nowhere and the window X looked dead.
pub fn modal_top(
    ctx: &Context,
    theme: &Theme,
    open: &mut bool,
    title: &str,
    add_contents: impl FnOnce(&mut Ui) -> bool,
) -> bool {
    if !*open {
        crate::motion::forget(ctx, Id::new(("socdof-modal-top-appear", title)));
        return false;
    }
    let screen = ctx.screen_rect();
    let width = (screen.width() - 48.0).clamp(240.0, 380.0);
    let appear = crate::motion::appear(
        ctx,
        Id::new(("socdof-modal-top-appear", title)),
        crate::motion::DIALOG_SECONDS,
    );
    let scrim_alpha = (150.0 * appear).round().clamp(0.0, 255.0) as u8;
    egui::Area::new(Id::new("socdof-modal-top-scrim"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (scrim, _) = ui.allocate_exact_size(screen.size(), Sense::click());
            ui.painter().rect_filled(
                scrim,
                Rounding::same(0.0),
                Color32::from_black_alpha(scrim_alpha),
            );
        });
    let mut close_requested = false;
    egui::Area::new(Id::new(("socdof-modal-top", title)))
        .order(egui::Order::Foreground)
        .anchor(Align2::CENTER_CENTER, Vec2::new(0.0, (1.0 - appear) * 10.0))
        .show(ctx, |ui| {
            ui.set_opacity(appear);
            egui::Frame::none()
                .fill(theme.palette.surface)
                .stroke(Stroke::new(1.0_f32, theme.palette.border))
                .rounding(Rounding::same(RADIUS_DIALOG))
                .inner_margin(egui::Margin::same(CARD_PADDING))
                .show(ui, |ui| {
                    ui.set_max_width(width);
                    ui.label(
                        RichText::new(title)
                            .size(14.0)
                            .family(crate::theme::semibold())
                            .color(theme.palette.text),
                    );
                    ui.add_space(12.0);
                    close_requested = add_contents(ui);
                });
        });
    let still_open = !close_requested;
    *open = still_open;
    if !still_open {
        crate::motion::forget(ctx, Id::new(("socdof-modal-top-appear", title)));
    }
    still_open
}

/// Dims the page behind a modal dialog.
///
/// The page is painted in the background layer and the dialogs are middle-layer windows, so a
/// plain overlay has to join the background layer *after* the page to end up under the dialogs and
/// over the content. Without it the page and its cards stayed fully visible behind a dialog and
/// looked as if they showed through it.
pub fn modal_scrim(ctx: &Context) {
    modal_scrim_fade(ctx, 1.0);
}

fn modal_scrim_fade(ctx: &Context, progress: f32) {
    let screen = ctx.screen_rect();
    let alpha = (150.0 * progress.clamp(0.0, 1.0)).round() as u8;
    egui::Area::new(egui::Id::new("socdof-modal-scrim"))
        .order(egui::Order::Background)
        .fixed_pos(screen.min)
        .interactable(false)
        .show(ctx, |ui| {
            ui.set_min_size(screen.size());
            ui.painter().rect_filled(
                screen,
                Rounding::same(0.0),
                Color32::from_black_alpha(alpha),
            );
        });
}

/// Width of a toast card, matching the legacy bottom left card.
pub const TOAST_WIDTH: f32 = 320.0;

/// One transient message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Toast {
    /// Stable id, used by the close button.
    pub id: u64,
    /// Semantic color of the message.
    pub tone: Tone,
    /// Short uppercase title; empty when the message has none.
    pub title: String,
    /// Already translated text.
    pub text: String,
    /// Creation time in milliseconds since the Unix epoch.
    pub created_at: i64,
}

/// Collection of transient messages with a time based retention.
#[derive(Debug, Clone, Default)]
pub struct Toasts {
    items: Vec<Toast>,
    next_id: u64,
    last_now: Option<i64>,
}

impl Toasts {
    /// Adds a message without a title.
    pub fn push(&mut self, tone: Tone, text: impl Into<String>, now: i64) {
        self.push_titled(tone, "", text, now);
    }

    /// Adds a message with a short title above the body.
    pub fn push_titled(
        &mut self,
        tone: Tone,
        title: impl Into<String>,
        text: impl Into<String>,
        now: i64,
    ) {
        self.next_id += 1;
        let id = self.next_id;
        self.items.push(Toast {
            id,
            tone,
            title: title.into(),
            text: text.into(),
            created_at: now,
        });
    }

    /// Removes one message by id.
    pub fn dismiss(&mut self, id: u64) {
        self.items.retain(|toast| toast.id != id);
    }

    /// Drops messages older than `ttl_ms`.
    pub fn prune(&mut self, now: i64, ttl_ms: i64) {
        self.items
            .retain(|toast| now.saturating_sub(toast.created_at) < ttl_ms);
    }

    /// Messages that are still visible at `now`.
    pub fn visible(&self, now: i64, ttl_ms: i64) -> impl Iterator<Item = &Toast> {
        self.items
            .iter()
            .filter(move |toast| now.saturating_sub(toast.created_at) < ttl_ms)
    }

    /// Shifts the expiry clock of one message so a hovered toast does not time out.
    fn delay_expiry(&mut self, id: u64, delta_ms: i64) {
        if delta_ms <= 0 {
            return;
        }
        if let Some(toast) = self.items.iter_mut().find(|toast| toast.id == id) {
            toast.created_at = toast.created_at.saturating_add(delta_ms);
        }
    }

    /// Number of stored messages.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Whether no message is stored.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

/// Draws the visible messages as the legacy glass cards in the bottom left corner.
///
/// Cards slide in from the left while fading in and stack upwards without overlapping. Expired or
/// clicked cards fade out and move down slightly before they are removed. While the pointer rests
/// on a card its remaining time is paused. Reduced motion keeps the same end states with no
/// animation. Returns whether a card was dismissed or changed this frame.
pub fn toast_stack(
    ctx: &Context,
    theme: &Theme,
    toasts: &mut Toasts,
    now: i64,
    ttl_ms: i64,
    bottom_offset: f32,
) -> bool {
    if toasts.items.is_empty() {
        toasts.last_now = Some(now);
        return false;
    }
    let delta = toasts
        .last_now
        .map(|last| now.saturating_sub(last).max(0))
        .unwrap_or(0);
    toasts.last_now = Some(now);
    let snapshot = toasts.items.clone();
    let body_width = TOAST_WIDTH - 24.0 - 32.0 - 10.0;
    let mut remove: Vec<u64> = Vec::new();
    let mut paused: Vec<u64> = Vec::new();
    let mut changed = false;
    egui::Area::new(Id::new("socdof-toasts"))
        .anchor(Align2::LEFT_BOTTOM, Vec2::new(16.0, -bottom_offset))
        .show(ctx, |ui| {
            ui.vertical(|ui| {
                for toast in &snapshot {
                    let exit_id = Id::new(("socdof-toast-exit", toast.id));
                    let appear_id = Id::new(("socdof-toast-appear", toast.id));
                    let mut exiting = crate::motion::is_exiting(ctx, exit_id);
                    let body = ui.painter().layout(
                        toast.text.clone(),
                        FontId::proportional(13.0),
                        theme.palette.text,
                        body_width,
                    );
                    let title_height = if toast.title.is_empty() { 0.0 } else { 15.0 };
                    let height = (12.0 + title_height + body.size().y + 12.0).max(56.0);
                    let (rect, response) = ui.allocate_exact_size(
                        Vec2::new(TOAST_WIDTH, height),
                        if exiting {
                            Sense::hover()
                        } else {
                            Sense::click()
                        },
                    );
                    let close = Rect::from_min_size(
                        Pos2::new(rect.right() - 30.0, rect.top() + 8.0),
                        Vec2::splat(22.0),
                    );
                    let close_clicked = if exiting {
                        false
                    } else {
                        ui.interact(
                            close,
                            Id::new(("socdof-toast-close", toast.id)),
                            Sense::click(),
                        )
                        .clicked()
                    };
                    let appear = if exiting {
                        1.0
                    } else {
                        crate::motion::appear(ctx, appear_id, 0.22)
                    };
                    if !exiting && response.hovered() {
                        paused.push(toast.id);
                    }
                    let created_at = if paused.last() == Some(&toast.id) {
                        toast.created_at.saturating_add(delta)
                    } else {
                        toast.created_at
                    };
                    if !exiting && now.saturating_sub(created_at) >= ttl_ms {
                        crate::motion::begin_exit(ctx, exit_id, appear);
                        exiting = true;
                    }
                    let remaining = if exiting {
                        crate::motion::exit_remaining(ctx, exit_id).unwrap_or(0.0)
                    } else {
                        1.0
                    };
                    if exiting && remaining <= 0.0 {
                        remove.push(toast.id);
                        changed = true;
                        continue;
                    }
                    if !exiting && (response.clicked() || close_clicked) {
                        crate::motion::begin_exit(ctx, exit_id, appear);
                        changed = true;
                        if crate::motion::exit_remaining(ctx, exit_id) == Some(0.0) {
                            remove.push(toast.id);
                            continue;
                        }
                    }
                    let alpha = if exiting { remaining } else { appear };
                    let slide_x = if exiting { 0.0 } else { -18.0 * (1.0 - appear) };
                    let slide_y = if exiting {
                        (1.0 - remaining) * 8.0
                    } else {
                        0.0
                    };
                    let draw_rect = rect.translate(Vec2::new(slide_x, slide_y));
                    ui.scope(|ui| {
                        ui.set_opacity(alpha);
                        let painter = ui.painter().clone();
                        for layer in shadow_layers(
                            draw_rect,
                            RADIUS_CARD,
                            ShadowStrength::Hover,
                            theme.accent.base,
                        ) {
                            painter.rect(
                                layer.rect,
                                Rounding::same(layer.rounding),
                                layer.color,
                                Stroke::NONE,
                            );
                        }
                        painter.rect(
                            draw_rect,
                            Rounding::same(RADIUS_CARD),
                            with_alpha(theme.palette.surface, 96),
                            Stroke::new(1.0_f32, theme.palette.border),
                        );
                        let icon = Rect::from_min_size(
                            Pos2::new(draw_rect.min.x + 12.0, draw_rect.min.y + 12.0),
                            Vec2::splat(32.0),
                        );
                        painter.rect(
                            icon,
                            Rounding::same(10.0),
                            with_alpha(toast.tone.color(theme), 18),
                            Stroke::NONE,
                        );
                        painter.circle_filled(icon.center(), 5.0, toast.tone.color(theme));
                        let text_x = icon.right() + 10.0;
                        let mut y = draw_rect.min.y + 12.0;
                        if !toast.title.is_empty() {
                            painter.text(
                                Pos2::new(text_x, y),
                                Align2::LEFT_TOP,
                                toast.title.to_uppercase(),
                                FontId::proportional(11.0),
                                theme.palette.text_muted,
                            );
                            y += title_height;
                        }
                        painter.galley(Pos2::new(text_x, y), body, theme.palette.text);
                        let close_rect = close.translate(Vec2::new(slide_x, slide_y));
                        painter.text(
                            close_rect.center(),
                            Align2::CENTER_CENTER,
                            "×",
                            FontId::proportional(14.0),
                            theme.palette.text_muted,
                        );
                    });
                    ui.add_space(8.0);
                }
            });
        });
    for id in paused {
        toasts.delay_expiry(id, delta);
    }
    for id in remove {
        toasts.dismiss(id);
    }
    changed
}

/// Focus id used by tests that need to point at a control without a response.
pub fn control_id(ui: &Ui, source: &str) -> Id {
    ui.make_persistent_id(source)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_state_action_draws_a_full_height_button() {
        let ctx = crate::theme::headless_context();
        let theme = Theme::new(crate::theme::Appearance::Light, "indigo");
        let mut focus = FocusState::default();
        let mut painted = None;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 400.0),
            )),
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let hit = empty_state_action(
                    ui,
                    &theme,
                    &mut focus,
                    "Noch keine Einträge",
                    "Lege den ersten Eintrag an.",
                    "Neu",
                );
                painted = Some(hit.response.rect);
            });
        });
        let rect = painted.expect("empty state button was drawn");
        assert!(
            (rect.height() - CONTROL_HEIGHT).abs() < 0.5,
            "height {}",
            rect.height()
        );
    }

    #[test]
    fn custom_control_takes_keyboard_focus_and_activates_with_enter() {
        let ctx = crate::theme::headless_context();
        let theme = Theme::new(crate::theme::Appearance::Light, "indigo");
        let mut focus = FocusState::default();
        let a = Id::new("custom-control-a");
        let b = Id::new("custom-control-b");
        let run = |events: Vec<egui::Event>, focus: &mut FocusState| -> [bool; 2] {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(400.0, 200.0),
                )),
                events,
                ..Default::default()
            };
            let mut out = [false; 2];
            let _ = ctx.run(input, |ctx| {
                focus.begin_frame(ctx);
                egui::CentralPanel::default().show(ctx, |ui| {
                    for (index, id) in [a, b].into_iter().enumerate() {
                        let rect = egui::Rect::from_min_size(
                            egui::Pos2::new(20.0 + index as f32 * 120.0, 20.0),
                            egui::vec2(100.0, 32.0),
                        );
                        let hit = custom_control(ui, focus, id, rect, Sense::click());
                        if hit.focused {
                            focus.ring(ui, &theme, rect);
                        }
                        out[index] = hit.activated;
                    }
                });
                focus.finish_frame();
            });
            out
        };
        // First frame registers the controls in reading order.
        let _ = run(Vec::new(), &mut focus);
        focus.focus_first();
        // Tab moves the keyboard focus from the first to the second control.
        let _ = run(
            vec![crate::focus::key_event(
                egui::Key::Tab,
                egui::Modifiers::NONE,
            )],
            &mut focus,
        );
        assert_eq!(focus.focused(), Some(b));
        // Enter activates only the focused control.
        let activated = run(
            vec![crate::focus::key_event(
                egui::Key::Enter,
                egui::Modifiers::NONE,
            )],
            &mut focus,
        );
        assert_eq!(activated, [false, true]);
    }

    #[test]
    fn sort_state_toggles_direction_then_column() {
        let mut sort = SortState::default();
        assert_eq!(sort.indicator(0), "");
        sort.toggle(0);
        assert_eq!((sort.column, sort.ascending), (Some(0), true));
        assert_eq!(sort.indicator(0), "▲");
        sort.toggle(0);
        assert_eq!((sort.column, sort.ascending), (Some(0), false));
        assert_eq!(sort.indicator(0), "▼");
        sort.toggle(2);
        assert_eq!((sort.column, sort.ascending), (Some(2), true));
        assert_eq!(sort.indicator(0), "");
    }

    #[test]
    fn form_columns_keep_a_usable_width() {
        // Desktop: three columns share the row and the remove button keeps its room.
        let wide = form_column_widths(1400.0, 10.0, 3, 110.0);
        assert_eq!(wide.len(), 3);
        assert!(wide[0] > 400.0, "desktop column width {}", wide[0]);
        assert!(wide[0] * 3.0 + 110.0 + 30.0 <= 1400.0);
        // A row that is too narrow never collapses below the minimum column width.
        let narrow = form_column_widths(380.0, 10.0, 3, 110.0);
        assert!(narrow.iter().all(|width| *width >= MIN_FORM_COLUMN_WIDTH));
    }

    #[test]
    fn the_desktop_prompt_paints_above_the_window_layer() {
        // The desktop windows live in `Order::Foreground`. A close prompt drawn with the plain
        // `modal` sits in `Order::Middle`, behind the window it asks about, so its buttons are
        // unreachable and the window X looks dead.
        let ctx = crate::theme::headless_context();
        let theme = Theme::new(crate::theme::Appearance::Light, "indigo");
        let mut open = true;
        let mut painted = None;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1280.0, 800.0),
            )),
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            let _ = modal_top(ctx, &theme, &mut open, "Fenster schließen?", |ui| {
                let response = ui.button("Schließen");
                painted = Some(response.rect.center());
                false
            });
            let at = painted.expect("the prompt button was drawn");
            let layer = ctx
                .layer_id_at(at)
                .expect("a layer under the prompt button");
            assert_eq!(layer.order, egui::Order::Foreground);
            // The scrim is interactable: a click next to the card cannot reach the desktop.
            let scrim = ctx
                .layer_id_at(egui::Pos2::new(12.0, 12.0))
                .expect("a layer under the scrim");
            assert_eq!(scrim.order, egui::Order::Foreground);
        });
        // No button answered, so the prompt stays open for the next frame.
        assert!(open);
    }

    #[test]
    fn a_reopened_foreground_dialog_takes_pointer_clicks_again() {
        use egui::{Event, Pos2, Rect, Vec2};
        let ctx = crate::theme::headless_context();
        let theme = Theme::new(crate::theme::Appearance::Light, "indigo");
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 800.0));
        let mut a_open = true;
        let mut b_open = false;
        let mut clicks = 0usize;
        let mut button = None;
        let mut time = 1.0_f64;
        let mut frame = |events: Vec<Event>,
                         a_open: &mut bool,
                         b_open: &mut bool,
                         clicks: &mut usize,
                         button: &mut Option<Pos2>| {
            time += 1.0 / 60.0;
            let input = egui::RawInput {
                screen_rect: Some(screen),
                events,
                time: Some(time),
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                if *a_open {
                    let _ = modal_foreground(
                        ctx,
                        &theme,
                        a_open,
                        "Angebot in Rechnung umwandeln",
                        560.0,
                        |ui| {
                            let response = ui.button("Umwandeln");
                            *button = Some(response.rect.center());
                            if response.clicked() {
                                *clicks += 1;
                            }
                            false
                        },
                    );
                }
                if *b_open {
                    let _ =
                        modal_foreground(ctx, &theme, b_open, "Angebot bearbeiten", 760.0, |ui| {
                            let _ = ui.button("Abbrechen");
                            false
                        });
                }
            });
        };
        for _ in 0..3 {
            frame(
                Vec::new(),
                &mut a_open,
                &mut b_open,
                &mut clicks,
                &mut button,
            );
        }
        a_open = false;
        for _ in 0..2 {
            frame(
                Vec::new(),
                &mut a_open,
                &mut b_open,
                &mut clicks,
                &mut button,
            );
        }
        b_open = true;
        for _ in 0..3 {
            frame(
                Vec::new(),
                &mut a_open,
                &mut b_open,
                &mut clicks,
                &mut button,
            );
        }
        b_open = false;
        for _ in 0..2 {
            frame(
                Vec::new(),
                &mut a_open,
                &mut b_open,
                &mut clicks,
                &mut button,
            );
        }
        a_open = true;
        for _ in 0..3 {
            frame(
                Vec::new(),
                &mut a_open,
                &mut b_open,
                &mut clicks,
                &mut button,
            );
        }
        let pos = button.expect("the reopened dialog drew its button");
        let press = |pressed| Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame(
            vec![Event::PointerMoved(pos)],
            &mut a_open,
            &mut b_open,
            &mut clicks,
            &mut button,
        );
        frame(
            vec![Event::PointerMoved(pos), press(true)],
            &mut a_open,
            &mut b_open,
            &mut clicks,
            &mut button,
        );
        frame(
            vec![press(false)],
            &mut a_open,
            &mut b_open,
            &mut clicks,
            &mut button,
        );
        assert_eq!(clicks, 1, "the reopened dialog must take pointer clicks");
    }

    #[test]
    fn toasts_expire_after_the_ttl() {
        let mut toasts = Toasts::default();
        assert!(toasts.is_empty());
        toasts.push(Tone::Success, "saved", 1_000);
        toasts.push(Tone::Danger, "failed", 1_500);
        assert_eq!(toasts.len(), 2);
        assert_eq!(toasts.visible(1_600, 1_000).count(), 2);

        toasts.prune(2_100, 1_000);
        assert_eq!(toasts.len(), 1);
        assert_eq!(toasts.visible(2_100, 1_000).count(), 1);
        assert_eq!(toasts.visible(2_100, 2_000).count(), 1);

        toasts.prune(2_600, 1_000);
        assert!(toasts.is_empty());
    }

    #[test]
    fn a_closing_dialog_fades_and_locks_input_before_cleanup_and_reopens_usable() {
        use egui::{Event, Pos2, Rect, Vec2};
        let ctx = crate::theme::headless_context();
        let theme = Theme::new(crate::theme::Appearance::Light, "indigo");
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 800.0));
        let mut open = true;
        let mut clicks = 0usize;
        let mut still_open = true;
        let mut button = None;
        let frame = |events: Vec<Event>,
                     time: f64,
                     open: &mut bool,
                     clicks: &mut usize,
                     still_open: &mut bool,
                     button: &mut Option<Pos2>| {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                events,
                time: Some(time),
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                crate::motion::set_reduced(ctx, false);
                if !*open {
                    *still_open = false;
                    return;
                }
                *still_open =
                    modal_foreground(ctx, &theme, open, "Dialog schließen", 520.0, |ui| {
                        let response = ui.button("Schließen");
                        *button = Some(response.rect.center());
                        if response.clicked() {
                            *clicks += 1;
                            return true;
                        }
                        false
                    });
            });
        };
        frame(
            Vec::new(),
            1.0,
            &mut open,
            &mut clicks,
            &mut still_open,
            &mut button,
        );
        frame(
            Vec::new(),
            1.02,
            &mut open,
            &mut clicks,
            &mut still_open,
            &mut button,
        );
        frame(
            Vec::new(),
            1.04,
            &mut open,
            &mut clicks,
            &mut still_open,
            &mut button,
        );
        assert!(still_open && open);
        let pos = button.expect("button drawn");
        let press = |pressed| Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame(
            vec![Event::PointerMoved(pos)],
            1.06,
            &mut open,
            &mut clicks,
            &mut still_open,
            &mut button,
        );
        frame(
            vec![Event::PointerMoved(pos), press(true)],
            1.08,
            &mut open,
            &mut clicks,
            &mut still_open,
            &mut button,
        );
        frame(
            vec![Event::PointerMoved(pos), press(false)],
            1.10,
            &mut open,
            &mut clicks,
            &mut still_open,
            &mut button,
        );
        assert_eq!(clicks, 1);
        assert!(
            still_open,
            "the fade keeps the card alive after the close request"
        );
        assert!(open, "the caller state is kept until the fade finishes");
        // Mid fade: a click on the card is ignored and the state is still held.
        frame(
            vec![Event::PointerMoved(pos)],
            1.12,
            &mut open,
            &mut clicks,
            &mut still_open,
            &mut button,
        );
        frame(
            vec![Event::PointerMoved(pos), press(true)],
            1.14,
            &mut open,
            &mut clicks,
            &mut still_open,
            &mut button,
        );
        frame(
            vec![Event::PointerMoved(pos), press(false)],
            1.16,
            &mut open,
            &mut clicks,
            &mut still_open,
            &mut button,
        );
        assert_eq!(clicks, 1, "the closing card must not accept clicks");
        assert!(still_open && open);
        // After the fade the dialog really closes and clears its state.
        frame(
            Vec::new(),
            1.32,
            &mut open,
            &mut clicks,
            &mut still_open,
            &mut button,
        );
        assert!(!still_open);
        assert!(!open);
        // Reopening is fully usable again.
        open = true;
        frame(
            Vec::new(),
            1.34,
            &mut open,
            &mut clicks,
            &mut still_open,
            &mut button,
        );
        frame(
            Vec::new(),
            1.36,
            &mut open,
            &mut clicks,
            &mut still_open,
            &mut button,
        );
        frame(
            Vec::new(),
            1.38,
            &mut open,
            &mut clicks,
            &mut still_open,
            &mut button,
        );
        assert!(still_open);
        let pos = button.expect("reopened button drawn");
        let press = |pressed| Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame(
            vec![Event::PointerMoved(pos)],
            1.40,
            &mut open,
            &mut clicks,
            &mut still_open,
            &mut button,
        );
        frame(
            vec![Event::PointerMoved(pos), press(true)],
            1.42,
            &mut open,
            &mut clicks,
            &mut still_open,
            &mut button,
        );
        frame(
            vec![Event::PointerMoved(pos), press(false)],
            1.44,
            &mut open,
            &mut clicks,
            &mut still_open,
            &mut button,
        );
        assert_eq!(clicks, 2, "the reopened dialog must be usable");
    }

    #[test]
    fn rapid_dialog_open_close_cycles_settle_without_hanging() {
        let ctx = crate::theme::headless_context();
        let theme = Theme::new(crate::theme::Appearance::Light, "indigo");
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0));
        let mut still_open = false;
        let mut time = 2.0_f64;
        let frame = |open: &mut bool, request_close: bool, still_open: &mut bool, time: f64| {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                time: Some(time),
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                crate::motion::set_reduced(ctx, false);
                if *open {
                    *still_open = modal_foreground(ctx, &theme, open, "Schnell", 420.0, |ui| {
                        let _ = ui.button("OK");
                        request_close
                    });
                } else {
                    *still_open = false;
                }
            });
        };
        for _ in 0..4 {
            let mut open = true;
            time += 0.02;
            frame(&mut open, false, &mut still_open, time);
            assert!(still_open && open);
            time += 0.02;
            frame(&mut open, true, &mut still_open, time);
            assert!(still_open && open, "close request starts the fade");
            time += 0.30;
            frame(&mut open, false, &mut still_open, time);
            assert!(!still_open && !open, "each fade must finish and clean up");
        }
    }

    #[test]
    fn toast_stack_fades_expired_cards_before_removing_them() {
        let ctx = crate::theme::headless_context();
        let theme = Theme::new(crate::theme::Appearance::Light, "indigo");
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0));
        let mut toasts = Toasts::default();
        toasts.push(Tone::Success, "gespeichert", 1_000);
        toasts.push_titled(Tone::Danger, "Fehler", "nicht gespeichert", 1_000);
        assert_eq!(toasts.len(), 2);
        let frame = |now: i64, time: f64, toasts: &mut Toasts| {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                time: Some(time),
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                crate::motion::set_reduced(ctx, false);
                let _ = toast_stack(ctx, &theme, toasts, now, 1_000, 16.0);
            });
        };
        frame(1_000, 1.0, &mut toasts);
        assert_eq!(toasts.len(), 2);
        // Expiry starts the fade: the card stays in the collection during the fade.
        frame(2_000, 1.02, &mut toasts);
        assert_eq!(toasts.len(), 2, "expired cards fade before removal");
        frame(2_020, 1.10, &mut toasts);
        assert_eq!(toasts.len(), 2, "mid fade keeps both cards");
        frame(2_040, 1.30, &mut toasts);
        assert!(toasts.is_empty(), "cards are removed after the fade");
    }

    #[test]
    fn hovering_a_toast_pauses_its_auto_hide() {
        let ctx = crate::theme::headless_context();
        let theme = Theme::new(crate::theme::Appearance::Light, "indigo");
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1000.0, 800.0));
        let mut toasts = Toasts::default();
        toasts.push(Tone::Success, "gespeichert", 1_000);
        let hover = egui::Pos2::new(100.0, 760.0);
        let frame = |now: i64, time: f64, events: Vec<egui::Event>, toasts: &mut Toasts| {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                events,
                time: Some(time),
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                crate::motion::set_reduced(ctx, false);
                let _ = toast_stack(ctx, &theme, toasts, now, 1_000, 16.0);
            });
        };
        frame(1_000, 1.0, Vec::new(), &mut toasts);
        frame(
            1_500,
            1.5,
            vec![egui::Event::PointerMoved(hover)],
            &mut toasts,
        );
        assert_eq!(toasts.len(), 1);
        // Without the hover pause this frame would already be past the 1 s TTL.
        frame(
            2_500,
            2.5,
            vec![egui::Event::PointerMoved(egui::Pos2::new(600.0, 100.0))],
            &mut toasts,
        );
        assert_eq!(toasts.len(), 1, "auto hide waits for the paused time");
        frame(2_520, 2.70, Vec::new(), &mut toasts);
        assert!(toasts.is_empty(), "the unpaused card expires normally");
    }

    #[test]
    fn clicking_a_toast_closes_it_and_reduced_motion_closes_at_once() {
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1000.0, 800.0));
        let theme = Theme::new(crate::theme::Appearance::Light, "indigo");
        // Animated: click starts the fade and the card is gone after it.
        let ctx = crate::theme::headless_context();
        let mut toasts = Toasts::default();
        toasts.push(Tone::Success, "gespeichert", 1_000);
        let pos = egui::Pos2::new(100.0, 760.0);
        let press = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let frame =
            |now: i64, time: f64, events: Vec<egui::Event>, reduced: bool, toasts: &mut Toasts| {
                let input = egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    time: Some(time),
                    ..Default::default()
                };
                let _ = ctx.run(input, |ctx| {
                    crate::motion::set_reduced(ctx, reduced);
                    let _ = toast_stack(ctx, &theme, toasts, now, 10_000, 16.0);
                });
            };
        frame(
            1_000,
            1.0,
            vec![egui::Event::PointerMoved(pos)],
            false,
            &mut toasts,
        );
        frame(
            1_010,
            1.01,
            vec![egui::Event::PointerMoved(pos)],
            false,
            &mut toasts,
        );
        frame(
            1_020,
            1.02,
            vec![egui::Event::PointerMoved(pos), press(true)],
            false,
            &mut toasts,
        );
        frame(
            1_030,
            1.03,
            vec![egui::Event::PointerMoved(pos), press(false)],
            false,
            &mut toasts,
        );
        assert_eq!(toasts.len(), 1, "the clicked card fades before removal");
        frame(1_060, 1.30, Vec::new(), false, &mut toasts);
        assert!(
            toasts.is_empty(),
            "the clicked card is removed after the fade"
        );

        // Reduced motion: the same click removes the card in the same frame.
        let ctx = crate::theme::headless_context();
        let mut toasts = Toasts::default();
        toasts.push(Tone::Success, "gespeichert", 1_000);
        let frame = |now: i64, time: f64, events: Vec<egui::Event>, toasts: &mut Toasts| {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                events,
                time: Some(time),
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                crate::motion::set_reduced(ctx, true);
                let _ = toast_stack(ctx, &theme, toasts, now, 1_000, 16.0);
            });
        };
        frame(
            1_000,
            1.0,
            vec![egui::Event::PointerMoved(pos)],
            &mut toasts,
        );
        frame(
            1_010,
            1.01,
            vec![egui::Event::PointerMoved(pos)],
            &mut toasts,
        );
        frame(
            1_020,
            1.02,
            vec![egui::Event::PointerMoved(pos), press(true)],
            &mut toasts,
        );
        frame(
            1_030,
            1.03,
            vec![egui::Event::PointerMoved(pos), press(false)],
            &mut toasts,
        );
        assert!(
            toasts.is_empty(),
            "reduced motion closes a clicked toast at once"
        );
        toasts.push(Tone::Success, "gespeichert", 1_000);
        frame(
            2_100,
            1.10,
            vec![egui::Event::PointerMoved(egui::Pos2::new(600.0, 100.0))],
            &mut toasts,
        );
        assert!(
            toasts.is_empty(),
            "reduced motion removes expired toasts at once"
        );
    }
}
