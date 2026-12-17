//! Agent 创作任务：OpenCode session + prompt + SSE idle，分两次人工审核，失败只补失败项。

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};

use futures_util::StreamExt;
use opencode_api::client::{Auth, Client};
use opencode_api::generated::{
    EventSubscribeInput, LocationPublicRef, PromptInputSkillAttachment, SessionCreateInput,
    SessionGetInput, SessionID, SessionInfoOutcome, SessionInterruptInput, SessionPromptInput,
    V2Event,
};
use serde::{Deserialize, Serialize};

use crate::state::{DocItem, PreflightReport, Waker};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum AgentStage {
    Facts,
    ReviewFacts,
    AssetsQa,
    ReviewQa,
    Ready,
    Failed,
    Stopped,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentTask {
    pub id: String,
    pub title: String,
    pub material_key: String,
    pub material_name: String,
    pub session_id: String,
    pub stage: AgentStage,
    pub failed_step: u8,
    pub error: String,
    pub log: Vec<String>,
    pub script: String,
    pub created_at: String,
    pub updated_at: String,
}

impl AgentTask {
    fn new(doc: &DocItem) -> Self {
        let now = now_id();
        Self {
            id: format!("agent-{}", now),
            title: format!("Agent 创作 · {}", doc.name),
            material_key: doc.key.clone(),
            material_name: doc.name.clone(),
            session_id: String::new(),
            stage: AgentStage::Facts,
            failed_step: 0,
            error: String::new(),
            log: vec![format!("已选择素材 {}，启动 OpenCode session", doc.name)],
            script: String::new(),
            created_at: now.clone(),
            updated_at: now,
        }
    }
}

fn now_id() -> String {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis().to_string())
        .unwrap_or_else(|_| "0".into())
}

fn runs_dir(root: &Path) -> PathBuf {
    root.join("data").join("agent-runs")
}

pub fn load_agent_runs(root: &Path) -> Vec<AgentTask> {
    let mut out = Vec::new();
    if let Ok(entries) = fs::read_dir(runs_dir(root)) {
        for entry in entries.flatten() {
            if entry.path().extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            if let Ok(text) = fs::read_to_string(entry.path()) {
                if let Ok(task) = serde_json::from_str::<AgentTask>(&text) {
                    out.push(task);
                }
            }
        }
    }
    out.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
    out
}

fn save_task(root: &Path, task: &AgentTask) {
    let dir = runs_dir(root);
    if fs::create_dir_all(&dir).is_ok() {
        let path = dir.join(format!("{}.json", task.id));
        if let Ok(text) = serde_json::to_string_pretty(task) {
            let _ = fs::write(path, text + "\n");
        }
    }
}

fn update_task(
    tasks: &Arc<Mutex<Vec<AgentTask>>>,
    root: &Path,
    id: &str,
    waker: &Option<Waker>,
    f: impl FnOnce(&mut AgentTask),
) {
    if let Ok(mut list) = tasks.lock() {
        if let Some(task) = list.iter_mut().find(|t| t.id == id) {
            f(task);
            task.updated_at = now_id();
            save_task(root, task);
        }
    }
    if let Some(w) = waker {
        w();
    }
}

fn append_log(task: &mut AgentTask, message: impl Into<String>) {
    task.log.push(message.into());
    if task.log.len() > 40 {
        let cut = task.log.len() - 40;
        task.log.drain(0..cut);
    }
}

fn find_script_for_material(root: &Path, material_key: &str) -> String {
    let data = root.join("data");
    let Ok(entries) = fs::read_dir(data) else {
        return String::new();
    };
    let mut matches = Vec::new();
    let mut fallback: Vec<(u64, PathBuf, serde_json::Value)> = Vec::new();
    let doc_date = material_key.split('/').nth(1).unwrap_or("");
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        if !stem.starts_with("ai-news-") {
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else {
            continue;
        };
        let matches_material = v
            .get("material")
            .and_then(|m| m.get("doc"))
            .and_then(|d| d.as_str())
            .is_some_and(|key| key == material_key);
        if matches_material {
            matches.push(path.clone());
            continue;
        }
        let date_matches = v
            .get("date")
            .and_then(|d| d.as_str())
            .is_some_and(|d| d == doc_date);
        if date_matches {
            let modified = entry
                .metadata()
                .and_then(|m| m.modified())
                .map(|t| {
                    t.duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_millis() as u64)
                        .unwrap_or(0)
                })
                .unwrap_or(0);
            fallback.push((modified, path, v));
        }
    }
    if !matches.is_empty() {
        matches.sort();
        return matches
            .last()
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
    }
    // Agent 没写 material 时：选当天最新修改的脚本并补写关联，避免误认旧文件。
    fallback.sort_by_key(|(modified, _, _)| *modified);
    let Some((_, path, mut v)) = fallback.pop() else {
        return String::new();
    };
    let title = v
        .get("intro")
        .and_then(|i| i.get("title"))
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    if let Some(obj) = v.as_object_mut() {
        obj.insert(
            "material".into(),
            serde_json::json!({
                "doc": material_key,
                "name": material_key.rsplit('/').next().unwrap_or(material_key),
                "title": title,
                "url": ""
            }),
        );
        if fs::write(
            &path,
            serde_json::to_string_pretty(&v).unwrap_or_default() + "\n",
        )
        .is_ok()
        {
            return path.to_string_lossy().replace('\\', "/");
        }
    }
    String::new()
}

pub fn facts_script_if_ready(root: &Path, material_key: &str) -> String {
    let script = find_script_for_material(root, material_key);
    if script.is_empty() {
        return String::new();
    }
    let stem = Path::new(&script)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .trim_start_matches("ai-news-")
        .to_string();
    let titles = root.join("data").join(format!("titles-{}.json", stem));
    let titles_ready = fs::read_to_string(titles)
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .is_some_and(|value| {
            if value.is_array() {
                value.as_array().is_some_and(|items| !items.is_empty())
            } else {
                value
                    .get("candidates")
                    .and_then(|items| items.as_array())
                    .is_some_and(|items| !items.is_empty())
            }
        });
    if titles_ready {
        script
    } else {
        String::new()
    }
}

fn qa_ready(root: &Path, script: &str) -> bool {
    let Some(stem) = Path::new(script).file_stem().and_then(|s| s.to_str()) else {
        return false;
    };
    fs::read_to_string(root.join("data").join(format!("qa-{}.json", stem)))
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|qa| qa.get("passed").and_then(|v| v.as_bool()))
        == Some(true)
}

fn artifacts_ready(kind: PromptKind, root: &Path, material_key: &str) -> bool {
    match kind {
        PromptKind::Facts => !facts_script_if_ready(root, material_key).is_empty(),
        PromptKind::AssetsQa | PromptKind::Repair => {
            let script = find_script_for_material(root, material_key);
            !script.is_empty() && qa_ready(root, &script)
        }
    }
}

pub fn recover_completed_facts(
    tasks: &Arc<Mutex<Vec<AgentTask>>>,
    root: &Path,
    waker: &Option<Waker>,
) {
    let pending = tasks
        .lock()
        .ok()
        .map(|list| {
            list.iter()
                .filter(|task| task.stage == AgentStage::Facts)
                .map(|task| (task.id.clone(), task.material_key.clone()))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    for (id, material_key) in pending {
        let script = facts_script_if_ready(root, &material_key);
        if !script.is_empty() {
            update_task(tasks, root, &id, waker, |task| {
                if task.stage == AgentStage::Facts {
                    task.stage = AgentStage::ReviewFacts;
                    task.script = script.clone();
                    task.error.clear();
                    append_log(task, "真实脚本与标题候选已落盘，等待审核①");
                }
            });
        }
    }
}

pub fn preflight(root: &Path, script: &str) -> Result<PreflightReport, String> {
    let out = Command::new("node")
        .current_dir(root)
        .arg(crate::resources::preflight_script(root))
        .arg("--script")
        .arg(script)
        .arg("--root")
        .arg(root)
        .output()
        .map_err(|e| format!("无法运行预检：{}", e))?;
    let text = String::from_utf8_lossy(&out.stdout);
    serde_json::from_str::<PreflightReport>(text.trim())
        .map_err(|e| format!("预检输出解析失败：{}", e))
}

fn first_issue(report: &PreflightReport) -> String {
    report
        .checks
        .iter()
        .find(|c| c.status == "fail")
        .map(|c| format!("{}：{}", c.label, c.message))
        .unwrap_or_else(|| "预检未通过".into())
}

pub fn relink_missing_scripts(
    tasks: &Arc<Mutex<Vec<AgentTask>>>,
    root: &Path,
    waker: &Option<Waker>,
) {
    let pending = tasks
        .lock()
        .ok()
        .map(|list| {
            list.iter()
                .filter(|task| task.script.is_empty())
                .map(|task| (task.id.clone(), task.material_key.clone()))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    for (id, material_key) in pending {
        let script = find_script_for_material(root, &material_key);
        if !script.is_empty() {
            // 只补真实文件关联，不改变 Facts/ReviewFacts/ReviewQa 等审核阶段。
            update_task(tasks, root, &id, waker, |task| {
                task.script = script.clone();
            });
        }
    }
}

pub fn start_agent_task(
    tasks: Arc<Mutex<Vec<AgentTask>>>,
    root: PathBuf,
    doc: DocItem,
    waker: Option<Waker>,
) -> String {
    let task = AgentTask::new(&doc);
    let id = task.id.clone();
    if let Ok(mut list) = tasks.lock() {
        list.retain(|t| t.id != id);
        list.insert(0, task.clone());
    }
    save_task(&root, &task);
    spawn_prompt(tasks, root, id.clone(), PromptKind::Facts, waker);
    id
}

pub fn continue_review(
    tasks: Arc<Mutex<Vec<AgentTask>>>,
    root: PathBuf,
    id: String,
    waker: Option<Waker>,
) {
    let snapshot = tasks
        .lock()
        .ok()
        .and_then(|list| list.iter().find(|task| task.id == id).cloned());
    let Some(task) = snapshot else {
        return;
    };
    // 真实产物可能已在旧事件连接之外完成：先验收，不重复调用 Agent，也不越过审核②。
    if !task.script.is_empty()
        && preflight(&root, &task.script)
            .map(|report| report.ready)
            .unwrap_or(false)
    {
        update_task(&tasks, &root, &id, &waker, |task| {
            task.stage = AgentStage::ReviewQa;
            task.error.clear();
            append_log(task, "真实预检已通过，素材与 QA 已完成，等待审核②");
        });
        return;
    }
    update_task(&tasks, &root, &id, &waker, |task| {
        task.stage = AgentStage::AssetsQa;
        task.error.clear();
        append_log(task, "审核①已通过，开始素材与版式 QA");
    });
    spawn_prompt(tasks, root, id, PromptKind::AssetsQa, waker);
}

pub fn repair_task(
    tasks: Arc<Mutex<Vec<AgentTask>>>,
    root: PathBuf,
    id: String,
    waker: Option<Waker>,
) {
    spawn_prompt(tasks, root, id, PromptKind::Repair, waker);
}

pub fn finish_review(
    tasks: Arc<Mutex<Vec<AgentTask>>>,
    root: PathBuf,
    id: String,
    waker: Option<Waker>,
) {
    let Some(task) = tasks
        .lock()
        .ok()
        .and_then(|list| list.iter().find(|t| t.id == id).cloned())
    else {
        return;
    };
    let script = if task.script.is_empty() {
        find_script_for_material(&root, &task.material_key)
    } else {
        task.script.clone()
    };
    if script.is_empty() {
        update_task(&tasks, &root, &id, &waker, |task| {
            task.stage = AgentStage::Failed;
            task.failed_step = 4;
            task.error = "还没有脚本，无法预检".into();
            append_log(task, task.error.clone());
        });
        return;
    }
    update_task(&tasks, &root, &id, &waker, |task| {
        task.script = script.clone();
    });
    match preflight(&root, &script) {
        Ok(report) if report.ready => {
            update_task(&tasks, &root, &id, &waker, |task| {
                task.stage = AgentStage::Ready;
                task.error.clear();
                append_log(task, "版式验收已确认，预检 ready=true，可以渲染");
            });
        }
        Ok(report) => {
            let issue = first_issue(&report);
            update_task(&tasks, &root, &id, &waker, |task| {
                task.stage = AgentStage::Failed;
                task.failed_step = 4;
                task.error = issue.clone();
                append_log(task, format!("预检失败：{}", issue));
            });
        }
        Err(error) => {
            update_task(&tasks, &root, &id, &waker, |task| {
                task.stage = AgentStage::Failed;
                task.failed_step = 4;
                task.error = error.clone();
                append_log(task, error);
            });
        }
    }
}

pub fn stop_task(
    tasks: Arc<Mutex<Vec<AgentTask>>>,
    root: PathBuf,
    id: String,
    waker: Option<Waker>,
) {
    let session_id = tasks
        .lock()
        .ok()
        .and_then(|list| {
            list.iter()
                .find(|t| t.id == id)
                .map(|t| t.session_id.clone())
        })
        .unwrap_or_default();
    update_task(&tasks, &root, &id, &waker, |task| {
        task.stage = AgentStage::Stopped;
        append_log(task, "已停止后续创作步骤");
    });
    if !session_id.is_empty() {
        std::thread::spawn(move || {
            let rt = match tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                Ok(rt) => rt,
                Err(_) => return,
            };
            rt.block_on(async move {
                if let Ok(client) = open_client() {
                    let _ = client
                        .session_interrupt(&SessionInterruptInput {
                            session_id: SessionID(session_id),
                            resume: None,
                        })
                        .await;
                }
            });
        });
    }
}

#[derive(Clone, Copy)]
enum PromptKind {
    Facts,
    AssetsQa,
    Repair,
}

fn spawn_prompt(
    tasks: Arc<Mutex<Vec<AgentTask>>>,
    root: PathBuf,
    id: String,
    kind: PromptKind,
    waker: Option<Waker>,
) {
    std::thread::spawn(move || {
        let rt = match tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        {
            Ok(rt) => rt,
            Err(e) => {
                update_task(&tasks, &root, &id, &waker, |task| {
                    task.stage = AgentStage::Failed;
                    task.error = format!("无法创建异步运行时：{}", e);
                    append_log(task, task.error.clone());
                });
                return;
            }
        };
        rt.block_on(async move {
            if let Err(error) = run_prompt(&tasks, &root, &id, kind, &waker).await {
                update_task(&tasks, &root, &id, &waker, |task| {
                    task.stage = AgentStage::Failed;
                    task.failed_step = match kind {
                        PromptKind::Facts => 0,
                        PromptKind::AssetsQa => 2,
                        PromptKind::Repair => 4,
                    };
                    task.error = error.clone();
                    append_log(task, error);
                });
            }
        });
    });
}

async fn run_prompt(
    tasks: &Arc<Mutex<Vec<AgentTask>>>,
    root: &Path,
    id: &str,
    kind: PromptKind,
    waker: &Option<Waker>,
) -> Result<(), String> {
    let client = open_client()?;
    let task_snapshot = tasks
        .lock()
        .ok()
        .and_then(|list| list.iter().find(|t| t.id == id).cloned())
        .ok_or_else(|| "任务不存在".to_string())?;
    let title = task_snapshot.title.clone();
    let material_key = task_snapshot.material_key.clone();
    let material_name = task_snapshot.material_name.clone();

    let session_id = if task_snapshot.session_id.is_empty() {
        let created = client
            .session_create(&SessionCreateInput {
                title: Some(Some(title)),
                location: Some(Some(LocationPublicRef {
                    directory: opencode_api::generated::AbsolutePath(
                        root.to_string_lossy().into_owned(),
                    ),
                })),
                ..Default::default()
            })
            .await
            .map_err(|e| format!("创建 OpenCode session 失败：{}", e))?;
        let sid = created.id.0;
        update_task(tasks, root, id, waker, |task| {
            task.session_id = sid.clone();
            append_log(task, format!("OpenCode session 已创建：{}", sid));
        });
        sid
    } else {
        task_snapshot.session_id
    };

    // 先订阅事件，再发 prompt，避免短任务在订阅前已经结束。
    let stream = client
        .event_subscribe(&EventSubscribeInput { types: None })
        .await
        .map_err(|e| format!("订阅 OpenCode 事件失败：{}", e))?;
    let mut events = Box::pin(stream.events(|| {}));

    let text = match kind {
        PromptKind::Facts => format!(
            "你是 vid-episode-production 的创作 agent。先阅读 skill 并执行第 1-2 步：读取素材 {}（MinIO key：{}），提炼事实与角度，写完整脚本 data/ai-news-<日期>-<slug>.json（intro/items/voiceover/source/tag 全部填写，不写占位，并写入 material.doc=<素材 key> / material.name / material.title / material.url 关联），写 8-10 个标题候选到 data/titles-<日期>-<slug>.json 并运行创作 skill 内的 scripts/title-score.mjs 取 SELECTED 回填。slug 只用 ASCII；若目标 ai-news 文件已存在，给 slug 加 -m1 或递增后缀，禁止覆盖已有期数。不要生成背景图、不要渲染、不要发布。完成后停止，等待人工审核①。",
            material_name, material_key
        ),
        PromptKind::AssetsQa => "继续同一期创作，执行 skill 第 4-5 步：为刚写的脚本生成背景（960x1344，prompt 必须含 no text, no letters, no watermark）、选原文插图并复制到 public/images/<日期>-<slug>/，写完整 credits.json（含 bytes/sha256/来源/许可）。然后生成 props、抽封面与各条目帧并检查版式，写 data/qa-<脚本名>.json（passed=true 且 stills 为真实路径）。只改素材与 QA，不重选题、不改标题。完成后停止，等待人工审核②。".to_string(),
        PromptKind::Repair => format!(
            "只修复当前预检失败项：{}。读取 skill 和现有脚本，不重新选题、不改标题、不渲染、不发布。补齐缺失文件后重新抽必要帧并更新 QA 记录。完成后停止。",
            task_snapshot.error
        ),
    };
    let input = SessionPromptInput {
        session_id: SessionID(session_id.clone()),
        text,
        files: None,
        agents: None,
        skills: Some(vec![PromptInputSkillAttachment {
            id: "vid-episode-production".into(),
            mention: None,
        }]),
        metadata: None,
        delivery: None,
        id: None,
        resume: None,
    };
    client
        .session_prompt(&input)
        .await
        .map_err(|e| format!("发送创作 prompt 失败：{}", e))?;

    let mut poll = tokio::time::interval(std::time::Duration::from_secs(3));
    loop {
        tokio::select! {
            item = events.next() => {
                let event = item
                    .ok_or_else(|| "OpenCode 事件流已结束".to_string())?
                    .map_err(|e| format!("OpenCode 事件流错误：{}", e))?;
                match event {
                    V2Event::SessionIdle(e) if e.data.session_id.0 == session_id => {
                        if artifacts_ready(kind, root, &material_key) {
                            break;
                        }
                    }
                    // StepEnded 只代表一个工具/步骤结束，不代表 assistant 已完成全部创作。
                    V2Event::SessionStepFailed(e) if e.data.session_id.0 == session_id => {
                        return Err(format!("OpenCode 步骤失败：{:?}", e.data));
                    }
                    _ => {}
                }
            }
            _ = poll.tick() => {
                let info = client
                    .session_get(&SessionGetInput {
                        session_id: SessionID(session_id.clone()),
                    })
                    .await
                    .map_err(|e| format!("查询 OpenCode session 状态失败：{}", e))?;
                match info.outcome {
                    Some(SessionInfoOutcome::Failed) | Some(SessionInfoOutcome::Interrupted) => {
                        return Err("OpenCode 任务未完成或已被中断".into());
                    }
                    // outcome 可能早于文件落盘；必须与对应真实产物同时满足才推进。
                    Some(SessionInfoOutcome::Succeeded) => {
                        if artifacts_ready(kind, root, &material_key) {
                            break;
                        }
                    }
                    Some(SessionInfoOutcome::Unknown(_)) | None => {}
                }
            }
        }
    }

    let script = find_script_for_material(root, &material_key);
    match kind {
        PromptKind::Facts => {
            update_task(tasks, root, id, waker, |task| {
                task.stage = AgentStage::ReviewFacts;
                task.script = script.clone();
                task.error.clear();
                append_log(task, "事实、脚本与标题已完成，等待审核①");
            });
        }
        PromptKind::AssetsQa => {
            update_task(tasks, root, id, waker, |task| {
                task.stage = AgentStage::ReviewQa;
                task.script = script.clone();
                task.error.clear();
                append_log(task, "素材与版式 QA 已完成，等待审核②");
            });
        }
        PromptKind::Repair => {
            let mut report = preflight(root, &script)?;
            if !report.ready {
                // Agent 刚写完素材时，文件落盘可能略晚于 prompt 完成；短延迟后再复核一次，自动回到 ready。
                tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                report = preflight(root, &script)?;
            }
            if report.ready {
                update_task(tasks, root, id, waker, |task| {
                    task.stage = AgentStage::Ready;
                    task.script = script.clone();
                    task.error.clear();
                    append_log(task, "失败项已补齐，预检 ready=true");
                });
            } else {
                let issue = first_issue(&report);
                update_task(tasks, root, id, waker, |task| {
                    task.stage = AgentStage::Failed;
                    task.failed_step = 4;
                    task.error = issue.clone();
                    append_log(task, format!("预检仍未通过：{}", issue));
                });
            }
        }
    }
    Ok(())
}

fn open_client() -> Result<Client, String> {
    let base = crate::config::load().opencode_base_url;
    let mut client = Client::new(&base).map_err(|e| format!("OpenCode 地址无效：{}", e))?;
    if let Ok(password) = std::env::var("OPENCODE_SERVER_PASSWORD") {
        if !password.is_empty() {
            client = client.auth(Auth::password(password));
        }
    } else if let Ok(home) = std::env::var("USERPROFILE") {
        // OpenCode desktop 的本地 service.json：没有显式环境变量时复用同一台机器的本地服务凭据。
        let path = PathBuf::from(home)
            .join(".config")
            .join("opencode")
            .join("service.json");
        if let Ok(text) = fs::read_to_string(path) {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) {
                if let Some(password) = v.get("password").and_then(|p| p.as_str()) {
                    if !password.is_empty() {
                        client = client.auth(Auth::password(password.to_string()));
                    }
                }
            }
        }
    }
    Ok(client)
}

pub fn check_opencode() -> Result<String, String> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    runtime.block_on(async {
        let info = open_client()?
            .server_info()
            .await
            .map_err(|e| format!("OpenCode 连接或鉴权失败：{}", e))?;
        Ok(info.version)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_task_starts_at_facts() {
        let doc = DocItem {
            key: "docs/2026-12-15/a.md".into(),
            name: "a.md".into(),
            size: 10,
            updated_at: "now".into(),
        };
        let task = AgentTask::new(&doc);
        assert_eq!(task.stage, AgentStage::Facts);
        assert!(task.title.contains("a.md"));
        assert_eq!(task.material_key, doc.key);
    }

    #[test]
    fn relink_missing_script_preserves_human_review_stage() {
        let root = std::env::temp_dir().join(format!("rune-relink-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("data")).unwrap();
        let doc = DocItem {
            key: "docs/2026-01-01/example.md".into(),
            name: "example.md".into(),
            size: 1,
            updated_at: String::new(),
        };
        let mut task = AgentTask::new(&doc);
        task.stage = AgentStage::ReviewFacts;
        task.script.clear();
        let tasks = Arc::new(Mutex::new(vec![task]));
        fs::write(
            root.join("data/ai-news-2026-01-01-example.json"),
            r#"{"date":"2026-01-01","intro":{"title":"Example"},"material":{"doc":"docs/2026-01-01/example.md"}}"#,
        )
        .unwrap();
        relink_missing_scripts(&tasks, &root, &None);
        let list = tasks.lock().unwrap();
        assert_eq!(list[0].stage, AgentStage::ReviewFacts);
        assert!(list[0].script.ends_with("ai-news-2026-01-01-example.json"));
        drop(list);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn completed_facts_advance_only_after_script_and_titles_exist() {
        let root = std::env::temp_dir().join(format!("rune-facts-recovery-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("data")).unwrap();
        let doc = DocItem {
            key: "docs/2026-01-01/example.md".into(),
            name: "example.md".into(),
            size: 1,
            updated_at: String::new(),
        };
        let mut task = AgentTask::new(&doc);
        task.stage = AgentStage::Facts;
        let tasks = Arc::new(Mutex::new(vec![task]));
        fs::write(
            root.join("data/ai-news-2026-01-01-example.json"),
            r#"{"date":"2026-01-01","intro":{"title":"Example"},"material":{"doc":"docs/2026-01-01/example.md"}}"#,
        )
        .unwrap();
        recover_completed_facts(&tasks, &root, &None);
        assert_eq!(tasks.lock().unwrap()[0].stage, AgentStage::Facts);
        fs::write(
            root.join("data/titles-2026-01-01-example.json"),
            r#"["Example"]"#,
        )
        .unwrap();
        recover_completed_facts(&tasks, &root, &None);
        assert_eq!(tasks.lock().unwrap()[0].stage, AgentStage::ReviewFacts);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn completed_assets_advance_to_review_qa_without_starting_another_prompt() {
        fn copy_dir(source: &Path, target: &Path) {
            for entry in fs::read_dir(source).unwrap() {
                let entry = entry.unwrap();
                let from = entry.path();
                let to = target.join(entry.file_name());
                if from.is_dir() {
                    fs::create_dir_all(&to).unwrap();
                    copy_dir(&from, &to);
                } else {
                    fs::create_dir_all(to.parent().unwrap()).unwrap();
                    fs::copy(from, to).unwrap();
                }
            }
        }
        let root =
            std::env::temp_dir().join(format!("rune-review-recovery-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        copy_dir(&crate::resources::fixture_root(), &root);
        let doc = DocItem {
            key: "docs/2026-01-01/portable-check.md".into(),
            name: "portable-check.md".into(),
            size: 1,
            updated_at: String::new(),
        };
        let mut task = AgentTask::new(&doc);
        task.stage = AgentStage::ReviewFacts;
        task.script = root
            .join("data/ai-news-2026-01-01-portable-check.json")
            .to_string_lossy()
            .into_owned();
        let id = task.id.clone();
        let tasks = Arc::new(Mutex::new(vec![task]));
        continue_review(tasks.clone(), root.clone(), id, None);
        let list = tasks.lock().unwrap();
        assert_eq!(list[0].stage, AgentStage::ReviewQa);
        assert!(list[0].log.iter().any(|line| line.contains("等待审核②")));
        drop(list);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn issue_prefers_failed_check() {
        let report: PreflightReport = serde_json::from_str(
            r#"{"ready":false,"checks":[{"id":"assets","label":"背景与插图","status":"fail","message":"缺 credits"}]}"#,
        )
        .unwrap();
        assert_eq!(first_issue(&report), "背景与插图：缺 credits");
    }
}
