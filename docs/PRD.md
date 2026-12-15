# PRD：Rune Studio v0.1

## 目标

给 `E:\git\vid` 一个可用的只读桌面控制台，覆盖「看期数、看结构、看状态、打开产物」。

## 功能范围

| 功能 | 说明 | 验收 |
|---|---|---|
| 扫描期数 | 读取 `data/*.json`，解析 date/slug/title/items | 列出 12-11 的 qwensvg、subq、nb3 等 |
| 排序 | 日期 + slug 倒序 | 新期在最上 |
| 出片状态 | 检查 `out/ai-news-<date>[-<slug>]-portrait.mp4` | 有文件显示「已出片」 |
| 详情 | 标题、条目数、每条 headline/tag | 与 JSON 一致 |
| 动作 | 打开成片 / 脚本 / 成片库 | 资源管理器或浏览器打开 |
| 刷新 | 重扫目录 | 新脚本无需重启 |
| 目录覆盖 | `RUNE_STUDIO_ROOT` | 指向临时目录也能列出 |

## 验收标准

- [ ] `cargo test` 通过（解析 + 标签两个单测）
- [ ] CI 的 fmt / lock / build+clippy+test 全绿
- [ ] 打 `v0.1.0` tag 产出 Windows zip
- [ ] 在真实 `E:\git\vid` 上能列出当期并打开成片

## 指标

- 从打开到找到目标成片：< 10 秒
- 因文件名判断错误导致的误操作：0

## 风险

| 风险 | 应对 |
|---|---|
| 脚本 schema 变化 | 只读取 date/intro/items 三个字段，其余忽略 |
| 成片命名不一致 | 同时尝试带 slug 与不带 slug 两种路径 |
| Rune API 变动 | 固定 rev，升级单独 PR |


---

# PRD：Rune Studio v0.2

## 目标

把成片库首页的「成片浏览」和「文档预览」搬进桌面端。

## 功能

| 功能 | 验收 |
|---|---|
| 成片库页 | 读取 `manifest.json`，按上传时间倒序列出，点「播放」用系统打开 |
| 文档页 | 列出 `docs/` 对象，点选后在右侧渲染 Markdown |
| 导航 | 侧栏可切换 期数 / 成片库 / 文档 |
| CLI | `--videos`、`--docs` 输出列表 |

## 未覆盖（留给 v0.3）

- 文档上传
- 触发渲染与日志
- 内嵌视频播放器
