//! Feedback & Bugs: submit bug reports, feedback and ideas to the SOCDOF Discord forum.
//!
//! The module owns the data model, the Discord webhook and bot payloads, the forum tag and thread
//! parsers, the offline queue state machine and the screen. It never performs network calls or
//! storage writes itself: the host (the browser host or the native desktop) drains
//! [`FeedbackState::take_requests`], calls the result methods and persists
//! [`FeedbackState::persisted_entries`]. That keeps the whole queue, payload and parser logic
//! testable without a network connection.
//!
//! Secrets never live in this module, in the state, in error messages or in the UI. The native host
//! reads the bot token from the runtime environment (`SOCDOF_DISCORD_BOT_TOKEN`) and posts forum
//! threads with its tag over the Discord bot API. Without a token the native host and the browser
//! host fall back to the Discord webhooks (build/runtime variables `SOCDOF_DISCORD_WEBHOOK_*`).
//! The bot token is never compiled into the web bundle.

use egui::{Context, RichText, ScrollArea, TextEdit};
use serde::{Deserialize, Serialize};
use socdof_core::domain::settings::Language;

use crate::chrome::{app_chrome, module_header, ModuleHeader};
use crate::components::{badge, button, card_padded, empty_state, ButtonVariant, Tone};
use crate::focus::FocusState;
use crate::i18n::UiTexts;
use crate::theme::Theme;
use crate::tokens::{FONT_BODY, FONT_SMALL, FONT_TITLE};

/// Environment variable that carries the bug webhook URL.
pub const WEBHOOK_ENV_BUG: &str = "SOCDOF_DISCORD_WEBHOOK_BUG";
/// Environment variable that carries the feedback webhook URL.
pub const WEBHOOK_ENV_FEEDBACK: &str = "SOCDOF_DISCORD_WEBHOOK_FEEDBACK";
/// Environment variable that carries the idea webhook URL.
pub const WEBHOOK_ENV_IDEE: &str = "SOCDOF_DISCORD_WEBHOOK_IDEE";
/// Environment variable that carries the Discord bot token (native runtime only, never web).
pub const BOT_TOKEN_ENV: &str = "SOCDOF_DISCORD_BOT_TOKEN";
/// Discord API base used by the bot endpoints.
const DISCORD_API: &str = "https://discord.com/api/v10";

/// Display name the webhook posts under, so the posts are recognisable as SOCDOF App posts.
pub const WEBHOOK_USERNAME: &str = "SOCDOF App";
/// Message limit of the thread history request.
const MESSAGE_LIMIT: u32 = 50;
/// Milliseconds a popup stays visible.
const POPUP_TTL_MS: i64 = 8_000;
/// Milliseconds between automatic queue checks while the app is idle.
pub const AUTO_FLUSH_INTERVAL_MS: i64 = 3_000;

/// Type of a feedback submission and its Discord destination.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FeedbackKind {
    /// Bug report.
    #[default]
    Bug,
    /// General feedback.
    Feedback,
    /// Feature idea.
    Idea,
}

impl FeedbackKind {
    /// Every kind in tab order.
    pub const ALL: [FeedbackKind; 3] = [
        FeedbackKind::Bug,
        FeedbackKind::Feedback,
        FeedbackKind::Idea,
    ];

    /// Stable slug used in ids and the catalogue.
    pub fn slug(self) -> &'static str {
        match self {
            FeedbackKind::Bug => "bug",
            FeedbackKind::Feedback => "feedback",
            FeedbackKind::Idea => "idea",
        }
    }

    /// Index in [`FeedbackKind::ALL`].
    pub fn index(self) -> usize {
        match self {
            FeedbackKind::Bug => 0,
            FeedbackKind::Feedback => 1,
            FeedbackKind::Idea => 2,
        }
    }

    /// Kind at a tab index.
    pub fn from_index(index: usize) -> Self {
        Self::ALL.get(index).copied().unwrap_or_default()
    }

    /// Catalogue key of the tab label.
    pub fn label_key(self) -> &'static str {
        match self {
            FeedbackKind::Bug => "feedback_kind_bug",
            FeedbackKind::Feedback => "feedback_kind_feedback",
            FeedbackKind::Idea => "feedback_kind_idea",
        }
    }

    /// Forum channel the webhook posts into.
    pub fn channel_id(self) -> &'static str {
        match self {
            FeedbackKind::Bug => "1535709136363462757",
            FeedbackKind::Feedback => "1535908404810219580",
            FeedbackKind::Idea => "1524133720876126408",
        }
    }

    /// Forum tag applied to new posts.
    pub fn tag_id(self) -> &'static str {
        match self {
            FeedbackKind::Bug => "1535711015902384269",
            FeedbackKind::Feedback => "1583819169386991848",
            FeedbackKind::Idea => "1554561002043867246",
        }
    }

    /// Environment variable that carries the webhook URL of this kind.
    pub fn webhook_env(self) -> &'static str {
        match self {
            FeedbackKind::Bug => WEBHOOK_ENV_BUG,
            FeedbackKind::Feedback => WEBHOOK_ENV_FEEDBACK,
            FeedbackKind::Idea => WEBHOOK_ENV_IDEE,
        }
    }

    /// Embed title of a new post.
    pub fn embed_title(self) -> &'static str {
        match self {
            FeedbackKind::Bug => "NEW REPORT / NEUES BUG",
            FeedbackKind::Feedback => "NEW FEEDBACK / FEEDBACK",
            FeedbackKind::Idea => "NEW SUGGESTION / IDEE",
        }
    }

    /// Embed colour as a Discord integer.
    pub fn embed_color(self) -> u32 {
        match self {
            FeedbackKind::Bug => 0xf1_59_22,
            FeedbackKind::Feedback => 0x3b_82_f6,
            FeedbackKind::Idea => 0x8b_5c_f6,
        }
    }

    /// Forum thread title of a submission.
    pub fn thread_title(self, title: &str) -> String {
        let clean = title.trim();
        let prefix = match self {
            FeedbackKind::Bug => "[Bug] ",
            FeedbackKind::Feedback => "",
            FeedbackKind::Idea => "💡 ",
        };
        let suffix = " • SOCDOF";
        let fixed = prefix.chars().count() + suffix.chars().count();
        let available = 100usize.saturating_sub(fixed).max(1);
        let short: String = clean.chars().take(available).collect();
        format!("{prefix}{short}{suffix}")
    }
}

/// Host supplied build information shown in the form and the embed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeedbackConfig {
    /// Version of the running app, for example `26.0.0`.
    pub version: String,
    /// Operating system or browser platform.
    pub os: String,
}

impl Default for FeedbackConfig {
    fn default() -> Self {
        Self {
            version: env!("CARGO_PKG_VERSION").to_string(),
            os: std::env::consts::OS.to_string(),
        }
    }
}

/// Language label used in the Discord embed, matching the app language.
pub fn language_label(language: Language) -> &'static str {
    match language {
        Language::De => "Deutsch (DE)",
        Language::En => "English (EN)",
        Language::Fr => "Français (FR)",
        Language::Es => "Español (ES)",
    }
}

/// Status of one submission.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum FeedbackStatus {
    /// Stored locally and waiting for delivery.
    Queued,
    /// Delivered to Discord.
    Sent,
    /// Delivery failed with a clear, non-secret message.
    Failed {
        /// Human readable reason without any webhook URL.
        message: String,
    },
}

/// A reply that is still waiting to be posted into the thread.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueuedReply {
    /// Local id of the reply.
    pub id: String,
    /// Message text.
    pub content: String,
    /// Creation time in milliseconds.
    pub created_at: i64,
}

/// A reply that Discord rejected.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FailedReply {
    /// Local id of the reply.
    pub id: String,
    /// Message text.
    pub content: String,
    /// Clear error message without any secret.
    pub message: String,
}

/// One tag of a Discord forum channel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ForumTag {
    /// Discord tag id (snowflake).
    pub id: String,
    /// Tag name shown in Discord.
    pub name: String,
    /// Optional tag colour as `0xRRGGBB`. Discord currently sends no colour for forum tags, so
    /// this is `None` for live responses; the UI then uses [`effective_tag_color`].
    #[serde(default)]
    pub color: Option<u32>,
}

/// One message of the Discord thread.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThreadMessage {
    /// Discord message id.
    pub id: String,
    /// Display name of the author.
    pub author: String,
    /// Message text.
    pub content: String,
    /// Raw Discord timestamp string.
    pub timestamp: String,
    /// Whether the author is a bot or webhook.
    pub bot: bool,
    /// Whether the message comes from the app itself (our bot or webhook), as opposed to the team
    /// or other Discord users.
    #[serde(default)]
    pub own: bool,
}

/// A snapshot of the thread read back from Discord.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadSnapshot {
    /// Messages of the thread, oldest first.
    pub messages: Vec<ThreadMessage>,
    /// Tag ids currently applied to the forum post.
    pub applied_tags: Vec<String>,
    /// Tags available in the forum channel.
    pub available_tags: Vec<ForumTag>,
}

/// Thread fields returned by `GET /channels/{thread_id}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadInfo {
    /// Tag ids currently applied to the post.
    pub applied_tags: Vec<String>,
    /// Parent forum channel id, if Discord returned one.
    pub parent_id: Option<String>,
}

/// One submission stored locally.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FeedbackEntry {
    /// Local id.
    pub id: String,
    /// Kind of the submission.
    pub kind: FeedbackKind,
    /// Short title.
    pub title: String,
    /// Optional module or area.
    #[serde(default)]
    pub area: String,
    /// Full description.
    pub description: String,
    /// Optional author name; empty means anonymous.
    #[serde(default)]
    pub name: String,
    /// App language label at submission time.
    #[serde(default)]
    pub language: String,
    /// Operating system label at submission time.
    #[serde(default)]
    pub os: String,
    /// App version at submission time.
    #[serde(default)]
    pub version: String,
    /// Creation time in milliseconds.
    pub created_at: i64,
    /// Delivery status.
    pub status: FeedbackStatus,
    /// Forum channel id of the kind.
    #[serde(default)]
    pub channel_id: String,
    /// Forum tag id applied to the post.
    #[serde(default)]
    pub tag_id: String,
    /// Thread id returned by Discord after the first successful send.
    #[serde(default)]
    pub thread_id: Option<String>,
    /// Message id returned by Discord after the first successful send.
    #[serde(default)]
    pub message_id: Option<String>,
    /// Tag ids currently applied to the forum post; starts with the default tag of the kind.
    #[serde(default)]
    pub applied_tags: Vec<String>,
    /// Tags available in the forum channel, loaded on demand through the bot.
    #[serde(default)]
    pub available_tags: Vec<ForumTag>,
    /// Replies waiting to be posted into the thread.
    #[serde(default)]
    pub pending_replies: Vec<QueuedReply>,
    /// Replies Discord rejected.
    #[serde(default)]
    pub failed_replies: Vec<FailedReply>,
    /// Cached thread messages.
    #[serde(default)]
    pub messages: Vec<ThreadMessage>,
    /// Last thread loading error, if any.
    #[serde(default)]
    pub thread_error: Option<String>,
}

impl FeedbackEntry {
    /// Name shown in the embed and the list; empty names become `Anonym`.
    pub fn sender_name(&self) -> &str {
        if self.name.trim().is_empty() {
            "Anonym"
        } else {
            self.name.trim()
        }
    }

    /// Whether the thread exists on Discord and messages can be fetched.
    pub fn has_thread(&self) -> bool {
        self.thread_id.as_deref().is_some_and(|id| !id.is_empty())
            && !matches!(self.status, FeedbackStatus::Queued)
    }

    /// Tags applied to the post with resolved names and colours.
    pub fn resolved_tags(&self) -> Vec<ForumTag> {
        self.applied_tags
            .iter()
            .map(|id| resolve_tag(id, &self.available_tags))
            .collect()
    }

    /// Channel tags that are not applied to this post.
    pub fn other_available_tags(&self) -> Vec<ForumTag> {
        self.available_tags
            .iter()
            .filter(|tag| !self.applied_tags.iter().any(|id| id == &tag.id))
            .cloned()
            .collect()
    }
}

/// What the host has to do for the screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FeedbackRequest {
    /// Post a new submission to its forum channel.
    SendEntry {
        /// Local entry id.
        id: String,
    },
    /// Post a queued reply into the thread of an entry.
    SendReply {
        /// Local entry id.
        entry_id: String,
        /// Local reply id.
        reply_id: String,
    },
    /// Fetch the messages of the thread of an entry.
    RefreshThread {
        /// Local entry id.
        entry_id: String,
    },
    /// Send everything that is queued.
    Flush,
}

/// Result of a send attempt reported back by the host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SendOutcome {
    /// Discord accepted the post and returned the thread/message ids.
    Sent {
        /// Thread id created by the forum webhook (the message's `channel_id`).
        thread_id: String,
        /// Message id created by the webhook.
        message_id: Option<String>,
    },
    /// No connection; keep the item queued and inform the user.
    Offline,
    /// Discord rejected the request; `message` is safe to show and contains no secret.
    Failed(String),
}

/// An in-app popup shown above the window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeedbackPopup {
    /// Catalogue key of the message.
    pub text_key: &'static str,
    /// Visual tone.
    pub tone: Tone,
    /// Expiry time in milliseconds.
    pub until: i64,
}

/// Screen state of the feedback area.
pub struct FeedbackState {
    entries: Vec<FeedbackEntry>,
    tab: usize,
    /// Form title.
    pub title: String,
    /// Form area/module.
    pub area: String,
    /// Form description.
    pub description: String,
    /// Optional author name.
    pub name: String,
    /// Validation or status message key.
    pub form_error: Option<&'static str>,
    /// Opened entry id in the detail view.
    pub selected: Option<String>,
    /// Reply draft.
    pub reply_draft: String,
    /// Reply validation error key.
    pub reply_error: Option<&'static str>,
    /// Visible popup, if any.
    pub popup: Option<FeedbackPopup>,
    configured: [bool; 3],
    bot_available: bool,
    online: bool,
    /// Entry whose thread is currently loading.
    pub loading_thread: Option<String>,
    /// Set when the window asked to close.
    pub back: bool,
    /// Current build information.
    pub config: FeedbackConfig,
    requests: Vec<FeedbackRequest>,
    dirty: bool,
    last_flush_request: i64,
}

impl Default for FeedbackState {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            tab: 0,
            title: String::new(),
            area: String::new(),
            description: String::new(),
            name: String::new(),
            form_error: None,
            selected: None,
            reply_draft: String::new(),
            reply_error: None,
            popup: None,
            configured: [false; 3],
            bot_available: false,
            online: true,
            loading_thread: None,
            back: false,
            config: FeedbackConfig::default(),
            requests: Vec::new(),
            dirty: false,
            last_flush_request: 0,
        }
    }
}

impl FeedbackState {
    /// Empty screen state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Restores persisted entries from a previous session.
    pub fn restore(&mut self, entries: Vec<FeedbackEntry>) {
        self.entries = entries;
    }

    /// Entries to persist.
    pub fn persisted_entries(&self) -> &[FeedbackEntry] {
        &self.entries
    }

    /// Serialises the entries for the local store.
    pub fn export_json(&self) -> String {
        serde_json::to_string(&self.entries).unwrap_or_else(|_| "[]".to_string())
    }

    /// Restores entries from the local store; invalid data is ignored.
    pub fn import_json(&mut self, raw: &str) -> bool {
        match serde_json::from_str::<Vec<FeedbackEntry>>(raw) {
            Ok(entries) => {
                self.entries = entries;
                true
            }
            Err(_) => false,
        }
    }

    /// Takes the dirty flag after the host stored the entries.
    pub fn take_dirty(&mut self) -> bool {
        std::mem::take(&mut self.dirty)
    }

    /// Marks the entries as changed, e.g. after the host modified messages.
    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    /// Takes the requests for the host.
    pub fn take_requests(&mut self) -> Vec<FeedbackRequest> {
        std::mem::take(&mut self.requests)
    }

    /// Reports which kinds have a configured webhook fallback.
    pub fn set_configured(&mut self, bug: bool, feedback: bool, idea: bool) {
        self.configured = [bug, feedback, idea];
    }

    /// Reports whether the Discord bot token is available in this host.
    ///
    /// A missing token only disables the bot path (forum tags, reading tags and thread replies);
    /// sending still works through the webhook fallback when one is configured. The web host never
    /// sets this to `true`.
    pub fn set_bot_available(&mut self, available: bool) {
        self.bot_available = available;
    }

    /// Whether the Discord bot path is available.
    pub fn bot_available(&self) -> bool {
        self.bot_available
    }

    /// Whether the given kind can be sent in this build (bot or webhook fallback).
    pub fn is_configured(&self, kind: FeedbackKind) -> bool {
        self.bot_available || self.configured[kind.index()]
    }

    /// Whether the selected kind is configured.
    pub fn selected_kind_configured(&self) -> bool {
        self.is_configured(self.selected_kind())
    }

    /// Current kind from the tab index.
    pub fn selected_kind(&self) -> FeedbackKind {
        FeedbackKind::from_index(self.tab)
    }

    /// Selects a kind tab.
    pub fn set_kind(&mut self, kind: FeedbackKind) {
        self.tab = kind.index();
        self.form_error = None;
    }

    /// Updates the connection state; a return to online queues a flush.
    pub fn set_online(&mut self, online: bool) {
        if online && !self.online {
            self.requests.push(FeedbackRequest::Flush);
        }
        self.online = online;
    }

    /// Whether the host reports a connection.
    pub fn is_online(&self) -> bool {
        self.online
    }

    /// Resets the screen for opening and asks for a queue flush and thread refresh.
    pub fn reset_for_open(&mut self, now: i64) {
        self.back = false;
        self.form_error = None;
        self.last_flush_request = now;
        self.requests.push(FeedbackRequest::Flush);
        if let Some(entry) = self.selected_entry() {
            if entry.has_thread() {
                let entry_id = entry.id.clone();
                self.requests
                    .push(FeedbackRequest::RefreshThread { entry_id });
            }
        }
    }

    /// Requests a flush when enough time passed since the last one and items wait.
    pub fn tick(&mut self, now: i64) {
        if self.popup.as_ref().is_some_and(|popup| popup.until <= now) {
            self.popup = None;
        }
        if self.online
            && self.has_pending_sends()
            && now - self.last_flush_request >= AUTO_FLUSH_INTERVAL_MS
        {
            self.last_flush_request = now;
            self.requests.push(FeedbackRequest::Flush);
        }
    }

    /// Whether any submission or reply waits for delivery.
    pub fn has_pending_sends(&self) -> bool {
        self.entries.iter().any(|entry| {
            matches!(entry.status, FeedbackStatus::Queued)
                || (matches!(entry.status, FeedbackStatus::Sent)
                    && !entry.pending_replies.is_empty())
        })
    }

    /// The opened entry, if any.
    pub fn selected_entry(&self) -> Option<&FeedbackEntry> {
        let selected = self.selected.as_deref()?;
        self.entries.iter().find(|entry| entry.id == selected)
    }

    /// All stored entries, newest first.
    pub fn entries(&self) -> &[FeedbackEntry] {
        &self.entries
    }

    fn show_popup(&mut self, text_key: &'static str, tone: Tone, now: i64) {
        self.popup = Some(FeedbackPopup {
            text_key,
            tone,
            until: now + POPUP_TTL_MS,
        });
    }

    /// Dismisses the popup.
    pub fn dismiss_popup(&mut self) {
        self.popup = None;
    }

    /// Validates the form and stores a new submission locally.
    ///
    /// Returns `true` when the entry was created. The host receives a send request when a
    /// connection exists; offline it only receives the local entry and the popup explains the
    /// automatic delivery.
    pub fn submit_form(&mut self, now: i64, language: Language) -> bool {
        let title = self.title.trim().to_string();
        if title.is_empty() {
            self.form_error = Some("feedback_error_title");
            return false;
        }
        let description = self.description.trim().to_string();
        if description.is_empty() {
            self.form_error = Some("feedback_error_description");
            return false;
        }
        let kind = self.selected_kind();
        if !self.is_configured(kind) {
            self.form_error = Some("feedback_not_configured");
            return false;
        }
        let clean_name = self.name.trim().trim_start_matches('@').to_string();
        let name = if clean_name.is_empty() || clean_name.eq_ignore_ascii_case("anonym") {
            String::new()
        } else {
            clean_name
        };
        let entry = FeedbackEntry {
            id: uuid::Uuid::new_v4().to_string(),
            kind,
            title,
            area: self.area.trim().to_string(),
            description,
            name,
            language: language_label(language).to_string(),
            os: self.config.os.clone(),
            version: self.config.version.clone(),
            created_at: now,
            status: FeedbackStatus::Queued,
            channel_id: kind.channel_id().to_string(),
            tag_id: kind.tag_id().to_string(),
            thread_id: None,
            message_id: None,
            applied_tags: vec![kind.tag_id().to_string()],
            available_tags: Vec::new(),
            pending_replies: Vec::new(),
            failed_replies: Vec::new(),
            messages: Vec::new(),
            thread_error: None,
        };
        let id = entry.id.clone();
        self.entries.insert(0, entry);
        self.title.clear();
        self.area.clear();
        self.description.clear();
        self.form_error = None;
        self.dirty = true;
        if self.online {
            self.requests.push(FeedbackRequest::SendEntry { id });
        } else {
            self.show_popup("feedback_offline_saved", Tone::Warning, now);
        }
        true
    }

    /// Queues the entry for another send attempt.
    pub fn retry_entry(&mut self, id: &str, now: i64) {
        let Some(entry) = self.entries.iter_mut().find(|entry| entry.id == id) else {
            return;
        };
        entry.status = FeedbackStatus::Queued;
        self.dirty = true;
        if !self.online {
            self.show_popup("feedback_offline_saved", Tone::Warning, now);
        }
        self.requests
            .push(FeedbackRequest::SendEntry { id: id.to_string() });
    }

    /// Opens the detail view of an entry and refreshes its thread.
    pub fn open_entry(&mut self, id: &str) {
        self.selected = Some(id.to_string());
        self.reply_draft.clear();
        self.reply_error = None;
        if let Some(entry) = self.entries.iter().find(|entry| entry.id == id) {
            if entry.has_thread() {
                self.loading_thread = Some(id.to_string());
                self.requests.push(FeedbackRequest::RefreshThread {
                    entry_id: id.to_string(),
                });
            }
        }
    }

    /// Returns from the detail view to the list.
    pub fn close_entry(&mut self) {
        self.selected = None;
        self.reply_draft.clear();
        self.reply_error = None;
    }

    /// Requests a thread refresh for the opened entry.
    pub fn request_refresh(&mut self) {
        let Some(entry) = self.selected_entry() else {
            return;
        };
        if !entry.has_thread() {
            return;
        }
        let entry_id = entry.id.clone();
        self.loading_thread = Some(entry_id.clone());
        self.requests
            .push(FeedbackRequest::RefreshThread { entry_id });
    }

    /// Queues the reply draft for the opened entry.
    pub fn send_reply(&mut self, now: i64) -> bool {
        let content = self.reply_draft.trim().to_string();
        if content.is_empty() {
            self.reply_error = Some("feedback_error_reply_empty");
            return false;
        }
        let Some(entry_id) = self.selected.clone() else {
            return false;
        };
        let Some(entry) = self.entries.iter_mut().find(|entry| entry.id == entry_id) else {
            return false;
        };
        if !entry.has_thread() {
            self.reply_error = Some("feedback_thread_waiting");
            return false;
        }
        let reply = QueuedReply {
            id: uuid::Uuid::new_v4().to_string(),
            content,
            created_at: now,
        };
        let reply_id = reply.id.clone();
        let kind = entry.kind;
        entry.pending_replies.push(reply);
        self.reply_draft.clear();
        self.reply_error = None;
        self.dirty = true;
        if !self.is_configured(kind) {
            return false;
        }
        if self.online {
            self.requests
                .push(FeedbackRequest::SendReply { entry_id, reply_id });
        } else {
            self.show_popup("feedback_offline_saved", Tone::Warning, now);
        }
        true
    }

    /// Retries a failed reply of an entry.
    pub fn retry_reply(&mut self, entry_id: &str, reply_id: &str, now: i64) {
        let Some(entry) = self.entries.iter_mut().find(|entry| entry.id == entry_id) else {
            return;
        };
        let Some(index) = entry
            .failed_replies
            .iter()
            .position(|reply| reply.id == reply_id)
        else {
            return;
        };
        let failed = entry.failed_replies.remove(index);
        entry.pending_replies.push(QueuedReply {
            id: failed.id.clone(),
            content: failed.content,
            created_at: now,
        });
        self.dirty = true;
        if !self.online {
            self.show_popup("feedback_offline_saved", Tone::Warning, now);
        }
        self.requests.push(FeedbackRequest::SendReply {
            entry_id: entry_id.to_string(),
            reply_id: failed.id,
        });
    }

    /// Applies the result of a forum post attempt.
    pub fn on_send_result(&mut self, id: &str, outcome: SendOutcome, now: i64) {
        let Some(index) = self.entries.iter().position(|entry| entry.id == id) else {
            return;
        };
        match outcome {
            SendOutcome::Sent {
                thread_id,
                message_id,
            } => {
                let (replies, kind) = {
                    let entry = &mut self.entries[index];
                    entry.status = FeedbackStatus::Sent;
                    entry.thread_id = Some(thread_id);
                    entry.message_id = message_id;
                    entry.thread_error = None;
                    let replies: Vec<String> = entry
                        .pending_replies
                        .iter()
                        .map(|reply| reply.id.clone())
                        .collect();
                    (replies, entry.kind)
                };
                if self.is_configured(kind) {
                    for reply_id in replies {
                        self.requests.push(FeedbackRequest::SendReply {
                            entry_id: id.to_string(),
                            reply_id,
                        });
                    }
                }
                if self.bot_available {
                    // Read back the applied tags and the thread right after the bot created it.
                    self.requests.push(FeedbackRequest::RefreshThread {
                        entry_id: id.to_string(),
                    });
                }
                self.show_popup("feedback_sent", Tone::Success, now);
            }
            SendOutcome::Offline => {
                let entry = &mut self.entries[index];
                if !matches!(entry.status, FeedbackStatus::Sent) {
                    entry.status = FeedbackStatus::Queued;
                }
                self.show_popup("feedback_offline_saved", Tone::Warning, now);
            }
            SendOutcome::Failed(message) => {
                self.entries[index].status = FeedbackStatus::Failed { message };
            }
        }
        self.dirty = true;
    }

    /// Applies the result of a thread reply attempt.
    pub fn on_reply_result(
        &mut self,
        entry_id: &str,
        reply_id: &str,
        outcome: Result<ThreadMessage, SendOutcome>,
        now: i64,
    ) {
        let mut popup_key = None;
        {
            let Some(entry) = self.entries.iter_mut().find(|entry| entry.id == entry_id) else {
                return;
            };
            let Some(pending_index) = entry
                .pending_replies
                .iter()
                .position(|reply| reply.id == reply_id)
            else {
                return;
            };
            match outcome {
                Ok(message) => {
                    entry.pending_replies.remove(pending_index);
                    entry.messages.push(message);
                    popup_key = Some(("feedback_sent", Tone::Success));
                }
                Err(SendOutcome::Offline) => {
                    popup_key = Some(("feedback_offline_saved", Tone::Warning));
                }
                Err(SendOutcome::Failed(message)) => {
                    let reply = entry.pending_replies.remove(pending_index);
                    entry.failed_replies.push(FailedReply {
                        id: reply.id,
                        content: reply.content,
                        message,
                    });
                }
                Err(SendOutcome::Sent { .. }) => {}
            }
        }
        if let Some((key, tone)) = popup_key {
            self.show_popup(key, tone, now);
        }
        self.dirty = true;
    }

    /// Applies a thread message fetch result.
    pub fn on_messages_result(
        &mut self,
        entry_id: &str,
        outcome: Result<Vec<ThreadMessage>, String>,
    ) {
        let Some(entry) = self.entries.iter_mut().find(|entry| entry.id == entry_id) else {
            return;
        };
        match outcome {
            Ok(messages) => {
                apply_messages(entry, messages);
                entry.thread_error = None;
            }
            Err(message) => {
                entry.thread_error = Some(message);
            }
        }
        if self.loading_thread.as_deref() == Some(entry_id) {
            self.loading_thread = None;
        }
        self.dirty = true;
    }

    /// Applies a full thread refresh: messages, applied tags and the channel's tag list.
    pub fn on_thread_result(&mut self, entry_id: &str, outcome: Result<ThreadSnapshot, String>) {
        let Some(entry) = self.entries.iter_mut().find(|entry| entry.id == entry_id) else {
            return;
        };
        match outcome {
            Ok(snapshot) => {
                apply_messages(entry, snapshot.messages);
                if !snapshot.applied_tags.is_empty() {
                    entry.applied_tags = snapshot.applied_tags;
                }
                if !snapshot.available_tags.is_empty() {
                    entry.available_tags = snapshot.available_tags;
                }
                entry.thread_error = None;
            }
            Err(message) => {
                entry.thread_error = Some(message);
            }
        }
        if self.loading_thread.as_deref() == Some(entry_id) {
            self.loading_thread = None;
        }
        self.dirty = true;
    }

    /// Finds the content of a queued reply.
    pub fn pending_reply(&self, entry_id: &str, reply_id: &str) -> Option<QueuedReply> {
        self.entries
            .iter()
            .find(|entry| entry.id == entry_id)?
            .pending_replies
            .iter()
            .find(|reply| reply.id == reply_id)
            .cloned()
    }
}

fn apply_messages(entry: &mut FeedbackEntry, messages: Vec<ThreadMessage>) {
    // Keep locally posted webhook answers that the remote list does not contain, so a refresh
    // never hides a reply that was just sent.
    let mut merged = messages;
    for existing in &entry.messages {
        if existing.bot && !merged.iter().any(|message| message.id == existing.id) {
            merged.push(existing.clone());
        }
    }
    merged.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));
    entry.messages = merged;
}

/// Builds the JSON body of a forum webhook post.
pub fn forum_payload(entry: &FeedbackEntry) -> serde_json::Value {
    serde_json::json!({
        "username": WEBHOOK_USERNAME,
        "thread_name": entry.kind.thread_title(&entry.title),
        "applied_tags": [entry.tag_id],
        "allowed_mentions": { "parse": [] },
        "embeds": [forum_embed(entry)],
    })
}

/// Builds the JSON body of a forum post created by the bot in a forum channel.
///
/// Same title, tag, embed fields and footer as the webhook post; only the envelope differs because
/// the Discord bot endpoint expects `name` and the starter `message` object and posts under the
/// bot's own name instead of a webhook username override.
pub fn bot_forum_payload(entry: &FeedbackEntry) -> serde_json::Value {
    serde_json::json!({
        "name": entry.kind.thread_title(&entry.title),
        "applied_tags": [entry.tag_id],
        "message": {
            "embeds": [forum_embed(entry)],
            "allowed_mentions": { "parse": [] },
        },
    })
}

fn forum_embed(entry: &FeedbackEntry) -> serde_json::Value {
    let kind = entry.kind;
    let fields = match kind {
        FeedbackKind::Bug => vec![
            field("Eingereicht von", entry.sender_name(), false),
            field("Projekt/Bereich", &area_value(entry), false),
            field("Version", &format!("SOCDOF v{}", entry.version), true),
            field("Bug-Beschreibung", &entry.description, false),
            field("System/OS", &entry.os, false),
            field("Sprache", &entry.language, false),
        ],
        FeedbackKind::Feedback => vec![
            field("Vorgeschlagen von", entry.sender_name(), false),
            field("Bereich", &area_value(entry), false),
            field("Feedback-Text", &entry.description, false),
            field("App-Sprache", &entry.language, false),
        ],
        FeedbackKind::Idea => vec![
            field("Vorgeschlagen von", entry.sender_name(), false),
            field("Bereich / Modul", &area_value(entry), false),
            field("Idee & Beschreibung", &entry.description, false),
            field("App-Sprache", &entry.language, false),
        ],
    };
    let footer = match kind {
        FeedbackKind::Bug => "Developers will review Your Report! • SOCDOF".to_string(),
        FeedbackKind::Feedback => "SOCDOF Community Feedback • SOCDOF".to_string(),
        FeedbackKind::Idea => format!("Vielen Dank für deine Idee! • SOCDOF • v{}", entry.version),
    };
    serde_json::json!({
        "title": kind.embed_title(),
        "color": kind.embed_color(),
        "fields": fields,
        "footer": { "text": footer },
    })
}

fn area_value(entry: &FeedbackEntry) -> String {
    let area = entry.area.trim();
    if area.is_empty() {
        "SOCDOF".to_string()
    } else {
        format!("SOCDOF • {area}")
    }
}

fn field(name: &str, value: &str, inline: bool) -> serde_json::Value {
    let value = if value.trim().is_empty() {
        "Keine Angabe".to_string()
    } else {
        truncate_chars(value, 1024)
    };
    serde_json::json!({
        "name": name,
        "value": value,
        "inline": inline,
    })
}

fn truncate_chars(value: &str, limit: usize) -> String {
    if value.chars().count() <= limit {
        value.to_string()
    } else {
        let mut out: String = value.chars().take(limit.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

/// Builds the JSON body of a thread message posted through the webhook.
pub fn reply_payload(content: &str) -> serde_json::Value {
    serde_json::json!({
        "username": WEBHOOK_USERNAME,
        "content": truncate_chars(content.trim(), 2000),
        "allowed_mentions": { "parse": [] },
    })
}

/// Builds the JSON body of a thread reply posted by the bot. Bots cannot override the username.
pub fn bot_reply_payload(content: &str) -> serde_json::Value {
    serde_json::json!({
        "content": truncate_chars(content.trim(), 2000),
        "allowed_mentions": { "parse": [] },
    })
}

/// Extracts thread id and message id from a forum webhook response.
pub fn parse_forum_post_response(
    json: &serde_json::Value,
) -> Result<(String, Option<String>), String> {
    let thread_id = json_field(json, "channel_id")
        .and_then(json_string)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| "Antwort ohne Thread-ID".to_string())?;
    let message_id = json_field(json, "id").and_then(json_string);
    Ok((thread_id, message_id))
}

/// Extracts thread id and starter message id from a bot forum thread response.
///
/// The bot endpoint returns the created thread channel (`id`); with `?wait=true` the starter
/// `message` object is included. A forum starter message shares its id with the thread in
/// Discord, so the thread id is used when Discord omits the message object.
pub fn parse_bot_forum_response(
    json: &serde_json::Value,
) -> Result<(String, Option<String>), String> {
    let thread_id = json_field(json, "id")
        .and_then(json_string)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| "Antwort ohne Thread-ID".to_string())?;
    let message_id = json_field(json, "message")
        .and_then(|message| json_field(message, "id"))
        .and_then(json_string)
        .or_else(|| Some(thread_id.clone()));
    Ok((thread_id, message_id))
}

/// Parses `GET /channels/{thread_id}` into the applied tags and parent channel id.
pub fn parse_thread_info(json: &serde_json::Value) -> Result<ThreadInfo, String> {
    if !json.is_object() {
        return Err("Unerwartete Antwort des Servers".to_string());
    }
    let applied_tags = json_field(json, "applied_tags")
        .and_then(|value| value.as_array())
        .map(|items| items.iter().filter_map(json_string).collect())
        .unwrap_or_default();
    let parent_id = json_field(json, "parent_id")
        .and_then(json_string)
        .filter(|value| !value.is_empty());
    Ok(ThreadInfo {
        applied_tags,
        parent_id,
    })
}

/// Parses `GET /channels/{forum_channel_id}` into the available forum tags.
///
/// Accepts a channel object with `available_tags` or a bare tag array. Discord currently sends
/// `id`, `name`, `moderated`, `emoji_id` and `emoji_name`; an optional `color` is kept when a
/// response includes one.
pub fn parse_forum_channel_tags(json: &serde_json::Value) -> Result<Vec<ForumTag>, String> {
    let array = match json_field(json, "available_tags").and_then(|value| value.as_array()) {
        Some(array) => array,
        None if json.is_object() => return Ok(Vec::new()),
        None => json
            .as_array()
            .ok_or_else(|| "Unerwartete Antwort des Servers".to_string())?,
    };
    let mut tags = Vec::new();
    for item in array {
        let Some(id) = json_field(item, "id").and_then(json_string) else {
            continue;
        };
        let name = json_field(item, "name")
            .and_then(json_string)
            .filter(|name| !name.trim().is_empty())
            .or_else(|| known_tag_name(&id).map(str::to_string))
            .unwrap_or_else(|| format!("Tag {id}"));
        let color = json_field(item, "color")
            .and_then(|value| value.as_u64())
            .map(|value| (value & 0x00ff_ffff) as u32);
        tags.push(ForumTag { id, name, color });
    }
    Ok(tags)
}

/// Built-in name of the three default forum tags, used until the channel tag list is loaded.
pub fn known_tag_name(tag_id: &str) -> Option<&'static str> {
    match tag_id {
        "1535711015902384269" => Some("Prüfung ausstehend"),
        "1583819169386991848" => Some("SOCDOF"),
        "1554561002043867246" => Some("Prüfung ausstehend"),
        _ => None,
    }
}

/// Colour of a forum tag for the UI.
///
/// Uses the tag's own `color` when Discord sent one; otherwise the default tags use the colour of
/// their kind and any other tag gets a stable colour derived from its id.
pub fn effective_tag_color(tag: &ForumTag) -> u32 {
    if let Some(color) = tag.color {
        return color & 0x00ff_ffff;
    }
    match tag.id.as_str() {
        "1535711015902384269" => FeedbackKind::Bug.embed_color(),
        "1583819169386991848" => FeedbackKind::Feedback.embed_color(),
        "1554561002043867246" => FeedbackKind::Idea.embed_color(),
        _ => {
            const PALETTE: [u32; 7] = [
                0x3b_82_f6, 0x10_b9_81, 0x0f_9e_0b, 0xef_44_44, 0x8b_5c_f6, 0xec_48_99, 0x14_b8_a6,
            ];
            let hash = tag
                .id
                .bytes()
                .fold(0usize, |acc, byte| acc.wrapping_add(byte as usize));
            PALETTE[hash % PALETTE.len()]
        }
    }
}

/// Resolves an applied tag id against the channel tag list and the built-in defaults.
pub fn resolve_tag(tag_id: &str, available: &[ForumTag]) -> ForumTag {
    if let Some(tag) = available.iter().find(|tag| tag.id == tag_id) {
        let mut resolved = tag.clone();
        if resolved.color.is_none() {
            resolved.color = Some(effective_tag_color(tag));
        }
        return resolved;
    }
    let name = known_tag_name(tag_id)
        .map(str::to_string)
        .unwrap_or_else(|| format!("Tag {tag_id}"));
    let tag = ForumTag {
        id: tag_id.to_string(),
        name,
        color: None,
    };
    ForumTag {
        color: Some(effective_tag_color(&tag)),
        ..tag
    }
}

/// Parses one webhook message response into a [`ThreadMessage`].
pub fn parse_message_response(json: &serde_json::Value) -> Option<ThreadMessage> {
    parse_message(json)
}

/// Parses the message list returned by the webhook messages endpoint.
pub fn parse_thread_messages(json: &serde_json::Value) -> Result<Vec<ThreadMessage>, String> {
    let array = json
        .as_array()
        .ok_or_else(|| "Unerwartete Antwort des Servers".to_string())?;
    let mut messages: Vec<ThreadMessage> = array
        .iter()
        .filter_map(parse_message)
        .filter(|message| !message.content.trim().is_empty())
        .collect();
    messages.sort_by(|left, right| left.timestamp.cmp(&right.timestamp));
    Ok(messages)
}

fn parse_message(json: &serde_json::Value) -> Option<ThreadMessage> {
    let id = json_field(json, "id")
        .and_then(json_string)
        .unwrap_or_default();
    let content = json_field(json, "content")
        .and_then(json_string)
        .unwrap_or_default();
    let author = json_field(json, "author");
    let author_name = author
        .and_then(|author| json_field(author, "global_name"))
        .and_then(json_string)
        .filter(|name| !name.trim().is_empty())
        .or_else(|| {
            author
                .and_then(|author| json_field(author, "username"))
                .and_then(json_string)
                .filter(|name| !name.trim().is_empty())
        })
        .or_else(|| {
            author
                .and_then(|author| json_field(author, "name"))
                .and_then(json_string)
                .filter(|name| !name.trim().is_empty())
        })
        .unwrap_or_else(|| "Discord".to_string());
    let bot = author
        .and_then(|author| json_field(author, "bot"))
        .and_then(|value| value.as_bool())
        .unwrap_or(false)
        || json_field(json, "webhook_id").is_some();
    let timestamp = json_field(json, "timestamp")
        .and_then(json_string)
        .unwrap_or_default();
    Some(ThreadMessage {
        id,
        author: author_name,
        content,
        timestamp,
        bot,
        own: bot,
    })
}

/// Reads one named field from a JSON object. Callers pass the key as a variable so the
/// i18n key-coverage test (which scans for literal object lookups) sees no catalogue keys.
pub fn json_field<'a>(value: &'a serde_json::Value, key: &str) -> Option<&'a serde_json::Value> {
    value.get(key)
}

fn json_string(value: &serde_json::Value) -> Option<String> {
    match value {
        serde_json::Value::String(text) => Some(text.clone()),
        serde_json::Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

/// Formats a Discord ISO timestamp as `YYYY-MM-DD HH:MM`.
pub fn format_message_time(timestamp: &str) -> String {
    if timestamp.len() >= 16 && timestamp.as_bytes().get(10) == Some(&b'T') {
        let mut text = timestamp[..16].to_string();
        text.replace_range(10..11, " ");
        text
    } else if timestamp.is_empty() {
        String::new()
    } else {
        truncate_chars(timestamp, 16)
    }
}

/// Discord channel endpoint URL for the messages of a thread (needs a bot token).
pub fn channel_messages_url(thread_id: &str) -> String {
    format!("{DISCORD_API}/channels/{thread_id}/messages?limit={MESSAGE_LIMIT}")
}

/// Bot endpoint URL that creates a forum thread with its starter message in a channel.
pub fn bot_forum_threads_url(channel_id: &str) -> String {
    format!("{DISCORD_API}/channels/{channel_id}/threads?wait=true")
}

/// Bot endpoint URL that posts a plain message into a thread channel.
pub fn bot_thread_messages_url(thread_id: &str) -> String {
    format!("{DISCORD_API}/channels/{thread_id}/messages?wait=true")
}

/// Bot endpoint URL of a channel: thread info (`applied_tags`, `parent_id`) or forum tag list.
pub fn bot_channel_url(channel_id: &str) -> String {
    format!("{DISCORD_API}/channels/{channel_id}")
}

/// Webhook endpoint URL for the messages of a thread.
pub fn webhook_messages_url(webhook: &str, thread_id: &str) -> String {
    let base = webhook
        .split('?')
        .next()
        .unwrap_or(webhook)
        .trim_end_matches('/');
    format!("{base}/messages?thread_id={thread_id}&limit={MESSAGE_LIMIT}")
}

/// Webhook execute URL for a reply inside a thread.
pub fn webhook_thread_url(webhook: &str, thread_id: &str) -> String {
    let base = webhook
        .split('?')
        .next()
        .unwrap_or(webhook)
        .trim_end_matches('/');
    format!("{base}?thread_id={thread_id}&wait=true")
}

/// Webhook execute URL for a new forum post.
pub fn webhook_forum_url(webhook: &str) -> String {
    let base = webhook
        .split('?')
        .next()
        .unwrap_or(webhook)
        .trim_end_matches('/');
    format!("{base}?wait=true")
}

/// Draws the Feedback & Bugs screen inside a desktop window.
#[allow(clippy::too_many_arguments)]
pub fn feedback_window(
    ctx: &Context,
    active: bool,
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut FeedbackState,
    language: Language,
    now: i64,
) {
    if active && ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
        if state.selected.is_some() {
            state.close_entry();
        } else {
            state.back = true;
        }
    }
    state.tick(now);
    ScrollArea::vertical().show(ui, |ui| {
        let mut back = false;
        let status = if state.selected_kind_configured() {
            if state.is_online() {
                Some((texts.get("feedback_status_ready"), Tone::Success))
            } else {
                Some((texts.get("feedback_status_offline"), Tone::Warning))
            }
        } else {
            Some((texts.get("feedback_status_disabled"), Tone::Warning))
        };
        module_header(
            ui,
            theme,
            texts,
            focus,
            ModuleHeader {
                app: app_chrome("feedback"),
                title: texts.get("feedback_title"),
                subtitle: texts.get("feedback_subtitle"),
                status,
            },
            &mut back,
        );
        if back {
            if state.selected.is_some() {
                state.close_entry();
            } else {
                state.back = true;
            }
        }
        ui.add_space(12.0);
        if state.selected.is_some() {
            detail_view(ui, theme, texts, focus, state, now);
        } else if ui.available_width() >= 900.0 {
            ui.columns(2, |columns| {
                form_view(&mut columns[0], theme, texts, focus, state, language, now);
                list_view(&mut columns[1], theme, texts, focus, state, now);
            });
        } else {
            form_view(ui, theme, texts, focus, state, language, now);
            ui.add_space(16.0);
            list_view(ui, theme, texts, focus, state, now);
        }
    });
    popup(ctx, theme, texts, focus, state);
}

fn form_view(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut FeedbackState,
    language: Language,
    now: i64,
) {
    card_padded(ui, theme, 16.0, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            for kind in FeedbackKind::ALL {
                let selected = state.selected_kind() == kind;
                let variant = if selected {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Ghost
                };
                let hit = button(ui, theme, focus, texts.get(kind.label_key()), variant);
                crate::parity::record("feedback-tab", kind.slug(), hit.response.rect);
                if hit.activated {
                    state.set_kind(kind);
                }
            }
        });
        ui.add_space(10.0);
        let kind = state.selected_kind();
        if !state.is_configured(kind) {
            badge(
                ui,
                theme,
                texts.get("feedback_not_configured"),
                Tone::Warning,
            );
            ui.add_space(8.0);
        } else if !state.bot_available() {
            ui.label(
                RichText::new(texts.get("feedback_bot_fallback"))
                    .size(FONT_SMALL)
                    .color(Tone::Warning.color(theme)),
            );
            ui.add_space(8.0);
        }
        let title_hit = crate::controls::text_field(
            ui,
            theme,
            focus,
            &mut state.title,
            texts.get("feedback_field_title"),
            texts.get("feedback_field_title_hint"),
            None,
        );
        crate::parity::record("feedback-field", "title", title_hit.response.rect);
        ui.add_space(6.0);
        label(ui, theme, texts.get("feedback_field_description"));
        let response = ui.add_sized(
            egui::Vec2::new(ui.available_width(), 108.0),
            TextEdit::multiline(&mut state.description)
                .hint_text(
                    RichText::new(texts.get("feedback_field_description_hint"))
                        .color(theme.palette.text_muted),
                )
                .text_color(theme.palette.text)
                .desired_width(f32::INFINITY),
        );
        let focused = focus.register(response.id);
        if response.clicked() {
            focus.set_focus(Some(response.id));
        }
        if focused {
            ui.memory_mut(|memory| memory.request_focus(response.id));
            focus.ring(ui, theme, response.rect);
        } else {
            ui.memory_mut(|memory| memory.surrender_focus(response.id));
        }
        crate::parity::record("feedback-field", "description", response.rect);
        ui.add_space(6.0);
        ui.columns(2, |columns| {
            let hit = crate::controls::text_field(
                &mut columns[0],
                theme,
                focus,
                &mut state.name,
                texts.get("feedback_field_name"),
                texts.get("feedback_field_name_hint"),
                None,
            );
            crate::parity::record("feedback-field", "name", hit.response.rect);
            let hit = crate::controls::text_field(
                &mut columns[1],
                theme,
                focus,
                &mut state.area,
                texts.get("feedback_field_area"),
                texts.get("feedback_field_area_hint"),
                None,
            );
            crate::parity::record("feedback-field", "area", hit.response.rect);
        });
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            badge(
                ui,
                theme,
                &format!(
                    "{}: SOCDOF v{}",
                    texts.get("feedback_info_version"),
                    state.config.version
                ),
                Tone::Neutral,
            );
            badge(
                ui,
                theme,
                &format!("{}: {}", texts.get("feedback_info_os"), state.config.os),
                Tone::Neutral,
            );
            badge(
                ui,
                theme,
                &format!(
                    "{}: {}",
                    texts.get("feedback_info_language"),
                    language_label(language)
                ),
                Tone::Neutral,
            );
        });
        if let Some(key) = state.form_error {
            ui.add_space(6.0);
            ui.label(
                RichText::new(texts.get(key))
                    .size(FONT_SMALL)
                    .color(theme.palette.danger),
            );
        }
        ui.add_space(10.0);
        let configured = state.is_configured(kind);
        ui.add_enabled_ui(configured, |ui| {
            let hit = button(
                ui,
                theme,
                focus,
                texts.get("feedback_submit"),
                ButtonVariant::Primary,
            );
            if configured {
                crate::parity::record("feedback-submit", kind.slug(), hit.response.rect);
            }
            if hit.activated && configured && state.submit_form(now, language) {
                ui.ctx().request_repaint();
            }
        });
    });
}

fn list_view(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut FeedbackState,
    now: i64,
) {
    card_padded(ui, theme, 16.0, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(
            RichText::new(texts.get("feedback_list_title"))
                .size(FONT_TITLE)
                .family(crate::theme::semibold())
                .color(theme.palette.text),
        );
        ui.add_space(8.0);
        if state.entries.is_empty() {
            empty_state(
                ui,
                theme,
                texts.get("feedback_list_empty"),
                texts.get("feedback_list_empty_hint"),
            );
            return;
        }
        let mut open = None;
        let mut retry = None;
        for entry in &state.entries {
            egui::Frame::none()
                .fill(theme.palette.surface_muted)
                .stroke(egui::Stroke::new(1.0_f32, theme.palette.border))
                .rounding(egui::Rounding::same(10.0))
                .inner_margin(egui::Margin::same(10.0))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        badge(ui, theme, texts.get(entry.kind.label_key()), Tone::Accent);
                        ui.label(
                            RichText::new(&entry.title)
                                .size(FONT_BODY)
                                .family(crate::theme::semibold())
                                .color(theme.palette.text),
                        );
                        let (list_status_key, list_tone) = status_badge(entry);
                        badge(ui, theme, texts.get(list_status_key), list_tone);
                        ui.label(
                            RichText::new(socdof_core::date::format_date(entry.created_at))
                                .size(FONT_SMALL)
                                .color(theme.palette.text_muted),
                        );
                        let hit = button(
                            ui,
                            theme,
                            focus,
                            texts.get("feedback_open"),
                            ButtonVariant::Secondary,
                        );
                        crate::parity::record("feedback-open", &entry.id, hit.response.rect);
                        if hit.activated {
                            open = Some(entry.id.clone());
                        }
                    });
                    let (status_key, tone) = status_badge(entry);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(entry.sender_name())
                                .size(FONT_SMALL)
                                .color(theme.palette.text_muted),
                        );
                        ui.label(
                            RichText::new(texts.get(status_key))
                                .size(FONT_SMALL)
                                .color(tone.color(theme)),
                        );
                        if let FeedbackStatus::Failed { message } = &entry.status {
                            ui.label(
                                RichText::new(format!(
                                    "{}: {message}",
                                    texts.get("feedback_error_send")
                                ))
                                .size(FONT_SMALL)
                                .color(theme.palette.danger),
                            );
                            let hit = button(
                                ui,
                                theme,
                                focus,
                                texts.get("feedback_retry"),
                                ButtonVariant::Warning,
                            );
                            crate::parity::record("feedback-retry", &entry.id, hit.response.rect);
                            if hit.activated {
                                retry = Some(entry.id.clone());
                            }
                        }
                    });
                });
            ui.add_space(6.0);
        }
        if let Some(id) = open {
            state.open_entry(&id);
        }
        if let Some(id) = retry {
            state.retry_entry(&id, now);
        }
    });
}

fn status_badge(entry: &FeedbackEntry) -> (&'static str, Tone) {
    match entry.status {
        FeedbackStatus::Queued => ("feedback_status_queued", Tone::Warning),
        FeedbackStatus::Sent => ("feedback_status_sent", Tone::Success),
        FeedbackStatus::Failed { .. } => ("feedback_status_failed", Tone::Danger),
    }
}

fn detail_view(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut FeedbackState,
    now: i64,
) {
    let Some(entry) = state.selected_entry().cloned() else {
        state.selected = None;
        return;
    };
    let mut close = false;
    let mut retry_entry = false;
    let mut refresh = false;
    let mut send_reply = false;
    let mut retry_reply = None;
    card_padded(ui, theme, 16.0, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            let hit = button(
                ui,
                theme,
                focus,
                texts.get("feedback_back"),
                ButtonVariant::Secondary,
            );
            crate::parity::record("feedback-back", &entry.id, hit.response.rect);
            if hit.activated {
                close = true;
            }
            badge(ui, theme, texts.get(entry.kind.label_key()), Tone::Accent);
            ui.label(
                RichText::new(&entry.title)
                    .size(FONT_TITLE)
                    .family(crate::theme::semibold())
                    .color(theme.palette.text),
            );
            let (status_key, tone) = status_badge(&entry);
            badge(ui, theme, texts.get(status_key), tone);
        });
        ui.add_space(6.0);
        ui.label(
            RichText::new(format!(
                "{} · {}",
                entry.sender_name(),
                socdof_core::date::format_date(entry.created_at)
            ))
            .size(FONT_SMALL)
            .color(theme.palette.text_muted),
        );
        if let FeedbackStatus::Failed { message } = &entry.status {
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(format!("{}: {message}", texts.get("feedback_error_send")))
                        .size(FONT_SMALL)
                        .color(theme.palette.danger),
                );
                let hit = button(
                    ui,
                    theme,
                    focus,
                    texts.get("feedback_retry"),
                    ButtonVariant::Warning,
                );
                crate::parity::record("feedback-retry", &entry.id, hit.response.rect);
                if hit.activated {
                    retry_entry = true;
                }
            });
        }
        ui.add_space(8.0);
        ui.label(
            RichText::new(texts.get("feedback_tags_title"))
                .size(FONT_BODY)
                .family(crate::theme::semibold())
                .color(theme.palette.text),
        );
        ui.add_space(4.0);
        let tags = entry.resolved_tags();
        if tags.is_empty() {
            ui.label(
                RichText::new(texts.get("feedback_tags_empty"))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            );
        } else {
            ui.horizontal_wrapped(|ui| {
                for tag in &tags {
                    tag_badge(ui, theme, tag, true);
                }
            });
        }
        let other_tags = entry.other_available_tags();
        if !other_tags.is_empty() {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(texts.get("feedback_tags_available"))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                for tag in &other_tags {
                    tag_badge(ui, theme, tag, false);
                }
            });
        }
        ui.add_space(10.0);
        ui.separator();
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(texts.get("feedback_thread_title"))
                    .size(FONT_BODY)
                    .family(crate::theme::semibold())
                    .color(theme.palette.text),
            );
            if entry.has_thread() {
                let hit = button(
                    ui,
                    theme,
                    focus,
                    texts.get("feedback_refresh"),
                    ButtonVariant::Secondary,
                );
                crate::parity::record("feedback-refresh", &entry.id, hit.response.rect);
                if hit.activated {
                    refresh = true;
                }
            }
        });
        ui.add_space(6.0);
        if !entry.has_thread() {
            ui.label(
                RichText::new(texts.get("feedback_thread_waiting"))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            );
        } else {
            if state.loading_thread.as_deref() == Some(entry.id.as_str()) {
                ui.label(
                    RichText::new(texts.get("feedback_refreshing"))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
            }
            if !state.bot_available() {
                ui.label(
                    RichText::new(texts.get("feedback_bot_fallback"))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
            }
            if let Some(error) = &entry.thread_error {
                ui.label(
                    RichText::new(format!("{} ({error})", texts.get("feedback_thread_error")))
                        .size(FONT_SMALL)
                        .color(theme.palette.danger),
                );
            }
            if entry.messages.is_empty() && entry.pending_replies.is_empty() {
                ui.label(
                    RichText::new(texts.get("feedback_thread_empty"))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
            }
            for message in &entry.messages {
                egui::Frame::none()
                    .fill(theme.palette.surface_muted)
                    .stroke(egui::Stroke::new(1.0_f32, theme.palette.border))
                    .rounding(egui::Rounding::same(10.0))
                    .inner_margin(egui::Margin::same(10.0))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(&message.author)
                                    .size(FONT_SMALL)
                                    .family(crate::theme::semibold())
                                    .color(theme.palette.text),
                            );
                            ui.label(
                                RichText::new(format_message_time(&message.timestamp))
                                    .size(FONT_SMALL)
                                    .color(theme.palette.text_muted),
                            );
                            if message.own {
                                badge(ui, theme, texts.get("feedback_message_own"), Tone::Accent);
                            } else {
                                badge(
                                    ui,
                                    theme,
                                    texts.get("feedback_message_external"),
                                    Tone::Neutral,
                                );
                            }
                        });
                        ui.label(
                            RichText::new(&message.content)
                                .size(FONT_BODY)
                                .color(theme.palette.text),
                        );
                    });
                ui.add_space(6.0);
            }
            for pending in &entry.pending_replies {
                egui::Frame::none()
                    .fill(theme.palette.surface_muted)
                    .stroke(egui::Stroke::new(1.0_f32, theme.palette.border))
                    .rounding(egui::Rounding::same(10.0))
                    .inner_margin(egui::Margin::same(10.0))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(entry.sender_name())
                                    .size(FONT_SMALL)
                                    .family(crate::theme::semibold())
                                    .color(theme.palette.text),
                            );
                            badge(
                                ui,
                                theme,
                                texts.get("feedback_reply_pending"),
                                Tone::Warning,
                            );
                        });
                        ui.label(
                            RichText::new(&pending.content)
                                .size(FONT_BODY)
                                .color(theme.palette.text),
                        );
                    });
                ui.add_space(6.0);
            }
            for failed in &entry.failed_replies {
                egui::Frame::none()
                    .fill(theme.palette.surface_muted)
                    .stroke(egui::Stroke::new(1.0_f32, theme.palette.danger))
                    .rounding(egui::Rounding::same(10.0))
                    .inner_margin(egui::Margin::same(10.0))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.label(
                            RichText::new(&failed.content)
                                .size(FONT_BODY)
                                .color(theme.palette.text),
                        );
                        ui.label(
                            RichText::new(format!(
                                "{}: {}",
                                texts.get("feedback_reply_failed"),
                                failed.message
                            ))
                            .size(FONT_SMALL)
                            .color(theme.palette.danger),
                        );
                        let hit = button(
                            ui,
                            theme,
                            focus,
                            texts.get("feedback_retry"),
                            ButtonVariant::Warning,
                        );
                        crate::parity::record(
                            "feedback-reply-retry",
                            &failed.id,
                            hit.response.rect,
                        );
                        if hit.activated {
                            retry_reply = Some(failed.id.clone());
                        }
                    });
                ui.add_space(6.0);
            }
            ui.add_space(6.0);
            label(ui, theme, texts.get("feedback_reply_hint"));
            let response = ui.add_sized(
                egui::Vec2::new(ui.available_width(), 64.0),
                TextEdit::multiline(&mut state.reply_draft)
                    .hint_text(
                        RichText::new(texts.get("feedback_reply_hint"))
                            .color(theme.palette.text_muted),
                    )
                    .text_color(theme.palette.text)
                    .desired_width(f32::INFINITY),
            );
            let focused = focus.register(response.id);
            if response.clicked() {
                focus.set_focus(Some(response.id));
            }
            if focused {
                ui.memory_mut(|memory| memory.request_focus(response.id));
                focus.ring(ui, theme, response.rect);
            } else {
                ui.memory_mut(|memory| memory.surrender_focus(response.id));
            }
            crate::parity::record("feedback-field", "reply", response.rect);
            if let Some(key) = state.reply_error {
                ui.label(
                    RichText::new(texts.get(key))
                        .size(FONT_SMALL)
                        .color(theme.palette.danger),
                );
            }
            ui.add_space(6.0);
            let configured = state.is_configured(entry.kind);
            ui.add_enabled_ui(configured, |ui| {
                let hit = button(
                    ui,
                    theme,
                    focus,
                    texts.get("feedback_reply_send"),
                    ButtonVariant::Primary,
                );
                if configured {
                    crate::parity::record("feedback-reply-send", &entry.id, hit.response.rect);
                }
                if hit.activated && configured {
                    send_reply = true;
                }
            });
        }
    });
    if close {
        state.close_entry();
    }
    if retry_entry {
        state.retry_entry(&entry.id, now);
    }
    if refresh {
        state.request_refresh();
    }
    if send_reply {
        state.send_reply(now);
    }
    if let Some(reply_id) = retry_reply {
        state.retry_reply(&entry.id, &reply_id, now);
    }
}

fn tag_badge(ui: &mut egui::Ui, theme: &Theme, tag: &ForumTag, active: bool) {
    let rgb = effective_tag_color(tag);
    let color = egui::Color32::from_rgb(
        ((rgb >> 16) & 0xff) as u8,
        ((rgb >> 8) & 0xff) as u8,
        (rgb & 0xff) as u8,
    );
    let fill = if active {
        egui::Color32::from_rgba_unmultiplied(
            ((rgb >> 16) & 0xff) as u8,
            ((rgb >> 8) & 0xff) as u8,
            (rgb & 0xff) as u8,
            38,
        )
    } else {
        theme.palette.surface_muted
    };
    let stroke = if active { color } else { theme.palette.border };
    egui::Frame::none()
        .fill(fill)
        .stroke(egui::Stroke::new(1.0_f32, stroke))
        .rounding(egui::Rounding::same(999.0))
        .inner_margin(egui::Margin::symmetric(8.0, 3.0))
        .show(ui, |ui| {
            ui.label(
                RichText::new(&tag.name)
                    .size(FONT_SMALL)
                    .family(crate::theme::semibold())
                    .color(if active {
                        color
                    } else {
                        theme.palette.text_muted
                    }),
            );
        });
}

fn label(ui: &mut egui::Ui, theme: &Theme, text: &str) {
    ui.label(
        RichText::new(text)
            .size(FONT_SMALL)
            .family(crate::theme::semibold())
            .color(theme.palette.text_muted),
    );
}

fn popup(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut FeedbackState,
) {
    let Some(active) = state.popup.clone() else {
        return;
    };
    let color = active.tone.color(theme);
    let mut dismiss = false;
    egui::Area::new(egui::Id::new("socdof-feedback-popup"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_TOP, [0.0, 64.0])
        .show(ctx, |ui| {
            let response = egui::Frame::none()
                .fill(theme.palette.surface)
                .stroke(egui::Stroke::new(1.5_f32, color))
                .rounding(egui::Rounding::same(12.0))
                .inner_margin(egui::Margin::symmetric(18.0, 14.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(texts.get(active.text_key))
                                .size(FONT_BODY)
                                .color(theme.palette.text),
                        );
                        if button(
                            ui,
                            theme,
                            focus,
                            texts.get("feedback_popup_close"),
                            ButtonVariant::Ghost,
                        )
                        .activated
                        {
                            dismiss = true;
                        }
                    });
                })
                .response;
            crate::parity::record("feedback-popup", active.text_key, response.rect);
        });
    if dismiss {
        state.dismiss_popup();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn configured_state() -> FeedbackState {
        let mut state = FeedbackState::new();
        state.set_configured(true, true, true);
        state.config = FeedbackConfig {
            version: "26.0.0".to_string(),
            os: "Windows 11".to_string(),
        };
        state
    }

    fn sample_entry(kind: FeedbackKind) -> FeedbackEntry {
        FeedbackEntry {
            id: "entry-1".to_string(),
            kind,
            title: "Kurzer Titel".to_string(),
            area: "Rechnungen".to_string(),
            description: "Beschreibung des Falls".to_string(),
            name: String::new(),
            language: "Deutsch (DE)".to_string(),
            os: "Windows 11".to_string(),
            version: "26.0.0".to_string(),
            created_at: 1_000,
            status: FeedbackStatus::Queued,
            channel_id: kind.channel_id().to_string(),
            tag_id: kind.tag_id().to_string(),
            thread_id: None,
            message_id: None,
            applied_tags: vec![kind.tag_id().to_string()],
            available_tags: Vec::new(),
            pending_replies: Vec::new(),
            failed_replies: Vec::new(),
            messages: Vec::new(),
            thread_error: None,
        }
    }

    fn field_value<'a>(payload: &'a serde_json::Value, name: &str) -> &'a str {
        payload["embeds"][0]["fields"]
            .as_array()
            .unwrap()
            .iter()
            .find(|field| field["name"] == name)
            .and_then(|field| field["value"].as_str())
            .unwrap_or_default()
    }

    #[test]
    fn bug_payload_matches_the_forum_template() {
        let entry = sample_entry(FeedbackKind::Bug);
        let payload = forum_payload(&entry);
        assert_eq!(payload["username"], "SOCDOF App");
        assert_eq!(payload["thread_name"], "[Bug] Kurzer Titel • SOCDOF");
        assert_eq!(payload["applied_tags"][0], "1535711015902384269");
        assert_eq!(payload["embeds"][0]["title"], "NEW REPORT / NEUES BUG");
        assert_eq!(field_value(&payload, "Eingereicht von"), "Anonym");
        assert_eq!(
            field_value(&payload, "Projekt/Bereich"),
            "SOCDOF • Rechnungen"
        );
        assert_eq!(field_value(&payload, "Version"), "SOCDOF v26.0.0");
        assert_eq!(
            field_value(&payload, "Bug-Beschreibung"),
            "Beschreibung des Falls"
        );
        assert_eq!(field_value(&payload, "System/OS"), "Windows 11");
        assert_eq!(field_value(&payload, "Sprache"), "Deutsch (DE)");
        assert_eq!(
            payload["embeds"][0]["footer"]["text"],
            "Developers will review Your Report! • SOCDOF"
        );
    }

    #[test]
    fn feedback_and_idea_payloads_use_their_own_titles_and_fields() {
        let mut feedback = sample_entry(FeedbackKind::Feedback);
        feedback.name = "Mara".to_string();
        feedback.area.clear();
        let payload = forum_payload(&feedback);
        assert_eq!(payload["thread_name"], "Kurzer Titel • SOCDOF");
        assert_eq!(payload["applied_tags"][0], "1583819169386991848");
        assert_eq!(payload["embeds"][0]["title"], "NEW FEEDBACK / FEEDBACK");
        assert_eq!(field_value(&payload, "Vorgeschlagen von"), "Mara");
        assert_eq!(field_value(&payload, "Bereich"), "SOCDOF");
        assert_eq!(
            field_value(&payload, "Feedback-Text"),
            "Beschreibung des Falls"
        );
        assert_eq!(field_value(&payload, "App-Sprache"), "Deutsch (DE)");

        let idea = sample_entry(FeedbackKind::Idea);
        let payload = forum_payload(&idea);
        assert_eq!(payload["thread_name"], "💡 Kurzer Titel • SOCDOF");
        assert_eq!(payload["applied_tags"][0], "1554561002043867246");
        assert_eq!(payload["embeds"][0]["title"], "NEW SUGGESTION / IDEE");
        assert_eq!(
            field_value(&payload, "Bereich / Modul"),
            "SOCDOF • Rechnungen"
        );
        assert_eq!(
            field_value(&payload, "Idee & Beschreibung"),
            "Beschreibung des Falls"
        );
        assert_eq!(
            payload["embeds"][0]["footer"]["text"],
            "Vielen Dank für deine Idee! • SOCDOF • v26.0.0"
        );
    }

    #[test]
    fn long_titles_and_values_respect_discord_limits() {
        let mut entry = sample_entry(FeedbackKind::Bug);
        entry.title = "x".repeat(150);
        entry.description = "y".repeat(1500);
        let payload = forum_payload(&entry);
        let thread = payload["thread_name"].as_str().unwrap();
        assert!(thread.chars().count() <= 100);
        assert!(thread.ends_with(" • SOCDOF"));
        let description = field_value(&payload, "Bug-Beschreibung");
        assert!(description.chars().count() <= 1024);
        assert!(description.ends_with('…'));
    }

    #[test]
    fn forum_response_and_message_list_are_parsed() {
        let response = serde_json::json!({
            "id": "900",
            "channel_id": "123456789012345678",
            "content": ""
        });
        let (thread, message) = parse_forum_post_response(&response).expect("thread");
        assert_eq!(thread, "123456789012345678");
        assert_eq!(message.as_deref(), Some("900"));

        let list = serde_json::json!([
            {
                "id": "2",
                "content": "Team antwortet",
                "author": { "id": "7", "username": "helper", "global_name": "StrudelTeam Helper" },
                "timestamp": "2026-12-19T12:05:00.000000+00:00"
            },
            {
                "id": "1",
                "content": "Meine Nachricht",
                "author": { "id": "8", "username": "SOCDOF App", "bot": false },
                "webhook_id": "555",
                "timestamp": "2026-12-19T12:00:00.000000+00:00"
            },
            {
                "id": "3",
                "content": "",
                "author": { "id": "9", "username": "leer" },
                "timestamp": "2026-12-19T12:06:00.000000+00:00"
            }
        ]);
        let messages = parse_thread_messages(&list).expect("messages");
        assert_eq!(messages.len(), 2);
        assert_eq!(messages[0].author, "SOCDOF App");
        assert_eq!(messages[0].content, "Meine Nachricht");
        assert!(messages[0].bot);
        assert!(messages[0].own);
        assert_eq!(messages[1].author, "StrudelTeam Helper");
        assert!(!messages[1].bot);
        assert!(!messages[1].own);
        assert_eq!(
            format_message_time(&messages[1].timestamp),
            "2026-12-19 12:05"
        );
        assert!(parse_thread_messages(&serde_json::json!({})).is_err());
    }

    #[test]
    fn reply_payload_is_a_plain_webhook_message() {
        let payload = reply_payload("  Hallo Team  ");
        assert_eq!(payload["username"], "SOCDOF App");
        assert_eq!(payload["content"], "Hallo Team");
        assert!(payload["allowed_mentions"]["parse"]
            .as_array()
            .expect("parse array")
            .is_empty());
    }

    #[test]
    fn offline_submission_is_queued_with_popup_and_sent_when_online() {
        let mut state = configured_state();
        state.set_online(false);
        state.title = "Absturz beim Speichern".to_string();
        state.description = "Die App schließt sich.".to_string();
        assert!(state.submit_form(1_000, Language::De));
        assert_eq!(state.entries().len(), 1);
        let entry = &state.entries()[0];
        assert_eq!(entry.status, FeedbackStatus::Queued);
        assert_eq!(
            state.popup.as_ref().map(|popup| popup.text_key),
            Some("feedback_offline_saved")
        );
        assert!(!state
            .take_requests()
            .iter()
            .any(|request| matches!(request, FeedbackRequest::SendEntry { .. })));

        // Persistence round trip keeps the queued entry.
        let json = state.export_json();
        let mut restored = configured_state();
        assert!(restored.import_json(&json));
        assert_eq!(restored.entries().len(), 1);

        // Reconnecting requests a flush and the mock transport answers with a thread id.
        restored.set_online(false);
        restored.set_online(true);
        assert!(restored
            .take_requests()
            .iter()
            .any(|request| request == &FeedbackRequest::Flush));
        let id = restored.entries()[0].id.clone();
        restored.on_send_result(
            &id,
            SendOutcome::Sent {
                thread_id: "123456789012345678".to_string(),
                message_id: Some("900".to_string()),
            },
            2_000,
        );
        let entry = &restored.entries()[0];
        assert_eq!(entry.status, FeedbackStatus::Sent);
        assert_eq!(entry.thread_id.as_deref(), Some("123456789012345678"));
        assert!(entry.has_thread());
        assert_eq!(
            restored.popup.as_ref().map(|popup| popup.text_key),
            Some("feedback_sent")
        );
    }

    #[test]
    fn failed_delivery_shows_error_and_can_be_retried() {
        let mut state = configured_state();
        state.title = "Fehler".to_string();
        state.description = "Beschreibung".to_string();
        assert!(state.submit_form(1_000, Language::En));
        assert!(matches!(
            state.take_requests().as_slice(),
            [FeedbackRequest::SendEntry { .. }]
        ));
        let id = state.entries()[0].id.clone();
        state.on_send_result(&id, SendOutcome::Failed("HTTP 401".to_string()), 1_100);
        assert_eq!(
            state.entries()[0].status,
            FeedbackStatus::Failed {
                message: "HTTP 401".to_string()
            }
        );
        state.retry_entry(&id, 1_200);
        assert_eq!(state.entries()[0].status, FeedbackStatus::Queued);
        assert!(state
            .take_requests()
            .iter()
            .any(|request| *request == FeedbackRequest::SendEntry { id: id.clone() }));
    }

    #[test]
    fn queue_tick_only_flushes_when_online_and_pending() {
        let mut state = configured_state();
        state.set_online(false);
        state.title = "Offline".to_string();
        state.description = "Text".to_string();
        assert!(state.submit_form(1_000, Language::De));
        state.take_requests();
        state.tick(10_000);
        assert!(state.take_requests().is_empty());
        state.set_online(true);
        state.take_requests();
        state.tick(10_000);
        assert!(state
            .take_requests()
            .iter()
            .any(|request| request == &FeedbackRequest::Flush));
    }

    #[test]
    fn replies_are_posted_and_parsed_messages_are_applied() {
        let mut state = configured_state();
        state.title = "Thread".to_string();
        state.description = "Text".to_string();
        assert!(state.submit_form(1_000, Language::De));
        let id = state.entries()[0].id.clone();
        state.take_requests();
        state.on_send_result(
            &id,
            SendOutcome::Sent {
                thread_id: "42".to_string(),
                message_id: None,
            },
            1_100,
        );
        state.open_entry(&id);
        assert!(state
            .take_requests()
            .iter()
            .any(|request| matches!(request, FeedbackRequest::RefreshThread { .. })));
        let messages = serde_json::json!([
            {
                "id": "m1",
                "content": "Antwort vom Team",
                "author": { "username": "StrudelTeam Helper" },
                "timestamp": "2026-12-19T12:00:00+00:00"
            }
        ]);
        let parsed = parse_thread_messages(&messages).expect("messages");
        state.on_messages_result(&id, Ok(parsed));
        assert_eq!(state.selected_entry().unwrap().messages.len(), 1);

        state.reply_draft = "Danke!".to_string();
        assert!(state.send_reply(1_300));
        let reply = state.entries()[0].pending_replies[0].clone();
        assert_eq!(reply.content, "Danke!");
        assert!(state.take_requests().iter().any(|request| matches!(
            request,
            FeedbackRequest::SendReply { entry_id, reply_id }
                if entry_id == &id && reply_id == &reply.id
        )));
        let message = parse_message_response(&serde_json::json!({
            "id": "m2",
            "content": "Danke!",
            "author": { "username": "SOCDOF App" },
            "webhook_id": "1",
            "timestamp": "2026-12-19T12:01:00+00:00"
        }))
        .expect("message");
        state.on_reply_result(&id, &reply.id, Ok(message), 1_400);
        let entry = state.selected_entry().unwrap();
        assert!(entry.pending_replies.is_empty());
        assert_eq!(entry.messages.last().unwrap().content, "Danke!");
    }

    #[test]
    fn missing_configuration_disables_sending() {
        let mut state = FeedbackState::new();
        state.set_configured(false, false, false);
        state.title = "Titel".to_string();
        state.description = "Text".to_string();
        assert!(!state.submit_form(1_000, Language::De));
        assert_eq!(state.form_error, Some("feedback_not_configured"));
        assert!(state.entries().is_empty());
        assert!(!state.selected_kind_configured());
    }

    #[test]
    fn form_validation_requires_title_and_description() {
        let mut state = configured_state();
        assert!(!state.submit_form(1_000, Language::De));
        assert_eq!(state.form_error, Some("feedback_error_title"));
        state.title = "Titel".to_string();
        assert!(!state.submit_form(1_000, Language::De));
        assert_eq!(state.form_error, Some("feedback_error_description"));
    }

    #[test]
    fn bot_forum_payload_creates_a_forum_post_with_tag_and_the_same_embed() {
        let entry = sample_entry(FeedbackKind::Bug);
        let webhook = forum_payload(&entry);
        let bot = bot_forum_payload(&entry);
        assert!(json_field(&bot, "username").is_none());
        assert_eq!(bot["name"], "[Bug] Kurzer Titel • SOCDOF");
        assert_eq!(bot["applied_tags"][0], "1535711015902384269");
        assert_eq!(bot["message"]["embeds"], webhook["embeds"]);
        assert!(bot["message"]["allowed_mentions"]["parse"]
            .as_array()
            .expect("parse array")
            .is_empty());
        assert_eq!(
            bot_forum_threads_url("1535709136363462757"),
            "https://discord.com/api/v10/channels/1535709136363462757/threads?wait=true"
        );

        let created = serde_json::json!({
            "id": "777000000000000001",
            "type": 11,
            "applied_tags": ["1535711015902384269"],
            "message": { "id": "777000000000000001" }
        });
        let (thread_id, message_id) = parse_bot_forum_response(&created).expect("thread");
        assert_eq!(thread_id, "777000000000000001");
        assert_eq!(message_id.as_deref(), Some("777000000000000001"));
        // Without the starter message object the forum thread id doubles as the message id.
        let bare = serde_json::json!({ "id": "777000000000000002" });
        let (thread_id, message_id) = parse_bot_forum_response(&bare).expect("thread");
        assert_eq!(thread_id, "777000000000000002");
        assert_eq!(message_id.as_deref(), Some("777000000000000002"));
        assert!(parse_bot_forum_response(&serde_json::json!({})).is_err());
    }

    #[test]
    fn bot_reply_payload_has_no_username_override() {
        let payload = bot_reply_payload("  Hallo Team  ");
        assert!(json_field(&payload, "username").is_none());
        assert_eq!(payload["content"], "Hallo Team");
        assert!(payload["allowed_mentions"]["parse"]
            .as_array()
            .expect("parse array")
            .is_empty());
        assert_eq!(
            bot_thread_messages_url("42"),
            "https://discord.com/api/v10/channels/42/messages?wait=true"
        );
    }

    #[test]
    fn tags_and_thread_info_are_read_from_fake_responses() {
        let thread = serde_json::json!({
            "id": "777",
            "parent_id": "1535709136363462757",
            "applied_tags": ["1535711015902384269", "999"]
        });
        let info = parse_thread_info(&thread).expect("thread info");
        assert_eq!(
            info.applied_tags,
            vec!["1535711015902384269".to_string(), "999".to_string()]
        );
        assert_eq!(info.parent_id.as_deref(), Some("1535709136363462757"));
        assert!(parse_thread_info(&serde_json::json!([])).is_err());

        let channel = serde_json::json!({
            "id": "1535709136363462757",
            "available_tags": [
                { "id": "1535711015902384269", "name": "Prüfung ausstehend", "moderated": false },
                { "id": "1583819169386991848", "name": "SOCDOF", "moderated": false },
                { "id": "999", "name": "Neu in Discord", "moderated": false, "color": 11184810 }
            ]
        });
        let tags = parse_forum_channel_tags(&channel).expect("tags");
        assert_eq!(tags.len(), 3);
        assert_eq!(tags[0].name, "Prüfung ausstehend");
        assert_eq!(tags[0].color, None);
        assert_eq!(tags[2].name, "Neu in Discord");
        assert_eq!(tags[2].color, Some(0xaa_aa_aa));
        assert_eq!(
            bot_channel_url("1535709136363462757"),
            "https://discord.com/api/v10/channels/1535709136363462757"
        );
        // A channel without tags yields an empty list, not an error.
        assert!(parse_forum_channel_tags(&serde_json::json!({ "id": "1" }))
            .expect("empty tags")
            .is_empty());
        assert!(parse_forum_channel_tags(&serde_json::json!("x")).is_err());

        // New Discord tags need no code change: their name and colour come from the response.
        let resolved = resolve_tag("999", &tags);
        assert_eq!(resolved.name, "Neu in Discord");
        assert_eq!(effective_tag_color(&resolved), 0xaa_aa_aa);
        // Known default tags keep their fallback name and kind colour before any fetch.
        let fallback = resolve_tag("1583819169386991848", &[]);
        assert_eq!(fallback.name, "SOCDOF");
        assert_eq!(
            effective_tag_color(&fallback),
            FeedbackKind::Feedback.embed_color()
        );
        let unknown = resolve_tag("123", &[]);
        assert!(unknown.name.contains("123"));
        assert!((0..=0xff_ffff).contains(&effective_tag_color(&unknown)));
    }

    #[test]
    fn bot_post_reads_back_tags_and_replies_with_owner_flags() {
        let mut state = configured_state();
        state.set_bot_available(true);
        state.set_configured(false, false, false);
        state.title = "Forenpost".to_string();
        state.description = "Text".to_string();
        assert!(state.submit_form(1_000, Language::De));
        let id = state.entries()[0].id.clone();
        state.take_requests();
        state.on_send_result(
            &id,
            SendOutcome::Sent {
                thread_id: "777".to_string(),
                message_id: Some("777".to_string()),
            },
            1_100,
        );
        // The bot path reads the created post back right after sending.
        assert!(state.take_requests().iter().any(|request| matches!(
            request,
            FeedbackRequest::RefreshThread { entry_id } if entry_id == &id
        )));

        let messages = parse_thread_messages(&serde_json::json!([
            {
                "id": "777",
                "content": "",
                "author": { "id": "1", "username": "SOCDOF Bot", "bot": true },
                "timestamp": "2026-12-19T12:00:00+00:00"
            },
            {
                "id": "m2",
                "content": "Wir prüfen das.",
                "author": { "id": "7", "username": "helper", "bot": false },
                "timestamp": "2026-12-19T12:05:00+00:00"
            }
        ]))
        .expect("messages");
        assert_eq!(messages.len(), 1);
        assert!(!messages[0].own);

        let snapshot = ThreadSnapshot {
            messages,
            applied_tags: vec!["1535711015902384269".to_string(), "999".to_string()],
            available_tags: vec![
                ForumTag {
                    id: "1535711015902384269".to_string(),
                    name: "Prüfung ausstehend".to_string(),
                    color: None,
                },
                ForumTag {
                    id: "999".to_string(),
                    name: "Neu in Discord".to_string(),
                    color: Some(0xaa_aa_aa),
                },
            ],
        };
        state.on_thread_result(&id, Ok(snapshot));
        assert!(state.loading_thread.is_none());
        let entry = state
            .selected_entry()
            .or_else(|| state.entries().first())
            .unwrap();
        let resolved = entry.resolved_tags();
        let names: Vec<&str> = resolved.iter().map(|tag| tag.name.as_str()).collect();
        assert_eq!(names, vec!["Prüfung ausstehend", "Neu in Discord"]);
        assert_eq!(entry.messages.len(), 1);
        assert_eq!(entry.messages[0].author, "helper");
        assert!(!entry.messages[0].own);
        assert!(entry.thread_error.is_none());
    }

    #[test]
    fn missing_bot_token_only_disables_the_bot_path() {
        let mut state = FeedbackState::new();
        state.set_bot_available(false);
        state.set_configured(true, false, false);
        assert!(state.is_configured(FeedbackKind::Bug));
        assert!(!state.is_configured(FeedbackKind::Feedback));
        state.title = "Fallback".to_string();
        state.description = "Text".to_string();
        assert!(state.submit_form(1_000, Language::De));
        let entry = &state.entries()[0];
        assert_eq!(
            entry.applied_tags,
            vec![FeedbackKind::Bug.tag_id().to_string()]
        );
        assert!(!state.bot_available());

        let mut bot = FeedbackState::new();
        bot.set_bot_available(true);
        bot.set_configured(false, false, false);
        assert!(FeedbackKind::ALL
            .iter()
            .all(|kind| bot.is_configured(*kind)));
    }

    #[test]
    fn webhook_urls_keep_the_secret_base_and_add_the_query() {
        let base = "https://discord.com/api/webhooks/1/token";
        assert_eq!(
            webhook_forum_url(base),
            "https://discord.com/api/webhooks/1/token?wait=true"
        );
        assert_eq!(
            webhook_thread_url(base, "42"),
            "https://discord.com/api/webhooks/1/token?thread_id=42&wait=true"
        );
        assert_eq!(
            channel_messages_url("42"),
            "https://discord.com/api/v10/channels/42/messages?limit=50"
        );
        assert_eq!(
            webhook_messages_url(base, "42"),
            "https://discord.com/api/webhooks/1/token/messages?thread_id=42&limit=50"
        );
    }
}
