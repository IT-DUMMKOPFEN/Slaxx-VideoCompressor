// Slaxx-VideoCompressor – what is inside the video file?
// Done by IT-DUMMKOPFEN – GPL-3.0-or-later
use crate::ff;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct VideoInfo {
    pub path: String,
    pub name: String,
    pub size: u64,
    pub duration: f64,
    /// size as displayed: rotation and pixel shape are already applied
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub vcodec: String,
    pub hdr: bool,
    pub hlg: bool,
    pub interlaced: bool,
    /// pixels are not square (DVD, DV …)
    pub anamorphic: bool,
    pub video_index: usize,
    pub audio_index: Option<usize>,
    pub acodec: Option<String>,
    pub audio_rate: u64,
    pub channels: u32,
    /// container for "same as original"
    pub container: String,
}

fn num(v: &Value) -> f64 {
    v.as_f64().or_else(|| v.as_str().and_then(|s| s.parse().ok())).unwrap_or(0.0)
}

fn ratio(v: &Value, sep: char) -> f64 {
    let Some((a, b)) = v.as_str().and_then(|s| s.split_once(sep)) else { return 0.0 };
    let (a, b): (f64, f64) = (a.parse().unwrap_or(0.0), b.parse().unwrap_or(0.0));
    if b > 0.0 { a / b } else { 0.0 }
}

pub fn probe(path: &str) -> Result<VideoInfo, String> {
    let meta = std::fs::metadata(path).map_err(|e| format!("E_OPEN|{e}"))?;
    if !meta.is_file() {
        return Err("E_NOVIDEO|".into());
    }
    let args = ["-v", "error", "-show_format", "-show_streams", "-of", "json", path].map(String::from);
    let out = ff::output("ffprobe", &args).map_err(|e| if e.starts_with("E_") { e } else { "E_NOVIDEO|".into() })?;
    let j: Value = serde_json::from_slice(&out).map_err(|e| format!("E_NOVIDEO|{e}"))?;
    let empty = vec![];
    let streams = j["streams"].as_array().unwrap_or(&empty);
    let v = streams
        .iter()
        .filter(|s| s["codec_type"] == "video" && s["disposition"]["attached_pic"] != 1 && num(&s["width"]) > 0.0)
        .max_by_key(|s| s["disposition"]["default"].as_i64().unwrap_or(0) * 1_000_000_000 + (num(&s["width"]) * num(&s["height"])) as i64)
        .ok_or("E_NOVIDEO|")?;
    // iPhones add a spatial audio track no free decoder understands – those have no codec name
    let usable = |s: &&Value| s["codec_type"] == "audio" && s["codec_name"].as_str().is_some_and(|c| c != "unknown" && c != "none" && c != "apac");
    let a = streams.iter().filter(usable).find(|s| s["disposition"]["default"] == 1).or_else(|| streams.iter().find(usable));

    let (mut w, mut h) = (num(&v["width"]), num(&v["height"]));
    let sar = ratio(&v["sample_aspect_ratio"], ':');
    let anamorphic = sar > 0.0 && (sar - 1.0).abs() > 0.001;
    if anamorphic {
        w *= sar;
    }
    let rot = v["side_data_list"].as_array().and_then(|l| l.iter().find_map(|d| d.get("rotation"))).map(num).unwrap_or(0.0);
    if (rot.abs().round() as i64) % 180 == 90 {
        std::mem::swap(&mut w, &mut h);
    }
    let mut duration = num(&j["format"]["duration"]);
    if duration <= 0.0 {
        duration = num(&v["duration"]);
    }
    if duration <= 0.0 {
        return Err("E_NODURATION|".into());
    }
    let mut fps = ratio(&v["avg_frame_rate"], '/');
    if fps <= 0.0 || fps > 1000.0 {
        fps = ratio(&v["r_frame_rate"], '/');
    }
    let trc = v["color_transfer"].as_str().unwrap_or("");
    let p = std::path::Path::new(path);
    let ext = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    let container = match ext.as_str() {
        "mov" | "mkv" | "webm" | "avi" => ext.as_str(),
        "ts" | "mts" | "m2ts" | "m2t" => "ts",
        _ => "mp4",
    };
    Ok(VideoInfo {
        path: path.into(),
        name: p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
        size: meta.len(),
        duration,
        width: w.round() as u32,
        height: h.round() as u32,
        fps: if fps > 0.0 && fps <= 1000.0 { fps } else { 30.0 },
        vcodec: v["codec_name"].as_str().unwrap_or("?").into(),
        hdr: trc == "smpte2084" || trc == "arib-std-b67",
        hlg: trc == "arib-std-b67",
        interlaced: matches!(v["field_order"].as_str(), Some("tt" | "bb" | "tb" | "bt")),
        anamorphic,
        video_index: num(&v["index"]) as usize,
        audio_index: a.map(|a| num(&a["index"]) as usize),
        acodec: a.and_then(|a| a["codec_name"].as_str()).map(String::from),
        audio_rate: a.map(|a| num(&a["bit_rate"]) as u64).unwrap_or(0),
        channels: a.map(|a| num(&a["channels"]) as u32).unwrap_or(0),
        container: container.into(),
    })
}
