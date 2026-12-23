//! Appearance resolution and the egui style built from the design tokens.
//!
//! The theme is applied once per frame before the first widget is drawn, so the window never
//! flashes the wrong appearance while starting.

use egui::{Color32, Context, FontFamily, FontId, Rounding, Stroke, TextStyle, Vec2};
use socdof_core::domain::settings::ThemeMode;

use crate::tokens::{
    AccentPreset, CONTROL_HEIGHT, FONT_BODY, FONT_HEADING, FONT_SMALL, RADIUS_CONTROL, SPACING_UNIT,
};

/// Detects the current operating-system light/dark preference without changing it.
///
/// Returns `None` when the platform exposes no readable preference. The native desktop host can
/// then fall back to the windowing backend's initial appearance.
pub fn detect_system_appearance() -> Option<Appearance> {
    #[cfg(target_os = "windows")]
    {
        let output = std::process::Command::new("reg")
            .args([
                "query",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
                "/v",
                "AppsUseLightTheme",
            ])
            .output()
            .ok()?;
        parse_windows_theme(&String::from_utf8_lossy(&output.stdout))
    }

    #[cfg(target_os = "macos")]
    {
        let output = std::process::Command::new("defaults")
            .args(["read", "-g", "AppleInterfaceStyle"])
            .output()
            .ok()?;
        if !output.status.success() {
            Some(Appearance::Light)
        } else if String::from_utf8_lossy(&output.stdout)
            .trim()
            .eq_ignore_ascii_case("dark")
        {
            Some(Appearance::Dark)
        } else {
            Some(Appearance::Light)
        }
    }

    #[cfg(target_os = "linux")]
    {
        let gnome_appearance = std::process::Command::new("gsettings")
            .args(["get", "org.gnome.desktop.interface", "color-scheme"])
            .output()
            .ok()
            .filter(|output| output.status.success())
            .and_then(|output| parse_gnome_color_scheme(&String::from_utf8_lossy(&output.stdout)));
        let toolkit_appearance = std::env::var("GTK_THEME")
            .ok()
            .and_then(|theme| parse_gtk_theme(&theme));
        let kde_appearance = std::env::var("HOME")
            .ok()
            .and_then(|home| std::fs::read_to_string(format!("{home}/.config/kdeglobals")).ok())
            .and_then(|config| {
                config
                    .lines()
                    .find_map(|line| line.strip_prefix("ColorScheme=").and_then(parse_gtk_theme))
            });
        gnome_appearance.or(toolkit_appearance).or(kde_appearance)
    }

    #[cfg(target_arch = "wasm32")]
    {
        None
    }

    #[cfg(not(any(
        target_os = "windows",
        target_os = "macos",
        target_os = "linux",
        target_arch = "wasm32"
    )))]
    {
        None
    }
}

#[cfg(any(target_os = "windows", test))]
fn parse_windows_theme(output: &str) -> Option<Appearance> {
    let value = output.split_whitespace().last()?;
    if value.ends_with("0x0") {
        Some(Appearance::Dark)
    } else if value.ends_with("0x1") {
        Some(Appearance::Light)
    } else {
        None
    }
}

#[cfg(any(target_os = "linux", test))]
fn parse_gnome_color_scheme(output: &str) -> Option<Appearance> {
    let value = output
        .trim()
        .trim_matches(|character| character == char::from(39) || character == '"');
    if value.eq_ignore_ascii_case("prefer-dark") {
        Some(Appearance::Dark)
    } else if value.eq_ignore_ascii_case("prefer-light") {
        Some(Appearance::Light)
    } else {
        None
    }
}

#[cfg(any(target_os = "linux", test))]
fn parse_gtk_theme(output: &str) -> Option<Appearance> {
    let theme = output.trim();
    if theme.to_ascii_lowercase().contains("dark") {
        Some(Appearance::Dark)
    } else if !theme.is_empty() {
        Some(Appearance::Light)
    } else {
        None
    }
}

/// Concrete appearance after `ThemeMode::System` has been resolved against the operating system.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Appearance {
    /// Light surfaces.
    Light,
    /// Dark surfaces.
    Dark,
}

impl Appearance {
    /// Resolves the stored mode against the operating system preference.
    pub fn resolve(mode: ThemeMode, system_dark: bool) -> Self {
        match mode {
            ThemeMode::Light => Self::Light,
            ThemeMode::Dark => Self::Dark,
            ThemeMode::System => {
                if system_dark {
                    Self::Dark
                } else {
                    Self::Light
                }
            }
        }
    }

    /// Whether this appearance is dark.
    pub fn is_dark(self) -> bool {
        matches!(self, Self::Dark)
    }
}

/// Surfaces, text and status colors of one appearance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    /// Window background behind panels.
    pub background: Color32,
    /// Card and dialog surface.
    pub surface: Color32,
    /// Recessed surface, table stripes and input backgrounds.
    pub surface_muted: Color32,
    /// Hairline borders.
    pub border: Color32,
    /// Primary text.
    pub text: Color32,
    /// Secondary and hint text.
    pub text_muted: Color32,
    /// Success status.
    pub success: Color32,
    /// Warning status.
    pub warning: Color32,
    /// Destructive status.
    pub danger: Color32,
    /// Text drawn on top of a filled accent control.
    pub accent_on: Color32,
}

impl Palette {
    /// Palette of an appearance, using the legacy surface and text values.
    pub fn of(appearance: Appearance) -> Self {
        match appearance {
            Appearance::Light => Self {
                background: Color32::from_rgb(0xf6, 0xf8, 0xfb),
                surface: Color32::from_rgb(0xff, 0xff, 0xff),
                surface_muted: Color32::from_rgb(0xf1, 0xf5, 0xf9),
                border: Color32::from_rgb(0xe2, 0xe8, 0xf0),
                text: Color32::from_rgb(0x0f, 0x17, 0x2a),
                text_muted: Color32::from_rgb(0x5b, 0x6b, 0x80),
                success: Color32::from_rgb(0x04, 0x78, 0x57),
                warning: Color32::from_rgb(0xb4, 0x53, 0x09),
                danger: Color32::from_rgb(0xbe, 0x12, 0x3c),
                accent_on: Color32::WHITE,
            },
            Appearance::Dark => Self {
                background: Color32::from_rgb(0x02, 0x06, 0x17),
                surface: Color32::from_rgb(0x0f, 0x17, 0x2a),
                surface_muted: Color32::from_rgb(0x1e, 0x29, 0x3b),
                border: Color32::from_rgb(0x33, 0x41, 0x55),
                text: Color32::from_rgb(0xf8, 0xfa, 0xfc),
                text_muted: Color32::from_rgb(0x94, 0xa3, 0xb8),
                success: Color32::from_rgb(0x34, 0xd3, 0x99),
                warning: Color32::from_rgb(0xfb, 0xbf, 0x24),
                danger: Color32::from_rgb(0xfb, 0x71, 0x85),
                accent_on: Color32::WHITE,
            },
        }
    }
}

/// Relative luminance of a colour in the WCAG 2.1 sense.
fn relative_luminance(color: Color32) -> f32 {
    let channel = |value: u8| {
        let value = f32::from(value) / 255.0;
        if value <= 0.03928 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(color.r()) + 0.7152 * channel(color.g()) + 0.0722 * channel(color.b())
}

/// WCAG contrast ratio of two opaque colours.
pub fn contrast_ratio(first: Color32, second: Color32) -> f32 {
    let a = relative_luminance(first);
    let b = relative_luminance(second);
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Text colour with the higher contrast on a filled status chip or button.
///
/// The light danger and warning tones are dark enough for white text, while their dark-theme
/// tones are bright semantic colours where white text dropped to a 2–3:1 contrast. Choosing the
/// better of white and the dark body ink keeps every filled status control readable.
pub fn contrast_text(background: Color32) -> Color32 {
    let ink = Color32::from_rgb(0x0f, 0x17, 0x2a);
    if contrast_ratio(background, Color32::WHITE) >= contrast_ratio(background, ink) {
        Color32::WHITE
    } else {
        ink
    }
}

/// Resolved appearance, palette and accent of one screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Theme {
    /// Resolved light or dark appearance.
    pub appearance: Appearance,
    /// Colors of that appearance.
    pub palette: Palette,
    /// Selected accent.
    pub accent: AccentPreset,
}

impl Theme {
    /// Builds a theme from an appearance and an accent id or hex value.
    pub fn new(appearance: Appearance, accent: impl AsRef<str>) -> Self {
        Self {
            appearance,
            palette: Palette::of(appearance),
            accent: AccentPreset::resolve(accent.as_ref()),
        }
    }

    /// Harmonic second color for status dots and dual indicators.
    pub fn companion(&self) -> crate::tokens::CompanionColor {
        self.accent.companion()
    }

    /// Text color of accent-colored labels, lightened on dark surfaces.
    pub fn accent_text(&self) -> Color32 {
        if self.appearance.is_dark() {
            self.accent.dark_text
        } else {
            self.accent.base
        }
    }

    /// Applies spacing, rounding and colors to the egui context.
    pub fn apply(&self, ctx: &Context) {
        install_fonts(ctx);
        let mut visuals = match self.appearance {
            Appearance::Light => egui::Visuals::light(),
            Appearance::Dark => egui::Visuals::dark(),
        };
        visuals.panel_fill = self.palette.background;
        visuals.window_fill = self.palette.surface;
        visuals.extreme_bg_color = self.palette.surface_muted;
        visuals.faint_bg_color = self.palette.surface_muted;
        // No global override: `override_text_color` also flattened egui's weak text colour, so
        // every placeholder in a form looked like a real value. The widget foreground colours below
        // already carry the theme text colour.
        visuals.override_text_color = None;
        visuals.hyperlink_color = self.accent_text();
        visuals.selection.bg_fill = self.accent.light;
        visuals.selection.stroke = Stroke::new(1.0_f32, self.accent.base);

        let widgets = &mut visuals.widgets;
        widgets.noninteractive.bg_fill = self.palette.surface;
        widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, self.palette.border);
        widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, self.palette.text);
        widgets.inactive.weak_bg_fill = self.palette.surface_muted;
        widgets.inactive.bg_fill = self.palette.surface_muted;
        widgets.inactive.bg_stroke = Stroke::new(1.0_f32, self.palette.border);
        widgets.inactive.fg_stroke = Stroke::new(1.0_f32, self.palette.text);
        widgets.hovered.weak_bg_fill = self.accent.light;
        widgets.hovered.bg_fill = self.palette.surface;
        widgets.hovered.bg_stroke = Stroke::new(1.0_f32, self.accent.border);
        widgets.hovered.fg_stroke = Stroke::new(1.0_f32, self.palette.text);
        widgets.active.weak_bg_fill = self.accent.light;
        widgets.active.bg_fill = self.palette.surface;
        widgets.active.bg_stroke = Stroke::new(1.0_f32, self.accent.base);
        widgets.active.fg_stroke = Stroke::new(1.0_f32, self.palette.text);
        // Open combo boxes and menus share the same contrast as hovered controls.
        widgets.open.weak_bg_fill = self.accent.light;
        widgets.open.bg_fill = self.palette.surface;
        widgets.open.bg_stroke = Stroke::new(1.0_f32, self.accent.border);
        widgets.open.fg_stroke = Stroke::new(1.0_f32, self.palette.text);
        for widget in [
            &mut widgets.noninteractive,
            &mut widgets.inactive,
            &mut widgets.hovered,
            &mut widgets.active,
            &mut widgets.open,
        ] {
            widget.rounding = Rounding::same(RADIUS_CONTROL);
        }

        // Popup menus and dialogs share the card hairline, so floating surfaces never fall back
        // to egui's neutral gray border.
        visuals.window_stroke = Stroke::new(1.0_f32, self.palette.border);
        visuals.menu_rounding = Rounding::same(RADIUS_CONTROL);

        ctx.set_visuals(visuals);
        ctx.style_mut(|style| {
            style.spacing.item_spacing = Vec2::splat(SPACING_UNIT);
            style.spacing.button_padding = Vec2::new(14.0, 8.0);
            style.spacing.interact_size = Vec2::new(0.0, CONTROL_HEIGHT);
            // Transitions across the shell stay short and calm; the hover states and the view
            // fade use the same timing rhythm.
            style.animation_time = 0.12;
            // The legacy app styles scrollbars at six pixels with a translucent thumb. The bar
            // stays floating so content does not shift, but its thumb is longer, calmer and only
            // shows while the pointer is over the area or the user is scrolling.
            let mut scroll = style.spacing.scroll;
            scroll.floating = true;
            scroll.bar_width = 6.0;
            scroll.floating_width = 4.0;
            scroll.floating_allocated_width = 0.0;
            scroll.handle_min_length = 28.0;
            scroll.bar_inner_margin = 4.0;
            scroll.dormant_background_opacity = 0.0;
            scroll.active_background_opacity = 0.18;
            scroll.interact_background_opacity = 0.32;
            scroll.dormant_handle_opacity = 0.0;
            scroll.active_handle_opacity = 0.45;
            scroll.interact_handle_opacity = 0.85;
            style.spacing.scroll = scroll;
            style.text_styles = [
                (
                    TextStyle::Body,
                    FontId::new(FONT_BODY, FontFamily::Proportional),
                ),
                (
                    TextStyle::Button,
                    FontId::new(FONT_BODY, FontFamily::Name("Semibold".into())),
                ),
                (
                    TextStyle::Small,
                    FontId::new(FONT_SMALL, FontFamily::Proportional),
                ),
                (
                    TextStyle::Heading,
                    FontId::new(FONT_HEADING, FontFamily::Name("Semibold".into())),
                ),
                (
                    TextStyle::Monospace,
                    FontId::new(FONT_BODY, FontFamily::Monospace),
                ),
            ]
            .into();
            // No global override here either: it would paint every hint text in the value colour,
            // so an empty field looked filled in. Labels and widgets read the palette from the
            // widget styles above; fields that need another colour set it on the `TextEdit`.
        });
    }
}

/// Bundled UI font family for labels the legacy app sets in semibold.
pub fn semibold() -> FontFamily {
    FontFamily::Name("Semibold".into())
}

/// Family of the bundled Light weight, for the oversized clock of the sign-in screen.
pub fn light() -> FontFamily {
    FontFamily::Name("Light".into())
}

/// Bold JetBrains Mono, for the taskbar clock and other run-in monospace labels.
pub fn mono_bold() -> FontFamily {
    FontFamily::Name("MonoBold".into())
}

/// Extra bold face for the `font-extrabold` and `font-black` text of the legacy app.
pub fn heavy() -> FontFamily {
    FontFamily::Name("Heavy".into())
}

/// Context with the bundled fonts installed, used by the headless renders and the tests.
pub fn headless_context() -> Context {
    let ctx = Context::default();
    install_fonts(&ctx);
    // Headless renders (tests, snapshots, preview scenes) are single frames: motion is reduced so
    // every element is painted at its settled state. Real hosts enable motion per frame.
    crate::motion::set_reduced(&ctx, true);
    ctx
}

/// Installs the bundled Source Sans 3 faces once per context.
///
/// egui cannot read system fonts, so the legacy face is bundled as static instances of the
/// variable font: the interface ships Plus Jakarta Sans Regular and SemiBold, the exact family the
/// TypeScript edition loads from `index.html`, so both editions set type the same way. The egui
/// defaults stay behind it as glyph fallback. Semibold lives in its own family because egui has no
/// synthetic bold.
/// Identifier of the base text sizes the font scale multiplies.
fn text_scale_base_id() -> egui::Id {
    egui::Id::new("socdof-text-scale-base")
}

/// Scales every text style by `factor`, relative to the sizes installed for `1.0`.
///
/// ``Personalisierung & Farben`` sets the root font size in the reference; this edition scales the
/// text styles instead of the egui zoom factor, because a zoom also shrinks the point-space the
/// hosts lay their windows out in — in the browser the desktop then painted into a larger region
/// than the panel and lost its taskbar. The base sizes are captured once, so the scale can be
/// applied on every frame without compounding.
pub fn apply_text_scale(ctx: &Context, factor: f32) {
    let factor = factor.clamp(0.5, 2.0);
    let id = text_scale_base_id();
    let base = ctx
        .data(|data| data.get_temp::<Vec<(egui::TextStyle, egui::FontId)>>(id))
        .unwrap_or_else(|| {
            let styles = ctx
                .style()
                .text_styles
                .clone()
                .into_iter()
                .collect::<Vec<_>>();
            ctx.data_mut(|data| data.insert_temp(id, styles.clone()));
            styles
        });
    let scaled = base
        .into_iter()
        .map(|(style, font)| {
            let family = font.family.clone();
            (style, egui::FontId::new(font.size * factor, family))
        })
        .collect::<Vec<_>>();
    ctx.style_mut(|style| {
        for (text_style, font) in scaled {
            style.text_styles.insert(text_style, font);
        }
    });
}

/// Current text scale, relative to the sizes installed for `1.0`.
///
/// Rows that hold fixed-width cells use it to grow with their text, so a text size above the
/// default never cuts a cell in half.
pub fn text_scale(ctx: &Context) -> f32 {
    let base = ctx
        .data(|data| data.get_temp::<Vec<(egui::TextStyle, egui::FontId)>>(text_scale_base_id()));
    let Some(base) = base else {
        return 1.0;
    };
    let Some((_, base_font)) = base
        .iter()
        .find(|(style, _)| *style == egui::TextStyle::Body)
    else {
        return 1.0;
    };
    ctx.style()
        .text_styles
        .get(&egui::TextStyle::Body)
        .filter(|_| base_font.size > 0.0)
        .map(|font| (font.size / base_font.size).clamp(0.5, 2.0))
        .unwrap_or(1.0)
}

/// Registers the bundled Jakarta and mono families once per context.
pub fn install_fonts(ctx: &Context) {
    let key = egui::Id::new("socdof-fonts");
    if ctx.data(|data| data.get_temp::<bool>(key).unwrap_or(false)) {
        return;
    }
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "jakarta".to_owned(),
        egui::FontData::from_static(include_bytes!(
            "../assets/fonts/PlusJakartaSans-Regular.ttf"
        )),
    );
    fonts.font_data.insert(
        "jakarta-semibold".to_owned(),
        egui::FontData::from_static(include_bytes!(
            "../assets/fonts/PlusJakartaSans-SemiBold.ttf"
        )),
    );
    fonts.font_data.insert(
        "jakarta-light".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/PlusJakartaSans-Light.ttf")),
    );
    // `font-extrabold` and `font-black` are part of the legacy type scale
    // (`index.html:55` loads Plus Jakarta Sans up to 800).
    fonts.font_data.insert(
        "jakarta-extrabold".to_owned(),
        egui::FontData::from_static(include_bytes!(
            "../assets/fonts/PlusJakartaSans-ExtraBold.ttf"
        )),
    );
    fonts.font_data.insert(
        "jetbrains".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf")),
    );
    fonts.font_data.insert(
        "jetbrains-bold".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/JetBrainsMono-Bold.ttf")),
    );
    let fallback = {
        let proportional = fonts
            .families
            .get_mut(&FontFamily::Proportional)
            .expect("egui ships a proportional family");
        proportional.insert(0, "jakarta".to_owned());
        proportional.clone()
    };
    let mut semibold_family = vec!["jakarta-semibold".to_owned(), "jakarta".to_owned()];
    semibold_family.extend(fallback.clone());
    fonts
        .families
        .insert(FontFamily::Name("Semibold".into()), semibold_family);
    let mut light_family = vec!["jakarta-light".to_owned(), "jakarta".to_owned()];
    light_family.extend(fallback.clone());
    fonts
        .families
        .insert(FontFamily::Name("Light".into()), light_family);
    let mut heavy_family = vec![
        "jakarta-extrabold".to_owned(),
        "jakarta-semibold".to_owned(),
        "jakarta".to_owned(),
    ];
    heavy_family.extend(fallback);
    fonts
        .families
        .insert(FontFamily::Name("Heavy".into()), heavy_family);
    // The legacy app sets slugs, clocks and shortcuts in JetBrains Mono, so the monospace family
    // starts with it instead of egui's default face.
    let monospace = fonts
        .families
        .get_mut(&FontFamily::Monospace)
        .expect("egui ships a monospace family");
    monospace.insert(0, "jetbrains".to_owned());
    let mono_fallback = monospace.clone();
    let mut mono_bold = vec!["jetbrains-bold".to_owned(), "jetbrains".to_owned()];
    mono_bold.extend(mono_fallback);
    fonts
        .families
        .insert(FontFamily::Name("MonoBold".into()), mono_bold);
    ctx.set_fonts(fonts);
    ctx.data_mut(|data| data.insert_temp(key, true));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bundled_faces_keep_a_visible_space() {
        let ctx = Context::default();
        install_fonts(&ctx);
        // Fonts become available on the first frame.
        let _ = ctx.run(Default::default(), |_| {});
        ctx.fonts(|fonts| {
            for family in [
                FontFamily::Proportional,
                FontFamily::Name("Semibold".into()),
            ] {
                let spaced = fonts.layout_no_wrap(
                    "1 1".to_owned(),
                    FontId::new(22.0, family.clone()),
                    Color32::BLACK,
                );
                let tight = fonts.layout_no_wrap(
                    "11".to_owned(),
                    FontId::new(22.0, family.clone()),
                    Color32::BLACK,
                );
                let gap = spaced.size().x - tight.size().x;
                // Plus Jakarta Sans sets a narrow but non-zero space; a zero here would glue
                // numbers to their units across the whole interface.
                assert!(gap > 2.0, "{family:?} space advance is {gap}");
            }
        });
    }

    #[test]
    fn the_text_scale_reports_the_size_in_force() {
        let ctx = Context::default();
        install_fonts(&ctx);
        assert!(
            (text_scale(&ctx) - 1.0).abs() < 0.001,
            "defaults to 100 percent"
        );
        apply_text_scale(&ctx, 1.3);
        assert!((text_scale(&ctx) - 1.3).abs() < 0.001);
        apply_text_scale(&ctx, 1.5);
        assert!((text_scale(&ctx) - 1.5).abs() < 0.001);
        // Reapplying a size never compounds: the base sizes are kept.
        apply_text_scale(&ctx, 1.5);
        assert!((text_scale(&ctx) - 1.5).abs() < 0.001);
        apply_text_scale(&ctx, 1.0);
        assert!((text_scale(&ctx) - 1.0).abs() < 0.001);
    }

    #[test]
    fn palette_text_and_status_colours_keep_wcag_aa_contrast() {
        for appearance in [Appearance::Light, Appearance::Dark] {
            let palette = Palette::of(appearance);
            for (name, colour) in [
                ("text", palette.text),
                ("text_muted", palette.text_muted),
                ("success", palette.success),
                ("warning", palette.warning),
                ("danger", palette.danger),
            ] {
                for (surface_name, surface) in [
                    ("background", palette.background),
                    ("surface", palette.surface),
                    ("surface_muted", palette.surface_muted),
                ] {
                    let ratio = contrast_ratio(colour, surface);
                    assert!(
                        ratio >= 4.5,
                        "{appearance:?} {name} on {surface_name} has only {ratio:.2}:1"
                    );
                }
            }
            for status in [palette.success, palette.warning, palette.danger] {
                let text = contrast_text(status);
                let ratio = contrast_ratio(status, text);
                assert!(
                    ratio >= 4.5,
                    "{appearance:?} filled status {status:?} text has only {ratio:.2}:1"
                );
            }
            assert_eq!(
                contrast_text(Color32::from_rgb(0x02, 0x06, 0x17)),
                Color32::WHITE
            );
        }
    }

    #[test]
    fn parses_native_system_theme_preferences() {
        assert_eq!(
            parse_windows_theme("AppsUseLightTheme REG_DWORD 0x0"),
            Some(Appearance::Dark)
        );
        assert_eq!(
            parse_windows_theme("AppsUseLightTheme REG_DWORD 0x1"),
            Some(Appearance::Light)
        );
        assert_eq!(
            parse_gnome_color_scheme("'prefer-dark'"),
            Some(Appearance::Dark)
        );
        assert_eq!(
            parse_gnome_color_scheme("'prefer-light'"),
            Some(Appearance::Light)
        );
        assert_eq!(parse_gnome_color_scheme("'default'"), None);
        assert_eq!(parse_gtk_theme("Adwaita-dark"), Some(Appearance::Dark));
        assert_eq!(parse_gtk_theme("Adwaita"), Some(Appearance::Light));
        assert_eq!(parse_gtk_theme("BreezeDark"), Some(Appearance::Dark));
    }

    #[test]
    fn resolves_system_mode_against_the_operating_system() {
        assert_eq!(
            Appearance::resolve(ThemeMode::System, true),
            Appearance::Dark
        );
        assert_eq!(
            Appearance::resolve(ThemeMode::System, false),
            Appearance::Light
        );
        assert_eq!(
            Appearance::resolve(ThemeMode::Light, true),
            Appearance::Light
        );
        assert_eq!(
            Appearance::resolve(ThemeMode::Dark, false),
            Appearance::Dark
        );
    }

    #[test]
    fn applies_palette_and_accent_to_the_context() {
        let ctx = Context::default();
        let theme = Theme::new(Appearance::Dark, "indigo");
        theme.apply(&ctx);

        assert_eq!(ctx.style().visuals.panel_fill, theme.palette.background);
        assert_eq!(ctx.style().visuals.window_fill, theme.palette.surface);
        // An override would also recolour the hint texts, so empty fields looked filled in.
        assert_eq!(ctx.style().visuals.override_text_color, None);
        assert_eq!(
            ctx.style().visuals.widgets.open.bg_fill,
            theme.palette.surface
        );
        assert_eq!(
            ctx.style().visuals.widgets.open.bg_stroke.color,
            theme.accent.border
        );
        assert_eq!(
            ctx.style().text_styles[&TextStyle::Button].family,
            FontFamily::Name("Semibold".into())
        );
        assert_eq!(theme.accent_text(), theme.accent.dark_text);

        let light = Theme::new(Appearance::Light, "#0d9488");
        assert_eq!(light.accent_text(), light.accent.base);
        assert_eq!(
            light.palette.background,
            Color32::from_rgb(0xf6, 0xf8, 0xfb)
        );
    }
}
