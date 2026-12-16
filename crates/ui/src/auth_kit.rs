//! Visual kit for the first-run wizard and the sign-in surface.
//!
//! The TypeScript edition draws these screens from one Tailwind vocabulary: a diagonal page
//! gradient, a 24 point card surface with a hairline border and a large soft shadow, 68 point
//! option rows, accent filled primary buttons, inset panels and colour swatches. This module ports
//! that vocabulary to egui so the two editions share one layout instead of two interpretations of
//! it. Every value is taken from the legacy markup (`AuthGate.tsx`, `index.css`).
//!
//! The kit only paints and reports activation; the screens in [`crate::auth`] keep the state and
//! the core calls.

use egui::{
    Color32, FontId, Margin, Pos2, Rect, Response, RichText, Rounding, Sense, Shape, Stroke, Ui,
    Vec2, WidgetInfo, WidgetType,
};

use crate::focus::FocusState;
use crate::icons::Icon;
use crate::theme::{semibold, Appearance, Theme};
use crate::tokens::{adjust, shadow_layers, with_alpha, ShadowStrength};

/// Width of the compact first-run language card (`max-w-md`).
pub const LANGUAGE_CARD_WIDTH: f32 = 448.0;
/// Width of the setup wizard and the sign-in column (`max-w-lg`).
pub const WIZARD_CARD_WIDTH: f32 = 512.0;
/// Corner radius of a card (`rounded-3xl`).
pub const CARD_RADIUS: f32 = 24.0;
/// Corner radius of an option row, panel or primary button (`rounded-2xl`).
pub const ROW_RADIUS: f32 = 16.0;
/// Height of one language or option row (`h-[68px]`).
pub const ROW_HEIGHT: f32 = 68.0;

/// Whether the theme paints dark surfaces.
pub fn dark(theme: &Theme) -> bool {
    theme.appearance.is_dark()
}

/// Background of a card: translucent white or slate-900 over the page gradient.
fn card_fill(theme: &Theme) -> Color32 {
    if dark(theme) {
        Color32::from_rgba_unmultiplied(17, 26, 43, 250)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 244)
    }
}

/// Hairline border of a card, row or panel (`border-slate-200/80` / `border-white/10`).
pub fn hairline_color(theme: &Theme) -> Color32 {
    hairline(theme)
}

/// Colour the browser shows for `overlay` at `alpha` composited over the card surface.
///
/// egui blends translucent shapes in linear light, which makes small alphas look far stronger than
/// the browser does, so the kit pre-composites the Tailwind alpha values and paints opaque colours.
fn over_card(theme: &Theme, overlay: Color32, alpha: f32) -> Color32 {
    crate::wallpaper::blend(card_fill(theme), overlay, alpha)
}

/// Hairline border of a card, row or panel (`border-slate-200/80` / `border-white/10`).
fn hairline(theme: &Theme) -> Color32 {
    if dark(theme) {
        over_card(theme, Color32::WHITE, 0.10)
    } else {
        Color32::from_rgb(0xe2, 0xe8, 0xf0)
    }
}

/// Recessed surface of an inset panel or a code badge (`bg-slate-50` / `bg-white/5`).
pub fn inset_fill(theme: &Theme) -> Color32 {
    if dark(theme) {
        over_card(theme, Color32::WHITE, 0.05)
    } else {
        Color32::from_rgb(0xf8, 0xfa, 0xfc)
    }
}

/// Background of a text field inside a card (`bg-white/80` / `bg-slate-900/70`).
fn field_fill(theme: &Theme) -> Color32 {
    if dark(theme) {
        Color32::from_rgb(0x0f, 0x17, 0x2a)
    } else {
        Color32::WHITE
    }
}

/// Paints the diagonal page gradient (`from-slate-100 via-slate-50 to-indigo-50/70`).
pub fn backdrop(ui: &mut Ui, theme: &Theme) {
    let rect = ui.max_rect();
    let (top_left, top_right, bottom_right, bottom_left) = if dark(theme) {
        (
            Color32::from_rgb(0x02, 0x06, 0x17),
            Color32::from_rgb(0x08, 0x0f, 0x20),
            Color32::from_rgb(0x1e, 0x1b, 0x4b),
            Color32::from_rgb(0x06, 0x0c, 0x1c),
        )
    } else {
        (
            Color32::from_rgb(0xf1, 0xf5, 0xf9),
            Color32::from_rgb(0xf8, 0xfa, 0xfc),
            Color32::from_rgb(0xee, 0xf2, 0xff),
            Color32::from_rgb(0xf5, 0xf7, 0xfb),
        )
    };
    ui.painter().add(crate::wallpaper::gradient_mesh(
        rect,
        top_left,
        top_right,
        bottom_right,
        bottom_left,
    ));
}

/// Centers a fixed-width column in the available width.
pub fn centered<R>(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    // A form wider than the window would otherwise inflate the available width of the scroll area
    // (immediate mode reports the content width), which dragged the card to the right and clipped
    // it. Centering therefore never uses more than the screen.
    let available = ui.available_width().min(ui.ctx().screen_rect().width());
    let width = width.min(available);
    let side = ((available - width) * 0.5).max(0.0);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.add_space(side);
        ui.vertical(|ui| {
            ui.set_width(width);
            add(ui)
        })
        .inner
    })
    .inner
}

/// Page margin around a card below the `sm` breakpoint (`p-4`).
pub const PAGE_MARGIN: f32 = 24.0;
/// Breakpoint of the Tailwind `sm` prefix.
pub const COMPACT_WIDTH: f32 = 640.0;

/// Reports whether the window is narrower than `sm`, where the legacy screens switch to their
/// compact metrics (`text-xl` headings, `rounded-2xl` cards, `p-5` padding).
pub fn compact(ui: &Ui) -> bool {
    ui.ctx().screen_rect().width() < COMPACT_WIDTH
}

/// Horizontal space a card may occupy once the page margin is taken off.
pub fn page_width(ui: &Ui) -> f32 {
    let available = ui.available_width().min(ui.ctx().screen_rect().width());
    (available - PAGE_MARGIN * 2.0).max(160.0)
}

/// Card padding of the wizard card (`p-5` compact, `p-7` on wider windows).
pub fn card_padding(ui: &Ui) -> f32 {
    if compact(ui) {
        20.0
    } else {
        29.0
    }
}

/// Card padding of the language card, which uses `p-6` on narrow windows (`p-7` from `sm`).
pub fn language_card_padding(ui: &Ui) -> f32 {
    if compact(ui) {
        24.0
    } else {
        28.0
    }
}

/// Card corner radius (`rounded-2xl` compact, `rounded-3xl` on wider windows).
pub fn card_radius(ui: &Ui) -> f32 {
    if compact(ui) {
        16.0
    } else {
        24.0
    }
}

/// Paints the large dialog shadow behind a card.
fn card_shadow(ui: &Ui, rect: Rect, radius: f32, slot: egui::layers::ShapeIdx) {
    let shapes = shadow_layers(
        rect,
        radius,
        ShadowStrength::Dialog,
        Color32::from_rgb(2, 6, 23),
    )
    .into_iter()
    .map(|layer| Shape::rect_filled(layer.rect, Rounding::same(layer.rounding), layer.color))
    .collect::<Vec<_>>();
    ui.painter().set(slot, Shape::Vec(shapes));
}

/// Draws the card frame of a fixed total height (`h-[610px]`), so the footer keeps its place and
/// the content scrolls inside.
pub fn card_sized<R>(
    ui: &mut Ui,
    theme: &Theme,
    width: f32,
    padding: f32,
    height: f32,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    let width = width.min(page_width(ui));
    let radius = card_radius(ui);
    let slot = ui.painter().add(Shape::Noop);
    centered(ui, width, |ui| {
        let response = egui::Frame::none()
            .fill(card_fill(theme))
            .stroke(Stroke::new(1.0_f32, hairline(theme)))
            .rounding(Rounding::same(radius))
            .inner_margin(Margin::same(padding))
            .show(ui, |ui| {
                let inner = (height - padding * 2.0).max(120.0);
                let inner_width = (width - padding * 2.0).max(120.0);
                ui.set_width(inner_width);
                // `set_width` only sets the minimum: paragraphs inside the card then saw an
                // unbounded width, did not wrap and were cut at the card's right edge.
                ui.set_max_width(inner_width);
                ui.set_height(inner);
                // `set_height` only grows the minimum height; clamping the maximum keeps the content
                // inside the card instead of letting it push the frame past `h-[610px]`.
                ui.set_max_height(inner);
                add(ui)
            });
        card_shadow(ui, response.response.rect, radius, slot);
        response.inner
    })
}

/// Draws the card surface (`rounded-2xl`/`rounded-3xl`, translucent fill, hairline border, shadow).
pub fn card<R>(
    ui: &mut Ui,
    theme: &Theme,
    width: f32,
    padding: f32,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    // The card never grows past the page margin, otherwise it would be clipped on narrow windows
    // (`max-w-md` plus `p-4` in the legacy modal).
    let width = width.min(page_width(ui));
    let radius = card_radius(ui);
    let slot = ui.painter().add(Shape::Noop);
    centered(ui, width, |ui| {
        let response = egui::Frame::none()
            .fill(card_fill(theme))
            .stroke(Stroke::new(1.0_f32, hairline(theme)))
            .rounding(Rounding::same(radius))
            .inner_margin(Margin::same(padding))
            .show(ui, |ui| {
                let inner_width = (width - padding * 2.0).max(120.0);
                ui.set_width(inner_width);
                // Without the maximum the labels of a card never wrap (see `card_sized`).
                ui.set_max_width(inner_width);
                add(ui)
            });
        card_shadow(ui, response.response.rect, radius, slot);
        response.inner
    })
}

/// Accent wash of chips and selected rows (`bg-indigo-50`).
///
/// The reference uses the indigo-50 surface in light mode, which is lighter and bluer than an
/// accent overlay over white; in dark mode it is `bg-indigo-500/10` and a plain overlay.
fn accent_wash(theme: &Theme, dark_alpha: f32) -> Color32 {
    if theme.appearance == Appearance::Light {
        Color32::from_rgb(0xee, 0xf2, 0xff)
    } else {
        over_card(theme, theme.accent.base, dark_alpha)
    }
}

/// Draws the step chip (`rounded-full`, accent tint and border).
pub fn chip(ui: &mut Ui, theme: &Theme, label: &str) {
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        FontId::new(12.0, semibold()),
        theme.accent_text(),
    );
    let (rect, _) = ui.allocate_exact_size(Vec2::new(galley.size().x + 22.0, 26.0), Sense::hover());
    ui.painter().rect(
        rect,
        Rounding::same(13.0),
        accent_wash(theme, 0.10),
        Stroke::new(1.0_f32, over_card(theme, theme.accent.base, 0.24)),
    );
    ui.painter().galley(
        rect.center() - galley.size() * 0.5,
        galley,
        theme.accent_text(),
    );
}

/// Draws a title inside a block of a fixed height (`text-2xl leading-[2rem]`).
///
/// egui measures a 24 point line shorter than the reference's 32 px line box, which moved every
/// block below the title up; the remaining space is reserved here.
pub fn heading_sized(ui: &mut Ui, theme: &Theme, text: &str, height: f32) {
    let response = ui.label(
        RichText::new(text)
            .size(24.0)
            .family(semibold())
            .color(theme.palette.text),
    );
    let used = response.rect.height();
    if used < height {
        ui.add_space(height - used);
    }
}

/// Draws a screen title (`text-2xl font-bold tracking-tight`).
pub fn heading(ui: &mut Ui, theme: &Theme, text: &str) {
    ui.label(
        RichText::new(text)
            .size(if compact(ui) { 20.0 } else { 24.0 })
            .family(semibold())
            .color(theme.palette.text),
    );
}

/// Draws a wrapped paragraph with an explicit line height (`leading-relaxed`).
///
/// egui's line box for a 14 point font is about 17 px, the reference's `text-sm leading-relaxed`
/// is 22.75 px per line. Without the explicit value a two line paragraph is 11 px shorter and the
/// card built around it would be too.
pub fn paragraph(ui: &mut Ui, text: &str, size: f32, line_height: f32, color: Color32) {
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = ui.available_width();
    job.append(
        text,
        0.0,
        egui::TextFormat {
            font_id: FontId::proportional(size),
            line_height: Some(line_height),
            color,
            ..Default::default()
        },
    );
    let galley = ui.fonts(|fonts| fonts.layout_job(job));
    ui.label(galley);
}

/// Draws secondary body text (`text-sm text-slate-500`).
pub fn muted(ui: &mut Ui, theme: &Theme, text: &str) {
    ui.label(
        RichText::new(text)
            .size(14.0)
            .color(theme.palette.text_muted),
    );
}

/// Draws secondary body text inside a fixed-height block (`mt-1 leading-relaxed h-11`).
///
/// The legacy language card reserves the space of two lines, so the list below starts at the same
/// height for every language, whether its subtitle wraps or not.
pub fn muted_block(ui: &mut Ui, theme: &Theme, text: &str, height: f32) {
    // `allocate_ui_with_layout` advances by the content rect, not by the requested size, so the
    // remaining space of the block is reserved explicitly here.
    let before = ui.min_rect().bottom();
    ui.label(
        RichText::new(text)
            .size(14.0)
            .color(theme.palette.text_muted),
    );
    let used = (ui.min_rect().bottom() - before).max(0.0);
    if used < height {
        ui.add_space(height - used);
    }
}

/// Draws a small hint (`text-xs`).
pub fn hint(ui: &mut Ui, theme: &Theme, text: &str) {
    ui.label(
        RichText::new(text)
            .size(12.0)
            .color(theme.palette.text_muted),
    );
}

/// Draws a field label with the required marker (`text-xs font-semibold`, rose asterisk).
pub fn field_label(ui: &mut Ui, theme: &Theme, label: &str, required: bool) {
    // `text-xs` is a 16 point line in the reference; allocating the row instead of letting the font
    // metrics decide keeps the label at that height in every renderer.
    let (rect, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 16.0), egui::Sense::hover());
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        FontId::new(12.0, semibold()),
        theme.palette.text,
    );
    let text_y = rect.top() + (rect.height() - galley.size().y) * 0.5;
    ui.painter().galley(
        Pos2::new(rect.left(), text_y),
        galley.clone(),
        theme.palette.text,
    );
    if required {
        let star = ui.painter().layout_no_wrap(
            "*".to_owned(),
            FontId::new(12.0, semibold()),
            theme.palette.danger,
        );
        ui.painter().galley(
            Pos2::new(rect.left() + galley.size().x + 3.0, text_y),
            star,
            theme.palette.danger,
        );
    }
}

/// Draws a field label with a muted hint on the right of the same row (`flex items-center
/// justify-between` of the reference, used by the password strength line).
pub fn field_label_with_hint(
    ui: &mut Ui,
    theme: &Theme,
    label: &str,
    hint: &str,
    hint_color: Color32,
) {
    let width = ui.available_width();
    let hint_galley =
        ui.painter()
            .layout_no_wrap(hint.to_owned(), FontId::new(11.0, semibold()), hint_color);
    ui.allocate_ui_with_layout(
        Vec2::new(width, 18.0),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.label(
                RichText::new(label)
                    .size(12.0)
                    .family(semibold())
                    .color(theme.palette.text),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(hint)
                        .size(11.0)
                        .family(semibold())
                        .color(hint_color),
                );
            });
            let _ = hint_galley;
        },
    );
}

/// Draws a one point divider line.
pub fn divider(ui: &mut Ui, theme: &Theme) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, Rounding::ZERO, hairline(theme));
}

/// Draws an accent text link and reports activation (`text-xs font-semibold`).
pub fn link(ui: &mut Ui, theme: &Theme, focus: &mut FocusState, label: &str) -> bool {
    link_colored(ui, theme, focus, label, theme.accent_text())
}

/// Draws a text link in the given colour, used for the `text-white/75` link of the sign-in screen.
pub fn link_colored(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    label: &str,
    color: Color32,
) -> bool {
    let id = ui.next_auto_id();
    let focused = focus.register(id);
    let galley =
        ui.painter()
            .layout_no_wrap(label.to_owned(), FontId::new(12.0, semibold()), color);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(galley.size().x + 6.0, 22.0), Sense::click());
    if response.clicked() {
        focus.set_focus(Some(id));
    }
    let activated = response.clicked() || focus.activate(id);
    let color = if response.hovered() || focused {
        adjust(color, 16)
    } else {
        color
    };
    ui.painter().galley(
        Pos2::new(
            rect.center().x - galley.size().x * 0.5,
            rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        color,
    );
    if focused {
        focus.ring(ui, theme, rect);
    }
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, label));
    activated
}

/// Paints an icon tile: accent gradient, hairline highlight and the white glyph.
pub fn paint_tile(painter: &egui::Painter, rect: Rect, color: Color32, icon: Icon, glyph: f32) {
    for layer in shadow_layers(rect, ROW_RADIUS, ShadowStrength::Card, color) {
        // The legacy tile shadow is `shadow-lg` at 20 percent, so halve the stacked card layers.
        let soft = Color32::from_rgba_unmultiplied(
            layer.color.r(),
            layer.color.g(),
            layer.color.b(),
            layer.color.a() / 2,
        );
        painter.rect_filled(layer.rect, Rounding::same(layer.rounding), soft);
    }
    painter.rect_filled(rect, Rounding::same(rect.width() * 0.34), color);
    painter.rect(
        rect,
        Rounding::same(rect.width() * 0.34),
        Color32::TRANSPARENT,
        Stroke::new(1.0_f32, adjust(color, 26)),
    );
    icon.draw(
        painter,
        Rect::from_center_size(rect.center(), Vec2::splat(glyph)),
        Color32::WHITE,
        1.7,
    );
}

/// Draws an icon tile of the given edge length and returns its rectangle.
pub fn icon_tile(ui: &mut Ui, icon: Icon, size: f32, color: Color32) -> Rect {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    paint_tile(ui.painter(), rect, color, icon, size * 0.45);
    rect
}

/// Draws an inset panel (`rounded-2xl bg-slate-50 border border-slate-200`).
pub fn panel<R>(ui: &mut Ui, theme: &Theme, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::none()
        .fill(inset_fill(theme))
        .stroke(Stroke::new(1.0_f32, hairline(theme)))
        .rounding(Rounding::same(ROW_RADIUS))
        .inner_margin(Margin::same(14.0))
        .show(ui, add)
        .inner
}

/// Draws an inset panel that sits on the card with the title row of the legacy wizard panels.
pub fn section<R>(
    ui: &mut Ui,
    theme: &Theme,
    icon: Icon,
    title: &str,
    subtitle: &str,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    panel(ui, theme, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
            paint_tile(ui.painter(), rect, theme.accent.base, icon, 18.0);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(title)
                        .size(15.0)
                        .family(semibold())
                        .color(theme.palette.text),
                );
                ui.label(
                    RichText::new(subtitle)
                        .size(12.0)
                        .color(theme.palette.text_muted),
                );
            });
        });
        ui.add_space(10.0);
        add(ui)
    })
}

/// Draws a single line text field and returns the edit response.
pub fn input(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    value: &mut String,
    hint_text: &str,
    label: &str,
) -> Response {
    // The 16/11 padding lives in the editor's own margin, so its hit box covers the whole field.
    // With the padding on the frame instead, egui only reported clicks on the glyph run and a click
    // on the padding left the caret in the previously focused field.
    let inner = egui::Frame::none()
        .fill(field_fill(theme))
        .stroke(Stroke::new(1.0_f32, hairline(theme)))
        .rounding(Rounding::same(12.0))
        .show(ui, |ui| {
            ui.add(
                egui::TextEdit::singleline(value)
                    // A stable id per field: auto ids can repeat inside the frames of one form, and a
                    // shared id made the focus jump between two fields while typing.
                    .id(field_id(focus, label))
                    .hint_text(hint_text)
                    .frame(false)
                    .desired_width(f32::INFINITY)
                    .text_color(theme.palette.text)
                    .font(FontId::new(14.0, egui::FontFamily::Proportional))
                    .margin(Margin::symmetric(16.0, 13.0)),
            )
        });
    let response = inner.inner;
    // The ring follows the field's border box, not the widget rect: the editor carries the whole
    // padding, so a ring around its rect floated well outside the visible field.
    register_field(
        ui,
        theme,
        focus,
        &response,
        inner.response.rect,
        label,
        true,
    );
    response
}

/// Options of a password field: the optional eye toggle and whether the screen focuses it.
pub struct PasswordField<'a> {
    /// Reveals the typed password through the eye toggle, `None` keeps the field masked only.
    pub reveal: Option<&'a mut bool>,
    /// Requests the focus on the first frame, like the `autoFocus` of the legacy sign-in field.
    pub autofocus: bool,
    /// Disables typing and the eye toggle, like the sign-in field during a running lockout.
    pub enabled: bool,
}

impl Default for PasswordField<'_> {
    fn default() -> Self {
        Self {
            reveal: None,
            autofocus: false,
            // A field is typeable unless a screen disables it on purpose.
            enabled: true,
        }
    }
}

/// Draws a masked field with the eye toggle of the legacy password fields.
pub fn password_input(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    value: &mut String,
    hint_text: &str,
    label: &str,
    options: PasswordField<'_>,
) -> Response {
    let PasswordField {
        mut reveal,
        autofocus,
        enabled,
    } = options;
    // `reveal: None` is always masked; `reveal: Some(flag)` follows the eye toggle, so a false
    // flag has to keep the text masked instead of showing the password in clear text.
    let mut masked = match reveal.as_deref() {
        Some(visible) => !*visible,
        None => true,
    };
    // On the dark sign-in backdrop the legacy field is `rounded-2xl border border-white/20
    // bg-black/30 py-3 focus:ring-2 focus:ring-white/40`: a translucent black pill with a 16 point
    // radius and a white focus ring that sits on the border box (ring offset 0).
    let on_backdrop = dark(theme);
    let (fill, border, radius, padding) = if on_backdrop {
        (
            Color32::from_black_alpha(77),
            Stroke::new(1.0_f32, Color32::from_white_alpha(51)),
            16.0,
            12.0,
        )
    } else {
        (
            field_fill(theme),
            Stroke::new(1.0_f32, hairline(theme)),
            12.0,
            13.0,
        )
    };
    let inner = egui::Frame::none()
        .fill(fill)
        .stroke(border)
        .rounding(Rounding::same(radius))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let eye = if reveal.is_some() { 26.0 } else { 0.0 };
                // The field padding (16 left, 12 right) belongs to the editor's hit box: with it on
                // the frame, a click on the padding left the caret in the previously focused field.
                let width = (ui.available_width() - eye - 6.0 - 12.0 - 16.0 - 12.0).max(80.0);
                let response = ui.add_enabled(
                    enabled,
                    egui::TextEdit::singleline(value)
                        // A stable id per field, like `input` above: with egui's automatic id the
                        // password and the confirmation field shared one when the strength meter
                        // appeared, so the second field could not be focused or typed into.
                        .id(field_id(focus, label))
                        .password(masked)
                        .hint_text(hint_text)
                        .frame(false)
                        .desired_width(width)
                        .text_color(theme.palette.text)
                        .font(FontId::new(14.0, egui::FontFamily::Proportional))
                        .margin(Margin {
                            left: 16.0,
                            right: 12.0,
                            top: padding,
                            bottom: padding,
                        }),
                );
                if let Some(reveal) = reveal.as_mut() {
                    let (rect, toggle) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
                    let color = if toggle.hovered() {
                        theme.accent_text()
                    } else {
                        theme.palette.text_muted
                    };
                    draw_eye(ui.painter(), rect.shrink(2.0), color, **reveal);
                    if toggle.clicked() {
                        **reveal = !**reveal;
                        masked = !**reveal;
                    }
                }
                ui.add_space(12.0);
                response
            })
            .inner
        });
    let response = inner.inner;
    if autofocus {
        // The legacy field carries `autoFocus`, so the sign-in screen opens with the caret in the
        // password field and its focus ring visible. The request is repeated only while the field
        // has not been focused by the screen before.
        let key = egui::Id::new(("socdof-autofocus", response.id));
        if !ui.data(|data| data.get_temp::<bool>(key).unwrap_or(false)) && focus.focused().is_none()
        {
            focus.set_focus(Some(response.id));
            ui.memory_mut(|memory| memory.request_focus(response.id));
            ui.data_mut(|data| data.insert_temp(key, true));
        }
    }
    register_field(
        ui,
        theme,
        focus,
        &response,
        inner.response.rect,
        label,
        !on_backdrop,
    );
    if on_backdrop && focus.is_focused(response.id) {
        // Two points of white at 40 percent, no offset, so the ring hugs the 16 point border box.
        ui.painter().rect_stroke(
            inner.response.rect.expand(1.0),
            Rounding::same(radius + 1.0),
            Stroke::new(2.0_f32, Color32::from_white_alpha(102)),
        );
    }
    response
}

/// Stable egui id of a form field.
///
/// The wizard sizes its card by painting the whole body a second time into an offscreen probe on a
/// clone of the form. With one shared id per label, the probe's `TextEdit` inherited egui's focus
/// from the real field and consumed every `Event::Text` into the throw-away copy: the caret blinked
/// in the field and no character ever appeared. The measuring pass gets its own id family, so only
/// the real fields can take focus and read the keyboard.
pub fn field_id(focus: &FocusState, label: &str) -> egui::Id {
    egui::Id::new(("socdof-field", label, focus.is_measuring()))
}

/// Registers a field with the focus system and draws its ring while it is active.
///
/// `accent_ring` draws the accent ring of the card fields; the dark sign-in field passes `false`
/// because it paints its own white ring on the border box.
fn register_field(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    response: &Response,
    ring_rect: Rect,
    label: &str,
    accent_ring: bool,
) {
    // A measuring pass draws the form offscreen to size the card; it must not move the focus that
    // the real fields own.
    if focus.is_measuring() {
        return;
    }
    let focused = focus.register(response.id);
    if response.clicked() {
        focus.set_focus(Some(response.id));
    }
    if focused || response.clicked() {
        // A click moves both focus owners at once: egui's TextEdit requested the focus itself while
        // handling the click, and surrendering it here would hand the caret back to the field that
        // was focused before, so the following keystrokes kept landing in the old field.
        ui.memory_mut(|memory| memory.request_focus(response.id));
        if accent_ring && focused {
            // `focus:ring-2` of the reference hugs the field's own border box with its 12 point
            // rounding; `focus_ring` adds the two point offset and the double stroke itself.
            focus.ring_round(ui, theme, ring_rect, 12.0);
        }
    } else {
        ui.memory_mut(|memory| memory.surrender_focus(response.id));
    }
    response.widget_info(|| WidgetInfo::labeled(WidgetType::TextEdit, label));
}

/// Paints an eye glyph; a closed eye draws the strike-through of the legacy toggle.
fn draw_eye(painter: &egui::Painter, rect: Rect, color: Color32, open: bool) {
    let center = rect.center();
    let half_width = rect.width() * 0.5;
    let height = rect.height() * 0.30;
    let mut points = Vec::new();
    for step in 0..=12 {
        let t = step as f32 / 12.0;
        let x = center.x - half_width + 2.0 * half_width * t;
        let y = center.y - height * (std::f32::consts::PI * t).sin();
        points.push(Pos2::new(x, y));
    }
    for step in (0..=12).rev() {
        let t = step as f32 / 12.0;
        let x = center.x - half_width + 2.0 * half_width * t;
        let y = center.y + height * (std::f32::consts::PI * t).sin();
        points.push(Pos2::new(x, y));
    }
    painter.add(Shape::line(points, Stroke::new(1.3_f32, color)));
    painter.circle_filled(center, 2.6, color);
    if !open {
        painter.line_segment(
            [
                Pos2::new(center.x - half_width, center.y + height * 1.4),
                Pos2::new(center.x + half_width, center.y - height * 1.4),
            ],
            Stroke::new(1.3_f32, color),
        );
    }
}

/// Draws the wide primary button of the wizard footer (`h-12 rounded-2xl font-bold`).
pub fn primary_button(ui: &mut Ui, theme: &Theme, focus: &mut FocusState, label: &str) -> bool {
    wide_button(ui, theme, focus, label, true)
}

/// Draws the primary footer button with an explicit height (`h-12` on the wizard cards).
pub fn primary_button_h(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    label: &str,
    height: f32,
) -> bool {
    let width = ui.available_width();
    wide_button_sized(ui, theme, focus, label, true, width, height)
}

/// Draws the primary footer button with an explicit width, so two of them fit side by side.
pub fn primary_button_sized(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    label: &str,
    width: f32,
) -> bool {
    wide_button_sized(ui, theme, focus, label, true, width, 44.0)
}

/// Draws the primary footer button with explicit width and height.
pub fn primary_button_sized_h(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    label: &str,
    width: f32,
    height: f32,
) -> bool {
    wide_button_sized(ui, theme, focus, label, true, width, height)
}

/// Draws the outlined footer button with explicit width and height (`flex-1 py-3`).
pub fn secondary_button_sized_h(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    label: &str,
    width: f32,
    height: f32,
) -> bool {
    wide_button_sized(ui, theme, focus, label, false, width, height)
}

/// Draws the outlined footer button with an explicit width (`flex-1` in the legacy form).
pub fn secondary_button_sized(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    label: &str,
    width: f32,
) -> bool {
    wide_button_sized(ui, theme, focus, label, false, width, 44.0)
}

/// Draws the wide outlined button of the wizard footer (`Zurück`).
pub fn secondary_button(ui: &mut Ui, theme: &Theme, focus: &mut FocusState, label: &str) -> bool {
    wide_button(ui, theme, focus, label, false)
}

fn wide_button(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    label: &str,
    primary: bool,
) -> bool {
    let width = ui.available_width();
    wide_button_sized(ui, theme, focus, label, primary, width, 44.0)
}

fn wide_button_sized(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    label: &str,
    primary: bool,
    width: f32,
    height: f32,
) -> bool {
    let id = ui.next_auto_id();
    let focused = focus.register(id);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    if response.clicked() {
        focus.set_focus(Some(id));
    }
    let activated = response.clicked() || focus.activate(id);
    let hovered = response.hovered() || focused;
    let pressed = response.is_pointer_button_down_on();
    let text_color = if primary {
        theme.palette.accent_on
    } else {
        theme.palette.text
    };
    if primary {
        let fill = if pressed {
            adjust(theme.accent.hover, -8)
        } else if hovered {
            theme.accent.hover
        } else {
            theme.accent.base
        };
        for layer in shadow_layers(rect, ROW_RADIUS, ShadowStrength::Card, theme.accent.base) {
            // `shadow-lg shadow-indigo-600/25` needs far less alpha than the stacked card layers.
            let soft = Color32::from_rgba_unmultiplied(
                layer.color.r(),
                layer.color.g(),
                layer.color.b(),
                layer.color.a() / 2,
            );
            ui.painter()
                .rect_filled(layer.rect, Rounding::same(layer.rounding), soft);
        }
        ui.painter()
            .rect_filled(rect, Rounding::same(ROW_RADIUS), fill);
        ui.painter().rect(
            rect,
            Rounding::same(ROW_RADIUS),
            Color32::TRANSPARENT,
            Stroke::new(1.0_f32, adjust(fill, 24)),
        );
    } else {
        let fill = if hovered {
            inset_fill(theme)
        } else {
            Color32::TRANSPARENT
        };
        ui.painter().rect(
            rect,
            Rounding::same(ROW_RADIUS),
            fill,
            Stroke::new(
                1.0_f32,
                if hovered {
                    theme.accent.border
                } else {
                    hairline(theme)
                },
            ),
        );
    }
    let galley =
        ui.painter()
            .layout_no_wrap(label.to_owned(), FontId::new(15.0, semibold()), text_color);
    ui.painter()
        .galley(rect.center() - galley.size() * 0.5, galley, text_color);
    if focused {
        focus.ring(ui, theme, rect);
    }
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, label));
    activated
}

/// Lays out `count` equal width columns with the given gap.
pub fn columns(ui: &mut Ui, gap: f32, count: usize, mut add: impl FnMut(&mut Ui, usize, f32)) {
    if count == 0 {
        return;
    }
    let width = ((ui.available_width() - gap * (count - 1) as f32) / count as f32).max(80.0);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for index in 0..count {
            ui.allocate_ui_with_layout(
                Vec2::new(width, 0.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_width(width);
                    add(ui, index, width);
                },
            );
        }
    });
}

/// Draws one language row of the first-run screen and reports activation.
#[allow(clippy::too_many_arguments)]
pub fn language_row(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    code: &str,
    name: &str,
    subtitle: &str,
    selected: bool,
    selection_badge: &str,
) -> bool {
    let id = ui.next_auto_id();
    let focused = focus.register(id);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW_HEIGHT), Sense::click());
    if response.clicked() {
        focus.set_focus(Some(id));
    }
    let activated = response.clicked() || focus.activate(id);
    let hovered = response.hovered() || focused;
    let border = if selected {
        theme.accent.base
    } else if hovered {
        over_card(theme, theme.palette.text_muted, 0.45)
    } else {
        hairline(theme)
    };
    let fill = if selected {
        // `bg-indigo-50/80` light, `dark:bg-indigo-500/15`.
        accent_wash(theme, 0.15)
    } else if hovered {
        inset_fill(theme)
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect(
        rect,
        Rounding::same(ROW_RADIUS),
        fill,
        Stroke::new(if selected { 1.6_f32 } else { 1.0_f32 }, border),
    );

    let badge_rect = Rect::from_min_size(
        Pos2::new(rect.left() + 14.0, rect.center().y - 22.0),
        Vec2::new(48.0, 44.0),
    );
    ui.painter().rect(
        badge_rect,
        Rounding::same(12.0),
        inset_fill(theme),
        Stroke::new(1.0_f32, hairline(theme)),
    );
    let code_galley = ui.painter().layout_no_wrap(
        code.to_owned(),
        FontId::new(13.0, semibold()),
        theme.palette.text,
    );
    ui.painter().galley(
        badge_rect.center() - code_galley.size() * 0.5,
        code_galley,
        theme.palette.text,
    );

    let name_x = badge_rect.right() + 14.0;
    let name_galley = ui.painter().layout_no_wrap(
        name.to_owned(),
        FontId::new(16.0, semibold()),
        theme.palette.text,
    );
    ui.painter().galley(
        Pos2::new(name_x, rect.center().y - name_galley.size().y - 2.0),
        name_galley,
        theme.palette.text,
    );
    let subtitle_galley = ui.painter().layout_no_wrap(
        subtitle.to_owned(),
        FontId::proportional(12.0),
        theme.palette.text_muted,
    );
    ui.painter().galley(
        Pos2::new(name_x, rect.center().y + 3.0),
        subtitle_galley,
        theme.palette.text_muted,
    );

    if selected {
        let badge_galley = ui.painter().layout_no_wrap(
            selection_badge.to_owned(),
            FontId::new(11.5, semibold()),
            Color32::WHITE,
        );
        let size = Vec2::new(badge_galley.size().x + 20.0, 24.0);
        let pill = Rect::from_center_size(
            Pos2::new(rect.right() - 14.0 - size.x * 0.5, rect.center().y),
            size,
        );
        ui.painter()
            .rect_filled(pill, Rounding::same(12.0), theme.accent.base);
        ui.painter().galley(
            pill.center() - badge_galley.size() * 0.5,
            badge_galley,
            Color32::WHITE,
        );
    }
    // The selected row already carries the accent border; a second accent outline around it read
    // as a doubled frame. Keyboard focus on the selected row is shown by the button badge instead.
    if focused && !selected {
        focus.ring_round(ui, theme, rect, ROW_RADIUS);
    }
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, name));
    activated
}

/// Draws one currency chip of the company panel and reports activation.
pub fn currency_choice(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    symbol: &str,
    selected: bool,
) -> bool {
    let id = ui.make_persistent_id(("socdof-currency", symbol));
    let focused = focus.register(id);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(46.0, 40.0), Sense::click());
    if response.clicked() {
        focus.set_focus(Some(id));
    }
    let activated = response.clicked() || focus.activate(id);
    let hovered = response.hovered() || focused;
    let fill = if selected {
        over_card(
            theme,
            theme.accent.base,
            if dark(theme) { 0.15 } else { 0.06 },
        )
    } else if hovered {
        inset_fill(theme)
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect(
        rect,
        Rounding::same(10.0),
        fill,
        Stroke::new(
            if selected { 1.6_f32 } else { 1.0_f32 },
            if selected {
                theme.accent.base
            } else {
                hairline(theme)
            },
        ),
    );
    let color = if selected {
        theme.accent_text()
    } else {
        theme.palette.text
    };
    let galley =
        ui.painter()
            .layout_no_wrap(symbol.to_owned(), FontId::new(13.5, semibold()), color);
    ui.painter()
        .galley(rect.center() - galley.size() * 0.5, galley, color);
    // The selected chip already carries the accent border; a ring around it read as a second frame.
    if focused && !selected {
        focus.ring(ui, theme, rect);
    }
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, symbol));
    activated
}

/// Draws a text choice box (account type, currency) and reports activation.
pub fn choice(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    salt: &str,
    label: &str,
    selected: bool,
) -> bool {
    let id = ui.make_persistent_id(("socdof-choice", salt));
    let focused = focus.register(id);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 44.0), Sense::click());
    if response.clicked() {
        focus.set_focus(Some(id));
    }
    let activated = response.clicked() || focus.activate(id);
    let hovered = response.hovered() || focused;
    let fill = if selected {
        over_card(
            theme,
            theme.accent.base,
            if dark(theme) { 0.15 } else { 0.06 },
        )
    } else if hovered {
        inset_fill(theme)
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect(
        rect,
        Rounding::same(12.0),
        fill,
        Stroke::new(
            if selected { 1.6_f32 } else { 1.0_f32 },
            if selected {
                theme.accent.base
            } else {
                hairline(theme)
            },
        ),
    );
    let color = if selected {
        theme.accent_text()
    } else {
        theme.palette.text
    };
    // `p-2.5 text-left text-sm font-medium`: the label of an account-type choice sits left.
    let galley =
        ui.painter()
            .layout_no_wrap(label.to_owned(), FontId::new(14.0, semibold()), color);
    ui.painter().galley(
        Pos2::new(rect.left() + 10.0, rect.center().y - galley.size().y / 2.0),
        galley,
        color,
    );
    if focused && !selected {
        focus.ring_round(ui, theme, rect, 12.0);
    }
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, label));
    activated
}

/// Draws a compact icon and label button (upload, choose picture).
pub fn small_button(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    icon: Icon,
    label: &str,
) -> bool {
    let id = ui.next_auto_id();
    let focused = focus.register(id);
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        FontId::new(12.5, semibold()),
        theme.palette.text,
    );
    let size = Vec2::new(galley.size().x + 46.0, 32.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    crate::parity::record("small-button", label, rect);
    if response.clicked() {
        focus.set_focus(Some(id));
    }
    let activated = response.clicked() || focus.activate(id);
    let hovered = response.hovered() || focused;
    ui.painter().rect(
        rect,
        Rounding::same(10.0),
        if hovered {
            theme.accent.light
        } else {
            inset_fill(theme)
        },
        Stroke::new(1.0_f32, hairline(theme)),
    );
    icon.draw(
        ui.painter(),
        Rect::from_min_size(
            Pos2::new(rect.left() + 12.0, rect.center().y - 7.0),
            Vec2::splat(14.0),
        ),
        theme.palette.text,
        1.5,
    );
    ui.painter().galley(
        Pos2::new(rect.left() + 32.0, rect.center().y - galley.size().y * 0.5),
        galley,
        theme.palette.text,
    );
    if focused {
        focus.ring(ui, theme, rect);
    }
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, label));
    activated
}

/// Draws a circular icon button (the sign-in arrow) and reports activation.
pub fn circle_button(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    icon: Icon,
    label: &str,
    size: f32,
) -> bool {
    let id = ui.next_auto_id();
    let focused = focus.register(id);
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    if response.clicked() {
        focus.set_focus(Some(id));
    }
    let activated = response.clicked() || focus.activate(id);
    let hovered = response.hovered() || focused;
    ui.painter().circle(
        rect.center(),
        size * 0.5,
        if hovered {
            theme.accent.base
        } else {
            inset_fill(theme)
        },
        Stroke::new(1.0_f32, hairline(theme)),
    );
    icon.draw(
        ui.painter(),
        Rect::from_center_size(rect.center(), Vec2::splat(size * 0.42)),
        if hovered {
            theme.palette.accent_on
        } else {
            theme.palette.text
        },
        1.7,
    );
    if focused {
        focus.ring(ui, theme, rect);
    }
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, label));
    activated
}

/// Draws a circular icon button into an explicit rectangle (used inside the sign-in field).
pub fn overlay_circle_button(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    rect: Rect,
    icon: Icon,
    label: &str,
) -> bool {
    let id = ui.make_persistent_id(("socdof-overlay-button", label));
    let focused = focus.register(id);
    let response = ui.interact(rect, id, Sense::click());
    if response.clicked() {
        focus.set_focus(Some(id));
    }
    let activated = response.clicked() || focus.activate(id);
    let hovered = response.hovered() || focused;
    ui.painter().circle(
        rect.center(),
        rect.width() * 0.5,
        if hovered {
            theme.accent.base
        } else {
            with_alpha(theme.palette.text_muted, 16)
        },
        Stroke::new(1.0_f32, hairline(theme)),
    );
    icon.draw(
        ui.painter(),
        Rect::from_center_size(rect.center(), Vec2::splat(rect.width() * 0.42)),
        if hovered {
            theme.palette.accent_on
        } else {
            theme.palette.text
        },
        1.7,
    );
    if focused {
        focus.ring(ui, theme, rect);
    }
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, label));
    activated
}

/// Draws one accent swatch of the appearance step and reports activation.
pub fn swatch(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    salt: &str,
    color: Color32,
    selected: bool,
) -> bool {
    let id = ui.make_persistent_id(("socdof-swatch", salt));
    let focused = focus.register(id);
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(42.0), Sense::click());
    if response.clicked() {
        focus.set_focus(Some(id));
    }
    let activated = response.clicked() || focus.activate(id);
    if selected || focused {
        ui.painter().rect(
            rect,
            Rounding::same(14.0),
            Color32::TRANSPARENT,
            Stroke::new(
                2.0_f32,
                if selected {
                    color
                } else {
                    theme.palette.border
                },
            ),
        );
        let inner = rect.shrink(3.0);
        ui.painter().rect_filled(inner, Rounding::same(11.0), color);
        if selected {
            Icon::Check.draw(
                ui.painter(),
                Rect::from_center_size(inner.center(), Vec2::splat(16.0)),
                Color32::WHITE,
                2.0,
            );
        }
    } else {
        let inner = rect.shrink(2.0);
        ui.painter().rect_filled(inner, Rounding::same(11.0), color);
    }
    // A selected swatch draws its own accent frame and the check mark; the ring would double it.
    if focused && !selected {
        focus.ring(ui, theme, rect);
    }
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, salt));
    activated
}

/// Draws a segmented choice (Hell / Dunkel / System) and returns the new index when it changed.
pub fn segmented(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    id_source: &str,
    options: &[(Icon, &str)],
    selected: usize,
) -> Option<usize> {
    if options.is_empty() {
        return None;
    }
    let gap = 8.0;
    let width = ((ui.available_width() - gap * (options.len() - 1) as f32) / options.len() as f32)
        .max(80.0);
    let mut picked = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for (index, (icon, label)) in options.iter().enumerate() {
            let id = ui.make_persistent_id(("socdof-segment", id_source, index));
            let focused = focus.register(id);
            let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 40.0), Sense::click());
            if response.clicked() {
                focus.set_focus(Some(id));
            }
            let activated = response.clicked() || focus.activate(id);
            let active = index == selected;
            let hovered = response.hovered() || focused;
            let fill = if active {
                over_card(
                    theme,
                    theme.accent.base,
                    if dark(theme) { 0.15 } else { 0.06 },
                )
            } else if hovered {
                inset_fill(theme)
            } else {
                Color32::TRANSPARENT
            };
            ui.painter().rect(
                rect,
                Rounding::same(12.0),
                fill,
                Stroke::new(
                    if active { 1.6_f32 } else { 1.0_f32 },
                    if active {
                        theme.accent.base
                    } else {
                        hairline(theme)
                    },
                ),
            );
            let color = if active {
                theme.accent_text()
            } else {
                theme.palette.text
            };
            let galley = ui.painter().layout_no_wrap(
                (*label).to_owned(),
                FontId::new(13.0, semibold()),
                color,
            );
            let icon_size = 16.0;
            let total = icon_size + 6.0 + galley.size().x;
            let start = rect.center().x - total * 0.5;
            icon.draw(
                ui.painter(),
                Rect::from_min_size(
                    Pos2::new(start, rect.center().y - icon_size * 0.5),
                    Vec2::splat(icon_size),
                ),
                color,
                1.5,
            );
            ui.painter().galley(
                Pos2::new(
                    start + icon_size + 6.0,
                    rect.center().y - galley.size().y * 0.5,
                ),
                galley,
                color,
            );
            // The active segment already has the accent border; the ring would double it.
            if focused && !active {
                focus.ring(ui, theme, rect);
            }
            response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, *label));
            if activated && !active {
                picked = Some(index);
            }
        }
    });
    picked
}

/// Height of a module row of the wizard, measured from the reference's `min-h-[68px]` row.
pub const MODULE_TILE_HEIGHT: f32 = 70.0;
/// Height of a template card of the wizard, measured from the reference's `min-h-[76px]` card.
pub const TEMPLATE_TILE_HEIGHT: f32 = 94.0;

/// Draws one selectable module row in the reference's layout: the icon on the left, the copy beside
/// it and the check mark in the top right corner.
#[allow(clippy::too_many_arguments)]
pub fn module_tile(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    salt: &str,
    icon: Icon,
    tint: Color32,
    title: &str,
    description: &str,
    selected: bool,
) -> bool {
    tile(
        ui,
        theme,
        focus,
        salt,
        icon,
        tint,
        title,
        description,
        selected,
        TileLayout::module(),
    )
}

/// Draws one selectable template card: a taller row with the icon beside the title and the
/// description underneath, like the reference's `min-h-[76px] p-3` card.
#[allow(clippy::too_many_arguments)]
pub fn template_tile(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    salt: &str,
    icon: Icon,
    tint: Color32,
    title: &str,
    description: &str,
    selected: bool,
) -> bool {
    tile(
        ui,
        theme,
        focus,
        salt,
        icon,
        tint,
        title,
        description,
        selected,
        TileLayout::template(),
    )
}

/// Geometry of one wizard tile (`min-h-[68px] p-2.5` module row or `min-h-[76px] p-3` card).
///
/// The reference draws the icon left of the copy in both cases; only the icon, the title size and
/// the row height differ. The values are the ones measured from the live reference at 1280x800.
#[derive(Clone, Copy)]
struct TileLayout {
    height: f32,
    padding: f32,
    icon: f32,
    gap: f32,
    title: f32,
    check: f32,
    round_check: bool,
}

impl TileLayout {
    fn module() -> Self {
        Self {
            height: MODULE_TILE_HEIGHT,
            padding: 11.0,
            icon: 28.0,
            gap: 10.0,
            title: 12.0,
            check: 16.0,
            round_check: false,
        }
    }

    fn template() -> Self {
        Self {
            height: TEMPLATE_TILE_HEIGHT,
            padding: 12.0,
            icon: 36.0,
            gap: 10.0,
            title: 13.0,
            check: 16.0,
            round_check: true,
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn tile(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    salt: &str,
    icon: Icon,
    tint: Color32,
    title: &str,
    description: &str,
    selected: bool,
    layout: TileLayout,
) -> bool {
    let id = ui.make_persistent_id(("socdof-tile", salt));
    let focused = focus.register(id);
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), layout.height),
        Sense::click(),
    );
    if response.clicked() {
        focus.set_focus(Some(id));
    }
    let activated = response.clicked() || focus.activate(id);
    let hovered = response.hovered() || focused;
    let panel = inset_fill(theme);
    let fill = if selected {
        crate::wallpaper::blend(panel, theme.accent.base, 0.10)
    } else if hovered {
        crate::wallpaper::blend(panel, Color32::WHITE, if dark(theme) { 0.04 } else { 0.0 })
    } else {
        panel
    };
    ui.painter().rect(
        rect,
        Rounding::same(ROW_RADIUS),
        fill,
        Stroke::new(
            if selected { 1.6_f32 } else { 1.0_f32 },
            if selected {
                theme.accent.base
            } else {
                hairline(theme)
            },
        ),
    );

    let icon_rect = Rect::from_min_size(
        Pos2::new(rect.left() + layout.padding, rect.top() + layout.padding),
        Vec2::splat(layout.icon),
    );
    paint_tile(ui.painter(), icon_rect, tint, icon, layout.icon * 0.44);

    // The copy keeps its own column beside the icon; the check mark of the reference sits in the
    // top right corner and never overlaps the text.
    let text_x = icon_rect.right() + layout.gap;
    let text_width = (rect.right() - layout.padding - layout.check - 8.0 - text_x).max(40.0);
    let title_galley = ui.painter().layout_no_wrap(
        title.to_owned(),
        FontId::new(layout.title, semibold()),
        theme.palette.text,
    );
    let title_top = rect.top() + layout.padding;
    ui.painter()
        .with_clip_rect(Rect::from_min_size(
            Pos2::new(text_x, title_top),
            Vec2::new(text_width, title_galley.size().y),
        ))
        .galley(
            Pos2::new(text_x, title_top),
            title_galley.clone(),
            theme.palette.text,
        );
    let description_top = title_top + title_galley.size().y + 2.0;
    let description_galley = ui.painter().layout(
        description.to_owned(),
        FontId::proportional(11.0),
        theme.palette.text_muted,
        text_width,
    );
    // Two description rows fit the reference's row; the third is clipped at the tile edge.
    let rows = description_galley.rows.len().clamp(1, 2);
    let description_height = description_galley
        .rows
        .get(rows - 1)
        .map_or(0.0, |row| row.rect.bottom());
    ui.painter()
        .with_clip_rect(Rect::from_min_size(
            Pos2::new(text_x, description_top),
            Vec2::new(text_width, description_height),
        ))
        .galley(
            Pos2::new(text_x, description_top),
            description_galley,
            theme.palette.text_muted,
        );

    let circle = Rect::from_center_size(
        Pos2::new(
            rect.right() - layout.padding - layout.check * 0.5,
            rect.top() + layout.padding + layout.check * 0.5 + 1.0,
        ),
        Vec2::splat(layout.check),
    );
    if selected {
        if layout.round_check {
            ui.painter()
                .circle_filled(circle.center(), layout.check * 0.5, theme.accent.base);
        } else {
            ui.painter()
                .rect_filled(circle, Rounding::same(4.0), theme.accent.base);
        }
        Icon::Check.draw(
            ui.painter(),
            Rect::from_center_size(circle.center(), Vec2::splat(11.0)),
            Color32::WHITE,
            2.0,
        );
    } else if layout.round_check {
        ui.painter().circle_stroke(
            circle.center(),
            layout.check * 0.5,
            Stroke::new(1.2_f32, hairline(theme)),
        );
    } else {
        ui.painter().rect_stroke(
            circle,
            Rounding::same(4.0),
            Stroke::new(1.2_f32, hairline(theme)),
        );
    }
    // A selected tile shows the accent border and the check mark; the ring would double it.
    if focused && !selected {
        focus.ring(ui, theme, rect);
    }
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, title));
    activated
}

/// Circular avatar with accent gradient, initials fallback and an optional image.
pub fn avatar(
    ui: &mut Ui,
    theme: &Theme,
    image: Option<&crate::wallpaper::CustomWallpaper>,
    initials: &str,
    size: f32,
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    draw_avatar(ui, theme, rect, image, initials);
}

/// Paints an avatar into an existing rectangle.
pub fn draw_avatar(
    ui: &mut Ui,
    theme: &Theme,
    rect: Rect,
    image: Option<&crate::wallpaper::CustomWallpaper>,
    initials: &str,
) {
    let center = rect.center();
    let radius = rect.width() * 0.5;
    if let Some(image) = image {
        let color_image = egui::ColorImage::from_rgba_unmultiplied(
            [image.width, image.height],
            image.pixels.as_slice(),
        );
        // The revision identifies the decoded picture, so two accounts never share a texture.
        let texture = ui.ctx().load_texture(
            format!("socdof-avatar-{:x}", image.revision),
            color_image,
            egui::TextureOptions::LINEAR,
        );
        // Draw the picture as a textured circle: a plain image rectangle would show its corners.
        let mut mesh = egui::Mesh::with_texture(texture.id());
        mesh.vertices.push(egui::epaint::Vertex {
            pos: center,
            uv: Pos2::new(0.5, 0.5),
            color: Color32::WHITE,
        });
        const SEGMENTS: usize = 48;
        for index in 0..=SEGMENTS {
            let angle = index as f32 / SEGMENTS as f32 * std::f32::consts::TAU;
            let (sin, cos) = angle.sin_cos();
            mesh.vertices.push(egui::epaint::Vertex {
                pos: center + Vec2::new(cos, sin) * radius,
                uv: Pos2::new(0.5 + cos * 0.5, 0.5 + sin * 0.5),
                color: Color32::WHITE,
            });
        }
        for index in 1..=SEGMENTS as u32 {
            mesh.indices.extend_from_slice(&[0, index, index + 1]);
        }
        ui.painter().add(egui::Shape::mesh(mesh));
        ui.painter()
            .circle_stroke(center, radius - 0.5, Stroke::new(1.0_f32, hairline(theme)));
        return;
    }
    if initials.is_empty() {
        ui.painter().circle_filled(
            center,
            radius,
            if dark(theme) {
                Color32::from_rgba_unmultiplied(255, 255, 255, 9)
            } else {
                Color32::from_rgb(0xe2, 0xe8, 0xf0)
            },
        );
        Icon::User.draw(
            ui.painter(),
            Rect::from_center_size(center, Vec2::splat(radius * 0.95)),
            theme.palette.text_muted,
            1.6,
        );
        return;
    }
    for layer in shadow_layers(
        rect,
        radius,
        ShadowStrength::Card,
        Color32::from_rgb(2, 6, 23),
    ) {
        ui.painter()
            .circle_filled(layer.rect.center(), layer.rect.width() * 0.5, layer.color);
    }
    ui.painter()
        .circle_filled(center, radius, theme.accent.base);
    ui.painter().circle_stroke(
        center,
        radius - 0.5,
        Stroke::new(1.0_f32, adjust(theme.accent.base, 28)),
    );
    let galley = ui.painter().layout_no_wrap(
        initials.to_owned(),
        FontId::new(radius * 0.72, semibold()),
        theme.palette.accent_on,
    );
    ui.painter().galley(
        center - galley.size() * 0.5,
        galley,
        theme.palette.accent_on,
    );
}

/// Draws the success toast of the sign-in screen (green card, check, two lines).
pub fn toast(ui: &mut Ui, theme: &Theme, title: &str, body: &str) {
    let width = 324.0;
    let response = egui::Frame::none()
        .fill(if dark(theme) {
            theme.palette.surface
        } else {
            Color32::WHITE
        })
        .stroke(Stroke::new(1.0_f32, with_alpha(theme.palette.success, 55)))
        .rounding(Rounding::same(14.0))
        .inner_margin(Margin::symmetric(14.0, 12.0))
        .show(ui, |ui| {
            ui.set_width(width);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
                ui.painter().circle_stroke(
                    rect.center(),
                    12.0,
                    Stroke::new(1.4_f32, theme.palette.success),
                );
                Icon::Check.draw(
                    ui.painter(),
                    Rect::from_center_size(rect.center(), Vec2::splat(12.0)),
                    theme.palette.success,
                    1.8,
                );
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(title)
                            .size(11.0)
                            .family(semibold())
                            .color(theme.palette.success),
                    );
                    ui.label(RichText::new(body).size(12.5).color(theme.palette.text));
                });
            });
        });
    let _ = response;
}

/// Initials of a display name, at most two letters.
pub fn initials(name: &str) -> String {
    let mut letters = name
        .split_whitespace()
        .filter_map(|word| word.chars().next())
        .take(2)
        .collect::<String>();
    if letters.is_empty() {
        letters = name.trim().chars().take(2).collect();
    }
    letters.to_uppercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initials_take_the_first_two_words() {
        assert_eq!(initials("Alex Administrator"), "AA");
        assert_eq!(initials("Test"), "T");
        assert_eq!(initials("  "), "");
        assert_eq!(initials("anna maria weber"), "AM");
    }

    #[test]
    fn card_widths_match_the_legacy_max_widths() {
        // `max-w-md` and `max-w-lg` at the default Tailwind scale.
        assert_eq!(LANGUAGE_CARD_WIDTH, 448.0);
        assert_eq!(WIZARD_CARD_WIDTH, 512.0);
    }
}
