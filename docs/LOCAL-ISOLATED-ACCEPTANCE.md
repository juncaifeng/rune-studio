# 本机隔离真实全流程验收（Gemini Titanium）

日期：2026-12-17。本文记录用户指定文章 `https://mp.weixin.qq.com/s/V_QWDgreLt1BldebomuUqg` 的真实验证。

## 验收口径

- 环境：`E:\team-acceptance\rune-v1`，使用新 vid、新配置、新 OpenCode session 和新 slug。
- 另一名执行 Agent：`ses_d7def0212ffef04WdmLfUlSitz`；两次审核由主 Agent 人审门执行。
- **本机隔离不等于干净 Windows OS**，`cleanWindowsOS=false`。干净 OS 的团队复用仍需另验。
- 上一期 `qwen-svg-code-av` 保持人工发布 pending，没有改成已发布。
- 本期最后由用户明确授权 MCP 直接发布，发布后人工作回执核对和 Rune 状态标记。

## 创作与审核

- 素材：`docs/2026-12-17/谷歌发布王炸模型Gemini-Titanium-对普通用户就一个态度-老子不给.md`
- Task：`agent-1797487867751`
- OpenCode session：`ses_d7d5fc889ffe46hqx6PTizKHZF`
- 脚本：`data/ai-news-2026-12-17-gemini-titanium.json`
- 最终标题：`Gemini Titanium 零日破百`，SELECTED conf=0.709
- 副标题：`48小时超100个零日，个人暂不开放`
- 最终条目 3：`Fairwind Beacon 机构版`

原文的 48 小时、100+ 零日、Chrome 140、Fairwind 限制与价格均核对；保留 CVE 未公开和独立复现前视为厂商测试结果的边界。未写福利或注册/使用引导。

审核①后，封面三行和 item-3 断词均未放行；经过两轮标题修复，最终封面为 `Gemini Titanium / 零日破百`，item-3 单行且「机构」完整。QA `passed=true`，preflight `ready=true`。

## 真实渲染与最终帧

- MinIO：`videos/ai-news/2026-12-17/gemini-titanium/portrait.mp4`
- 本地：`E:\team-acceptance\rune-v1\vid\out\ai-news-2026-12-17-gemini-titanium-portrait.mp4`
- 大小：27,793,538 bytes（MinIO 显示 26.51 MB）
- 时长：78.507 秒，1080×1920，30 fps
- 使用 Remotion 自带 ffmpeg 从实际 MP4 抽封面、三个条目和结尾共 5 帧，全部无断词、遮挡或字幕粘连。

## 发布稿与真实发布回执

- 发布稿：`data/xhs-gemini-titanium-2026-12-17.json`
- 7 项红线检查全过；剪贴板 331 字符与预期逐字一致。
- 用户明确授权 MCP 发布，登录态先检查通过，未重试。
- 账号主页已核对真实笔记：`6b2395c5000000000401ce75`
- 链接：https://www.xiaohongshu.com/explore/6b2395c5000000000401ce75
- 发布稿已写入 `status=published`、`note_id`、`published_at`；Rune Studio 也已显示「已发布」。
- 证据中的主页访问令牌已移除，`SENSITIVE_MATCH_COUNT=0`。

## 同步缺陷与修复

真实验收发现并完成态/产物同步问题：提前推进、Facts 不推进、素材完成后不进入审核②。最终规则是完成态必须和对应真实产物同时满足；恢复只读文件验收，不重复调用 Agent、不越过人工审核。

- `77f5a60`：只等待真实完成并补脚本关联
- `da9f92b`：素材已齐全时只恢复审核②，不重复 prompt
- `013791a`：完成态 + 脚本/标题或 QA 双条件
- 21 项 Rust 测试通过；干净 Windows CI `49993733408` 通过。

## 证据与剩余边界

证据目录：`E:\team-acceptance\rune-v1\evidence\article-2\`，含 source、doctor、任务、两次审核、标题修复、credits、preflight、MinIO、实际 MP4 最终帧、发布稿、剪贴板比对、发布回执与截图。

本机隔离全流程已完成。v1.0 仍需在干净 Windows OS 上复验，不能因本次成功而省略。