# 干净 Windows 真实全程验收（v1.0 最后一项）

本清单给**未参与实现的另一名 Agent 或人**执行。必须从新解压的 Release 包和全新 vid 工作区开始，不得复用开发机的脚本、QA、成片、发布稿或截图。

## 1. 环境与秘密

- 干净 Windows 10/11（新 VM 或新机器），能访问 Release、vid 仓库、OpenCode、MinIO 和 TTS。
- 安装 Git、Node.js 22+、pnpm 12.4.1；按 vid 文档安装依赖。
- 通过安全渠道配置 OpenCode、MinIO、TTS 凭据。密码、API key、预签名 URL 不得进入配置文件、日志或证据目录。
- 选一个模型能力/技术解读类素材，不选渠道活动。使用新的 ASCII slug：`team-v1-<日期>`。

先记录：OS 版本、机器/VM 标识、Release zip SHA-256、vid commit、Node/pnpm 版本、OpenCode URL（仅地址）。

## 2. 从分发包安装

```powershell
Expand-Archive .\rune-studio-vX.Y.Z-windows.zip -DestinationPath .\studio
Set-Location .\studio
.\rune-studio.exe --configure "<全新VID目录>" --opencode-url "<真实URL>"
.\rune-studio.exe --install-skills
.\rune-studio.exe --doctor
```

保存 doctor 原始 JSON、项目 skill 路径和包内/项目 SKILL hash。所有检查必须 ready=true；不允许跳过 OpenCode。

## 3. 创作与两次人工审核

由验收 Agent 在 Rune Studio 文档页选择新素材并启动创作。保存：

1. 新任务 JSON、真实 session ID、素材 key（不得使用旧任务）。
2. 事实清单、完整脚本、候选标题和评分器 SELECTED 输出。
3. 审核①截图：人核对事实、数字、标题后点击继续。
4. 背景/插图/credits、抽帧和 QA 记录。
5. 审核②截图：人检查封面、条目、字幕和插图后点击继续。

Agent 只能写 `data/`、`public/`、`out/`。任何失败都在同一 session 只补失败项，保存补齐前后状态，禁止重新选题或拿旧文件替代。

## 4. 预检与真实渲染

保存 `episode-preflight` JSON，必须 `ready=true`。由人点击渲染上传，保存完整日志、退出状态、props、时长和 MinIO `pnpm oss ls videos/ai-news/<日期>/` 输出。

渲染完成后重新抽封面、至少两个条目和结尾，记录最终帧 QA。若改稿，必须重做 QA、预检和渲染；不得沿用渲染前的 QA 作为最终帧验收。

## 5. 发布稿与人工发布

在成片库选择刚上传的新 key 生成发布稿，保存：

- `data/xhs-team-v1-<日期>-<日期>.json` 及 7 项检查截图。
- 复制前后文案的 UTF-8 逐字比较结果。
- 未通过红线时不得复制；渠道活动类不得转为小红书发布稿。

**最后一步由账号持有人在发布页人工核对并点击发布。** Agent 不得自动发布。实际发布后由人填写 `note_id`、`published_at` 和发布页证据；未完成人工发布就标记 `pending`，不能把 v1.0 全程验收写成通过。

## 6. 证据目录与完成判定

建议目录：`out/team-acceptance/<日期>-team-v1/`

```text
environment.json / doctor.json / task.json
review-1.png / review-2.png / preflight.json
render.log / minio.txt / final-qa.json / final-frames/
publish-draft.json / redline.png / publish-receipt.json
```

只有同时满足以下条件才通过：

- 环境、session、任务、脚本、成片 key 都是本次新建，时间顺序一致。
- 两次人工审核、预检 ready、真实渲染上传、最终帧 QA、发布稿红线均有证据。
- 人工发布 receipt 含真实 `note_id`；否则全流程状态只能是 `pending`。
- 证据无密码、API key、MinIO 签名参数或他人私人信息。