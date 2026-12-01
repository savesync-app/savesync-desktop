# CLAUDE.md

## Style

- Keep everything short: replies, explanations, comments, docs.
- Use simple English: short sentences, common words.
- Avoid em dashes (—). Do not just swap them for "-" either. Rewrite the sentence instead, for
  example with a comma, a colon, brackets or two sentences.

## Commits

- English only.
- Conventional Commits prefix: `feat:`, `fix:`, `chore:`, `docs:`, `refactor:`, `ci:`, `build:`.
- Subject as short as possible. Imperative, lowercase, no trailing period.
- Body only when something genuinely cannot be inferred from the diff.
- Never add `Co-Authored-By`, "Generated with" or any other AI attribution to commits or PR descriptions.
- Do not commit or push before I have checked the changes locally and said they are fine. Then
  commit and push. Several attempts at the same thing make one commit, and attempts that did not
  work make none. Different things done in one session get a commit each. This also goes for
  releases and tags.

## Layout

The SaveSync app for PCs, drawn with [Rune](https://github.com/anomalyco/rune). The sync engine is
`savesync-core` from `main` of `savesync-app/savesync`. After a change there: `cargo update -p
savesync-core`. Rune is pinned to one `rev`; bump every Rune line in `Cargo.toml` together.

- `src/main.rs`: the state, the tray, the start.
- `src/bridge.rs`: the sync engine on its own thread, and the commands the window sends it.
- `src/views`: the pages: library, game, this device, activity, settings, connect.
- `src/i18n.rs`: the language. Every text goes through `t`, `tf` or `tn`, with a literal English
  text. The translations are in `savesync-core` (`locales`); `every_text_is_translated` fails when
  one is missing. Previews (`--snap`) are English, `SAVESYNC_LANG=de` shows another language.
- `src/ui.rs`: colours, type, icons and small parts. The same look as the web console.
- `src/demo.rs`: demo data for screenshots, never used in the real app.
- `src/autostart.rs`: start with the computer on Windows, Linux and macOS.
- `src/decky.rs`: finds, installs and updates the Decky plugin. `src/decky_install.sh` is the part
  that runs as root (through pkexec). It checks the zip again and never follows links.
- `linux/`: the desktop entry, `install.sh` (no root, for SteamOS) and the `.desktop` that starts
  it. `scripts/package-linux.sh` packs the release tarball. The AUR packages are in
  `Felitendo/PKGBUILDS` (`savesync-desktop`, `savesync-desktop-bin`).

## Releases

Releases look like the ones of big projects such as Immich. `.github/release-notes.sh <tag>` builds
the notes: the entry from `CHANGELOG.md` (welcome and highlights), a support section, every commit
since the last release sorted by its prefix (`feat`, `fix`, `docs`, ...) with author and link, and
the full changelog link. So commit subjects end up in public: keep them clear.

1. Read `git log <last tag>..HEAD` and pick the version: only fixes → patch, something new → minor,
   something that breaks or needs the user to act → major.
2. Bump the version and add the entry at the top of `CHANGELOG.md`, in one commit (`chore: 1.4.0`).
3. Push, then push the tag: `git tag v1.4.0 && git push origin main v1.4.0`. The `build` workflow
   builds the app for Windows, Linux and macOS and creates the release. It stops before building
   when the entry is missing.

A minor or major release has `### Highlights` and gets a heading and the support section; a patch
is a sentence or two. The format is the same as in `savesync-app/savesync`. Write for users: what
they notice, not how the code does it. Commands in backticks, buttons and labels in bold.

## README

- New UI (a page, a dialog, a setting) gets a screenshot in the README, next to the text about it.
  A real screenshot of it running, in English.
- When a screen changes, take its screenshot again. The README never shows an old one.
- The pictures: `cargo run -- --snap res/screenshots/NAME.png --scene SCENE --theme dark`, the
  scenes are in `src/demo.rs`. `SAVESYNC_DEMO_COVERS=DIR` loads `DIR/<game id>.img` as covers, so
  they show real art. Use 2:3 pictures, as the server keeps them: others get cut to fill the card.
  Scale the screenshots to 1600 px wide.

## Testing

Never test against the real setup: the saves and the config in `~/.config/savesync` belong to the
user.

- `src/decky/tests.rs` runs `decky_install.sh` as root in a user namespace (`unshare -rm`), with
  a fake `systemctl`. Anything that runs as root gets a test like that.
- `cargo test`, and `cargo build` without warnings. `src/scroll_tests.rs` drives the library
  headless: middle-click autoscroll, wheel notches and touchpad deltas as in Chrome, and no view
  rebuild while it scrolls.
- Look at every changed page headless: `--snap FILE --scene SCENE`. No window, no engine.
- To run the app against a test server: `SAVESYNC_HOME=DIR` (its own config and state) and
  `HOME=DIR` (a fake home with fake save folders).
