use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

const SETTINGS_FILENAME: &str = "k2-settings.toml";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AppSettings {
    pub export_format: String,
    pub theme: String,
    pub current_threshold: f64,
    pub start_threshold: f64,
    pub delay_pause: u32,
    pub export_path: String,
    pub debug_mode: bool,
    pub recording_mode: String,
    pub auto_save_db: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            export_format: "csv".into(),
            theme: "light".into(),
            current_threshold: 0.08,
            start_threshold: 0.08,
            delay_pause: 5,
            export_path: String::new(),
            debug_mode: false,
            recording_mode: "auto".into(),
            auto_save_db: true,
        }
    }
}

pub fn settings_path() -> PathBuf {
    let base_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from("."));
    base_dir.join(SETTINGS_FILENAME)
}

fn format_toml(settings: &AppSettings) -> Result<String, String> {
    let body = toml::to_string_pretty(settings).map_err(|e| format!("TOML serialize failed: {}", e))?;
    Ok(format!(
        "# WITRN K2 Tool 配置文件（位于程序根目录，可直接编辑）\n\n{}",
        body
    ))
}

fn write_atomic(path: &Path, content: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create settings dir: {}", e))?;
        }
    }
    let tmp_name = format!(
        "k2-settings.{}.{}.tmp",
        std::process::id(),
        uuid::Uuid::new_v4().simple()
    );
    let tmp = match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p.join(tmp_name),
        _ => PathBuf::from(tmp_name),
    };
    std::fs::write(&tmp, content).map_err(|e| format!("Failed to write temp settings: {}", e))?;
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("Failed to replace settings file: {}", e));
    }
    Ok(())
}

pub fn load_from(path: &Path) -> Result<AppSettings, String> {
    if !path.exists() {
        let defaults = AppSettings::default();
        let content = format_toml(&defaults)?;
        write_atomic(path, &content)?;
        return Ok(defaults);
    }
    let raw = std::fs::read_to_string(path)
        .map_err(|e| format!("Failed to read settings file: {}", e))?;
    toml::from_str::<AppSettings>(&raw)
        .map_err(|e| format!("Invalid TOML settings: {}", e))
}

pub fn save_to(path: &Path, settings: &AppSettings) -> Result<(), String> {
    let content = format_toml(settings)?;
    write_atomic(path, &content)
}

pub fn load() -> Result<AppSettings, String> {
    load_from(&settings_path())
}

pub fn save(settings: &AppSettings) -> Result<(), String> {
    save_to(&settings_path(), settings)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toml_settings_roundtrip_and_auto_create() {
        let dir = std::env::temp_dir().join(format!("k2_toml_test_{}", uuid::Uuid::new_v4()));
        let path = dir.join("k2-settings.toml");

        let created = load_from(&path).expect("auto create defaults");
        assert!(path.exists());
        assert_eq!(created.theme, "light");
        assert!(created.auto_save_db);

        let mut modified = created;
        modified.theme = "dark".into();
        modified.current_threshold = 0.15;
        modified.export_path = "D:/exports".into();
        save_to(&path, &modified).expect("save modified");

        let raw = std::fs::read_to_string(&path).unwrap();
        assert!(raw.contains("theme = \"dark\""));
        assert!(raw.contains("currentThreshold = 0.15"));

        let reloaded = load_from(&path).expect("reload");
        assert_eq!(reloaded.theme, "dark");
        assert!((reloaded.current_threshold - 0.15).abs() < 1e-6);
        assert_eq!(reloaded.export_path, "D:/exports");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
