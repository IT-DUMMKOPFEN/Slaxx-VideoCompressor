// Slaxx-VideoCompressor – language and day/night switching
import { STRINGS, type Lang } from './strings';

export type Theme = 'dark' | 'light';
const read = (k: string) => { try { return localStorage.getItem('slaxxvc.' + k); } catch { return null; } };
export const store = (k: string, v: string) => { try { localStorage.setItem('slaxxvc.' + k, v); } catch {} };
export const stored = read;

const l = read('lang');
const th = read('theme');
export const ui = $state({
  lang: (l === 'de' || l === 'en' ? l : navigator.language?.toLowerCase().startsWith('de') ? 'de' : 'en') as Lang,
  theme: (th === 'dark' || th === 'light' ? th : matchMedia('(prefers-color-scheme: light)').matches ? 'light' : 'dark') as Theme,
});
export const settings = ui; // shared help dialog

export function apply() {
  document.documentElement.lang = ui.lang;
  document.documentElement.dataset.theme = ui.theme;
}
export function setLang(v: Lang) { ui.lang = v; store('lang', v); apply(); }
export function setTheme(v: Theme) { ui.theme = v; store('theme', v); apply(); }

export function t(key: string, params: Record<string, string | number> = {}): string {
  let s = (STRINGS[ui.lang] as Record<string, string>)[key] ?? key;
  for (const [k, v] of Object.entries(params)) s = s.replaceAll(`{${k}}`, String(v));
  return s;
}
const loc = () => (ui.lang === 'de' ? 'de-DE' : 'en-US');

/** 1,2 GB – decimal units like upload pages use */
export function fmtSize(b: number): string {
  const u = ['B', 'KB', 'MB', 'GB', 'TB'];
  let i = 0;
  while (b >= 1000 && i < u.length - 1) { b /= 1000; i++; }
  return `${b.toLocaleString(loc(), { maximumFractionDigits: b < 10 && i > 1 ? 1 : 0 })} ${u[i]}`;
}
export function fmtNum(n: number, d = 0) { return n.toLocaleString(loc(), { maximumFractionDigits: d }); }

export function fmtTime(sec: number, tenth = false): string {
  if (!isFinite(sec) || sec < 0) return '–:––';
  if (!tenth) sec = Math.round(sec);
  const h = Math.floor(sec / 3600), m = Math.floor((sec % 3600) / 60), s = sec % 60;
  const ss = tenth ? s.toFixed(1).padStart(4, '0').replace('.', ui.lang === 'de' ? ',' : '.') : String(s).padStart(2, '0');
  return h ? `${h}:${String(m).padStart(2, '0')}:${ss}` : `${m}:${ss}`;
}

/** translates "CODE|detail" errors coming from the backend */
export function errText(e: unknown): string {
  const [code, ...rest] = String(e).split('|');
  const key = `err.${code}`, msg = t(key), detail = rest.join('|');
  if (msg === key) return String(e);
  return detail ? `${msg} (${detail})` : msg;
}
