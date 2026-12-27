# Verwendete Software / Third-party software

Slaxx-VideoCompressor steht unter der GPL-3.0-or-later. Mitgeliefert wird ein eigener, schlanker Build von FFmpeg
(`slaxxvc-ffmpeg`, `slaxxvc-ffprobe`). Alle Quellen mit exakter Version stehen in [`ffmpeg/build.sh`](ffmpeg/build.sh);
das Skript lädt sie herunter und baut genau diese Programme. FFmpeg und die Bibliotheken sind unverändert.

Slaxx-VideoCompressor is licensed under GPL-3.0-or-later. It ships its own slim build of FFmpeg. All sources with their
exact versions are listed in [`ffmpeg/build.sh`](ffmpeg/build.sh), which downloads and builds exactly these programs.
FFmpeg and the libraries are unmodified.

| Software | Lizenz / License | Quelle / Source |
|---|---|---|
| FFmpeg 8.1.4 (built with `--enable-gpl --enable-version3`) | GPL-3.0-or-later | https://github.com/FFmpeg/FFmpeg |
| x264 | GPL-2.0-or-later | https://github.com/mirror/x264 |
| x265 4.1 | GPL-2.0-or-later | https://github.com/Multicorewareinc/x265 |
| libvpx 1.17.0 | BSD-3-Clause | https://github.com/webmproject/libvpx |
| Opus 1.6.1 | BSD-3-Clause | https://github.com/xiph/opus |
| zimg 3.0.6 | WTFPL | https://github.com/sekrit-twc/zimg |
| dav1d 1.5.5 | BSD-2-Clause | https://github.com/videolan/dav1d |
| zlib 1.3.2 | zlib | https://github.com/madler/zlib |
| nv-codec-headers (Windows, Linux) | MIT | https://github.com/FFmpeg/nv-codec-headers |
| AMF headers (Windows) | MIT | https://github.com/GPUOpen-LibrariesAndSDKs/AMF |
| libvpl (Windows) | MIT | https://github.com/intel/libvpl |
| Implib.so stubs (Linux) | MIT | https://github.com/yugr/Implib.so |
| Tauri 2 | MIT / Apache-2.0 | https://tauri.app |
| Svelte 5 | MIT | https://svelte.dev |
