//! "Start with the system": the sintoniad user service plus the tray app's
//! XDG autostart entry. Both are per-user; nothing needs root.

use std::path::PathBuf;
use std::process::Command;

use anyhow::{Context, Result, bail};

const SERVICE: &str = "sintoniad.service";

fn autostart_file() -> PathBuf {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from(".config"));
    config.join("autostart").join("sintonia-gui.desktop")
}

/// The tray app next to the running binary, else whatever is on PATH.
fn gui_command() -> String {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|d| d.join("sintonia-gui")))
        .filter(|p| p.exists())
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| "sintonia-gui".into())
}

fn service_enabled() -> bool {
    Command::new("systemctl")
        .args(["--user", "is-enabled", SERVICE])
        .output()
        .is_ok_and(|o| String::from_utf8_lossy(&o.stdout).trim() == "enabled")
}

/// True when both the service and the tray app start at login.
pub fn is_enabled() -> bool {
    service_enabled() && autostart_file().exists()
}

/// `hidden`: the tray app starts with its window hidden.
pub fn set(on: bool, hidden: bool) -> Result<()> {
    let verb = if on { "enable" } else { "disable" };
    let out = Command::new("systemctl")
        .args(["--user", verb, SERVICE])
        .output()
        .context("running systemctl --user")?;
    if !out.status.success() {
        bail!(
            "systemctl --user {verb} {SERVICE}: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    let file = autostart_file();
    if on {
        std::fs::create_dir_all(file.parent().expect("has a parent"))?;
        let entry = format!(
            "[Desktop Entry]\nType=Application\nName=Sintonia (tray)\nExec={}{}\nIcon=audio-headset\nTerminal=false\nX-GNOME-Autostart-enabled=true\nNoDisplay=true\n",
            gui_command(),
            if hidden { " --hidden" } else { "" }
        );
        std::fs::write(&file, entry).with_context(|| format!("writing {}", file.display()))?;
    } else if file.exists() {
        std::fs::remove_file(&file).with_context(|| format!("removing {}", file.display()))?;
    }
    Ok(())
}

/// Start the service now, or restart it if it is stuck (it stays enabled or disabled as it was).
pub fn start_service() -> Result<()> {
    let out = Command::new("systemctl")
        .args(["--user", "restart", SERVICE])
        .output()
        .context("running systemctl --user")?;
    if !out.status.success() {
        bail!("{}", String::from_utf8_lossy(&out.stderr).trim());
    }
    Ok(())
}
