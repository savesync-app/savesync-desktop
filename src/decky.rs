//! SaveSync in Game Mode: the plugin for Decky Loader on a Steam Deck or another handheld. This
//! finds it, looks for a new version and installs it.
//!
//! Decky keeps plugins in `~/homebrew/plugins`, a folder only root may change. So the app downloads
//! the plugin as the user, checks its SHA-256 and hands it to `decky_install.sh`, which runs as root
//! through pkexec (one password prompt) and checks it again before it puts it in place. Downloads
//! come only from the releases of savesync-app/savesync-decky.

use crate::i18n::t;
use anyhow::{anyhow, bail, Context, Result};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::time::Duration;

const RELEASES: &str = "https://api.github.com/repos/savesync-app/savesync-decky/releases/latest";
const DOWNLOADS: &str = "https://github.com/savesync-app/savesync-decky/releases/download/";
const ASSET: &str = "SaveSync-decky.zip";
const INSTALL_SH: &str = include_str!("decky_install.sh");
pub const CHECK_EVERY: Duration = Duration::from_secs(6 * 3600);

#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub version: String,
    pub url: String,
    pub sha256: String,
}

/// What the Settings page shows about the plugin.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Decky {
    pub plugins: PathBuf,
    /// The installed version, if it is installed.
    pub installed: Option<String>,
    pub latest: Option<Release>,
    pub checking: bool,
    pub installing: bool,
    pub error: Option<String>,
    pub checked_at: Option<std::time::Instant>,
}

impl Decky {
    pub fn update(&self) -> Option<&Release> {
        let (installed, latest) = (self.installed.as_deref()?, self.latest.as_ref()?);
        newer(&latest.version, installed).then_some(latest)
    }
}

/// Decky's plugin folder, when Decky Loader is installed.
pub fn plugins_dir() -> Option<PathBuf> {
    if !cfg!(target_os = "linux") {
        return None;
    }
    let dir = dirs::home_dir()?.join("homebrew").join("plugins");
    dir.is_dir().then_some(dir)
}

fn json(path: &Path) -> Option<serde_json::Value> {
    serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()
}

/// The version of the SaveSync plugin in `plugins`, if it is there.
pub fn installed(plugins: &Path) -> Option<String> {
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(plugins).ok()?.flatten().map(|e| e.path()).collect();
    dirs.sort();
    let dir = dirs.into_iter().find(|d| json(&d.join("plugin.json")).is_some_and(|j| j["name"] == "SaveSync"))?;
    let version = json(&dir.join("package.json")).and_then(|j| j["version"].as_str().map(str::to_string));
    Some(version.unwrap_or_else(|| "0.0.0".into()))
}

/// "v1.10.2" → (1, 10, 2). Parts that are not numbers count as 0.
pub fn version_key(v: &str) -> (u64, u64, u64) {
    let v = v.trim().trim_start_matches(['v', 'V']);
    let mut parts = v.split('-').next().unwrap_or("").split('.').map(|p| p.parse().unwrap_or(0));
    (parts.next().unwrap_or(0), parts.next().unwrap_or(0), parts.next().unwrap_or(0))
}

pub fn newer(a: &str, b: &str) -> bool {
    version_key(a) > version_key(b)
}

fn http() -> Result<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .user_agent(concat!("SaveSync-desktop/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(300))
        .build()?)
}

pub async fn latest() -> Result<Release> {
    let text = http()?
        .get(RELEASES)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|_| anyhow!("{}", t("GitHub is not reachable")))?
        .error_for_status()?
        .text()
        .await?;
    parse_release(&text)
}

/// The newest release from GitHub's answer: its version, the zip and the SHA-256 GitHub keeps for it.
pub fn parse_release(text: &str) -> Result<Release> {
    let v: serde_json::Value = serde_json::from_str(text)?;
    if v["draft"] == true || v["prerelease"] == true {
        bail!("{}", t("there is no release yet"));
    }
    let tag = v["tag_name"].as_str().ok_or_else(|| anyhow!("{}", t("there is no release yet")))?;
    let asset = v["assets"]
        .as_array()
        .and_then(|a| a.iter().find(|x| x["name"] == ASSET))
        .with_context(|| format!("the release has no {ASSET}"))?;
    let url = asset["browser_download_url"].as_str().unwrap_or_default();
    if !url.starts_with(DOWNLOADS) {
        bail!("{}", t("the release links somewhere else"));
    }
    let sha = asset["digest"]
        .as_str()
        .and_then(|d| d.strip_prefix("sha256:"))
        .filter(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or_else(|| anyhow!("{}", t("the release has no checksum")))?;
    Ok(Release { version: tag.trim_start_matches(['v', 'V']).to_string(), url: url.to_string(), sha256: sha.to_ascii_lowercase() })
}

/// Downloads the plugin, checks it and installs it. Asks for the password once.
pub async fn install(release: &Release, plugins: &Path) -> Result<()> {
    let data = http()?.get(&release.url).send().await.map_err(|_| anyhow!("{}", t("GitHub is not reachable")))?.error_for_status()?.bytes().await?;
    let sha: String = Sha256::digest(&data).iter().map(|b| format!("{b:02x}")).collect();
    if sha != release.sha256 {
        bail!("{}", t("The download is damaged. Try again."));
    }
    let dir = dirs::cache_dir().context("no cache folder")?.join("savesync");
    std::fs::create_dir_all(&dir)?;
    let zip = dir.join(ASSET);
    std::fs::write(&zip, &data)?;
    let (zip2, plugins) = (zip.clone(), plugins.to_path_buf());
    let result = tokio::task::spawn_blocking(move || run_as_root(&zip2, &sha, &plugins)).await?;
    let _ = std::fs::remove_file(&zip);
    result
}

fn user() -> Result<String> {
    if let Some(u) = std::env::var("USER").ok().filter(|u| !u.is_empty()) {
        return Ok(u);
    }
    let out = std::process::Command::new("id").arg("-un").output()?;
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn run_as_root(zip: &Path, sha: &str, plugins: &Path) -> Result<()> {
    let out = std::process::Command::new("pkexec")
        .args(["/bin/sh", "-c", INSTALL_SH, "savesync-decky-install"])
        .arg(zip)
        .arg(sha)
        .arg(plugins)
        .arg(user()?)
        .output();
    let out = match out {
        Ok(o) => o,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => bail!("{}", t("pkexec is missing, so SaveSync cannot ask for your password.")),
        Err(e) => return Err(e.into()),
    };
    let err = String::from_utf8_lossy(&out.stderr);
    let last = err.lines().map(str::trim).rfind(|l| !l.is_empty());
    // pkexec: 126 = the password window was closed, 127 = no permission. The script itself only
    // ever fails with 1 and says why.
    match (out.status.code(), last) {
        (Some(0), _) => Ok(()),
        (Some(126), _) => bail!("{}", t("Not installed: the password window was closed.")),
        (Some(127), _) => bail!(
            "{}",
            t("Not installed: SaveSync did not get the permission. Check your password. A Steam Deck has none at first: set one with passwd in Konsole.")
        ),
        (_, Some(line)) => bail!("{line}"),
        (_, None) => bail!("{}", t("The plugin could not be installed.")),
    }
}

#[cfg(test)]
mod tests;
