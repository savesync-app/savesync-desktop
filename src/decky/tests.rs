use super::*;

const RELEASE: &str = r#"{
  "tag_name": "v0.3.0", "draft": false, "prerelease": false,
  "assets": [
    { "name": "SaveSync-decky.zip",
      "browser_download_url": "https://github.com/savesync-app/savesync-decky/releases/download/v0.3.0/SaveSync-decky.zip",
      "digest": "sha256:AB0000000000000000000000000000000000000000000000000000000000000f" }
  ]
}"#;

#[test]
fn versions_compare_as_numbers() {
    assert!(newer("0.10.0", "v0.9.9"));
    assert!(!newer("0.3.0", "0.3.0"));
    assert_eq!(version_key("v1.2-rc1"), (1, 2, 0));
}

#[test]
fn a_release_is_read() {
    let r = parse_release(RELEASE).unwrap();
    assert_eq!(r.version, "0.3.0");
    assert!(r.url.ends_with("/v0.3.0/SaveSync-decky.zip"));
    assert_eq!(r.sha256, format!("ab{}f", "0".repeat(61)));
}

#[test]
fn a_release_without_checksum_or_from_elsewhere_is_refused() {
    let no_sum = RELEASE.replace(r#""digest": "sha256:AB0000000000000000000000000000000000000000000000000000000000000f""#, r#""digest": null"#);
    assert!(parse_release(&no_sum).unwrap_err().to_string().contains("checksum"));
    let elsewhere = RELEASE.replace("github.com/savesync-app/savesync-decky", "example.com/savesync-decky");
    assert!(parse_release(&elsewhere).is_err());
    let pre = RELEASE.replace(r#""prerelease": false"#, r#""prerelease": true"#);
    assert!(parse_release(&pre).is_err());
}

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("savesync-decky-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn plugin(dir: &Path, name: &str, version: &str) {
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join("plugin.json"), format!(r#"{{"name": "{name}", "flags": []}}"#)).unwrap();
    std::fs::write(dir.join("package.json"), format!(r#"{{"version": "{version}"}}"#)).unwrap();
}

#[test]
fn the_installed_plugin_is_found_in_any_folder() {
    let plugins = temp("found");
    plugin(&plugins.join("CSS Loader"), "CSS Loader", "2.0.0");
    assert_eq!(installed(&plugins), None);
    plugin(&plugins.join("SaveSync-decky"), "SaveSync", "0.2.1");
    assert_eq!(installed(&plugins).as_deref(), Some("0.2.1"));
    let _ = std::fs::remove_dir_all(plugins);
}

#[test]
fn an_update_is_only_offered_when_newer() {
    let mut d = Decky { installed: Some("0.2.0".into()), latest: parse_release(RELEASE).ok(), ..Default::default() };
    assert_eq!(d.update().map(|r| r.version.as_str()), Some("0.3.0"));
    d.installed = Some("0.3.0".into());
    assert!(d.update().is_none());
    d.installed = None;
    assert!(d.update().is_none(), "not installed: that is an install, not an update");
}

// ---- the root script, in a user namespace where this user is root ----------------------------------

#[cfg(target_os = "linux")]
/// Runs `decky_install.sh` as "root" with `/root` on a tmpfs, `systemctl` faked. None when this
/// machine cannot make user namespaces.
fn run_script(setup: &str, zip: &Path, sha: &str) -> Option<(bool, String)> {
    let dir = zip.parent().unwrap();
    let bin = dir.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::write(bin.join("systemctl"), "#!/bin/sh\necho \"systemctl $*\" >> /root/calls\n").unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(bin.join("systemctl"), std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::write(dir.join("install.sh"), INSTALL_SH).unwrap();
    let script = r#"
mount -t tmpfs none /root && mkdir -p /root/homebrew/plugins && SETUP
PATH=BIN:$PATH sh DIR/install.sh ZIP SHA /root/homebrew/plugins root; code=$?
cd /root/homebrew/plugins
for f in */package.json; do [ -f "$f" ] && printf './%s ' "$f" && cat "$f" && echo; done
for f in */main.py; do [ -f "$f" ] && stat -c 'mode %a %n' "$f"; done
ls -A; cat /root/calls 2>/dev/null; exit $code
"#
    .replace("SETUP", setup)
    .replace("BIN", &bin.display().to_string())
    .replace("DIR", &dir.display().to_string())
    .replace("ZIP", &zip.display().to_string())
    .replace("SHA", sha);
    let out = std::process::Command::new("unshare").args(["-rm", "sh", "-c", &script]).output().ok()?;
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    if text.contains("unshare:") || text.contains("mount:") {
        return None;
    }
    Some((out.status.success(), text))
}

#[cfg(target_os = "linux")]
/// A plugin zip like the release has, made with Python's zipfile.
fn make_zip(dir: &Path, version: &str, flags: &str) -> Option<(PathBuf, String)> {
    let src = dir.join("src").join("SaveSync");
    for d in ["dist", "bin"] {
        std::fs::create_dir_all(src.join(d)).unwrap();
    }
    std::fs::write(src.join("plugin.json"), format!(r#"{{"name": "SaveSync", "flags": [{flags}]}}"#)).unwrap();
    std::fs::write(src.join("package.json"), format!(r#"{{"version": "{version}"}}"#)).unwrap();
    for f in ["main.py", "dist/index.js", "bin/savesync"] {
        std::fs::write(src.join(f), "").unwrap();
    }
    let zip = dir.join("SaveSync-decky.zip");
    let ok = std::process::Command::new("python3")
        .args(["-I", "-m", "zipfile", "-c"])
        .arg(&zip)
        .arg(&src)
        .status()
        .ok()?
        .success();
    let sha: String = Sha256::digest(std::fs::read(&zip).ok()?).iter().map(|b| format!("{b:02x}")).collect();
    ok.then_some((zip, sha))
}

#[cfg(target_os = "linux")]
#[test]
fn the_root_script_installs_updates_and_keeps_the_old_one_on_failure() {
    let dir = temp("script");
    let Some((zip, sha)) = make_zip(&dir, "0.3.0", "") else { return eprintln!("skipped: no python3") };
    let old = "mkdir -p /root/homebrew/plugins/SaveSync-decky && echo '{\"name\": \"SaveSync\"}' > /root/homebrew/plugins/SaveSync-decky/plugin.json && echo '{\"version\": \"0.2.0\"}' > /root/homebrew/plugins/SaveSync-decky/package.json";

    // A fresh install.
    let Some((ok, out)) = run_script("true", &zip, &sha) else { return eprintln!("skipped: no user namespaces") };
    assert!(ok, "{out}");
    assert!(out.contains("./SaveSync/package.json {\"version\": \"0.3.0\"}"), "{out}");

    // An update keeps the folder name, and Decky is stopped and started again.
    let (ok, out) = run_script(old, &zip, &sha).unwrap();
    assert!(ok, "{out}");
    assert!(out.contains("./SaveSync-decky/package.json {\"version\": \"0.3.0\"}"), "{out}");
    assert!(!out.contains(".SaveSync.old") && !out.contains(".SaveSync.new"), "{out}");
    assert!(out.contains("systemctl stop plugin_loader\nsystemctl start plugin_loader"), "{out}");

    // A damaged download changes nothing.
    let (ok, out) = run_script(old, &zip, &"0".repeat(64)).unwrap();
    assert!(!ok && out.contains("damaged"), "{out}");
    assert!(out.contains("./SaveSync-decky/package.json {\"version\": \"0.2.0\"}"), "{out}");
    assert!(!out.contains("systemctl stop"), "Decky keeps running: {out}");

    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(target_os = "linux")]
#[test]
fn the_root_script_refuses_a_plugin_that_asks_for_root() {
    let dir = temp("root");
    let Some((zip, sha)) = make_zip(&dir, "0.3.0", "\"root\"") else { return eprintln!("skipped: no python3") };
    let Some((ok, out)) = run_script("true", &zip, &sha) else { return eprintln!("skipped: no user namespaces") };
    assert!(!ok && out.contains("asks for root"), "{out}");
    assert!(!out.contains("package.json"), "nothing installed: {out}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(target_os = "linux")]
#[test]
fn the_root_script_does_not_follow_a_linked_homebrew_folder() {
    let dir = temp("link");
    let Some((zip, sha)) = make_zip(&dir, "0.3.0", "") else { return eprintln!("skipped: no python3") };
    // Someone made ~/homebrew a link to another folder: root must not write there.
    let setup = "rm -rf /root/homebrew && mkdir -p /root/elsewhere/plugins && ln -s /root/elsewhere /root/homebrew";
    let Some((ok, out)) = run_script(setup, &zip, &sha) else { return eprintln!("skipped: no user namespaces") };
    assert!(!ok && out.contains("not installed"), "{out}");
    assert!(!out.contains("package.json"), "nothing installed: {out}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(target_os = "linux")]
#[test]
fn the_root_script_drops_setuid_bits_from_the_zip() {
    use std::os::unix::fs::PermissionsExt;
    let dir = temp("setuid");
    let Some(_) = make_zip(&dir, "0.3.0", "") else { return eprintln!("skipped: no python3") };
    // Zip it again with a setuid main.py.
    let main_py = dir.join("src/SaveSync/main.py");
    std::fs::set_permissions(&main_py, std::fs::Permissions::from_mode(0o4777)).unwrap();
    let (zip, sha) = make_zip(&dir, "0.3.0", "").unwrap();
    let Some((ok, out)) = run_script("true", &zip, &sha) else { return eprintln!("skipped: no user namespaces") };
    assert!(ok, "{out}");
    // No setuid bit and nobody else may write. bsdtar keeps the x bits, Python's zipfile does not.
    let mode = out.lines().find_map(|l| l.strip_prefix("mode ")?.strip_suffix(" SaveSync/main.py")).unwrap_or_default();
    assert!(matches!(mode, "755" | "644"), "{out}");
    let _ = std::fs::remove_dir_all(&dir);
}
