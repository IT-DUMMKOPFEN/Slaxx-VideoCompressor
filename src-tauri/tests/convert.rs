// Real conversions with the bundled FFmpeg – run on every platform by the build workflow.
use slaxx_videocompressor::{engine::*, ff, probe::probe};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

struct Dir(PathBuf);
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn dir() -> Dir {
    static N: AtomicU32 = AtomicU32::new(0);
    // umlauts, spaces and quotes in the path must not matter
    let d = std::env::temp_dir().join(format!("slaxx tést's ü {}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
    std::fs::create_dir_all(&d).unwrap();
    Dir(d)
}
fn make(d: &Path, name: &str, size: &str, secs: f64, extra: &[&str]) -> String {
    let out = d.join(name).to_string_lossy().into_owned();
    let mut a: Vec<String> = ["-v", "error", "-y", "-f", "lavfi", "-i"].map(String::from).to_vec();
    a.push(format!("testsrc2=size={size}:rate=30:duration={secs}"));
    a.extend(["-f".into(), "lavfi".into(), "-i".into(), format!("sine=frequency=440:duration={secs}")]);
    a.extend(["-c:v", "libx264", "-preset", "ultrafast", "-b:v", "30M", "-minrate", "30M", "-maxrate", "30M", "-bufsize", "30M", "-x264-params", "nal-hrd=cbr", "-c:a", "aac", "-pix_fmt", "yuv420p"].map(String::from));
    a.extend(extra.iter().map(|x| x.to_string()));
    a.push(out.clone());
    ff::output("ffmpeg", &a).unwrap();
    out
}
fn settings() -> Settings {
    Settings { resolution: 1080, format: "same".into(), quality: "balanced".into(), max_mb: None, codec: "h264".into(), hardware: false, crop: "none".into(), mute: false, strip_meta: true, out_dir: None }
}
fn item(path: &str) -> Item {
    Item { path: path.into(), start: 0.0, end: 0.0, focus: 0.5 }
}
fn go(i: &Item, s: &Settings) -> Done {
    convert(i, s, &|| false, &mut |_| {}).unwrap()
}

#[test]
fn uhd_to_all_sizes_keeps_container() {
    let d = dir();
    let src = make(&d.0, "Ürlaub 4K.mov", "3840x2160", 1.5, &["-metadata", "location=+52.5+13.4/"]);
    for (r, w, h) in [(1440, 2560, 1440), (1080, 1920, 1080), (720, 1280, 720), (480, 854, 480)] {
        let mut last = 0.0;
        let done = convert(&item(&src), &Settings { resolution: r, ..settings() }, &|| false, &mut |p| { assert!(p >= last); last = p; }).unwrap();
        let i = probe(&done.output).unwrap();
        assert_eq!((i.width, i.height), (w, h));
        assert!(done.output.ends_with(".mov"), "{}", done.output);
        assert_eq!((i.vcodec.as_str(), i.acodec.as_deref()), ("h264", Some("aac")));
        assert!((i.duration - 1.5).abs() < 0.15, "{}", i.duration);
        assert!(done.size < std::fs::metadata(&src).unwrap().len());
    }
    // running it again must not overwrite anything
    let again = go(&item(&src), &Settings { resolution: 480, ..settings() });
    assert!(again.output.ends_with("_480p_2.mov"), "{}", again.output);
    // no unfinished files left behind, location removed
    assert!(std::fs::read_dir(&d.0).unwrap().all(|e| !e.unwrap().file_name().to_string_lossy().ends_with(".part")));
    let raw = std::fs::read(&again.output).unwrap();
    assert!(!raw.windows(8).any(|w| w == b"+52.5+13"));
}

#[test]
fn never_enlarges_and_portrait() {
    let d = dir();
    let small = make(&d.0, "small.mp4", "640x360", 1.0, &[]);
    let i = probe(&go(&item(&small), &settings()).output).unwrap();
    assert_eq!((i.width, i.height), (640, 360));
    let tall = make(&d.0, "tall.mp4", "2160x3840", 1.0, &[]);
    let i = probe(&go(&item(&tall), &settings()).output).unwrap();
    assert_eq!((i.width, i.height), (1080, 1920));
}

#[test]
fn rotated_phone_video() {
    let d = dir();
    let src = make(&d.0, "land.mp4", "1280x720", 1.0, &[]);
    let rot = d.0.join("rotated.mov").to_string_lossy().into_owned();
    ff::output("ffmpeg", &["-v", "error", "-display_rotation", "90", "-i", &src, "-c", "copy", &rot].map(String::from)).unwrap();
    let i = probe(&rot).unwrap();
    assert_eq!((i.width, i.height), (720, 1280));
    let i = probe(&go(&item(&rot), &Settings { resolution: 480, ..settings() }).output).unwrap();
    assert_eq!((i.width, i.height), (480, 854));
    let i = probe(&go(&item(&rot), &Settings { crop: "1:1".into(), ..settings() }).output).unwrap();
    assert_eq!((i.width, i.height), (720, 720));
}

#[test]
fn every_format() {
    let d = dir();
    let src = make(&d.0, "a.mkv", "1280x720", 1.0, &[]);
    for (f, codec, v, a) in [
        ("mp4", "h264", "h264", "aac"), ("mp4", "h265", "hevc", "aac"), ("mov", "h265", "hevc", "aac"), ("mkv", "h264", "h264", "aac"),
        ("webm", "h264", "vp9", "opus"), ("avi", "h265", "h264", "ac3"),
    ] {
        let done = go(&item(&src), &Settings { format: f.into(), codec: codec.into(), resolution: 480, ..settings() });
        let i = probe(&done.output).unwrap();
        assert!(done.output.ends_with(f));
        assert_eq!((i.vcodec.as_str(), i.acodec.as_deref()), (v, Some(a)), "{f} {codec}");
        assert_eq!((i.width, i.height), (854, 480));
    }
}

#[test]
fn size_limit_is_kept() {
    let d = dir();
    let src = make(&d.0, "limit.mp4", "1920x1080", 6.0, &[]);
    for (codec, format) in [("h264", "mp4"), ("h265", "mp4"), ("h264", "webm")] {
        let done = go(&item(&src), &Settings { max_mb: Some(1.0), resolution: 720, codec: codec.into(), format: format.into(), ..settings() });
        assert!(done.size <= 1_000_000, "{codec} {format} {}", done.size);
        assert!(done.size > 500_000, "limit is used well: {codec} {format} {}", done.size);
    }
    let e = convert(&item(&src), &Settings { max_mb: Some(0.01), ..settings() }, &|| false, &mut |_| {}).unwrap_err();
    assert!(e.starts_with("E_LIMIT"));
}

#[test]
fn trim_crop_mute() {
    let d = dir();
    let src = make(&d.0, "cut.mp4", "1920x1080", 4.0, &[]);
    for (crop, w, h) in [("9:16", 608, 1080), ("1:1", 1080, 1080), ("4:5", 864, 1080), ("4:3", 1440, 1080)] {
        let done = go(&Item { start: 1.0, end: 2.5, focus: 0.8, ..item(&src) }, &Settings { crop: crop.into(), mute: true, ..settings() });
        let i = probe(&done.output).unwrap();
        assert_eq!((i.width, i.height), (w, h), "{crop}");
        assert!((i.duration - 1.5).abs() < 0.1, "{}", i.duration);
        assert!(i.acodec.is_none());
    }
}

#[test]
fn hdr_becomes_sdr() {
    let d = dir();
    for trc in ["arib-std-b67", "smpte2084"] {
        let src = make(&d.0, &format!("{trc}.mov"), "1280x720", 1.0, &["-color_trc", trc, "-color_primaries", "bt2020", "-colorspace", "bt2020nc", "-vf", &format!("setparams=color_trc={trc}:color_primaries=bt2020:colorspace=bt2020nc")]);
        assert!(probe(&src).unwrap().hdr, "{trc}");
        let done = go(&item(&src), &settings());
        assert!(!probe(&done.output).unwrap().hdr);
    }
}

#[test]
fn preview_and_frame() {
    let d = dir();
    let src = make(&d.0, "p.mp4", "1920x1080", 10.0, &[]);
    assert!(frame(&src, 10.0, 540).unwrap().starts_with("data:image/jpeg;base64,"));
    let p = preview(&item(&src), &Settings { resolution: 720, ..settings() }, 4.0, &|| false).unwrap();
    assert!(p.before.len() > 1000 && p.after.len() > 1000);
    let done = go(&item(&src), &Settings { resolution: 720, ..settings() });
    let off = p.estimate as f64 / done.size as f64;
    assert!((0.6..1.7).contains(&off), "estimate {} real {}", p.estimate, done.size);
}

#[test]
fn cancel_cleans_up() {
    let d = dir();
    let src = make(&d.0, "c.mp4", "3840x2160", 2.0, &[]);
    let t = std::time::Instant::now();
    let e = convert(&item(&src), &settings(), &|| t.elapsed().as_millis() > 500, &mut |_| {}).unwrap_err();
    assert!(e.starts_with("E_CANCELLED"));
    assert_eq!(std::fs::read_dir(&d.0).unwrap().count(), 1);
}

#[test]
fn hardware_or_fallback() {
    println!("hardware encoders: {:?}", ff::hardware());
    let d = dir();
    let src = make(&d.0, "hw.mp4", "1920x1080", 1.0, &[]);
    for codec in ["h264", "h265"] {
        let done = go(&item(&src), &Settings { hardware: true, codec: codec.into(), resolution: 720, ..settings() });
        println!("{codec}: {} {} bytes", done.encoder, done.size);
        assert_eq!(probe(&done.output).unwrap().height, 720);
    }
}

#[test]
fn not_a_video() {
    let d = dir();
    let f = d.0.join("text.mp4");
    std::fs::write(&f, "hello").unwrap();
    assert!(probe(&f.to_string_lossy()).unwrap_err().starts_with("E_NOVIDEO"));
}
