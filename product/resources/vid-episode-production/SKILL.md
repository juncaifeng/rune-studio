---
name: vid-episode-production
description: 从一篇文档完成 AI 快讯的事实、脚本、标题、素材、抽帧 QA 与预检；交给 Rune Studio 渲染和人工发布。用于创作、补齐渲染前准备或修复 preflight 失败项。
---

# vid-episode-production：从文档到可渲染的一期视频

任何 Agent 或人都在 **vid 工作区根目录** 执行本流程。Rune Studio 的 OpenCode session 已把该目录设为当前工作目录，不要假设固定盘符或目录名。

## 路径约定

- `VID_ROOT`：当前 vid 工作区根目录，包含 `data/`、`public/`、`out/`、`templates/`。
- `SKILL_DIR`：本 `SKILL.md` 所在目录。脚本和 references 都相对它定位，不依赖用户目录。
- 预检：`node "<SKILL_DIR>/scripts/episode-preflight.mjs" --root "<VID_ROOT>" --script "<VID_ROOT>/data/ai-news-<日期>-<slug>.json"`
- 标题评分：`node "<SKILL_DIR>/scripts/title-score.mjs" --script "<脚本路径>" --candidates "<候选路径>"`
- QA 写入：`node "<SKILL_DIR>/scripts/write-qa-record.mjs" --root "<VID_ROOT>" --script "<脚本路径>" --stills out/check-a.png,out/check-b.png --notes "<验收说明>"`
- 契约：`<SKILL_DIR>/references/preflight-contract.md`。

## 边界与交付物

输入：一篇已导入的文章、日期、ASCII slug。只允许写 `data/`、`public/`、`out/`；不得覆盖已有期数，不自动渲染或发布。

必须交付：

1. `data/ai-news-<日期>-<slug>.json` 完整脚本，含 `material.doc/name/title/url` 关联。
2. `data/titles-<日期>-<slug>.json` 8–10 个候选；脚本标题是评分器 SELECTED。
3. `public/images/<日期>-<slug>/` 背景、插图和 `credits.json`（每条含 bytes、sha256、来源、许可）。
4. `data/qa-ai-news-<日期>-<slug>.json`，`passed=true`，含真实抽帧与验收说明。
5. 预检 `ready=true`。两次人工审核和渲染按钮仍由人操作。

## 创作步骤（顺序不要跳）

### 1. 读原文，列事实清单

写清目标读者最关心什么、实体全名、可核验数字和出处句。渠道活动类（平台名 + 福利 + 怎么用）不走小红书；模型能力和技术解读优先。

### 2. 写完整脚本，不停在骨架

按 `templates/ai-news/src/schema.ts` 写脚本：

- `intro.title`：封面最多两行，主语与实体写全；`subtitle` 尽量一行。
- `intro.voiceover`：第一句直接说最重要事实，再补背景。
- `items` 快讯不超过 4 条，每条填全 `headline/summary/voiceover/source/tag`；口播有数字和「所以呢」。
- `background` 是脚本级整期背景；`items[].image` 只作上半部插图，不能混用。
- 禁止「待补充」「未命名」「tttt」等占位。目标文件已存在时给 slug 加 `-m1` 或递增后缀。

完成后停止，等待人工审核①。

### 3. 标题候选、评分与封面实测

写 8–10 个候选，运行上方标题评分命令，取输出中的 SELECTED 回填 `intro.title`。评分器只是过滤器；封面实测三行时必须改短并重新评分、抽帧。

### 4. 素材与 credits

- 背景每天一张 960x1344，生成 prompt 必须含 `no text, no letters, no watermark`。
- 插图优先级：原文溯源截图 > 厂家标识图 > 公开素材 > 生成图；只放上半部 card。
- 文件落到 `public/images/<日期>-<slug>/`，`credits.json` 逐项登记 `file/title/source/license/bytes/sha256/usedIn`。

### 5. 抽帧验收并写 QA

在 `VID_ROOT` 生成 props，用流水线抽帧工具抽封面、每条有插图的条目和结尾。检查：封面标题 ≤2 行、headline 不断词、summary 不遮图、字幕不粘连、背景与插图分工正确、总时长 ≤90 秒。

发现问题先改脚本/标题并重新抽帧。通过后运行上方 QA 写入命令；`stills` 必须是真实存在的文件。

完成后停止，等待人工审核②。

### 6. 预检，失败只补失败项

运行上方预检命令，逐项检查 `script/title/assets/duration/layout`。只有 `ready=true` 才能让人点击渲染。失败时沿用同一期，只修 message 指向的项目，不重选题、不重复渲染。

### 7. 人工渲染上传与复核

人工审核通过后，在 Rune Studio 点击渲染。需要命令行时在 `VID_ROOT` 执行：

```powershell
pnpm pipe news --date=<日期> --script=data/ai-news-<日期>-<slug>.json --voice --tts=http --sfx=audio/sfx/whoosh-1489.mp3 --gap=700 --render --variant=portrait --upload --slug=<slug>
```

必须带 slug。核对时长、MinIO key 和大小，抽最终帧复核；若改稿，QA、预检和渲染都要重新做。

### 8. 发布稿与人工发布

渲染后在 Rune Studio 成片库生成发布稿。标题 ≤20 单位，正文不含其他平台 UI/logo、福利措辞和引导动作；标签 3–5 个，video key 只用相对路径。自动检查不代替画面 QA，最终发布始终由人确认。

## 交付汇报

必须给出：标题与 SELECTED 置信度、时长、成片 key、props 和 QA 路径、预检 ready 结果、失败项补齐方式。未发布要明确说未发布；已发布才记录笔记 ID。