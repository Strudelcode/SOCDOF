//! Native host of the Feedback & Bugs screen.
//!
//! The desktop keeps the entries in `feedback.json` inside the SOCDOF data folder, posts to the
//! Discord webhooks through the system `curl` in a worker thread and reports the results back to
//! [`FeedbackState`]. The webhook URLs are read from the runtime environment (`SOCDOF_DISCORD_
//! WEBHOOK_BUG`, `_FEEDBACK`, `_IDEE`); the process arguments and the log stay free of them because
//! `curl` reads the configuration (including the URL) from standard input.

use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};

use egui::Context;
use socdof_core::now_millis;

use crate::feedback::{
    channel_messages_url, forum_payload, json_field, parse_forum_post_response,
    parse_message_response, parse_thread_messages, reply_payload, webhook_forum_url,
    webhook_messages_url, webhook_thread_url, FeedbackConfig, FeedbackEntry, FeedbackKind,
    FeedbackRequest, FeedbackState, FeedbackStatus, SendOutcome, ThreadMessage, WEBHOOK_USERNAME,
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
    let raw = std::env::var("SOCDOF_DISCORD_BOT_TOKEN").ok()?;
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.chars().any(char::is_whitespace) {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// Applies the runtime configuration (webhook presence, version and OS) to the state.
pub fn configure(state: &mut FeedbackState) {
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
    let Some(webhook) = webhook_url(entry.kind) else {
        return;
    };
    if !host.in_flight.insert(format!("entry:{id}")) {
        return;
    }
    let url = webhook_forum_url(&webhook);
    let body = forum_payload(&entry).to_string();
    let sender = host.sender.clone();
    let entry_id = entry.id.clone();
    std::thread::spawn(move || {
        let outcome = match curl_json("POST", &url, Some(&body), None) {
            Ok(json) => match parse_forum_post_response(&json) {
                Ok((thread_id, message_id)) => SendOutcome::Sent {
                    thread_id,
                    message_id,
                },
                Err(message) => SendOutcome::Failed(message),
            },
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
    let Some(webhook) = webhook_url(entry.kind) else {
        return;
    };
    let Some(reply) = state.pending_reply(entry_id, reply_id) else {
        return;
    };
    if !host
        .in_flight
        .insert(format!("reply:{entry_id}:{reply_id}"))
    {
        return;
    }
    let url = webhook_thread_url(&webhook, &thread_id);
    let body = reply_payload(&reply.content).to_string();
    let sender = host.sender.clone();
    let entry_id = entry_id.to_string();
    let reply_id = reply_id.to_string();
    let content = reply.content.clone();
    std::thread::spawn(move || {
        let outcome = match curl_json("POST", &url, Some(&body), None) {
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
    let Some(webhook) = webhook_url(entry.kind) else {
        return;
    };
    if !host.in_flight.insert(format!("thread:{entry_id}")) {
        return;
    }
    let token = bot_token();
    let url = match token {
        Some(_) => channel_messages_url(&thread_id),
        None => webhook_messages_url(&webhook, &thread_id),
    };
    let sender = host.sender.clone();
    let entry_id = entry_id.to_string();
    std::thread::spawn(move || {
        let outcome = match curl_json("GET", &url, None, token.as_deref()) {
            Ok(json) => parse_thread_messages(&json),
            Err(SendOutcome::Failed(message)) if message == "HTTP 404" && token.is_none() => {
                Ok(Vec::new())
            }
            Err(SendOutcome::Offline) => Err("Offline".to_string()),
            Err(SendOutcome::Failed(message)) => Err(message),
            Err(SendOutcome::Sent { .. }) => Err("Antwort".to_string()),
        };
        let _ = sender.send(NativeEvent::Messages { entry_id, outcome });
    });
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
