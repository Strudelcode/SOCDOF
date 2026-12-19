//! Live self-test of the Discord bot path.
//!
//! `socdof-cli discord-selftest --kind <bug|feedback|idee>` creates a real forum post with the
//! default tag through the Discord bot, reads the thread id, applied tags and channel tags back,
//! posts a reply into the thread, reads the messages back, and deletes the starter post/thread
//! again. The token comes from `SOCDOF_DISCORD_BOT_TOKEN`; it is passed to `curl` through standard
//! input and is never printed. Errors carry the HTTP status and the Discord error message only.

use std::fmt;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use socdof_ui::feedback::{
    bot_channel_url, bot_forum_payload, bot_forum_threads_url, bot_reply_payload,
    bot_thread_messages_url, channel_messages_url, effective_tag_color, parse_bot_forum_response,
    parse_forum_channel_tags, parse_message_response, parse_thread_info, parse_thread_messages,
    resolve_tag, FeedbackEntry, FeedbackKind, FeedbackStatus, ForumTag, ThreadMessage,
    BOT_TOKEN_ENV,
};

/// Error of one Discord API call or self-test step. Never contains the token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiError {
    /// HTTP status, when the server answered.
    pub status: Option<u16>,
    /// Safe message with HTTP status and the Discord error text, if any.
    pub message: String,
}

impl ApiError {
    fn from_status(status: u16, body: Option<&serde_json::Value>) -> Self {
        let detail = body
            .and_then(|value| value.get("message"))
            .and_then(|value| value.as_str())
            .map(str::trim)
            .filter(|text| !text.is_empty());
        let message = match detail {
            Some(detail) => {
                let short: String = detail.chars().take(200).collect();
                format!("HTTP {status}: {short}")
            }
            None => format!("HTTP {status}"),
        };
        Self {
            status: Some(status),
            message,
        }
    }

    fn message(text: impl Into<String>) -> Self {
        Self {
            status: None,
            message: text.into(),
        }
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ApiError {}

/// HTTP bridge used by the self-test; tests replace it with a fake response queue.
pub(crate) trait Transport {
    fn request(
        &self,
        method: &str,
        url: &str,
        body: Option<&str>,
    ) -> Result<serde_json::Value, ApiError>;
}

/// Result of a successful live self-test.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelfTestReport {
    pub kind: FeedbackKind,
    pub channel_id: String,
    pub default_tag_id: String,
    pub thread_id: String,
    pub message_id: Option<String>,
    pub applied_tags: Vec<String>,
    pub tag_name: String,
    pub tag_color: u32,
    pub tag_color_from_discord: bool,
    pub tag_from_channel: bool,
    pub channel_tag_count: usize,
    pub reply_id: String,
    pub reply_content: String,
    pub read_back_count: usize,
    pub reply_read_back: bool,
    pub reply_own: bool,
}

/// Parses `--kind <kind>` / `--kind=<kind>` from the command arguments.
pub fn parse_kind(args: &[String]) -> Result<FeedbackKind, ApiError> {
    let mut raw: Option<&str> = None;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        if arg == "--kind" {
            raw = args.get(index + 1).map(String::as_str);
            if raw.is_none() {
                return Err(ApiError::message(USAGE));
            }
            index += 2;
        } else if let Some(value) = arg.strip_prefix("--kind=") {
            raw = Some(value);
            index += 1;
        } else {
            return Err(ApiError::message(format!(
                "unknown argument '{arg}'. {USAGE}"
            )));
        }
    }
    let value = raw.ok_or_else(|| ApiError::message(USAGE))?;
    match value.trim().to_ascii_lowercase().as_str() {
        "bug" => Ok(FeedbackKind::Bug),
        "feedback" => Ok(FeedbackKind::Feedback),
        "idee" | "idea" => Ok(FeedbackKind::Idea),
        other => Err(ApiError::message(format!(
            "unknown kind '{other}'; expected bug, feedback or idee"
        ))),
    }
}

/// Usage line of the subcommand.
pub const USAGE: &str = "usage: socdof-cli discord-selftest --kind <bug|feedback|idee>";

fn read_token() -> Result<String, ApiError> {
    let raw = std::env::var(BOT_TOKEN_ENV).map_err(|_| {
        ApiError::message(format!(
            "{BOT_TOKEN_ENV} is not set; add the GitHub secret DISCORD_BOT_TOKEN or export the variable"
        ))
    })?;
    let token = raw.trim();
    if token.is_empty() || token.chars().any(char::is_whitespace) {
        return Err(ApiError::message(format!(
            "{BOT_TOKEN_ENV} is empty or contains whitespace"
        )));
    }
    Ok(token.to_string())
}

fn sample_entry(kind: FeedbackKind, now: i64) -> FeedbackEntry {
    FeedbackEntry {
        id: format!("discord-selftest-{now}"),
        kind,
        title: format!("Discord-Selbsttest {}", kind.slug()),
        area: "Selbsttest".to_string(),
        description:
            "Automatischer Selbsttest des Discord-Bot-Wegs. Der Beitrag wird danach gelöscht."
                .to_string(),
        name: String::new(),
        language: "Deutsch (DE)".to_string(),
        os: std::env::consts::OS.to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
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
    }
}

/// Runs the full self-test against a transport; always deletes the created thread afterwards.
pub fn run_selftest(
    transport: &dyn Transport,
    kind: FeedbackKind,
) -> Result<SelfTestReport, ApiError> {
    let now = socdof_core::now_millis();
    let entry = sample_entry(kind, now);
    let created = transport.request(
        "POST",
        &bot_forum_threads_url(kind.channel_id()),
        Some(&bot_forum_payload(&entry).to_string()),
    )?;
    let (thread_id, message_id) = parse_bot_forum_response(&created).map_err(ApiError::message)?;

    let steps = (|| -> Result<SelfTestReport, ApiError> {
        let thread_json = transport.request("GET", &bot_channel_url(&thread_id), None)?;
        let info = parse_thread_info(&thread_json).map_err(ApiError::message)?;
        let parent = info
            .parent_id
            .clone()
            .filter(|parent| !parent.is_empty())
            .unwrap_or_else(|| kind.channel_id().to_string());
        let channel_json = transport.request("GET", &bot_channel_url(&parent), None)?;
        let available_tags = parse_forum_channel_tags(&channel_json).map_err(ApiError::message)?;
        if !info.applied_tags.iter().any(|tag| tag == kind.tag_id()) {
            return Err(ApiError::message(format!(
                "applied_tags {:?} do not contain the default tag {}",
                info.applied_tags,
                kind.tag_id()
            )));
        }
        let channel_tag: Option<&ForumTag> =
            available_tags.iter().find(|tag| tag.id == kind.tag_id());
        let resolved = resolve_tag(kind.tag_id(), &available_tags);
        let tag_color = effective_tag_color(&resolved);
        let tag_color_from_discord = channel_tag.is_some_and(|tag| tag.color.is_some());

        let reply_content = format!(
            "Antwort aus dem Discord-Selbsttest ({}) – wird danach gelöscht.",
            kind.slug()
        );
        let reply_json = transport.request(
            "POST",
            &bot_thread_messages_url(&thread_id),
            Some(&bot_reply_payload(&reply_content).to_string()),
        )?;
        let reply = parse_message_response(&reply_json)
            .ok_or_else(|| ApiError::message("reply response has no message id"))?;
        if reply.id.is_empty() {
            return Err(ApiError::message("reply response has no message id"));
        }

        let messages_json = transport.request("GET", &channel_messages_url(&thread_id), None)?;
        let messages = parse_thread_messages(&messages_json).map_err(ApiError::message)?;
        let read_back: Option<&ThreadMessage> =
            messages.iter().find(|message| message.id == reply.id);
        let Some(read_back) = read_back else {
            return Err(ApiError::message(format!(
                "reply {} was not found in the thread messages",
                reply.id
            )));
        };

        Ok(SelfTestReport {
            kind,
            channel_id: parent,
            default_tag_id: kind.tag_id().to_string(),
            thread_id: thread_id.clone(),
            message_id,
            applied_tags: info.applied_tags,
            tag_name: resolved.name,
            tag_color,
            tag_color_from_discord,
            tag_from_channel: channel_tag.is_some(),
            channel_tag_count: available_tags.len(),
            reply_id: reply.id,
            reply_content: read_back.content.clone(),
            read_back_count: messages.len(),
            reply_read_back: read_back.content == reply_content,
            reply_own: read_back.own,
        })
    })();

    let cleanup = transport.request("DELETE", &bot_channel_url(&thread_id), None);
    match (steps, cleanup) {
        (Ok(report), Ok(_)) => Ok(report),
        (Ok(_), Err(error)) => Err(ApiError {
            status: error.status,
            message: format!("cleanup failed: {}", error.message),
        }),
        (Err(error), Ok(_)) => Err(ApiError {
            status: error.status,
            message: format!("{}; thread {thread_id} deleted", error.message),
        }),
        (Err(error), Err(cleanup)) => Err(ApiError {
            status: error.status,
            message: format!("{}; cleanup failed: {}", error.message, cleanup.message),
        }),
    }
}

/// Formats the report as a short table.
pub fn format_report(report: &SelfTestReport) -> String {
    let color_source = if report.tag_color_from_discord {
        "from Discord"
    } else {
        "derived (Discord sends no forum tag colour)"
    };
    let rows: [(&str, String); 16] = [
        ("kind", report.kind.slug().to_string()),
        ("channel id", report.channel_id.clone()),
        ("default tag id", report.default_tag_id.clone()),
        ("tag name", report.tag_name.clone()),
        (
            "tag colour",
            format!("#{:06x} ({color_source})", report.tag_color),
        ),
        ("tag in channel", yes_no(report.tag_from_channel)),
        ("channel tags", report.channel_tag_count.to_string()),
        ("forum post", "created".to_string()),
        ("thread id", report.thread_id.clone()),
        (
            "message id",
            report.message_id.clone().unwrap_or_else(|| "-".to_string()),
        ),
        (
            "applied tags",
            if report.applied_tags.is_empty() {
                "-".to_string()
            } else {
                report.applied_tags.join(", ")
            },
        ),
        ("reply posted", yes_no(!report.reply_id.is_empty())),
        ("reply read back", yes_no(report.reply_read_back)),
        ("reply is own", yes_no(report.reply_own)),
        (
            "messages read",
            format!("{} (without starter embed)", report.read_back_count),
        ),
        ("cleanup", "thread deleted".to_string()),
    ];
    let width = rows.iter().map(|(key, _)| key.len()).max().unwrap_or(0);
    let mut out = String::from("Discord bot selftest\n");
    out.push_str(&format!("{:<width$}  {}\n", "step", "result"));
    out.push_str(&format!("{}  {}\n", "-".repeat(width), "------"));
    for (key, value) in rows {
        out.push_str(&format!("{key:<width$}  {value}\n"));
    }
    out
}

fn yes_no(value: bool) -> String {
    if value {
        "yes".to_string()
    } else {
        "no".to_string()
    }
}

/// Entry point of `socdof-cli discord-selftest --kind <kind>`.
pub fn run_command(args: &[String]) -> Result<(), ApiError> {
    let kind = parse_kind(args)?;
    let token = read_token()?;
    let transport = CurlTransport { token };
    let report = run_selftest(&transport, kind)?;
    print!("{}", format_report(&report));
    Ok(())
}

/// Curl-based transport; URL, body and auth header reach `curl` through standard input.
struct CurlTransport {
    token: String,
}

impl Transport for CurlTransport {
    fn request(
        &self,
        method: &str,
        url: &str,
        body: Option<&str>,
    ) -> Result<serde_json::Value, ApiError> {
        curl_json(&self.token, method, url, body)
    }
}

fn curl_escape(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

fn curl_json(
    token: &str,
    method: &str,
    url: &str,
    body: Option<&str>,
) -> Result<serde_json::Value, ApiError> {
    let id = uuid::Uuid::new_v4();
    let dir = std::env::temp_dir();
    let output_path = dir.join(format!("socdof-discord-selftest-{id}.out"));
    let body_path = body.map(|_| dir.join(format!("socdof-discord-selftest-{id}.body")));
    if let (Some(path), Some(body)) = (&body_path, body) {
        std::fs::write(path, body)
            .map_err(|_| ApiError::message("could not write request body"))?;
    }
    let path_text = |path: &Path| path.to_string_lossy().replace('\\', "/");
    let mut config = format!(
        "url = \"{}\"\nrequest = \"{}\"\nheader = \"Content-Type: application/json\"\nheader = \"Authorization: Bot {}\"\noutput = \"{}\"\nwrite-out = \"%{{http_code}}\"\nsilent\nshow-error\nmax-time = 30\n",
        curl_escape(url),
        curl_escape(method),
        curl_escape(token),
        curl_escape(&path_text(&output_path))
    );
    if let Some(path) = &body_path {
        config.push_str(&format!(
            "data-binary = \"@{}\"\n",
            curl_escape(&path_text(path))
        ));
    }
    let mut child = Command::new("curl")
        .arg("-K")
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| ApiError::message("could not start curl"))?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(config.as_bytes());
    }
    let output = child
        .wait_with_output()
        .map_err(|_| ApiError::message("curl did not finish"))?;
    let text = std::fs::read_to_string(&output_path).unwrap_or_default();
    let _ = std::fs::remove_file(&output_path);
    if let Some(path) = &body_path {
        let _ = std::fs::remove_file(path);
    }
    if !output.status.success() {
        let code = output.status.code().unwrap_or(-1);
        return Err(ApiError::message(format!(
            "network error (curl exit {code})"
        )));
    }
    let status: u16 = String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse()
        .unwrap_or(0);
    let parsed: Option<serde_json::Value> = if text.trim().is_empty() {
        None
    } else {
        serde_json::from_str(&text).ok()
    };
    if !(200..300).contains(&status) {
        return Err(ApiError::from_status(status, parsed.as_ref()));
    }
    match parsed {
        Some(value) => Ok(value),
        None if text.trim().is_empty() => Ok(serde_json::Value::Null),
        None => Err(ApiError::message(format!(
            "HTTP {status}: invalid JSON response"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::VecDeque;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    struct MockTransport {
        responses: RefCell<VecDeque<Result<serde_json::Value, ApiError>>>,
        calls: RefCell<Vec<(String, String, Option<String>)>>,
    }

    impl MockTransport {
        fn new(responses: Vec<Result<serde_json::Value, ApiError>>) -> Self {
            Self {
                responses: RefCell::new(responses.into()),
                calls: RefCell::new(Vec::new()),
            }
        }
    }

    impl Transport for MockTransport {
        fn request(
            &self,
            method: &str,
            url: &str,
            body: Option<&str>,
        ) -> Result<serde_json::Value, ApiError> {
            self.calls.borrow_mut().push((
                method.to_string(),
                url.to_string(),
                body.map(str::to_string),
            ));
            self.responses
                .borrow_mut()
                .pop_front()
                .unwrap_or_else(|| Err(ApiError::message("unexpected request in mock")))
        }
    }

    #[test]
    fn parse_kind_accepts_expected_values() {
        assert_eq!(
            parse_kind(&args(&["--kind", "bug"])).unwrap(),
            FeedbackKind::Bug
        );
        assert_eq!(
            parse_kind(&args(&["--kind=feedback"])).unwrap(),
            FeedbackKind::Feedback
        );
        assert_eq!(
            parse_kind(&args(&["--kind", "idee"])).unwrap(),
            FeedbackKind::Idea
        );
        assert_eq!(
            parse_kind(&args(&["--kind", "idea"])).unwrap(),
            FeedbackKind::Idea
        );
        assert!(parse_kind(&args(&[])).is_err());
        assert!(parse_kind(&args(&["--kind", "other"])).is_err());
    }

    #[test]
    fn selftest_posts_tagged_thread_replies_reads_back_and_deletes() {
        let kind = FeedbackKind::Bug;
        let tag = kind.tag_id().to_string();
        let reply = "Antwort aus dem Discord-Selbsttest (bug) – wird danach gelöscht.";
        let mock = MockTransport::new(vec![
            Ok(serde_json::json!({
                "id": "900",
                "message": { "id": "900" },
                "applied_tags": [tag]
            })),
            Ok(serde_json::json!({
                "id": "900",
                "parent_id": kind.channel_id(),
                "applied_tags": [tag]
            })),
            Ok(serde_json::json!({
                "id": kind.channel_id(),
                "available_tags": [
                    { "id": tag, "name": "Prüfung ausstehend", "moderated": false },
                    { "id": "999", "name": "Neu", "moderated": false }
                ]
            })),
            Ok(serde_json::json!({
                "id": "901",
                "content": reply,
                "author": { "id": "1", "username": "SOCDOF Bot", "bot": true },
                "timestamp": "2026-12-19T12:00:00+00:00"
            })),
            Ok(serde_json::json!([
                {
                    "id": "901",
                    "content": reply,
                    "author": { "id": "1", "username": "SOCDOF Bot", "bot": true },
                    "timestamp": "2026-12-19T12:00:00+00:00"
                },
                {
                    "id": "902",
                    "content": "",
                    "author": { "id": "2", "username": "starter" },
                    "timestamp": "2026-12-19T11:59:00+00:00"
                }
            ])),
            Ok(serde_json::Value::Null),
        ]);
        let report = run_selftest(&mock, kind).expect("selftest");
        assert_eq!(report.kind, FeedbackKind::Bug);
        assert_eq!(report.thread_id, "900");
        assert_eq!(report.message_id.as_deref(), Some("900"));
        assert_eq!(report.applied_tags, vec![tag.clone()]);
        assert_eq!(report.tag_name, "Prüfung ausstehend");
        assert!(report.tag_from_channel);
        assert_eq!(report.channel_tag_count, 2);
        assert_eq!(report.reply_id, "901");
        assert!(report.reply_read_back);
        assert!(report.reply_own);
        assert_eq!(report.read_back_count, 1);

        let calls = mock.calls.borrow();
        let summary: Vec<(&str, &str)> = calls
            .iter()
            .map(|(method, url, _)| (method.as_str(), url.as_str()))
            .collect();
        assert_eq!(summary[0].0, "POST");
        assert_eq!(
            summary[0].1,
            bot_forum_threads_url(kind.channel_id()).as_str()
        );
        assert!(calls[0]
            .2
            .as_deref()
            .is_some_and(|body| body.contains(kind.tag_id())));
        assert_eq!(summary[1], ("GET", bot_channel_url("900").as_str()));
        assert_eq!(
            summary[2],
            ("GET", bot_channel_url(kind.channel_id()).as_str())
        );
        assert_eq!(
            summary[3],
            ("POST", bot_thread_messages_url("900").as_str())
        );
        assert_eq!(summary[4], ("GET", channel_messages_url("900").as_str()));
        assert_eq!(summary[5], ("DELETE", bot_channel_url("900").as_str()));
        let table = format_report(&report);
        assert!(table.contains("thread deleted"));
        assert!(table.contains("reply read back"));
        assert!(!table.contains("Authorization"));
    }

    #[test]
    fn selftest_deletes_the_thread_when_a_step_fails() {
        let kind = FeedbackKind::Feedback;
        let mock = MockTransport::new(vec![
            Ok(serde_json::json!({ "id": "900", "message": { "id": "900" } })),
            Err(ApiError::from_status(
                404,
                Some(&serde_json::json!({ "message": "Unknown Channel" })),
            )),
            Ok(serde_json::Value::Null),
        ]);
        let error = run_selftest(&mock, kind).expect_err("must fail");
        assert_eq!(error.status, Some(404));
        assert!(error.message.contains("HTTP 404"));
        assert!(error.message.contains("Unknown Channel"));
        let calls = mock.calls.borrow();
        let last = calls.last().expect("cleanup call");
        assert_eq!(last.0, "DELETE");
        assert_eq!(last.1, bot_channel_url("900"));
        assert!(!error.to_string().contains("Bot "));
    }

    #[test]
    fn curl_config_escapes_quotes_and_backslashes() {
        assert_eq!(curl_escape(r#"a"b\c"#), r#"a\"b\\c"#);
    }
}
