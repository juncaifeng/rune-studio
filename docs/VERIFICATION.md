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

## 静态检查

- `cargo test --locked`：16 项通过。
- `cargo clippy --locked --all-targets -- -D warnings`：通过。
- 真机交互使用 UIA/AX 断言，截图用于检查布局；没有仅凭截图判定操作成功。