#!/usr/bin/env bash
# Slaxx-VideoCompressor – install the normal Linux app (no root needed)
# Done by IT-DUMMKOPFEN – GPL-3.0-or-later
#
# Copies Slaxx-VideoCompressor to ~/IT-Dummkopfen/Slaxx-VideoCompressor and adds it to the start menu.
#   ./install.sh            install / update
#   ./install.sh --remove   uninstall
set -euo pipefail

APP=Slaxx-VideoCompressor
SRC="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DEST="$HOME/IT-Dummkopfen/$APP"
DESKTOP="${XDG_DATA_HOME:-$HOME/.local/share}/applications/slaxx-videocompressor.desktop"

de() { [[ "${LANG:-}" == de* ]]; }
say() { if de; then echo "$1"; else echo "$2"; fi; }

if [[ "${1:-}" == "--remove" || "${1:-}" == "--uninstall" ]]; then
  rm -rf "$DEST" "$DESKTOP"
  rmdir "$HOME/IT-Dummkopfen" 2>/dev/null || true
  command -v update-desktop-database >/dev/null && update-desktop-database "$(dirname "$DESKTOP")" 2>/dev/null || true
  say "Slaxx-VideoCompressor wurde entfernt." "Slaxx-VideoCompressor has been removed."
  exit 0
fi

if [[ "$SRC" != "$DEST" ]]; then
  mkdir -p "$DEST"
  cp -f "$SRC/slaxx-videocompressor" "$SRC/slaxxvc-ffmpeg" "$SRC/slaxxvc-ffprobe" "$SRC/slaxx-videocompressor.png" "$SRC/install.sh" "$DEST/"
  cp -f "$SRC"/LIESMICH.txt "$SRC"/LICENSE "$DEST/" 2>/dev/null || true
fi
chmod +x "$DEST/slaxx-videocompressor" "$DEST/slaxxvc-ffmpeg" "$DEST/slaxxvc-ffprobe" "$DEST/install.sh"

mkdir -p "$(dirname "$DESKTOP")"
cat > "$DESKTOP" <<DESK
[Desktop Entry]
Type=Application
Name=Slaxx-VideoCompressor
GenericName=Video Compressor
GenericName[de]=Video-Verkleinerer
Comment=Make videos smaller for YouTube, Insta and co.
Comment[de]=Videos kleiner machen für YouTube, Insta und Co.
Exec="$DEST/slaxx-videocompressor"
Icon=$DEST/slaxx-videocompressor.png
Terminal=false
Categories=AudioVideo;Video;
Keywords=video;compress;ffmpeg;4K;1080p;youtube;
StartupWMClass=slaxx-videocompressor
DESK
chmod +x "$DESKTOP"
command -v update-desktop-database >/dev/null && update-desktop-database "$(dirname "$DESKTOP")" 2>/dev/null || true

# check the system libraries Slaxx-VideoCompressor needs
missing=()
ldconfig -p 2>/dev/null | grep -q 'libwebkit2gtk-4.1.so.0' || missing+=(libwebkit2gtk-4.1-0)

say "Slaxx-VideoCompressor ist installiert: $DEST" "Slaxx-VideoCompressor is installed: $DEST"
say "Starten über das Startmenü (Unterhaltungsmedien) oder: $DEST/slaxx-videocompressor" \
    "Start it from the menu (Sound & Video) or: $DEST/slaxx-videocompressor"
if (( ${#missing[@]} )); then
  echo
  say "Es fehlen noch Pakete. Bitte installieren mit:" "Some packages are missing. Please install them with:"
  echo "  sudo apt install ${missing[*]}"
fi
