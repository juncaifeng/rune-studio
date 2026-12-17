//! 三栏：侧栏导航 + 列表 + 详情。覆盖 期数 / 成片库 / 文档 三个页面。

use rune::tok::{self, type_, Theme};
use rune::{col, el, row, text, Cx, El, ScrollSpec, SurfaceFit};
use rune_kit::{root, Button, Kit, Markdown, MissingImage, TextInput};
use std::sync::Arc;

use crate::state::{Page, State};

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let dark = cx.system_dark();
    let t = tok::theme(dark);
    let k = Kit::neutral(dark);

    let body = row()
        .w_full()
        .h_full()
        .fill(t.bg)
        .child(sidebar(s, &t, &k, dark))
        .child(el().w(1.0).h_full().fill(t.control_off))
        .child(
            col()
                .grow(1.0)
                .h_full()
                .min_h(0.0)
                .child(detail(s, &t, &k, dark)),
        );

    root(body, Vec::new())
}

fn sidebar(s: &State, t: &Theme, k: &Kit, dark: bool) -> El {
    let mut nav = row().w_full().gap(4.0).padding(3.0).radius(8.0).fill(t.bg);
    for (label, page) in [
        ("期数", Page::Episodes),
        ("成片库", Page::Videos),
        ("文档", Page::Docs),
        ("创作", Page::Agent),
    ] {
        let active = s.page == page;
        let cell = col()
            .grow(1.0)
            .h(28.0)
            .center()
            .radius(6.0)
            .fill(if active { t.card } else { t.bg })
            .hover(t.press)
            .cursor(rune::Cursor::Pointer)
            .on_press(move |s: &mut State| s.set_page(page))
            .child(text(label).font(type_::LABEL).color(if active {
                t.text
            } else {
                t.text_secondary
            }));
        let cell = if active {
            cell.border(1.0, t.card_border)
        } else {
            cell
        };
        nav = nav.child(cell);
    }

    let q = s.query.text.trim().to_lowercase();
    let mut list = col().w_full().gap(4.0);
    let mut shown = 0usize;
    match s.page {
        Page::Episodes => {
            for (i, ep) in s.episodes.iter().enumerate() {
                if !q.is_empty() && !ep.label().to_lowercase().contains(&q) {
                    continue;
                }
                shown += 1;
                let active = s.selected == Some(i);
                list = list.child(
                    list_row(
                        ep.label().as_str(),
                        ep.status(),
                        active,
                        t,
                        t.text_secondary,
                    )
                    .on_press(move |s: &mut State| s.select(i)),
                );
            }
        }
        Page::Videos => {
            for (i, v) in s.videos.iter().enumerate() {
                if !q.is_empty() && !(v.name.to_lowercase().contains(&q) || v.date.contains(&q)) {
                    continue;
                }
                shown += 1;
                let active = s.selected_video == Some(i);
                let published = s.published.contains(&v.href);
                let sub = format!(
                    "{} · {} · {}",
                    v.date,
                    fmt_size(v.bytes),
                    if published { "已发布" } else { "未发布" }
                );
                let sub_color = if published {
                    published_color(dark)
                } else {
                    t.text_secondary
                };
                list = list.child(
                    list_row(v.name.as_str(), sub.as_str(), active, t, sub_color)
                        .on_press(move |s: &mut State| s.select_video(i)),
                );
            }
        }
        Page::Docs => {
            for (i, d) in s.docs.iter().enumerate() {
                if !q.is_empty() && !d.name.to_lowercase().contains(&q) {
                    continue;
                }
                shown += 1;
                let active = s.selected_doc == Some(i);
                let sub = format!(
                    "{} · {}",
                    d.updated_at.get(0..16).unwrap_or(""),
                    fmt_size(d.size)
                );
                list = list.child(
                    list_row(d.name.as_str(), sub.as_str(), active, t, t.text_secondary)
                        .on_press(move |s: &mut State| s.select_doc(i)),
                );
            }
        }
        Page::Agent => {
            for (i, task) in s.agent_shown.iter().enumerate() {
                if !q.is_empty()
                    && !(task.title.to_lowercase().contains(&q)
                        || task.material_name.to_lowercase().contains(&q))
                {
                    continue;
                }
                shown += 1;
                let active = s.selected_agent == Some(i);
                let sub = format!("{} · {}", task.material_name, agent_stage_text(&task.stage));
                let sub_color = agent_stage_color(&task.stage, dark, t);
                list = list.child(
                    list_row(task.title.as_str(), sub.as_str(), active, t, sub_color)
                        .on_press(move |s: &mut State| s.select_agent(i)),
                );
            }
        }
    }

    if shown == 0 && !q.is_empty() {
        list = list.child(
            col().w_full().padding(8.0).child(
                text("没有匹配结果")
                    .font(type_::LABEL)
                    .color(t.text_secondary),
            ),
        );
    }

    let _ = k;
    col()
        .w(300.0)
        .h_full()
        .padding(12.0)
        .gap(10.0)
        .fill(t.card)
        .child(text("Rune Studio").font(type_::TITLE).color(t.text))
        .child(
            text("AI 快讯 · 视频流水线")
                .font(type_::LABEL)
                .color(t.text_secondary),
        )
        .child(
            TextInput::new(&s.query)
                .width(Some(276.0))
                .placeholder("搜索期数 / 成片 / 文档")
                .on_edit(|s: &mut State| &mut s.query)
                .build(k),
        )
        .child(nav)
        .child(
            list.scroll(ScrollSpec::default())
                .scroll_edge_fade(12.0)
                .grow(1.0)
                .min_h(0.0),
        )
        .child(
            text(s.status.as_str())
                .font(type_::LABEL)
                .color(t.text_secondary)
                .truncate(),
        )
}

fn list_row(title: &str, sub: &str, active: bool, t: &Theme, sub_color: rune::Color) -> El {
    row()
        .w_full()
        .min_h(46.0)
        .px(10.0)
        .py(6.0)
        .radius(6.0)
        .fill(if active { t.control_off } else { t.card })
        .hover(t.press)
        .cursor(rune::Cursor::Pointer)
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(text(title).font(type_::BODY).color(t.text).truncate())
                .child(text(sub).font(type_::LABEL).color(sub_color).truncate()),
        )
}

fn detail(s: &State, t: &Theme, k: &Kit, dark: bool) -> El {
    let content = match s.page {
        Page::Episodes => episode_detail(s, t, k, dark),
        Page::Videos => video_detail(s, t, k, dark),
        Page::Docs => docs_detail(s, t, k),
        Page::Agent => agent_detail(s, t, k, dark),
    };
    if s.startup_checks.iter().all(|c| c.status == "pass") {
        return content;
    }
    col()
        .grow(1.0)
        .h_full()
        .min_h(0.0)
        .fill(t.bg)
        .child(startup_banner(s, t, dark))
        .child(content)
}

fn startup_banner(s: &State, t: &Theme, dark: bool) -> El {
    let mut card = col()
        .w_full()
        .gap(6.0)
        .padding(12.0)
        .fill(t.card)
        .border(1.0, status_color("warn", dark, t))
        .child(
            text("首次启动检查 · 按提示完成一次配置")
                .font(type_::BODY)
                .color(t.text),
        );
    for issue in s
        .startup_checks
        .iter()
        .filter(|c| c.status != "pass")
        .take(4)
    {
        card = card.child(
            text(format!("{}：{}", issue.label, issue.message).as_str())
                .font(type_::LABEL)
                .color(status_color(issue.status.as_str(), dark, t))
                .wrap(),
        );
    }
    card
        .child(text("1. rune-studio.exe --configure <VID_ROOT> [--opencode-url <URL>]  2. rune-studio.exe --install-skills  3. rune-studio.exe --doctor").font(type_::LABEL).color(t.text_secondary).wrap())
        .child(text(format!("配置文件：{}（不保存密码）", crate::config::config_path().display()).as_str()).font(type_::LABEL).color(t.text_secondary).wrap())
}

fn episode_detail(s: &State, t: &Theme, k: &Kit, dark: bool) -> El {
    let Some(ep) = s.selected_episode() else {
        return empty(
            t,
            "还没有选中任何一期",
            "左侧列出 data/ 下的脚本；也可以点刷新",
        );
    };

    let mut items = col().w_full().gap(8.0);
    for item in &ep.items {
        items = items.child(item_row(item.headline.as_str(), item.tag.as_str(), t));
    }
    let log_state = if s.rendering {
        format!("渲染中 {}%", s.progress)
    } else if s.log_shown.is_empty() {
        "空闲".to_string()
    } else {
        "最近一次".to_string()
    };

    col()
        .grow(1.0)
        .h_full()
        .min_h(0.0)
        .padding(24.0)
        .gap(12.0)
        .fill(t.bg)
        .child(text(ep.title.as_str()).font(type_::TITLE).color(t.text))
        .child(
            text(format!("{} · {} 条", ep.label(), ep.items.len()).as_str())
                .font(type_::LABEL)
                .color(t.text_secondary),
        )
        .child(if let Some(m) = &ep.material {
            let key = m.doc_key.clone();
            row()
                .w_full()
                .h(26.0)
                .gap(8.0)
                .center_y()
                .child(
                    text(format!("关联素材：{}", m.name).as_str())
                        .font(type_::LABEL)
                        .color(t.text_secondary),
                )
                .child(
                    text(if m.title.is_empty() {
                        "未记录标题"
                    } else {
                        m.title.as_str()
                    })
                    .font(type_::LABEL)
                    .color(t.text)
                    .grow(1.0)
                    .min_w(0.0)
                    .truncate(),
                )
                .child(
                    Button::new("查看素材")
                        .on_press(move |s: &mut State| s.open_material_doc(key.clone()))
                        .build(k),
                )
                .child(if m.url.is_empty() {
                    el().h(0.0)
                } else {
                    let source_url = m.url.clone();
                    Button::new("打开原文")
                        .on_press(move |s: &mut State| s.open_url(source_url.as_str()))
                        .build(k)
                })
        } else {
            el().h(0.0)
        })
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(
                    Button::new("打开成片")
                        .on_press(|s: &mut State| s.open_video())
                        .build(k),
                )
                .child(
                    Button::new("打开脚本")
                        .on_press(|s: &mut State| s.open_script())
                        .build(k),
                )
                .child(render_button(s, t, k))
                .child(
                    Button::new(if s.new_open {
                        "取消新建"
                    } else {
                        "新建期"
                    })
                    .on_press(|s: &mut State| s.toggle_new())
                    .build(k),
                )
                .child(
                    Button::new("成片库")
                        .on_press(|s: &mut State| s.open_library())
                        .build(k),
                )
                .child(
                    Button::new("刷新")
                        .on_press(|s: &mut State| s.reload())
                        .build(k),
                ),
        )
        .child(if s.new_open {
            el().h(0.0)
        } else {
            preflight_panel(s, t, dark)
        })
        .child(el().w_full().h(1.0).fill(t.control_off))
        .child(if s.new_open {
            new_episode_form(s, t, k, dark)
        } else {
            el().h(0.0)
        })
        .child(
            row()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .gap(16.0)
                .child(
                    col()
                        .grow(1.0)
                        .h_full()
                        .min_h(0.0)
                        .gap(6.0)
                        .child(text("条目").font(type_::LABEL).color(t.text_secondary))
                        .child(items.scroll(ScrollSpec::default()).grow(1.0).min_h(0.0)),
                )
                .child(
                    col()
                        .w(340.0)
                        .h_full()
                        .min_h(0.0)
                        .gap(6.0)
                        .child(
                            row()
                                .w_full()
                                .center_y()
                                .child(
                                    text("渲染日志")
                                        .font(type_::LABEL)
                                        .color(t.text_secondary)
                                        .grow(1.0),
                                )
                                .child(text(log_state.as_str()).font(type_::LABEL).color(
                                    if s.rendering {
                                        t.text
                                    } else {
                                        t.text_secondary
                                    },
                                )),
                        )
                        .child(if s.rendering {
                            progress_bar(s, t)
                        } else {
                            el().h(0.0)
                        })
                        .child(
                            col()
                                .w_full()
                                .grow(1.0)
                                .min_h(0.0)
                                .padding(10.0)
                                .radius(8.0)
                                .fill(t.card)
                                .child(
                                    text(if s.log_shown.is_empty() {
                                        "还没有日志"
                                    } else {
                                        s.log_shown.as_str()
                                    })
                                    .font(type_::LABEL)
                                    .color(t.text_secondary)
                                    .wrap()
                                    .scroll(ScrollSpec::default())
                                    .grow(1.0)
                                    .min_h(0.0),
                                ),
                        ),
                ),
        )
}

fn render_button(s: &State, t: &Theme, k: &Kit) -> El {
    if s.rendering {
        row()
            .h(32.0)
            .px(14.0)
            .radius(8.0)
            .fill(t.control_off)
            .center_y()
            .center()
            .child(text("渲染中…").font(type_::LABEL).color(t.text_secondary))
    } else {
        let ready = s.render_ready();
        Button::new(if ready {
            "渲染并上传"
        } else {
            "准备未齐"
        })
        .disabled(!ready)
        .on_press(|s: &mut State| s.start_render())
        .build(k)
    }
}

fn status_color(status: &str, dark: bool, t: &Theme) -> rune::Color {
    match status {
        "pass" => published_color(dark),
        "warn" => rune::color::hex("#DF7B0C").unwrap_or(t.text_secondary),
        "fail" => rune::color::hex("#C0442F").unwrap_or(t.text_secondary),
        _ => t.text_secondary,
    }
}

fn preflight_panel(s: &State, t: &Theme, dark: bool) -> El {
    let ready = s.render_ready();
    let issue = s.preflight_first_issue();
    let (badge, badge_color) = if ready {
        ("完整，可渲染", published_color(dark))
    } else {
        ("准备未齐", status_color("fail", dark, t))
    };
    let mut checks_row = row().w_full().gap(14.0);
    if let Some(report) = &s.preflight {
        for c in &report.checks {
            let color = status_color(c.status.as_str(), dark, t);
            let mark = match c.status.as_str() {
                "pass" => "✓",
                "warn" => "!",
                "fail" => "×",
                _ => "·",
            };
            checks_row = checks_row.child(
                row()
                    .gap(4.0)
                    .child(text(mark).font(type_::LABEL).color(color))
                    .child(text(c.label.as_str()).font(type_::LABEL).color(color)),
            );
        }
    }
    col()
        .w_full()
        .padding(12.0)
        .gap(6.0)
        .radius(8.0)
        .fill(t.card)
        .border(1.0, t.control_off)
        .child(
            row()
                .w_full()
                .center_y()
                .child(
                    text("渲染前准备")
                        .font(type_::LABEL)
                        .color(t.text_secondary)
                        .grow(1.0),
                )
                .child(text(badge).font(type_::LABEL).color(badge_color)),
        )
        .child(checks_row)
        .child(if let Some(issue) = issue {
            text(issue)
                .font(type_::LABEL)
                .color(status_color("fail", dark, t))
                .wrap()
        } else if ready {
            text("全部检查通过，可以开始渲染")
                .font(type_::LABEL)
                .color(t.text_secondary)
        } else {
            text("暂无检查结果")
                .font(type_::LABEL)
                .color(t.text_secondary)
        })
}

fn progress_bar(s: &State, t: &Theme) -> El {
    let pct = s.progress.clamp(2, 100) as f32;
    row()
        .w_full()
        .h(6.0)
        .radius(3.0)
        .fill(t.control_off)
        .child(
            col()
                .grow(pct)
                .h(6.0)
                .radius(3.0)
                .fill(tok::accent(0, false)),
        )
        .child(col().grow(100.0 - pct).h(6.0))
}

fn new_episode_form(s: &State, t: &Theme, k: &Kit, dark: bool) -> El {
    let accent = tok::accent(0, dark);
    let accent_soft =
        rune::color::hex(if dark { "#1B3048" } else { "#E8F1FD" }).unwrap_or(t.control_off);
    let mut options = col().w_full().gap(3.0);
    if s.new_docs.is_empty() {
        let hint = if s.new_docs_error.is_empty() {
            "还没有可关联的文章素材，请先到「文档」导入链接或上传文档"
        } else {
            s.new_docs_error.as_str()
        };
        options = options.child(text(hint).font(type_::LABEL).color(t.text_secondary).wrap());
    } else {
        for (i, doc) in s.new_docs.iter().enumerate() {
            let active = s.new_material == Some(i);
            let sub = format!(
                "{} · {}",
                doc.updated_at.get(0..16).unwrap_or(doc.updated_at.as_str()),
                fmt_size(doc.size)
            );
            options = options.child(
                row()
                    .w_full()
                    .h(30.0)
                    .px(10.0)
                    .gap(8.0)
                    .center_y()
                    .radius(6.0)
                    .fill(if active { accent_soft } else { t.bg })
                    .hover(t.press)
                    .cursor(rune::Cursor::Pointer)
                    .on_press(move |s: &mut State| s.select_new_material(i))
                    .child(
                        text(doc.name.as_str())
                            .font(type_::LABEL)
                            .color(if active { accent } else { t.text })
                            .grow(1.0)
                            .min_w(0.0)
                            .truncate(),
                    )
                    .child(
                        text(sub.as_str())
                            .font(type_::LABEL)
                            .color(t.text_secondary),
                    ),
            );
        }
    }

    col()
        .w_full()
        .padding(12.0)
        .gap(8.0)
        .radius(8.0)
        .fill(t.card)
        .child(
            row()
                .w_full()
                .center_y()
                .child(
                    text("新建一期 · 从素材开始")
                        .font(type_::BODY)
                        .color(t.text)
                        .grow(1.0),
                )
                .child(
                    text("标题与条目由文章自动生成，不手填标题")
                        .font(type_::LABEL)
                        .color(t.text_secondary),
                ),
        )
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(
                    TextInput::new(&s.new_date)
                        .width(Some(120.0))
                        .placeholder("YYYY-MM-DD")
                        .on_edit(|s: &mut State| &mut s.new_date)
                        .build(k),
                )
                .child(
                    TextInput::new(&s.new_slug)
                        .width(Some(160.0))
                        .placeholder("slug（ASCII，默认取素材名）")
                        .on_edit(|s: &mut State| &mut s.new_slug)
                        .build(k),
                )
                .child(
                    Button::new("创建")
                        .on_press(|s: &mut State| s.create_episode())
                        .build(k),
                )
                .child(
                    Button::new("用 Agent 完成创作")
                        .on_press(|s: &mut State| {
                            let doc = s.new_material.and_then(|i| s.new_docs.get(i).cloned());
                            if let Some(doc) = doc {
                                s.new_open = false;
                                s.start_agent_for_doc(doc);
                            } else {
                                s.status = "请先选择素材".to_string();
                            }
                        })
                        .build(k),
                )
                .child(
                    Button::new("刷新素材")
                        .on_press(|s: &mut State| s.reload_new_materials())
                        .build(k),
                ),
        )
        .child(
            col()
                .w_full()
                .gap(4.0)
                .child(
                    text("关联素材（必选 · 选择一篇文章开始创作）")
                        .font(type_::LABEL)
                        .color(t.text_secondary),
                )
                .child(
                    if let Some(doc) = s.new_material.and_then(|i| s.new_docs.get(i)) {
                        col()
                            .w_full()
                            .gap(2.0)
                            .child(
                                text(format!("已选 {}：{}", doc.name, s.new_material_title).as_str())
                                    .font(type_::LABEL)
                                    .color(accent)
                                    .truncate(),
                            )
                            .child(
                                text(s.new_material_note.as_str())
                                    .font(type_::LABEL)
                                    .color(t.text_secondary)
                                    .truncate(),
                            )
                    } else {
                        text("尚未选择素材：点选下方任一篇文章")
                            .font(type_::LABEL)
                            .color(t.text_secondary)
                    },
                ),
        )
        .child(
            col()
                .w_full()
                .h(104.0)
                .padding(4.0)
                .radius(6.0)
                .fill(t.bg)
                .child(options.scroll(ScrollSpec::default()).grow(1.0).min_h(0.0)),
        )
        .child(
            text("创建后会写入 data/ai-news-<日期>[-slug].json：标题、导语与最多 6 个章节条目从文章生成，并记录 material 关联；可在「打开脚本」继续编辑。")
                .font(type_::LABEL)
                .color(t.text_secondary)
                .wrap(),
        )
}

fn video_detail(s: &State, t: &Theme, k: &Kit, dark: bool) -> El {
    let Some(v) = s.selected_video_item() else {
        return empty(t, "成片库是空的", "点刷新重新拉取 manifest.json");
    };
    let playing = s.player.as_ref().is_some_and(|p| p.is_playing());
    let published = s.selected_video_published();
    let preview = if let Some(player) = &s.player {
        el().w(316.0).h(562.0).video(player, SurfaceFit::Fit)
    } else {
        col()
            .w(316.0)
            .h(562.0)
            .center()
            .gap(8.0)
            .radius(12.0)
            .fill(t.card)
            .border(1.0, t.control_off)
            .child(text("未开始播放").font(type_::BODY).color(t.text))
            .child(
                text("点「内嵌播放」在窗口里直接预览 9:16 成片")
                    .font(type_::LABEL)
                    .color(t.text_secondary)
                    .wrap(),
            )
    };
    let updated = v
        .updated_at
        .get(0..19)
        .unwrap_or(v.updated_at.as_str())
        .to_string();
    col()
        .grow(1.0)
        .h_full()
        .min_h(0.0)
        .padding(24.0)
        .gap(12.0)
        .fill(t.bg)
        .child(text(v.name.as_str()).font(type_::TITLE).color(t.text))
        .child(
            text(format!("{} · {} · 更新于 {}", v.date, fmt_size(v.bytes), updated).as_str())
                .font(type_::LABEL)
                .color(t.text_secondary),
        )
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(
                    Button::new(if playing { "暂停" } else { "内嵌播放" })
                        .on_press(|s: &mut State| s.play_embedded())
                        .build(k),
                )
                .child(
                    Button::new("打开成片库")
                        .on_press(|s: &mut State| s.open_library())
                        .build(k),
                )
                .child(
                    Button::new(if published {
                        "取消发布标记"
                    } else {
                        "标记为已发布"
                    })
                    .on_press(|s: &mut State| s.toggle_selected_video_published())
                    .build(k),
                )
                .child(
                    Button::new("生成发布稿")
                        .on_press(|s: &mut State| s.generate_publish_draft())
                        .build(k),
                )
                .child(
                    Button::new("刷新")
                        .on_press(|s: &mut State| s.reload())
                        .build(k),
                ),
        )
        .child(el().w_full().h(1.0).fill(t.control_off))
        .child(
            row()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .gap(20.0)
                .child(col().h_full().center().child(preview))
                .child(
                    col()
                        .grow(1.0)
                        .h_full()
                        .min_h(0.0)
                        .gap(12.0)
                        .scroll(ScrollSpec::default())
                        .child(info_card(
                            "当前成片",
                            t,
                            vec![
                                ("名称".to_string(), v.name.clone()),
                                ("日期".to_string(), v.date.clone()),
                                ("大小".to_string(), fmt_size(v.bytes)),
                                ("更新时间".to_string(), updated.clone()),
                                (
                                    "播放".to_string(),
                                    if playing { "播放中" } else { "就绪" }.to_string(),
                                ),
                                (
                                    "发布".to_string(),
                                    if published { "已发布" } else { "未发布" }.to_string(),
                                ),
                            ],
                        ))
                        .child(info_card(
                            "源地址",
                            t,
                            vec![("路径".to_string(), v.href.clone())],
                        ))
                        .child(info_card(
                            "验收要点",
                            t,
                            vec![
                                ("标题".to_string(), "封面最多两行，实体写全名".to_string()),
                                (
                                    "口播".to_string(),
                                    "第一句是钩子，说清「所以呢」".to_string(),
                                ),
                                ("画面".to_string(), "不带其他平台界面或 logo".to_string()),
                            ],
                        ))
                        .child(publish_card(s, t, k, dark)),
                ),
        )
}

fn publish_card(s: &State, t: &Theme, k: &Kit, dark: bool) -> El {
    let mut body = col()
        .w_full()
        .gap(8.0)
        .padding(14.0)
        .radius(10.0)
        .fill(t.card)
        .border(1.0, t.control_off)
        .child(
            row()
                .w_full()
                .center_y()
                .child(
                    text("发布稿与红线检查")
                        .font(type_::LABEL)
                        .color(t.text_secondary)
                        .grow(1.0),
                )
                .child(
                    text(if let Some(draft) = &s.publish_draft {
                        if draft.ready {
                            "通过"
                        } else {
                            "未通过"
                        }
                    } else {
                        "未生成"
                    })
                    .font(type_::LABEL)
                    .color(if let Some(draft) = &s.publish_draft {
                        if draft.ready {
                            published_color(dark)
                        } else {
                            status_color("fail", dark, t)
                        }
                    } else {
                        t.text_secondary
                    }),
                ),
        );
    if let Some(draft) = &s.publish_draft {
        for check in &draft.checks {
            let color = status_color(check.status.as_str(), dark, t);
            let mark = match check.status.as_str() {
                "pass" => "✓",
                "warn" => "!",
                "fail" => "×",
                _ => "·",
            };
            body = body.child(
                row()
                    .w_full()
                    .gap(6.0)
                    .child(text(mark).font(type_::LABEL).color(color).w(14.0))
                    .child(
                        text(check.label.as_str())
                            .font(type_::LABEL)
                            .color(color)
                            .w(92.0),
                    )
                    .child(
                        text(check.message.as_str())
                            .font(type_::LABEL)
                            .color(t.text_secondary)
                            .wrap(),
                    ),
            );
        }
        body = body
            .child(
                text(draft.title.as_str())
                    .font(type_::BODY)
                    .color(t.text)
                    .wrap(),
            )
            .child(
                text(
                    if draft.content.chars().count() > 360 {
                        format!("{}…", draft.content.chars().take(360).collect::<String>())
                    } else {
                        draft.content.clone()
                    }
                    .as_str(),
                )
                .font(type_::LABEL)
                .color(t.text_secondary)
                .wrap(),
            )
            .child(
                text(format!("话题：{}", draft.tags.join(" · ")).as_str())
                    .font(type_::LABEL)
                    .color(t.text_secondary)
                    .wrap(),
            )
            .child(
                text(format!("视频：{}", draft.video_key).as_str())
                    .font(type_::LABEL)
                    .color(t.text_secondary)
                    .wrap(),
            )
            .child(
                text(
                    format!(
                        "来源：{}",
                        if draft.source.is_empty() {
                            "未记录"
                        } else {
                            draft.source.as_str()
                        }
                    )
                    .as_str(),
                )
                .font(type_::LABEL)
                .color(t.text_secondary)
                .wrap(),
            )
            .child(
                text(format!("文件：{}", draft.path.display()).as_str())
                    .font(type_::LABEL)
                    .color(t.text_secondary)
                    .wrap(),
            );
        if draft.ready {
            body = body.child(
                Button::new(if s.publish_copied {
                    "已复制 ✓"
                } else {
                    "复制发布稿"
                })
                .on_press(|s: &mut State| s.copy_publish_draft())
                .build(k),
            );
        }
    } else {
        body = body.child(
            text("生成标题、正文与标签，自动检查福利措辞、引导动作、其他平台界面、视频 key 与标签数量；通过后仍需人工发布。")
                .font(type_::LABEL)
                .color(t.text_secondary)
                .wrap(),
        );
    }
    body
}

fn info_card(title: &str, t: &Theme, pairs: Vec<(String, String)>) -> El {
    let mut body = col()
        .w_full()
        .gap(8.0)
        .padding(14.0)
        .radius(10.0)
        .fill(t.card)
        .border(1.0, t.control_off)
        .child(text(title).font(type_::LABEL).color(t.text_secondary));
    for (label, value) in pairs {
        body = body.child(
            row()
                .w_full()
                .gap(10.0)
                .child(
                    text(label.as_str())
                        .font(type_::LABEL)
                        .color(t.text_secondary)
                        .w(64.0),
                )
                .child(
                    text(value.as_str())
                        .font(type_::LABEL)
                        .color(t.text)
                        .grow(1.0)
                        .min_w(0.0)
                        .wrap(),
                ),
        );
    }
    body
}

fn agent_stage_text(stage: &crate::agent::AgentStage) -> &'static str {
    match stage {
        crate::agent::AgentStage::Facts => "进行中 · 事实清单",
        crate::agent::AgentStage::ReviewFacts => "待审核① · 脚本标题",
        crate::agent::AgentStage::AssetsQa => "进行中 · 素材与 QA",
        crate::agent::AgentStage::ReviewQa => "待审核② · 版式验收",
        crate::agent::AgentStage::Ready => "ready=true · 可渲染",
        crate::agent::AgentStage::Failed => "预检失败 · 待补齐",
        crate::agent::AgentStage::Stopped => "已停止",
    }
}

fn agent_stage_color(stage: &crate::agent::AgentStage, dark: bool, t: &Theme) -> rune::Color {
    match stage {
        crate::agent::AgentStage::Ready => published_color(dark),
        crate::agent::AgentStage::Failed => status_color("fail", dark, t),
        crate::agent::AgentStage::ReviewFacts | crate::agent::AgentStage::ReviewQa => {
            status_color("warn", dark, t)
        }
        _ => t.text_secondary,
    }
}

fn step_state(task: &crate::agent::AgentTask, index: u8) -> &'static str {
    use crate::agent::AgentStage;
    match task.stage {
        AgentStage::Facts => {
            if index == 0 {
                "running"
            } else {
                "queued"
            }
        }
        AgentStage::ReviewFacts => {
            if index == 0 {
                "done"
            } else if index == 1 {
                "review"
            } else {
                "queued"
            }
        }
        AgentStage::AssetsQa => {
            if index < 2 {
                "done"
            } else if index == 2 {
                "running"
            } else {
                "queued"
            }
        }
        AgentStage::ReviewQa => {
            if index < 3 {
                "done"
            } else if index == 3 {
                "review"
            } else {
                "queued"
            }
        }
        AgentStage::Ready => "done",
        AgentStage::Failed => {
            if index == task.failed_step {
                "fail"
            } else if index < task.failed_step {
                "done"
            } else {
                "queued"
            }
        }
        AgentStage::Stopped => "queued",
    }
}

fn step_color(status: &str, dark: bool, t: &Theme) -> rune::Color {
    match status {
        "done" => published_color(dark),
        "running" => tok::accent(0, dark),
        "review" => status_color("warn", dark, t),
        "fail" => status_color("fail", dark, t),
        _ => t.text_secondary,
    }
}

fn agent_steps(task: &crate::agent::AgentTask, t: &Theme, dark: bool) -> El {
    let labels = [
        "01 · 读原文与事实清单",
        "02 · 脚本与标题",
        "03 · 素材与 credits",
        "04 · 抽帧与版式 QA",
        "05 · 预检与渲染",
    ];
    let subs = [
        "事实与数字出处，形成 facts.md",
        "完整脚本 + 候选 + SELECTED",
        "背景、插图、sha256 与许可",
        "抽封面/条目/结尾，写 QA 记录",
        "ready=true 后才允许渲染",
    ];
    let mut list = col().w(390.0).gap(8.0);
    for (i, (label, sub)) in labels.iter().zip(subs.iter()).enumerate() {
        let index = i as u8;
        let status = step_state(task, index);
        let color = step_color(status, dark, t);
        let mark = match status {
            "done" => "✓",
            "running" => "●",
            "review" => "!",
            "fail" => "×",
            _ => "○",
        };
        list = list.child(
            row()
                .w_full()
                .h(56.0)
                .px(10.0)
                .gap(10.0)
                .radius(8.0)
                .fill(if status == "review" {
                    status_soft("warn", dark, t)
                } else if status == "running" {
                    status_soft("accent", dark, t)
                } else if status == "fail" {
                    status_soft("fail", dark, t)
                } else {
                    t.card
                })
                .border(1.0, t.control_off)
                .center_y()
                .child(text(mark).font(type_::BODY).color(color).w(18.0))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(3.0)
                        .child(text(*label).font(type_::LABEL).color(color))
                        .child(
                            text(*sub)
                                .font(type_::LABEL)
                                .color(t.text_secondary)
                                .truncate(),
                        ),
                ),
        );
    }
    list
}

fn status_soft(status: &str, dark: bool, t: &Theme) -> rune::Color {
    match status {
        "warn" => {
            rune::color::hex(if dark { "#3D2B14" } else { "#FDF1E3" }).unwrap_or(t.control_off)
        }
        "fail" => {
            rune::color::hex(if dark { "#3D1D1B" } else { "#FCE9E7" }).unwrap_or(t.control_off)
        }
        "accent" => {
            rune::color::hex(if dark { "#1B3048" } else { "#E8F1FD" }).unwrap_or(t.control_off)
        }
        _ => t.control_off,
    }
}

fn agent_preview(s: &State, t: &Theme, k: &Kit, dark: bool) -> El {
    let Some(task) = s.selected_agent_task() else {
        return el().h(0.0);
    };
    let mut card = col()
        .grow(1.0)
        .h_full()
        .min_h(0.0)
        .padding(16.0)
        .gap(12.0)
        .radius(12.0)
        .fill(t.card)
        .border(1.0, t.control_off)
        .child(
            row()
                .w_full()
                .center_y()
                .child(
                    text("产物预览 · 脚本")
                        .font(type_::LABEL)
                        .color(t.text_secondary)
                        .grow(1.0),
                )
                .child(
                    text(agent_stage_text(&task.stage))
                        .font(type_::LABEL)
                        .color(agent_stage_color(&task.stage, dark, t)),
                ),
        );
    if task.script.is_empty() {
        card = card.child(
            text("等待 Agent 写入脚本…")
                .font(type_::BODY)
                .color(t.text_secondary),
        );
    } else if let Ok(text_body) = std::fs::read_to_string(&task.script) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text_body) {
            let title = v
                .get("intro")
                .and_then(|i| i.get("title"))
                .and_then(|x| x.as_str())
                .unwrap_or("未命名");
            let subtitle = v
                .get("intro")
                .and_then(|i| i.get("subtitle"))
                .and_then(|x| x.as_str())
                .unwrap_or("");
            let editable = matches!(
                task.stage,
                crate::agent::AgentStage::ReviewQa
                    | crate::agent::AgentStage::Ready
                    | crate::agent::AgentStage::Failed
            );
            if editable {
                card = card
                    .child(
                        text("在线修改标题 / 副标题，保存后重新预检")
                            .font(type_::LABEL)
                            .color(t.text_secondary),
                    )
                    .child(
                        TextInput::new(&s.edit_title)
                            .width(Some(390.0))
                            .on_edit(|s: &mut State| &mut s.edit_title)
                            .build(k),
                    )
                    .child(
                        TextInput::new(&s.edit_subtitle)
                            .width(Some(390.0))
                            .on_edit(|s: &mut State| &mut s.edit_subtitle)
                            .build(k),
                    )
                    .child(
                        Button::new("保存并重跑预检")
                            .on_press(|s: &mut State| s.save_agent_intro())
                            .build(k),
                    );
            } else {
                card = card
                    .child(text(title).font(type_::TITLE).color(t.text).wrap())
                    .child(
                        text(subtitle)
                            .font(type_::LABEL)
                            .color(t.text_secondary)
                            .wrap(),
                    );
            }
            if let Some(items) = v.get("items").and_then(|i| i.as_array()) {
                for (i, item) in items.iter().take(4).enumerate() {
                    let headline = item.get("headline").and_then(|x| x.as_str()).unwrap_or("");
                    let summary = item.get("summary").and_then(|x| x.as_str()).unwrap_or("");
                    card = card.child(
                        col()
                            .w_full()
                            .padding(10.0)
                            .gap(4.0)
                            .radius(8.0)
                            .fill(t.bg)
                            .child(
                                text(format!("0{}  {}", i + 1, headline).as_str())
                                    .font(type_::LABEL)
                                    .color(t.text)
                                    .truncate(),
                            )
                            .child(
                                text(summary)
                                    .font(type_::LABEL)
                                    .color(t.text_secondary)
                                    .wrap(),
                            ),
                    );
                }
            }
        }
    }
    if !task.error.is_empty() {
        card = card.child(
            col()
                .w_full()
                .padding(10.0)
                .radius(8.0)
                .fill(status_soft("fail", dark, t))
                .child(
                    text("失败原因")
                        .font(type_::LABEL)
                        .color(status_color("fail", dark, t)),
                )
                .child(
                    text(task.error.as_str())
                        .font(type_::LABEL)
                        .color(t.text_secondary)
                        .wrap(),
                ),
        );
    } else if let Some(last) = task.log.last() {
        card = card.child(
            text(last.as_str())
                .font(type_::LABEL)
                .color(t.text_secondary)
                .wrap(),
        );
    }
    card
}

fn agent_actions(s: &State, t: &Theme, k: &Kit, dark: bool) -> El {
    let Some(task) = s.selected_agent_task() else {
        return el().h(0.0);
    };
    let mut actions = row().w_full().gap(8.0).center_y();
    let stop = Button::new("停止")
        .on_press(|s: &mut State| s.stop_agent())
        .build(k);
    actions = actions.child(stop);
    match task.stage {
        crate::agent::AgentStage::Facts | crate::agent::AgentStage::AssetsQa => {
            actions = actions.child(Button::new("等待本步完成").disabled(true).build(k));
        }
        crate::agent::AgentStage::ReviewFacts => {
            actions = actions.child(
                Button::new("采用并继续")
                    .on_press(|s: &mut State| s.continue_agent())
                    .build(k),
            );
        }
        crate::agent::AgentStage::ReviewQa => {
            actions = actions.child(
                Button::new("验收通过并继续")
                    .on_press(|s: &mut State| s.continue_agent())
                    .build(k),
            );
        }
        crate::agent::AgentStage::Failed => {
            actions = actions.child(
                Button::new("重新预检")
                    .on_press(|s: &mut State| s.recheck_agent())
                    .build(k),
            );
            actions = actions.child(
                Button::new("让 Agent 补齐")
                    .on_press(|s: &mut State| s.continue_agent())
                    .build(k),
            );
        }
        crate::agent::AgentStage::Ready => {
            actions = actions.child(
                Button::new("重新预检")
                    .on_press(|s: &mut State| s.recheck_agent())
                    .build(k),
            );
            actions = actions.child(
                Button::new("去渲染")
                    .on_press(|s: &mut State| s.continue_agent())
                    .build(k),
            );
        }
        crate::agent::AgentStage::Stopped => {
            actions = actions.child(
                Button::new("重新创作")
                    .on_press(|s: &mut State| {
                        let doc = crate::state::DocItem {
                            key: s
                                .selected_agent_task()
                                .map(|task| task.material_key.clone())
                                .unwrap_or_default(),
                            name: s
                                .selected_agent_task()
                                .map(|task| task.material_name.clone())
                                .unwrap_or_default(),
                            size: 0,
                            updated_at: String::new(),
                        };
                        s.start_agent_for_doc(doc);
                    })
                    .build(k),
            );
        }
    }
    if !task.script.is_empty() {
        let script = task.script.clone();
        actions = actions.child(
            Button::new("查看脚本")
                .on_press(move |s: &mut State| s.open_agent_script(script.clone()))
                .build(k),
        );
    }
    let _ = dark;
    let _ = t;
    actions
}

fn agent_detail(s: &State, t: &Theme, k: &Kit, dark: bool) -> El {
    let Some(task) = s.selected_agent_task() else {
        return empty(
            t,
            "还没有 Agent 创作任务",
            "在文档页选一篇文章，点「Agent 创作」开始",
        );
    };
    col()
        .grow(1.0)
        .h_full()
        .min_h(0.0)
        .padding(24.0)
        .gap(12.0)
        .fill(t.bg)
        .child(
            row()
                .w_full()
                .center_y()
                .child(
                    text(task.title.as_str())
                        .font(type_::TITLE)
                        .color(t.text)
                        .grow(1.0)
                        .min_w(0.0)
                        .truncate(),
                )
                .child(
                    text(agent_stage_text(&task.stage))
                        .font(type_::LABEL)
                        .color(agent_stage_color(&task.stage, dark, t)),
                ),
        )
        .child(
            text("OpenCode · 只允许写 data/ · public/ · out/")
                .font(type_::LABEL)
                .color(t.text_secondary),
        )
        .child(el().w_full().h(1.0).fill(t.control_off))
        .child(
            row()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .gap(16.0)
                .child(agent_steps(task, t, dark))
                .child(agent_preview(s, t, k, dark)),
        )
        .child(agent_actions(s, t, k, dark))
}

fn docs_detail(s: &State, t: &Theme, k: &Kit) -> El {
    let Some(d) = s.selected_doc_item() else {
        return empty(
            t,
            "还没有文档",
            "粘贴文章链接或上传文档，导入后会显示在这里",
        );
    };
    let importing = s.task == Some(crate::state::Task::Ingest);
    let (img_total, img_loaded, img_failed) = s
        .doc_images
        .lock()
        .map(|st| {
            let decode_errs = st
                .map
                .values()
                .filter(|img| img.is_ready() && img.error().is_some())
                .count();
            (st.total, st.loaded, st.failed + decode_errs)
        })
        .unwrap_or((0, 0, 0));
    let img_info = if img_total == 0 {
        None
    } else if img_failed > 0 {
        Some(format!(
            "文档图片 {}/{} · {} 张加载失败，以替代文字显示",
            img_loaded, img_total, img_failed
        ))
    } else if img_loaded < img_total {
        Some(format!("文档图片 {}/{} · 加载中…", img_loaded, img_total))
    } else {
        Some(format!("文档图片 {}/{} 已加载", img_loaded, img_total))
    };
    let doc_images = Arc::clone(&s.doc_images);
    col()
        .grow(1.0)
        .h_full()
        .min_h(0.0)
        .padding(24.0)
        .gap(12.0)
        .fill(t.bg)
        .child(
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(
                    text(d.name.as_str())
                        .font(type_::BODY)
                        .color(t.text)
                        .grow(1.0)
                        .min_w(0.0)
                        .truncate(),
                )
                .child(
                    Button::new("Agent 创作")
                        .on_press(|s: &mut State| s.start_agent_from_selected_doc())
                        .build(k),
                )
                .child(
                    Button::new("开始创作")
                        .on_press(|s: &mut State| s.start_from_selected_doc())
                        .build(k),
                )
                .child(
                    Button::new("新窗口打开")
                        .on_press(|s: &mut State| s.open_selected_doc_raw())
                        .build(k),
                )
                .child(
                    Button::new("刷新")
                        .on_press(|s: &mut State| s.reload())
                        .build(k),
                ),
        )
        .child(
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(
                    TextInput::new(&s.import_url)
                        .width(Some(560.0))
                        .placeholder("粘贴公众号 / 网页文章链接，按回车或点导入")
                        .on_edit(|s: &mut State| &mut s.import_url)
                        .build(k),
                )
                .child(
                    Button::new(if importing {
                        "导入中…"
                    } else {
                        "导入链接"
                    })
                    .on_press(|s: &mut State| s.start_ingest())
                    .build(k),
                )
                .child(
                    Button::new(if s.uploading {
                        "上传中…"
                    } else {
                        "上传文档"
                    })
                    .disabled(s.uploading)
                    .on_press_tx(|s: &mut State, tx: &mut rune::Tx| s.upload_docs_dialog(tx))
                    .build(k),
                ),
        )
        .child(el().w_full().h(1.0).fill(t.control_off))
        .child(if let Some(info) = img_info.as_deref() {
            row()
                .w_full()
                .child(text(info).font(type_::LABEL).color(t.text_secondary))
        } else {
            el().h(0.0)
        })
        .child(
            col().w_full().grow(1.0).min_h(0.0).child(
                Markdown::new(s.doc_text.as_str())
                    .selectable(true)
                    .wrap_anywhere(true)
                    .missing_image(MissingImage::AltText)
                    .images(move |src| {
                        doc_images
                            .lock()
                            .ok()
                            .and_then(|st| st.map.get(src).cloned())
                    })
                    .build(k)
                    .scroll(ScrollSpec::default())
                    .grow(1.0)
                    .min_h(0.0),
            ),
        )
}

fn item_row(headline: &str, tag: &str, t: &Theme) -> El {
    row()
        .w_full()
        .min_h(52.0)
        .padding(12.0)
        .gap(12.0)
        .center_y()
        .radius(8.0)
        .fill(t.card)
        .child(
            text(if tag.is_empty() { "—" } else { tag })
                .font(type_::LABEL)
                .color(t.text_secondary),
        )
        .child(
            text(headline)
                .font(type_::BODY)
                .color(t.text)
                .grow(1.0)
                .min_w(0.0)
                .truncate(),
        )
}

fn empty(t: &Theme, title: &str, hint: &str) -> El {
    col()
        .grow(1.0)
        .h_full()
        .center()
        .gap(8.0)
        .fill(t.bg)
        .child(text(title).font(type_::BODY).color(t.text))
        .child(text(hint).font(type_::LABEL).color(t.text_secondary))
}

fn published_color(dark: bool) -> rune::Color {
    rune::color::hex(if dark { "#4CC38A" } else { "#1A8F55" }).unwrap_or_default()
}

fn fmt_size(n: u64) -> String {
    if n >= 1024 * 1024 {
        format!("{:.1} MB", n as f64 / 1024.0 / 1024.0)
    } else if n >= 1024 {
        format!("{} KB", n / 1024)
    } else {
        format!("{} B", n)
    }
}
