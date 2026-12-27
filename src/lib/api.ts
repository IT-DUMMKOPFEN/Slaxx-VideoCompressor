// Slaxx-VideoCompressor – bridge to the Rust backend, with a demo mode for the browser (npm run web)
export interface VideoInfo {
  path: string; name: string; size: number; duration: number; width: number; height: number; fps: number; vcodec: string;
  hdr: boolean; hlg: boolean; interlaced: boolean; anamorphic: boolean; video_index: number; audio_index: number | null;
  acodec: string | null; audio_rate: number; channels: number; container: string;
}
export interface Settings {
  resolution: number; format: string; quality: 'best' | 'balanced' | 'small'; maxMb: number | null; codec: 'h264' | 'h265';
  hardware: boolean; crop: string; mute: boolean; stripMeta: boolean; outDir: string | null;
}
export interface Item { path: string; start: number; end: number; focus: number }
export interface Plan { width: number; height: number; container: string; encoder: string; estimate: number; tight: boolean; duration: number }
export interface Done { output: string; size: number; width: number; height: number; encoder: string; secs: number }
export interface Preview { before: string; after: string; estimate: number }

export const isTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

async function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const core = await import('@tauri-apps/api/core');
  return core.invoke<T>(cmd, args);
}
const EXT = ['mp4', 'm4v', 'mov', 'mkv', 'webm', 'avi', 'mts', 'm2ts', 'ts', 'mpg', 'mpeg', 'wmv', 'flv', '3gp', 'vob', 'ogv', 'mxf', 'asf', 'dv'];

let onProg: (id: number, p: number) => void = () => {};
export async function onProgress(cb: (id: number, p: number) => void) {
  onProg = cb;
  if (!isTauri) return;
  const ev = await import('@tauri-apps/api/event');
  await ev.listen<[number, number]>('progress', (e) => cb(e.payload[0], e.payload[1]));
}
export async function onDrop(over: (on: boolean) => void, drop: (paths: string[]) => void) {
  if (!isTauri) return;
  const { getCurrentWebview } = await import('@tauri-apps/api/webview');
  await getCurrentWebview().onDragDropEvent((e) => {
    const p = e.payload;
    if (p.type === 'enter' || p.type === 'over') over(true);
    else { over(false); if (p.type === 'drop') drop(p.paths); }
  });
}

export const api = {
  probe: (path: string) => (isTauri ? invoke<VideoInfo>('probe_video', { path }) : demo.probe(path)),
  startupFiles: () => (isTauri ? invoke<string[]>('startup_files') : Promise.resolve([])),
  hardware: () => (isTauri ? invoke<string[]>('hardware') : Promise.resolve(['h264_videotoolbox', 'hevc_videotoolbox'])),
  plan: (info: VideoInfo, item: Item, settings: Settings) => (isTauri ? invoke<Plan>('plan', { info, item, settings }) : demo.plan(info, item, settings)),
  frame: (path: string, time: number, height: number) => (isTauri ? invoke<string>('frame', { path, time, height }) : demo.frame(path, time)),
  preview: (item: Item, settings: Settings, time: number) => (isTauri ? invoke<Preview>('preview', { item, settings, time }) : demo.preview(item, time)),
  stopPreview: () => (isTauri ? invoke<void>('stop_preview') : Promise.resolve()),
  convert: (id: number, item: Item, settings: Settings) => (isTauri ? invoke<Done>('convert', { id, item, settings }) : demo.convert(id)),
  cancel: () => (isTauri ? invoke<void>('cancel') : ((demo.stop = true), Promise.resolve())),
  ffmpegVersion: () => (isTauri ? invoke<string>('ffmpeg_version') : Promise.resolve('demo')),
  smokeDone: (ok: boolean, info: string) => (isTauri ? invoke<void>('smoke_done', { ok, info }) : Promise.resolve()),
  async pick(title: string): Promise<string[]> {
    if (!isTauri) return demo.files;
    const { open } = await import('@tauri-apps/plugin-dialog');
    const r = await open({ title, multiple: true, filters: [{ name: 'Video', extensions: [...EXT, ...EXT.map((e) => e.toUpperCase())] }] });
    return r ?? [];
  },
  async pickDir(title: string): Promise<string | null> {
    if (!isTauri) return '/Users/demo/Movies/Upload';
    const { open } = await import('@tauri-apps/plugin-dialog');
    const r = await open({ title, directory: true });
    return typeof r === 'string' ? r : null;
  },
  async reveal(path: string) {
    if (!isTauri) return;
    const { revealItemInDir } = await import('@tauri-apps/plugin-opener');
    await revealItemInDir(path);
  },
  async openUrl(url: string) {
    if (!isTauri) { window.open(url, '_blank'); return; }
    const { openUrl } = await import('@tauri-apps/plugin-opener');
    await openUrl(url);
  },
};

// ───────── demo mode ─────────
const demo = {
  stop: false,
  files: ['/demo/Urlaub Nordsee.mp4', '/demo/Drohnenflug.mov', '/demo/Hochkant Clip.mp4'],
  async probe(path: string): Promise<VideoInfo> {
    const i = Math.max(0, demo.files.indexOf(path));
    const tall = i === 2;
    return {
      path, name: path.split('/').pop()!, size: [1_840_000_000, 5_200_000_000, 312_000_000][i], duration: [214, 612, 38][i],
      width: tall ? 2160 : 3840, height: tall ? 3840 : 2160, fps: [30, 25, 60][i], vcodec: 'hevc', hdr: i === 2, hlg: i === 2, interlaced: false,
      anamorphic: false, video_index: 0, audio_index: 1, acodec: 'aac', audio_rate: 192000, channels: 2, container: i === 1 ? 'mov' : 'mp4',
    };
  },
  async plan(v: VideoInfo, it: Item, s: Settings): Promise<Plan> {
    const dur = (it.end || v.duration) - it.start;
    const box = s.resolution || 99999;
    let [w, h] = [v.width, v.height];
    if (s.crop.includes(':')) { const [a, b] = s.crop.split(':').map(Number); if (a / b < w / h) w = (h * a) / b; else h = (w * b) / a; }
    const k = Math.min(1, box / Math.min(w, h), (box * 16) / 9 / Math.max(w, h));
    const e = (x: number) => Math.round((x * k) / 2) * 2;
    const kb = 8000 * ((e(w) * e(h)) / 2073600) * { best: 1.5, balanced: 1, small: 0.5 }[s.quality];
    return { width: e(w), height: e(h), container: s.format === 'same' ? v.container : s.format, encoder: 'libx264', tight: false, duration: dur,
      estimate: s.maxMb ? Math.min(s.maxMb * 1e6, kb * 125 * dur) : kb * 95 * dur };
  },
  async frame(path: string, t: number): Promise<string> {
    const tall = path.includes('Hochkant');
    const [w, h] = tall ? [405, 720] : [1280, 720];
    const sun = w * (0.25 + 0.5 * ((t % 60) / 60));
    let waves = '';
    for (let i = 0; i < 7; i++) waves += `<path d="M0 ${h * 0.62 + i * 38} q ${w / 8} ${-14 - i * 3} ${w / 4} 0 t ${w / 4} 0 t ${w / 4} 0 t ${w / 4} 0 V ${h} H 0 Z" fill="hsl(${212 - i * 3} 62% ${40 - i * 4}%)"/>`;
    return 'data:image/svg+xml,' + encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}"><defs><linearGradient id="s" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#27458c"/><stop offset=".6" stop-color="#f29c6b"/></linearGradient></defs><rect width="${w}" height="${h}" fill="url(#s)"/><circle cx="${sun}" cy="${h * 0.5}" r="58" fill="#ffe3a8"/>${waves}</svg>`);
  },
  async preview(it: Item, t: number): Promise<Preview> {
    await new Promise((r) => setTimeout(r, 700));
    const f = await demo.frame(it.path, t);
    return { before: f, after: f, estimate: 182_000_000 };
  },
  async convert(id: number): Promise<Done> {
    demo.stop = false;
    for (let p = 0; p <= 1; p += 0.02) {
      if (demo.stop) throw 'E_CANCELLED|';
      onProg(id, p);
      await new Promise((r) => setTimeout(r, 70));
    }
    return { output: '/demo/Urlaub_1080p.mp4', size: 176_000_000, width: 1920, height: 1080, encoder: 'libx264', secs: 41 };
  },
};
