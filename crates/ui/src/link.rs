//! Opens external `http`/`https` links in the platform browser.
//!
//! The UI never builds a shell string from user input: only the two web schemes are accepted, and
//! the native hosts hand the URL as one argument to the system opener. Headless targets and hosts
//! without a browser return `false` instead of panicking, so a missing opener shows a message like
//! any other failed action.
//!
//! ```text
//! http://  https://   accepted
//! mailto:  file:      rejected
//! ```

/// Whether the UI is allowed to hand this URL to the platform opener.
pub fn is_openable(url: &str) -> bool {
    let lower = url.trim();
    (lower.starts_with("https://") || lower.starts_with("http://"))
        && lower.len() > "https://".len()
        && !lower
            .chars()
            .any(|character| character.is_control() || character == '"')
}

/// Opens the URL in the default browser.
///
/// Returns `false` when the scheme is not a web link or the platform has no opener. The caller
/// shows the failure instead of treating it as success.
pub fn open(url: &str) -> bool {
    if !is_openable(url) {
        return false;
    }
    platform_open(url.trim())
}

#[cfg(target_arch = "wasm32")]
fn platform_open(url: &str) -> bool {
    web_sys::window()
        .and_then(|window| {
            window
                .open_with_url_and_target(url, "_blank")
                .ok()
                .flatten()
        })
        .is_some()
}

#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
fn platform_open(url: &str) -> bool {
    use std::process::{Command, Stdio};
    // `rundll32` takes the URL as one argument, so a `&` or a space in the link cannot start a
    // second command the way it could through `cmd /C start`.
    Command::new("rundll32.exe")
        .arg("url.dll,FileProtocolHandler")
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .is_ok()
}

#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
fn platform_open(url: &str) -> bool {
    use std::process::{Command, Stdio};
    Command::new("open")
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .is_ok()
}

#[cfg(all(not(target_arch = "wasm32"), unix, not(target_os = "macos")))]
fn platform_open(url: &str) -> bool {
    use std::process::{Command, Stdio};
    Command::new("xdg-open")
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .is_ok()
}

#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "windows"),
    not(target_os = "macos"),
    not(unix)
))]
fn platform_open(_url: &str) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_web_links_reach_the_platform_opener() {
        assert!(is_openable("https://github.com/Strudelcode/SOCDOF"));
        assert!(is_openable("http://example.com/path?q=1"));
        for rejected in [
            "",
            "   ",
            "mailto:hello@example.com",
            "file:///C:/Windows/System32/calc.exe",
            "javascript:alert(1)",
            "https://",
            "https://exa\"mple.com",
            "https://example.com/\ncalc.exe",
        ] {
            assert!(!is_openable(rejected), "{rejected:?} must be rejected");
            assert!(!open(rejected), "{rejected:?} must not be opened");
        }
    }
}
