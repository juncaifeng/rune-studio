//! 数据层：读取本地 data/*.json 期数，以及 MinIO 上的成片清单与文档列表。

use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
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

pub type Waker = Arc<dyn Fn() + Send + Sync>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Task {
    Render,
    Ingest,
}

pub struct State {
    pub root: PathBuf,
    pub page: Page,
    pub status: String,
    // 渲染
    pub rendering: bool,
    pub render_log: Arc<Mutex<String>>,
    pub render_exit: Arc<Mutex<Option<i32>>>,
    pub log_shown: String,
    pub waker: Option<Waker>,
    pub task: Option<Task>,
    // 内嵌播放
    pub player: Option<rune::Player>,
    // 新建期
    pub new_open: bool,
    pub new_date: rune::TextEdit,
    pub new_slug: rune::TextEdit,
    pub new_title: rune::TextEdit,
    // 链接导入
    pub import_url: rune::TextEdit,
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
            rendering: false,
            render_log: Arc::new(Mutex::new(String::new())),
            render_exit: Arc::new(Mutex::new(None)),
            log_shown: String::new(),
            waker: None,
            task: None,
            player: None,
            new_open: false,
            new_date: rune::TextEdit::new(""),
            new_slug: rune::TextEdit::new(""),
            new_title: rune::TextEdit::new(""),
            import_url: rune::TextEdit::new(""),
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
        self.player = None;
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
            self.new_date = rune::TextEdit::new(&today_in_shanghai());
            self.new_slug = rune::TextEdit::new("");
            self.new_title = rune::TextEdit::new("");
        }
    }

    pub fn create_episode(&mut self) {
        let date = self.new_date.text.trim().to_string();
        let slug = self.new_slug.text.trim().replace(' ', "-");
        let title = self.new_title.text.trim().to_string();
        if date.is_empty() || title.is_empty() {
            self.status = "日期和标题必填".to_string();
            return;
        }
        if !date.chars().all(|c| c.is_ascii_digit() || c == '-') || date.len() != 10 {
            self.status = "日期格式 YYYY-MM-DD".to_string();
            return;
        }
        let stem = if slug.is_empty() {
            format!("ai-news-{}", date)
        } else {
            format!("ai-news-{}-{}", date, slug)
        };
        let path = self.root.join("data").join(format!("{}.json", stem));
        if path.exists() {
            self.status = format!("已存在：{}", path.display());
            return;
        }
        if let Err(e) = fs::create_dir_all(self.root.join("data")) {
            self.status = format!("创建目录失败：{}", e);
            return;
        }
        let body = serde_json::json!({
            "date": date,
            "brand": "AI 快讯",
            "intro": {
                "title": title,
                "voiceover": title
            },
            "items": [
                {
                    "headline": "待补充",
                    "summary": "",
                    "voiceover": "待补充",
                    "source": "",
                    "tag": ""
                }
            ],
            "outro": {
                "text": "关注我，每条发现 AI 圈新事件",
                "voiceover": "关注我，下期见。"
            }
        });
        let pretty = serde_json::to_string_pretty(&body).unwrap_or_default();
        match fs::write(&path, pretty + "\n") {
            Ok(_) => {
                self.new_open = false;
                self.page = Page::Episodes;
                self.reload();
                if let Some(i) = self.episodes.iter().position(|e| e.script == path) {
                    self.selected = Some(i);
                }
                self.status = format!(
                    "已新建 {}",
                    path.file_name().unwrap_or_default().to_string_lossy()
                );
            }
            Err(e) => self.status = format!("写入失败：{}", e),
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
            run_command(&mut cmd, log, exit, waker);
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
        self.log_shown.clear();
        self.rendering = true;
        self.task = Some(Task::Render);
        self.status = format!("渲染中：{}", ep.label());

        let root = self.root.clone();
        let log = Arc::clone(&self.render_log);
        let exit = Arc::clone(&self.render_exit);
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
            run_command(&mut cmd, log, exit, waker);
        });
    }

    /// 每帧被 poll 调用：同步日志、检查后台任务是否结束。
    pub fn poll_render(&mut self) -> bool {
        if self.rendering == false && self.task.is_none() {
            return false;
        }
        let mut changed = false;
        let snapshot = self
            .render_log
            .lock()
            .map(|l| l.clone())
            .unwrap_or_default();
        if snapshot != self.log_shown {
            self.log_shown = snapshot;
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

    /// 用系统文件选择框上传文档到 docs/<今天>/。
    pub fn upload_docs_dialog(&mut self) {
        let ps = r#"Add-Type -AssemblyName System.Windows.Forms; $d=New-Object System.Windows.Forms.OpenFileDialog; $d.Multiselect=$true; if($d.ShowDialog() -eq 'OK'){ $d.FileNames -join "|" }"#;
        let out = Command::new("powershell")
            .args(["-NoProfile", "-STA", "-Command", ps])
            .output();
        let Ok(out) = out else {
            self.status = "打开文件选择框失败".to_string();
            return;
        };
        let text = String::from_utf8_lossy(&out.stdout);
        let paths: Vec<String> = text
            .trim()
            .split('|')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if paths.is_empty() {
            return;
        }
        let date = today_in_shanghai();
        let client = match reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(120))
            .build()
        {
            Ok(c) => c,
            Err(e) => {
                self.status = format!("上传失败：{}", e);
                return;
            }
        };
        let mut ok = 0usize;
        for path in &paths {
            let p = Path::new(path);
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("file");
            let bytes = match fs::read(p) {
                Ok(b) => b,
                Err(_) => continue,
            };
            let key = format!("docs/{}/{}", date, name);
            let url = BASE.to_string() + &encode_path(&key);
            let ctype = match p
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
                _ => {}
            }
        }
        self.status = format!("已上传 {}/{} 个文件到 docs/{}", ok, paths.len(), date);
        self.reload();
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

fn run_command(
    cmd: &mut Command,
    log: Arc<Mutex<String>>,
    exit: Arc<Mutex<Option<i32>>>,
    waker: Option<Waker>,
) {
    match cmd.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn() {
        Ok(mut child) => {
            let mut readers = Vec::new();
            if let Some(out) = child.stdout.take() {
                readers.push(std::thread::spawn({
                    let log = Arc::clone(&log);
                    let waker = waker.clone();
                    move || read_stream(out, log, waker)
                }));
            }
            if let Some(err) = child.stderr.take() {
                readers.push(std::thread::spawn({
                    let log = Arc::clone(&log);
                    let waker = waker.clone();
                    move || read_stream(err, log, waker)
                }));
            }
            let code = child.wait().map(|s| s.code().unwrap_or(-1)).unwrap_or(-1);
            for r in readers {
                let _ = r.join();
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

fn read_stream<R: std::io::Read>(reader: R, log: Arc<Mutex<String>>, waker: Option<Waker>) {
    let br = BufReader::new(reader);
    for line in br.lines().map_while(Result::ok) {
        // Remotion 每帧打一行进度，不要把日志刷爆
        if line.contains("渲染 portrait") && line.contains('%') {
            continue;
        }
        if let Ok(mut l) = log.lock() {
            l.push_str(&line);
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
