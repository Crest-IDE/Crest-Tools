use anyhow::{bail, Context, Result};
use std::env;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Output, Stdio};

fn command_exists(cmd: &str) -> bool {
    if let Ok(paths) = env::var("PATH") {
        for path in env::split_paths(&paths) {
            let full_path = Path::new(&path).join(cmd);
            if full_path.is_file() {
                return true;
            }
        }
    }
    false
}

fn find_login_void_script() -> Option<PathBuf> {
    if let Ok(home) = env::var("HOME") {
        let script = PathBuf::from(home).join("login-void.sh");
        if script.is_file() {
            return Some(script);
        }
    }
    None
}

fn shell_escape(arg: &str) -> String {
    if arg
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'/' | b':' | b'+' | b'='))
    {
        return arg.to_string();
    }
    format!("'{}'", arg.replace('\'', "'\\''"))
}

/// Split a Void package-version string (e.g. "htop-3.5.3_1") into (name, version).
pub fn split_pkg_version(raw: &str) -> (&str, &str) {
    let bytes = raw.as_bytes();
    for i in (1..bytes.len()).rev() {
        if bytes[i - 1] == b'-' && bytes[i].is_ascii_digit() {
            return (&raw[..i - 1], &raw[i..]);
        }
    }
    (raw, "unknown")
}

#[derive(Debug, Clone)]
pub struct PlannedXbpsOp {
    pub name: String,
    pub version: String,
    pub action: String,
    pub installed_size: u64,
    pub download_size: u64,
}

/// Parse output lines from `xbps-install -n` or `xbps-remove -n`.
/// Format: `<pkgver> <action> <arch> <repo> <installed_size> <download_size>`
pub fn parse_xbps_dry_run(stdout: &str) -> Vec<PlannedXbpsOp> {
    let mut ops = Vec::new();
    for line in stdout.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 2 {
            continue;
        }
        let (name, version) = split_pkg_version(parts[0]);
        let action = parts[1].to_string();
        let installed_size = parts
            .get(4)
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0);
        let download_size = parts
            .get(5)
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0);

        ops.push(PlannedXbpsOp {
            name: name.to_string(),
            version: version.to_string(),
            action,
            installed_size,
            download_size,
        });
    }
    ops
}

#[derive(Debug, Clone)]
pub enum XbpsBackend {
    Native,
    LoginScript(PathBuf),
    ProotDistro(String),
}

impl XbpsBackend {
    pub fn detect() -> Result<Self> {
        // 1. Check if native xbps-install exists in PATH (inside Void Linux)
        if command_exists("xbps-install") {
            return Ok(XbpsBackend::Native);
        }

        // 2. Check for ~/login-void.sh (Termux -> Void rootfs proot wrapper)
        if let Some(script) = find_login_void_script() {
            return Ok(XbpsBackend::LoginScript(script));
        }

        // 3. Fallback check for proot-distro void
        if command_exists("proot-distro") {
            return Ok(XbpsBackend::ProotDistro("void".to_string()));
        }

        bail!(
            "Neither 'xbps-install', '~/login-void.sh', nor 'proot-distro' found! \
             Ensure you are in Void Linux or have Void rootfs configured."
        );
    }

    pub fn prepare_cmd(&self, tool: &str, args: &[&str]) -> Command {
        match self {
            XbpsBackend::Native => {
                let mut cmd = Command::new(tool);
                cmd.args(args);
                cmd
            }
            XbpsBackend::LoginScript(script) => {
                let mut full_cmd = String::from(tool);
                for arg in args {
                    full_cmd.push(' ');
                    full_cmd.push_str(&shell_escape(arg));
                }
                let mut cmd = Command::new("sh");
                cmd.arg(script).arg("-c").arg(full_cmd);
                cmd
            }
            XbpsBackend::ProotDistro(container) => {
                let mut cmd = Command::new("proot-distro");
                cmd.args(["login", container.as_str(), "--", tool]);
                cmd.args(args);
                cmd
            }
        }
    }

    pub fn execute_output(&self, tool: &str, args: &[&str]) -> Result<Output> {
        let mut cmd = self.prepare_cmd(tool, args);
        cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
        let output = cmd
            .output()
            .with_context(|| format!("Failed to execute {} command", tool))?;
        Ok(output)
    }

    pub fn execute_interactive(&self, tool: &str, args: &[&str]) -> Result<ExitStatus> {
        let mut cmd = self.prepare_cmd(tool, args);
        cmd.stdin(Stdio::inherit())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit());
        let status = cmd
            .status()
            .with_context(|| format!("Failed to run {} command", tool))?;
        Ok(status)
    }
}
