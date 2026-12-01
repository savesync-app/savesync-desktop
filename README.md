<p align="center">
  <img src="assets/logo.svg" width="88" alt="">
</p>

<h1 align="center">SaveSync Desktop</h1>

<p align="center">
  Die Desktop-App für <a href="https://github.com/savesync-app/savesync">SaveSync</a>, nativ in Rust mit
  <a href="https://github.com/anomalyco/rune">Rune</a> geschrieben.<br>
  Windows · Linux · macOS
</p>

---

Die App findet die Spielstände auf deinem PC (Steam, Proton, Eden, Lichii und die anderen yuzu-Forks, Ryujinx,
RetroArch, Recomps, Hydra, AnkerGames …) und hält sie mit deinem SaveSync-Server synchron. Sie läuft im Tray weiter,
wenn du das Fenster schließt, und synct ein paar Sekunden nachdem ein Spiel gespeichert hat.

## Installation

1. Den [SaveSync-Server](https://github.com/savesync-app/savesync#1-server-starten) per Docker Compose starten.
2. Die App für dein System aus den [Releases](https://github.com/savesync-app/savesync-desktop/releases) laden.
3. Starten → Serveradresse eingeben (z. B. `nas.local`, der Port wird automatisch ergänzt) → Pairing-Code aus der
   Web-Konsole (**Devices → Add device**) eingeben. Das Admin-Passwort funktioniert auch.

Unter **Settings** kannst du „Start with my computer“ einschalten. Die App startet dann versteckt im Tray.

Die Konfiguration liegt in `~/.config/savesync/config.toml` (Windows: `%APPDATA%\savesync\config.toml`) und wird mit
dem CLI-Agent und dem [Steam-Deck-Plugin](https://github.com/savesync-app/savesync-decky) geteilt.

## Ansichten

| Ansicht | Inhalt |
|---|---|
| **Library** | alle Spiele mit Covern, wie in der Web-Konsole |
| **Game** | Geräte mit diesem Spiel, Checkpoint-Verlauf, Wiederherstellen, Anpinnen, Download als ZIP |
| **This device** | gefundene Quellen, Sync-Modus pro Quelle, eigene Ordner, Bibliotheksordner für Hydra und AnkerGames |
| **Activity** | Uploads, Downloads, Konflikte und Wiederherstellungen auf allen Geräten |
| **Settings** | Server, Gerätename, Sync-Intervall, Autostart, Sync pausieren |

Farben und Schrift entsprechen der Web-Konsole (`web/src/app.css` im Server-Repo), damit beide gleich aussehen.

## Entwickeln

```bash
cargo run                                          # App starten
cargo run -- --minimized                           # versteckt im Tray starten (wie beim Autostart)
cargo run -- --snap shot.png --scene library       # Vorschau als PNG, ohne Fenster und ohne Server
```

Die Sync-Engine kommt als Git-Abhängigkeit aus [`savesync-core`](https://github.com/savesync-app/savesync/tree/main/crates/savesync-core).
Wenn du gleichzeitig am Core arbeitest und das Server-Repo als `../savesync` daneben liegt, nimmst du so deinen lokalen Stand:

```bash
cargo run --config 'patch."https://github.com/savesync-app/savesync".savesync-core.path="../savesync/crates/savesync-core"'
```

Auf Linux brauchst du zum Bauen: `libxkbcommon-dev libwayland-dev libdbus-1-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev pkg-config`.

Rune ist noch Pre-Release und in `Cargo.toml` auf eine feste Revision gepinnt, inklusive der gepatchten Crates im
Block `[patch.crates-io]`. Beim Aktualisieren hebst du alle Rune-Zeilen gemeinsam an
(siehe [Rune README](https://github.com/anomalyco/rune#add-it)).

MIT-Lizenz.
