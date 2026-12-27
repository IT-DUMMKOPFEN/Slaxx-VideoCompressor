<p align="center"><img src="design/logo-512.png" width="180" alt="Slaxx-VideoCompressor"></p>

<h1 align="center">Slaxx-VideoCompressor</h1>
<p align="center"><b>Videos kleiner machen für YouTube, Insta &amp; Co.</b><br>macOS (Apple Silicon und Intel) · Windows 10/11 · Linux<br><i>Done by IT-DUMMKOPFEN</i></p>

<p align="center"><img src="design/screenshot.png" width="860" alt="Slaxx-VideoCompressor"></p>

---

## 🇩🇪 Deutsch

Video hineinziehen, Auflösung wählen, komprimieren. FFmpeg ist eingebaut, es muss nichts installiert werden, und alles bleibt auf deinem Computer.

### Funktionen
- **Auflösung:** Original, 4K, 2K, 1080p, 720p, 480p. Hochkant wird erkannt, das Seitenverhältnis bleibt, es wird nie vergrößert
- **Qualität:** Beste, Ausgewogen, Klein, oder **höchstens … MB** für Seiten mit Größenlimit
- **Format:** wie Original, MP4, MOV, MKV, WebM, AVI. Codec H.264 oder H.265 (WebM: VP9)
- **Vorher/Nachher-Vergleich** mit gemessener Dateigröße, bevor es losgeht
- **Kürzen** mit Start und Ende, **Zuschnitt** auf 16:9, 9:16, 1:1, 4:5, 4:3 mit verschiebbarem Rahmen, **Ton entfernen**
- **Grafikkarte:** VideoToolbox (macOS), NVENC, AMF und Quick Sync (Windows), NVENC und VAAPI (Linux). Ohne passende Karte rechnet der Prozessor
- **Warteschlange** mit Fortschritt und Restzeit
- **HDR-Handyvideos** werden in normale Farben umgerechnet, **Standort und Geräteinfos** entfernt
- Originale werden nie überschrieben
- Deutsch und Englisch, Tag- und Nachtmodus, Anleitung in der App

### Download
Fertige Programme liegen unter **[Releases](https://github.com/IT-DUMMKOPFEN/Slaxx-VideoCompressor/releases)**, Zwischenstände als *Artifacts* bei den [Actions](https://github.com/IT-DUMMKOPFEN/Slaxx-VideoCompressor/actions).

| System | Datei |
|---|---|
| macOS, Apple Silicon | `…-macOS-AppleSilicon.dmg` |
| macOS, Intel | `…-macOS-Intel.dmg` |
| Windows 10/11 | `…-Windows-Setup.exe` oder `…-Windows-Portable.zip` |
| Linux | `…-Linux-x86_64.tar.gz` (entpacken, `./install.sh`), alternativ `.AppImage` oder `.deb` |

**macOS:** Die App ist nicht von Apple notarisiert. Nach dem Ziehen in „Programme“ einmalig im Terminal:
```
xattr -cr /Applications/Slaxx-VideoCompressor.app
```
**Linux:** Die App landet ohne Root-Rechte in `~/IT-Dummkopfen/Slaxx-VideoCompressor` und im Startmenü. Entfernen mit `install.sh --remove`.

### Selbst bauen
Benötigt Rust, Node.js 22 und unter Linux die WebKitGTK-Pakete (siehe Workflow).
```
ffmpeg/build.sh linux     # oder macos; windows wird unter Linux mit mingw-w64 gebaut
npm install
npm run dev               # App im Entwicklungsmodus
npm run build             # App bauen
npm run web               # nur die Oberfläche im Browser (Demo)
npm test                  # Texte DE/EN vollständig
cargo test --manifest-path src-tauri/Cargo.toml   # echte Umwandlungen
```
`ffmpeg/build.sh` baut ein schlankes FFmpeg mit allen Decodern, aber nur den nötigen Encodern. Der Workflow baut bei jedem Push alle vier Versionen und bei einem Tag `v*` ein Release.

---

## 🇬🇧 English

Drop a video, choose a resolution, compress. FFmpeg is built in, nothing else has to be installed, and everything stays on your computer.

### Features
- **Resolution:** original, 4K, 2K, 1080p, 720p, 480p. Portrait is recognised, the aspect ratio is kept, nothing is ever enlarged
- **Quality:** best, balanced, small, or **at most … MB** for sites with a size limit
- **Format:** same as original, MP4, MOV, MKV, WebM, AVI. Codec H.264 or H.265 (WebM: VP9)
- **Before/after comparison** with a measured file size before you start
- **Trim** start and end, **crop** to 16:9, 9:16, 1:1, 4:5, 4:3 with a movable frame, **remove sound**
- **Graphics card:** VideoToolbox (macOS), NVENC, AMF and Quick Sync (Windows), NVENC and VAAPI (Linux). Without a suitable card the processor does the work
- **Queue** with progress and remaining time
- **HDR phone videos** are converted to normal colours, **location and device info** removed
- Originals are never overwritten
- German and English, day and night mode, built-in guide

### Download
Finished builds are under **[Releases](https://github.com/IT-DUMMKOPFEN/Slaxx-VideoCompressor/releases)**, intermediate builds are *Artifacts* of the [Actions](https://github.com/IT-DUMMKOPFEN/Slaxx-VideoCompressor/actions).

**macOS:** the app is not notarized. After dragging it to “Applications”, run once: `xattr -cr /Applications/Slaxx-VideoCompressor.app`
**Linux:** unpack the `.tar.gz` and run `./install.sh`; it installs to `~/IT-Dummkopfen/Slaxx-VideoCompressor` without root.

---

**Lizenz / License:** GPL-3.0-or-later · [verwendete Software / third-party software](THIRD-PARTY.md)
