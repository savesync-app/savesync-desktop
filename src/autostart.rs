//! "Start with my computer": a per-user autostart entry that launches SaveSync hidden in the tray.

use std::path::PathBuf;

fn exe() -> std::io::Result<PathBuf> {
    std::env::current_exe()
}

#[cfg(target_os = "linux")]
fn entry() -> Option<PathBuf> {
    Some(dirs::config_dir()?.join("autostart").join("savesync.desktop"))
}

#[cfg(target_os = "linux")]
pub fn is_enabled() -> bool {
    entry().is_some_and(|p| p.exists())
}

#[cfg(target_os = "linux")]
pub fn set(on: bool) -> std::io::Result<()> {
    let Some(path) = entry() else { return Ok(()) };
    if !on {
        let _ = std::fs::remove_file(path);
        return Ok(());
    }
    std::fs::create_dir_all(path.parent().unwrap())?;
    let text = format!(
        "[Desktop Entry]\nType=Application\nName=SaveSync\nComment=Cloud saves for every launcher and emulator\nExec=\"{}\" --minimized\nIcon=app.savesync.SaveSync\nX-GNOME-Autostart-enabled=true\n",
        exe()?.display()
    );
    std::fs::write(path, text)
}

#[cfg(target_os = "macos")]
fn entry() -> Option<PathBuf> {
    Some(dirs::home_dir()?.join("Library/LaunchAgents/app.savesync.desktop.plist"))
}

#[cfg(target_os = "macos")]
pub fn is_enabled() -> bool {
    entry().is_some_and(|p| p.exists())
}

#[cfg(target_os = "macos")]
pub fn set(on: bool) -> std::io::Result<()> {
    let Some(path) = entry() else { return Ok(()) };
    if !on {
        let _ = std::fs::remove_file(path);
        return Ok(());
    }
    std::fs::create_dir_all(path.parent().unwrap())?;
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>Label</key><string>app.savesync.desktop</string>
<key>ProgramArguments</key><array><string>{}</string><string>--minimized</string></array>
<key>RunAtLoad</key><true/>
</dict></plist>
"#,
        exe()?.display()
    );
    std::fs::write(path, text)
}

#[cfg(windows)]
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

#[cfg(windows)]
pub fn is_enabled() -> bool {
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(RUN_KEY)
        .and_then(|k| k.get_value::<String, _>("SaveSync"))
        .is_ok()
}

#[cfg(windows)]
pub fn set(on: bool) -> std::io::Result<()> {
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};
    let (key, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(RUN_KEY)?;
    if on {
        key.set_value("SaveSync", &format!("\"{}\" --minimized", exe()?.display()))
    } else {
        let _ = key.delete_value("SaveSync");
        Ok(())
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
pub fn is_enabled() -> bool {
    false
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
pub fn set(_: bool) -> std::io::Result<()> {
    Ok(())
}
