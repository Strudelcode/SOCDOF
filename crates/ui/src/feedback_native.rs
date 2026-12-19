//! Native host of the Feedback & Bugs screen.
//!
//! The desktop keeps the entries in `feedback.json` inside the SOCDOF data folder, talks to Discord
//! through the system `curl` in a worker thread and reports the results back to [`FeedbackState`].
//!
//! With `SOCDOF_DISCORD_BOT_TOKEN` in the runtime environment the host uses the Discord bot API:
//! it creates the forum post with its tag, posts replies into the thread and reads back applied
//! tags, channel tags and thread messages. Without a token only the bot path is disabled; the host
//! then falls back to the webhook URLs (`SOCDOF_DISCORD_WEBHOOK_BUG`, `_FEEDBACK`, `_IDEE`). Both
//! secrets are read at runtime; process arguments and logs stay free of them because `curl` reads
//! the configuration (including URL and auth header) from standard input.

use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};

use egui::Context;
use socdof_core::now_millis;

use crate::feedback::{
    bot_channel_url, bot_forum_payload, bot_forum_threads_url, bot_reply_payload,
    bot_thread_messages_url, channel_messages_url, forum_payload, json_field,
    parse_bot_forum_response, parse_forum_channel_tags, parse_forum_post_response,
    parse_message_response, parse_thread_info, parse_thread_messages, reply_payload,
    webhook_forum_url, webhook_messages_url, webhook_thread_url, FeedbackConfig, FeedbackEntry,
    FeedbackKind, FeedbackRequest, FeedbackState, FeedbackStatus, SendOutcome, ThreadMessage,
    ThreadSnapshot, BOT_TOKEN_ENV, WEBHOOK_USERNAME,
};

/// File name of the local feedback store inside the data folder.
pub const FEEDBACK_FILE_NAME: &str = "feedback.json";

/// Result event of a worker thread.
enum NativeEvent {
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
    Thread {
        entry_id: String,
        outcome: Result<ThreadSnapshot, String>,
    },
}

/// Worker threads and channel of the native host.
pub struct NativeFeedback {
    sender: Sender<NativeEvent>,
    receiver: Receiver<NativeEvent>,
    in_flight: HashSet<String>,
}

impl Default for NativeFeedback {
    fn default() -> Self {
        let (sender, receiver) = mpsc::channel();
        Self {
            sender,
            receiver,
            in_flight: HashSet::new(),
        }
    }
}

impl NativeFeedback {
    /// New host without running workers.
    pub fn new() -> Self {
        Self::default()
    }
}

/// Reads the webhook URL of a kind from the runtime environment.
fn webhook_url(kind: FeedbackKind) -> Option<String> {
    let raw = std::env::var(kind.webhook_env()).ok()?;
    let trimmed = raw.trim();
    if trimmed.starts_with("https://discord.com/api/webhooks/")
        && !trimmed.chars().any(char::is_whitespace)
    {
        Some(trimmed.to_string())
    } else {
        None
    }
}

/// Reads the optional Discord bot token from the runtime environment.
fn bot_token() -> Option<String> {
    let raw = std::env::var(BOT_TOKEN_ENV).ok()?;
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.chars().any(char::is_whitespace) {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// Applies the runtime configuration (bot token / webhook presence, version and OS) to the state.
///
/// A missing bot token only disables the bot path: sending falls back to the webhooks and the UI
/// shows a clear hint.
pub fn configure(state: &mut FeedbackState) {
    state.set_bot_available(bot_token().is_some());
    state.set_configured(
        webhook_url(FeedbackKind::Bug).is_some(),
        webhook_url(FeedbackKind::Feedback).is_some(),
        webhook_url(FeedbackKind::Idea).is_some(),
    );
    state.config = FeedbackConfig {
        version: env!("CARGO_PKG_VERSION").to_string(),
        os: std::env::consts::OS.to_string(),
    };
}

/// Path of the local feedback file inside the SOCDOF data folder.
pub fn store_path() -> Option<PathBuf> {
    let root = socdof_core::data_paths::default_data_root().ok()?;
    let paths = socdof_core::data_paths::DataPaths::resolve(
        std::env::args_os().skip(1),
        root,
        std::env::var_os(socdof_core::data_paths::DATA_DIRECTORY_ENV).map(PathBuf::from),
    )
    .ok()?;
    Some(paths.data_dir.join(FEEDBACK_FILE_NAME))
}

/// Loads the stored entries of the data folder into the state.
pub fn load(state: &mut FeedbackState) {
    if let Some(path) = store_path() {
        load_from(&path, state);
    }
}

fn load_from(path: &Path, state: &mut FeedbackState) {
    if let Ok(raw) = std::fs::read_to_string(path) {
        state.import_json(&raw);
    }
}

/// Writes the entries of the state into the data folder.
fn save(state: &FeedbackState) {
    if let Some(path) = store_path() {
        save_to(&path, state);
    }
}

fn save_to(path: &Path, state: &FeedbackState) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let temp = path.with_extension("json.tmp");
    if std::fs::write(&temp, state.export_json()).is_ok() {
        let _ = std::fs::rename(&temp, path);
    }
}

/// Applies finished worker results, starts requested work and persists changes.
pub fn tick(ctx: &Context, state: &mut FeedbackState, host: &mut NativeFeedback) {
    let now = now_millis();
    state.set_online(true);
    state.tick(now);
    while let Ok(event) = host.receiver.try_recv() {
        match event {
            NativeEvent::SendResult { entry_id, outcome } => {
                host.in_flight.remove(&format!("entry:{entry_id}"));
                state.on_send_result(&entry_id, outcome, now);
            }
            NativeEvent::ReplyResult {
                entry_id,
                reply_id,
                outcome,
            } => {
                host.in_flight
                    .remove(&format!("reply:{entry_id}:{reply_id}"));
                state.on_reply_result(&entry_id, &reply_id, outcome, now);
            }
            NativeEvent::Messages { entry_id, outcome } => {
                host.in_flight.remove(&format!("thread:{entry_id}"));
                state.on_messages_result(&entry_id, outcome);
            }
            NativeEvent::Thread { entry_id, outcome } => {
                host.in_flight.remove(&format!("thread:{entry_id}"));
                state.on_thread_result(&entry_id, outcome);
            }
        }
    }
    let entries: Vec<FeedbackEntry> = state.entries().to_vec();
    for request in state.take_requests() {
        match request {
            FeedbackRequest::Flush => {
                for entry in &entries {
                    match entry.status {
                        FeedbackStatus::Queued => start_send_entry(host, state, &entry.id),
                        FeedbackStatus::Sent => {
                            for reply in &entry.pending_replies {
                                start_send_reply(host, state, &entry.id, &reply.id);
                            }
                        }
                        FeedbackStatus::Failed { .. } => {}
                    }
                }
            }
            FeedbackRequest::SendEntry { id } => start_send_entry(host, state, &id),
            FeedbackRequest::SendReply { entry_id, reply_id } => {
                start_send_reply(host, state, &entry_id, &reply_id);
            }
            FeedbackRequest::RefreshThread { entry_id } => {
                start_refresh(host, state, &entry_id);
            }
        }
    }
    if state.take_dirty() {
        save(state);
    }
    if !host.in_flight.is_empty() {
        ctx.request_repaint_after(std::time::Duration::from_millis(200));
    } else if state.has_pending_sends() {
        ctx.request_repaint_after(std::time::Duration::from_millis(1_000));
    }
}

fn start_send_entry(host: &mut NativeFeedback, state: &FeedbackState, id: &str) {
    let Some(entry) = state.entries().iter().find(|entry| entry.id == id).cloned() else {
        return;
    };
    let token = bot_token();
    let (url, body, auth) = if let Some(token) = &token {
        (
            bot_forum_threads_url(&entry.channel_id),
            bot_forum_payload(&entry).to_string(),
            Some(token.clone()),
        )
    } else if let Some(webhook) = webhook_url(entry.kind) {
        (
            webhook_forum_url(&webhook),
            forum_payload(&entry).to_string(),
            None,
        )
    } else {
        return;
    };
    if !host.in_flight.insert(format!("entry:{id}")) {
        return;
    }
    let sender = host.sender.clone();
    let entry_id = entry.id.clone();
    let bot_path = auth.is_some();
    std::thread::spawn(move || {
        let outcome = match curl_json("POST", &url, Some(&body), auth.as_deref()) {
            Ok(json) => {
                let parsed = if bot_path {
                    parse_bot_forum_response(&json)
                } else {
                    parse_forum_post_response(&json)
                };
                match parsed {
                    Ok((thread_id, message_id)) => SendOutcome::Sent {
                        thread_id,
                        message_id,
                    },
                    Err(message) => SendOutcome::Failed(message),
                }
            }
            Err(outcome) => outcome,
        };
        let _ = sender.send(NativeEvent::SendResult { entry_id, outcome });
    });
}

fn start_send_reply(
    host: &mut NativeFeedback,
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
    let Some(reply) = state.pending_reply(entry_id, reply_id) else {
        return;
    };
    let token = bot_token();
    let (url, body, auth) = if let Some(token) = &token {
        (
            bot_thread_messages_url(&thread_id),
            bot_reply_payload(&reply.content).to_string(),
            Some(token.clone()),
        )
    } else if let Some(webhook) = webhook_url(entry.kind) {
        (
            webhook_thread_url(&webhook, &thread_id),
            reply_payload(&reply.content).to_string(),
            None,
        )
    } else {
        return;
    };
    if !host
        .in_flight
        .insert(format!("reply:{entry_id}:{reply_id}"))
    {
        return;
    }
    let sender = host.sender.clone();
    let entry_id = entry_id.to_string();
    let reply_id = reply_id.to_string();
    let content = reply.content.clone();
    std::thread::spawn(move || {
        let outcome = match curl_json("POST", &url, Some(&body), auth.as_deref()) {
            Ok(json) => Ok(parse_message_response(&json).unwrap_or(ThreadMessage {
                id: json_field(&json, "id")
                    .and_then(|value| value.as_str())
                    .unwrap_or_default()
                    .to_string(),
                author: WEBHOOK_USERNAME.to_string(),
                content,
                timestamp: json_field(&json, "timestamp")
                    .and_then(|value| value.as_str())
                    .unwrap_or_default()
                    .to_string(),
                bot: true,
                own: true,
            })),
            Err(SendOutcome::Offline) => Err(SendOutcome::Offline),
            Err(SendOutcome::Failed(message)) => Err(SendOutcome::Failed(message)),
            Err(SendOutcome::Sent { .. }) => Err(SendOutcome::Failed("Antwort".to_string())),
        };
        let _ = sender.send(NativeEvent::ReplyResult {
            entry_id,
            reply_id,
            outcome,
        });
    });
}

fn start_refresh(host: &mut NativeFeedback, state: &FeedbackState, entry_id: &str) {
    let Some(entry) = state.entries().iter().find(|entry| entry.id == entry_id) else {
        return;
    };
    let Some(thread_id) = entry.thread_id.clone() else {
        return;
    };
    let token = bot_token();
    let webhook = webhook_url(entry.kind);
    if token.is_none() && webhook.is_none() {
        // Missing bot token and no webhook fallback: show a load error instead of hanging.
        state_error_event(
            host,
            entry_id,
            "Kein Discord-Zugang eingerichtet".to_string(),
        );
        return;
    }
    if !host.in_flight.insert(format!("thread:{entry_id}")) {
        return;
    }
    let sender = host.sender.clone();
    let entry_id = entry_id.to_string();
    let channel_id = entry.channel_id.clone();
    std::thread::spawn(move || {
        if let Some(token) = token {
            // Bot path: thread info (applied tags, parent), channel tags and thread messages.
            let outcome = (|| -> Result<ThreadSnapshot, String> {
                let thread_json =
                    curl_json("GET", &bot_channel_url(&thread_id), None, Some(&token))
                        .map_err(curl_error_text)?;
                let info = parse_thread_info(&thread_json)?;
                let parent = info
                    .parent_id
                    .clone()
                    .filter(|parent| !parent.is_empty())
                    .unwrap_or_else(|| channel_id.clone());
                let channel_json = curl_json("GET", &bot_channel_url(&parent), None, Some(&token))
                    .map_err(curl_error_text)?;
                let available_tags = parse_forum_channel_tags(&channel_json).unwrap_or_default();
                let messages_json =
                    curl_json("GET", &channel_messages_url(&thread_id), None, Some(&token))
                        .map_err(curl_error_text)?;
                let messages = parse_thread_messages(&messages_json)?;
                Ok(ThreadSnapshot {
                    messages,
                    applied_tags: info.applied_tags,
                    available_tags,
                })
            })();
            let _ = sender.send(NativeEvent::Thread { entry_id, outcome });
        } else {
            let webhook = webhook.unwrap_or_default();
            let url = webhook_messages_url(&webhook, &thread_id);
            let outcome = match curl_json("GET", &url, None, None) {
                Ok(json) => parse_thread_messages(&json),
                Err(SendOutcome::Failed(message)) if message == "HTTP 404" => Ok(Vec::new()),
                Err(outcome) => Err(curl_error_text(outcome)),
            };
            let _ = sender.send(NativeEvent::Messages { entry_id, outcome });
        }
    });
}

/// Reports a thread load error through the normal event channel.
fn state_error_event(host: &NativeFeedback, entry_id: &str, message: String) {
    let _ = host.sender.send(NativeEvent::Messages {
        entry_id: entry_id.to_string(),
        outcome: Err(message),
    });
}

/// Human readable, secret-free text of a failed curl call for thread errors.
fn curl_error_text(outcome: SendOutcome) -> String {
    match outcome {
        SendOutcome::Offline => "Offline".to_string(),
        SendOutcome::Failed(message) => message,
        SendOutcome::Sent { .. } => "Antwort".to_string(),
    }
}

/// Escapes a value for a quoted curl config line.
fn curl_escape(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Sends one request through curl; the URL travels on standard input, never in the arguments.
fn curl_json(
    method: &str,
    url: &str,
    body: Option<&str>,
    auth: Option<&str>,
) -> Result<serde_json::Value, SendOutcome> {
    let token = uuid::Uuid::new_v4();
    let dir = std::env::temp_dir();
    let output_path = dir.join(format!("socdof-feedback-{token}.out"));
    let body_path = body.map(|_| dir.join(format!("socdof-feedback-{token}.body")));
    if let (Some(path), Some(body)) = (&body_path, body) {
        std::fs::write(path, body).map_err(|_| SendOutcome::Offline)?;
    }
    let path_text = |path: &Path| path.to_string_lossy().replace('\\', "/");
    let mut config = format!(
        "url = \"{}\"\nrequest = \"{}\"\nheader = \"Content-Type: application/json\"\noutput = \"{}\"\nwrite-out = \"%{{http_code}}\"\nsilent\nshow-error\nmax-time = 30\n",
        curl_escape(url),
        method,
        curl_escape(&path_text(&output_path))
    );
    if let Some(path) = &body_path {
        config.push_str(&format!(
            "data-binary = \"@{}\"\n",
            curl_escape(&path_text(path))
        ));
    }
    if let Some(token) = auth {
        config.push_str(&format!(
            "header = \"Authorization: Bot {}\"\n",
            curl_escape(token)
        ));
    }
    let mut child = Command::new("curl")
        .arg("-K")
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| SendOutcome::Failed("Senden im Desktop nicht verfügbar".to_string()))?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(config.as_bytes());
    }
    let output = child.wait_with_output().map_err(|_| SendOutcome::Offline)?;
    let text = std::fs::read_to_string(&output_path).unwrap_or_default();
    let _ = std::fs::remove_file(&output_path);
    if let Some(path) = &body_path {
        let _ = std::fs::remove_file(path);
    }
    if !output.status.success() {
        let code = output.status.code().unwrap_or(-1);
        return Err(match code {
            6 | 7 | 28 | 35 | 52 | 55 | 56 => SendOutcome::Offline,
            _ => SendOutcome::Failed(format!("Netzwerkfehler ({code})")),
        });
    }
    let http_status: u16 = String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse()
        .unwrap_or(0);
    if !(200..300).contains(&http_status) {
        return Err(SendOutcome::Failed(format!("HTTP {http_status}")));
    }
    if text.trim().is_empty() {
        return Ok(serde_json::Value::Null);
    }
    serde_json::from_str(&text).map_err(|_| SendOutcome::Failed("Ungültige Antwort".to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feedback_file_round_trips_in_the_data_folder() {
        let dir = std::env::temp_dir().join(format!("socdof-feedback-{}", uuid::Uuid::new_v4()));
        let path = dir.join(FEEDBACK_FILE_NAME);
        let mut state = FeedbackState::new();
        state.set_configured(true, true, true);
        state.title = "Persistenter Fall".to_string();
        state.description = "Wird in die Datei geschrieben.".to_string();
        state.set_online(false);
        assert!(state.submit_form(1_000, socdof_core::domain::settings::Language::De));
        save_to(&path, &state);
        assert!(path.is_file());

        let mut loaded = FeedbackState::new();
        load_from(&path, &mut loaded);
        assert_eq!(loaded.entries().len(), 1);
        assert_eq!(loaded.entries()[0].title, "Persistenter Fall");
        assert_eq!(loaded.entries()[0].status, FeedbackStatus::Queued);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn curl_config_escapes_quotes_and_backslashes() {
        assert_eq!(curl_escape(r#"a"b\c"#), r#"a\"b\\c"#);
    }
}
