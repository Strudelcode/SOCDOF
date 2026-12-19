//! Browser host of the Feedback & Bugs screen.
//!
//! The host reads the webhook URLs from build-time environment variables (`option_env!`), keeps the
//! submitted cases in `localStorage`, posts to the Discord webhooks with `fetch` and hands all
//! results back to [`FeedbackState`]. Webhook URLs are secrets: they never appear in the UI, in
//! stored entries, in error messages or in logs. Errors only name the HTTP status or a generic
//! reason.
//!
//! The UI never awaits a request: [`FeedbackHost::tick`] drains the requests of the state, starts
//! the asynchronous fetches, applies the finished results on a later frame and saves the entries
//! when they changed. Every completion asks egui for a repaint, so a background answer is painted
//! without further user input.

use std::cell::RefCell;
use std::rc::Rc;

use eframe::egui::Context;
use socdof_ui::feedback::{
    channel_messages_url, forum_payload, parse_forum_post_response, parse_message_response,
    parse_thread_messages, reply_payload, webhook_messages_url, FeedbackConfig, FeedbackEntry,
    FeedbackKind, FeedbackRequest, FeedbackState, FeedbackStatus, SendOutcome, ThreadMessage,
    WEBHOOK_USERNAME,
};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{Headers, Request, RequestInit, RequestMode, Response};

/// Key of the stored entries in `localStorage`.
const STORAGE_KEY: &str = "socdof-feedback-v1";

/// Webhook URL of one kind from the build-time environment.
///
/// Only a Discord webhook URL is accepted; any other value counts as not configured.
pub fn webhook_url(kind: FeedbackKind) -> Option<&'static str> {
    let raw = match kind {
        FeedbackKind::Bug => option_env!("SOCDOF_DISCORD_WEBHOOK_BUG"),
        FeedbackKind::Feedback => option_env!("SOCDOF_DISCORD_WEBHOOK_FEEDBACK"),
        FeedbackKind::Idea => option_env!("SOCDOF_DISCORD_WEBHOOK_IDEE"),
    }?;
    let trimmed = raw.trim();
    if trimmed.starts_with("https://discord.com/api/webhooks/")
        && !trimmed.contains(char::is_whitespace)
    {
        Some(trimmed)
    } else {
        None
    }
}

/// Optional Discord bot token from the build-time environment.
///
/// Thread messages of a forum post can only be listed with a bot token; the webhook API has no
/// list endpoint. Without a token the webhook endpoint is tried, and a missing route counts as an
/// empty thread (the locally stored answers stay visible).
pub fn bot_token() -> Option<&'static str> {
    let raw = option_env!("SOCDOF_DISCORD_BOT_TOKEN")?;
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.contains(char::is_whitespace) {
        None
    } else {
        Some(trimmed)
    }
}

/// Browser platform label shown in the "System/OS" field.
pub fn browser_os() -> String {
    let user_agent = web_sys::window()
        .and_then(|window| window.navigator().user_agent().ok())
        .unwrap_or_default()
        .to_lowercase();
    if user_agent.contains("windows") {
        "Windows".to_string()
    } else if user_agent.contains("android") {
        "Android".to_string()
    } else if user_agent.contains("iphone") || user_agent.contains("ipad") {
        "iOS".to_string()
    } else if user_agent.contains("mac os") || user_agent.contains("macintosh") {
        "macOS".to_string()
    } else if user_agent.contains("linux") {
        "Linux".to_string()
    } else {
        "Web browser".to_string()
    }
}

/// Browser connection state.
fn browser_online() -> bool {
    web_sys::window()
        .map(|window| window.navigator().on_line())
        .unwrap_or(true)
}

/// Local storage handle, if the browser allows it.
fn local_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

/// Loads the stored entries into the state.
pub fn load(state: &mut FeedbackState) {
    let Some(storage) = local_storage() else {
        return;
    };
    let Ok(Some(raw)) = storage.get_item(STORAGE_KEY) else {
        return;
    };
    state.import_json(&raw);
}

/// Writes the entries of the state into `localStorage`.
fn save(state: &FeedbackState) {
    let Some(storage) = local_storage() else {
        return;
    };
    let _ = storage.set_item(STORAGE_KEY, &state.export_json());
}

/// Result event of an asynchronous operation.
enum HostEvent {
    SendResult {
        entry_id: String,
        outcome: SendOutcome,
    },
    ReplyResult {
        entry_id: String,
        reply_id: String,
        outcome: Result<ThreadMessage, SendOutcome>,
    },
    Messages {
        entry_id: String,
        outcome: Result<Vec<ThreadMessage>, String>,
    },
}

/// Webhook host of one browser session.
#[derive(Default)]
pub struct FeedbackHost {
    events: Rc<RefCell<Vec<HostEvent>>>,
    in_flight: Rc<RefCell<Vec<String>>>,
}

impl FeedbackHost {
    /// New host with no requests in flight.
    pub fn new() -> Self {
        Self::default()
    }

    /// Drains requests, polls finished fetches and saves changed entries.
    pub fn tick(&mut self, ctx: &Context, state: &mut FeedbackState, config: &FeedbackConfig) {
        let now = socdof_core::now_millis();
        state.config = config.clone();
        let online = browser_online();
        state.set_online(online);

        // 1. Apply finished operations first so their follow-up requests start in the same frame.
        let events: Vec<HostEvent> = self.events.borrow_mut().drain(..).collect();
        for event in events {
            match event {
                HostEvent::SendResult { entry_id, outcome } => {
                    self.in_flight
                        .borrow_mut()
                        .retain(|key| key != &format!("entry:{entry_id}"));
                    state.on_send_result(&entry_id, outcome, now);
                }
                HostEvent::ReplyResult {
                    entry_id,
                    reply_id,
                    outcome,
                } => {
                    self.in_flight
                        .borrow_mut()
                        .retain(|key| key != &format!("reply:{entry_id}:{reply_id}"));
                    state.on_reply_result(&entry_id, &reply_id, outcome, now);
                }
                HostEvent::Messages { entry_id, outcome } => {
                    self.in_flight
                        .borrow_mut()
                        .retain(|key| key != &format!("thread:{entry_id}"));
                    state.on_messages_result(&entry_id, outcome);
                }
            }
        }

        // 2. Start the requested work. Offline work stays queued in the state.
        let requests = state.take_requests();
        for request in requests {
            match request {
                FeedbackRequest::Flush => {
                    if online {
                        self.flush(ctx, state);
                    }
                }
                FeedbackRequest::SendEntry { id } => {
                    if online {
                        self.start_send_entry(ctx, state, &id);
                    }
                }
                FeedbackRequest::SendReply { entry_id, reply_id } => {
                    if online {
                        self.start_send_reply(ctx, state, &entry_id, &reply_id);
                    }
                }
                FeedbackRequest::RefreshThread { entry_id } => {
                    if online {
                        self.start_refresh(ctx, state, &entry_id);
                    }
                }
            }
        }

        // 3. Persist changes.
        if state.take_dirty() {
            save(state);
        }
        // A popup or a running request needs a frame to update its expiry/result.
        if state.popup.is_some() || !self.in_flight.borrow().is_empty() {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }
    }

    /// Starts sending every queued submission and pending reply.
    fn flush(&mut self, ctx: &Context, state: &FeedbackState) {
        let entries: Vec<FeedbackEntry> = state.entries().to_vec();
        for entry in entries {
            match entry.status {
                FeedbackStatus::Queued => self.start_send_entry(ctx, state, &entry.id),
                FeedbackStatus::Sent => {
                    for reply in &entry.pending_replies {
                        self.start_send_reply(ctx, state, &entry.id, &reply.id);
                    }
                }
                FeedbackStatus::Failed { .. } => {}
            }
        }
    }

    fn start_send_entry(&mut self, ctx: &Context, state: &FeedbackState, id: &str) {
        let Some(entry) = state.entries().iter().find(|entry| entry.id == id).cloned() else {
            return;
        };
        let Some(webhook) = webhook_url(entry.kind) else {
            return;
        };
        let key = format!("entry:{id}");
        if !self.claim(&key) {
            return;
        }
        let url = socdof_ui::feedback::webhook_forum_url(webhook);
        let body = forum_payload(&entry).to_string();
        let events = Rc::clone(&self.events);
        let repaint = ctx.clone();
        let entry_id = entry.id.clone();
        spawn_local(async move {
            let outcome = match post_json(&url, &body).await {
                Ok(json) => match parse_forum_post_response(&json) {
                    Ok((thread_id, message_id)) => SendOutcome::Sent {
                        thread_id,
                        message_id,
                    },
                    Err(message) => SendOutcome::Failed(message),
                },
                Err(outcome) => outcome,
            };
            events
                .borrow_mut()
                .push(HostEvent::SendResult { entry_id, outcome });
            repaint.request_repaint();
        });
    }

    fn start_send_reply(
        &mut self,
        ctx: &Context,
        state: &FeedbackState,
        entry_id: &str,
        reply_id: &str,
    ) {
        let Some(entry) = state.entries().iter().find(|entry| entry.id == entry_id) else {
            return;
        };
        let Some(thread_id) = entry.thread_id.clone() else {
            return;
        };
        let Some(webhook) = webhook_url(entry.kind) else {
            return;
        };
        let Some(reply) = state.pending_reply(entry_id, reply_id) else {
            return;
        };
        let key = format!("reply:{entry_id}:{reply_id}");
        if !self.claim(&key) {
            return;
        }
        let url = socdof_ui::feedback::webhook_thread_url(webhook, &thread_id);
        let body = reply_payload(&reply.content).to_string();
        let events = Rc::clone(&self.events);
        let repaint = ctx.clone();
        let entry_id = entry_id.to_string();
        let reply_id = reply_id.to_string();
        let content = reply.content.clone();
        spawn_local(async move {
            let outcome = match post_json(&url, &body).await {
                Ok(json) => {
                    let message = parse_message_response(&json).unwrap_or(ThreadMessage {
                        id: json
                            .get("id")
                            .and_then(|value| value.as_str())
                            .unwrap_or_default()
                            .to_string(),
                        author: WEBHOOK_USERNAME.to_string(),
                        content,
                        timestamp: json
                            .get("timestamp")
                            .and_then(|value| value.as_str())
                            .unwrap_or_default()
                            .to_string(),
                        bot: true,
                    });
                    Ok(message)
                }
                Err(SendOutcome::Offline) => Err(SendOutcome::Offline),
                Err(SendOutcome::Failed(message)) => Err(SendOutcome::Failed(message)),
                Err(SendOutcome::Sent { .. }) => Err(SendOutcome::Failed("Antwort".to_string())),
            };
            events.borrow_mut().push(HostEvent::ReplyResult {
                entry_id,
                reply_id,
                outcome,
            });
            repaint.request_repaint();
        });
    }

    fn start_refresh(&mut self, ctx: &Context, state: &FeedbackState, entry_id: &str) {
        let Some(entry) = state.entries().iter().find(|entry| entry.id == entry_id) else {
            return;
        };
        let Some(thread_id) = entry.thread_id.clone() else {
            return;
        };
        let Some(webhook) = webhook_url(entry.kind) else {
            return;
        };
        let key = format!("thread:{entry_id}");
        if !self.claim(&key) {
            return;
        }
        let token = bot_token();
        let url = match token {
            Some(_) => channel_messages_url(&thread_id),
            None => webhook_messages_url(webhook, &thread_id),
        };
        let events = Rc::clone(&self.events);
        let repaint = ctx.clone();
        let entry_id = entry_id.to_string();
        spawn_local(async move {
            let outcome = match get_json(&url, token).await {
                Ok(json) => parse_thread_messages(&json),
                Err(SendOutcome::Failed(message)) if message == "HTTP 404" && token.is_none() => {
                    Ok(Vec::new())
                }
                Err(SendOutcome::Offline) => Err("Offline".to_string()),
                Err(SendOutcome::Failed(message)) => Err(message),
                Err(SendOutcome::Sent { .. }) => Err("Antwort".to_string()),
            };
            events
                .borrow_mut()
                .push(HostEvent::Messages { entry_id, outcome });
            repaint.request_repaint();
        });
    }

    /// Reserves an in-flight key; returns `false` when the same work is already running.
    fn claim(&self, key: &str) -> bool {
        let mut in_flight = self.in_flight.borrow_mut();
        if in_flight.iter().any(|item| item == key) {
            false
        } else {
            in_flight.push(key.to_string());
            true
        }
    }
}

/// Builds a JSON request init with the given method, optional body and optional bearer token.
fn request_init(
    method: &str,
    body: Option<&str>,
    auth: Option<&str>,
) -> Result<RequestInit, SendOutcome> {
    let options = RequestInit::new();
    options.set_method(method);
    options.set_mode(RequestMode::Cors);
    if body.is_some() || auth.is_some() {
        let headers = Headers::new().map_err(|_| SendOutcome::Offline)?;
        if let Some(body) = body {
            options.set_body(&JsValue::from_str(body));
            headers
                .set("Content-Type", "application/json")
                .map_err(|_| SendOutcome::Offline)?;
        }
        if let Some(token) = auth {
            headers
                .set("Authorization", &format!("Bot {token}"))
                .map_err(|_| SendOutcome::Offline)?;
        }
        options.set_headers(&headers);
    }
    Ok(options)
}

/// Sends one HTTP request and returns the parsed JSON answer when the status is 2xx.
async fn send_json(
    method: &str,
    url: &str,
    body: Option<&str>,
    auth: Option<&str>,
) -> Result<serde_json::Value, SendOutcome> {
    let options = request_init(method, body, auth)?;
    let request =
        Request::new_with_str_and_init(url, &options).map_err(|_| SendOutcome::Offline)?;
    let window = web_sys::window().ok_or(SendOutcome::Offline)?;
    let response_value = JsFuture::from(window.fetch_with_request(&request))
        .await
        .map_err(|_| SendOutcome::Offline)?;
    let response: Response = response_value
        .dyn_into()
        .map_err(|_| SendOutcome::Offline)?;
    let status = response.status();
    if !(200..300).contains(&status) {
        return Err(SendOutcome::Failed(format!("HTTP {status}")));
    }
    let text = JsFuture::from(response.text().map_err(|_| SendOutcome::Offline)?)
        .await
        .map_err(|_| SendOutcome::Offline)?;
    let text = text.as_string().unwrap_or_default();
    if text.trim().is_empty() {
        return Ok(serde_json::Value::Null);
    }
    serde_json::from_str(&text).map_err(|_| SendOutcome::Failed("Ungültige Antwort".to_string()))
}

async fn post_json(url: &str, body: &str) -> Result<serde_json::Value, SendOutcome> {
    send_json("POST", url, Some(body), None).await
}

async fn get_json(url: &str, token: Option<&str>) -> Result<serde_json::Value, SendOutcome> {
    send_json("GET", url, None, token).await
}
