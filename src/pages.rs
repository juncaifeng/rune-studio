//! 三栏：侧栏期数、列表、详情。视觉规则沿用 rune-ui 参考实现。

use rune::tok::{self, type_, Theme};
use rune::{col, el, row, text, Cx, El, ScrollSpec};
use rune_kit::{root, Button, Kit};

use crate::state::State;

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

fn sidebar(s: &State, t: &Theme, _k: &Kit) -> El {
    let mut list = col().w_full().gap(4.0);
    for (i, ep) in s.episodes.iter().enumerate() {
        let active = s.selected == Some(i);
        list = list.child(
            row()
                .w_full()
                .h(46.0)
                .px(10.0)
                .gap(8.0)
                .center_y()
                .radius(6.0)
                .fill(if active { t.control_off } else { t.card })
                .hover(t.press)
                .cursor(rune::Cursor::Pointer)
                .on_press(move |s: &mut State| s.select(i))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(2.0)
                        .child(text(ep.label()).font(type_::BODY).color(t.text).truncate())
                        .child(text(ep.status()).font(type_::LABEL).color(t.text_secondary)),
                ),
        );
    }

    col()
        .w(280.0)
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

fn detail(s: &State, t: &Theme, k: &Kit) -> El {
    let Some(ep) = s.selected_episode() else {
        return empty(t);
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

fn empty(t: &Theme) -> El {
    col()
        .grow(1.0)
        .h_full()
        .center()
        .gap(8.0)
        .fill(t.bg)
        .child(text("还没有选中任何一期").font(type_::BODY).color(t.text))
        .child(
            text("左侧列出 data/ 下的脚本；也可以点刷新")
                .font(type_::LABEL)
                .color(t.text_secondary),
        )
}
