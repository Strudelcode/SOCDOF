//! Design tokens ported one to one from the legacy stylesheet and accent presets.
//!
//! The values mirror `SOCDOF - TS/src/index.css` and `SOCDOF - TS/src/lib/accent.ts`, so a Rust
//! screen and the legacy screen pick the same colors. The legacy folder is reference only; nothing
//! here imports or executes TypeScript.

use egui::{Color32, Pos2, Rect};

/// Base spacing unit. The legacy layout uses an eight pixel rhythm.
pub const SPACING_UNIT: f32 = 8.0;
/// Corner radius of cards and panels.
pub const RADIUS_CARD: f32 = 16.0;
/// Corner radius of dialogs and floating desktop windows.
pub const RADIUS_DIALOG: f32 = 24.0;
/// Corner radius of buttons, inputs and badges.
pub const RADIUS_CONTROL: f32 = 12.0;
/// Height of a standard control.
pub const CONTROL_HEIGHT: f32 = 40.0;
/// Width of a confirmation or short prompt dialog.
pub const DIALOG_WIDTH_CONFIRM: f32 = 420.0;
/// Width of a standard form dialog.
pub const DIALOG_WIDTH_FORM: f32 = 560.0;
/// Width of a wide dialog, such as a batch list or a line editor.
pub const DIALOG_WIDTH_WIDE: f32 = 720.0;
/// Height of a text input and a select, measured on the reference's `px-3 py-2 text-xs` fields
/// (8 + 16 + 8 points of padding and text, plus the hairline border).
pub const FIELD_HEIGHT: f32 = 34.0;
/// Horizontal and vertical padding inside a text input. `px-3 py-2` of the reference
/// (`SettingsModule.tsx:2088`) is 12 x 8; the hairline sits outside the padding in egui as well.
pub const FIELD_PADDING: egui::Vec2 = egui::Vec2::new(12.0, 8.0);

// Settings spacing, measured from `SOCDOF - TS/src/components/apps/SettingsModule.tsx`. The
// reference composes it from Tailwind classes; one Tailwind step is 4 points (`gap-4` = 16 pt).

/// Inner padding of a settings section card: `rounded-3xl border p-4 sm:p-6` (line 2060/2076) =
/// 24 pt from the `sm` breakpoint on, which the desktop card uses.
pub const SETTINGS_CARD_PADDING: f32 = 24.0;
/// Gap between the card header and the hairline, and between the hairline and the first field
/// group: the header block and the form block each carry `p-6` around their shared border
/// (`border-b` at line 2060, `p-6` at line 2076).
pub const SETTINGS_HEADER_GAP: f32 = 24.0;
/// Gap between two field groups inside a card: the form body is `space-y-4` (line 2076) = 16 pt.
pub const SETTINGS_GROUP_GAP: f32 = 16.0;
/// Vertical gap between two field rows: every field grid is `gap-4` (lines 2077/2106) = 16 pt.
pub const SETTINGS_ROW_GAP: f32 = 16.0;
/// Gap between two columns of a field grid: `gap-4` = 16 pt.
pub const SETTINGS_COLUMN_GAP: f32 = 16.0;
/// Space between a field label and its input: `mb-1` (line 2079) = 4 pt.
pub const SETTINGS_LABEL_GAP: f32 = 4.0;
/// Space between an input and its help or error line: `mt-1` (line 1773) = 4 pt.
pub const SETTINGS_HELP_GAP: f32 = 4.0;
/// Width below which the reference stacks a field grid: its grids start at `sm` (640 pt,
/// `grid-cols-1 sm:grid-cols-2` at line 2077), so every multi-column row collapses below it.
pub const SETTINGS_FIELD_STACK: f32 = 640.0;
/// Gap between two section cards in the settings pane: `space-y-5 sm:space-y-6` (line 1750) =
/// 24 pt from `sm` on.
pub const SETTINGS_SECTION_GAP: f32 = 24.0;
/// Edge length of a taskbar button.
pub const TASKBAR_BUTTON: f32 = 36.0;
/// Font size of body text.
pub const FONT_BODY: f32 = 14.0;
/// Font size of secondary text.
pub const FONT_SMALL: f32 = 12.0;
/// Font size of section headings.
pub const FONT_HEADING: f32 = 18.0;
/// Font size of a screen title.
pub const FONT_TITLE: f32 = 24.0;
/// Inner padding of a card.
pub const CARD_PADDING: f32 = 16.0;

/// Built-in accent presets: id, label, base, hover, border, dark-mode text, light alpha percent.
const PRESETS: [(&str, &str, u32, u32, u32, u32, u8); 9] = [
    (
        "indigo",
        "Windows Indigo",
        0x4f46e5,
        0x4338ca,
        0x6366f1,
        0x818cf8,
        12,
    ),
    (
        "purple",
        "SOCDOF Aubergine",
        0x714b67,
        0x5a3b52,
        0x8e5f82,
        0xc084fc,
        14,
    ),
    (
        "blue",
        "Cyber Blue",
        0x2563eb,
        0x1d4ed8,
        0x3b82f6,
        0x60a5fa,
        12,
    ),
    (
        "emerald",
        "Emerald Green",
        0x059669,
        0x047857,
        0x10b981,
        0x34d399,
        12,
    ),
    (
        "sky",
        "Vibrant Sky",
        0x0284c7,
        0x0369a1,
        0x0ea5e9,
        0x38bdf8,
        12,
    ),
    (
        "amber",
        "Sunset Gold",
        0xd97706,
        0xb45309,
        0xf59e0b,
        0xfbbf24,
        12,
    ),
    (
        "rose",
        "Berry Rose",
        0xe11d48,
        0xbe123c,
        0xf43f5e,
        0xfb7185,
        12,
    ),
    (
        "teal",
        "Nordic Teal",
        0x0d9488,
        0x0f766e,
        0x14b8a6,
        0x2dd4bf,
        12,
    ),
    (
        "violet",
        "Neon Violet",
        0x7c3aed,
        0x6d28d9,
        0x8b5cf6,
        0xa78bfa,
        12,
    ),
];

/// One resolved accent color with the shades the legacy stylesheet derived from it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccentPreset {
    /// Stable id, `indigo`, `purple`, … or `custom_<hex>` for a user defined color.
    pub id: String,
    /// Human readable name shown in the settings screen.
    pub label: String,
    /// Base color used for filled primary controls.
    pub base: Color32,
    /// Darker shade for hovered primary controls.
    pub hover: Color32,
    /// Slightly lighter shade for borders and focus rings.
    pub border: Color32,
    /// Lighter shade used for text on dark surfaces.
    pub dark_text: Color32,
    /// Base color at low alpha, used for tinted surfaces.
    pub light: Color32,
    /// Base color at focus-ring alpha.
    pub ring: Color32,
}

impl AccentPreset {
    /// Resolves a preset by id or by hex value, falling back to indigo.
    ///
    /// Accepts `indigo`, `#4f46e5`, `4f46e5` and the three digit short form.
    pub fn resolve(id_or_hex: &str) -> Self {
        let value = id_or_hex.trim().to_lowercase();
        if let Some(preset) = PRESETS.iter().find(|preset| preset.0 == value) {
            return builtin(preset);
        }

        match parse_hex(&value) {
            Some(color) => match PRESETS.iter().find(|preset| from_hex(preset.2) == color) {
                Some(preset) => builtin(preset),
                None => Self::custom(color),
            },
            None => builtin(&PRESETS[0]),
        }
    }

    /// Derives a preset from a user defined color, matching the legacy brightness steps.
    pub fn custom(base: Color32) -> Self {
        Self {
            id: format!("custom_{}", hex(base).trim_start_matches('#')),
            label: "Color Picasso".to_string(),
            base,
            hover: adjust(base, -25),
            border: adjust(base, 20),
            dark_text: adjust(base, 45),
            light: with_alpha(base, 14),
            ring: with_alpha(base, 35),
        }
    }

    /// Harmonic companion color for charts and dual indicators.
    pub fn companion(&self) -> CompanionColor {
        companion_for(self.base)
    }
}

/// A second color that stays distinguishable from the accent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompanionColor {
    /// Base color of the companion.
    pub base: Color32,
    /// Darker shade for hover states.
    pub hover: Color32,
    /// Lighter shade for borders.
    pub border: Color32,
    /// Base color at eighteen percent alpha.
    pub light: Color32,
}

/// All built-in accent ids in display order.
pub fn preset_ids() -> impl Iterator<Item = &'static str> {
    PRESETS.iter().map(|preset| preset.0)
}

/// Formats a color as `#rrggbb`.
pub fn hex(color: Color32) -> String {
    format!("#{:02x}{:02x}{:02x}", color.r(), color.g(), color.b())
}

/// Parses `#rgb`, `#rrggbb`, `rgb` or `rrggbb`, ignoring surrounding whitespace.
pub fn parse_hex(text: &str) -> Option<Color32> {
    let mut clean: String = text.trim().trim_start_matches('#').to_lowercase();
    if !clean.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    if clean.len() == 3 {
        clean = clean.chars().flat_map(|c| [c, c]).collect();
    }
    if clean.len() < 6 {
        return None;
    }
    let channel = |range: std::ops::Range<usize>| u8::from_str_radix(&clean[range], 16).ok();
    Some(Color32::from_rgb(
        channel(0..2)?,
        channel(2..4)?,
        channel(4..6)?,
    ))
}

/// Applies the same brightness step the legacy `adjustHex` helper used.
pub fn adjust(color: Color32, amount: i32) -> Color32 {
    let shift = |value: u8| (i32::from(value) + amount).clamp(0, 255) as u8;
    Color32::from_rgb(shift(color.r()), shift(color.g()), shift(color.b()))
}

/// Sets the alpha channel of a color, keeping the RGB values.
pub fn with_alpha(color: Color32, alpha_percent: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(
        color.r(),
        color.g(),
        color.b(),
        (u32::from(alpha_percent.min(100)) * 255 / 100) as u8,
    )
}

/// Strength of the soft drop shadow behind cards, dialogs and windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShadowStrength {
    /// Resting card or panel.
    Card,
    /// Hovered or focused card.
    Hover,
    /// Dialog or floating desktop window.
    Dialog,
}

impl ShadowStrength {
    /// Spread in points, added alpha in percent and number of stacked layers.
    fn params(self) -> (f32, f32, usize) {
        match self {
            ShadowStrength::Card => (10.0, 12.0, 6),
            ShadowStrength::Hover => (16.0, 26.0, 8),
            ShadowStrength::Dialog => (18.0, 22.0, 10),
        }
    }
}

/// One layer of a soft drop shadow.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShadowLayer {
    /// Rectangle to fill.
    pub rect: Rect,
    /// Corner radius of that rectangle.
    pub rounding: f32,
    /// Translucent fill.
    pub color: Color32,
}

/// Builds the layers of the soft shadow under `rect`, widest first.
///
/// egui cannot blur. The legacy stylesheet draws `0 4px 20px -2px rgba(accent, .07)`, so the same
/// falloff is painted as a stack of rounded rectangles that grow outwards with one small alpha each:
/// far from the surface only the widest layer covers, close to it every layer overlaps, which is the
/// soft halo of the legacy cards without a blur pass.
pub fn shadow_layers(
    rect: Rect,
    rounding: f32,
    strength: ShadowStrength,
    tint: Color32,
) -> Vec<ShadowLayer> {
    let (spread, alpha, rings) = strength.params();
    let per_layer = (alpha / rings as f32).round().max(1.0) as u8;
    let color = with_alpha(tint, per_layer);
    let mut layers = Vec::with_capacity(rings);
    for ring in (1..=rings).rev() {
        let grow = spread * ring as f32 / rings as f32;
        layers.push(ShadowLayer {
            rect: Rect::from_min_max(
                Pos2::new(rect.min.x - grow, rect.min.y - grow + 2.0),
                Pos2::new(rect.max.x + grow, rect.max.y + grow + 2.0),
            ),
            rounding: rounding + grow,
            color,
        });
    }
    layers
}

/// Blends two colors, `t` being the weight of `b`.
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let channel = |x: u8, y: u8| (f32::from(x) * (1.0 - t) + f32::from(y) * t).round() as u8;
    Color32::from_rgb(
        channel(a.r(), b.r()),
        channel(a.g(), b.g()),
        channel(a.b(), b.b()),
    )
}

/// Color at `t` along a gradient with two or three stops.
pub fn gradient_color(stops: &[Color32], t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    match stops {
        [] => Color32::TRANSPARENT,
        [only] => *only,
        [first, second] => mix_oklab(*first, *second, t),
        [first, middle, last, ..] => {
            if t < 0.5 {
                mix_oklab(*first, *middle, t * 2.0)
            } else {
                mix_oklab(*middle, *last, (t - 0.5) * 2.0)
            }
        }
    }
}

/// Mixes two colors in OKLab, the space the reference's Tailwind 4 gradients interpolate in.
///
/// Every `bg-gradient-*` utility in the reference emits `in oklab` (Tailwind 4's default), so a
/// two-stop brand gradient passes through different mid tones than a straight sRGB lerp. Mixing in
/// OKLab is what keeps the middle of a tile the same shade as the browser's.
pub fn mix_oklab(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let (la, aa, ba) = to_oklab(a);
    let (lb, ab, bb) = to_oklab(b);
    from_oklab(la + (lb - la) * t, aa + (ab - aa) * t, ba + (bb - ba) * t)
}

/// Converts an sRGB color to OKLab.
fn to_oklab(color: Color32) -> (f32, f32, f32) {
    let linear = |v: u8| {
        let c = f32::from(v) / 255.0;
        if c <= 0.040_45 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let (r, g, b) = (linear(color.r()), linear(color.g()), linear(color.b()));
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_8 * b).cbrt();
    (
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    )
}

/// Converts an OKLab triple back to sRGB, clamping to the displayable range.
fn from_oklab(l: f32, a: f32, b: f32) -> Color32 {
    let l_ = l + 0.396_337_78 * a + 0.215_803_76 * b;
    let m_ = l - 0.105_561_346 * a - 0.063_854_17 * b;
    let s_ = l - 0.089_484_18 * a - 1.291_485_5 * b;
    let (l3, m3, s3) = (l_ * l_ * l_, m_ * m_ * m_, s_ * s_ * s_);
    let r = 4.076_741_7 * l3 - 3.307_711_6 * m3 + 0.230_969_94 * s3;
    let g = -1.268_438 * l3 + 2.609_757_4 * m3 - 0.341_319_38 * s3;
    let bb = -0.004_196_086_3 * l3 - 0.703_418_6 * m3 + 1.707_614_7 * s3;
    let encode = |c: f32| {
        let c = c.clamp(0.0, 1.0);
        let v = if c <= 0.003_130_8 {
            12.92 * c
        } else {
            1.055 * c.powf(1.0 / 2.4) - 0.055
        };
        (v * 255.0).round().clamp(0.0, 255.0) as u8
    };
    Color32::from_rgb(encode(r), encode(g), encode(bb))
}

/// Paints a rounded rectangle filled with a diagonal gradient, top left to bottom right.
///
/// egui has no gradient brush, so the surface is a triangle fan: centre and rounded outline carry
/// the stop colors, which keeps the corners rounded and the blend smooth without an image. Two
/// stops blend once, three honour the middle one like the legacy `from-… via-… to-…` tiles.
pub fn gradient_round_rect(painter: &egui::Painter, rect: Rect, rounding: f32, stops: &[Color32]) {
    rounded_gradient(painter, rect, rounding, stops, GradientAxis::Diagonal);
}

/// Paints a rounded rectangle with the gradient running left to right (`bg-gradient-to-r`).
///
/// The taskbar pills wash horizontally while the icon tiles run diagonally, so the axis has to be
/// part of the call: parameterising a horizontal gradient by the diagonal tilts it visibly on a wide
/// pill.
pub fn gradient_round_rect_r(
    painter: &egui::Painter,
    rect: Rect,
    rounding: f32,
    stops: &[Color32],
) {
    rounded_gradient(painter, rect, rounding, stops, GradientAxis::Horizontal);
}

/// Direction the stops of a rounded gradient run in.
#[derive(Clone, Copy)]
enum GradientAxis {
    /// `bg-gradient-to-br`: corner to corner.
    Diagonal,
    /// `bg-gradient-to-r`: left edge to right edge, constant per column.
    Horizontal,
}

/// Paints the rounded gradient mesh shared by the two axes.
fn rounded_gradient(
    painter: &egui::Painter,
    rect: Rect,
    rounding: f32,
    stops: &[Color32],
    axis: GradientAxis,
) {
    /// Arc segments per corner; enough for a smooth outline at tile size.
    const ARC_STEPS: usize = 6;
    let radius = rounding.max(0.0).min(rect.width().min(rect.height()) * 0.5);
    let diagonal = (rect.width() + rect.height()).max(1.0);
    let color_at = |pos: Pos2| {
        let t = match axis {
            GradientAxis::Diagonal => ((pos.x - rect.min.x) + (pos.y - rect.min.y)) / diagonal,
            GradientAxis::Horizontal => (pos.x - rect.min.x) / rect.width().max(1.0),
        };
        gradient_color(stops, t)
    };
    let mut mesh = egui::Mesh::default();
    mesh.vertices.push(egui::epaint::Vertex {
        pos: rect.center(),
        uv: egui::epaint::WHITE_UV,
        color: gradient_color(stops, 0.5),
    });
    let corners = [
        (
            Pos2::new(rect.min.x + radius, rect.min.y + radius),
            180.0_f32,
        ),
        (Pos2::new(rect.max.x - radius, rect.min.y + radius), 270.0),
        (Pos2::new(rect.max.x - radius, rect.max.y - radius), 0.0),
        (Pos2::new(rect.min.x + radius, rect.max.y - radius), 90.0),
    ];
    for (center, start) in corners {
        for step in 0..=ARC_STEPS {
            let angle = (start + 90.0 * step as f32 / ARC_STEPS as f32).to_radians();
            let pos = Pos2::new(
                center.x + radius * angle.cos(),
                center.y + radius * angle.sin(),
            );
            mesh.vertices.push(egui::epaint::Vertex {
                pos,
                uv: egui::epaint::WHITE_UV,
                color: color_at(pos),
            });
        }
    }
    let rim = (mesh.vertices.len() - 1) as u32;
    for index in 0..rim {
        mesh.add_triangle(0, 1 + index, 1 + (index + 1) % rim);
    }
    painter.add(egui::Shape::mesh(mesh));
}

/// Hue of a color in degrees, rounded like the legacy helper.
pub fn hue(color: Color32) -> u16 {
    let r = f32::from(color.r()) / 255.0;
    let g = f32::from(color.g()) / 255.0;
    let b = f32::from(color.b()) / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let raw = if (max - min).abs() < f32::EPSILON {
        0.0
    } else if max == r {
        ((g - b) / (max - min) + if g < b { 6.0 } else { 0.0 }) * 60.0
    } else if max == g {
        ((b - r) / (max - min) + 2.0) * 60.0
    } else {
        ((r - g) / (max - min) + 4.0) * 60.0
    };
    raw.round() as u16 % 360
}

/// Picks a companion color that never clashes with green or cyan accents.
pub fn companion_for(color: Color32) -> CompanionColor {
    let companion = match hue(color) {
        65..=185 => Color32::from_rgb(0x63, 0x66, 0xf1),
        186..=325 => Color32::from_rgb(0xf5, 0x9e, 0x0b),
        _ => Color32::from_rgb(0x63, 0x66, 0xf1),
    };
    CompanionColor {
        base: companion,
        hover: adjust(companion, -20),
        border: adjust(companion, 20),
        light: with_alpha(companion, 18),
    }
}

fn builtin(preset: &(&str, &str, u32, u32, u32, u32, u8)) -> AccentPreset {
    AccentPreset {
        id: preset.0.to_string(),
        label: preset.1.to_string(),
        base: from_hex(preset.2),
        hover: from_hex(preset.3),
        border: from_hex(preset.4),
        dark_text: from_hex(preset.5),
        light: with_alpha(from_hex(preset.2), preset.6),
        ring: with_alpha(from_hex(preset.2), 35),
    }
}

fn from_hex(value: u32) -> Color32 {
    Color32::from_rgb(
        ((value >> 16) & 0xff) as u8,
        ((value >> 8) & 0xff) as u8,
        (value & 0xff) as u8,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_match_the_legacy_values() {
        let indigo = AccentPreset::resolve("indigo");
        assert_eq!(hex(indigo.base), "#4f46e5");
        assert_eq!(hex(indigo.hover), "#4338ca");
        assert_eq!(hex(indigo.border), "#6366f1");
        assert_eq!(hex(indigo.dark_text), "#818cf8");
        assert_eq!(indigo.light.a(), 30);

        let purple = AccentPreset::resolve("#714B67");
        assert_eq!(purple.id, "purple");
        assert_eq!(hex(purple.base), "#714b67");
        assert_eq!(purple.light.a(), 35);

        assert_eq!(AccentPreset::resolve("unknown").id, "indigo");
        assert_eq!(preset_ids().count(), 9);
    }

    #[test]
    fn shadow_layers_grow_and_stack_outwards() {
        let rect = Rect::from_min_size(Pos2::new(10.0, 20.0), egui::vec2(200.0, 120.0));
        let layers = shadow_layers(
            rect,
            RADIUS_CARD,
            ShadowStrength::Card,
            Color32::from_rgb(0x4f, 0x46, 0xe5),
        );
        assert_eq!(layers.len(), 6);
        assert!(layers[0].rect.width() > layers[5].rect.width());
        assert!(layers[0].rounding > layers[5].rounding);
        // The shadow hangs two points low, like the legacy `0 4px 20px` box shadow.
        assert!(layers
            .iter()
            .all(|layer| layer.rect.width() >= rect.width()));
        assert!(layers
            .iter()
            .all(|layer| layer.rect.height() >= rect.height()));
        assert_eq!(layers[0].rect.center().x, rect.center().x);
        assert!(layers.iter().all(|layer| layer.color == layers[0].color));
        assert!(layers[0].color.a() < 12, "one layer stays faint");
    }

    #[test]
    fn custom_accent_derives_the_legacy_shades() {
        let custom = AccentPreset::resolve("#123456");
        assert_eq!(custom.id, "custom_123456");
        assert_eq!(hex(custom.hover), "#001b3d");
        assert_eq!(hex(custom.border), "#26486a");
        assert_eq!(hex(custom.dark_text), "#3f6183");
        assert_eq!(custom.light.a(), 35);
        assert_eq!(custom.label, "Color Picasso");
    }

    #[test]
    fn parses_short_and_long_hex_values() {
        assert_eq!(hex(parse_hex("#4f4").expect("hex")), "#44ff44");
        assert_eq!(hex(parse_hex("4f46e5").expect("hex")), "#4f46e5");
        assert!(parse_hex("#zzzzzz").is_none());
        assert!(parse_hex("12").is_none());
    }

    #[test]
    fn companion_avoids_green_clashes() {
        // Green and teal accents get indigo so chart series stay distinguishable.
        assert_eq!(
            hex(companion_for(parse_hex("#059669").expect("hex")).base),
            "#6366f1"
        );
        // Blue and purple accents get warm amber.
        assert_eq!(
            hex(companion_for(parse_hex("#2563eb").expect("hex")).base),
            "#f59e0b"
        );
        assert_eq!(
            hex(companion_for(parse_hex("#7c3aed").expect("hex")).base),
            "#f59e0b"
        );
        // Warm accents get indigo back.
        assert_eq!(
            hex(companion_for(parse_hex("#e11d48").expect("hex")).base),
            "#6366f1"
        );
    }

    #[test]
    fn hue_matches_the_legacy_reference() {
        assert_eq!(hue(parse_hex("#4f46e5").expect("hex")), 243);
        assert_eq!(hue(parse_hex("#059669").expect("hex")), 161);
        assert_eq!(hue(parse_hex("#e11d48").expect("hex")), 347);
    }
}
