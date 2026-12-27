// Slaxx-VideoCompressor – make videos smaller for YouTube, Insta & Co.
// Done by IT-DUMMKOPFEN – GPL-3.0-or-later
pub mod engine;
pub mod ff;
pub mod probe;

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager, State};

#[derive(Default)]
struct AppState {
    busy: Arc<AtomicBool>,
    cancel: Arc<AtomicBool>,
    /// a newer preview request stops the older one
    preview: Arc<AtomicU64>,
    closing: Arc<AtomicBool>,
}

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| format!("E_FFMPEG|{e}"))?
}

#[tauri::command]
async fn probe_video(path: String) -> Result<probe::VideoInfo, String> {
    blocking(move || probe::probe(&path)).await
}

/// Videos given on the command line ("open with", dropped onto the program icon).
#[tauri::command]
fn startup_files() -> Vec<String> {
    std::env::args().skip(1).filter(|a| std::path::Path::new(a).is_file()).collect()
}

#[tauri::command]
async fn hardware() -> Result<Vec<String>, String> {
    blocking(|| Ok(ff::hardware().iter().map(|(_, e)| e.clone()).collect())).await
}

#[tauri::command]
async fn plan(info: probe::VideoInfo, item: engine::Item, settings: engine::Settings) -> Result<engine::Plan, String> {
    blocking(move || engine::plan(&info, &item, &settings)).await
}

#[tauri::command]
async fn frame(path: String, time: f64, height: u32) -> Result<String, String> {
    blocking(move || engine::frame(&path, time, height)).await
}

#[tauri::command]
async fn preview(state: State<'_, AppState>, item: engine::Item, settings: engine::Settings, time: f64) -> Result<engine::Preview, String> {
    let (gen, closing) = (state.preview.clone(), state.closing.clone());
    let mine = gen.fetch_add(1, Ordering::SeqCst) + 1;
    blocking(move || engine::preview(&item, &settings, time, &|| closing.load(Ordering::Relaxed) || gen.load(Ordering::Relaxed) != mine)).await
}

#[tauri::command]
fn stop_preview(state: State<AppState>) {
    state.preview.fetch_add(1, Ordering::SeqCst);
}

#[tauri::command]
async fn convert(app: AppHandle, state: State<'_, AppState>, id: u32, item: engine::Item, settings: engine::Settings) -> Result<engine::Done, String> {
    if state.busy.swap(true, Ordering::SeqCst) {
        return Err("E_BUSY|".into());
    }
    state.cancel.store(false, Ordering::SeqCst);
    let (busy, cancel, closing) = (state.busy.clone(), state.cancel.clone(), state.closing.clone());
    let res = blocking(move || {
        engine::convert(&item, &settings, &|| cancel.load(Ordering::Relaxed) || closing.load(Ordering::Relaxed), &mut |p| {
            let _ = app.emit("progress", (id, p));
        })
    })
    .await;
    busy.store(false, Ordering::SeqCst);
    res
}

#[tauri::command]
fn cancel(state: State<AppState>) {
    state.cancel.store(true, Ordering::SeqCst);
}

#[tauri::command]
async fn ffmpeg_version() -> Result<String, String> {
    blocking(ff::version).await
}

/// CI smoke test: the frontend calls this once it has started; the bundled FFmpeg has to run as well.
#[tauri::command]
fn smoke_done(app: AppHandle, ok: bool, info: String) {
    if let Ok(p) = std::env::var("SLAXX_SMOKE") {
        let v = ff::version();
        let ok = ok && v.is_ok();
        let _ = std::fs::write(p, serde_json::json!({ "ok": ok, "info": info, "ffmpeg": format!("{v:?}"), "hardware": ff::hardware() }).to_string());
        app.exit(if ok { 0 } else { 1 });
    }
}

pub fn start() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![startup_files, probe_video, hardware, plan, frame, preview, stop_preview, convert, cancel, ffmpeg_version, smoke_done])
        .build(tauri::generate_context!())
        .expect("error while starting Slaxx-VideoCompressor")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                // stop FFmpeg and let the job remove its unfinished file
                let s = app.state::<AppState>();
                s.closing.store(true, Ordering::SeqCst);
                for _ in 0..30 {
                    if !s.busy.load(Ordering::SeqCst) {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
            }
        });
}
