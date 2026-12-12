//! 读取 `data/*.json`，把每一期视频脚本变成可浏览的条目。

use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct Item {
    pub headline: String,
    pub tag: String,
}

#[derive(Clone, Debug)]
pub struct Episode {
    pub date: String,
    pub slug: String,
    pub script: PathBuf,
    pub title: String,
    pub items: Vec<Item>,
    pub video: Option<PathBuf>,
}

impl Episode {
    pub fn label(&self) -> String {
        if self.slug.is_empty() {
            self.date.clone()
        } else {
            format!("{} · {}", self.date, self.slug)
        }
    }

    pub fn status(&self) -> &'static str {
        if self.video.is_some() {
            "已出片"
        } else {
            "仅脚本"
        }
    }
}

pub struct State {
    pub root: PathBuf,
    pub episodes: Vec<Episode>,
    pub selected: Option<usize>,
    pub status: String,
}

impl State {
    pub fn new() -> Self {
        let root = std::env::var("RUNE_STUDIO_ROOT")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from(r"E:\git\vid"));
        let mut state = Self {
            root,
            episodes: Vec::new(),
            selected: None,
            status: String::new(),
        };
        state.reload();
        if !state.episodes.is_empty() {
            state.selected = Some(0);
        }
        state
    }

    pub fn reload(&mut self) {
        self.episodes = scan(&self.root);
        if let Some(i) = self.selected {
            if i >= self.episodes.len() {
                self.selected = None;
            }
        }
        self.status = format!("{} 期 · {}", self.episodes.len(), self.root.display());
    }

    pub fn select(&mut self, index: usize) {
        self.selected = Some(index);
    }

    pub fn selected_episode(&self) -> Option<&Episode> {
        self.selected.and_then(|i| self.episodes.get(i))
    }

    pub fn open_video(&mut self) {
        if let Some(v) = self.selected_episode().and_then(|e| e.video.clone()) {
            self.open(&v);
        } else {
            self.status = "这一期还没有成片".to_string();
        }
    }

    pub fn open_script(&mut self) {
        if let Some(p) = self.selected_episode().map(|e| e.script.clone()) {
            self.open(&p);
        }
    }

    pub fn open_library(&mut self) {
        self.open_url("http://192.168.90.46:9000/vid/index.html");
    }

    pub fn open(&mut self, path: &Path) {
        #[cfg(windows)]
        {
            let _ = std::process::Command::new("explorer").arg(path).spawn();
        }
        self.status = format!("打开 {}", path.display());
    }

    pub fn open_url(&mut self, url: &str) {
        #[cfg(windows)]
        {
            let _ = std::process::Command::new("cmd")
                .args(["/C", "start", "", url])
                .spawn();
        }
        self.status = format!("打开 {}", url);
    }
}

pub fn scan(root: &Path) -> Vec<Episode> {
    let data = root.join("data");
    let Ok(entries) = fs::read_dir(&data) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        // 只认流水线的期数脚本；data/ 下还有发布 payload 等其它 JSON。
        let is_episode = path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with("ai-news-"));
        if !is_episode {
            continue;
        }
        if let Some(ep) = parse_episode(root, &path) {
            out.push(ep);
        }
    }
    out.sort_by(|a, b| (b.date.as_str(), b.slug.as_str()).cmp(&(a.date.as_str(), a.slug.as_str())));
    out
}

fn parse_episode(root: &Path, path: &Path) -> Option<Episode> {
    let text = fs::read_to_string(path).ok()?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    let date = v.get("date")?.as_str()?.to_string();
    let stem = path.file_stem()?.to_str()?.to_string();
    let slug = stem
        .strip_prefix("ai-news-")
        .and_then(|s| s.strip_prefix(&format!("{}-", date)))
        .unwrap_or("")
        .to_string();

    let title = v
        .get("intro")
        .and_then(|i| i.get("title"))
        .and_then(|t| t.as_str())
        .unwrap_or("未命名")
        .to_string();

    let items = v
        .get("items")
        .and_then(|i| i.as_array())
        .map(|arr| {
            arr.iter()
                .map(|it| Item {
                    headline: it
                        .get("headline")
                        .and_then(|h| h.as_str())
                        .unwrap_or("")
                        .to_string(),
                    tag: it
                        .get("tag")
                        .and_then(|t| t.as_str())
                        .unwrap_or("")
                        .to_string(),
                })
                .collect()
        })
        .unwrap_or_default();

    // 成片命名：out/ai-news-<date>[-<slug>]-portrait.mp4
    let out = root.join("out");
    let candidates = if slug.is_empty() {
        vec![out.join(format!("ai-news-{}-portrait.mp4", date))]
    } else {
        vec![
            out.join(format!("ai-news-{}-{}-portrait.mp4", date, slug)),
            out.join(format!("ai-news-{}-portrait.mp4", date)),
        ]
    };
    let video = candidates.into_iter().find(|p| p.exists());

    Some(Episode {
        date,
        slug,
        script: path.to_path_buf(),
        title,
        items,
        video,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_episode_from_script() {
        let dir = std::env::temp_dir().join(format!("rune-studio-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("ai-news-2026-12-11-demo.json");
        std::fs::write(
            &path,
            r#"{"date":"2026-12-11","intro":{"title":"测试"},"items":[{"headline":"A","tag":"T"}]}"#,
        )
        .unwrap();
        let ep = parse_episode(&dir, &path).unwrap();
        assert_eq!(ep.date, "2026-12-11");
        assert_eq!(ep.slug, "demo");
        assert_eq!(ep.title, "测试");
        assert_eq!(ep.items.len(), 1);
        assert!(ep.video.is_none());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn label_includes_slug_when_present() {
        let ep = Episode {
            date: "2026-12-11".into(),
            slug: "nb3".into(),
            script: PathBuf::new(),
            title: "t".into(),
            items: vec![],
            video: None,
        };
        assert_eq!(ep.label(), "2026-12-11 · nb3");
    }
}
