//! 数据层：读取本地 data/*.json 期数，以及 MinIO 上的成片清单与文档列表。

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const BASE: &str = "http://192.168.90.46:9000/vid/";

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

#[derive(Clone, Debug)]
pub struct VideoItem {
    pub name: String,
    pub date: String,
    pub href: String,
    pub bytes: u64,
    pub updated_at: String,
}

#[derive(Clone, Debug)]
pub struct DocItem {
    pub key: String,
    pub name: String,
    pub size: u64,
    pub updated_at: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Episodes,
    Videos,
    Docs,
}

pub struct State {
    pub root: PathBuf,
    pub page: Page,
    pub status: String,
    // 期数
    pub episodes: Vec<Episode>,
    pub selected: Option<usize>,
    // 成片库
    pub videos: Vec<VideoItem>,
    pub selected_video: Option<usize>,
    // 文档
    pub docs: Vec<DocItem>,
    pub selected_doc: Option<usize>,
    pub doc_text: String,
}

impl State {
    pub fn new() -> Self {
        let root = std::env::var("RUNE_STUDIO_ROOT")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from(r"E:\git\vid"));
        let mut state = Self {
            root,
            page: Page::Episodes,
            status: String::new(),
            episodes: Vec::new(),
            selected: None,
            videos: Vec::new(),
            selected_video: None,
            docs: Vec::new(),
            selected_doc: None,
            doc_text: String::new(),
        };
        state.reload();
        state
    }

    pub fn set_page(&mut self, page: Page) {
        self.page = page;
        self.reload();
    }

    pub fn reload(&mut self) {
        match self.page {
            Page::Episodes => {
                self.episodes = scan(&self.root);
                if self.selected.map_or(true, |i| i >= self.episodes.len()) {
                    self.selected = if self.episodes.is_empty() {
                        None
                    } else {
                        Some(0)
                    };
                }
                self.status = format!("{} 期 · {}", self.episodes.len(), self.root.display());
            }
            Page::Videos => match fetch_videos() {
                Ok(v) => {
                    self.videos = v;
                    if self.selected_video.map_or(true, |i| i >= self.videos.len()) {
                        self.selected_video = if self.videos.is_empty() {
                            None
                        } else {
                            Some(0)
                        };
                    }
                    self.status = format!("成片库 {} 条", self.videos.len());
                }
                Err(e) => self.status = format!("成片库加载失败：{}", e),
            },
            Page::Docs => match fetch_docs() {
                Ok(d) => {
                    self.docs = d;
                    if self.selected_doc.map_or(true, |i| i >= self.docs.len()) {
                        self.selected_doc = if self.docs.is_empty() { None } else { Some(0) };
                    }
                    self.status = format!("文档 {} 个", self.docs.len());
                    if let Some(i) = self.selected_doc {
                        self.load_doc(i);
                    } else {
                        self.doc_text.clear();
                    }
                }
                Err(e) => self.status = format!("文档加载失败：{}", e),
            },
        }
    }

    pub fn select(&mut self, index: usize) {
        self.selected = Some(index);
    }

    pub fn select_video(&mut self, index: usize) {
        self.selected_video = Some(index);
    }

    pub fn select_doc(&mut self, index: usize) {
        self.selected_doc = Some(index);
        self.load_doc(index);
    }

    fn load_doc(&mut self, index: usize) {
        let Some(doc) = self.docs.get(index).cloned() else {
            return;
        };
        match http_get(&(BASE.to_string() + &encode_path(&doc.key))) {
            Ok(text) => self.doc_text = text,
            Err(e) => self.doc_text = format!("加载失败：{}", e),
        }
    }

    pub fn selected_episode(&self) -> Option<&Episode> {
        self.selected.and_then(|i| self.episodes.get(i))
    }

    pub fn selected_video_item(&self) -> Option<&VideoItem> {
        self.selected_video.and_then(|i| self.videos.get(i))
    }

    pub fn selected_doc_item(&self) -> Option<&DocItem> {
        self.selected_doc.and_then(|i| self.docs.get(i))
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
        self.open_url(&(BASE.to_string() + "index.html"));
    }

    pub fn play_selected_video(&mut self) {
        if let Some(v) = self.selected_video_item() {
            let url = BASE.to_string() + &encode_path(&v.href);
            self.open_url(&url);
        }
    }

    pub fn open_selected_doc_raw(&mut self) {
        if let Some(d) = self.selected_doc_item() {
            let url = BASE.to_string() + &encode_path(&d.key);
            self.open_url(&url);
        }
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

fn http_get(url: &str) -> Result<String, String> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?;
    let res = client.get(url).send().map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err(format!("HTTP {}", res.status()));
    }
    res.text().map_err(|e| e.to_string())
}

/// 路径按段做百分号编码（中文文件名需要）。
pub fn encode_path(path: &str) -> String {
    let mut out = String::new();
    for (i, seg) in path.split('/').enumerate() {
        if i > 0 {
            out.push('/');
        }
        for b in seg.as_bytes() {
            let c = *b as char;
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '~') {
                out.push(c);
            } else {
                out.push_str(&format!("%{:02X}", b));
            }
        }
    }
    out
}

pub fn fetch_videos() -> Result<Vec<VideoItem>, String> {
    let text = http_get(&(BASE.to_string() + "manifest.json"))?;
    let v: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for it in v.as_array().into_iter().flatten() {
        let object = |k: &str| it.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
        out.push(VideoItem {
            name: object("name"),
            date: object("date"),
            href: object("href"),
            bytes: it.get("bytes").and_then(|x| x.as_u64()).unwrap_or(0),
            updated_at: object("updatedAt"),
        });
    }
    Ok(out)
}

pub fn parse_docs_xml(xml: &str) -> Vec<DocItem> {
    let mut out = Vec::new();
    for block in xml.split("<Contents>").skip(1) {
        let get = |tag: &str| -> String {
            block
                .split(&format!("<{}>", tag))
                .nth(1)
                .and_then(|s| s.split(&format!("</{}>", tag)).next())
                .unwrap_or("")
                .to_string()
        };
        let key = get("Key");
        if key.is_empty() || !key.starts_with("docs/") {
            continue;
        }
        let name = key.rsplit('/').next().unwrap_or(&key).to_string();
        out.push(DocItem {
            name,
            size: get("Size").parse().unwrap_or(0),
            updated_at: get("LastModified"),
            key,
        });
    }
    out
}

pub fn fetch_docs() -> Result<Vec<DocItem>, String> {
    let url = BASE.to_string() + "?list-type=2&prefix=docs%2F&max-keys=500";
    let xml = http_get(&url)?;
    let mut docs = parse_docs_xml(&xml);
    docs.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
    Ok(docs)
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

    #[test]
    fn encodes_chinese_path_segments() {
        assert_eq!(encode_path("docs/a b/c.md"), "docs/a%20b/c.md");
        assert!(encode_path("docs/文档.md").starts_with("docs/%E6%96%87"));
    }

    #[test]
    fn parses_docs_listing_xml() {
        let xml = r#"<ListBucketResult><Contents><Key>docs/2026-12-11/a.md</Key><LastModified>2026-12-11T01:00:00.000Z</LastModified><Size>123</Size></Contents><Contents><Key>videos/x/y.mp4</Key><Size>9</Size></Contents></ListBucketResult>"#;
        let docs = parse_docs_xml(xml);
        assert_eq!(docs.len(), 1);
        assert_eq!(docs[0].name, "a.md");
        assert_eq!(docs[0].size, 123);
    }
}
