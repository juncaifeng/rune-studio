//! 数据层：读取本地 data/*.json 期数，以及 MinIO 上的成片清单与文档列表。

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const BASE: &str = "http://192.168.90.46:9000/vid/";

#[derive(Clone, Debug)]
pub struct Item {
    pub headline: String,
    pub tag: String,
}

#[derive(Clone, Debug, Default)]
pub struct EpisodeMaterial {
    pub doc_key: String,
    pub name: String,
    pub url: String,
    pub title: String,
}

#[derive(Clone, Debug)]
pub struct Episode {
    pub date: String,
    pub slug: String,
    pub script: PathBuf,
    pub title: String,
    pub items: Vec<Item>,
    pub video: Option<PathBuf>,
    pub material: Option<EpisodeMaterial>,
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
    Agent,
}

pub type Waker = Arc<dyn Fn() + Send + Sync>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Task {
    Render,
    Ingest,
}

#[derive(Clone, Debug, serde::Deserialize)]
pub struct PreflightCheck {
    #[allow(dead_code)]
    pub id: String,
    pub label: String,
    pub status: String,
    pub message: String,
}

#[derive(Clone, Debug, serde::Deserialize)]
pub struct PreflightReport {
    pub ready: bool,
    pub checks: Vec<PreflightCheck>,
}

pub struct DocImages {
    pub map: HashMap<String, rune::Image>,
    pub total: usize,
    pub loaded: usize,
    pub failed: usize,
}

#[derive(Clone, Debug)]
pub struct PublishDraft {
    pub path: PathBuf,
    pub title: String,
    pub content: String,
    pub tags: Vec<String>,
    pub video_key: String,
    pub source: String,
    pub ready: bool,
    pub checks: Vec<PreflightCheck>,
}

pub struct State {
    pub root: PathBuf,
    pub page: Page,
    pub status: String,
    pub startup_checks: Vec<PreflightCheck>,
    // 渲染
    pub rendering: bool,
    pub render_log: Arc<Mutex<String>>,
    pub render_exit: Arc<Mutex<Option<i32>>>,
    pub log_shown: String,
    pub waker: Option<Waker>,
    pub task: Option<Task>,
    pub progress: u32,
    pub render_progress: Arc<Mutex<u32>>,
    pub query: rune::TextEdit,
    pub image_cache: Option<Arc<rune::ImageCache>>,
    pub uploading: bool,
    pub upload_result: Arc<Mutex<Option<(bool, String)>>>,
    pub published: HashSet<String>,
    // 内嵌播放
    pub player: Option<rune::Player>,
    // 新建期
    pub new_open: bool,
    pub new_date: rune::TextEdit,
    pub new_slug: rune::TextEdit,
    pub new_title: rune::TextEdit,
    pub new_docs: Vec<DocItem>,
    pub new_docs_error: String,
    pub new_material: Option<usize>,
    pub new_material_title: String,
    pub new_material_note: String,
    pub edit_title: rune::TextEdit,
    pub edit_subtitle: rune::TextEdit,
    // 链接导入
    pub import_url: rune::TextEdit,
    // 期数
    pub episodes: Vec<Episode>,
    pub selected: Option<usize>,
    // 成片库
    pub videos: Vec<VideoItem>,
    pub selected_video: Option<usize>,
    pub publish_draft: Option<PublishDraft>,
    pub publish_copied: bool,
    // 文档
    pub docs: Vec<DocItem>,
    pub selected_doc: Option<usize>,
    pub doc_text: String,
    pub preflight: Option<PreflightReport>,
    pub preflight_error: String,
    pub doc_images: Arc<Mutex<DocImages>>,
    doc_img_shown: (usize, usize, usize, usize, usize),
    doc_gen: Arc<AtomicU64>,
    pub agent_tasks: Arc<Mutex<Vec<crate::agent::AgentTask>>>,
    pub agent_shown: Vec<crate::agent::AgentTask>,
    pub selected_agent: Option<usize>,
    pub agent_relink_at: u64,
}

impl State {
    pub fn new() -> Self {
        let root = crate::config::load().vid_root;
        let startup_checks = crate::resources::startup_checks(&root);
        let agent_tasks = crate::agent::load_agent_runs(&root);
        let agent_shown = agent_tasks.clone();
        let selected_agent = if agent_shown.is_empty() {
            None
        } else {
            Some(0)
        };
        let mut state = Self {
            root,
            page: Page::Episodes,
            status: String::new(),
            startup_checks,
            rendering: false,
            render_log: Arc::new(Mutex::new(String::new())),
            render_exit: Arc::new(Mutex::new(None)),
            log_shown: String::new(),
            waker: None,
            task: None,
            progress: 0,
            render_progress: Arc::new(Mutex::new(0)),
            query: rune::TextEdit::new(""),
            image_cache: None,
            uploading: false,
            upload_result: Arc::new(Mutex::new(None)),
            published: load_published(),
            player: None,
            new_open: false,
            new_date: rune::TextEdit::new(""),
            new_slug: rune::TextEdit::new(""),
            new_title: rune::TextEdit::new(""),
            new_docs: Vec::new(),
            new_docs_error: String::new(),
            new_material: None,
            new_material_title: String::new(),
            new_material_note: String::new(),
            edit_title: rune::TextEdit::new(""),
            edit_subtitle: rune::TextEdit::new(""),
            import_url: rune::TextEdit::new(""),
            episodes: Vec::new(),
            selected: None,
            videos: Vec::new(),
            selected_video: None,
            publish_draft: None,
            publish_copied: false,
            docs: Vec::new(),
            selected_doc: None,
            doc_text: String::new(),
            preflight: None,
            preflight_error: String::new(),
            doc_images: Arc::new(Mutex::new(DocImages {
                map: HashMap::new(),
                total: 0,
                loaded: 0,
                failed: 0,
            })),
            doc_img_shown: (0, 0, 0, 0, 0),
            doc_gen: Arc::new(AtomicU64::new(0)),
            agent_tasks: Arc::new(Mutex::new(agent_tasks)),
            agent_shown,
            selected_agent,
            agent_relink_at: 0,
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
                if self.selected.is_none_or(|i| i >= self.episodes.len()) {
                    self.selected = if self.episodes.is_empty() {
                        None
                    } else {
                        Some(0)
                    };
                }
                self.status = format!("{} 期 · {}", self.episodes.len(), self.root.display());
                self.refresh_preflight();
            }
            Page::Videos => match fetch_videos() {
                Ok(v) => {
                    self.videos = v;
                    if self.selected_video.is_none_or(|i| i >= self.videos.len()) {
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
                    if self.selected_doc.is_none_or(|i| i >= self.docs.len()) {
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
            Page::Agent => {
                self.poll_agent();
                if self
                    .selected_agent
                    .is_none_or(|i| i >= self.agent_shown.len())
                {
                    self.selected_agent = if self.agent_shown.is_empty() {
                        None
                    } else {
                        Some(0)
                    };
                }
                self.status = format!("{} 个创作任务", self.agent_shown.len());
                self.load_agent_edit_fields();
            }
        }
    }

    pub fn select(&mut self, index: usize) {
        self.selected = Some(index);
        self.refresh_preflight();
    }

    pub fn select_video(&mut self, index: usize) {
        self.selected_video = Some(index);
        self.player = None;
        self.publish_draft = None;
        self.publish_copied = false;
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
            Ok(text) => {
                self.doc_text = text.clone();
                self.start_doc_images(&doc.key, &text);
            }
            Err(e) => {
                self.doc_text = format!("加载失败：{}", e);
                if let Ok(mut st) = self.doc_images.lock() {
                    st.map.clear();
                    st.total = 0;
                    st.loaded = 0;
                    st.failed = 0;
                }
            }
        }
    }

    /// 文档正文里的图片：后台逐张下载，下载完交给 Rune ImageCache 解码并唤醒重绘。
    fn start_doc_images(&mut self, doc_key: &str, text: &str) {
        let targets = resolve_image_targets(text, doc_key);
        let gen = self.doc_gen.fetch_add(1, Ordering::SeqCst) + 1;
        self.doc_img_shown = (usize::MAX, 0, 0, 0, 0);
        if let Ok(mut st) = self.doc_images.lock() {
            st.map.clear();
            st.total = targets.len();
            st.loaded = 0;
            st.failed = 0;
        }
        if targets.is_empty() {
            return;
        }
        let Some(cache) = self.image_cache.clone() else {
            if let Ok(mut st) = self.doc_images.lock() {
                st.failed = targets.len();
            }
            return;
        };
        let store = Arc::clone(&self.doc_images);
        let gens = Arc::clone(&self.doc_gen);
        let waker = self.waker.clone();
        std::thread::spawn(move || {
            for (key, url) in targets {
                if gens.load(Ordering::SeqCst) != gen {
                    break;
                }
                match http_get_bytes(&url) {
                    Ok(bytes) if !bytes.is_empty() => {
                        let img = cache.load(bytes);
                        if gens.load(Ordering::SeqCst) != gen {
                            break;
                        }
                        if let Ok(mut st) = store.lock() {
                            st.map.insert(key, img);
                            st.loaded += 1;
                        }
                    }
                    _ => {
                        if gens.load(Ordering::SeqCst) != gen {
                            break;
                        }
                        if let Ok(mut st) = store.lock() {
                            st.failed += 1;
                        }
                    }
                }
                if let Some(w) = &waker {
                    w();
                }
            }
        });
    }

    pub fn render_ready(&self) -> bool {
        self.preflight.as_ref().is_some_and(|p| p.ready)
    }

    pub fn preflight_first_issue(&self) -> Option<String> {
        if !self.preflight_error.is_empty() {
            return Some(self.preflight_error.clone());
        }
        self.preflight.as_ref().and_then(|report| {
            report
                .checks
                .iter()
                .find(|c| c.status == "fail")
                .or_else(|| report.checks.iter().find(|c| c.status == "warn"))
                .map(|c| format!("{}：{}", c.label, c.message))
        })
    }

    /// 运行共享的 Node 预检脚本，确保与 agent skill 使用同一套完整性规则。
    pub fn refresh_preflight(&mut self) {
        let Some(ep) = self.selected_episode() else {
            self.preflight = None;
            self.preflight_error.clear();
            return;
        };
        let script = ep.script.clone();
        let root = self.root.clone();
        let result = Command::new("node")
            .current_dir(&root)
            .arg(crate::resources::preflight_script(&root))
            .arg("--script")
            .arg(&script)
            .arg("--root")
            .arg(&root)
            .output();
        match result {
            Ok(out) => {
                let text = String::from_utf8_lossy(&out.stdout);
                match serde_json::from_str::<PreflightReport>(text.trim()) {
                    Ok(report) => {
                        self.preflight = Some(report);
                        self.preflight_error.clear();
                    }
                    Err(e) => {
                        self.preflight = None;
                        self.preflight_error = format!(
                            "预检输出解析失败：{} {}",
                            e,
                            text.chars().take(180).collect::<String>()
                        );
                    }
                }
            }
            Err(e) => {
                self.preflight = None;
                self.preflight_error = format!("无法运行渲染前预检：{}", e);
            }
        }
    }

    pub fn poll_agent(&mut self) -> bool {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        if self.page == Page::Agent && now >= self.agent_relink_at {
            self.agent_relink_at = now.saturating_add(2);
            crate::agent::relink_missing_scripts(&self.agent_tasks, &self.root, &self.waker);
            crate::agent::recover_completed_facts(&self.agent_tasks, &self.root, &self.waker);
        }
        let snapshot = self
            .agent_tasks
            .lock()
            .map(|tasks| tasks.clone())
            .unwrap_or_default();
        if snapshot != self.agent_shown {
            self.agent_shown = snapshot;
            true
        } else {
            false
        }
    }

    pub fn selected_agent_task(&self) -> Option<&crate::agent::AgentTask> {
        self.selected_agent.and_then(|i| self.agent_shown.get(i))
    }

    pub fn select_agent(&mut self, index: usize) {
        self.selected_agent = Some(index);
        self.load_agent_edit_fields();
    }

    pub fn load_agent_edit_fields(&mut self) {
        self.edit_title = rune::TextEdit::new("");
        self.edit_subtitle = rune::TextEdit::new("");
        let Some(task) = self.selected_agent_task() else {
            return;
        };
        if task.script.is_empty() {
            return;
        }
        let Ok(text) = fs::read_to_string(&task.script) else {
            return;
        };
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else {
            return;
        };
        let title = v
            .get("intro")
            .and_then(|i| i.get("title"))
            .and_then(|x| x.as_str())
            .unwrap_or("");
        let subtitle = v
            .get("intro")
            .and_then(|i| i.get("subtitle"))
            .and_then(|x| x.as_str())
            .unwrap_or("");
        self.edit_title = rune::TextEdit::new(title);
        self.edit_subtitle = rune::TextEdit::new(subtitle);
    }

    pub fn save_agent_intro(&mut self) {
        let Some(task) = self.selected_agent_task().cloned() else {
            return;
        };
        if task.script.is_empty() {
            self.status = "还没有可编辑的脚本".to_string();
            return;
        }
        let title = self.edit_title.text.trim().to_string();
        let subtitle = self.edit_subtitle.text.trim().to_string();
        if title.is_empty() {
            self.status = "标题不能为空".to_string();
            return;
        }
        let Ok(text) = fs::read_to_string(&task.script) else {
            self.status = "读取脚本失败".to_string();
            return;
        };
        let Ok(mut v) = serde_json::from_str::<serde_json::Value>(&text) else {
            self.status = "脚本 JSON 无法解析".to_string();
            return;
        };
        let Some(intro) = v.get_mut("intro").and_then(|i| i.as_object_mut()) else {
            self.status = "脚本缺少 intro".to_string();
            return;
        };
        intro.insert("title".into(), serde_json::Value::String(title.clone()));
        intro.insert("subtitle".into(), serde_json::Value::String(subtitle));
        if let Err(e) = fs::write(
            &task.script,
            serde_json::to_string_pretty(&v).unwrap_or_default() + "\n",
        ) {
            self.status = format!("写入脚本失败：{}", e);
            return;
        }
        // 把新标题放到候选首位；预检脚本会重新跑 SELECTED，若新标题不合格仍会失败并显示原因。
        let stem = std::path::Path::new(&task.script)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .trim_start_matches("ai-news-")
            .to_string();
        let titles_path = self.root.join("data").join(format!("titles-{}.json", stem));
        if let Ok(raw) = fs::read_to_string(&titles_path) {
            if let Ok(mut candidates) = serde_json::from_str::<Vec<String>>(&raw) {
                candidates.retain(|c| c != &title);
                candidates.insert(0, title);
                let _ = fs::write(
                    titles_path,
                    serde_json::to_string_pretty(&candidates).unwrap_or_default() + "\n",
                );
            }
        }
        crate::agent::finish_review(
            self.agent_tasks.clone(),
            self.root.clone(),
            task.id,
            self.waker.clone(),
        );
        self.status = "标题已保存，已重新预检".to_string();
    }

    pub fn start_agent_from_selected_doc(&mut self) {
        let Some(doc) = self.selected_doc_item().cloned() else {
            self.status = "先选一篇文档".to_string();
            return;
        };
        self.start_agent_for_doc(doc);
    }

    pub fn start_agent_for_doc(&mut self, doc: DocItem) {
        let id = crate::agent::start_agent_task(
            self.agent_tasks.clone(),
            self.root.clone(),
            doc,
            self.waker.clone(),
        );
        self.page = Page::Agent;
        self.poll_agent();
        self.selected_agent = self.agent_shown.iter().position(|t| t.id == id);
        self.status = "Agent 创作已启动".to_string();
    }

    pub fn continue_agent(&mut self) {
        let Some(task) = self.selected_agent_task().cloned() else {
            return;
        };
        match task.stage {
            crate::agent::AgentStage::ReviewFacts => crate::agent::continue_review(
                self.agent_tasks.clone(),
                self.root.clone(),
                task.id,
                self.waker.clone(),
            ),
            crate::agent::AgentStage::ReviewQa => {
                crate::agent::finish_review(
                    self.agent_tasks.clone(),
                    self.root.clone(),
                    task.id,
                    self.waker.clone(),
                );
            }
            crate::agent::AgentStage::Failed => {
                if task.script.is_empty() {
                    crate::agent::finish_review(
                        self.agent_tasks.clone(),
                        self.root.clone(),
                        task.id,
                        self.waker.clone(),
                    );
                } else {
                    crate::agent::repair_task(
                        self.agent_tasks.clone(),
                        self.root.clone(),
                        task.id,
                        self.waker.clone(),
                    );
                }
            }
            crate::agent::AgentStage::Ready => self.open_agent_script(task.script),
            _ => {}
        }
    }

    pub fn recheck_agent(&mut self) {
        let Some(task) = self.selected_agent_task().cloned() else {
            return;
        };
        crate::agent::finish_review(
            self.agent_tasks.clone(),
            self.root.clone(),
            task.id,
            self.waker.clone(),
        );
    }

    pub fn stop_agent(&mut self) {
        let Some(task) = self.selected_agent_task().cloned() else {
            return;
        };
        crate::agent::stop_task(
            self.agent_tasks.clone(),
            self.root.clone(),
            task.id,
            self.waker.clone(),
        );
    }

    pub fn open_agent_script(&mut self, script: String) {
        if script.is_empty() {
            self.status = "还没有可打开的脚本".to_string();
            return;
        }
        self.page = Page::Episodes;
        self.reload();
        let normalized = script.replace('\\', "/");
        if let Some(i) = self
            .episodes
            .iter()
            .position(|e| e.script.to_string_lossy().replace('\\', "/") == normalized)
        {
            self.selected = Some(i);
            self.refresh_preflight();
        }
    }

    pub fn selected_episode(&self) -> Option<&Episode> {
        self.selected.and_then(|i| self.episodes.get(i))
    }

    pub fn generate_publish_draft(&mut self) {
        self.publish_copied = false;
        let Some(video) = self.selected_video_item().cloned() else {
            self.status = "先选择一个成片".to_string();
            return;
        };
        let slug = video_slug(&video.href);
        let date = if video.date.is_empty() {
            today_in_shanghai()
        } else {
            video.date.clone()
        };
        let draft_slug = if slug.is_empty() {
            let template = video_template(&video.href);
            if template == "ai-news" {
                "daily".to_string()
            } else {
                format!("{}-daily", template)
            }
        } else {
            slug.clone()
        };
        let path = self
            .root
            .join("data")
            .join(format!("xhs-{}-{}.json", draft_slug, date));

        // 不覆盖人工稿件或已发布记录。只有本工具生成的草稿才允许重新生成。
        if path.exists() {
            let existing = fs::read_to_string(&path)
                .ok()
                .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok());
            let Some(existing) = existing else {
                self.status = "既有发布稿无法解析，未覆盖原文件".to_string();
                return;
            };
            if existing.get("generated_by").and_then(|v| v.as_str()) != Some("rune-studio") {
                let title = existing
                    .get("title")
                    .and_then(|v| v.as_str())
                    .unwrap_or(video.name.as_str())
                    .to_string();
                let content = existing
                    .get("content")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let tags = existing
                    .get("tags")
                    .and_then(|v| v.as_array())
                    .map(|items| {
                        items
                            .iter()
                            .filter_map(|v| v.as_str().map(str::to_string))
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default();
                let video_key = existing
                    .get("video_key")
                    .and_then(|v| v.as_str())
                    .unwrap_or(video.href.as_str())
                    .to_string();
                let source = existing
                    .get("source")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let checks = redline_checks(&title, &content, &video_key, &tags);
                let ready = checks.iter().all(|c| c.status != "fail");
                self.status =
                    if existing.get("status").and_then(|v| v.as_str()) == Some("published") {
                        "已载入既有发布记录，未覆盖原文件".to_string()
                    } else {
                        "已载入既有发布稿，未覆盖人工编辑".to_string()
                    };
                self.publish_draft = Some(PublishDraft {
                    path,
                    title,
                    content,
                    tags,
                    video_key,
                    source,
                    ready,
                    checks,
                });
                return;
            }
        }

        let script = scan(&self.root)
            .into_iter()
            .find(|e| e.slug == slug && e.date == date)
            .and_then(|e| fs::read_to_string(e.script).ok())
            .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok());
        let (title, content, source) = match &script {
            Some(v) => {
                let title = v
                    .get("intro")
                    .and_then(|i| i.get("title"))
                    .and_then(|x| x.as_str())
                    .unwrap_or(video.name.as_str())
                    .to_string();
                let mut parts = Vec::new();
                let intro = v
                    .get("intro")
                    .and_then(|i| i.get("voiceover"))
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .trim();
                if !intro.is_empty() {
                    parts.push(intro.to_string());
                    parts.push(String::new());
                }
                if let Some(items) = v.get("items").and_then(|i| i.as_array()) {
                    parts.push("本期重点：".into());
                    for item in items.iter().take(4) {
                        let headline = item.get("headline").and_then(|x| x.as_str()).unwrap_or("");
                        let summary = item.get("summary").and_then(|x| x.as_str()).unwrap_or("");
                        parts.push(format!("· {}：{}", headline, summary));
                    }
                }
                parts.push(String::new());
                parts.push("数据与观点来自官方文章，完整内容见本期视频。".into());
                let material = v.get("material");
                let source = material
                    .and_then(|m| m.get("url"))
                    .and_then(|x| x.as_str())
                    .filter(|x| !x.trim().is_empty())
                    .or_else(|| material.and_then(|m| m.get("doc")).and_then(|x| x.as_str()))
                    .unwrap_or("")
                    .to_string();
                (title, parts.join("\n"), source)
            }
            None => (
                video.name.clone(),
                format!(
                    "{}\n\n数据与观点来自官方文章，完整内容见本期视频。",
                    video.name
                ),
                String::new(),
            ),
        };
        let all_text = format!("{} {} {}", title, content, slug);
        let tags = if all_text.to_lowercase().contains("deepseek") {
            vec![
                "AI".into(),
                "DeepSeek".into(),
                "大模型".into(),
                "CUA".into(),
            ]
        } else if all_text.to_lowercase().contains("minimax") {
            vec![
                "AI".into(),
                "MiniMax".into(),
                "大模型".into(),
                "稀疏注意力".into(),
            ]
        } else {
            vec![
                "AI".into(),
                "大模型".into(),
                "人工智能".into(),
                "科技".into(),
            ]
        };
        let checks = redline_checks(&title, &content, &video.href, &tags);
        let ready = checks.iter().all(|c| c.status != "fail");
        if ready {
            let body = serde_json::json!({
                "title": title,
                "content": content,
                "tags": tags,
                "video_key": video.href,
                "source": source,
                "generated_by": "rune-studio",
            });
            if let Err(e) = fs::write(
                &path,
                serde_json::to_string_pretty(&body).unwrap_or_default() + "\n",
            ) {
                self.status = format!("发布稿写入失败：{}", e);
                return;
            }
            self.status = "发布稿已生成并通过红线检查，可复制后人工发布".to_string();
        } else {
            self.status = "发布稿未通过红线检查，未写入文件；请先修改文案".to_string();
        }
        self.publish_draft = Some(PublishDraft {
            path,
            title,
            content,
            tags,
            video_key: video.href.clone(),
            source,
            ready,
            checks,
        });
    }

    pub fn copy_publish_draft(&mut self) {
        let Some(draft) = &self.publish_draft else {
            self.status = "先生成发布稿".to_string();
            return;
        };
        if !draft.ready {
            self.status = "红线检查未通过，不能复制发布稿".to_string();
            return;
        }
        let clipboard = publish_clipboard_text(&draft.title, &draft.content, &draft.tags);
        let result = (|| -> Result<(), String> {
            let mut child = Command::new("powershell")
                .args([
                    "-NoProfile",
                    "-Command",
                    "[Console]::InputEncoding = [System.Text.Encoding]::UTF8; Set-Clipboard -Value ([Console]::In.ReadToEnd())",
                ])
                .stdin(Stdio::piped())
                .spawn()
                .map_err(|e| e.to_string())?;
            child
                .stdin
                .take()
                .ok_or_else(|| "无法打开剪贴板输入".to_string())?
                .write_all(clipboard.as_bytes())
                .map_err(|e| e.to_string())?;
            let output = child.wait_with_output().map_err(|e| e.to_string())?;
            if output.status.success() {
                Ok(())
            } else {
                Err(String::from_utf8_lossy(&output.stderr).to_string())
            }
        })();
        match result {
            Ok(()) => {
                self.publish_copied = true;
                self.status = "已复制标题、正文与话题；请在发布页核对后人工发布".to_string();
            }
            Err(e) => {
                self.publish_copied = false;
                self.status = format!("复制失败：{}", e);
            }
        }
    }

    pub fn selected_video_item(&self) -> Option<&VideoItem> {
        self.selected_video.and_then(|i| self.videos.get(i))
    }

    pub fn selected_doc_item(&self) -> Option<&DocItem> {
        self.selected_doc.and_then(|i| self.docs.get(i))
    }

    // ---- 内嵌播放 ----

    /// 在当前窗口里播放选中的成片（走 MinIO 公网 URL）。
    pub fn play_embedded(&mut self) {
        let Some(v) = self.selected_video_item() else {
            return;
        };
        let url = BASE.to_string() + &encode_path(&v.href);
        match &self.player {
            Some(p) if p.is_playing() => {
                p.pause();
            }
            Some(p) => {
                p.play();
            }
            None => {
                let p = rune::Player::url(url);
                p.set_looping(true);
                p.play();
                self.player = Some(p);
            }
        }
    }

    // ---- 新建期 ----

    pub fn toggle_new(&mut self) {
        self.new_open = !self.new_open;
        if self.new_open {
            self.new_date = rune::TextEdit::new(today_in_shanghai());
            self.new_slug = rune::TextEdit::new("");
            self.new_title = rune::TextEdit::new("");
            self.new_material = None;
            self.new_material_title.clear();
            self.new_material_note.clear();
            self.reload_new_materials();
        }
    }

    pub fn reload_new_materials(&mut self) {
        match fetch_docs() {
            Ok(docs) => {
                self.new_docs = docs;
                self.new_docs_error.clear();
                if self.new_material.is_some_and(|i| i >= self.new_docs.len()) {
                    self.new_material = None;
                    self.new_material_title.clear();
                    self.new_material_note.clear();
                }
            }
            Err(e) => {
                self.new_docs.clear();
                self.new_docs_error = format!("素材列表加载失败：{}", e);
                self.new_material = None;
                self.new_material_title.clear();
                self.new_material_note.clear();
            }
        }
    }

    /// 新建期表单里点选一篇文章：读取正文，预览由文章生成的主标题，并自动带出日期与 slug。
    pub fn select_new_material(&mut self, index: usize) {
        let Some(doc) = self.new_docs.get(index).cloned() else {
            return;
        };
        let url = BASE.to_string() + &encode_path(&doc.key);
        match http_get(&url) {
            Ok(md) => {
                let draft = draft_from_markdown(&md, &doc.name);
                if let Some(date) = draft.date.as_ref() {
                    self.new_date = rune::TextEdit::new(date.clone());
                }
                if self.new_slug.text.trim().is_empty() {
                    self.new_slug = rune::TextEdit::new(episode_slug_for_doc(&doc.name));
                }
                self.new_material = Some(index);
                self.new_material_title = draft.title.clone();
                self.new_material_note = format!(
                    "{} · {} 个章节 · {}",
                    draft.date.as_deref().unwrap_or("日期未标注"),
                    draft.items.len(),
                    if draft.url.is_empty() {
                        "未标注来源链接"
                    } else {
                        draft.url.as_str()
                    }
                );
                self.status = format!("已关联素材：{}", doc.name);
            }
            Err(e) => {
                self.new_material = None;
                self.new_material_title.clear();
                self.new_material_note.clear();
                self.status = format!("读取素材失败：{}", e);
            }
        }
    }

    pub fn create_episode(&mut self) {
        let date = self.new_date.text.trim().to_string();
        let mut slug = {
            let raw = self.new_slug.text.trim().replace(' ', "-");
            let safe = slug_from_doc_name(&format!("{}.md", raw));
            if safe.is_empty() && !raw.is_empty() {
                // 手动输入了纯中文 slug 时回退到素材名生成的安全 slug
                String::new()
            } else {
                safe
            }
        };
        if date.is_empty() {
            self.status = "日期必填".to_string();
            return;
        }
        if !date.chars().all(|c| c.is_ascii_digit() || c == '-') || date.len() != 10 {
            self.status = "日期格式 YYYY-MM-DD".to_string();
            return;
        }
        let Some(material_index) = self.new_material else {
            self.status = "请先选择一篇素材再创建，不再手填标题".to_string();
            return;
        };
        let Some(doc) = self.new_docs.get(material_index).cloned() else {
            self.status = "选中的素材已不存在，请刷新素材列表".to_string();
            return;
        };
        let url = BASE.to_string() + &encode_path(&doc.key);
        let markdown = match http_get(&url) {
            Ok(md) => md,
            Err(e) => {
                self.status = format!("读取素材失败：{}", e);
                return;
            }
        };
        let draft = draft_from_markdown(&markdown, &doc.name);
        if slug.is_empty() {
            slug = episode_slug_for_doc(&doc.name);
        }
        let stem = if slug.is_empty() {
            format!("ai-news-{}", date)
        } else {
            format!("ai-news-{}-{}", date, slug)
        };
        let path = self.root.join("data").join(format!("{}.json", stem));
        let body = episode_script_json(&draft, &doc, &date);
        match write_episode_json(&path, &body) {
            Ok(_) => {
                self.new_open = false;
                self.page = Page::Episodes;
                self.reload();
                if let Some(i) = self.episodes.iter().position(|e| e.script == path) {
                    self.selected = Some(i);
                }
                self.status = format!(
                    "已新建 {} · 关联素材 {}",
                    path.file_name().unwrap_or_default().to_string_lossy(),
                    doc.name
                );
            }
            Err(e) => self.status = e,
        }
    }

    /// 文档页「开始创作」：直接用当前文章创建一期草稿；已关联过该素材的期数直接打开。
    pub fn start_from_selected_doc(&mut self) {
        let Some(doc) = self.selected_doc_item().cloned() else {
            return;
        };
        let url = BASE.to_string() + &encode_path(&doc.key);
        let markdown = match http_get(&url) {
            Ok(md) => md,
            Err(e) => {
                self.status = format!("读取素材失败：{}", e);
                return;
            }
        };
        let draft = draft_from_markdown(&markdown, &doc.name);
        let existing = self
            .episodes
            .iter()
            .position(|e| e.material.as_ref().is_some_and(|m| m.doc_key == doc.key));
        if let Some(i) = existing {
            self.selected = Some(i);
            self.page = Page::Episodes;
            self.reload();
            self.selected = Some(i);
            self.status = format!("已打开关联该素材的期数：{}", self.episodes[i].label());
            return;
        }
        let date = draft.date.clone().unwrap_or_else(today_in_shanghai);
        let base_slug = episode_slug_for_doc(&doc.name);
        let data_dir = self.root.join("data");
        if let Err(e) = fs::create_dir_all(&data_dir) {
            self.status = format!("创建目录失败：{}", e);
            return;
        }
        let mut path = data_dir.join(format!("ai-news-{}-{}.json", date, base_slug));
        let mut suffix = 2usize;
        while path.exists() && suffix < 100 {
            path = data_dir.join(format!("ai-news-{}-{}-{}.json", date, base_slug, suffix));
            suffix += 1;
        }
        if path.exists() {
            self.status = format!("同名脚本过多：{}", path.display());
            return;
        }
        let body = episode_script_json(&draft, &doc, &date);
        match write_episode_json(&path, &body) {
            Ok(_) => {
                self.page = Page::Episodes;
                self.reload();
                if let Some(i) = self.episodes.iter().position(|e| e.script == path) {
                    self.selected = Some(i);
                }
                self.status = format!("已开始创作：{} · 素材 {}", draft.title, doc.name);
            }
            Err(e) => self.status = e,
        }
    }

    /// 从期数详情跳到对应的关联素材（文档页并选中）。
    pub fn open_material_doc(&mut self, doc_key: String) {
        self.page = Page::Docs;
        self.reload();
        if let Some(i) = self.docs.iter().position(|d| d.key == doc_key) {
            self.selected_doc = Some(i);
            self.load_doc(i);
            self.status = format!("素材：{}", self.docs[i].name);
        } else {
            self.status = format!("素材已不在文档列表：{}", doc_key);
        }
    }

    // ---- 链接导入 ----

    /// 用 `pnpm ingest <url>` 抓取文章并落盘到 docs/。
    pub fn start_ingest(&mut self) {
        if self.task.is_some() {
            return;
        }
        let url = self.import_url.text.trim().to_string();
        if !url.starts_with("http://") && !url.starts_with("https://") {
            self.status = "请输入 http(s) 链接".to_string();
            return;
        }
        if let Ok(mut log) = self.render_log.lock() {
            log.clear();
        }
        if let Ok(mut ex) = self.render_exit.lock() {
            *ex = None;
        }
        self.log_shown.clear();
        self.task = Some(Task::Ingest);
        self.status = "导入中…".to_string();

        let root = self.root.clone();
        let log = Arc::clone(&self.render_log);
        let exit = Arc::clone(&self.render_exit);
        let waker = self.waker.clone();
        std::thread::spawn(move || {
            let mut cmd = Command::new("cmd");
            cmd.current_dir(&root)
                .arg("/C")
                .arg("pnpm")
                .arg("ingest")
                .arg(&url);
            run_command(&mut cmd, log, exit, waker, None);
        });
    }

    /// 启动一次渲染：调用与命令行一致的 `pnpm pipe`，日志流到界面。
    pub fn start_render(&mut self) {
        if self.rendering {
            return;
        }
        let Some(ep) = self.selected_episode().cloned() else {
            self.status = "先选一期".to_string();
            return;
        };
        if !self.render_ready() {
            self.status = match self.preflight_first_issue() {
                Some(issue) => format!("渲染前检查未通过：{}", issue),
                None => "还没有渲染前检查结果，请先刷新或重新选择期数".to_string(),
            };
            return;
        }
        let script_rel = ep
            .script
            .strip_prefix(&self.root)
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_else(|_| ep.script.to_string_lossy().to_string());
        let date = ep.date.clone();
        let slug = ep.slug.clone();

        if let Ok(mut log) = self.render_log.lock() {
            log.clear();
        }
        if let Ok(mut ex) = self.render_exit.lock() {
            *ex = None;
        }
        if let Ok(mut p) = self.render_progress.lock() {
            *p = 0;
        }
        self.progress = 0;
        self.log_shown.clear();
        self.rendering = true;
        self.task = Some(Task::Render);
        self.status = format!("渲染中：{}", ep.label());

        let root = self.root.clone();
        let log = Arc::clone(&self.render_log);
        let exit = Arc::clone(&self.render_exit);
        let progress = Arc::clone(&self.render_progress);
        let waker = self.waker.clone();

        std::thread::spawn(move || {
            let mut cmd = Command::new("cmd");
            cmd.current_dir(&root)
                .arg("/C")
                .arg("pnpm")
                .arg("pipe")
                .arg("news")
                .arg(format!("--date={}", date))
                .arg(format!("--script={}", script_rel))
                .arg("--voice")
                .arg("--tts=http")
                .arg("--sfx=audio/sfx/whoosh-1489.mp3")
                .arg("--gap=700")
                .arg("--render")
                .arg("--variant=portrait")
                .arg("--upload");
            if !slug.is_empty() {
                cmd.arg(format!("--slug={}", slug));
            }
            run_command(&mut cmd, log, exit, waker, Some(progress));
        });
    }

    /// 每帧被 poll 调用：同步日志、检查后台任务是否结束。
    pub fn poll_render(&mut self) -> bool {
        let mut changed = self.poll_agent();
        // 后台上传完成：先刷新文档列表，再保留上传结果提示
        let upload_done = self
            .upload_result
            .lock()
            .ok()
            .and_then(|mut slot| slot.take());
        if let Some((reload, msg)) = upload_done {
            self.uploading = false;
            if reload {
                self.reload();
            }
            self.status = msg;
            changed = true;
        }
        // 文档图片的后台下载 / 解码进度变化也要触发重绘
        let img_snap = self
            .doc_images
            .lock()
            .map(|st| {
                let mut ready = 0usize;
                let mut errs = 0usize;
                for img in st.map.values() {
                    if img.is_ready() {
                        if img.error().is_some() {
                            errs += 1;
                        } else {
                            ready += 1;
                        }
                    }
                }
                (st.total, st.loaded, st.failed, ready, errs)
            })
            .unwrap_or((0, 0, 0, 0, 0));
        if img_snap != self.doc_img_shown {
            self.doc_img_shown = img_snap;
            changed = true;
        }
        if !self.rendering && self.task.is_none() {
            return changed;
        }
        let snapshot = self
            .render_log
            .lock()
            .map(|l| l.clone())
            .unwrap_or_default();
        if snapshot != self.log_shown {
            self.log_shown = snapshot;
            changed = true;
        }
        let pct = self.render_progress.lock().map(|p| *p).unwrap_or(0);
        if pct != self.progress {
            self.progress = pct;
            changed = true;
        }
        let code = self.render_exit.lock().ok().and_then(|c| *c);
        if let Some(code) = code {
            let task = self.task.take();
            if task == Some(Task::Ingest) {
                self.reload();
                self.status = if code == 0 {
                    "导入完成".to_string()
                } else {
                    format!("导入失败，退出码 {}", code)
                };
                changed = true;
            } else {
                self.rendering = false;
                self.reload();
                // reload 会覆盖 status，完成提示要放在后面
                self.status = if code == 0 {
                    "渲染完成，已上传".to_string()
                } else {
                    format!("渲染失败，退出码 {}", code)
                };
                changed = true;
            }
        }
        changed
    }

    /// 弹出 Rune 原生文件选择框（异步，不阻塞事件循环），选完后后台上传。
    pub fn upload_docs_dialog(&mut self, tx: &mut rune::Tx) {
        if self.uploading {
            return;
        }
        let options = rune::FileDialogOptions {
            title: "选择要上传的文档".into(),
            directory: dirs::document_dir().or_else(dirs::home_dir),
            ..Default::default()
        }
        .filter("文档", &["md", "markdown", "txt", "pdf", "docx", "json"])
        .filter("所有文件", &["*"]);
        tx.open_files(options, |s: &mut State, result, _tx| match result {
            Ok(Some(paths)) if !paths.is_empty() => s.start_upload_paths(paths),
            Ok(_) => {}
            Err(e) => s.status = format!("打开文件选择框失败：{}", e),
        });
    }

    fn start_upload_paths(&mut self, paths: Vec<PathBuf>) {
        let date = today_in_shanghai();
        let total = paths.len();
        self.uploading = true;
        self.status = format!("上传中 0/{}…", total);
        if let Ok(mut slot) = self.upload_result.lock() {
            *slot = None;
        }
        let result = Arc::clone(&self.upload_result);
        let waker = self.waker.clone();
        std::thread::spawn(move || {
            let client = match reqwest::blocking::Client::builder()
                .timeout(Duration::from_secs(120))
                .build()
            {
                Ok(c) => c,
                Err(e) => {
                    if let Ok(mut slot) = result.lock() {
                        *slot = Some((false, format!("上传失败：{}", e)));
                    }
                    if let Some(w) = &waker {
                        w();
                    }
                    return;
                }
            };
            let (mut ok, mut first_err) = (0usize, String::new());
            for path in &paths {
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("file");
                let bytes = match fs::read(path) {
                    Ok(b) => b,
                    Err(e) => {
                        if first_err.is_empty() {
                            first_err = format!("读取 {} 失败：{}", name, e);
                        }
                        continue;
                    }
                };
                let key = format!("docs/{}/{}", date, name);
                let url = BASE.to_string() + &encode_path(&key);
                let ctype = match path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.to_ascii_lowercase())
                {
                    Some(e) if e == "png" => "image/png",
                    Some(e) if e == "jpg" || e == "jpeg" => "image/jpeg",
                    Some(e) if e == "gif" => "image/gif",
                    Some(e) if e == "md" => "text/markdown; charset=utf-8",
                    Some(e) if e == "pdf" => "application/pdf",
                    _ => "application/octet-stream",
                };
                match client
                    .put(&url)
                    .header("content-type", ctype)
                    .body(bytes)
                    .send()
                {
                    Ok(r) if r.status().is_success() => ok += 1,
                    Ok(r) => {
                        if first_err.is_empty() {
                            first_err = format!("{}：HTTP {}", name, r.status());
                        }
                    }
                    Err(e) => {
                        if first_err.is_empty() {
                            first_err = format!("{}：{}", name, e);
                        }
                    }
                }
            }
            let msg = if ok == total {
                format!("已上传 {}/{} 个文件到 docs/{}", ok, total, date)
            } else if ok > 0 {
                format!(
                    "已上传 {}/{} 个文件到 docs/{}，{} 个失败",
                    ok,
                    total,
                    date,
                    total - ok
                )
            } else if first_err.is_empty() {
                format!("上传失败：0/{} 个文件", total)
            } else {
                format!("上传失败：{}", first_err)
            };
            if let Ok(mut slot) = result.lock() {
                *slot = Some((ok > 0, msg));
            }
            if let Some(w) = &waker {
                w();
            }
        });
    }

    pub fn toggle_selected_video_published(&mut self) {
        let Some(v) = self.selected_video_item().cloned() else {
            return;
        };
        if self.published.remove(&v.href) {
            self.status = format!("已标记为未发布：{}", v.name);
        } else {
            self.published.insert(v.href.clone());
            self.status = format!("已标记为已发布：{}", v.name);
        }
        save_published(&self.published);
    }

    pub fn selected_video_published(&self) -> bool {
        self.selected_video_item()
            .map(|v| self.published.contains(&v.href))
            .unwrap_or(false)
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

fn video_slug(href: &str) -> String {
    let parts = href.split('/').collect::<Vec<_>>();
    if parts.len() >= 5 {
        parts[parts.len() - 2].to_string()
    } else {
        String::new()
    }
}

fn video_template(href: &str) -> &str {
    href.split('/').nth(1).unwrap_or("episode")
}

fn publish_clipboard_text(title: &str, content: &str, tags: &[String]) -> String {
    let topics = tags
        .iter()
        .map(|tag| format!("#{}", tag.trim().trim_start_matches('#')))
        .filter(|tag| tag.len() > 1)
        .collect::<Vec<_>>()
        .join(" ");
    format!("{}\n\n{}\n\n{}", title.trim(), content.trim(), topics)
}

fn valid_video_key(video_key: &str) -> bool {
    let parts = video_key.split('/').collect::<Vec<_>>();
    parts.len() >= 4
        && parts[0] == "videos"
        && !video_key.contains('\\')
        && !video_key.contains(['?', '#'])
        && parts.iter().all(|part| !part.is_empty() && *part != "..")
        && video_key.ends_with(".mp4")
}

fn redline_checks(
    title: &str,
    content: &str,
    video_key: &str,
    tags: &[String],
) -> Vec<PreflightCheck> {
    let mut checks = Vec::new();
    let cjk = title
        .chars()
        .filter(|c| matches!(c, '\u{4e00}'..='\u{9fff}'))
        .count();
    let words = title
        .split_whitespace()
        .filter(|w| w.chars().next().is_some_and(|c| c.is_ascii_alphabetic()))
        .count();
    let units = cjk + words;
    checks.push(PreflightCheck {
        id: "title".into(),
        label: "标题长度".into(),
        status: if title.trim().is_empty() || units > 20 {
            "fail".into()
        } else {
            "pass".into()
        },
        message: format!("标题 {} 单位（1–20）", units),
    });
    let text = format!("{} {}", title, content).to_lowercase();
    let welfare = [
        "免费",
        "限免",
        "额度",
        "折扣",
        "白嫖",
        "限时",
        "专属优惠",
        "福利",
        "领取",
        "领额度",
        "免费领",
        "降价",
    ];
    let found = welfare
        .iter()
        .copied()
        .filter(|w| text.contains(w))
        .collect::<Vec<_>>();
    checks.push(PreflightCheck {
        id: "welfare".into(),
        label: "福利措辞".into(),
        status: if found.is_empty() { "pass" } else { "fail" }.into(),
        message: if found.is_empty() {
            "无免费/额度/折扣/领取类措辞".into()
        } else {
            format!("命中：{}", found.join("、"))
        },
    });
    let actions = [
        "去用",
        "注册",
        "领取",
        "点击",
        "下载",
        "切换",
        "快去",
        "来用",
        "打开链接",
        "扫码",
        "教程",
    ];
    let found = actions
        .iter()
        .copied()
        .filter(|w| text.contains(w))
        .collect::<Vec<_>>();
    checks.push(PreflightCheck {
        id: "actions".into(),
        label: "引导动作".into(),
        status: if found.is_empty() { "pass" } else { "fail" }.into(),
        message: if found.is_empty() {
            "无去用/注册/领取/点击/下载/切换等引导".into()
        } else {
            format!("命中：{}", found.join("、"))
        },
    });
    let ui_words = [
        "模型选择器",
        "活动页",
        "订单页",
        "二维码",
        "产品截图",
        "界面截图",
        "logo 截图",
        "界面 logo",
    ];
    let found = ui_words
        .iter()
        .copied()
        .filter(|w| text.contains(w))
        .collect::<Vec<_>>();
    checks.push(PreflightCheck {
        id: "ui".into(),
        label: "界面描述".into(),
        status: if found.is_empty() { "pass" } else { "fail" }.into(),
        message: if found.is_empty() {
            "文案未提及其他平台界面/logo/二维码；画面仍以 QA 人工验收为准".into()
        } else {
            format!("命中：{}", found.join("、"))
        },
    });
    checks.push(PreflightCheck {
        id: "key".into(),
        label: "视频来源".into(),
        status: if valid_video_key(video_key) {
            "pass"
        } else {
            "fail"
        }
        .into(),
        message: if valid_video_key(video_key) {
            video_key.to_string()
        } else {
            "必须是 videos/<模板>/<日期>/[slug/]<变体>.mp4 相对路径".into()
        },
    });
    checks.push(PreflightCheck {
        id: "channel".into(),
        label: "渠道红线".into(),
        status: if video_key.starts_with("videos/ai-news/") {
            "pass"
        } else {
            "fail"
        }
        .into(),
        message: if video_key.starts_with("videos/ai-news/") {
            "AI 快讯内容，可进入人工发布".into()
        } else {
            "渠道活动或非 AI 快讯内容不进小红书".into()
        },
    });
    checks.push(PreflightCheck {
        id: "tags".into(),
        label: "话题标签".into(),
        status: if (3..=5).contains(&tags.len()) && tags.iter().all(|tag| !tag.trim().is_empty()) {
            "pass"
        } else {
            "fail"
        }
        .into(),
        message: format!("{} 个标签（要求 3–5 个非空标签）", tags.len()),
    });
    checks
}

fn run_command(
    cmd: &mut Command,
    log: Arc<Mutex<String>>,
    exit: Arc<Mutex<Option<i32>>>,
    waker: Option<Waker>,
    progress: Option<Arc<Mutex<u32>>>,
) {
    match cmd.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn() {
        Ok(mut child) => {
            let mut readers = Vec::new();
            if let Some(out) = child.stdout.take() {
                readers.push(std::thread::spawn({
                    let log = Arc::clone(&log);
                    let waker = waker.clone();
                    let progress = progress.clone();
                    move || read_stream(out, log, waker, progress)
                }));
            }
            if let Some(err) = child.stderr.take() {
                readers.push(std::thread::spawn({
                    let log = Arc::clone(&log);
                    let waker = waker.clone();
                    let progress = progress.clone();
                    move || read_stream(err, log, waker, progress)
                }));
            }
            let code = child.wait().map(|s| s.code().unwrap_or(-1)).unwrap_or(-1);
            for r in readers {
                let _ = r.join();
            }
            if code == 0 {
                if let Some(p) = &progress {
                    if let Ok(mut slot) = p.lock() {
                        *slot = 100;
                    }
                }
            }
            if let Ok(mut ex) = exit.lock() {
                *ex = Some(code);
            }
        }
        Err(e) => {
            if let Ok(mut log) = log.lock() {
                log.push_str(&format!("启动失败：{}\n", e));
            }
            if let Ok(mut ex) = exit.lock() {
                *ex = Some(-1);
            }
        }
    }
    if let Some(w) = waker {
        w();
    }
}

/// 去掉预签名 URL 的 ?X-Amz-... 查询串，避免日志刷屏和泄露临时凭据。
fn sanitize_urls(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    loop {
        let http = rest.find("http://");
        let https = rest.find("https://");
        let start = match (http, https) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            _ => None,
        };
        let Some(start) = start else {
            out.push_str(rest);
            break;
        };
        out.push_str(&rest[..start]);
        let tail = &rest[start..];
        let end = tail
            .find(|c: char| c.is_whitespace() || c == '（' || c == '）')
            .unwrap_or(tail.len());
        let url = &tail[..end];
        let url = match url.find('?') {
            Some(q) => &url[..q],
            None => url,
        };
        out.push_str(url);
        rest = &tail[end..];
    }
    out
}

fn read_stream<R: std::io::Read>(
    reader: R,
    log: Arc<Mutex<String>>,
    waker: Option<Waker>,
    progress: Option<Arc<Mutex<u32>>>,
) {
    // Remotion / TTS 用 \r 在同一条进度行上实时刷新，必须按 \r 或 \n 立即切分，不能等 \n
    let br = BufReader::new(reader);
    for chunk in br.split(b'\r').map_while(Result::ok) {
        let text = String::from_utf8_lossy(&chunk);
        for line in text.split('\n') {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            // Remotion 每帧刷新百分比：只更新进度，不进日志正文；开头的 "渲染 portrait ..." 占位行也不留
            if line.contains("渲染 portrait") && (line.contains('%') || line.ends_with("...")) {
                if line.contains('%') {
                    if let Some(p) = &progress {
                        let digits: String = line
                            .chars()
                            .rev()
                            .skip_while(|c| *c == ' ' || *c == '%')
                            .take_while(|c| c.is_ascii_digit())
                            .collect::<String>()
                            .chars()
                            .rev()
                            .collect();
                        if let Ok(v) = digits.parse::<u32>() {
                            let scaled = 40 + v.min(100) * 50 / 100;
                            if let Ok(mut slot) = p.lock() {
                                if scaled > *slot {
                                    *slot = scaled;
                                }
                            }
                        }
                    }
                }
                if let Some(w) = &waker {
                    w();
                }
                continue;
            }
            // 按流水线阶段估算进度：配音 6 段占 5-29%，组装 35%，渲染 40-90%，上传 92%，首页 96%
            if let Some(p) = &progress {
                let mut next: Option<u32> = None;
                if line.contains("配音") && line.contains("/6") {
                    let n = line
                        .split("/6")
                        .next()
                        .and_then(|s| {
                            s.chars()
                                .rev()
                                .take_while(|c| c.is_ascii_digit())
                                .collect::<String>()
                                .chars()
                                .rev()
                                .collect::<String>()
                                .parse::<u32>()
                                .ok()
                        })
                        .unwrap_or(0);
                    next = Some((5 + n.min(6) * 4).min(29));
                } else if line.contains("渲染") && line.contains("完成") {
                    next = Some(90);
                } else if line.contains("组装") {
                    next = Some(35);
                } else if line.contains("上传") || line.contains("MinIO") || line.contains("put ")
                {
                    next = Some(92);
                } else if line.contains("首页") || line.contains("index.html") {
                    next = Some(96);
                }
                if let Some(v) = next {
                    if let Ok(mut slot) = p.lock() {
                        if v > *slot {
                            *slot = v;
                        }
                    }
                    if let Some(w) = &waker {
                        w();
                    }
                }
            }
            let clean = sanitize_urls(line);
            if let Ok(mut l) = log.lock() {
                l.push_str(&clean);
                l.push('\n');
                if l.len() > 12_000 {
                    let mut cut = l.len() - 8_000;
                    while cut < l.len() && !l.is_char_boundary(cut) {
                        cut += 1;
                    }
                    let tail = l[cut..].to_string();
                    *l = tail;
                }
            }
            if let Some(w) = &waker {
                w();
            }
        }
    }
}

fn published_file() -> PathBuf {
    if let Ok(p) = std::env::var("RUNE_STUDIO_PUBLISHED") {
        if !p.trim().is_empty() {
            return PathBuf::from(p);
        }
    }
    dirs::data_dir()
        .map(|d| d.join("rune-studio").join("published.json"))
        .unwrap_or_else(|| PathBuf::from("published.json"))
}

pub fn parse_published(text: &str) -> HashSet<String> {
    serde_json::from_str::<Vec<String>>(text)
        .map(|v| v.into_iter().collect())
        .unwrap_or_default()
}

fn load_published() -> HashSet<String> {
    fs::read_to_string(published_file())
        .map(|t| parse_published(&t))
        .unwrap_or_default()
}

fn save_published(set: &HashSet<String>) {
    let path = published_file();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let mut list: Vec<String> = set.iter().cloned().collect();
    list.sort();
    if let Ok(text) = serde_json::to_string_pretty(&list) {
        let _ = fs::write(path, text);
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DraftItem {
    pub headline: String,
    pub summary: String,
}

#[derive(Clone, Debug, Default)]
pub struct MaterialDraft {
    pub title: String,
    pub subtitle: String,
    pub url: String,
    pub date: Option<String>,
    pub items: Vec<DraftItem>,
}

fn truncate_chars(s: &str, max: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max {
        chars.into_iter().collect()
    } else {
        let mut out: String = chars.into_iter().take(max.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

fn find_char(chars: &[char], start: usize, target: char) -> Option<usize> {
    let mut depth_paren = 0i32;
    for (offset, &c) in chars.iter().enumerate().skip(start) {
        if target == ')' {
            if c == '(' {
                depth_paren += 1;
            } else if c == ')' {
                if depth_paren == 0 {
                    return Some(offset);
                }
                depth_paren -= 1;
            }
        } else if c == target {
            return Some(offset);
        }
    }
    None
}

/// 去掉 Markdown 行内标记：图片、链接语法、强调符号、零宽锚点。
pub fn strip_md_inline(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::new();
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c == '!' && i + 1 < chars.len() && chars[i + 1] == '[' {
            if let Some(close) = find_char(&chars, i + 2, ']') {
                if close + 1 < chars.len() && chars[close + 1] == '(' {
                    if let Some(end) = find_char(&chars, close + 2, ')') {
                        i = end + 1;
                        continue;
                    }
                }
            }
            i += 2;
            continue;
        }
        if c == '[' {
            if let Some(close) = find_char(&chars, i + 1, ']') {
                if close + 1 < chars.len() && chars[close + 1] == '(' {
                    if let Some(end) = find_char(&chars, close + 2, ')') {
                        for &lc in &chars[i + 1..close] {
                            if lc != '\u{200b}' && lc != '*' && lc != '`' {
                                out.push(lc);
                            }
                        }
                        i = end + 1;
                        continue;
                    }
                }
            }
            i += 1;
            continue;
        }
        if c == '*' || c == '`' || c == '\u{200b}' {
            i += 1;
            continue;
        }
        out.push(c);
        i += 1;
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn extract_date(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    for i in 0..bytes.len().saturating_sub(9) {
        let cand = &text[i..i + 10];
        if cand.len() == 10
            && cand.as_bytes()[4] == b'-'
            && cand.as_bytes()[7] == b'-'
            && cand
                .chars()
                .enumerate()
                .all(|(idx, c)| idx == 4 || idx == 7 || c.is_ascii_digit())
        {
            return Some(cand.to_string());
        }
    }
    None
}

fn clean_heading(text: &str) -> String {
    strip_md_inline(text).trim().to_string()
}

/// 只保留 ASCII 字母数字与连字符：slug 会进入 TTS 片段 id、props 与成片文件名，必须 URL/文件系统安全。
pub fn slug_from_doc_name(name: &str) -> String {
    let stem = name.rsplit_once('.').map(|(s, _)| s).unwrap_or(name);
    let mut out = String::new();
    let mut dash = false;
    for c in stem.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
            dash = false;
        } else if !dash && !out.is_empty() {
            out.push('-');
            dash = true;
        }
    }
    out.trim_matches('-').to_string()
}

/// 素材名里没有任何 ASCII 时，用原名的 FNV-1a 哈希生成稳定的 doc-xxxxxxxx，避免空 slug 或冲突。
pub fn episode_slug_for_doc(name: &str) -> String {
    let base = slug_from_doc_name(name);
    if !base.is_empty() {
        return base;
    }
    let stem = name.rsplit_once('.').map(|(s, _)| s).unwrap_or(name);
    let mut hash: u32 = 2_166_136_261;
    for b in stem.as_bytes() {
        hash ^= u32::from(*b);
        hash = hash.wrapping_mul(16_777_619);
    }
    format!("doc-{:08x}", hash)
}

/// 从导入的文章 Markdown 生成可继续编辑的脚本草稿：标题、摘要与 H2 章节条目。
pub fn draft_from_markdown(md: &str, doc_name: &str) -> MaterialDraft {
    let stem = doc_name
        .rsplit_once('.')
        .map(|(s, _)| s)
        .unwrap_or(doc_name);
    let mut url = String::new();
    let mut date: Option<String> = None;
    for line in md.lines().take(24) {
        let t = line.trim_start().trim_start_matches('>').trim();
        if let Some(v) = t.strip_prefix("来源：").or_else(|| t.strip_prefix("来源:")) {
            let v = v.trim();
            if v.starts_with("http://") || v.starts_with("https://") {
                url = v.split_whitespace().next().unwrap_or(v).to_string();
            }
        }
        if let Some(v) = t.strip_prefix("日期：").or_else(|| t.strip_prefix("日期:")) {
            if let Some(d) = extract_date(v) {
                date = Some(d);
            }
        }
    }

    let lines: Vec<&str> = md.lines().collect();
    let mut h1s: Vec<(usize, String)> = Vec::new();
    for (idx, line) in lines.iter().enumerate() {
        if let Some(rest) = line.trim_start().strip_prefix("# ") {
            let title = clean_heading(rest);
            if !title.is_empty() {
                h1s.push((idx, title));
            }
        }
    }
    let chosen = h1s
        .iter()
        .find(|(_, h)| {
            let lower = h.to_lowercase();
            lower != stem.to_lowercase() && !(h.is_ascii() && h.len() < 4)
        })
        .or_else(|| h1s.last())
        .cloned();
    let (title_idx, title) = match chosen {
        Some((idx, t)) => (idx, truncate_chars(&t, 60)),
        None => (0, truncate_chars(stem, 60)),
    };

    let mut subtitle = String::new();
    for line in lines.iter().skip(title_idx + 1) {
        let t = line.trim();
        if t.is_empty()
            || t.starts_with('#')
            || t.starts_with('>')
            || t.starts_with("![")
            || t.starts_with('|')
            || t.starts_with("```")
            || t.starts_with("- ")
            || t.starts_with("* ")
        {
            continue;
        }
        let plain = strip_md_inline(t);
        if plain.chars().count() >= 8 {
            subtitle = truncate_chars(&plain, 56);
            break;
        }
    }

    let mut items: Vec<DraftItem> = Vec::new();
    let mut current: Option<(String, String)> = None;
    for line in lines.iter().skip(title_idx + 1) {
        let t = line.trim_start();
        if let Some(rest) = t.strip_prefix("## ") {
            if let Some((headline, summary)) = current.take() {
                items.push(DraftItem { headline, summary });
            }
            let heading = clean_heading(rest);
            if !heading.is_empty() {
                current = Some((truncate_chars(&heading, 26), String::new()));
            }
            continue;
        }
        if let Some((_, summary)) = current.as_mut() {
            if summary.is_empty() {
                let tl = line.trim();
                if tl.is_empty()
                    || tl.starts_with('#')
                    || tl.starts_with('>')
                    || tl.starts_with("![")
                    || tl.starts_with('|')
                    || tl.starts_with("```")
                    || tl.starts_with('-')
                    || tl.starts_with('*')
                {
                    continue;
                }
                let plain = strip_md_inline(tl);
                if plain.chars().count() >= 6 && !plain.contains("复制 Markdown") {
                    *summary = truncate_chars(&plain, 56);
                }
            }
        }
    }
    if let Some((headline, summary)) = current.take() {
        items.push(DraftItem { headline, summary });
    }
    items.truncate(6);
    if items.is_empty() {
        items.push(DraftItem {
            headline: truncate_chars(&title, 26),
            summary: subtitle.clone(),
        });
    }

    MaterialDraft {
        title,
        subtitle,
        url,
        date,
        items,
    }
}

fn episode_script_json(draft: &MaterialDraft, doc: &DocItem, date: &str) -> serde_json::Value {
    let items: Vec<serde_json::Value> = draft
        .items
        .iter()
        .map(|it| {
            serde_json::json!({
                "headline": it.headline,
                "summary": it.summary,
                "source": if draft.url.is_empty() { "" } else { "原文" },
                "tag": "",
            })
        })
        .collect();
    serde_json::json!({
        "date": date,
        "brand": "AI 快讯",
        "material": {
            "doc": doc.key,
            "name": doc.name,
            "title": draft.title,
            "url": draft.url,
        },
        "intro": {
            "title": draft.title,
            "subtitle": draft.subtitle,
        },
        "items": items,
        "outro": {
            "text": "关注我，每条发现 AI 圈新事件",
            "voiceover": "关注我，下期见。"
        }
    })
}

fn write_episode_json(path: &Path, body: &serde_json::Value) -> Result<(), String> {
    if path.exists() {
        return Err(format!("已存在：{}", path.display()));
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("创建目录失败：{}", e))?;
    }
    let pretty = serde_json::to_string_pretty(body).unwrap_or_default();
    fs::write(path, pretty + "\n").map_err(|e| format!("写入失败：{}", e))
}

fn http_get_bytes(url: &str) -> Result<Vec<u8>, String> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|e| e.to_string())?;
    let res = client.get(url).send().map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err(format!("HTTP {}", res.status()));
    }
    res.bytes().map(|b| b.to_vec()).map_err(|e| e.to_string())
}

/// 从 Markdown 里找出 ![...](src) 图片：返回 (Markdown 里的原始 src, 实际下载 URL)。
/// 绝对 http(s) 地址原样使用；相对路径按文档所在目录拼到 MinIO BASE 上。
pub fn resolve_image_targets(md: &str, doc_key: &str) -> Vec<(String, String)> {
    let dir = doc_key.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
    let mut out: Vec<(String, String)> = Vec::new();
    let mut rest = md;
    while let Some(i) = rest.find("![") {
        let after_alt = &rest[i + 2..];
        let Some(close) = after_alt.find(']') else {
            break;
        };
        let after = &after_alt[close + 1..];
        let Some(inner) = after.strip_prefix('(') else {
            rest = after;
            continue;
        };
        let Some(end) = inner.find(')') else {
            break;
        };
        let raw = inner[..end].trim();
        let src = if let Some(angle) = raw.strip_prefix('<') {
            angle.split('>').next().unwrap_or("").trim()
        } else {
            raw.split_whitespace().next().unwrap_or("").trim()
        };
        if !src.is_empty() {
            let resolved = if src.starts_with("http://") || src.starts_with("https://") {
                src.to_string()
            } else {
                let rel = src.trim_start_matches("./").trim_start_matches('/');
                let path = if dir.is_empty() {
                    rel.to_string()
                } else {
                    format!("{}/{}", dir, rel)
                };
                format!("{}{}", BASE, encode_path(&path))
            };
            if !out.iter().any(|(k, _)| k == src) {
                out.push((src.to_string(), resolved));
            }
        }
        rest = &inner[end + 1..];
    }
    out
}

pub fn today_in_shanghai() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
        + 8 * 3600;
    let days = now / 86400;
    // civil_from_days
    let z = days as i64 + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{:04}-{:02}-{:02}", y, m, d)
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
        let lower = name.to_ascii_lowercase();
        let is_doc = [".md", ".markdown", ".txt", ".pdf", ".docx", ".json"]
            .iter()
            .any(|e| lower.ends_with(e));
        if !is_doc {
            continue;
        }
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

    let material = v.get("material").and_then(|m| m.as_object()).and_then(|m| {
        let doc_key = m
            .get("doc")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        let name = m
            .get("name")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        let url = m
            .get("url")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        let title = m
            .get("title")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        if doc_key.is_empty() && name.is_empty() && title.is_empty() {
            None
        } else {
            Some(EpisodeMaterial {
                doc_key,
                name,
                url,
                title,
            })
        }
    });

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
        material,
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
            material: None,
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

#[cfg(test)]
mod progress_tests {
    use super::{
        draft_from_markdown, parse_published, publish_clipboard_text, read_stream, redline_checks,
        resolve_image_targets, sanitize_urls, slug_from_doc_name, strip_md_inline, valid_video_key,
    };
    use std::sync::{Arc, Mutex};

    #[test]
    fn staged_progress_reads_voice_assembly_render_upload() {
        let log = Arc::new(Mutex::new(String::new()));
        let p = Arc::new(Mutex::new(0u32));
        let input = "配音 3/6  item-1\n组装  1390 帧\n渲染 portrait  50%\n渲染 portrait 完成  47.1s\n上传 2 个对象\n";
        read_stream(
            std::io::Cursor::new(input.as_bytes()),
            log.clone(),
            None,
            Some(p.clone()),
        );
        assert_eq!(*p.lock().unwrap(), 92);
        let text = log.lock().unwrap().clone();
        assert!(text.contains("配音 3/6"));
        assert!(text.contains("渲染 portrait 完成"));
        assert!(!text.contains("50%"));
    }

    #[test]
    fn progress_streams_carriage_return_updates() {
        let log = Arc::new(Mutex::new(String::new()));
        let p = Arc::new(Mutex::new(0u32));
        let input = "配音 1/6 a\r配音 6/6 outro\n组装 1390 帧\r渲染 portrait   0%\r渲染 portrait  42%\r渲染 portrait  99%\n";
        read_stream(
            std::io::Cursor::new(input.as_bytes()),
            log.clone(),
            None,
            Some(p.clone()),
        );
        // 99% 映射到 40 + 49 = 89，且最后一个 \r 段被立即处理
        assert_eq!(*p.lock().unwrap(), 89);
        let text = log.lock().unwrap().clone();
        assert!(text.contains("配音 6/6 outro"));
        assert!(text.contains("组装 1390 帧"));
        assert!(!text.contains("42%"));
        assert!(!text.contains("渲染 portrait ..."));
    }

    #[test]
    fn sanitize_urls_strips_presigned_queries_only() {
        let line = "存储 videos/portrait.mp4 http://192.168.90.46:9000/vid/x.mp4?X-Amz-Signature=abc&X-Amz-Expires=600";
        assert_eq!(
            sanitize_urls(line),
            "存储 videos/portrait.mp4 http://192.168.90.46:9000/vid/x.mp4"
        );
        let plain = "首页 33 条 → http://192.168.90.46:9000/vid/index.html";
        assert_eq!(sanitize_urls(plain), plain);
    }

    #[test]
    fn image_targets_resolve_absolute_and_relative() {
        let md = "![图1](http://192.168.90.46:9000/vid/docs/2026-12-15/news/a.png)\n![图2](./img/b.gif) ![图3](<img/c one.png> \"t\")";
        let got = resolve_image_targets(md, "docs/2026-12-15/news/a.md");
        assert_eq!(got.len(), 3);
        assert_eq!(
            got[0].1,
            "http://192.168.90.46:9000/vid/docs/2026-12-15/news/a.png"
        );
        assert_eq!(got[1].0, "./img/b.gif");
        assert_eq!(
            got[1].1,
            "http://192.168.90.46:9000/vid/docs/2026-12-15/news/img/b.gif"
        );
        assert_eq!(
            got[2].1,
            "http://192.168.90.46:9000/vid/docs/2026-12-15/news/img/c%20one.png"
        );
    }

    #[test]
    fn draft_from_article_markdown_builds_title_sections_and_material() {
        let md = "# news261214\n\n> 来源：https://api-docs.deepseek.com/zh-cn/news/news261214\n> 日期：2026-12-15\n\n本页目录\n复制 Markdown\n\n# DeepSeek V4.1 Flash 进阶更新：自主执行，一步到位\n\nDeepSeek V4.1 Flash 现已迭代至最新版本。\n\n## 性能-耗时帕累托改进[\u{200b}](#性能-耗时帕累托改进)\n\n新版本针对遗留痛点做了系统优化，**整体性能**媲美更大模型。\n\n![图片1](http://example.com/a.png)\n\n## 代理操作电脑，执行复杂任务[\u{200b}](#代理操作电脑执行复杂任务)\n\n模型可自主使用电脑执行长程任务，支持 Codex 与 Claude Code。\n";
        let draft = draft_from_markdown(md, "news261214.md");
        assert_eq!(
            draft.title,
            "DeepSeek V4.1 Flash 进阶更新：自主执行，一步到位"
        );
        assert_eq!(draft.date.as_deref(), Some("2026-12-15"));
        assert_eq!(
            draft.url,
            "https://api-docs.deepseek.com/zh-cn/news/news261214"
        );
        assert_eq!(draft.items.len(), 2);
        assert_eq!(draft.items[0].headline, "性能-耗时帕累托改进");
        assert!(draft.items[0].summary.contains("整体性能"));
        assert_eq!(draft.items[1].headline, "代理操作电脑，执行复杂任务");
        assert_eq!(slug_from_doc_name("news261214.md"), "news261214");
        assert_eq!(
            slug_from_doc_name("MiniMax-Sparse-Attention-2-从硬件第一性原理到超长上下文.md"),
            "minimax-sparse-attention-2"
        );
        let fallback = super::episode_slug_for_doc("全中文标题.md");
        assert!(fallback.starts_with("doc-") && fallback.len() == 12);
        assert_eq!(fallback, super::episode_slug_for_doc("全中文标题.md"));
        assert_eq!(strip_md_inline("[打开 **Markdown**](/x)"), "打开 Markdown");
    }

    #[test]
    fn draft_without_sections_falls_back_to_single_item() {
        let draft =
            draft_from_markdown("# 只有标题的文章\n\n这是一段足够长的导语说明。", "note.md");
        assert_eq!(draft.title, "只有标题的文章");
        assert_eq!(draft.items.len(), 1);
        assert_eq!(draft.items[0].summary, "这是一段足够长的导语说明。");
    }

    #[test]
    fn redline_detects_welfare_actions_and_passes_clean_copy() {
        let bad = redline_checks(
            "MiniMax 限免五天，快去领取",
            "限时免费额度，去用并点击下载",
            "videos/ai-news/2026-12-16/demo/portrait.mp4",
            &["AI".into()],
        );
        assert!(bad.iter().any(|c| c.id == "welfare" && c.status == "fail"));
        assert!(bad.iter().any(|c| c.id == "actions" && c.status == "fail"));
        let good = redline_checks(
            "MiniMax MSA2：解码算子快 8 倍",
            "MiniMax 公开了 M4 背后的稀疏注意力架构，吞吐提升 8 倍。",
            "videos/ai-news/2026-12-16/demo/portrait.mp4",
            &[
                "AI".into(),
                "MiniMax".into(),
                "大模型".into(),
                "稀疏注意力".into(),
            ],
        );
        assert!(good.iter().all(|c| c.status != "fail"));
    }

    #[test]
    fn publish_copy_is_human_readable_and_video_keys_are_safe() {
        let text = publish_clipboard_text(
            "DeepSeek V4.1 Flash 发布",
            "新版强化自主执行。",
            &["AI".into(), "DeepSeek".into(), "大模型".into()],
        );
        assert_eq!(
            text,
            "DeepSeek V4.1 Flash 发布\n\n新版强化自主执行。\n\n#AI #DeepSeek #大模型"
        );
        assert!(valid_video_key(
            "videos/ai-news/2026-12-15/deepseek-m1/portrait.mp4"
        ));
        assert!(valid_video_key("videos/ai-news/2026-12-08/portrait.mp4"));
        assert_eq!(
            super::video_slug("videos/ai-news/2026-12-15/deepseek-m1/portrait.mp4"),
            "deepseek-m1"
        );
        assert_eq!(
            super::video_slug("videos/ai-news/2026-12-08/portrait.mp4"),
            ""
        );
        assert_eq!(
            super::video_template("videos/ai-deals/2026-12-02/portrait.mp4"),
            "ai-deals"
        );
        assert!(!valid_video_key("videos/../secret/portrait.mp4"));
        assert!(!valid_video_key("https://example.com/videos/a/b/c.mp4"));
        let deals = redline_checks(
            "某模型能力更新",
            "官方公布新的模型能力。",
            "videos/ai-deals/2026-12-16/demo/portrait.mp4",
            &["AI".into(), "大模型".into(), "人工智能".into()],
        );
        assert!(deals
            .iter()
            .any(|c| c.id == "channel" && c.status == "fail"));
    }

    #[test]
    fn preflight_report_parses_node_shape() {
        let report: super::PreflightReport = serde_json::from_str(
            r#"{"ready":false,"script":"ai-news-test","checks":[{"id":"layout","label":"版式验收","status":"fail","message":"缺 QA"}]}"#,
        )
        .unwrap();
        assert!(!report.ready);
        assert_eq!(report.checks[0].status, "fail");
    }

    #[test]
    fn published_registry_parses_and_ignores_bad_json() {
        let set = parse_published(r#"["videos/a/portrait.mp4","videos/b/portrait.mp4"]"#);
        assert_eq!(set.len(), 2);
        assert!(set.contains("videos/a/portrait.mp4"));
        assert!(parse_published("not json").is_empty());
    }
}
