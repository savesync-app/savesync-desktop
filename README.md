<p align="center">
  <img width="160" src="res/logo.svg" alt="SaveSync">
</p>

<h1 align="center">SaveSync for PC</h1>

<h3 align="center">Your saves, on every PC.</h3>

<p align="center">
  The app for <a href="https://github.com/savesync-app/savesync">SaveSync</a> on Windows, Linux and macOS.<br>
  It finds your saves, syncs them in the background and lives in the tray.
</p>

<h5 align="center">
  <a href="#install">Install</a> |
  <a href="#how-to-use">How to use</a> |
  <a href="https://github.com/savesync-app/savesync-desktop/issues">Report a bug</a>
</h5>

<p align="center">
  <a href="https://ko-fi.com/felitendo"><img src="https://storage.ko-fi.com/cdn/kofi5.png?v=6" alt="Buy me a coffee on Ko-fi" height="48"></a>
</p>

<p align="center">
  <img src="res/screenshots/library.png" alt="The library: covers of the games on the server, with a dot for the state of each game on this PC" width="720">
</p>

## Install

You need a [SaveSync server](https://github.com/savesync-app/savesync#install).

**Steam Deck and other Linux PCs:** in desktop mode, download
[Install SaveSync](https://github.com/savesync-app/savesync-desktop/releases/latest/download/SaveSync-installer.desktop)
and open it. If it asks whether to run it, say yes. Or paste this into Konsole:

```bash
curl -fsSL https://github.com/savesync-app/savesync-desktop/releases/latest/download/install.sh | bash
```

It needs no password and puts SaveSync in your home folder. Run it again to update.

**CachyOS and Arch:** `paru -S savesync-desktop-bin`, or `savesync-desktop` to build it yourself.

**Windows and macOS:** get the app from the [releases](https://github.com/savesync-app/savesync-desktop/releases).

## How to use

Type the address of your server and a pairing code. You find the code in the web console under
**Devices → Add device**. The address can be `nas.local` or a domain behind a reverse proxy: the
app tries https and SaveSync's port, follows redirects, and says what the proxy did wrong.

<p align="center">
  <img src="res/screenshots/connect.png" alt="Connect to your server: the server address, the pairing code and the name of this device" width="460">
</p>

Then it finds your saves and keeps them in sync, also right after your PC wakes up from sleep.
Close the window and it keeps going in the tray.
Turn on **Start with my computer** under **Settings**.

It scrolls like Chrome. On Windows and Linux, a middle click scrolls the page toward the mouse.

### Game Mode on the Steam Deck

In desktop mode, open **Settings → Game Mode → Install**. Then SaveSync is in the Quick Access
menu in Game Mode too, and syncs when a game starts and when it closes. You need
[Decky Loader](https://decky.xyz) for this.

It asks for your password once. A Steam Deck has none at first: set one in Konsole with `passwd`.

Updates: the app and the plugin both look for new versions. Click **Update** in either one.

<details>
<summary>A game</summary>

Go back to an older save, pin one to keep it forever, or download it as a ZIP.

<p align="center">
  <img src="res/screenshots/game.png" alt="Tears of the Kingdom: its checkpoints from the PC and the Steam Deck, a pinned one and a conflict copy, and where it is saved" width="720">
</p>

</details>

<details>
<summary>This device</summary>

Every save on this PC, by launcher or by state. Set one to **Sync**, **Backup** (only upload) or
**Off**, or add a folder SaveSync does not know.

<p align="center">
  <img src="res/screenshots/device.png" alt="This device: the saves on this PC by launcher, each with Sync, Backup and Off" width="720">
</p>

</details>

<details>
<summary>Launchers</summary>

Every launcher and emulator SaveSync knows, and whether it found them on this PC. Turn off what you
do not use. When one was not found, **Choose folder** points SaveSync at it, and a folder that does
not fit gets a **Wrong folder** mark.

<p align="center">
  <img src="res/screenshots/launchers.png" alt="Launchers and emulators: Steam, Hydra, AnkerGames, RetroArch, Eden and Dolphin found, Ryujinx with a wrong folder, each with a switch" width="720">
</p>

</details>

<details>
<summary>Settings</summary>

The app speaks English, German, Spanish, French, Italian and Portuguese (Brazil), in the language of
your computer. Change it under **Language**. The tray icon is white and turns while SaveSync syncs.
Under **Tray icon** it can be black or the colored logo instead.

<p align="center">
  <img src="res/screenshots/settings.png" alt="Settings: device name, sync after a game saves, full check every 15 minutes, start with the computer, the tray icon in white, black or color, pause, and the language" width="620">
</p>

</details>

## Is it safe?

- The installer and the Game Mode plugin only come from the releases of this project on GitHub.
  Before anything is installed, its SHA-256 is checked against the one GitHub shows for the
  release.
- The password is asked by your system (polkit), never by SaveSync. It is only used to put the
  plugin in Decky's plugin folder. The plugin then runs as you, not as root: one that asks for root
  is refused.
- If an install fails halfway, the old plugin stays.

## More

<details>
<summary>Build from source</summary>

```bash
cargo build --release
```

Needs Rust 1.99 or newer. On Linux also libxkbcommon, Wayland and D-Bus headers.

The sync engine comes from [savesync](https://github.com/savesync-app/savesync) (`savesync-core`).
After a change there, run `cargo update -p savesync-core`.

</details>

## Credits

- [Rune](https://github.com/anomalyco/rune): the window, drawn on the GPU.

MIT.
