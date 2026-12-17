# 架构

## 进程与模块

```text
src/main.rs       CLI（configure/install-skills/doctor/list）与 Rune AppSpec
src/config.rs     用户级 JSON 配置；环境变量覆盖；不保存密码
src/resources.rs  包内资源定位、项目 skill 安装、首启检查
src/agent.rs      OpenCode session/prompt/SSE/outcome、任务状态机、共享预检
src/state.rs      期数/成片/文档/发布稿、渲染子进程、UI 状态
src/pages.rs      四页工作台、首启横幅、两次人工审核与发布稿卡片
```

## 配置优先级

`RUNE_STUDIO_ROOT` / `OPENCODE_BASE_URL` 环境变量 → `%APPDATA%/rune-studio/config.json` → 本地回退。`RUNE_STUDIO_CONFIG` 可指定另一份配置，供隔离测试和团队自动化使用。配置文件只有 `vid_root` 与 `opencode_base_url`；密码只来自环境变量或 OpenCode 本机 service.json。

## 标准创作资源

Release 的 `resources/vid-episode-production/` 是版本化创作包，包含 SKILL、契约、标题评分、预检与 QA 工具。`--install-skills` 复制到 `<vid>/.opencode/skills/vid-episode-production/`，这是 OpenCode V2 项目级发现目录。默认不覆盖人工修改，`--force` 才允许更新。

UI 和 Agent 的预检优先调用包内脚本并显式传 `--root <vid>`；项目 skill 与包内文件不一致时首启/doctor 失败，避免两套规则。兼容调试可用 `RUNE_STUDIO_RESOURCES` 或 `RUNE_STUDIO_PREFLIGHT` 覆盖。

## 数据流

启动 → 读取配置与首启检查 → 扫描 `data/` → 选择/创建/Agent 任务 → `episode-preflight.mjs` → ready 后调用 TS 渲染流水线 → MinIO 成片 → 发布稿红线检查 → 人工发布。

解析期数只依赖 `date`、`intro.title`、`items[]` 等必要字段；渲染真相仍在 TS 仓库。Agent 任务持久化在 `data/agent-runs/`，发布稿在 `data/xhs-*.json`，发布状态仍在本地注册表。

## 可复用验收

- `product/scripts/check-package.mjs`：只依赖 Node，在中文/空格临时路径验证五项契约与 QA 失败恢复。
- `product/scripts/check-doctor.ps1`：对真实 exe 验证独立配置、安装前失败、项目 skill 安装后 ready。
- GitHub Actions 在干净 Windows runner 执行二者；Release 在压缩前对实际 `dist/` 再执行 doctor。

这些检查不调用模型、不渲染、不验证 MinIO/TTS 凭据；真实创作与人工发布仍需另行验收。