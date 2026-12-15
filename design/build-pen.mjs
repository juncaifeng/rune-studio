import fs from 'node:fs';

let seq = 0;
const id = () => 'n' + (++seq);
const vars = {
  bg: '#F0F1F4', panel: '#FFFFFF', card: '#FFFFFF', border: '#D9DCE2',
  ink: '#1A1C1F', ink2: '#3E4249', dim: '#606369', accent: '#2F7FE3',
  accentSoft: '#E8F1FD', warnSoft: '#FDF1E3', ok: '#1DA758', warn: '#DF7B0C', danger: '#D94788',
  night: '#0E1116', code: '#F4F6F9',
};
const V = (k) => '$' + k;
const resolveColor = (c) => (c.startsWith('#') ? c : c.startsWith('$') ? c : V(c));

const T = (name, content, {size = 13, weight = 'normal', color = 'ink', mono = false, w, lh, ls, x, y} = {}) => ({
  type: 'text', id: id(), name, content,
  ...(x !== undefined ? {x, y} : {}),
  fill: resolveColor(color), fontFamily: mono ? 'IBM Plex Mono' : 'Inter',
  fontSize: size, fontWeight: weight, letterSpacing: ls ?? 0,
  ...(lh ? {lineHeight: lh} : {}),
  ...(w ? {width: w, textGrowth: 'fixed-width'} : {}),
});

const F = (name, {x, y, w, h, fill = null, r = 0, layout = 'vertical', gap = 0, pad, align, justify, border, children = [], clip = true, strokeW} = {}) => ({
  type: 'frame', id: id(), name,
  ...(x !== undefined ? {x, y} : {}),
  ...(w !== undefined ? {width: w} : {}),
  ...(h !== undefined ? {height: h} : {}),
  ...(fill ? {fill: resolveColor(fill)} : {}),
  ...(r ? {cornerRadius: r} : {}),
  layout, gap,
  ...(pad !== undefined ? {padding: pad} : {}),
  ...(align ? {alignItems: align} : {}),
  ...(justify ? {justifyContent: justify} : {}),
  ...(border ? {stroke: V(border), strokeWidth: strokeW ?? 1} : {}),
  ...(clip ? {clip: true} : {}),
  children,
});

const row = (name, opts, children) => F(name, {...opts, layout: 'horizontal', children});
const col = (name, opts, children) => F(name, {...opts, layout: 'vertical', children});

const pill = (label, color, soft) => col('Pill ' + label, {w: undefined, h: 22, pad: [3, 9], r: 11, fill: soft, align: 'center', justify: 'center'}, [
  T('Label', label, {size: 11, weight: '600', color, mono: true}),
]);

const btn = (label, {primary = false, ghost = false, width} = {}) => row('Btn ' + label, {
  ...(width ? {w: width} : {}), h: 32, pad: [0, 14], r: 8,
  fill: primary ? V('accent') : V('card'),
  border: primary ? undefined : 'border', align: 'center', justify: 'center',
}, [T('Label', label, {size: 13, weight: '600', color: primary ? '#FFFFFF' : 'ink'})]);

const tabPill = (label, active) => col('Tab ' + label, {w: 74, h: 28, r: 8, fill: active ? V('card') : undefined, border: active ? 'border' : undefined, align: 'center', justify: 'center'}, [
  T('Label', label, {size: 13, weight: active ? '700' : 'normal', color: active ? 'ink' : 'dim'}),
]);

const brand = () => col('Brand', {w: 236, gap: 12, pad: [0, 2]}, [
  T('Product', 'Rune Studio', {size: 19, weight: '700', color: 'ink'}),
  T('Sub', 'AI 快讯 · 视频流水线', {size: 11, color: 'dim', mono: true}),
]);

const board = (name, x, children) => F(name, {x, y: 0, w: 1280, h: 800, fill: V('bg'), layout: 'none', children, clip: true});

const uxCard = (title, sub, steps, color) => col('UX ' + title, {w: 360, h: 300, pad: 22, gap: 10, r: 16, fill: V('card'), border: 'border'}, [
  row('Head', {gap: 8, align: 'center'}, [
    col('Dot', {w: 10, h: 10, r: 5, fill: V(color)}, []),
    T('Title', title, {size: 17, weight: '700'}),
  ]),
  T('Sub', sub, {size: 12, color: 'dim'}),
  ...steps.map((s, i) => row('Step' + i, {gap: 10, align: 'center'}, [
    T('Num', '0' + (i + 1), {size: 11, weight: '700', color, mono: true}),
    T('Text', s, {size: 13, color: 'ink2'}),
  ])),
]);

const board0 = board('00 信息架构与流程', 0, [
  T('Kicker', 'RUNE STUDIO / UX MAP', {size: 12, weight: '600', color: 'accent', mono: true, x: 48, y: 40}),
  T('H1', '一条主线：选题进 → 脚本 → 渲染 → 成片 → 发布', {size: 30, weight: '700', x: 48, y: 64}),
  T('Sub', '三个工作区覆盖全部动作；右栏永远是当前对象，主动作永远只有一个。', {size: 14, color: 'ink2', x: 48, y: 112}),
  ...[
    ['输入 · 文档', '固定链接或本机文件进库', ['粘贴文章链接 → 导入', '或选择本机 md / 图片', '自动落盘 docs/<日期>/', '站内预览确认内容'], 'accent'],
    ['生产 · 期数', '脚本、渲染、成片', ['新建期生成脚本骨架', '渲染并上传，日志可见', '完成自动刷新成片库', '成片库内嵌播放器验收'], 'warn'],
    ['分发 · 成片库', '所有成片按时间归档', ['manifest 读取，不扫全盘', '一键播放 / 打开原片', '复制标题与文案', '发布状态后续记录'], 'ok'],
  ].map((c, i) => ({...uxCard(c[0], c[1], c[2], c[3]), x: 48 + i * 400, y: 180})),
  col('Principle', {x: 48, y: 520, w: 1184, h: 200, pad: 26, gap: 14, r: 16, fill: V('night')}, [
    T('Label', '设计原则', {size: 11, weight: '600', color: 'accent', mono: true}),
    T('P1', '主操作永远只有一个：渲染并上传 / 内嵌播放 / 导入链接。', {size: 20, weight: '600', color: '#FFFFFF'}),
    T('P2', '状态可见：底部状态条 + 右栏日志，不用猜在不在跑。', {size: 14, color: '#B6BDC9'}),
    T('P3', '深色只留给视频画面与状态反差，其余保持中性浅灰，和 Rune 原生控件同一套色板。', {size: 14, color: '#B6BDC9'}),
  ]),
]);

const sidebar = (tabs, items, activeTab, activeItem, status) => col('Sidebar', {
  x: 0, y: 0, w: 272, h: 800, pad: [20, 16], gap: 14, fill: V('panel'), border: 'border', strokeW: {right: 1},
}, [
  brand(),
  col('Search', {w: 236, h: 34, pad: [0, 10], r: 8, fill: V('bg'), border: 'border', justify: 'center'}, [
    T('Placeholder', '搜索期数 / 成片 / 文档', {size: 12, color: 'dim'}),
  ]),
  row('Tabs', {gap: 4, pad: 3, r: 10, fill: V('bg'), w: 236, justify: 'space_between'}, tabs.map((t) => tabPill(t, t === activeTab))),
  col('List', {gap: 4, w: 'fill_container'}, items.map((it) => {
    const active = it.title === activeItem;
    return col('Item ' + it.title, {w: 'fill_container', h: 48, pad: [8, 10], r: 8, fill: active ? V('card') : undefined, border: active ? 'border' : undefined, gap: 1}, [
      T('Title', it.title, {size: 13, weight: active ? '700' : 'normal', color: active ? 'ink' : 'ink2', w: 232}),
      T('Meta', it.meta, {size: 11, color: it.ok ? 'ok' : 'dim', mono: true, w: 232}),
    ]);
  })),
  col('Spacer', {w: 'fill_container', h: 'fill_container'}, []),
  T('Status', status, {size: 10, color: 'dim', mono: true, w: 232}),
]);

const epItems = [
  {title: '2026-12-15 · deepseek', meta: '已出片'},
  {title: '2026-12-15 · llmtool', meta: '已出片'},
  {title: '2026-12-14 · m4-cost', meta: '已出片'},
  {title: '2026-12-14 · split-v4', meta: '仅脚本'},
  {title: '2026-12-14 · split', meta: '已出片'},
  {title: '2026-12-11 · subq', meta: '已出片'},
  {title: '2026-12-11 · qwensvg', meta: '已出片'},
  {title: '2026-12-11 · mim', meta: '已出片'},
];

const shell = (tabs, items, activeTab, activeItem, status, main) => row('Shell', {x: 0, y: 0, w: 1280, h: 800, layout: 'horizontal'}, [
  sidebar(tabs, items, activeTab, activeItem, status),
  col('Main', {w: 1008, h: 800, pad: 26, gap: 12, fill: V('bg')}, main),
]);

const epRow = (tag, title, active) => row('Entry ' + tag, {w: 470, h: 44, pad: [0, 12], gap: 10, r: 8, fill: active ? V('accentSoft') : V('card'), border: active ? undefined : 'border', align: 'center'}, [
  pill(tag, 'accent', active ? '#FFFFFF' : V('accentSoft')),
  T('Headline', title, {size: 14, weight: '600', color: 'ink'}),
]);

const board1 = board('01 期数工作台', 1400, [shell(
  ['期数', '成片库', '文档'], epItems, '期数', '2026-12-15 · deepseek', '25 期 · 本地',
  [
    col('Header', {w: 956, gap: 4}, [
      T('Title', 'DeepSeek V4.1 Flash 1214 更新', {size: 26, weight: '700'}),
      T('Meta', '2026-12-15 · deepseek · 4 条 · 已出片', {size: 12, color: 'dim', mono: true}),
    ]),
    row('Actions', {gap: 8, align: 'center'}, [
      btn('打开成片'), btn('打开脚本'), btn('渲染并上传', {primary: true}), btn('新建期'), btn('成片库'), btn('刷新'),
    ]),
    row('Body', {w: 956, gap: 16, h: 'fill_container'}, [
      col('Entries', {w: 470, gap: 8, h: 'fill_container'}, [
        T('Label', '条目', {size: 11, weight: '600', color: 'dim', mono: true}),
        epRow('CUA', '能自己操作电脑了', true),
        epRow('速度', '等工具的时间被压缩'),
        epRow('数字', '61.1，超过 M4 的 56.6'),
        epRow('开源', '开源了，权限要自己把关'),
        col('Spacer', {h: 'fill_container'}, []),
        T('Hint', '新建期、渲染都在主操作区；列表只负责选。', {size: 11, color: 'dim'}),
      ]),
      col('LogPanel', {w: 470, h: 'fill_container', pad: 16, gap: 8, r: 12, fill: V('card'), border: 'border'}, [
        row('LogHead', {w: 'fill_container', justify: 'space_between', align: 'center'}, [
          T('Label', '渲染日志', {size: 11, weight: '600', color: 'dim', mono: true}),
          pill('空闲', 'dim', V('code')),
        ]),
        col('LogBody', {w: 'fill_container', h: 320, pad: 12, r: 8, fill: V('code'), gap: 6}, [
          T('L1', '$ pnpm pipe news --date=2026-12-15 --slug=deepseek', {size: 11, color: 'ink2', mono: true, w: 390}),
          T('L2', '配音 6/6 · 组装 1386 帧 / 46.2s', {size: 11, color: 'ink2', mono: true, w: 390}),
          T('L3', '渲染 portrait 100%', {size: 11, color: 'ink2', mono: true, w: 390}),
          T('L4', '上传 2 个对象 → MinIO', {size: 11, color: 'ok', mono: true, w: 390}),
          T('L5', '首页 33 条 → index.html', {size: 11, color: 'ok', mono: true, w: 390}),
        ]),
        T('Done', '渲染完成，已上传', {size: 12, weight: '600', color: 'ok', mono: true}),
      ]),
    ]),
  ],
)]);

const board2 = board('02 新建期', 2800, [shell(
  ['期数', '成片库', '文档'], epItems, '期数', '2026-12-15 · deepseek', '25 期 · 本地',
  [
    col('Header', {w: 956, gap: 4}, [
      T('Title', '新建一期', {size: 26, weight: '700'}),
      T('Meta', '生成 ai-news-<日期>[-slug].json，含 1 条占位条目', {size: 12, color: 'dim', mono: true}),
    ]),
    col('Form', {w: 956, pad: 22, gap: 14, r: 14, fill: V('card'), border: 'border'}, [
      row('Fields', {gap: 12, align: 'center'}, [
        col('DateF', {gap: 6}, [T('LB', '日期', {size: 11, color: 'dim', mono: true}), col('DateI', {w: 150, h: 38, pad: [0, 12], r: 8, fill: V('bg'), border: 'border', justify: 'center'}, [T('V', '2026-12-15', {size: 13, mono: true})])]),
        col('SlugF', {gap: 6}, [T('LB', 'slug（可空）', {size: 11, color: 'dim', mono: true}), col('SlugI', {w: 170, h: 38, pad: [0, 12], r: 8, fill: V('bg'), border: 'border', justify: 'center'}, [T('V', 'deepseek-r2', {size: 13, mono: true, color: 'dim'})])]),
        col('TitleF', {gap: 6}, [T('LB', '标题', {size: 11, color: 'dim', mono: true}), col('TitleI', {w: 420, h: 38, pad: [0, 12], r: 8, fill: V('bg'), border: 'border', justify: 'center'}, [T('V', 'DeepSeek CFG 更新了什么', {size: 13})])]),
      ]),
      row('FormActions', {gap: 8}, [btn('创建', {primary: true}), btn('取消新建')]),
      T('Note', '创建后进入该期详情：打开成片、渲染并上传、查看日志。', {size: 12, color: 'dim'}),
    ]),
    row('Preview', {w: 956, gap: 16, h: 'fill_container'}, [
      col('Result', {w: 470, pad: 18, gap: 8, r: 12, fill: V('card'), border: 'border'}, [
        T('Label', '生成的文件', {size: 11, weight: '600', color: 'dim', mono: true}),
        T('Code', 'data/ai-news-2026-12-15-deepseek-r2.json', {size: 12, color: 'accent', mono: true, w: 430}),
        T('Fields', 'date · brand · intro.title · items[] · outro', {size: 12, color: 'ink2', mono: true}),
      ]),
      col('Rules', {w: 470, pad: 18, gap: 8, r: 12, fill: V('card'), border: 'border'}, [
        T('Label', '校验', {size: 11, weight: '600', color: 'dim', mono: true}),
        T('R1', '日期必须是 YYYY-MM-DD；标题必填。', {size: 12, color: 'ink2'}),
        T('R2', '同名文件已存在时拒绝覆盖并提示。', {size: 12, color: 'ink2'}),
      ]),
    ]),
  ],
)]);

const videoItems = [
  {title: 'deepseek/portrait', meta: '2026-12-15 · 13.7 MB · 已发布', ok: true},
  {title: 'llmtool/portrait', meta: '2026-12-15 · 19.9 MB · 已发布', ok: true},
  {title: 'm4-cost/portrait', meta: '2026-12-14 · 13.9 MB · 未发布'},
  {title: 'split-v5-xhs/portrait', meta: '2026-12-14 · 18.5 MB · 已发布', ok: true},
  {title: 'subq/portrait', meta: '2026-12-11 · 23.5 MB · 已发布', ok: true},
  {title: 'qwensvg/portrait', meta: '2026-12-11 · 22.1 MB · 已发布', ok: true},
  {title: 'mim/portrait', meta: '2026-12-11 · 13.7 MB · 已发布', ok: true},
  {title: 'llmtool/portrait', meta: '2026-12-11 · 19.9 MB · 已发布', ok: true},
];

const board3 = board('03 成片库·内嵌播放', 4200, [shell(
  ['期数', '成片库', '文档'], videoItems, '成片库', 'deepseek/portrait', '成片库 33 条',
  [
    col('Header', {w: 956, gap: 4}, [
      T('Title', 'deepseek/portrait', {size: 26, weight: '700'}),
      T('Meta', '2026-12-15 · 13.7 MB · videos/ai-news/2026-12-15/deepseek/portrait.mp4', {size: 12, color: 'dim', mono: true}),
    ]),
    row('Actions', {gap: 8, align: 'center'}, [btn('暂停', {primary: true}), btn('打开成片库'), btn('刷新')]),
    row('PlayerRow', {w: 956, gap: 22, h: 'fill_container'}, [
      col('Video', {w: 300, h: 534, r: 14, fill: V('night'), border: 'border', pad: 18, justify: 'space_between'}, [
        row('Top', {w: 'fill_container', justify: 'space_between', align: 'center'}, [
          pill('AI 快讯', 'accent', V('accentSoft')),
          T('Date', '2026-12-15', {size: 10, color: '#B9B1A3', mono: true}),
        ]),
        col('TitleBlock', {w: 'fill_container', gap: 10}, [
          col('Bar', {w: 4, h: 64, r: 2, fill: V('accent')}, []),
          T('VTitle', 'DeepSeek V4.1\nFlash 1214 更新', {size: 26, weight: '800', color: '#FFFFFF', lh: 1.15}),
          T('VSub', '新版能自己操作电脑了', {size: 13, color: '#B6BDC9'}),
        ]),
        T('Caption', '网页、App 和 API 都已经换成新版。', {size: 13, weight: '600', color: '#FFFFFF'}),
      ]),
      col('Info', {w: 620, gap: 12, h: 'fill_container'}, [
        col('Card', {w: 'fill_container', pad: 18, gap: 8, r: 12, fill: V('card'), border: 'border'}, [
          T('Label', '当前播放', {size: 11, weight: '600', color: 'dim', mono: true}),
          T('Name', 'deepseek/portrait · 87.4s · 1080×1920', {size: 14, weight: '600'}),
          T('Hint', '播放器为 Rune 原生 Player，从 MinIO URL 直接播放；点暂停可停住。', {size: 12, color: 'dim', w: 560}),
        ]),
        col('Next', {w: 'fill_container', pad: 18, gap: 10, r: 12, fill: V('card'), border: 'border'}, [
          T('Label', '发布前检查', {size: 11, weight: '600', color: 'dim', mono: true}),
          T('C1', '✓ 标题含 1214，与正文版本号一致', {size: 12, color: 'ink2'}),
          T('C2', '✓ 无其他平台界面截图', {size: 12, color: 'ink2'}),
          T('C3', '○ 待填：小红书标题与文案', {size: 12, color: 'warn'}),
        ]),
      ]),
    ]),
  ],
)]);

const docItems = [
  {title: 'news261214.md', meta: '2026-12-15T06:17 · 5.3 KB'},
  {title: '小红书发布稿.md', meta: '2026-12-11T01:37 · 2 KB'},
  {title: '千问团队提出QwenSVG早报.md', meta: '2026-12-11T06:52 · 55 KB'},
  {title: 'MiniMaxM4限免五天.md', meta: '2026-12-08T06:44 · 4 KB'},
  {title: '谷歌NanoBanana3.md', meta: '2026-12-09T01:33 · 11 KB'},
];

const board4 = board('04 文档中心·链接导入', 5600, [shell(
  ['期数', '成片库', '文档'], docItems, '文档', 'news261214.md', '文档 15 个',
  [
    row('ImportBar', {w: 956, gap: 8, align: 'center'}, [
      col('UrlInput', {w: 420, h: 38, pad: [0, 12], r: 8, fill: V('card'), border: 'border', justify: 'center'}, [
        T('P', '粘贴文章链接，按回车或点导入', {size: 12, color: 'dim'}),
      ]),
      btn('导入链接', {primary: true}),
      btn('上传文档'),
      btn('新窗口打开'),
      btn('刷新'),
    ]),
    row('DocRow', {w: 956, gap: 16, h: 'fill_container'}, [
      col('Preview', {w: 620, h: 'fill_container', pad: 22, gap: 10, r: 12, fill: V('card'), border: 'border'}, [
        T('Label', 'news261214.md', {size: 11, color: 'dim', mono: true}),
        T('H1', 'DeepSeek V4.1 Flash 进阶更新：自主执行，一步到位', {size: 19, weight: '700', w: 570}),
        T('Src', '来源：api-docs.deepseek.com/news/news261214 · 日期 2026-12-15', {size: 11, color: 'dim', mono: true, w: 570}),
        T('Body1', 'DeepSeek V4.1 Flash 通过英伟达 GPU 和昇腾 950DT 联合训练，现已迭代至最新版本 V4.1-Flash-1214，网页端、APP 与 API 同步变更，调用方式不变。', {size: 12, color: 'ink2', w: 570, lh: 1.6}),
        T('Body2', '相比 1017 版本，借助并行工具调用，显著压缩了模型等待工具返回的次数与时间。', {size: 12, color: 'ink2', w: 570, lh: 1.6}),
        T('Body3', 'CUA 能力：给权限和指令，模型自己看屏幕、点鼠标、敲键盘。', {size: 12, color: 'ink2', w: 570, lh: 1.6}),
      ]),
      col('ImportCard', {w: 320, h: 'fill_container', pad: 18, gap: 10, r: 12, fill: V('card'), border: 'border'}, [
        T('Label', '导入来源', {size: 11, weight: '600', color: 'dim', mono: true}),
        T('S1', '公众号文章链接（mp.weixin.qq.com）', {size: 12, color: 'ink2', w: 280}),
        T('S2', '普通网页链接（自动抽正文与图片）', {size: 12, color: 'ink2', w: 280}),
        T('S3', '本机文件（md / 图片 / pdf）', {size: 12, color: 'ink2', w: 280}),
        col('Status', {w: 'fill_container', pad: 10, r: 8, fill: V('code')}, [
          T('ST', '导入完成 · 21 张图片已落盘', {size: 11, color: 'ok', mono: true}),
        ]),
      ]),
    ]),
  ],
)]);

const board5 = board('05 渲染中状态', 7000, [shell(
  ['期数', '成片库', '文档'], epItems, '期数', '2026-12-15 · deepseek', '渲染中 · deepseek',
  [
    col('Header', {w: 956, gap: 4}, [
      T('Title', 'DeepSeek V4.1 Flash 1214 更新', {size: 26, weight: '700'}),
      T('Meta', '2026-12-15 · deepseek · 4 条 · 渲染中', {size: 12, color: 'warn', mono: true}),
    ]),
    row('Actions', {gap: 8, align: 'center'}, [btn('打开成片'), btn('打开脚本'), col('Btn 渲染中禁用', {h: 32, pad: [0, 14], r: 8, fill: V('accentSoft'), align: 'center', justify: 'center'}, [T('Label', '渲染中…', {size: 13, weight: '600', color: 'accent'})]), btn('新建期'), btn('成片库'), btn('刷新')]),
    row('Body', {w: 956, gap: 16, h: 'fill_container'}, [
      col('Entries', {w: 470, gap: 8, h: 'fill_container'}, [
        T('Label', '条目', {size: 11, weight: '600', color: 'dim', mono: true}),
        epRow('CUA', '能自己操作电脑了', true),
        epRow('速度', '等工具的时间被压缩'),
        epRow('数字', '61.1，超过 M4 的 56.6'),
        epRow('开源', '开源了，权限要自己把关'),
        col('Spacer', {h: 'fill_container'}, []),
      ]),
      col('LogPanel', {w: 470, h: 'fill_container', pad: 16, gap: 10, r: 12, fill: V('card'), border: 'border'}, [
        row('LogHead', {w: 'fill_container', justify: 'space_between', align: 'center'}, [
          T('Label', '渲染日志', {size: 11, weight: '600', color: 'dim', mono: true}),
          pill('渲染中', 'warn', V('warnSoft')),
        ]),
        row('Progress', {w: 'fill_container', h: 6, r: 3, fill: V('code')}, [
          col('ProgressFill', {w: 392, h: 6, r: 3, fill: V('accent')}, []),
        ]),
        col('LogBody', {w: 'fill_container', h: 340, pad: 12, r: 8, fill: V('code'), gap: 6}, [
          T('L1', '$ pnpm pipe news --date=2026-12-15 --slug=deepseek', {size: 11, color: 'ink2', mono: true, w: 390}),
          T('L2', '配音 1/6 intro', {size: 11, color: 'ink2', mono: true, w: 390}),
          T('L3', '配音 2/6 item-0', {size: 11, color: 'ink2', mono: true, w: 390}),
          T('L4', '配音 3/6 item-1', {size: 11, color: 'ink2', mono: true, w: 390}),
          T('L5', '组装 1386 帧 / 46.2s', {size: 11, color: 'ink2', mono: true, w: 390}),
        ]),
        T('Tip', '进度行已过滤，日志只留关键步骤', {size: 11, color: 'dim', mono: true}),
      ]),
    ]),
  ],
)]);

const doc = {version: '2.22', children: [board0, board1, board2, board3, board4, board5], variables: Object.fromEntries(Object.entries(vars).map(([k, v]) => [k, {type: 'color', value: v}]))};
fs.writeFileSync(new URL('./rune-studio.pen', import.meta.url), JSON.stringify(doc, null, 1));
console.log('boards', doc.children.length, 'nodes', seq);
