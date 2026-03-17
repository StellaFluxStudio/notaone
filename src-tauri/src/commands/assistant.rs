use std::str::FromStr;

use tauri::{AppHandle, Emitter, Manager, Runtime, State, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_global_shortcut::{
    Builder as GlobalShortcutBuilder, GlobalShortcutExt, Shortcut, ShortcutState,
};
use window_vibrancy::{apply_vibrancy, NSVisualEffectMaterial};

use crate::state::AppState;

const ASSISTANT_WINDOW_LABEL: &str = "assistant";

#[derive(serde::Serialize)]
pub struct AssistantSettings {
    shortcut: String,
}

fn parse_shortcut(shortcut: &str) -> Result<Shortcut, String> {
    let normalized = shortcut.trim();
    if normalized.is_empty() {
        return Err("快捷键不能为空".to_string());
    }

    Shortcut::from_str(normalized)
        .map_err(|_| "快捷键格式无效，请使用类似 CommandOrControl+Shift+Space 的格式".to_string())
}

fn ensure_assistant_window<R: Runtime>(
    app: &AppHandle<R>,
) -> Result<tauri::WebviewWindow<R>, String> {
    if let Some(window) = app.get_webview_window(ASSISTANT_WINDOW_LABEL) {
        return Ok(window);
    }

    let window = WebviewWindowBuilder::new(
        app,
        ASSISTANT_WINDOW_LABEL,
        WebviewUrl::App("/assistant".into()),
    )
    .title("Stella Assistant")
    .inner_size(400.0, 720.0)
    .min_inner_size(320.0, 500.0)
    .resizable(true)
    .maximizable(false)
    .visible(false)
    .decorations(false)
    .transparent(true)
    .always_on_top(true)
    .skip_taskbar(true)
    .build()
    .map_err(|e| format!("创建助手弹窗失败: {}", e))?;

    // Apply native macOS vibrancy
    #[cfg(target_os = "macos")]
    let _ = apply_vibrancy(&window, NSVisualEffectMaterial::Popover, None, Some(32.0));

    Ok(window)
}

pub fn hide_assistant_window_internal<R: Runtime>(app: &AppHandle<R>) -> Result<(), String> {
    if let Some(window) = app.get_webview_window(ASSISTANT_WINDOW_LABEL) {
        window
            .hide()
            .map_err(|e| format!("隐藏助手弹窗失败: {}", e))?;
    }

    Ok(())
}

pub fn toggle_assistant_window_internal<R: Runtime>(app: &AppHandle<R>) -> Result<(), String> {
    let window = ensure_assistant_window(app)?;
    let is_visible = window
        .is_visible()
        .map_err(|e| format!("读取助手弹窗状态失败: {}", e))?;

    if is_visible {
        window
            .hide()
            .map_err(|e| format!("隐藏助手弹窗失败: {}", e))?;
        return Ok(());
    }

    let _ = window.unminimize();

    if let Ok(Some(monitor)) = window.current_monitor() {
        let screen_size = monitor.size();
        let window_size = window
            .outer_size()
            .unwrap_or(tauri::PhysicalSize::new(400, 720));
        let x = screen_size
            .width
            .saturating_sub(window_size.width)
            .saturating_sub(100);
        let y = screen_size.height.saturating_sub(window_size.height) / 2;
        let _ = window.set_position(tauri::Position::Physical(tauri::PhysicalPosition::new(
            x as i32, y as i32,
        )));
    } else {
        let _ = window.center();
    }

    window
        .show()
        .map_err(|e| format!("显示助手弹窗失败: {}", e))?;
    window
        .set_focus()
        .map_err(|e| format!("聚焦助手弹窗失败: {}", e))?;
    let _ = window.emit("assistant-focus-input", ());

    Ok(())
}

pub fn register_assistant_shortcut<R: Runtime>(
    app: &AppHandle<R>,
    shortcut: &str,
) -> Result<String, String> {
    let shortcut = parse_shortcut(shortcut)?;
    let global_shortcut = app.global_shortcut();

    let _ = global_shortcut.unregister_all();
    global_shortcut
        .register(shortcut)
        .map_err(|e| format!("注册全局快捷键失败: {}", e))?;

    Ok(shortcut.to_string())
}

pub fn setup_assistant<R: Runtime>(
    app: &AppHandle<R>,
    state: &State<'_, AppState>,
) -> Result<(), String> {
    let handler = GlobalShortcutBuilder::new()
        .with_handler(|app, _shortcut, event| {
            if event.state() == ShortcutState::Pressed {
                let _ = toggle_assistant_window_internal(app);
            }
        })
        .build();

    // Try to register plugin, but don't fail if it errors
    if let Err(e) = app.plugin(handler) {
        eprintln!(
            "Warning: Failed to initialize global shortcut plugin: {}",
            e
        );
        return Ok(()); // Return Ok to not block app startup
    }

    let shortcut = {
        let db = state.db.lock().unwrap();
        db.get_assistant_shortcut()
            .unwrap_or_else(|_| "CommandOrControl+Shift+Space".to_string())
    };

    // Try to register shortcut, but don't fail if it errors
    if let Err(e) = register_assistant_shortcut(app, &shortcut) {
        eprintln!("Warning: Failed to register assistant shortcut: {}", e);
    }

    // Don't create window at startup - it will be created on first use
    // ensure_assistant_window(app)?;

    Ok(())
}

#[tauri::command]
pub fn get_assistant_settings(state: State<'_, AppState>) -> Result<AssistantSettings, String> {
    let shortcut = {
        let db = state.db.lock().unwrap();
        db.get_assistant_shortcut().map_err(|e| e.to_string())?
    };

    Ok(AssistantSettings { shortcut })
}

#[tauri::command]
pub fn update_assistant_shortcut(
    app: AppHandle,
    state: State<'_, AppState>,
    shortcut: String,
) -> Result<AssistantSettings, String> {
    let normalized = register_assistant_shortcut(&app, &shortcut)?;

    {
        let db = state.db.lock().unwrap();
        db.update_assistant_shortcut(&normalized)
            .map_err(|e| e.to_string())?;
    }

    Ok(AssistantSettings {
        shortcut: normalized,
    })
}

#[tauri::command]
pub fn toggle_assistant_window(app: AppHandle) -> Result<(), String> {
    toggle_assistant_window_internal(&app)
}

#[tauri::command]
pub fn hide_assistant_window(app: AppHandle) -> Result<(), String> {
    hide_assistant_window_internal(&app)
}
