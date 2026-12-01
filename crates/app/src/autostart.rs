//! Native, user-scoped startup registration.
//!
//! Startup is opt-in. Invoke this service only after the user changes the corresponding setting.
//! Disabling startup removes the OS registration and never touches SOCDOF's database.

use std::{fmt, fs, io, path::{Path, PathBuf}, process::Command};

/// Supported native startup backends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform { Windows, Linux, MacOs }

impl Platform {
    /// Detect the host platform at compile time.
    pub const fn current() -> Self {
        #[cfg(target_os = "windows")] { Self::Windows }
        #[cfg(target_os = "linux")] { Self::Linux }
        #[cfg(target_os = "macos")] { Self::MacOs }
        #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
        { compile_error!("SOCDOF autostart supports Windows, Linux and macOS"); }
    }
}

/// Exact executable and arguments to launch at sign-in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutostartConfig {
    /// Product name used for the native entry.
    pub name: String,
    /// Executable path.
    pub executable: PathBuf,
    /// Arguments passed directly to the process.
    pub arguments: Vec<String>,
}

impl AutostartConfig {
    /// Create a config for the currently running executable.
    pub fn current(name: impl Into<String>, arguments: Vec<String>) -> Result<Self, AutostartError> {
        Ok(Self { name: name.into(), executable: std::env::current_exe().map_err(AutostartError::Io)?, arguments })
    }

    /// Enable or disable startup for the current user.
    pub fn set_enabled(&self, enabled: bool) -> Result<(), AutostartError> {
        set_enabled_for(Platform::current(), self, enabled)
    }
}

/// Registration and validation errors.
#[derive(Debug)]
pub enum AutostartError { Invalid(String), Io(io::Error), Command(String) }

impl fmt::Display for AutostartError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(s) => write!(f, "invalid autostart configuration: {s}"),
            Self::Io(e) => write!(f, "autostart filesystem error: {e}"),
            Self::Command(s) => write!(f, "autostart command failed: {s}"),
        }
    }
}
impl std::error::Error for AutostartError {}

fn validate(config: &AutostartConfig) -> Result<(), AutostartError> {
    if config.name.trim().is_empty()
        || config.name.chars().any(|c| matches!(c, '/' | '\\' | '\0'))
        || config.executable.as_os_str().is_empty()
        || !config.executable.is_absolute()
        || config.arguments.iter().any(|arg| arg.contains('\0'))
    {
        return Err(AutostartError::Invalid("empty or unsafe name, executable or argument".into()));
    }
    Ok(())
}

/// Render a platform-native entry without modifying the machine.
pub fn render_entry(platform: Platform, config: &AutostartConfig) -> Result<String, AutostartError> {
    validate(config)?;
    match platform {
        Platform::Windows => Ok(windows_command_line(config)),
        Platform::Linux => linux_entry(config),
        Platform::MacOs => macos_entry(config),
    }
}

/// Apply a platform registration. File-based implementations use an atomic replacement.
pub fn set_enabled_for(platform: Platform, config: &AutostartConfig, enabled: bool) -> Result<(), AutostartError> {
    validate(config)?;
    match platform {
        Platform::Windows => windows_registry(config, enabled),
        Platform::Linux => file_entry(linux_path(&config.name)?, enabled, &linux_entry(config)?),
        Platform::MacOs => file_entry(macos_path(&config.name)?, enabled, &macos_entry(config)?),
    }
}

fn windows_command_line(config: &AutostartConfig) -> String {
    let mut args = vec![config.executable.to_string_lossy().into_owned()];
    args.extend(config.arguments.iter().cloned());
    args.iter().map(|arg| windows_quote(arg)).collect::<Vec<_>>().join(" ")
}

/// Quote a Windows process argument, preserving embedded quotes and trailing slashes.
fn windows_quote(value: &str) -> String {
    let mut output = String::from("\"");
    let mut slashes = 0usize;
    for ch in value.chars() {
        match ch {
            '\\' => slashes += 1,
            '"' => { output.push_str(&"\\".repeat(slashes * 2 + 1)); output.push('"'); slashes = 0; }
            _ => { output.push_str(&"\\".repeat(slashes)); slashes = 0; output.push(ch); }
        }
    }
    output.push_str(&"\\".repeat(slashes * 2));
    output.push('"');
    output
}

fn linux_entry(config: &AutostartConfig) -> Result<String, AutostartError> {
    let mut args = vec![config.executable.to_string_lossy().into_owned()];
    args.extend(config.arguments.iter().cloned());
    let exec = args.iter().map(|arg| desktop_arg(arg)).collect::<Result<Vec<_>, _>>()?.join(" ");
    Ok(format!("[Desktop Entry]\nType=Application\nVersion=1.0\nName={}\nExec={}\nTerminal=false\nX-GNOME-Autostart-enabled=true\n", desktop_value(&config.name), exec))
}

fn desktop_value(value: &str) -> String {
    value.replace('\\', "\\\\").replace('\n', "\\n").replace('\r', "")
}

fn desktop_arg(value: &str) -> Result<String, AutostartError> {
    if value.chars().any(|ch| matches!(ch, '\0' | '\n' | '\r')) {
        return Err(AutostartError::Invalid("desktop arguments cannot contain control lines".into()));
    }
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '\\' | '"' | ' { out.push('\\'); out.push(ch); }
            '%' => out.push_str("%%"),
            _ => out.push(ch),
        }
    }
    out.push('"');
    Ok(out)
}

fn macos_entry(config: &AutostartConfig) -> Result<String, AutostartError> {
    let label = xml_escape(&format!("com.strudelcode.{}", config.name.to_ascii_lowercase()));
    let mut args = vec![config.executable.to_string_lossy().into_owned()];
    args.extend(config.arguments.iter().cloned());
    let array = args.iter().map(|arg| format!("<string>{}</string>", xml_escape(arg))).collect::<String>();
    Ok(format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<plist version=\"1.0\"><dict>\n<key>Label</key><string>{label}</string>\n<key>ProgramArguments</key><array>{array}</array>\n<key>RunAtLoad</key><true/>\n</dict></plist>\n"))
}

fn xml_escape(value: &str) -> String {
    value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;")
}

fn safe_name(value: &str) -> String {
    value.chars().map(|ch| if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' { ch.to_ascii_lowercase() } else { '-' }).collect()
}

fn linux_path(name: &str) -> Result<PathBuf, AutostartError> {
    let root = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .ok_or_else(|| AutostartError::Invalid("user config directory is unavailable".into()))?;
    Ok(root.join("autostart").join(format!("{}.desktop", safe_name(name))))
}

fn macos_path(name: &str) -> Result<PathBuf, AutostartError> {
    let home = std::env::var_os("HOME").map(PathBuf::from)
        .ok_or_else(|| AutostartError::Invalid("user home directory is unavailable".into()))?;
    Ok(home.join("Library/LaunchAgents").join(format!("com.strudelcode.{}.plist", safe_name(name))))
}

fn file_entry(path: PathBuf, enabled: bool, content: &str) -> Result<(), AutostartError> {
    if !enabled {
        return match fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(AutostartError::Io(e)),
        };
    }
    let parent = path.parent().ok_or_else(|| AutostartError::Invalid("startup path has no parent".into()))?;
    fs::create_dir_all(parent).map_err(AutostartError::Io)?;
    let temp = path.with_extension(format!("tmp-{}-{}", std::process::id(), uuid::Uuid::new_v4()));
    fs::write(&temp, content).map_err(AutostartError::Io)?;
    fs::rename(&temp, &path).map_err(|error| {
        let _ = fs::remove_file(&temp);
        AutostartError::Io(error)
    })
}

fn windows_registry(config: &AutostartConfig, enabled: bool) -> Result<(), AutostartError> {
    const KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
    let mut command = Command::new("reg.exe");
    if enabled {
        command.args(["add", KEY, "/v"]);
        command.arg(&config.name).args(["/t", "REG_SZ", "/d"]);
        command.arg(windows_command_line(config)).arg("/f");
    } else {
        command.args(["delete", KEY, "/v"]);
        command.arg(&config.name).arg("/f");
    }
    let output = command.output().map_err(AutostartError::Io)?;
    if output.status.success() {
        return Ok(());
    }
    // reg.exe exits with code 1 when the value is absent. Disabling startup must be
    // idempotent, including on a first launch with the preference switched off.
    if !enabled && output.status.code() == Some(1) {
        return Ok(());
    }
    Err(AutostartError::Command(
        String::from_utf8_lossy(&output.stderr).trim().to_string(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> AutostartConfig {
        AutostartConfig {
            name: "SOCDOF".into(),
            executable: std::env::current_exe().expect("test process has an absolute executable path"),
            arguments: vec!["--minimized".into(), "folder with spaces".into()],
        }
    }

    #[test]
    fn windows_quoting_handles_spaces_quotes_and_trailing_slashes() {
        let quoted = windows_quote("folder with spaces\\");
        assert!(quoted.starts_with('"') && quoted.ends_with('"'));
        assert!(quoted.contains("folder with spaces"));
        assert_eq!(windows_quote("a\"b"), "\"a\\\"b\"");
    }

    #[test]
    fn linux_entry_quotes_paths_and_preserves_opt_in_marker() {
        let text = render_entry(Platform::Linux, &config()).unwrap();
        assert!(text.contains("Exec="));
        assert!(text.contains("X-GNOME-Autostart-enabled=true"));
        assert!(text.contains("folder with spaces"));
    }

    #[test]
    fn linux_field_codes_and_metacharacters_are_escaped() {
        let rendered = desktop_arg("100% $HOME").unwrap();
        assert!(rendered.contains("100%%"));
        assert!(rendered.contains('\\'));
        assert!(rendered.contains("$HOME"));
    }

    #[test]
    fn launch_agent_xml_escapes_values() {
        let mut value = config();
        value.arguments = vec!["<&\"".into()];
        let text = render_entry(Platform::MacOs, &value).unwrap();
        assert!(text.contains("&lt;&amp;&quot;"));
        assert!(text.contains("<key>RunAtLoad</key><true/>"));
    }

    #[test]
    fn invalid_names_and_control_lines_are_rejected() {
        let mut value = config();
        value.name = "../startup".into();
        assert!(render_entry(Platform::Linux, &value).is_err());
        value.name = "SOCDOF".into();
        value.arguments = vec!["bad\nline".into()];
        assert!(render_entry(Platform::Linux, &value).is_err());
    }
}
 | '`' => { out.push('\\'); out.push(ch); }
            '%' => out.push_str("%%"),
            _ => out.push(ch),
        }
    }
    out.push('"');
    Ok(out)
}

fn macos_entry(config: &AutostartConfig) -> Result<String, AutostartError> {
    let label = xml_escape(&format!("com.strudelcode.{}", config.name.to_ascii_lowercase()));
    let mut args = vec![config.executable.to_string_lossy().into_owned()];
    args.extend(config.arguments.iter().cloned());
    let array = args.iter().map(|arg| format!("<string>{}</string>", xml_escape(arg))).collect::<String>();
    Ok(format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<plist version=\"1.0\"><dict>\n<key>Label</key><string>{label}</string>\n<key>ProgramArguments</key><array>{array}</array>\n<key>RunAtLoad</key><true/>\n</dict></plist>\n"))
}

fn xml_escape(value: &str) -> String {
    value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;")
}

fn safe_name(value: &str) -> String {
    value.chars().map(|ch| if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' { ch.to_ascii_lowercase() } else { '-' }).collect()
}

fn linux_path(name: &str) -> Result<PathBuf, AutostartError> {
    let root = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .ok_or_else(|| AutostartError::Invalid("user config directory is unavailable".into()))?;
    Ok(root.join("autostart").join(format!("{}.desktop", safe_name(name))))
}

fn macos_path(name: &str) -> Result<PathBuf, AutostartError> {
    let home = std::env::var_os("HOME").map(PathBuf::from)
        .ok_or_else(|| AutostartError::Invalid("user home directory is unavailable".into()))?;
    Ok(home.join("Library/LaunchAgents").join(format!("com.strudelcode.{}.plist", safe_name(name))))
}

fn file_entry(path: PathBuf, enabled: bool, content: &str) -> Result<(), AutostartError> {
    if !enabled {
        return match fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(AutostartError::Io(e)),
        };
    }
    let parent = path.parent().ok_or_else(|| AutostartError::Invalid("startup path has no parent".into()))?;
    fs::create_dir_all(parent).map_err(AutostartError::Io)?;
    let temp = path.with_extension(format!("tmp-{}", std::process::id()));
    fs::write(&temp, content).map_err(AutostartError::Io)?;
    fs::rename(&temp, &path).map_err(|error| {
        let _ = fs::remove_file(&temp);
        AutostartError::Io(error)
    })
}

fn windows_registry(config: &AutostartConfig, enabled: bool) -> Result<(), AutostartError> {
    const KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
    let mut command = Command::new("reg.exe");
    if enabled {
        command.args(["add", KEY, "/v"]); command.arg(&config.name).args(["/t", "REG_SZ", "/d"]);
        command.arg(windows_command_line(config)).arg("/f");
    } else {
        command.args(["delete", KEY, "/v"]); command.arg(&config.name).arg("/f");
    }
    let output = command.output().map_err(AutostartError::Io)?;
    if output.status.success() { return Ok(()); }
    Err(AutostartError::Command(String::from_utf8_lossy(&output.stderr).trim().to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> AutostartConfig {
        AutostartConfig {
            name: "SOCDOF".into(),
            executable: std::env::current_exe().expect("test process has an absolute executable path"),
            arguments: vec!["--minimized".into(), "folder with spaces".into()],
        }
    }

    #[test]
    fn windows_quoting_handles_spaces_quotes_and_trailing_slashes() {
        let quoted = windows_quote("folder with spaces\\");
        assert!(quoted.starts_with('"') && quoted.ends_with('"'));
        assert!(quoted.contains("folder with spaces"));
        assert_eq!(windows_quote("a\"b"), "\"a\\\"b\"");
    }

    #[test]
    fn linux_entry_quotes_paths_and_preserves_opt_in_marker() {
        let text = render_entry(Platform::Linux, &config()).unwrap();
        assert!(text.contains("Exec="));
        assert!(text.contains("X-GNOME-Autostart-enabled=true"));
        assert!(text.contains("folder with spaces"));
    }

    #[test]
    fn linux_field_codes_and_metacharacters_are_escaped() {
        let rendered = desktop_arg("100% $HOME").unwrap();
        assert!(rendered.contains("100%%"));
        assert!(rendered.contains('\\'));
        assert!(rendered.contains("$HOME"));
    }

    #[test]
    fn launch_agent_xml_escapes_values() {
        let mut value = config();
        value.arguments = vec!["<&\"".into()];
        let text = render_entry(Platform::MacOs, &value).unwrap();
        assert!(text.contains("&lt;&amp;&quot;"));
        assert!(text.contains("<key>RunAtLoad</key><true/>"));
    }

    #[test]
    fn invalid_names_and_control_lines_are_rejected() {
        let mut value = config();
        value.name = "../startup".into();
        assert!(render_entry(Platform::Linux, &value).is_err());
        value.name = "SOCDOF".into();
        value.arguments = vec!["bad\nline".into()];
        assert!(render_entry(Platform::Linux, &value).is_err());
    }
    #[test]
    fn file_registration_is_atomic_repeatable_and_removable() {
        let root = std::env::temp_dir().join(format!("socdof-autostart-test-{}", uuid::Uuid::new_v4()));
        let target = root.join("config/autostart/socdof.desktop");
        let first = "[Desktop Entry]\\nName=SOCDOF\\n";
        let second = "[Desktop Entry]\\nName=SOCDOF Updated\\n";

        file_entry(target.clone(), true, first).expect("create startup entry");
        assert_eq!(fs::read_to_string(&target).expect("read entry"), first);
        file_entry(target.clone(), true, second).expect("replace startup entry");
        assert_eq!(fs::read_to_string(&target).expect("read replaced entry"), second);
        file_entry(target.clone(), false, "").expect("remove startup entry");
        file_entry(target.clone(), false, "").expect("missing entry is harmless");
        assert!(!target.exists());
        fs::remove_dir_all(root).expect("remove isolated test directory");
    }

    #[test]
    fn failed_file_registration_does_not_replace_a_parent_file() {
        let root = std::env::temp_dir().join(format!("socdof-autostart-blocker-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&root).expect("create isolated test directory");
        let parent_file = root.join("not-a-directory");
        fs::write(&parent_file, "keep").expect("create blocker");
        let target = parent_file.join("entry.desktop");
        assert!(file_entry(target, true, "content").is_err());
        assert_eq!(fs::read_to_string(&parent_file).expect("read blocker"), "keep");
        fs::remove_dir_all(root).expect("remove isolated test directory");
    }

    #[test]
    fn windows_command_line_keeps_executable_and_each_argument_separate() {
        let mut value = config();
        value.arguments = vec!["--profile".into(), "Company Files".into(), "quote\\"name".into()];
        let command = windows_command_line(&value);
        assert!(command.starts_with('"'));
        assert!(command.contains("\\"Company Files\\""));
        assert!(command.contains("quote"));
        assert!(command.contains("\\\\\"name"));
    }

    #[test]
    fn executable_must_be_absolute_and_name_must_be_a_single_identity() {
        let mut value = config();
        value.executable = PathBuf::from("socdof.exe");
        assert!(render_entry(Platform::Windows, &value).is_err());
        value.executable = std::env::current_exe().expect("absolute executable");
        value.name = "SOCDOF\\\\profile".into();
        assert!(render_entry(Platform::MacOs, &value).is_err());
    }

}
