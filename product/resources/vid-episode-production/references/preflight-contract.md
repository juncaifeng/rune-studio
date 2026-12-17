# 渲染前完整性契约（产品包版本）

Rune Studio 与项目级 `vid-episode-production` skill 使用同一套脚本。调用时显式传 `--root <VID_ROOT>`，不要依赖脚本所在目录或某台机器的盘符。

## ready 的定义

`ready = checks 中没有 fail`。UI 只读这个字段决定是否允许渲染；warn 展示但不阻塞。输出为 JSON：`{ready, script, scriptPath, checks[]}`，每个 check 含 `id/label/status/message`。

## 检查项

| id | 名称 | fail 条件 | 通过证据 |
|---|---|---|---|
| script | 脚本与口播 | 标题/口播为空或占位、items 为空、必要字段为空或超上限 | 完整脚本；条目 ≤4，>4 仅 warn；source/tag 缺失仅 warn |
| title | 标题评分 | 无 titles 文件、SELECTED 与 intro.title 不一致、选中标题有硬伤、verdict=打回 | `data/titles-*.json` 与评分结果一致 |
| assets | 背景与插图 | 无背景、文件缺失、远程图未落 public、缺 credits 条目/sha256 或 hash 不一致 | public 文件与同目录 credits.json 逐项对应 |
| duration | 时长预算 | 估算 >95s；90–95s 为 warn | 有效字数 / 5.8 + 2.5 + (条目数-1)×0.7 |
| layout | 版式验收 | 缺 QA 或 passed 不是 true | `data/qa-<脚本名>.json`，passed=true，有 stills 和 notes |

## QA 记录

```json
{
  "passed": true,
  "script": "ai-news-2026-12-16-example",
  "checkedAt": "2026-12-16T03:20:00.000Z",
  "notes": "封面两行、副标题一行；条目标题无断词；图卡清晰",
  "stills": ["out/check-cover.png", "out/check-item-1.png"]
}
```

`script` 不带 `.json`。QA 只证明人已验收的记录存在且通过，不能代替真实抽帧检查。

## 工具

```powershell
node "<SKILL_DIR>/scripts/title-score.mjs" --script "<脚本>" --candidates "<候选>"
node "<SKILL_DIR>/scripts/write-qa-record.mjs" --root "<VID_ROOT>" --script "<脚本>" --stills out/check-a.png --notes "<说明>"
node "<SKILL_DIR>/scripts/episode-preflight.mjs" --root "<VID_ROOT>" --script "<脚本>"
```

发布包的 `fixtures/preflight` 和 `scripts/check-package.mjs` 可在不调用模型、不渲染的情况下验证契约文件与失败门禁。