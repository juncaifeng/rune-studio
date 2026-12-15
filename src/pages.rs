//! 三栏：侧栏导航 + 列表 + 详情。覆盖 期数 / 成片库 / 文档 三个页面。

use rune::tok::{self, type_, Theme};
use rune::{col, el, row, text, Cx, El, ScrollSpec};
use rune_kit::{root, Button, Kit, Markdown};

use crate::state::{Page, State};

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let dark = cx.system_dark();
    let t = tok::theme(dark);
    let k = Kit::neutral(dark);

    let body = row()
        .w_full()
        .h_full()
        .fill(t.bg)
        .child(sidebar(s, &t, &k))
        .child(el().w(1.0).h_full().fill(t.control_off))
        .child(col().grow(1.0).h_full().min_h(0.0).child(detail(s, &t, &k)));

    root(body, Vec::new())
}

fn sidebar(s: &State, t: &Theme, k: &Kit) -> El {
    let mut nav = row().w_full().gap(6.0);
    for (label, page) in [
        ("期数", Page::Episodes),
        ("成片库", Page::Videos),
        ("文档", Page::Docs),
    ] {
        let active = s.page == page;
        nav = nav.child(
            col()
                .grow(1.0)
                .h(32.0)
                .center()
                .radius(6.0)
                .fill(if active { t.control_off } else { t.card })
                .hover(t.press)
                .cursor(rune::Cursor::Pointer)
                .on_press(move |s: &mut State| s.set_page(page))
                .child(text(label).font(type_::LABEL).color(if active {
                    t.text
                } else {
                    t.text_secondary
                })),
        );
    }

    let mut list = col().w_full().gap(4.0);
    match s.page {
        Page::Episodes => {
            for (i, ep) in s.episodes.iter().enumerate() {
                let active = s.selected == Some(i);
                list = list.child(
                    list_row(ep.label().as_str(), ep.status(), active, t)
                        .on_press(move |s: &mut State| s.select(i)),
                );
            }
        }
        Page::Videos => {
            for (i, v) in s.videos.iter().enumerate() {
                let active = s.selected_video == Some(i);
                let sub = format!("{} · {}", v.date, fmt_size(v.bytes));
                list = list.child(
                    list_row(v.name.as_str(), sub.as_str(), active, t)
                        .on_press(move |s: &mut State| s.select_video(i)),
                );
            }
        }
        Page::Docs => {
            for (i, d) in s.docs.iter().enumerate() {
                let active = s.selected_doc == Some(i);
                let sub = format!(
                    "{} · {}",
                    d.updated_at.get(0..16).unwrap_or(""),
                    fmt_size(d.size)
                );
                list = list.child(
                    list_row(d.name.as_str(), sub.as_str(), active, t)
                        .on_press(move |s: &mut State| s.select_doc(i)),
                );
            }
        }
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

fn list_row(title: &str, sub: &str, active: bool, t: &Theme) -> El {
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
                .child(
                    text(sub)
                        .font(type_::LABEL)
                        .color(t.text_secondary)
                        .truncate(),
                ),
        )
}

fn detail(s: &State, t: &Theme, k: &Kit) -> El {
    match s.page {
        Page::Episodes => episode_detail(s, t, k),
        Page::Videos => video_detail(s, t, k),
        Page::Docs => docs_detail(s, t, k),
    }
}

fn episode_detail(s: &State, t: &Theme, k: &Kit) -> El {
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
                .child(
                    Button::new(if s.rendering {
                        "渲染中…"
                    } else {
                        "渲染并上传"
                    })
                    .on_press(|s: &mut State| s.start_render())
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
        .child(el().w_full().h(1.0).fill(t.control_off))
        .child(
            col()
                .w_full()
                .gap(6.0)
                .child(text("条目").font(type_::LABEL).color(t.text_secondary))
                .child(items.scroll(ScrollSpec::default()).grow(1.0).min_h(0.0)),
        )
        .child(
            col()
                .w_full()
                .gap(4.0)
                .child(text("渲染日志").font(type_::LABEL).color(t.text_secondary))
                .child(
                    col()
                        .w_full()
                        .h(150.0)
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
        )
}

fn video_detail(s: &State, t: &Theme, k: &Kit) -> El {
    let Some(v) = s.selected_video_item() else {
        return empty(t, "成片库是空的", "点刷新重新拉取 manifest.json");
    };
    col()
        .grow(1.0)
        .h_full()
        .min_h(0.0)
        .padding(24.0)
        .gap(12.0)
        .fill(t.bg)
        .child(text(v.name.as_str()).font(type_::TITLE).color(t.text))
        .child(
            text(
                format!(
                    "{} · {} · {}",
                    v.date,
                    fmt_size(v.bytes),
                    v.updated_at.get(0..19).unwrap_or("")
                )
                .as_str(),
            )
            .font(type_::LABEL)
            .color(t.text_secondary),
        )
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(
                    Button::new("播放")
                        .on_press(|s: &mut State| s.play_selected_video())
                        .build(k),
                )
                .child(
                    Button::new("打开成片库")
                        .on_press(|s: &mut State| s.open_library())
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
            text(v.href.as_str())
                .font(type_::LABEL)
                .color(t.text_secondary)
                .wrap(),
        )
        .child(
            text("桌面端播放会交给系统默认播放器或浏览器；内嵌播放器后续版本再接。")
                .font(type_::LABEL)
                .color(t.text_secondary)
                .wrap(),
        )
}

fn docs_detail(s: &State, t: &Theme, k: &Kit) -> El {
    let Some(d) = s.selected_doc_item() else {
        return empty(
            t,
            "还没有文档",
            "上传文档请看成片库首页，或稍后接入桌面端上传",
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
                    Button::new("上传文档")
                        .on_press(|s: &mut State| s.upload_docs_dialog())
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
        .child(el().w_full().h(1.0).fill(t.control_off))
        .child(
            col().w_full().grow(1.0).min_h(0.0).child(
                Markdown::new(s.doc_text.as_str())
                    .selectable(true)
                    .wrap_anywhere(true)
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

fn fmt_size(n: u64) -> String {
    if n >= 1024 * 1024 {
        format!("{:.1} MB", n as f64 / 1024.0 / 1024.0)
    } else if n >= 1024 {
        format!("{} KB", n / 1024)
    } else {
        format!("{} B", n)
    }
}
