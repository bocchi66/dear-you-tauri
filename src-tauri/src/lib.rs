use base64::Engine;
use tauri_plugin_dialog::DialogExt;

#[tauri::command]
async fn save_file(
    app: tauri::AppHandle,
    default_name: String,
    data_base64: String,
) -> Result<Option<String>, String> {
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(&data_base64)
        .map_err(|e| format!("文件编码解析失败: {e}"))?;

    let mut builder = app.dialog().file().set_file_name(&default_name);
    let ext = std::path::Path::new(&default_name)
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase());

    match ext.as_deref() {
        Some("html" | "htm") => {
            builder = builder.add_filter("网页文件", &["html", "htm"]);
        }
        Some("png") => {
            builder = builder.add_filter("PNG 图片", &["png"]);
        }
        Some("json") => {
            builder = builder.add_filter("样式参数文件", &["json"]);
        }
        _ => {}
    }

    let (tx, rx) = std::sync::mpsc::channel();
    builder.save_file(move |file_path| {
        let _ = tx.send(file_path);
    });

    let picked = tauri::async_runtime::spawn_blocking(move || rx.recv())
        .await
        .map_err(|e| format!("保存对话框任务失败: {e}"))?
        .map_err(|e| format!("保存对话框已关闭: {e}"))?;

    let Some(file_path) = picked else {
        return Ok(None);
    };

    let path = file_path
        .into_path()
        .map_err(|e| format!("无法解析所选保存路径: {e}"))?;

    std::fs::write(&path, &bytes).map_err(|e| format!("写入文件失败: {e}"))?;
    Ok(Some(path.to_string_lossy().into_owned()))
}

#[tauri::command]
fn open_external_url(url: String) -> Result<(), String> {
    const ALLOWED_URLS: [&str; 2] = [
        "https://github.com/bocchi66/dear-you-tauri",
        "https://github.com/SteinaGate/dear-you",
    ];
    if !ALLOWED_URLS.contains(&url.as_str()) {
        return Err("不支持打开该链接".into());
    }

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        std::process::Command::new("cmd")
            .args(["/C", "start", "", &url])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("无法打开浏览器: {e}"))?;
    }

    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&url)
            .spawn()
            .map_err(|e| format!("无法打开浏览器: {e}"))?;
    }

    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open")
            .arg(&url)
            .spawn()
            .map_err(|e| format!("无法打开浏览器: {e}"))?;
    }

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![save_file, open_external_url])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
