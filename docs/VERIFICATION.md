# 真实联调与真机验收

验收日期：2026-12-17。以下均为真实 OpenCode server、真实 vid 文件和 Windows CUA 操作；mock 只用于早期协议测试，不作为真实模型生成证据。

## M1：创作、审核、补齐、渲染

- OpenCode：`http://127.0.0.1:28894`，使用本机凭据鉴权；真实 session `ses_d7fdd9383ffe8UUPYK2yBhYBhk`。
- 任务：`data/agent-runs/agent-1797446069367.json`；脚本：`data/ai-news-2026-12-15-deepseek-m1.json`。
- Agent 未写 `material` 时可回退关联真实脚本；缺 QA 时显示失败原因，同一 session 只补失败项。QA 落盘后重新预检自动回到 `ready=true`，无需重新选题。
- 标题/副标题可在线保存并重跑预检。超长标题会展示「评分器 SELECTED 与脚本标题不一致」；恢复原题后回到 `ready=true`。恢复后的脚本与测试前备份 SHA-256 完全一致。
- 从 Agent 就绪状态点击去渲染，真实完成配音、渲染和上传。MinIO 对象：`videos/ai-news/2026-12-15/deepseek-m1/portrait.mp4`，22.58 MB，91.0 秒。

截图：`out-shots/m1-repair-ready-agent2.png`、`m1-render-uploaded.png`、`m1-long-title-rejected.png`、`m1-title-restored-ready.png`。

## M2：成片库到发布稿

- 从刚上传的 deepseek-m1 成片生成 `data/xhs-deepseek-m1-2026-12-15.json`，来源正确回退到 `docs/2026-12-15/news261214.md`。
- 7 项检查全部通过；复制按钮反馈「已复制 ✓」，没有执行任何自动发布。
- 剪贴板与 JSON 生成的「标题 + 正文 + 话题」逐字比较：`CLIPBOARD_EXACT_MATCH=True`，双方均为 280 字符。该验证同时发现并修复了 PowerShell 默认代码页导致的中文乱码。
- 选择 `videos/ai-deals/2026-12-02/portrait.mp4` 后，界面同时显示「福利措辞：额度」和「渠道红线」失败；无复制按钮，未写入 `xhs-ai-deals-daily-2026-12-02.json`。
- 载入既有 `xhs-minimax-msa2-2026-12-16.json` 后，SHA-256 保持 `244B485263C87F4E2D7359C3BE5CAAA87A0074D2CA5470085CE4C66BEFB7B099`，`status/note_id/published_at` 未改变。
- 无 slug 的跨模板命名冲突已修复；测试产生的临时 daily 草稿已清理。

截图：`out-shots/m2-publish-ready.png`、`m2-publish-copied-button.png`、`m2-redline-blocked.png`。

## v1.0 首步：可移植产品包与首启检查（2026-12-17）

- `product/resources/vid-episode-production/` 已纳入 SKILL、契约、标题评分、预检和 QA 工具；真实 vid 使用项目级 `.opencode/skills/`，不再依赖预装全局 skill。
- `node product/scripts/check-package.mjs`：在带空格和中文的隔离路径返回 `ok=true / portablePaths=true`；script/assets/duration/layout 全 pass，标题 warn 不阻塞；删除 QA 后 layout fail，用包内 write-qa 补回后 ready=true。
- `pwsh product/scripts/check-doctor.ps1 -ExePath target/debug/rune-studio.exe`：安装前 `exit=1 / ready=false / projectSkill=fail`，安装后 `exit=0 / ready=true / projectSkillInstalled=true`，`passwordPresent=false`。
- 真实 vid `rune-studio.exe --doctor`：config/vid/resources/project_skill/node/pnpm/package_fixture/opencode 全 pass；OpenCode `/api/info` 返回 `0.0.0-dev-1466`。包内与项目 skill 哈希一致。
- 首启 CUA：缺配置和项目 skill 时显示修复横幅及三条命令；完成配置后 `startupBanner=false / configError=false / readyText=true`。截图 `out-shots/v1-startup-action-needed.png`、`v1-startup-ready.png`。
- 另一名未参与实现的 Agent 已按 INSTALL 独立复验通过，报告见 `docs/TEAM-ACCEPTANCE.md`（session `ses_d7e9e32b8ffe4mOtGwOITSl7xh`）。该步**不等于**干净 Windows 上真实创作、渲染、人工发布的团队全程验收；后者仍在路线图。

## 静态检查

- `cargo test --locked`：21 项通过（新增用户配置、项目 skill 防覆盖及完成态/真实产物同步恢复）。
- 干净 Hyper-V Windows 11 Pro VM 真实验收：WikiSkill 文章独立 Agent 全流程完成，真实发布 `note_id=6b23f07b000000001003de2d`，详见 `docs/CLEAN-VM-ACCEPTANCE.md`（含首次渲染环境重试、标题流程偏差与产品化缺口）。
- 本机隔离真实全流程报告：`docs/LOCAL-ISOLATED-ACCEPTANCE.md`（Gemini Titanium，真实 note_id=`6b2395c5000000000401ce75`）。
- `cargo clippy --locked --all-targets -- -D warnings`：通过。
- 真机交互使用 UIA/AX 断言，截图用于检查布局；没有仅凭截图判定操作成功。