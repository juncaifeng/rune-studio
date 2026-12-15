//! Rune Studio：AI 快讯视频流水线的桌面 UI。
#![forbid(unsafe_code)]

mod pages;
mod state;

use rune::{App, AppSpec, Cx, El};

use state::State;

fn view(s: &State, cx: &mut Cx<State>) -> El {
    pages::view(s, cx)
}

fn main() {
    // 脚本化输出：CI 与本地都能验证「读到了哪些期 / 成片 / 文档」。
    if std::env::args().any(|a| a == "--list") {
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
    if std::env::args().any(|a| a == "--videos") {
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
    if std::env::args().any(|a| a == "--docs") {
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

    let spec = AppSpec::new("Rune Studio", (1280.0, 800.0), State::new, view);
    App::new(spec).run();
}
