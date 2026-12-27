// Slaxx-VideoCompressor – turns the simple settings into FFmpeg calls.
// Done by IT-DUMMKOPFEN – GPL-3.0-or-later
use crate::ff;
use crate::probe::{probe, VideoInfo};
use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    /// 0 = keep, otherwise 2160 / 1440 / 1080 / 720 / 480
    pub resolution: u32,
    /// same | mp4 | mov | mkv | webm | avi
    pub format: String,
    /// best | balanced | small
    pub quality: String,
    pub max_mb: Option<f64>,
    /// h264 | h265
    pub codec: String,
    pub hardware: bool,
    /// none | 16:9 | 9:16 | 1:1 | 4:5 | 4:3
    pub crop: String,
    pub mute: bool,
    pub strip_meta: bool,
    pub out_dir: Option<String>,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub path: String,
    pub start: f64,
    /// 0 = up to the end
    pub end: f64,
    /// 0…1: position of the crop window, 0.5 = centre
    pub focus: f64,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    pub width: u32,
    pub height: u32,
    pub container: String,
    pub encoder: String,
    /// expected file size in bytes (rough, the preview measures it)
    pub estimate: u64,
    /// the size limit leaves very little data for this resolution
    pub tight: bool,
    pub duration: f64,
    #[serde(skip)]
    start: f64,
    #[serde(skip)]
    filters: String,
    #[serde(skip)]
    video_kbps: f64,
    #[serde(skip)]
    audio_kbps: f64,
    #[serde(skip)]
    two_pass: bool,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Done {
    pub output: String,
    pub size: u64,
    pub width: u32,
    pub height: u32,
    pub encoder: String,
    pub secs: f64,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Preview {
    pub before: String,
    pub after: String,
    pub estimate: u64,
}

pub type Cancel<'a> = &'a dyn Fn() -> bool;
pub const CANCELLED: &str = "E_CANCELLED|";

fn even(v: f64) -> u32 {
    (((v / 2.0).round() * 2.0) as u32).max(2)
}

fn aspect(s: &str) -> Option<f64> {
    let (a, b) = s.split_once(':')?;
    Some(a.parse::<f64>().ok()? / b.parse::<f64>().ok()?)
}

/// Video bitrate in kbit/s for H.264 – YouTube's upload recommendations, +50 % for 50/60 fps.
fn reference_kbps(w: u32, h: u32, fps: f64) -> f64 {
    const TABLE: [(f64, f64); 5] = [(409_920.0, 2500.0), (921_600.0, 5000.0), (2_073_600.0, 8000.0), (3_686_400.0, 16000.0), (8_294_400.0, 40000.0)];
    let px = w as f64 * h as f64;
    let mut prev = (0.0, 0.0);
    let mut kbps = TABLE[4].1 * px / TABLE[4].0;
    for t in TABLE {
        if px <= t.0 {
            kbps = prev.1 + (t.1 - prev.1) * (px - prev.0) / (t.0 - prev.0);
            break;
        }
        prev = t;
    }
    if fps > 40.0 { kbps * 1.5 } else { kbps }
}

const TONEMAP: &str = "setparams=color_trc={T}:color_primaries=bt2020:colorspace=bt2020nc:range=tv,zscale=tin={T}:pin=bt2020:min=bt2020nc:rin=tv:t=linear:npl=203,format=gbrpf32le,zscale=p=bt709,\
tonemap=mobius:desat=0,zscale=t=bt709:m=bt709:r=tv";

/// Window of the picture that is kept, as fractions x, y, w, h.
fn crop_window(info: &VideoInfo, crop: &str, focus: f64) -> (f64, f64, f64, f64) {
    let src = info.width as f64 / info.height as f64;
    let f = focus.clamp(0.0, 1.0);
    match aspect(crop) {
        Some(a) if a < src * 0.999 => ((1.0 - a / src) * f, 0.0, a / src, 1.0),
        Some(a) if a > src * 1.001 => (0.0, (1.0 - src / a) * f, 1.0, src / a),
        _ => (0.0, 0.0, 1.0, 1.0),
    }
}

pub fn plan(info: &VideoInfo, item: &Item, s: &Settings) -> Result<Plan, String> {
    let end = if item.end > 0.0 { item.end.min(info.duration) } else { info.duration };
    let start = item.start.max(0.0);
    let duration = end - start;
    if duration < 0.05 {
        return Err("E_TRIM|".into());
    }
    // size: fit into the 16:9 box of the chosen resolution, never enlarge
    let (cx, cy, cw, ch) = crop_window(info, &s.crop, item.focus);
    let (w, h) = (info.width as f64 * cw, info.height as f64 * ch);
    let mut k: f64 = 1.0;
    if s.resolution > 0 {
        let (short, long) = (s.resolution as f64, (s.resolution as f64 * 16.0 / 9.0).round());
        k = k.min(short / w.min(h)).min(long / w.max(h));
    }
    let (ow, oh) = (even(w * k), even(h * k));

    let container = if s.format == "same" { info.container.clone() } else { s.format.clone() };
    let vp9 = container == "webm";
    let h265 = s.codec == "h265" && container != "avi" && !vp9;
    let two_pass = s.max_mb.is_some();
    let mut encoder = if vp9 { "libvpx-vp9" } else if h265 { "libx265" } else { "libx264" }.to_string();
    if s.hardware && !vp9 && !two_pass {
        let family = if h265 { "hevc" } else { "h264" };
        if let Some((_, e)) = ff::hardware().iter().find(|(c, _)| c == family) {
            encoder = e.clone();
        }
    }

    // filters
    let mut f: Vec<String> = vec![];
    if info.interlaced {
        f.push("bwdif=mode=send_frame".into());
    }
    if cw < 1.0 || ch < 1.0 {
        f.push(format!("crop=iw*{cw:.6}:ih*{ch:.6}:iw*{cx:.6}:ih*{cy:.6}"));
    }
    f.push(format!("scale={ow}:{oh}:flags=lanczos,setsar=1"));
    if info.hdr {
        f.push(tonemap(info));
    }
    f.push("format=yuv420p".into());

    // data rates
    let audio_kbps = if s.mute || info.audio_index.is_none() { 0.0 } else { audio_rate(info, s) };
    let source_kbps = info.size as f64 * 8.0 / info.duration / 1000.0;
    let saving = if h265 || vp9 { 0.6 } else { 1.0 };
    let factor = match s.quality.as_str() { "best" => 1.5, "small" => 0.5, _ => 1.0 };
    let reference = reference_kbps(ow, oh, info.fps) * saving;
    let mut video_kbps = (reference * factor).min((source_kbps * 0.9).max(150.0));
    let mut tight = false;
    let estimate_kbps;
    if let Some(mb) = s.max_mb {
        let budget = mb * 8000.0 * 0.97 / duration - audio_kbps;
        if budget < 60.0 {
            return Err("E_LIMIT|".into());
        }
        video_kbps = budget.min(reference * 1.5).min((source_kbps * 0.95).max(150.0));
        tight = video_kbps < reference * 0.15 && budget <= video_kbps;
        estimate_kbps = video_kbps;
    } else if encoder.starts_with("lib") {
        estimate_kbps = video_kbps * 0.75;
    } else {
        estimate_kbps = video_kbps;
    }
    Ok(Plan {
        width: ow, height: oh, container, encoder, tight, duration, start,
        estimate: ((estimate_kbps + audio_kbps) * duration * 125.0) as u64,
        filters: f.join(","), video_kbps, audio_kbps, two_pass,
    })
}

fn tonemap(info: &VideoInfo) -> String {
    TONEMAP.replace("{T}", if info.hlg { "arib-std-b67" } else { "smpte2084" })
}

fn audio_rate(info: &VideoInfo, s: &Settings) -> f64 {
    let stereo = match s.quality.as_str() { "best" => 256.0, "small" => 112.0, _ => 160.0 };
    match info.channels { 0 | 2 => stereo, 1 => stereo * 0.6, _ => stereo * 2.0 }
}

fn audio_args(info: &VideoInfo, item: &Item, s: &Settings, p: &Plan) -> Vec<String> {
    let Some(idx) = info.audio_index.filter(|_| !s.mute) else { return vec!["-an".into()] };
    let codec = info.acodec.as_deref().unwrap_or("");
    let fits = match p.container.as_str() {
        "webm" => matches!(codec, "opus" | "vorbis"),
        "avi" => matches!(codec, "mp3" | "ac3"),
        "ts" => matches!(codec, "aac" | "ac3" | "mp3"),
        _ => codec == "aac",
    };
    let mut a: Vec<String> = vec!["-map".into(), format!("0:{idx}")];
    let trimmed = item.start > 0.0 || item.end > 0.0;
    // already small and in the right codec: keep the sound untouched
    if fits && !trimmed && info.audio_rate > 0 && info.audio_rate as f64 <= p.audio_kbps * 1100.0 {
        a.extend(["-c:a", "copy"].map(String::from));
        return a;
    }
    let enc = match p.container.as_str() { "webm" => "libopus", "avi" => "ac3", _ => "aac" };
    a.extend(["-c:a", enc, "-b:a"].map(String::from));
    a.push(format!("{}k", p.audio_kbps.round()));
    if info.channels > 6 {
        a.extend(["-ac", "6"].map(String::from));
    }
    if info.channels > 2 && enc == "libopus" {
        a.extend(["-af", "aformat=channel_layouts=5.1"].map(String::from));
        a.extend(["-mapping_family", "1"].map(String::from));
    }
    if enc != "libopus" {
        a.extend(["-ar", "48000"].map(String::from));
    }
    a
}

fn video_args(info: &VideoInfo, s: &Settings, p: &Plan, pass: u8) -> Vec<String> {
    let q = match s.quality.as_str() { "best" => 0, "small" => 2, _ => 1 };
    let kb = |v: f64| format!("{}k", v.round().max(1.0));
    let mut a: Vec<String> = vec!["-c:v".into(), p.encoder.clone()];
    let mut add = |l: &[&str]| a.extend(l.iter().map(|x| x.to_string()));
    let gop = ((info.fps * 2.0).round() as u32).clamp(24, 300).to_string();
    add(&["-g", &gop]);
    let (rate, peak, buf) = (kb(p.video_kbps), kb(p.video_kbps * 1.5), kb(p.video_kbps * 2.0));
    match p.encoder.as_str() {
        "libx264" => {
            add(&["-preset", "medium", "-profile:v", "high"]);
            if p.two_pass { add(&["-b:v", &rate, "-maxrate", &peak, "-bufsize", &buf]); }
            else { add(&["-crf", ["18", "22", "27"][q], "-maxrate", &rate, "-bufsize", &buf]); }
            if pass > 0 { add(&["-pass", &pass.to_string(), "-passlogfile", "slaxx"]); }
        }
        "libx265" => {
            add(&["-preset", "fast"]);
            if p.two_pass { add(&["-b:v", &rate, "-maxrate", &peak, "-bufsize", &buf]); }
            else { add(&["-crf", ["20", "24", "29"][q], "-maxrate", &rate, "-bufsize", &buf]); }
            let mut x = "log-level=error".to_string();
            if pass > 0 { x += &format!(":pass={pass}:stats=slaxx265.log"); }
            add(&["-x265-params", &x]);
        }
        "libvpx-vp9" => {
            add(&["-deadline", "good", "-cpu-used", if pass == 1 { "4" } else { "3" }, "-row-mt", "1", "-tile-columns", "2", "-b:v", &rate]);
            if !p.two_pass { add(&["-crf", ["24", "31", "38"][q]]); }
            if pass > 0 { add(&["-pass", &pass.to_string(), "-passlogfile", "slaxx"]); }
        }
        hw => {
            if hw.ends_with("_nvenc") { add(&["-preset", "p5", "-rc", "vbr"]); }
            if hw.ends_with("_amf") { add(&["-quality", "quality"]); }
            add(&["-b:v", &rate, "-maxrate", &peak, "-bufsize", &buf]);
        }
    }
    if p.encoder.contains("265") || p.encoder.starts_with("hevc") {
        if matches!(p.container.as_str(), "mp4" | "mov") { add(&["-tag:v", "hvc1"]); }
    }
    a
}

fn input_args(info: &VideoInfo, enc: &str, start: f64, dur: f64) -> Vec<String> {
    let mut a: Vec<String> = ["-hide_banner", "-nostdin", "-v", "error", "-y"].map(String::from).to_vec();
    a.extend(ff::hw_device(enc));
    if enc.ends_with("_videotoolbox") {
        a.extend(["-hwaccel", "videotoolbox"].map(String::from));
    }
    if start > 0.0 {
        a.extend(["-ss".into(), format!("{start:.6}")]);
    }
    if start > 0.0 || dur < info.duration - 0.001 {
        a.extend(["-t".into(), format!("{dur:.6}")]);
    }
    a.extend(["-i".into(), info.path.clone()]);
    a
}

fn muxer(container: &str) -> &'static str {
    match container {
        "mov" => "mov",
        "mkv" => "matroska",
        "webm" => "webm",
        "avi" => "avi",
        "ts" => "mpegts",
        _ => "mp4",
    }
}

/// Runs FFmpeg, reports the position in seconds and can be cancelled at any time.
fn run(args: &[String], dir: &Path, cancel: Cancel, progress: &mut dyn FnMut(f64)) -> Result<(), String> {
    let mut child = ff::command("ffmpeg")
        .args(args)
        .current_dir(dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("E_FFMPEG|{e}"))?;
    let (tx, rx) = mpsc::channel::<f64>();
    let out = child.stdout.take().unwrap();
    std::thread::spawn(move || {
        for l in BufReader::new(out).lines().map_while(Result::ok) {
            if let Some(us) = l.strip_prefix("out_time_us=").and_then(|v| v.trim().parse::<f64>().ok()) {
                if tx.send(us / 1e6).is_err() {
                    break;
                }
            }
        }
    });
    let mut err = child.stderr.take().unwrap();
    let errs = std::thread::spawn(move || {
        // damaged files can produce endless warnings: keep only the tail
        let (mut keep, mut buf) = (Vec::<u8>::new(), [0u8; 4096]);
        while let Ok(n) = err.read(&mut buf) {
            if n == 0 { break; }
            keep.extend_from_slice(&buf[..n]);
            if keep.len() > 32768 { keep.drain(..keep.len() - 16384); }
        }
        String::from_utf8_lossy(&keep).into_owned()
    });
    let status = loop {
        if cancel() {
            let _ = child.kill();
            let _ = child.wait();
            return Err(CANCELLED.into());
        }
        while let Ok(t) = rx.try_recv() {
            progress(t);
        }
        if let Some(s) = child.try_wait().map_err(|e| format!("E_FFMPEG|{e}"))? {
            break s;
        }
        std::thread::sleep(Duration::from_millis(60));
    };
    let text = errs.join().unwrap_or_default();
    if status.success() {
        return Ok(());
    }
    if text.contains("No space left") || text.contains("not enough space") {
        return Err("E_SPACE|".into());
    }
    Err(format!("E_CONVERT|{}", ff::last_line(&text)))
}

/// A private folder for pass logs and samples; removed when dropped.
struct Temp(PathBuf);
impl Temp {
    fn new() -> Result<Self, String> {
        static N: AtomicU64 = AtomicU64::new(0);
        let d = std::env::temp_dir().join(format!("slaxxvc-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir_all(&d).map_err(|e| format!("E_WRITE|{e}"))?;
        Ok(Self(d))
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Removes the unfinished file unless the conversion succeeded.
struct Part(PathBuf);
impl Drop for Part {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn output_path(item: &Item, s: &Settings, p: &Plan) -> PathBuf {
    let src = Path::new(&item.path);
    let dir = match &s.out_dir {
        Some(d) if !d.is_empty() => PathBuf::from(d),
        _ => src.parent().map(Path::to_path_buf).unwrap_or_default(),
    };
    let stem = src.file_stem().map(|x| x.to_string_lossy().into_owned()).unwrap_or_else(|| "video".into());
    let res = match s.resolution { 0 => "_small".to_string(), 2160 => "_4K".into(), 1440 => "_2K".into(), r => format!("_{r}p") };
    let crop = if s.crop.contains(':') { format!("_{}", s.crop.replace(':', "x")) } else { String::new() };
    let mut n = 1;
    loop {
        let suffix = if n == 1 { String::new() } else { format!("_{n}") };
        let f = dir.join(format!("{stem}{res}{crop}{suffix}.{}", p.container));
        if !f.exists() {
            return f;
        }
        n += 1;
    }
}

pub fn convert(item: &Item, s: &Settings, cancel: Cancel, progress: &mut dyn FnMut(f64)) -> Result<Done, String> {
    let t0 = Instant::now();
    let info = probe(&item.path)?;
    let mut s = s.clone();
    let mut p = plan(&info, item, &s)?;
    let target = output_path(item, &s, &p);
    let dir = target.parent().unwrap_or(Path::new("."));
    let part = Part(dir.join(format!(".{}.part", target.file_name().unwrap_or_default().to_string_lossy())));
    std::fs::File::create(&part.0).map_err(|e| format!("E_WRITE|{e}"))?;
    let tmp = Temp::new()?;

    let mut attempt = 0;
    loop {
        attempt += 1;
        match encode(&info, item, &s, &p, &part.0, &tmp.0, cancel, progress) {
            Err(e) if e.starts_with("E_CONVERT") && !p.encoder.starts_with("lib") => {
                // the graphics card gave up: do it with the processor instead
                s.hardware = false;
                p = plan(&info, item, &s)?;
                continue;
            }
            Err(e) => return Err(e),
            Ok(()) => {}
        }
        let size = std::fs::metadata(&part.0).map(|m| m.len()).unwrap_or(0);
        if let Some(mb) = s.max_mb {
            let limit = mb * 1e6;
            if size as f64 > limit {
                if attempt >= 4 {
                    return Err("E_LIMIT|".into());
                }
                p.video_kbps = (p.video_kbps * (limit / size as f64) * 0.96).max(20.0);
                continue;
            }
        }
        break;
    }
    // someone may have created the file meanwhile – pick a free name again
    let target = output_path(item, &s, &p);
    std::fs::rename(&part.0, &target).map_err(|e| format!("E_WRITE|{e}"))?;
    let size = std::fs::metadata(&target).map(|m| m.len()).unwrap_or(0);
    Ok(Done { output: target.to_string_lossy().into_owned(), size, width: p.width, height: p.height, encoder: p.encoder, secs: t0.elapsed().as_secs_f64() })
}

#[allow(clippy::too_many_arguments)]
fn encode(info: &VideoInfo, item: &Item, s: &Settings, p: &Plan, out: &Path, tmp: &Path, cancel: Cancel, progress: &mut dyn FnMut(f64)) -> Result<(), String> {
    let passes: &[u8] = if p.two_pass { &[1, 2] } else { &[0] };
    for &pass in passes {
        let mut a = input_args(info, &p.encoder, p.start, p.duration);
        a.extend(["-map".into(), format!("0:{}", info.video_index)]);
        a.extend(["-vf".into(), format!("{}{}", p.filters, ff::hw_filter(&p.encoder))]);
        a.extend(video_args(info, s, p, pass));
        if pass == 1 {
            a.push("-an".into());
        } else {
            a.extend(audio_args(info, item, s, p));
        }
        a.extend(["-sn", "-dn", "-max_muxing_queue_size", "4096"].map(String::from));
        a.extend(["-map_metadata", if s.strip_meta { "-1" } else { "0" }, "-map_chapters", if s.strip_meta || item.start > 0.0 { "-1" } else { "0" }].map(String::from));
        a.extend(["-progress", "pipe:1", "-stats_period", "0.3"].map(String::from));
        if pass == 1 {
            a.extend(["-f", "null", "-"].map(String::from));
        } else {
            if matches!(p.container.as_str(), "mp4" | "mov") {
                a.extend(["-movflags", "+faststart"].map(String::from));
            }
            a.extend(["-f".into(), muxer(&p.container).into(), out.to_string_lossy().into_owned()]);
        }
        let (from, span) = match pass { 1 => (0.0, 0.4), 2 => (0.4, 0.6), _ => (0.0, 1.0) };
        run(&a, tmp, cancel, &mut |t| progress((from + span * (t / p.duration).clamp(0.0, 1.0)).min(0.999)))?;
    }
    Ok(())
}

fn jpeg(args: Vec<String>) -> Result<String, String> {
    use base64::Engine;
    let b = ff::output("ffmpeg", &args)?;
    if b.is_empty() {
        return Err("E_FRAME|".into());
    }
    Ok(format!("data:image/jpeg;base64,{}", base64::engine::general_purpose::STANDARD.encode(b)))
}

/// One picture of the original for the editor.
pub fn frame(path: &str, time: f64, height: u32) -> Result<String, String> {
    let info = probe(path)?;
    let h = even((height as f64).min(info.height as f64));
    let w = even(h as f64 * info.width as f64 / info.height as f64);
    let hdr = if info.hdr { format!(",{}", tonemap(&info)) } else { String::new() };
    let deint = if info.interlaced { "bwdif," } else { "" };
    // the very last moment often has no picture any more: step back a little
    for back in [0.0, 0.2, 1.0] {
        let mut a = input_args(&info, "", (time.min(info.duration) - back).max(0.0), 1e9);
        a.extend(["-map".into(), format!("0:{}", info.video_index), "-frames:v".into(), "1".into(), "-vf".into()]);
        a.push(format!("{deint}scale={w}:{h},setsar=1{hdr},scale=out_color_matrix=bt601:out_range=full,format=yuvj420p"));
        a.extend(["-q:v", "3", "-f", "mjpeg", "pipe:1"].map(String::from));
        if let Ok(j) = jpeg(a) {
            return Ok(j);
        }
    }
    Err("E_FRAME|".into())
}

/// Before/after pictures at `time`, plus the file size measured from short samples.
pub fn preview(item: &Item, s: &Settings, time: f64, cancel: Cancel) -> Result<Preview, String> {
    let info = probe(&item.path)?;
    let mut p = plan(&info, item, s)?;
    p.two_pass = false; // samples: one pass at the same data rate
    let limited = s.max_mb.is_some();
    let tmp = Temp::new()?;
    let len = 1.6_f64.min(p.duration);
    let last = (p.duration - len).max(0.0);
    // half a frame off the grid, so both pictures show exactly the same frame
    let snap = |t: f64| (((t * info.fps).round() - 0.5) / info.fps).max(0.0);
    let at = snap(p.start + (time - p.start - 0.5).clamp(0.0, last));
    let mut spots = vec![at];
    if p.duration > 8.0 {
        spots.push(p.start + last * 0.25);
        spots.push(p.start + last * 0.75);
    }
    let mut bytes = 0u64;
    for (i, t) in spots.iter().enumerate() {
        let file = tmp.0.join(format!("s{i}.mkv"));
        let mut a = input_args(&info, &p.encoder, *t, len);
        a.extend(["-map".into(), format!("0:{}", info.video_index)]);
        a.extend(["-vf".into(), format!("{}{}", p.filters, ff::hw_filter(&p.encoder))]);
        let mut sample = p.clone();
        sample.container = "mkv".into();
        let v = video_args(&info, s, &sample, 0);
        if limited {
            // no quality target, only the data rate counts
            let mut it = v.into_iter();
            while let Some(x) = it.next() {
                if x == "-crf" { it.next(); continue; }
                a.push(x);
            }
            if p.encoder != "libvpx-vp9" { a.extend(["-b:v".into(), format!("{}k", p.video_kbps.round())]); }
        } else {
            a.extend(v);
        }
        a.extend(["-an", "-sn", "-dn", "-f", "matroska"].map(String::from));
        a.push(file.to_string_lossy().into_owned());
        run(&a, &tmp.0, cancel, &mut |_| {})?;
        bytes += std::fs::metadata(&file).map(|m| m.len()).unwrap_or(0);
    }
    let offset = if len >= 1.2 { (0.5 * info.fps).round() / info.fps } else { 0.0 };
    let pic = |input: &str, start: f64, vf: String, idx: usize| {
        let mut a: Vec<String> = ["-hide_banner", "-nostdin", "-v", "error", "-ss"].map(String::from).to_vec();
        a.push(format!("{start:.6}"));
        a.extend(["-i".into(), input.into(), "-map".into(), format!("0:{idx}"), "-frames:v".into(), "1".into(), "-vf".into(), vf]);
        a.extend(["-q:v", "2", "-f", "mjpeg", "pipe:1"].map(String::from));
        jpeg(a)
    };
    let after = pic(&tmp.0.join("s0.mkv").to_string_lossy(), offset, "scale=out_color_matrix=bt601:out_range=full,format=yuvj420p".into(), 0)?;
    // "before" keeps up to twice the detail, so the comparison is honest
    let before_vf = {
        let (cx, cy, cw, ch) = crop_window(&info, &s.crop, item.focus);
        let k = (2.0_f64).min(info.width as f64 * cw / p.width as f64).max(1.0);
        let mut f = String::new();
        if info.interlaced { f += "bwdif=mode=send_frame,"; }
        f += &format!("crop=iw*{cw:.6}:ih*{ch:.6}:iw*{cx:.6}:ih*{cy:.6},scale={}:{},setsar=1", even(p.width as f64 * k), even(p.height as f64 * k));
        if info.hdr { f += &format!(",{}", tonemap(&info)); }
        f + ",scale=out_color_matrix=bt601:out_range=full,format=yuvj420p"
    };
    let before = pic(&info.path, at + offset, before_vf, info.video_index)?;
    let measured = bytes as f64 / (len * spots.len() as f64) * p.duration + p.audio_kbps * 125.0 * p.duration;
    let estimate = if limited { measured.min(s.max_mb.unwrap_or(0.0) * 1e6) } else { measured };
    Ok(Preview { before, after, estimate: estimate as u64 })
}
