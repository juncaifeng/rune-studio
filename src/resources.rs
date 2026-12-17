//! 产品包资源定位、项目级 skill 安装与首启检查。

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::state::PreflightCheck;

pub const SKILL_ID: &str = "vid-episode-production";

pub fn bundle_root() -> PathBuf {
    if let Ok(path) = std::env::var("RUNE_STUDIO_RESOURCES") {
        if !path.trim().is_empty() {
            return PathBuf::from(path);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let bundled = dir.join("resources");
            if bundled.join(SKILL_ID).join("SKILL.md").is_file() {
                return bundled;
            }
        }
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("product")
        .join("resources")
}

pub fn skill_dir() -> PathBuf {
    bundle_root().join(SKILL_ID)
}

pub fn project_skill_dir(root: &Path) -> PathBuf {
    root.join(".opencode").join("skills").join(SKILL_ID)
}

pub fn preflight_script(root: &Path) -> PathBuf {
    if let Ok(path) = std::env::var("RUNE_STUDIO_PREFLIGHT") {
        if !path.trim().is_empty() {
            return PathBuf::from(path);
        }
    }
    let bundled = skill_dir().join("scripts").join("episode-preflight.mjs");
    if bundled.is_file() {
        return bundled;
    }
    root.join("scripts").join("episode-preflight.mjs")
}

pub fn fixture_root() -> PathBuf {
    bundle_root().join("fixtures").join("preflight")
}

fn check(id: &str, label: &str, status: &str, message: impl Into<String>) -> PreflightCheck {
    PreflightCheck {
        id: id.into(),
        label: label.into(),
        status: status.into(),
        message: message.into(),
    }
}

fn command_version(command: &str) -> Result<String, String> {
    let program = if cfg!(windows) && command == "pnpm" {
        "pnpm.cmd"
    } else {
        command
    };
    let out = Command::new(program)
        .arg("--version")
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (fs::read(a), fs::read(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

pub fn startup_checks(root: &Path) -> Vec<PreflightCheck> {
    let mut checks = Vec::new();
    let config = crate::config::load();
    let config_path = crate::config::config_path();
    if let Some(error) = config.error {
        checks.push(check("config", "用户配置", "fail", error));
    } else if config_path.is_file() {
        checks.push(check(
            "config",
            "用户配置",
            "pass",
            config_path.display().to_string(),
        ));
    } else {
        checks.push(check(
            "config",
            "用户配置",
            "warn",
            format!(
                "尚未写入 {}；可运行 --configure <VID_ROOT>",
                config_path.display()
            ),
        ));
    }
    let vid_ok = root.is_dir()
        && root.join("package.json").is_file()
        && root.join("templates").join("ai-news").is_dir()
        && root.join("data").is_dir();
    checks.push(check(
        "vid",
        "vid 工作区",
        if vid_ok { "pass" } else { "fail" },
        if vid_ok {
            root.display().to_string()
        } else {
            format!(
                "{} 缺 package.json / data / templates/ai-news；运行 --configure <VID_ROOT>",
                root.display()
            )
        },
    ));

    let skill = skill_dir();
    let required = [
        "SKILL.md",
        "references/preflight-contract.md",
        "scripts/episode-preflight.mjs",
        "scripts/title-score.mjs",
        "scripts/write-qa-record.mjs",
    ];
    let missing = required
        .iter()
        .filter(|rel| !skill.join(rel).is_file())
        .copied()
        .collect::<Vec<_>>();
    checks.push(check(
        "resources",
        "产品创作资源",
        if missing.is_empty() { "pass" } else { "fail" },
        if missing.is_empty() {
            skill.display().to_string()
        } else {
            format!("{} 缺 {}", skill.display(), missing.join("、"))
        },
    ));

    let project = project_skill_dir(root);
    let project_ok = required
        .iter()
        .all(|rel| same_file(&skill.join(rel), &project.join(rel)));
    checks.push(check(
        "project_skill",
        "项目级 Agent skill",
        if project_ok { "pass" } else { "fail" },
        if project_ok {
            project.display().to_string()
        } else {
            format!(
                "{} 未安装或与产品包不同；运行 --install-skills（更新用 --force）",
                project.display()
            )
        },
    ));

    for (command, id, label) in [("node", "node", "Node.js"), ("pnpm", "pnpm", "pnpm")] {
        match command_version(command) {
            Ok(version) => checks.push(check(id, label, "pass", version)),
            Err(error) => checks.push(check(
                id,
                label,
                "fail",
                format!("找不到 {}：{}", command, error),
            )),
        }
    }
    checks.push(check(
        "opencode_config",
        "OpenCode 地址",
        "pass",
        format!("{}；连接与鉴权由 --doctor 验证", config.opencode_base_url),
    ));
    checks
}

fn copy_tree(source: &Path, target: &Path, force: bool) -> Result<(), String> {
    for entry in fs::read_dir(source).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let from = entry.path();
        let to = target.join(entry.file_name());
        if from.is_dir() {
            fs::create_dir_all(&to).map_err(|e| e.to_string())?;
            copy_tree(&from, &to, force)?;
        } else {
            if to.exists() && !force && !same_file(&from, &to) {
                return Err(format!(
                    "{} 已有人工修改；确认更新时使用 --force",
                    to.display()
                ));
            }
            if let Some(parent) = to.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            fs::copy(&from, &to).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

pub fn install_skill(root: &Path, force: bool) -> Result<PathBuf, String> {
    if !root.is_dir() {
        return Err(format!("vid 工作区不存在：{}", root.display()));
    }
    let source = skill_dir();
    if !source.join("SKILL.md").is_file() {
        return Err(format!("产品包缺 skill：{}", source.display()));
    }
    let target = project_skill_dir(root);
    copy_tree(&source, &target, force)?;
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::{install_skill, project_skill_dir};
    use std::fs;

    #[test]
    fn installs_project_skill_without_overwriting_manual_changes() {
        let root = std::env::temp_dir().join(format!("rune-skill-install-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let target = install_skill(&root, false).unwrap();
        assert!(target.join("SKILL.md").is_file());
        install_skill(&root, false).unwrap();
        fs::write(target.join("SKILL.md"), "manual edit").unwrap();
        assert!(install_skill(&root, false).is_err());
        assert_eq!(
            fs::read_to_string(target.join("SKILL.md")).unwrap(),
            "manual edit"
        );
        assert_eq!(project_skill_dir(&root), target);
        let _ = fs::remove_dir_all(root);
    }
}
