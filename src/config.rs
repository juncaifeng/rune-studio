//! 可移植的用户配置：只保存路径与服务地址，不保存密码。

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct ConfigFile {
    #[serde(default)]
    vid_root: Option<String>,
    #[serde(default)]
    opencode_base_url: Option<String>,
}

#[derive(Clone, Debug)]
pub struct LoadedConfig {
    pub vid_root: PathBuf,
    pub opencode_base_url: String,
    pub error: Option<String>,
}

pub fn config_path() -> PathBuf {
    if let Ok(path) = std::env::var("RUNE_STUDIO_CONFIG") {
        if !path.trim().is_empty() {
            return PathBuf::from(path);
        }
    }
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("rune-studio")
        .join("config.json")
}

fn read_config() -> (ConfigFile, Option<String>) {
    let path = config_path();
    if !path.exists() {
        return (ConfigFile::default(), None);
    }
    match fs::read_to_string(&path)
        .map_err(|e| e.to_string())
        .and_then(|text| serde_json::from_str::<ConfigFile>(&text).map_err(|e| e.to_string()))
    {
        Ok(config) => (config, None),
        Err(error) => (
            ConfigFile::default(),
            Some(format!("{}：{}", path.display(), error)),
        ),
    }
}

fn legacy_or_local_vid() -> PathBuf {
    // 兼容已有开发机；没有该目录时使用当前目录下的 vid，而不是要求相同盘符。
    let legacy = PathBuf::from(r"E:\git\vid");
    if legacy.is_dir() {
        return legacy;
    }
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("vid")
}

pub fn load() -> LoadedConfig {
    let (file, error) = read_config();
    let vid_root = std::env::var("RUNE_STUDIO_ROOT")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            file.vid_root
                .filter(|v| !v.trim().is_empty())
                .map(PathBuf::from)
        })
        .unwrap_or_else(legacy_or_local_vid);
    let opencode_base_url = std::env::var("OPENCODE_BASE_URL")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .or(file.opencode_base_url.filter(|v| !v.trim().is_empty()))
        .unwrap_or_else(|| "http://127.0.0.1:4096".into());
    LoadedConfig {
        vid_root,
        opencode_base_url,
        error,
    }
}

pub fn write_config(vid_root: &Path, opencode_url: Option<&str>) -> Result<PathBuf, String> {
    write_config_to(&config_path(), vid_root, opencode_url)
}

fn write_config_to(
    path: &Path,
    vid_root: &Path,
    opencode_url: Option<&str>,
) -> Result<PathBuf, String> {
    let absolute = if vid_root.is_absolute() {
        vid_root.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|e| e.to_string())?
            .join(vid_root)
    };
    let mut value = match fs::read_to_string(path) {
        Ok(text) => serde_json::from_str::<serde_json::Value>(&text).map_err(|e| e.to_string())?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => serde_json::json!({}),
        Err(e) => return Err(e.to_string()),
    };
    let object = value
        .as_object_mut()
        .ok_or_else(|| "配置文件顶层必须是 JSON 对象".to_string())?;
    object.insert(
        "vid_root".into(),
        serde_json::Value::String(absolute.to_string_lossy().into_owned()),
    );
    if let Some(url) = opencode_url {
        object.insert(
            "opencode_base_url".into(),
            serde_json::Value::String(url.to_string()),
        );
    } else if !object.contains_key("opencode_base_url") {
        object.insert(
            "opencode_base_url".into(),
            serde_json::Value::String("http://127.0.0.1:4096".into()),
        );
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(
        path,
        serde_json::to_string_pretty(&value).map_err(|e| e.to_string())? + "\n",
    )
    .map_err(|e| e.to_string())?;
    Ok(path.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::write_config_to;
    use std::fs;
    use std::path::Path;

    #[test]
    fn config_write_preserves_unrelated_fields_and_never_stores_passwords() {
        let root = std::env::temp_dir().join(format!("rune-config-{}", std::process::id()));
        let path = root.join("config.json");
        fs::create_dir_all(&root).unwrap();
        fs::write(
            &path,
            r#"{"team":"video","opencode_base_url":"http://old:1"}"#,
        )
        .unwrap();
        write_config_to(&path, Path::new("fixture"), None).unwrap();
        let value: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(value.get("team").and_then(|v| v.as_str()), Some("video"));
        assert_eq!(
            value.get("opencode_base_url").and_then(|v| v.as_str()),
            Some("http://old:1")
        );
        assert!(value.get("opencode_base_url").is_some());
        assert!(!fs::read_to_string(&path).unwrap().contains("password"));
        let _ = fs::remove_dir_all(root);
    }
}
