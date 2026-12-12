# Rune Studio

**给 AI 快讯视频流水线的桌面驾驶舱。** 用 [Rune](https://github.com/anomalyco/rune) 构建，UI 组件与布局参考 [rune-ui](https://github.com/juncaifeng/rune-ui)。

[![CI](https://github.com/juncaifeng/rune-studio/actions/workflows/ci.yml/badge.svg)](https://github.com/juncaifeng/rune-studio/actions/workflows/ci.yml)

## 它解决什么

流水线本身在 `E:\git\vid`：脚本 JSON → 配音 → 渲染 → 上传 → 发布。目前全靠命令行，想看「这周出了几期、哪期还没出片、脚本里有什么」得翻目录。

Rune Studio 是一个只读控制台（v0.1）：

- 自动扫描 `data/*.json`，按日期倒序列出每一期
- 显示标题、期数、条目数与每条 headine / 标签
- 判断是否已出片（`out/ai-news-<date>[-<slug>]-portrait.mp4`）
- 一键打开成片、脚本、成片库
- 刷新目录，不重启

它不替代流水线，也不碰渲染逻辑——只把「现在有什么、在哪、状态如何」放到一个窗口里。

## 快速开始

要求：Windows 10/11、Rust 1.99+、Visual Studio Build Tools。

```powershell
git clone https://github.com/juncaifeng/rune-studio.git
cd rune-studio
cargo run --locked
```

默认读取 `E:\git\vid`。换目录：

```powershell
$env:RUNE_STUDIO_ROOT = "D:\work\vid"
cargo run --locked
```

## CI

| Job | 证明什么 |
|---|---|
| `rustfmt` | 格式一致 |
| `Cargo.lock is current` | 依赖可确定性解析 |
| `Windows build + clippy + tests` | 编译、lint、解析单测通过 |
| `Package Windows release` | 打 tag 自动产出 zip 与 Release |

全部在 GitHub Actions 的 `windows-latest` 上执行。

## 文档

- [产品定义](docs/PRODUCT.md)
- [PRD v0.1](docs/PRD.md)
- [路线图](docs/ROADMAP.md)
- [架构](docs/ARCHITECTURE.md)

## 许可

MIT。
