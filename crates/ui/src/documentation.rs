//! Searchable native help portal, module manual and release history for SOCDOF.

use egui::{Context, RichText, TextEdit, Ui};

use crate::chrome::{app_chrome, module_header, ModuleHeader};
use crate::components::{
    badge, button, card, empty_state, search_field, tabs, ButtonVariant, Tone, FORM_STACK_WIDTH,
};
use crate::focus::FocusState;
use crate::i18n::UiTexts;
use crate::icons::Icon;
use crate::theme::Theme;
use crate::tokens::{FONT_SMALL, FONT_TITLE};

/// Active top-level tab inside the Documentation portal.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DocTab {
    /// Searchable module manual (default so direct help search lands here).
    #[default]
    Manual,
    /// System capabilities and architectural overview.
    Overview,
    /// Release notes across major SOCDOF versions.
    Releases,
    /// Structured desktop and editor keyboard shortcuts.
    Shortcuts,
    /// Local storage, encryption and multi-workstation safety.
    Security,
    /// Open source project, GitHub repository and Discord community.
    Community,
}

/// Category filter for the manual chapters.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DocManualCategory {
    /// Show every chapter.
    #[default]
    All,
    /// Desktop, shell, permissions and quickstart.
    Fundamentals,
    /// Contacts, invoices, POS, purchases and accounting.
    Finance,
    /// Calendar, therapy practice, support, projects, fleet and restaurant.
    Operations,
    /// Textwerk editor, settings, backups and security.
    Tools,
}

/// Major-version filter for the Release History tab.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DocReleaseFilter {
    /// Two most recent major cycles, as the reference preselects them.
    #[default]
    Recent,
    /// All recorded releases.
    All,
    /// One major cycle, derived from the release table.
    Major(u8),
}

/// Quickstart, module, shortcut and security topics; the screen tests read them from here.
#[cfg(test)]
const TOPICS: [(&str, [&str; 3]); 4] = [
    (
        "docs_quickstart_title",
        [
            "docs_quickstart_1",
            "docs_quickstart_2",
            "docs_quickstart_3",
        ],
    ),
    (
        "docs_modules_title",
        ["docs_modules_1", "docs_modules_2", "docs_modules_3"],
    ),
    (
        "docs_shortcuts_title",
        ["docs_shortcuts_1", "docs_shortcuts_2", "docs_shortcuts_3"],
    ),
    (
        "docs_security_title",
        ["docs_security_1", "docs_security_2", "docs_security_3"],
    ),
];

/// Search and navigation state of the local documentation window.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DocumentationState {
    /// Active portal tab.
    pub tab: DocTab,
    /// Manual category filter.
    pub category: DocManualCategory,
    /// Text used to filter manual sections and their paragraphs.
    pub query: String,
    /// Chapter shown in the manual's reading pane, as an index into `MANUAL_CHAPTERS`.
    pub active_chapter: usize,
    /// Major version filter for release history.
    pub release_filter: DocReleaseFilter,
    /// Search text used in the release history tab.
    pub release_query: String,
    /// Releases shown before the "load more" button; zero means the initial 15.
    pub release_visible: usize,
    /// Set when a community link could not be handed to the platform browser.
    pub link_error: bool,
    /// Set by the header's back button; the host leaves the screen afterwards.
    pub back: bool,
}

/// Inline run of a manual text: a catalogue key and whether it is emphasised.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DocRun {
    /// Catalogue key of the run.
    pub key: &'static str,
    /// Bold lead-in of a bullet, as in the reference lists.
    pub bold: bool,
}

/// Tone of a manual callout or card, taken from the tailwind colour of the reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocTone {
    /// Indigo and blue boxes: introductions and guidance.
    Accent,
    /// Emerald and teal boxes: guarantees and tips.
    Success,
    /// Amber and rose boxes: limits and warnings.
    Warning,
    /// Neutral grey boxes: plain information.
    Neutral,
}

/// One card inside a `DocBlock::Cards` row.
pub struct DocCard {
    /// Tone of the card frame.
    pub tone: DocTone,
    /// Bold card title.
    pub title: &'static [DocRun],
    /// Paragraphs below the title.
    pub bodies: &'static [&'static [DocRun]],
    /// Bullet list below the paragraphs, if any.
    pub bullets: &'static [&'static [DocRun]],
}

/// One block of a manual article, mirroring the JSX of the reference.
pub enum DocBlock {
    /// Small bold section heading (`h4`/`h5`/`h6`).
    Heading(&'static [DocRun]),
    /// Normal paragraph.
    Paragraph(&'static [DocRun]),
    /// Bullet list; each entry is a set of inline runs.
    Bullets(&'static [&'static [DocRun]]),
    /// Tinted box with an optional title, paragraphs and bullets.
    Callout {
        /// Tone of the box.
        tone: DocTone,
        /// Optional bold title line.
        title: &'static [DocRun],
        /// Paragraphs of the box.
        bodies: &'static [&'static [DocRun]],
        /// Bullets of the box.
        bullets: &'static [&'static [DocRun]],
    },
    /// Two-column row of bordered cards.
    Cards(&'static [DocCard]),
}

/// One chapter of the manual, with the blocks of the reference article.
pub struct ManualSection {
    /// Stable id of the reference section.
    pub id: &'static str,
    /// Section icon of the chapter rail.
    pub icon: Icon,
    /// Filter group used by the chapter search.
    pub filter: DocManualCategory,
    /// Category line above the article title.
    pub label_key: &'static str,
    /// Article title.
    pub title_key: &'static str,
    /// Summary below the title.
    pub summary_key: &'static str,
    /// Article body.
    pub blocks: &'static [DocBlock],
}

use crate::chrome::tint;
use crate::documentation_content::{
    ShowcaseCard, MANUAL_SECTIONS, SHOWCASE_CARDS, SHOWCASE_CHECK, SHOWCASE_HEADING,
};

use crate::documentation_releases::{ReleaseEntry, RELEASES};

/// Renders documentation in the full application work area.
#[allow(clippy::too_many_arguments)]
pub fn documentation(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut DocumentationState,
) {
    egui::CentralPanel::default()
        .frame(
            egui::Frame::none()
                .fill(theme.palette.background)
                .inner_margin(egui::Margin::same(24.0)),
        )
        .show(ctx, |ui| {
            // The header stays above the scroll area: the reference toolbar is fixed, and a header
            // that scrolls with the manual ends up under the window title bar, where its back button
            // cannot be clicked any more.
            module_header(
                ui,
                theme,
                texts,
                focus,
                ModuleHeader {
                    app: app_chrome("documentation"),
                    title: texts.get("docs_title"),
                    subtitle: texts.get("docs_subtitle"),
                    status: None,
                },
                &mut state.back,
            );
            ui.add_space(10.0);
            egui::ScrollArea::vertical().show(ui, |ui| {
                documentation_body(ui, theme, texts, focus, state);
            });
        });
}

/// Draws the searchable manual inside its native desktop window.
pub fn documentation_window(
    _ctx: &Context,
    _active: bool,
    ui: &mut Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut DocumentationState,
) {
    ui.vertical(|ui| {
        ui.label(
            RichText::new(texts.get("docs_title"))
                .size(FONT_TITLE)
                .strong(),
        );
        ui.label(RichText::new(texts.get("docs_subtitle")).color(theme.palette.text_muted));
        ui.add_space(10.0);
        // The manual is taller than the window; without a scroll area its last cards painted over
        // the desktop below the frame.
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                documentation_body(ui, theme, texts, focus, state);
            });
    });
}

fn documentation_body(
    ui: &mut Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut DocumentationState,
) {
    // Tab order of `DocumentationApp.tsx:1955-2045`: showcase, manual, releases, shortcuts,
    // security, community.
    let labels = [
        texts.get("docs_tab_overview"),
        texts.get("docs_tab_manual"),
        texts.get("docs_tab_releases"),
        texts.get("docs_tab_shortcuts"),
        texts.get("docs_tab_security"),
        texts.get("docs_tab_community"),
    ];
    let mut selected = tab_index(state.tab);
    if tabs(ui, theme, focus, &labels, &mut selected) {
        state.tab = tab_from_index(selected);
    }
    ui.add_space(12.0);

    match state.tab {
        DocTab::Manual => render_manual_tab(ui, theme, texts, focus, state),
        DocTab::Overview => render_overview_tab(ui, theme, texts),
        DocTab::Releases => render_releases_tab(ui, theme, texts, focus, state),
        DocTab::Shortcuts => render_shortcuts_tab(ui, theme, texts),
        DocTab::Security => render_security_tab(ui, theme, texts),
        DocTab::Community => render_community_tab(ui, theme, texts, state),
    }
}

fn render_manual_tab(
    ui: &mut Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut DocumentationState,
) {
    // Two panes like the reference manual tab: the chapter list on the left, the article on the
    // right. A narrow window stacks them instead of squeezing the reading column. The reference
    // has no category chip row; the rail carries the whole chapter list.
    let query = state.query.trim().to_lowercase();
    let visible: Vec<usize> = MANUAL_SECTIONS
        .iter()
        .enumerate()
        .filter(|(_, chapter)| {
            (state.category == DocManualCategory::All || chapter.filter == state.category)
                && chapter_matches(texts, chapter, &query)
        })
        .map(|(index, _)| index)
        .collect();
    if !visible.contains(&state.active_chapter) {
        if let Some(first) = visible.first() {
            state.active_chapter = *first;
        }
    }

    let narrow = ui.available_width() < FORM_STACK_WIDTH;
    let height = ui.available_height().max(260.0);
    if narrow {
        manual_search(ui, theme, texts, focus, state);
        ui.add_space(8.0);
        egui::ScrollArea::vertical()
            .id_source("docs-manual-list-narrow")
            .max_height(190.0)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                manual_chapter_list(ui, theme, texts, focus, state, &visible)
            });
        ui.add_space(10.0);
        manual_article(ui, theme, texts, state, height - 250.0, 0.0);
        return;
    }

    // The reference splits the tab into a tinted chapter rail and the reading pane inside one
    // bordered box, so the rail and the article are painted as two panels of the same frame.
    let width = ui.available_width();
    let sidebar = 256.0_f32.min(width * 0.45);
    let rect = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(width, height));
    let rail = egui::Rect::from_min_size(rect.min, egui::vec2(sidebar, height));
    let rounding = egui::Rounding::same(10.0);
    ui.painter()
        .rect_filled(rect, rounding, theme.palette.surface);
    ui.painter().rect_filled(
        rail,
        egui::Rounding {
            nw: 10.0,
            sw: 10.0,
            ne: 0.0,
            se: 0.0,
        },
        theme.palette.surface_muted,
    );
    ui.painter().vline(
        rail.right(),
        rail.y_range(),
        egui::Stroke::new(1.0_f32, theme.palette.border),
    );
    ui.painter().rect_stroke(
        rect,
        rounding,
        egui::Stroke::new(1.0_f32, theme.palette.border),
    );

    ui.allocate_ui_at_rect(rail.shrink2(egui::vec2(12.0, 14.0)), |ui| {
        manual_search(ui, theme, texts, focus, state);
        ui.add_space(10.0);
        egui::ScrollArea::vertical()
            .id_source("docs-manual-list")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                manual_chapter_list(ui, theme, texts, focus, state, &visible)
            });
    });
    let pane = egui::Rect::from_min_max(egui::pos2(rail.right() + 1.0, rect.top()), rect.max);
    ui.allocate_ui_at_rect(pane.shrink2(egui::vec2(24.0, 20.0)), |ui| {
        manual_article(ui, theme, texts, state, height - 40.0, 768.0);
    });
}

/// Search field above the chapter list, drawn once so both layouts share it.
fn manual_search(
    ui: &mut Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut DocumentationState,
) {
    search_field(ui, theme, focus, &mut state.query, texts.get("docs_search"));
}

/// One clickable row of the chapter list.
fn chapter_row(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    index: usize,
    icon: Icon,
    label: &str,
    selected: bool,
) -> bool {
    // The reference row carries the section icon on the left and a chevron once it is selected.
    let id = egui::Id::new(("socdof-doc-chapter", index));
    let focused = focus.register(id);
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 32.0), egui::Sense::click());
    if response.clicked() {
        focus.set_focus(Some(id));
    }
    let activated = response.clicked() || focus.activate(id);
    let fill = if selected {
        theme.accent.base
    } else if response.hovered() || focused {
        theme.accent.light
    } else {
        egui::Color32::TRANSPARENT
    };
    let color = if selected {
        theme.palette.accent_on
    } else {
        theme.palette.text
    };
    ui.painter()
        .rect(rect, egui::Rounding::same(8.0), fill, egui::Stroke::NONE);
    icon.draw(
        ui.painter(),
        egui::Rect::from_center_size(
            egui::Pos2::new(rect.left() + 16.0, rect.center().y),
            egui::Vec2::splat(15.0),
        ),
        if selected {
            theme.palette.accent_on
        } else {
            theme.accent_text()
        },
        1.6,
    );
    let text_left = rect.left() + 30.0;
    let text_right = rect.right() - if selected { 24.0 } else { 10.0 };
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        egui::FontId::proportional(FONT_SMALL),
        color,
    );
    let cut = galley.size().x > text_right - text_left;
    // `with_clip_rect` replaces the clip; intersecting keeps the row inside the window, otherwise a
    // row below the frame painted its label onto the desktop.
    let painter = ui.painter().with_clip_rect(
        egui::Rect::from_min_max(
            egui::Pos2::new(text_left, rect.top()),
            egui::Pos2::new(text_right, rect.bottom()),
        )
        .intersect(ui.clip_rect()),
    );
    painter.galley(
        egui::Pos2::new(text_left, rect.center().y - galley.size().y / 2.0),
        galley,
        color,
    );
    if selected {
        Icon::ChevronRight.draw(
            ui.painter(),
            egui::Rect::from_center_size(
                egui::Pos2::new(rect.right() - 15.0, rect.center().y),
                egui::Vec2::splat(13.0),
            ),
            color,
            1.7,
        );
    } else if cut {
        // A long German chapter name is cut at the row edge; the tooltip keeps it readable.
        painter.text(
            egui::Pos2::new(text_right, rect.center().y),
            egui::Align2::RIGHT_CENTER,
            "…",
            egui::FontId::proportional(FONT_SMALL),
            color,
        );
    }
    if focused && !selected {
        focus.ring(ui, theme, rect);
    }
    response.on_hover_text(label).clicked() || activated
}

/// The chapter list of the manual.
fn manual_chapter_list(
    ui: &mut Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut DocumentationState,
    visible: &[usize],
) {
    if visible.is_empty() {
        empty_state(
            ui,
            theme,
            texts.get("docs_no_results"),
            texts.get("docs_search"),
        );
        return;
    }
    for index in visible {
        let chapter = &MANUAL_SECTIONS[*index];
        let selected = state.active_chapter == *index;
        if chapter_row(
            ui,
            theme,
            focus,
            *index,
            chapter.icon,
            texts.get(chapter.title_key),
            selected,
        ) {
            state.active_chapter = *index;
        }
        ui.add_space(2.0);
    }
}

/// The reading pane: category, title, summary and the paragraphs of the active chapter.
fn manual_article(
    ui: &mut Ui,
    theme: &Theme,
    texts: &UiTexts,
    state: &DocumentationState,
    height: f32,
    max_width: f32,
) {
    let Some(chapter) = MANUAL_SECTIONS.get(state.active_chapter) else {
        return;
    };
    // The reference caps the reading column at `max-w-3xl` and centres it; without the cap a wide
    // window draws one sentence across the whole pane.
    let inner = if max_width > 0.0 {
        ui.available_width().min(max_width)
    } else {
        ui.available_width()
    };
    let offset = ((ui.available_width() - inner) / 2.0).max(0.0);
    egui::ScrollArea::vertical()
        .id_source("docs-manual-article")
        .max_height(height.max(200.0))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.add_space(4.0);
            ui.horizontal_top(|ui| {
                ui.add_space(offset);
                // An explicit allocation gives the reading column the 768 pt cap the reference
                // applies; a plain vertical inside a horizontal takes the whole pane width.
                ui.allocate_ui_with_layout(
                    egui::vec2(inner, 0.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.horizontal_top(|ui| {
                            let (tile, _) = ui
                                .allocate_exact_size(egui::vec2(40.0, 40.0), egui::Sense::hover());
                            ui.painter().rect(
                                tile,
                                egui::Rounding::same(12.0),
                                theme.accent.light,
                                egui::Stroke::new(1.0_f32, theme.accent.base.gamma_multiply(0.45)),
                            );
                            chapter.icon.draw(
                                ui.painter(),
                                egui::Rect::from_center_size(
                                    tile.center(),
                                    egui::Vec2::splat(20.0),
                                ),
                                theme.accent_text(),
                                1.7,
                            );
                            ui.add_space(14.0);
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(texts.get(chapter.label_key).to_uppercase())
                                        .size(FONT_SMALL)
                                        .strong()
                                        .color(theme.accent_text()),
                                );
                                ui.label(
                                    RichText::new(texts.get(chapter.title_key))
                                        .size(FONT_TITLE)
                                        .strong(),
                                );
                                ui.add_space(2.0);
                                ui.label(
                                    RichText::new(texts.get(chapter.summary_key))
                                        .size(FONT_SMALL)
                                        .color(theme.palette.text_muted),
                                );
                            });
                        });
                        ui.add_space(16.0);
                        let rule = ui.cursor().top();
                        let span = ui.max_rect().x_range();
                        ui.painter().hline(
                            span,
                            rule,
                            egui::Stroke::new(1.0_f32, theme.palette.border),
                        );
                        ui.add_space(18.0);
                        manual_blocks(ui, theme, texts, chapter.blocks);
                    },
                );
            });
        });
}

/// Draws the article body: headings, paragraphs, lists, callouts and card rows of the reference.
fn manual_blocks(ui: &mut Ui, theme: &Theme, texts: &UiTexts, blocks: &[DocBlock]) {
    for block in blocks {
        match block {
            DocBlock::Heading(runs) => {
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    for run in runs.iter() {
                        ui.label(
                            RichText::new(texts.get(run.key))
                                .size(14.0)
                                .strong()
                                .color(theme.palette.text),
                        );
                    }
                });
                ui.add_space(2.0);
            }
            DocBlock::Paragraph(runs) => manual_runs(ui, theme, texts, runs),
            DocBlock::Bullets(items) => manual_bullets(ui, theme, texts, items),
            DocBlock::Callout {
                tone,
                title,
                bodies,
                bullets,
            } => {
                let (fill, ink) = tone_colors(theme, *tone);
                egui::Frame::none()
                    .fill(fill)
                    .stroke(egui::Stroke::new(1.0_f32, ink.gamma_multiply(0.35)))
                    .rounding(egui::Rounding::same(12.0))
                    .inner_margin(egui::Margin::same(12.0))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        if !title.is_empty() {
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing.x = 3.0;
                                for run in title.iter() {
                                    ui.label(
                                        RichText::new(texts.get(run.key))
                                            .size(FONT_SMALL)
                                            .strong()
                                            .color(ink),
                                    );
                                }
                            });
                            ui.add_space(4.0);
                        }
                        for body in bodies.iter() {
                            manual_runs(ui, theme, texts, body);
                            ui.add_space(4.0);
                        }
                        if !bullets.is_empty() {
                            manual_bullets(ui, theme, texts, bullets);
                        }
                    });
            }
            DocBlock::Cards(cards) => {
                if ui.available_width() >= 420.0 && cards.len() > 1 {
                    ui.columns(2, |columns| {
                        for (index, card) in cards.iter().enumerate() {
                            manual_card(&mut columns[index % 2], theme, texts, card);
                        }
                    });
                } else {
                    for card in cards.iter() {
                        manual_card(ui, theme, texts, card);
                        ui.add_space(6.0);
                    }
                }
            }
        }
        ui.add_space(10.0);
    }
}

/// One bordered card of a card row.
fn manual_card(ui: &mut Ui, theme: &Theme, texts: &UiTexts, card: &DocCard) {
    let (fill, ink) = tone_colors(theme, card.tone);
    egui::Frame::none()
        .fill(theme.palette.surface)
        .stroke(egui::Stroke::new(1.0_f32, theme.palette.border))
        .rounding(egui::Rounding::same(12.0))
        .inner_margin(egui::Margin::same(12.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if !card.title.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    for run in card.title.iter() {
                        ui.label(
                            RichText::new(texts.get(run.key))
                                .size(FONT_SMALL)
                                .strong()
                                .color(if card.tone == DocTone::Neutral {
                                    theme.palette.text
                                } else {
                                    ink
                                }),
                        );
                    }
                });
                ui.add_space(4.0);
            }
            for body in card.bodies.iter() {
                manual_runs(ui, theme, texts, body);
                ui.add_space(3.0);
            }
            if !card.bullets.is_empty() {
                manual_bullets(ui, theme, texts, card.bullets);
            }
        });
    let _ = fill;
}

/// Palette pair of a callout tone: soft fill and a readable ink.
fn tone_colors(theme: &Theme, tone: DocTone) -> (egui::Color32, egui::Color32) {
    match tone {
        DocTone::Accent => (theme.accent.light, theme.accent_text()),
        DocTone::Success => (
            blend(theme.palette.surface, theme.palette.success, 0.12),
            theme.palette.success,
        ),
        DocTone::Warning => (
            blend(theme.palette.surface, theme.palette.warning, 0.12),
            theme.palette.warning,
        ),
        DocTone::Neutral => (theme.palette.surface_muted, theme.palette.text),
    }
}

/// Mixes `over` into `base` by `amount` (0..1), used for the tinted callout surfaces.
fn blend(base: egui::Color32, over: egui::Color32, amount: f32) -> egui::Color32 {
    let mix = |a: u8, b: u8| (a as f32 * (1.0 - amount) + b as f32 * amount).round() as u8;
    egui::Color32::from_rgb(
        mix(base.r(), over.r()),
        mix(base.g(), over.g()),
        mix(base.b(), over.b()),
    )
}

/// One paragraph or list item: mixed inline runs that wrap inside the reading column.
fn manual_runs(ui: &mut Ui, theme: &Theme, texts: &UiTexts, runs: &[DocRun]) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        for run in runs.iter() {
            let mut rich = RichText::new(texts.get(run.key)).size(FONT_SMALL);
            if run.bold {
                rich = rich.strong().color(theme.palette.text);
            } else {
                rich = rich.color(theme.palette.text);
            }
            ui.label(rich);
        }
    });
}

/// Bullet list of the reference: a dot and the wrapping item text.
fn manual_bullets(ui: &mut Ui, theme: &Theme, texts: &UiTexts, items: &[&[DocRun]]) {
    for item in items.iter() {
        ui.horizontal_top(|ui| {
            ui.label(
                RichText::new("•")
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            );
            ui.vertical(|ui| {
                manual_runs(ui, theme, texts, item);
            });
        });
        ui.add_space(2.0);
    }
}

fn render_overview_tab(ui: &mut Ui, theme: &Theme, texts: &UiTexts) {
    // Module matrix of the reference (`DocumentationApp.tsx:2045-2340`): heading with the offline
    // guarantee on the right, then ten cards with a coloured tile, title, description and check.
    ui.horizontal_wrapped(|ui| {
        let (tile, _) = ui.allocate_exact_size(egui::vec2(20.0, 20.0), egui::Sense::hover());
        Icon::Grid.draw(ui.painter(), tile, theme.accent_text(), 1.7);
        ui.add_space(6.0);
        ui.label(
            RichText::new(texts.get(SHOWCASE_HEADING))
                .size(FONT_TITLE)
                .strong(),
        );
    });
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        let (tile, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
        Icon::Check.draw(ui.painter(), tile, theme.palette.success, 1.8);
        ui.add_space(4.0);
        ui.label(
            RichText::new(texts.get(SHOWCASE_CHECK))
                .size(FONT_SMALL)
                .strong()
                .color(theme.palette.success),
        );
    });
    ui.add_space(10.0);

    let width = ui.available_width();
    let columns = if width >= 900.0 {
        3
    } else if width >= 620.0 {
        2
    } else {
        1
    };
    for row in SHOWCASE_CARDS.chunks(columns) {
        ui.columns(columns, |cols| {
            for (index, card) in row.iter().enumerate() {
                showcase_card(&mut cols[index], theme, texts, card);
            }
        });
        ui.add_space(8.0);
    }
}

/// One card of the overview matrix: coloured app tile, title, description and check line.
fn showcase_card(ui: &mut Ui, theme: &Theme, texts: &UiTexts, card: &ShowcaseCard) {
    let chrome = app_chrome(card.slug);
    egui::Frame::none()
        .fill(theme.palette.surface)
        .stroke(egui::Stroke::new(1.0_f32, theme.palette.border))
        .rounding(egui::Rounding::same(12.0))
        .inner_margin(egui::Margin::same(12.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height(104.0);
            let (tile, _) = ui.allocate_exact_size(egui::vec2(40.0, 40.0), egui::Sense::hover());
            ui.painter().rect(
                tile,
                egui::Rounding::same(10.0),
                tint(chrome),
                egui::Stroke::NONE,
            );
            chrome.icon.draw(
                ui.painter(),
                egui::Rect::from_center_size(tile.center(), egui::Vec2::splat(20.0)),
                egui::Color32::WHITE,
                1.7,
            );
            ui.add_space(8.0);
            ui.label(
                RichText::new(texts.get(card.title_key))
                    .size(FONT_SMALL)
                    .strong(),
            );
            ui.add_space(2.0);
            ui.label(
                RichText::new(texts.get(card.body_key))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                let (check, _) =
                    ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::hover());
                Icon::Check.draw(ui.painter(), check, theme.palette.success, 1.8);
                ui.add_space(4.0);
                ui.label(
                    RichText::new(texts.get(card.check_key))
                        .size(10.0)
                        .strong()
                        .color(theme.palette.success),
                );
            });
        });
}

fn render_releases_tab(
    ui: &mut Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut DocumentationState,
) {
    let version = RELEASES.first().map(|rel| rel.version).unwrap_or("—");
    // Installed-version card of the reference (`DocumentationApp.tsx:2423-2470`).
    card(ui, theme, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            badge(
                ui,
                theme,
                texts.get("docs_releases_installed"),
                Tone::Success,
            );
            ui.label(
                RichText::new(format!("SOCDOF Desktop v{version}"))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            );
        });
        ui.add_space(4.0);
        ui.label(
            RichText::new(
                texts
                    .get("docs_releases_version_title")
                    .replace("{}", version),
            )
            .size(FONT_TITLE)
            .strong(),
        );
        ui.add_space(2.0);
        ui.label(
            RichText::new(texts.get("docs_releases_version_body"))
                .size(FONT_SMALL)
                .color(theme.palette.text_muted),
        );
        ui.add_space(8.0);
        if button(
            ui,
            theme,
            focus,
            texts.get("docs_releases_github"),
            ButtonVariant::Secondary,
        )
        .activated
        {
            let _ = crate::link::open(GITHUB_RELEASES_URL);
        }
    });
    ui.add_space(10.0);

    let search_width = (ui.available_width() - 24.0).clamp(180.0, 420.0);
    let search = ui.add(
        TextEdit::singleline(&mut state.release_query)
            .desired_width(search_width)
            .hint_text(texts.get("docs_releases_search")),
    );
    if search.changed() {
        state.release_visible = 0;
    }
    ui.add_space(8.0);

    ui.horizontal_wrapped(|ui| {
        let mut chips = vec![
            (
                DocReleaseFilter::Recent,
                texts.get("docs_releases_filter_recent").to_owned(),
            ),
            (
                DocReleaseFilter::All,
                texts.get("docs_releases_filter_all").to_owned(),
            ),
        ];
        let mut majors: Vec<u8> = RELEASES.iter().map(|rel| rel.major).collect();
        majors.sort_unstable();
        majors.dedup();
        majors.reverse();
        for major in majors {
            chips.push((DocReleaseFilter::Major(major), format!("V{major}")));
        }
        for (filter, label) in chips {
            let variant = if state.release_filter == filter {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            };
            if button(ui, theme, focus, &label, variant).activated {
                state.release_filter = filter;
                state.release_visible = 0;
            }
        }
    });
    ui.add_space(10.0);

    let matches = filter_releases(state.release_filter, &state.release_query);
    let visible = if state.release_visible == 0 {
        15
    } else {
        state.release_visible
    };
    let shown = matches.len().min(visible);
    ui.label(
        RichText::new(
            texts
                .get("docs_releases_showing")
                .replacen("{}", &shown.to_string(), 1)
                .replacen("{}", &matches.len().to_string(), 1),
        )
        .size(FONT_SMALL)
        .color(theme.palette.text_muted),
    );
    ui.add_space(8.0);

    if matches.is_empty() {
        card(ui, theme, |ui| {
            ui.set_width(ui.available_width());
            empty_state(
                ui,
                theme,
                texts.get("docs_releases_empty"),
                texts.get("docs_releases_search"),
            );
        });
        return;
    }

    for rel in matches.iter().take(shown) {
        card(ui, theme, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                badge(ui, theme, &format!("v{}", rel.version), Tone::Accent);
                badge(ui, theme, rel.date, Tone::Neutral);
                ui.label(RichText::new(rel.title).strong());
            });
            ui.add_space(6.0);
            for item in rel.highlights {
                ui.label(format!("• {item}"));
            }
        });
        ui.add_space(8.0);
    }
    if matches.len() > shown
        && button(
            ui,
            theme,
            focus,
            texts.get("docs_releases_more"),
            ButtonVariant::Secondary,
        )
        .activated
    {
        state.release_visible = shown + 20;
    }
}

fn render_shortcuts_tab(ui: &mut Ui, theme: &Theme, texts: &UiTexts) {
    card(ui, theme, |ui| {
        ui.label(
            RichText::new(texts.get("docs_shortcuts_title"))
                .size(FONT_TITLE)
                .strong(),
        );
        ui.add_space(6.0);
        for key in ["docs_shortcuts_1", "docs_shortcuts_2", "docs_shortcuts_3"] {
            ui.label(texts.get(key));
            ui.add_space(4.0);
        }
    });
    ui.add_space(10.0);

    card(ui, theme, |ui| {
        egui::Grid::new("socdof-docs-shortcuts-grid")
            .num_columns(2)
            .spacing(egui::vec2(20.0, 10.0))
            .show(ui, |ui| {
                ui.label(
                    RichText::new(texts.get("docs_shortcut_key"))
                        .size(FONT_SMALL)
                        .strong()
                        .color(theme.palette.text_muted),
                );
                ui.label(
                    RichText::new(texts.get("docs_shortcut_action"))
                        .size(FONT_SMALL)
                        .strong()
                        .color(theme.palette.text_muted),
                );
                ui.end_row();

                for (shortcut, desc_key) in [
                    ("F1", "docs_shortcut_f1"),
                    ("Ctrl + K", "docs_shortcut_palette"),
                    ("Ctrl + Shift + L", "docs_shortcut_lock"),
                    ("F11", "docs_shortcut_fullscreen"),
                    ("Esc", "docs_shortcut_escape"),
                    ("Ctrl + Tab / Ctrl + W", "docs_shortcut_tab"),
                    ("Ctrl + B / Ctrl + I / Ctrl + S", "docs_shortcut_editor"),
                ] {
                    badge(ui, theme, shortcut, Tone::Neutral);
                    ui.label(texts.get(desc_key));
                    ui.end_row();
                }
            });
    });
}

fn render_security_tab(ui: &mut Ui, theme: &Theme, texts: &UiTexts) {
    card(ui, theme, |ui| {
        ui.label(
            RichText::new(texts.get("docs_security_title"))
                .size(FONT_TITLE)
                .strong(),
        );
        ui.add_space(8.0);
        for key in ["docs_security_1", "docs_security_2", "docs_security_3"] {
            ui.label(format!("• {}", texts.get(key)));
            ui.add_space(4.0);
        }
    });
    ui.add_space(10.0);
    card(ui, theme, |ui| {
        ui.label(
            RichText::new(texts.get("docs_overview_card_security_title"))
                .size(FONT_TITLE)
                .strong(),
        );
        ui.add_space(6.0);
        ui.label(texts.get("docs_overview_card_security_body"));
        ui.add_space(6.0);
        ui.label(texts.get("docs_overview_card_offline_body"));
    });
}

/// Repository and community links, the destinations of `DocumentationApp.tsx:3125-3165`.
const GITHUB_REPO_URL: &str = "https://github.com/Strudelcode/SOCDOF";
/// Releases page of the repository, the target of the version card button.
const GITHUB_RELEASES_URL: &str = "https://github.com/Strudelcode/SOCDOF/releases";
/// Discord invite of the reference community card.
const DISCORD_URL: &str = "https://discord.gg/QW85EaXTgB";

/// Community tab: the project card of the reference and the two link cards below it.
///
/// The cards open the real browser through [`crate::link::open`]. A rejected or failed open shows
/// a message instead of pretending the link worked.
fn render_community_tab(
    ui: &mut Ui,
    theme: &Theme,
    texts: &UiTexts,
    state: &mut DocumentationState,
) {
    egui::Frame::none()
        .fill(theme.accent.light)
        .stroke(egui::Stroke::new(1.0_f32, theme.accent.border))
        .rounding(egui::Rounding::same(14.0))
        .inner_margin(egui::Margin::same(18.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (tile, _) =
                    ui.allocate_exact_size(egui::vec2(36.0, 36.0), egui::Sense::hover());
                ui.painter().rect(
                    tile,
                    egui::Rounding::same(10.0),
                    theme.accent.base,
                    egui::Stroke::NONE,
                );
                Icon::Message.draw(
                    ui.painter(),
                    egui::Rect::from_center_size(tile.center(), egui::Vec2::splat(19.0)),
                    theme.palette.accent_on,
                    1.7,
                );
                ui.add_space(10.0);
                ui.vertical(|ui| {
                    ui.set_max_width((ui.available_width() - 4.0).max(120.0));
                    ui.label(
                        RichText::new(texts.get("docs_community_title"))
                            .size(16.0)
                            .strong()
                            .color(theme.accent_text()),
                    );
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(texts.get("docs_community_desc"))
                            .size(FONT_SMALL)
                            .color(theme.palette.text),
                    );
                });
            });
        });
    ui.add_space(10.0);
    if state.link_error {
        ui.label(
            RichText::new(texts.get("docs_community_link_error"))
                .size(FONT_SMALL)
                .color(theme.palette.danger),
        );
        ui.add_space(6.0);
    }
    let mut target: Option<&'static str> = None;
    let stacked_height = community_min_height(ui, texts, (ui.available_width() - 102.0).max(80.0));
    if ui.available_width() >= FORM_STACK_WIDTH {
        let card_width = (ui.available_width() - 12.0) / 2.0;
        let min_height = community_min_height(ui, texts, (card_width - 102.0).max(80.0));
        ui.columns(2, |columns| {
            if community_card(
                &mut columns[0],
                theme,
                texts,
                CommunityLink {
                    icon: Icon::Code,
                    title_key: "docs_community_github_title",
                    address: "github.com/Strudelcode/SOCDOF",
                    badge_key: Some("docs_community_github_badge"),
                    note_key: None,
                    tile_color: egui::Color32::from_rgb(0x0f, 0x17, 0x2a),
                    fill: None,
                    min_height,
                },
            ) {
                target = Some(GITHUB_REPO_URL);
            }
            if community_card(
                &mut columns[1],
                theme,
                texts,
                CommunityLink {
                    icon: Icon::Message,
                    title_key: "docs_community_discord_title",
                    address: "",
                    badge_key: Some("docs_community_discord_badge"),
                    note_key: Some("docs_community_discord_desc"),
                    tile_color: egui::Color32::from_rgb(0x58, 0x65, 0xf2),
                    fill: Some(blend(
                        theme.palette.surface,
                        egui::Color32::from_rgb(0x58, 0x65, 0xf2),
                        0.10,
                    )),
                    min_height,
                },
            ) {
                target = Some(DISCORD_URL);
            }
        });
    } else if community_card(
        ui,
        theme,
        texts,
        CommunityLink {
            icon: Icon::Code,
            title_key: "docs_community_github_title",
            address: "github.com/Strudelcode/SOCDOF",
            badge_key: Some("docs_community_github_badge"),
            note_key: None,
            tile_color: egui::Color32::from_rgb(0x0f, 0x17, 0x2a),
            fill: None,
            min_height: stacked_height,
        },
    ) {
        target = Some(GITHUB_REPO_URL);
    } else if community_card(
        ui,
        theme,
        texts,
        CommunityLink {
            icon: Icon::Message,
            title_key: "docs_community_discord_title",
            address: "",
            badge_key: Some("docs_community_discord_badge"),
            note_key: Some("docs_community_discord_desc"),
            tile_color: egui::Color32::from_rgb(0x58, 0x65, 0xf2),
            fill: Some(blend(
                theme.palette.surface,
                egui::Color32::from_rgb(0x58, 0x65, 0xf2),
                0.10,
            )),
            min_height: stacked_height,
        },
    ) {
        target = Some(DISCORD_URL);
    }
    if let Some(url) = target {
        state.link_error = !crate::link::open(url);
    }
}

/// Height both community cards share, so the pair lines up like the reference grid.
fn community_min_height(ui: &Ui, texts: &UiTexts, width: f32) -> f32 {
    let note = ui
        .painter()
        .layout(
            texts.get("docs_community_discord_desc").to_owned(),
            egui::FontId::proportional(FONT_SMALL),
            ui.visuals().text_color(),
            width,
        )
        .size()
        .y;
    let title = 23.0;
    let address = 2.0 + 16.0;
    let badge = 8.0 + 22.0;
    let github = title + address + badge;
    let discord = title + 4.0 + note + badge;
    github.max(discord).max(44.0) + 28.0
}

/// Content of one community link card.
struct CommunityLink<'a> {
    icon: Icon,
    title_key: &'a str,
    address: &'a str,
    badge_key: Option<&'a str>,
    note_key: Option<&'a str>,
    tile_color: egui::Color32,
    fill: Option<egui::Color32>,
    min_height: f32,
}

/// One community link card: coloured icon tile, title with a chevron, address and a badge.
///
/// Returns `true` when the card was clicked.
fn community_card(ui: &mut Ui, theme: &Theme, texts: &UiTexts, link: CommunityLink<'_>) -> bool {
    let CommunityLink {
        icon,
        title_key,
        address,
        badge_key,
        note_key,
        tile_color,
        fill,
        min_height,
    } = link;
    let response = egui::Frame::none()
        .fill(fill.unwrap_or(theme.palette.surface))
        .stroke(egui::Stroke::new(1.0_f32, theme.palette.border))
        .rounding(egui::Rounding::same(12.0))
        .inner_margin(egui::Margin::same(14.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height(min_height);
            ui.horizontal(|ui| {
                let (tile, _) =
                    ui.allocate_exact_size(egui::vec2(44.0, 44.0), egui::Sense::hover());
                ui.painter().rect(
                    tile,
                    egui::Rounding::same(12.0),
                    tile_color,
                    egui::Stroke::NONE,
                );
                icon.draw(
                    ui.painter(),
                    egui::Rect::from_center_size(tile.center(), egui::Vec2::splat(22.0)),
                    egui::Color32::WHITE,
                    1.7,
                );
                ui.add_space(12.0);
                ui.vertical(|ui| {
                    ui.set_max_width((ui.available_width() - 18.0).max(80.0));
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::Label::new(RichText::new(texts.get(title_key)).strong())
                                .truncate(true),
                        );
                        let (chevron, _) =
                            ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
                        Icon::ChevronRight.draw(
                            ui.painter(),
                            chevron,
                            theme.palette.text_muted,
                            1.6,
                        );
                    });
                    if !address.is_empty() {
                        ui.add_space(2.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new(address)
                                    .size(FONT_SMALL)
                                    .color(theme.palette.text_muted),
                            )
                            .truncate(true),
                        );
                    }
                    if let Some(key) = note_key {
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(texts.get(key))
                                .size(FONT_SMALL)
                                .color(theme.palette.text_muted),
                        );
                    }
                    if let Some(key) = badge_key {
                        ui.add_space(8.0);
                        badge(ui, theme, texts.get(key), Tone::Accent);
                    }
                });
            });
        });
    response
        .response
        .interact(egui::Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

fn tab_index(tab: DocTab) -> usize {
    match tab {
        DocTab::Overview => 0,
        DocTab::Manual => 1,
        DocTab::Releases => 2,
        DocTab::Shortcuts => 3,
        DocTab::Security => 4,
        DocTab::Community => 5,
    }
}

fn tab_from_index(index: usize) -> DocTab {
    match index {
        0 => DocTab::Overview,
        2 => DocTab::Releases,
        3 => DocTab::Shortcuts,
        4 => DocTab::Security,
        5 => DocTab::Community,
        _ => DocTab::Manual,
    }
}

#[cfg(test)]
fn category_key(category: DocManualCategory) -> &'static str {
    match category {
        DocManualCategory::All => "docs_cat_all",
        DocManualCategory::Fundamentals => "docs_cat_fundamentals",
        DocManualCategory::Finance => "docs_cat_finance",
        DocManualCategory::Operations => "docs_cat_operations",
        DocManualCategory::Tools => "docs_cat_tools",
    }
}

fn chapter_matches(texts: &UiTexts, section: &ManualSection, query: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    std::iter::once(section.title_key)
        .chain(std::iter::once(section.summary_key))
        .chain(section_keys(section))
        .any(|key| texts.get(key).to_lowercase().contains(query))
}

/// Every catalogue key of a section body, in reading order.
fn section_keys(section: &ManualSection) -> Vec<&'static str> {
    let mut keys = Vec::new();
    for block in section.blocks {
        match block {
            DocBlock::Heading(runs) | DocBlock::Paragraph(runs) => {
                keys.extend(runs.iter().map(|run| run.key));
            }
            DocBlock::Bullets(items) => {
                for item in items.iter() {
                    keys.extend(item.iter().map(|run| run.key));
                }
            }
            DocBlock::Callout {
                title,
                bodies,
                bullets,
                ..
            } => {
                keys.extend(title.iter().map(|run| run.key));
                for body in bodies.iter() {
                    keys.extend(body.iter().map(|run| run.key));
                }
                for item in bullets.iter() {
                    keys.extend(item.iter().map(|run| run.key));
                }
            }
            DocBlock::Cards(cards) => {
                for card in cards.iter() {
                    keys.extend(card.title.iter().map(|run| run.key));
                    for body in card.bodies.iter() {
                        keys.extend(body.iter().map(|run| run.key));
                    }
                    for item in card.bullets.iter() {
                        keys.extend(item.iter().map(|run| run.key));
                    }
                }
            }
        }
    }
    keys
}

/// The two newest major cycles of the release table, as the reference preselects them.
fn latest_majors() -> [u8; 2] {
    let mut majors: Vec<u8> = RELEASES.iter().map(|rel| rel.major).collect();
    majors.sort_unstable();
    majors.dedup();
    majors.reverse();
    [
        majors.first().copied().unwrap_or(0),
        majors.get(1).copied().unwrap_or(0),
    ]
}

fn filter_releases(filter: DocReleaseFilter, query: &str) -> Vec<&'static ReleaseEntry> {
    let needle = query.trim().to_lowercase();
    RELEASES
        .iter()
        .filter(|rel| {
            if !needle.is_empty() {
                let ver_tag = format!("v{}", rel.version).to_lowercase();
                return ver_tag.contains(&needle)
                    || rel.version.to_lowercase().contains(&needle)
                    || rel.date.to_lowercase().contains(&needle)
                    || rel.title.to_lowercase().contains(&needle)
                    || rel
                        .highlights
                        .iter()
                        .any(|item| item.to_lowercase().contains(&needle));
            }
            match filter {
                DocReleaseFilter::Recent => latest_majors().contains(&rel.major),
                DocReleaseFilter::All => true,
                DocReleaseFilter::Major(major) => rel.major == major,
            }
        })
        .collect()
}

#[allow(dead_code)]
fn topic_matches(texts: &UiTexts, title: &str, paragraphs: &[&str; 3], query: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    std::iter::once(title)
        .chain(paragraphs.iter().copied())
        .any(|key| texts.get(key).to_lowercase().contains(query))
}

#[cfg(test)]
mod tests {
    use super::*;
    use socdof_core::domain::settings::Language;

    #[test]
    fn search_matches_titles_and_body_text_but_not_unrelated_topics() {
        let texts = UiTexts::embedded(Language::De).expect("German catalogue");
        let (title, body) = TOPICS[0];
        assert!(topic_matches(&texts, title, &body, "backup"));
        assert!(topic_matches(&texts, title, &body, "schnellstart"));
        assert!(!topic_matches(&texts, title, &body, "restaurant"));
        assert!(topic_matches(&texts, title, &body, ""));
    }

    #[test]
    fn every_manual_key_is_translated_in_all_four_languages() {
        // A missing catalogue key would be printed as the raw key inside the manual, which is what
        // the chapter list did for the module chapters. Guard the whole set.
        for (code, language) in [
            ("de", Language::De),
            ("en", Language::En),
            ("fr", Language::Fr),
            ("es", Language::Es),
        ] {
            let texts = UiTexts::embedded(language).expect("catalogue");
            for section in MANUAL_SECTIONS {
                let keys = std::iter::once(section.title_key)
                    .chain(std::iter::once(section.summary_key))
                    .chain(std::iter::once(section.label_key))
                    .chain(section_keys(section));
                for key in keys {
                    assert_ne!(texts.get(key), key, "{code} misses {key}");
                }
            }
            for category in [
                DocManualCategory::All,
                DocManualCategory::Fundamentals,
                DocManualCategory::Finance,
                DocManualCategory::Operations,
                DocManualCategory::Tools,
            ] {
                let key = category_key(category);
                assert_ne!(texts.get(key), key, "{code} misses {key}");
            }
        }
    }

    #[test]
    fn manual_chapters_and_release_filters_match_expected_entries() {
        let texts = UiTexts::embedded(Language::De).expect("German catalogue");
        assert!(MANUAL_SECTIONS.len() >= 20);
        assert!(chapter_matches(&texts, &MANUAL_SECTIONS[0], ""));
        assert!(filter_releases(DocReleaseFilter::Major(25), "")
            .iter()
            .all(|r| r.major == 25));
        assert!(filter_releases(DocReleaseFilter::Major(23), "")
            .iter()
            .any(|r| r.version == "23.0.0"));
        assert_eq!(RELEASES.len(), 277, "the reference history has 277 entries");
        assert!(!filter_releases(DocReleaseFilter::Recent, "FatturaPA").is_empty());
        assert!(filter_releases(DocReleaseFilter::All, "no-such-xyz-release").is_empty());
    }
    #[test]
    fn tab_order_matches_the_reference_and_round_trips() {
        // `DocumentationApp.tsx:1955-2045` lists the showcase first, then the manual; the
        // community tab is the last entry.
        let order = [
            DocTab::Overview,
            DocTab::Manual,
            DocTab::Releases,
            DocTab::Shortcuts,
            DocTab::Security,
            DocTab::Community,
        ];
        for (index, tab) in order.into_iter().enumerate() {
            assert_eq!(tab_index(tab), index);
            assert_eq!(tab_from_index(index), tab);
        }
    }

    #[test]
    fn the_community_tab_paints_the_project_and_both_link_cards() {
        for language in [Language::De, Language::En] {
            for (width, height) in [(1000, 1000), (520, 1200)] {
                let theme = Theme::new(crate::theme::Appearance::Light, "indigo");
                let texts = UiTexts::embedded(language).expect("catalogue");
                let mut focus = FocusState::default();
                let mut state = DocumentationState {
                    tab: DocTab::Community,
                    ..Default::default()
                };
                let mut off = crate::offscreen::Offscreen::new(width, height);
                theme.apply(off.ctx());
                for _ in 0..3 {
                    off.run(Vec::new(), |ctx| {
                        documentation(ctx, &theme, &texts, &mut focus, &mut state);
                    });
                }
                let painted = off.text();
                for key in [
                    "docs_tab_community",
                    "docs_community_title",
                    "docs_community_desc",
                    "docs_community_github_title",
                    "docs_community_github_badge",
                    "docs_community_discord_title",
                    "docs_community_discord_desc",
                ] {
                    assert!(
                        painted.contains(texts.get(key)),
                        "{language:?} at {width}px misses {key}"
                    );
                }
                assert!(painted.contains("github.com/Strudelcode/SOCDOF"));
                assert!(painted.contains("discord.gg/QW85EaXTgB"));
            }
        }
    }

    #[test]
    fn community_links_are_openable_web_addresses() {
        assert!(crate::link::is_openable(GITHUB_REPO_URL));
        assert!(crate::link::is_openable(DISCORD_URL));
        assert!(!crate::link::is_openable("file:///etc/passwd"));
        assert!(!crate::link::is_openable("javascript:alert(1)"));
    }
}
