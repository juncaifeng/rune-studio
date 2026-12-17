# 干净 Windows 11 Pro VM 真实验收（WikiSkill）

日期：2026-12-17。由未参与实现的执行 Agent 在真实 Hyper-V VM 中按产品包完成一次从素材到发布的验证；主 Agent 负责人审、环境修复和外部发布授权执行。

## 结论

- **干净 Windows OS 的真实运行闭环已完成**：独立 VM 内 `RUNE-CLEAN` 安装 Windows 11 Pro、Rune doctor 全绿、真实 OpenCode 生成、两次审核、预检、真实渲染上传、最终 MP4 抽帧 QA、发布稿红线、剪贴板核对、用户授权 MCP 发布、主页核对 `note_id` 与 Rune 状态回填。
- **验收产物边界**：使用的可执行文件是当前 main 源码构建的 `target/debug/rune-studio.exe` 加 `product/resources`、`product/scripts`，**不是已发布的 v0.11.0 tag Windows zip**。发布版 zip 尚未包含后续 product resources / 同步修复，因此 v1.0 发布前仍需新 Release 并复验 zip。
- 披露：首次渲染因干净环境缺失 Remotion 浏览器缓存被中止；环境修复后重试一次成功。OpenCode 在素材阶段擅自改短已审核标题，人审②检查事实和限定语后追认该修订，同时记录流程偏差。

## 环境

| 项 | 值 |
|---|---|
| VM | `RuneStudio-Clean-v1`，Hyper-V Gen2，4 vCPU，8GB RAM，80GB 系统盘 |
| Guest | `RUNE-CLEAN`，Microsoft Windows 11 Pro，build 26300 |
| 安全启动 / TPM | Secure Boot On，vTPM enabled |
| 安装介质 | Microsoft 官方 Windows 11 x64 ISO `build 26300.9457`，SHA-256 `bd4307df32bc8af33b39ccecb1174aeb345386630f89a2b86c7a4e36b55ea650` |
| 无人值守 | `autounattend.xml` 独立 answer ISO；BIOS 启动需在 UEFI 时发送按键，SCSI VHDX 应答盘不适用 |
| Guest OpenCode | `0.0.0-dev-1466`，仅 `127.0.0.1:4096`，guest 专属随机密码；通过 OpenCode 官方 `auth export/import` 将 4 个真实集成授权迁入，不打印密钥 |
| Guest 模型 | `opencode-go/deepseek-v4.1-flash` |
| Guest Rune 配置 | `C:\vid`；项目 skill 安装到 `.opencode/skills/`，doctor 9项全过，含 guest 本地 OpenCode |
| 出网 | 通过 Hyper-V 内网 Host portproxy 访问代理，仅 172.19.160.0/20 防火墙范围；验收结束清理主机临时规则/代理/凭据文件 |

## 真实流程与结果

### 1. 文案导入与审核①

- 新文章：`https://mp.weixin.qq.com/s/rmS1mtEBMdb_png2Nvddvg`《谷歌重磅发布WikiSkill，技能可以自己进化了！》
- doc key：`docs/2026-08-30/谷歌重磅发布WikiSkill-技能可以自己进化了.md`，原文 6277 bytes，SHA-256 `2B70BAE5…6611AF8`。
- 选题是 Agent 技术研究解读，无渠道福利/使用引导/其他平台界面组合。
- Task：`agent-1797511262341`；session `ses_d7bfaca4affeAhlYT95rd5UmoV`。
- 初始 SELECTED：`Google 发布 WikiSkill：9B 超 27B`，置信度 0.799；主 Agent 核对原文数字后通过审核①。

### 2. 素材/QA 与审核②

- Guest OpenCode 生成背景与原文图 cards、credits、props、真实 TTS 和 6 张抽帧；4 个素材、每项 sha256 验证通过。
- 初始已审标题实测三行，OpenCode 在 QA 阶段自行改短为 `Google WikiSkill 9B 反超 27B` 并重跑评分。该行为不符合“审核后不要擅自改标题”的约定，已记录为流程异常；人审②检查事实、限定语和画面后追认修订标题。
- 真实最终 TTS/渲染 props：85.9s/预检 `ready=true`，6 帧无断标题/遮图/字幕粘连；封面字幕与 item3 画面写明 `9B 加技能 … 27B 裸模型`，避免 9B 超 27B 被断章取义。

### 3. 渲染与上传

- 首次尝试（21:28:46）：卡在 pipeline 独立 Remotion 浏览器缓存慢速下载（0-byte zip）且 Windows 防火墙提示遮挡 UI；无 MP4、无上传，主 Agent 终止该失败尝试。
- 环境修复：放行 guest Node/Remotion Chrome 的 Private/Domain 防火墙；复用 guest renderer 已下载同版本 455MB 浏览器缓存到 pipeline cache；关闭 PickerHost 提示。
- 重试一次（21:44:16 → MP4 写于 21:51:32）：成功。
- 最终 MP4：`C:\vid\out\ai-news-2026-12-17-google-wikiskill-portrait.mp4`，**24,343,241 bytes · 87.872s · 1080×1920 · 30fps**，SHA-256 `F1C95C1D…E5F9FC`。
- MinIO：`videos/ai-news/2026-12-17/google-wikiskill/portrait.mp4`，23.22 MB，2026-12-17T13:55:23.472Z；重试前列表无此新 key。
- 从实际 MP4 抽 6 帧复核，限定完整、无缺字/遮挡/叠字。轻微排版备注：封面字幕把「27B裸模型」拆为 `27B裸` / `模型。`，item2 字幕把「记录」拆行，outro 把「讲清」拆行；不阻断功能验收，列为字幕打磨项。

### 4. 发布稿与发布

- Guest 成片库生成 `C:\vid\data\xhs-google-wikiskill-2026-12-17.json`；7项红线全部通过；Rune UI 复制按钮显示「已复制 ✓」。
- Guest 剪贴板与发布稿拼装文本逐字一致：391 字符（标题+正文+4个话题）。
- 用户明确授权后，由 MCP `publish_with_video` 使用本次 `video_key` 发布一次，无重试。
- 账号主页核对最新第1条：**`Google WikiSkill 9B 反超 27B`，视频，`note_id=6b23f07b000000001003de2d`**。
- 链接：https://www.xiaohongshu.com/explore/6b23f07b000000001003de2d
- Guest 发布稿已写入 `status=published`、`note_id`、`published_at`；Rune 列表与状态显示已发布。

## 验收中发现的复用缺口

这些是干净 VM 实测暴露的产品化差距，不是本次运行失败：

1. **VC++ 运行库未预装**：pnpm 12 原生二进制报 `0xC0000135`，安装 VC++ x64 redistributable 后恢复；doctor 目前未检查。
2. **OpenCode CLI/授权迁移未纳入自动安装**：本次由管理员复制 CLI 二进制并用 `auth export/import` 迁移授权；应提供一个受控、可审计的团队 bootstrap 方案。
3. **Remotion 浏览器缓存路径不一致**：QA 用的 renderer cache 未被 pipeline 自动复用，首次渲染重复下载；doctor 应检查缓存或统一 cache dir。
4. **Windows 防火墙首次提示**：Node 监听触发 Windows Security 对话框可挡住桌面；应文档/安装器预置仅专用网络放行或提前说明。
5. **默认 Rune 窗口（1280×800）大于 1024×768 测试屏**：需最大化才能完整操作右栏。
6. **串行状态机流程约束**：OpenCode 在 QA 阶段自行改短已审标题；应在 skill/运行时强制“审核后标题变化必须返回人工审核”，或 UI 检测变化并阻断通过。
7. **字幕折行打磨**：三处中文词被自动拆行，可通过缩短口播句/结语文案或字幕排版规则消除。
8. **发布版 zip 尚需复核**：本次用当前 main 源码构建的 debug 程序 + resources 验收；下次 tag Release 应基于同一代码重新打包，并用 zip 复核一遍。

## 证据索引（主机 `E:\hyperv\rune-studio-clean-v1\acceptance\evidence\`）

- `source.md`、`material.json`、`review-1-*`、`review-2-*`、`vm-*` 系列
- `vm-wikiskill-assets/`（4素材+credits）、`vm-wikiskill-frames/`（最终6帧）、`vm-wikiskill-tts/`
- `vm-final-ai-news-2026-12-17-google-wikiskill-portrait.mp4`、`vm-final-contact-sheet.png`、`vm-final-qa.json`、`vm-minio.txt`
- `vm-render-status.json`、`vm-render-status-attempt1-blocked.json`
- `publish-redline-max.png`、`publish-redline-scrolled.png`、`publish-copied-confirmed.png`
- `vm-xhs-google-wikiskill-2026-12-17.json`（发布前）、`vm-xhs-google-wikiskill-2026-12-17-published.json`（发布后）
- `vm-publish-clipboard.txt`、`vm-publish-copy-check.json`、`vm-publish-receipt.json`、`vm-publish-profile-verified.json`
- `published-note.png`、`published-confirmed.png`
- `summary.json`（机器可读总状态）