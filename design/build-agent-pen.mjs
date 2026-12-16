import fs from 'node:fs';

let seq = 0;
const id = () => 'a' + (++seq);
const vars = {
  bg: '#F0F1F4', panel: '#FFFFFF', card: '#FFFFFF', border: '#D9DCE2',
  ink: '#1A1C1F', ink2: '#3E4249', dim: '#606369', accent: '#2F7FE3',
  accentSoft: '#E8F1FD', ok: '#1DA758', okSoft: '#E5F6ED',
  warn: '#DF7B0C', warnSoft: '#FDF1E3', danger: '#C0442F', dangerSoft: '#FCE9E7',
  night: '#0E1116', code: '#F4F6F9', purple: '#9260DA',
};
const V = (k) => '$' + k;
const C = (c) => (c.startsWith('#') || c.startsWith('$') ? c : V(c));
const T = (name, content, {size = 13, weight = 'normal', color = 'ink', mono = false, w, lh, ls, x, y} = {}) => ({
  type: 'text', id: id(), name, content,
  ...(x !== undefined ? {x, y} : {}),
  fill: C(color), fontFamily: mono ? 'IBM Plex Mono' : 'Inter',
  fontSize: size, fontWeight: weight, letterSpacing: ls ?? 0,
  ...(lh ? {lineHeight: lh} : {}),
  ...(w ? {width: w, textGrowth: 'fixed-width'} : {}),
});
const F = (name, {x, y, w, h, fill = null, r = 0, layout = 'vertical', gap = 0, pad, align, justify, border, children = [], clip = true, strokeW} = {}) => ({
  type: 'frame', id: id(), name,
  ...(x !== undefined ? {x, y} : {}),
  ...(w !== undefined ? {width: w} : {}),
  ...(h !== undefined ? {height: h} : {}),
  ...(fill ? {fill: C(fill)} : {}),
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
const pill = (label, color = 'dim', soft = 'code', w) => col('Pill ' + label, {w, h: 22, pad: [3, 9], r: 11, fill: C(soft), align: 'center', justify: 'center'}, [
  T('Label', label, {size: 11, weight: '600', color, mono: true}),
]);
const btn = (label, {primary = false, danger = false, disabled = false, w} = {}) => row('Btn ' + label, {
  ...(w ? {w} : {}), h: 32, pad: [0, 14], r: 8,
  fill: disabled ? C('code') : primary ? V('accent') : danger ? C('dangerSoft') : V('card'),
  border: primary || disabled ? undefined : 'border', align: 'center', justify: 'center',
}, [T('Label', label, {size: 13, weight: '600', color: disabled ? 'dim' : primary ? '#FFFFFF' : danger ? 'danger' : 'ink'})]);
const dot = (color, x = 0, y = 0) => col('Dot', {x, y, w: 10, h: 10, r: 5, fill: C(color)}, []);
const board = (name, x, children) => F(name, {x, y: 0, w: 1280, h: 800, fill: V('bg'), layout: 'none', children, clip: true});
const card = (name, {x, y, w, h, fill = 'card', gap = 10, pad = 16, r = 12}, children) => col(name, {x, y, w, h, pad, gap, r, fill: C(fill), border: 'border'}, children);

const topbar = () => row('Topbar', {x: 0, y: 0, w: 1280, h: 64, pad: [0, 24], fill: V('panel'), border: 'border', strokeW: {bottom: 1}, align: 'center'}, [
  col('Brand', {gap: 3}, [
    T('Product', 'Rune Studio', {size: 18, weight: '700'}),
    T('Sub', 'AI 快讯 · 视频流水线', {size: 10, color: 'dim', mono: true}),
  ]),
  row('Tabs', {x: 470, gap: 6, pad: 3, r: 9, fill: C('bg')}, ['期数', '成片库', '文档', 'Agent 创作'].map((t, i) => col('Tab ' + t, {w: i === 3 ? 104 : 76, h: 28, r: 7, fill: i === 3 ? C('card') : undefined, border: i === 3 ? 'border' : undefined, align: 'center', justify: 'center'}, [
    T('Label', t, {size: 12, weight: i === 3 ? '700' : 'normal', color: i === 3 ? 'ink' : 'dim'}),
  ]))),
  T('Server', 'OpenCode · E:\\git\\vid', {size: 11, color: 'dim', mono: true, x: 1000, y: 25}),
]);

const tasks = (active = 'MiniMax MSA2') => col('Tasks', {x: 0, y: 64, w: 250, h: 660, pad: [16, 14], gap: 10, fill: V('panel'), border: 'border', strokeW: {right: 1}}, [
  row('TaskHead', {justify: 'space_between', align: 'center'}, [
    T('Label', '创作任务', {size: 12, weight: '600', color: 'dim', mono: true}),
    pill('+ 新建', 'accent', 'accentSoft'),
  ]),
  ...[
    ['MiniMax MSA2', active === 'MiniMax MSA2' ? '进行中 · 步骤 2/5' : '已完成 · 可渲染', 'accent'],
    ['DeepSeek 1214', '已完成 · 已出片', 'ok'],
    ['m4-cost', '预检失败 · 待补齐', 'danger'],
    ['MiniMax 订阅', '未开始', 'dim'],
  ].map(([name, status, color], i) => col('Task ' + name, {w: 'fill_container', h: 62, pad: [9, 10], r: 8, fill: name === active ? C('accentSoft') : C('card'), border: name === active ? undefined : 'border', gap: 4}, [
    T('Name', name, {size: 13, weight: name === active ? '700' : '600', color: name === active ? 'accent' : 'ink', w: 205}),
    row('Meta', {gap: 6, align: 'center'}, [dot(color), T('Status', status, {size: 10, color, mono: true, w: 195})]),
  ])),
  col('Spacer', {h: 'fill_container'}, []),
  T('Boundary', '只允许写 data/ · public/ · out/', {size: 10, color: 'dim', mono: true, w: 215}),
]);

const stageIcon = (status) => {
  const color = status === 'done' ? 'ok' : status === 'running' ? 'accent' : status === 'review' ? 'warn' : status === 'fail' ? 'danger' : 'dim';
  const label = status === 'done' ? '✓' : status === 'running' ? '●' : status === 'review' ? '!' : status === 'fail' ? '×' : '○';
  return col('StageIcon ' + status, {w: 26, h: 26, r: 13, fill: status === 'done' ? C('okSoft') : status === 'running' ? C('accentSoft') : status === 'review' ? C('warnSoft') : status === 'fail' ? C('dangerSoft') : C('code'), align: 'center', justify: 'center'}, [
    T('Icon', label, {size: 13, weight: '700', color}),
  ]);
};
const stageRow = (num, title, sub, status) => row('Stage ' + num, {w: 'fill_container', h: 58, pad: [8, 10], gap: 10, r: 8, fill: status === 'review' ? C('warnSoft') : status === 'running' ? C('accentSoft') : status === 'fail' ? C('dangerSoft') : undefined, align: 'center'}, [
  stageIcon(status),
  col('Text', {grow: 1, gap: 3}, [
    T('Title', num + ' · ' + title, {size: 13, weight: '600', color: status === 'fail' ? 'danger' : 'ink'}),
    T('Sub', sub, {size: 11, color: 'dim', w: 330}),
  ]),
  pill(status === 'done' ? '完成' : status === 'running' ? '进行中' : status === 'review' ? '待审核' : status === 'fail' ? '失败' : '排队', status === 'done' ? 'ok' : status === 'running' ? 'accent' : status === 'review' ? 'warn' : status === 'fail' ? 'danger' : 'dim', status === 'done' ? 'okSoft' : status === 'running' ? 'accentSoft' : status === 'review' ? 'warnSoft' : status === 'fail' ? 'dangerSoft' : 'code'),
]);

const actionbar = (left, right) => row('Actionbar', {x: 250, y: 724, w: 1030, h: 76, pad: [16, 20], gap: 10, fill: V('panel'), border: 'border', strokeW: {top: 1}, align: 'center'}, [
  ...left.map((l) => btn(l)),
  col('Spacer', {w: 'fill_container', h: 1}, []),
  ...right.map((l) => btn(l.label, l)),
]);
const sectionTitle = (title, sub, badge) => col('SectionTitle', {x: 274, y: 84, w: 460, gap: 6}, [
  row('TitleRow', {gap: 10, align: 'center'}, [
    T('Title', title, {size: 22, weight: '700'}),
    badge ? pill(badge, badge.includes('审核') ? 'warn' : 'accent', badge.includes('审核') ? 'warnSoft' : 'accentSoft') : col('NoBadge', {h: 1}, []),
  ]),
  T('Sub', sub, {size: 12, color: 'dim', w: 450}),
]);

const board0 = board('00 Agent 创作流程与边界', 0, [
  T('Kicker', 'RUNE STUDIO / AGENT WORKFLOW', {size: 12, weight: '600', color: 'accent', mono: true, x: 48, y: 40}),
  T('H1', 'Agent 创作，人来验收，Rune 执行渲染', {size: 30, weight: '700', x: 48, y: 66}),
  T('Sub', '不是黑盒一键出片：每一步都有真实产物与可回退的审核点，预检未通过就不能渲染。', {size: 14, color: 'ink2', x: 48, y: 114}),
  ...[
    ['① 事实与角度', 'Agent 读原文，列事实与数字出处', 'facts.md', '人工审核 1', 'accent'],
    ['② 脚本与标题', '完整脚本 + 候选 + 评分器 SELECTED', 'script / titles', '可编辑采用', 'accent'],
    ['③ 素材与 credits', '背景、插图、sha256 与许可登记', 'credits.json', '可换图', 'accent'],
    ['④ 抽帧与 QA', '封面/条目/结尾抽帧，写验收记录', 'qa-*.json', '人工审核 2', 'warn'],
    ['⑤ 预检与渲染', 'ready=true 才允许渲染上传', 'ready + mp4', 'Rune 执行', 'ok'],
  ].map(([title, desc, artifact, action, color], i) => col('Flow ' + title, {x: 40 + i * 246, y: 176, w: 222, h: 244, pad: 18, gap: 10, r: 14, fill: C('card'), border: 'border'}, [
    row('Top', {gap: 8, align: 'center'}, [dot(color), T('Title', title, {size: 16, weight: '700'})]),
    T('Desc', desc, {size: 12, color: 'ink2', w: 184, lh: 1.5}),
    col('Artifact', {pad: [8, 10], r: 7, fill: C('code')}, [T('File', artifact, {size: 11, color: 'accent', mono: true})]),
    col('Spacer', {h: 'fill_container'}, []),
    T('Action', action, {size: 12, weight: '600', color}),
  ])),
  ...[0, 1, 2, 3].map((i) => T('Arrow' + i, '→', {size: 24, weight: '700', color: 'dim', x: 250 + i * 246, y: 282})),
  card('Boundaries', {x: 48, y: 466, w: 1184, h: 230, fill: 'night', gap: 14, pad: 24}, [
    T('Label', '边界与验收口径', {size: 11, weight: '600', color: 'accent', mono: true}),
    row('Lanes', {gap: 14}, [
      col('Agent', {w: 374, gap: 8}, [
        T('Title', 'Agent / 人（skill）', {size: 16, weight: '700', color: '#FFFFFF'}),
        T('Body', '选题、写稿、标题、素材、credits、抽帧 QA。每次都要留下可核验文件。', {size: 12, color: '#B6BDC9', w: 350, lh: 1.5}),
      ]),
      col('UI', {w: 374, gap: 8}, [
        T('Title', 'Rune Studio（审核台）', {size: 16, weight: '700', color: '#FFFFFF'}),
        T('Body', '展示步骤、证据与失败原因；两次人工审核；支持重试、编辑、回退。', {size: 12, color: '#B6BDC9', w: 350, lh: 1.5}),
      ]),
      col('Pipeline', {w: 374, gap: 8}, [
        T('Title', '流水线（执行台）', {size: 16, weight: '700', color: '#FFFFFF'}),
        T('Body', '配音 → props → Remotion → MinIO。ready=false 不启动；不自动发布小红书。', {size: 12, color: '#B6BDC9', w: 350, lh: 1.5}),
      ]),
    ]),
  ]),
]);

const shell = (active, title, sub, badge, center, right, leftBtns, rightBtns) => [
  topbar(),
  tasks(active),
  sectionTitle(title, sub, badge),
  col('Center', {x: 250, y: 140, w: 500, h: 568, pad: [0, 24], gap: 10}, center),
  right,
  actionbar(leftBtns, rightBtns),
];

const board1 = board('01 Agent 创作中', 1400, shell(
  'MiniMax MSA2',
  'Agent 正在创作 MiniMax MSA2',
  'OpenCode 正在执行 skill：vid-episode-production，当前写脚本与标题。',
  '进行中',
  [
    stageRow('01', '读原文与事实清单', '已提取 6 组数字与出处句，写入 facts.md', 'done'),
    stageRow('02', '脚本与标题', '正在生成 4 条口播与 8 个标题候选', 'running'),
    stageRow('03', '素材与 credits', '等待脚本与标题确定', 'queued'),
    stageRow('04', '抽帧与版式 QA', '等待素材齐备', 'queued'),
    stageRow('05', '预检与渲染', 'ready=true 后由你点击渲染', 'queued'),
    card('LiveLog', {w: 452, h: 158, fill: 'code', gap: 8, pad: 12}, [
      T('Label', '里程碑日志', {size: 11, weight: '600', color: 'dim', mono: true}),
      T('L1', '14:32:08  读取 MiniMax-Sparse-Attention-2 原文 33 KB', {size: 11, color: 'ink2', mono: true, w: 420}),
      T('L2', '14:32:19  事实清单完成：8× / 3.98× / 3.09× / 1.4–2.5×', {size: 11, color: 'ink2', mono: true, w: 420}),
      T('L3', '14:32:27  正在写 item-2 口播与标题候选…', {size: 11, color: 'accent', mono: true, w: 420}),
    ]),
  ],
  card('Preview', {x: 774, y: 140, w: 482, h: 568, gap: 12}, [
    row('Head', {justify: 'space_between', align: 'center'}, [
      T('Label', '产物预览 · 脚本', {size: 11, weight: '600', color: 'dim', mono: true}),
      pill('实时写入', 'accent', 'accentSoft'),
    ]),
    T('Title', 'MiniMax MSA2：解码算子快 8 倍', {size: 21, weight: '700', w: 440}),
    T('Sub', 'M4 同款稀疏注意力：解码算子 8×', {size: 13, color: 'dim', w: 440}),
    col('Script', {pad: 12, r: 8, fill: C('code'), gap: 8}, [
      T('Line1', '01  解码算子快 8 倍', {size: 12, weight: '600', mono: true}),
      T('Line2', '对比上一代 MSA，训练前向 3.98×、prefill 4.48×，解码 8×。', {size: 11, color: 'ink2', w: 420, lh: 1.5}),
      T('Line3', '02  128 头 MQA，块大小 16', {size: 12, weight: '600', mono: true}),
      T('Line4', '共享 KV；Indexer 用 FP4 + Max 归约，提前 2 层预取。', {size: 11, color: 'ink2', w: 420, lh: 1.5}),
    ]),
    T('Hint', '右侧只展示真实落盘文件，不以 Agent 的文字回复作为完成依据。', {size: 11, color: 'dim', w: 440, lh: 1.5}),
  ]),
  ['停止', '重试本步'],
  [{label: '编辑后继续', disabled: true}, {label: '等待本步完成', primary: true, disabled: true}],
));

const board2 = board('02 审核① 事实脚本与标题', 2800, shell(
  'MiniMax MSA2',
  '审核①：确认事实、脚本与标题',
  '核对数字与角度后采用；也可改标题或让 Agent 重写本步。',
  '人工审核 1/2',
  [
    card('Facts', {w: 452, h: 192, gap: 8, pad: 14}, [
      T('Label', '事实清单（必须能在正文兑现）', {size: 11, weight: '600', color: 'dim', mono: true}),
      T('F1', '• 解码注意力算子吞吐 8×（上一代 MSA）', {size: 12, color: 'ink2'}),
      T('F2', '• 训练前向 3.98×；prefill 4.48×', {size: 12, color: 'ink2'}),
      T('F3', '• Tree-MSA：512K Indexer 3.09×；M4 RL 1.4–2.5×', {size: 12, color: 'ink2', w: 420}),
    ]),
    card('TitleCandidates', {w: 452, h: 300, gap: 8, pad: 14}, [
      T('Label', '标题候选 · SELECTED 已标出', {size: 11, weight: '600', color: 'dim', mono: true}),
      ...[
        ['MiniMax MSA2：解码算子快 8 倍', '0.804 · SELECTED', true],
        ['MiniMax MSA2 解码算子快 8 倍', '0.804', false],
        ['MiniMax MSA2：推理快 8 倍，训练快 4 倍', '0.797', false],
        ['MiniMax MSA2 公开：Agent RL 单步快 2.5 倍', '0.803', false],
      ].map(([title, score, selected]) => row('Candidate', {w: 'fill_container', h: 44, pad: [0, 10], gap: 8, r: 7, fill: selected ? C('accentSoft') : C('code'), align: 'center'}, [
        T('Title', title, {size: 11, weight: selected ? '700' : 'normal', color: selected ? 'accent' : 'ink2', w: 300}),
        T('Score', score, {size: 10, color: selected ? 'accent' : 'dim', mono: true}),
      ])),
    ]),
  ],
  card('CoverPreview', {x: 774, y: 140, w: 482, h: 568, fill: 'night', gap: 14, pad: 22}, [
    T('Label', '封面实测 · 2 行', {size: 11, weight: '600', color: 'accent', mono: true}),
    col('Cover', {pad: [22, 18], r: 12, fill: C('night'), border: 'border', gap: 16}, [
      row('BrandRow', {gap: 8, align: 'center'}, [pill('AI 快讯', '#FFFFFF', 'accent'), T('Date', '2026-12-16', {size: 10, color: '#B6BDC9', mono: true})]),
      T('Title', 'MiniMax MSA2：\n解码算子快 8 倍', {size: 31, weight: '800', color: '#FFFFFF', lh: 1.18, w: 420}),
      T('Subtitle', 'M4 同款稀疏注意力：解码算子 8×', {size: 13, color: '#B6BDC9', w: 420}),
    ]),
    T('Hint', '这里显示的是抽帧预览，不只看评分器；若实测 3 行，必须改短后再走。', {size: 11, color: '#B6BDC9', w: 420, lh: 1.5}),
    row('Checklist', {gap: 10}, [
      pill('主语完整', 'ok', 'okSoft'),
      pill('实体完整', 'ok', 'okSoft'),
      pill('数字有出处', 'ok', 'okSoft'),
    ]),
  ]),
  ['停止', '重试本步', '编辑后继续'],
  [{label: '采用并继续', primary: true}],
));

const imageCard = (x, y, title, kind, tone = 'night') => col('Image ' + title, {x, y, w: 210, h: 210, pad: 10, gap: 8, r: 10, fill: C(tone), border: 'border'}, [
  col('Art', {w: 'fill_container', h: 132, r: 7, fill: tone === 'night' ? C('night') : C('accentSoft'), pad: 12, gap: 7}, [
    row('A1', {gap: 5}, [dot('accent'), dot('purple'), dot('ok')]),
    col('B1', {w: 'fill_container', h: 22, r: 4, fill: tone === 'night' ? '#1E293B' : '#FFFFFF'}, []),
    col('B2', {w: 120, h: 14, r: 4, fill: tone === 'night' ? '#243447' : '#FFFFFF'}, []),
    col('B3', {w: 76, h: 14, r: 4, fill: tone === 'night' ? '#243447' : '#FFFFFF'}, []),
  ]),
  T('Title', title, {size: 11, weight: '600', color: tone === 'night' ? '#FFFFFF' : 'ink'}),
  row('Credit', {gap: 5, align: 'center'}, [dot('ok'), T('Credit', kind, {size: 10, color: tone === 'night' ? '#B6BDC9' : 'dim', mono: true})]),
]);

const board3 = board('03 素材与 credits', 4200, shell(
  'MiniMax MSA2',
  '素材与 credits 已生成，可替换',
  '背景、插图和许可登记都可直接查看；credits 不全会阻塞预检，不允许先渲染。',
  '产物检查',
  [
    row('Images1', {gap: 12}, [
      imageCard(0, 0, 'cover-bg.png · AI 背景', 'L4 · AI 生成', 'night'),
      imageCard(222, 0, 'results.png · 吞吐对比', 'L3 · MiniMax 原文', 'accentSoft'),
    ]),
    row('Images2', {y: 222, gap: 12}, [
      imageCard(0, 222, 'arch.png · MSA2 架构', 'L3 · MiniMax 原文', 'accentSoft'),
      imageCard(222, 222, 'tree.png · 前缀树', 'L3 · MiniMax 原文', 'accentSoft'),
    ]),
  ],
  card('Credits', {x: 774, y: 140, w: 482, h: 568, gap: 12}, [
    row('Head', {justify: 'space_between', align: 'center'}, [
      T('Label', 'credits.json', {size: 11, weight: '600', color: 'dim', mono: true}),
      pill('4/4 已登记', 'ok', 'okSoft'),
    ]),
    col('Code', {pad: 12, r: 8, fill: C('code'), gap: 8}, [
      T('C1', '{', {size: 11, color: 'ink2', mono: true}),
      T('C2', '  "results": {', {size: 11, color: 'ink2', mono: true}),
      T('C3', '    "file": "results.png",', {size: 11, color: 'accent', mono: true}),
      T('C4', '    "source": {"kind": "article-figure"},', {size: 11, color: 'ink2', mono: true, w: 430}),
      T('C5', '    "license": {"tier": "L3"},', {size: 11, color: 'ink2', mono: true}),
      T('C6', '    "bytes": 165409,', {size: 11, color: 'ink2', mono: true}),
      T('C7', '    "sha256": "fa199763…",', {size: 11, color: 'ok', mono: true}),
      T('C8', '  }', {size: 11, color: 'ink2', mono: true}),
      T('C9', '}', {size: 11, color: 'ink2', mono: true}),
    ]),
    row('Checks', {gap: 8}, [
      pill('文件存在', 'ok', 'okSoft'),
      pill('sha256 一致', 'ok', 'okSoft'),
      pill('来源可追溯', 'ok', 'okSoft'),
    ]),
    T('Hint', '换图或重生成背景后必须同步更新 credits，不然预检会失败。', {size: 11, color: 'dim', w: 440, lh: 1.5}),
  ]),
  ['停止', '换背景', '替换插图'],
  [{label: '采用素材并继续', primary: true}],
));

const still = (x, y, label, title, sub) => col('Still ' + label, {x, y, w: 220, h: 300, pad: 12, gap: 10, r: 10, fill: C('night'), border: 'border'}, [
  row('Top', {justify: 'space_between', align: 'center'}, [
    pill('AI 快讯', '#FFFFFF', 'accent'),
    T('Frame', label, {size: 10, color: '#B6BDC9', mono: true}),
  ]),
  T('Title', title, {size: 20, weight: '800', color: '#FFFFFF', w: 192, lh: 1.25}),
  T('Sub', sub, {size: 11, color: '#B6BDC9', w: 192, lh: 1.45}),
  col('Spacer', {h: 'fill_container'}, []),
  col('Caption', {pad: [8, 10], r: 7, fill: '#172033'}, [
    T('Caption', '字幕与图卡分离，不粘连', {size: 10, color: '#D7DEEA', w: 170}),
  ]),
]);

const board4 = board('04 审核② 抽帧与版式 QA', 5600, shell(
  'MiniMax MSA2',
  '审核②：看抽帧，确认版式后通过',
  '封面/条目/结尾都要看；发现 3 行、断词、遮挡或超 90s，退回修改。',
  '人工审核 2/2',
  [
    row('Stills1', {gap: 12}, [
      still(0, 0, '封面 f198', 'MiniMax MSA2：\n解码算子快 8 倍', 'M4 同款稀疏注意力：解码算子 8×'),
      still(232, 0, '条目 1 f600', '解码算子快 8 倍', '训练前向 3.98×、prefill 4.48×，解码 8×。'),
    ]),
    row('Stills2', {y: 312, gap: 12}, [
      still(0, 312, '条目 3 f1700', 'KV Cache 放上 SSD', 'MFlashKV；批量更大；每卡 KV 通信降六成。'),
      still(232, 312, '条目 4 f2380', 'Agent RL：前缀只算一次', 'Tree-MSA；512K Indexer 快 3.09×。'),
    ]),
  ],
  card('QAChecklist', {x: 774, y: 140, w: 482, h: 568, gap: 12}, [
    T('Label', '验收清单', {size: 11, weight: '600', color: 'dim', mono: true}),
    ...[
      '封面标题 ≤2 行，副标题不单独掉字',
      '条目标题无断词（批量 / 只算一次 / 前向）',
      '摘要不遮图，字幕与口播一致',
      '插图只做 card，不当整屏背景',
      '总时长 84.2s，低于 90s',
    ].map((t) => row('Check', {gap: 8, align: 'center'}, [dot('ok'), T('Item', t, {size: 12, color: 'ink2', w: 420})])),
    col('Record', {pad: 12, r: 8, fill: C('okSoft'), gap: 6}, [
      T('Label', '验收后写入', {size: 11, weight: '600', color: 'ok', mono: true}),
      T('File', 'data/qa-ai-news-2026-12-16-minimax-msa2.json', {size: 11, color: 'ok', mono: true, w: 420}),
      T('Meta', 'passed=true · 5 张抽帧 · checkedAt', {size: 11, color: 'ink2', mono: true}),
    ]),
  ]),
  ['退回修改', '重抽本步'],
  [{label: '验收通过并继续', primary: true}],
));

const checkRow = (label, msg, status = 'pass') => row('Check ' + label, {w: 'fill_container', h: 46, pad: [0, 10], gap: 10, r: 7, fill: status === 'pass' ? C('okSoft') : status === 'warn' ? C('warnSoft') : C('dangerSoft'), align: 'center'}, [
  T('Mark', status === 'pass' ? '✓' : status === 'warn' ? '!' : '×', {size: 14, weight: '700', color: status === 'pass' ? 'ok' : status === 'warn' ? 'warn' : 'danger'}),
  col('Text', {grow: 1, gap: 2}, [
    T('Label', label, {size: 12, weight: '600', color: status === 'pass' ? 'ok' : status === 'warn' ? 'warn' : 'danger'}),
    T('Msg', msg, {size: 11, color: 'ink2', w: 330}),
  ]),
]);

const board5 = board('05 预检通过与渲染', 7000, shell(
  'MiniMax MSA2',
  '预检通过，可以开始渲染',
  '脚本、素材、时长与 QA 全部齐全；Agent 停止，渲染由你触发。',
  'ready = true',
  [
    checkRow('脚本与口播', '4 条，标题/口播/摘要齐全'),
    checkRow('标题评分', 'SELECTED 一致 · conf=0.804'),
    checkRow('背景与插图', '4 个素材文件与 credits 校验通过'),
    checkRow('时长预算', '预计 81.7s（估算），在 90 秒内'),
    checkRow('版式验收', '已通过 · 5 张抽帧 · passed=true'),
  ],
  card('Ready', {x: 774, y: 140, w: 482, h: 568, gap: 14}, [
    pill('ready = true', 'ok', 'okSoft'),
    T('Title', 'MiniMax MSA2：解码算子快 8 倍', {size: 21, weight: '700', w: 430}),
    ...[
      ['时长', '84.2s · 2526 帧 / 30fps'],
      ['脚本', 'data/ai-news-2026-12-16-minimax-msa2.json'],
      ['QA', 'data/qa-ai-news-2026-12-16-minimax-msa2.json'],
      ['目标 key', 'videos/ai-news/2026-12-16/minimax-msa2/portrait.mp4'],
    ].map(([k, v]) => row('Meta', {gap: 10}, [
      T('Key', k, {size: 11, color: 'dim', mono: true, w: 70}),
      T('Value', v, {size: 11, color: 'ink2', mono: true, w: 360}),
    ])),
    col('Note', {pad: 12, r: 8, fill: C('code'), gap: 6}, [
      T('Note', '不会自动发布小红书；成片验收后再单独写发布稿并确认。', {size: 12, color: 'ink2', w: 420, lh: 1.5}),
    ]),
  ]),
  ['返回 QA', '查看日志'],
  [{label: '渲染并上传', primary: true}],
));

const board6 = board('06 预检失败与 Agent 补齐', 8400, shell(
  'm4-cost',
  '预检失败：让 Agent 只补齐失败项',
  '不重选题、不重跑整期；失败原因回传同一 session，修复后再预检。',
  'ready = false',
  [
    checkRow('脚本与口播', '4 条，标题/口播/摘要齐全', 'pass'),
    checkRow('标题评分', 'SELECTED 一致 · conf=0.765', 'pass'),
    checkRow('背景与插图', '3 个素材同目录缺 credits.json', 'fail'),
    checkRow('时长预算', '预计 46.3s（估算），在 90 秒内', 'pass'),
    checkRow('版式验收', '缺 data/qa-ai-news-2026-12-14-m4-cost.json', 'fail'),
    card('Repair', {w: 452, h: 168, gap: 8, pad: 14, fill: 'dangerSoft'}, [
      T('Label', '发送给 Agent 的补齐指令', {size: 11, weight: '600', color: 'danger', mono: true}),
      T('Prompt', '只补齐 credits 与 QA：为 cover-bg / cost / split 三张图补 sha256 与来源；抽封面和 2 张条目帧并写 qa 记录。不要改脚本，不要重新选题。', {size: 12, color: 'ink2', w: 420, lh: 1.5}),
    ]),
  ],
  card('RepairFlow', {x: 774, y: 140, w: 482, h: 568, gap: 12}, [
    T('Label', '修复路径', {size: 11, weight: '600', color: 'dim', mono: true}),
    stageRow('A', '定位失败项', 'credits.json 缺失 + QA 记录缺失', 'fail'),
    stageRow('B', 'Agent 只补这两项', '生成 credits、抽帧并写 QA 记录', 'running'),
    stageRow('C', '重新跑预检', '不再改标题与脚本', 'queued'),
    stageRow('D', 'ready=true 后渲染', '仍由你点击「渲染并上传」', 'queued'),
    col('Note', {pad: 12, r: 8, fill: C('code'), gap: 6}, [
      T('Note', '失败修复是局部任务，不自动重复渲染，也不自动发布。', {size: 12, color: 'ink2', w: 420, lh: 1.5}),
    ]),
  ]),
  ['查看失败日志', '编辑素材'],
  [{label: '让 Agent 补齐', primary: true}],
));

const doc = {
  version: '2.22',
  children: [board0, board1, board2, board3, board4, board5, board6],
  variables: Object.fromEntries(Object.entries(vars).map(([k, v]) => [k, {type: 'color', value: v}])),
};
fs.writeFileSync(new URL('./rune-studio-agent.pen', import.meta.url), JSON.stringify(doc, null, 1));
console.log('agent boards', doc.children.length, 'nodes', seq);
