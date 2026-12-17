//! Rune Studio：AI 快讯视频流水线的桌面 UI。
#![forbid(unsafe_code)]

mod agent;
mod config;
mod pages;
mod resources;
mod state;

use rune::{App, AppSpec, Cx, El, Tx};
use state::{PreflightCheck, State};

fn view(s: &State, cx: &mut Cx<State>) -> El {
    pages::view(s, cx)
}

fn setup(s: &mut State, waker: state::Waker) {
    s.image_cache = Some(std::sync::Arc::new(rune::ImageCache::new(waker.clone())));
    s.waker = Some(waker);
}

fn poll(s: &mut State, _t: f64, _tx: &mut Tx) -> bool {
    s.poll_render()
}

fn doctor_check(id: &str, label: &str, status: &str, message: String) -> PreflightCheck {
    PreflightCheck {
        id: id.into(),
        label: label.into(),
        status: status.into(),
        message,
    }
}

fn run_doctor(skip_opencode: bool) {
    let loaded = config::load();
    let root = loaded.vid_root.clone();
    let mut checks = resources::startup_checks(&root);
    let fixture = resources::fixture_root();
    let script = fixture
        .join("data")
        .join("ai-news-2026-01-01-portable-check.json");
    match agent::preflight(&fixture, &script.to_string_lossy()) {
        Ok(report) if report.ready => checks.push(doctor_check(
            "package_fixture",
            "产品包预检样例",
            "pass",
            "带空格/中文路径可由 check-package.mjs 独立复验；当前样例 ready=true".into(),
        )),
        Ok(report) => checks.push(doctor_check(
            "package_fixture",
            "产品包预检样例",
            "fail",
            report
                .checks
                .iter()
                .find(|c| c.status == "fail")
                .map(|c| format!("{}：{}", c.label, c.message))
                .unwrap_or_else(|| "样例 ready=false".into()),
        )),
        Err(error) => checks.push(doctor_check(
            "package_fixture",
            "产品包预检样例",
            "fail",
            error,
        )),
    }
    if skip_opencode {
        checks.push(doctor_check(
            "opencode",
            "OpenCode 连接",
            "skip",
            "已按 --skip-opencode 跳过在线检查".into(),
        ));
    } else {
        match agent::check_opencode() {
            Ok(version) => checks.push(doctor_check(
                "opencode",
                "OpenCode 连接",
                "pass",
                format!("{} · version {}", loaded.opencode_base_url, version),
            )),
            Err(error) => checks.push(doctor_check(
                "opencode",
                "OpenCode 连接",
                "fail",
                format!("{} · {}", loaded.opencode_base_url, error),
            )),
        }
    }
    let ready = checks.iter().all(|c| c.status != "fail");
    let body = serde_json::json!({
        "ready": ready,
        "configPath": config::config_path(),
        "vidRoot": root,
        "packageResources": resources::skill_dir(),
        "projectSkill": resources::project_skill_dir(&root),
        "preflightScript": resources::preflight_script(&root),
        "checks": checks.iter().map(|c| serde_json::json!({
            "id": c.id,
            "label": c.label,
            "status": c.status,
            "message": c.message,
        })).collect::<Vec<_>>(),
    });
    println!("{}", serde_json::to_string_pretty(&body).unwrap());
    if !ready {
        std::process::exit(1);
    }
}

fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    if args.iter().any(|a| a == "--help") {
        println!("Rune Studio\n  --configure <VID_ROOT> [--opencode-url <URL>]\n  --install-skills [--force]\n  --doctor [--skip-opencode]\n  --list | --videos | --docs");
        return;
    }
    if let Some(index) = args.iter().position(|a| a == "--configure") {
        let Some(root) = args.get(index + 1) else {
            eprintln!("用法：rune-studio --configure <VID_ROOT> [--opencode-url <URL>]");
            std::process::exit(2);
        };
        let url = args
            .iter()
            .position(|a| a == "--opencode-url")
            .and_then(|i| args.get(i + 1))
            .map(String::as_str);
        match config::write_config(std::path::Path::new(root), url) {
            Ok(path) => println!("已写入 {}（不含密码）", path.display()),
            Err(error) => {
                eprintln!("写入配置失败：{}", error);
                std::process::exit(1);
            }
        }
        return;
    }
    if args.iter().any(|a| a == "--install-skills") {
        let root = config::load().vid_root;
        match resources::install_skill(&root, args.iter().any(|a| a == "--force")) {
            Ok(path) => println!("已安装项目级 skill：{}", path.display()),
            Err(error) => {
                eprintln!("安装 skill 失败：{}", error);
                std::process::exit(1);
            }
        }
        return;
    }
    if args.iter().any(|a| a == "--doctor") {
        run_doctor(args.iter().any(|a| a == "--skip-opencode"));
        return;
    }

    // 脚本化输出：CI 与本地都能验证「读到了哪些期 / 成片 / 文档」。
    if args.iter().any(|a| a == "--list") {
        let state = State::new();
        for ep in &state.episodes {
            println!(
                "{} | {} | {} 条 | {}",
                ep.label(),
                ep.status(),
                ep.items.len(),
                ep.title
            );
        }
        return;
    }
    if args.iter().any(|a| a == "--videos") {
        match state::fetch_videos() {
            Ok(v) => {
                for it in &v {
                    println!("{} | {} | {}", it.date, it.name, it.href);
                }
            }
            Err(e) => {
                eprintln!("成片库加载失败: {}", e);
                std::process::exit(1);
            }
        }
        return;
    }
    if args.iter().any(|a| a == "--docs") {
        match state::fetch_docs() {
            Ok(v) => {
                for it in &v {
                    println!("{} | {} | {}", it.updated_at, it.name, it.key);
                }
            }
            Err(e) => {
                eprintln!("文档加载失败: {}", e);
                std::process::exit(1);
            }
        }
        return;
    }

    let spec = AppSpec::<State> {
        setup: Some(setup),
        poll: Some(poll),
        ..AppSpec::new("Rune Studio", (1280.0, 800.0), State::new, view)
    };
    App::new(spec).run();
}
