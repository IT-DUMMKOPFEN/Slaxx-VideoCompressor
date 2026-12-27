// Slaxx-VideoCompressor – locating and running the bundled FFmpeg.
// Done by IT-DUMMKOPFEN – GPL-3.0-or-later
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::OnceLock;

fn locate(name: &str) -> PathBuf {
    let file = format!("slaxxvc-{name}{}", std::env::consts::EXE_SUFFIX);
    // the bundler puts both programs next to the app itself
    if let Some(p) = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join(&file))) {
        if p.is_file() {
            return p;
        }
    }
    // development and tests: src-tauri/binaries/slaxxvc-<name>-<triple>
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("binaries");
    let triple = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("macos", "aarch64") => "aarch64-apple-darwin",
        ("macos", _) => "x86_64-apple-darwin",
        ("windows", _) => "x86_64-pc-windows-msvc",
        _ => "x86_64-unknown-linux-gnu",
    };
    dir.join(format!("slaxxvc-{name}-{triple}{}", std::env::consts::EXE_SUFFIX))
}

pub fn command(name: &str) -> Command {
    static FFMPEG: OnceLock<PathBuf> = OnceLock::new();
    static FFPROBE: OnceLock<PathBuf> = OnceLock::new();
    let path = if name == "ffprobe" { &FFPROBE } else { &FFMPEG }.get_or_init(|| locate(name));
    let mut c = Command::new(path);
    c.stdin(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    c
}

/// Runs a short FFmpeg/ffprobe call and returns its standard output.
pub fn output(name: &str, args: &[String]) -> Result<Vec<u8>, String> {
    let out = command(name).args(args).output().map_err(|e| format!("E_FFMPEG|{e}"))?;
    if !out.status.success() {
        return Err(last_line(&String::from_utf8_lossy(&out.stderr)));
    }
    Ok(out.stdout)
}

pub fn last_line(s: &str) -> String {
    s.lines().rev().map(str::trim).find(|l| !l.is_empty() && *l != "Conversion failed!").unwrap_or("?").to_string()
}

pub fn version() -> Result<String, String> {
    let o = output("ffmpeg", &["-hide_banner".into(), "-version".into()])?;
    output("ffprobe", &["-version".into()])?;
    Ok(String::from_utf8_lossy(&o).split_whitespace().nth(2).unwrap_or("?").to_string())
}

/// Hardware encoders that really work on this computer: each one has to encode a few test frames.
pub fn hardware() -> &'static Vec<(String, String)> {
    static HW: OnceLock<Vec<(String, String)>> = OnceLock::new();
    HW.get_or_init(|| {
        let families: &[&str] = match std::env::consts::OS {
            "macos" => &["videotoolbox"],
            "windows" => &["nvenc", "amf", "qsv"],
            _ => &["nvenc", "vaapi"],
        };
        let mut found = vec![];
        for codec in ["h264", "hevc"] {
            for fam in families {
                let enc = format!("{codec}_{fam}");
                let mut a: Vec<String> = ["-hide_banner", "-v", "error"].map(String::from).to_vec();
                a.extend(hw_device(&enc));
                a.extend(["-f", "lavfi", "-i", "testsrc2=size=640x360:rate=30:duration=0.4", "-vf"].map(String::from));
                a.push(format!("format=yuv420p{}", hw_filter(&enc)));
                a.extend(["-c:v", &enc, "-b:v", "1M", "-f", "null", "-"].map(String::from));
                if output("ffmpeg", &a).is_ok() {
                    found.push((codec.to_string(), enc));
                    break;
                }
            }
        }
        found
    })
}

/// Options that must stand before the input for a hardware encoder.
pub fn hw_device(enc: &str) -> Vec<String> {
    if enc.ends_with("_vaapi") {
        let node = (128..136).map(|n| format!("/dev/dri/renderD{n}")).find(|p| std::path::Path::new(p).exists());
        return vec!["-vaapi_device".into(), node.unwrap_or_else(|| "/dev/dri/renderD128".into())];
    }
    vec![]
}

/// Filters that must stand at the end of the chain for a hardware encoder.
pub fn hw_filter(enc: &str) -> &'static str {
    if enc.ends_with("_vaapi") {
        ",format=nv12,hwupload"
    } else if enc.ends_with("_qsv") || enc.ends_with("_amf") {
        ",format=nv12"
    } else {
        ""
    }
}
