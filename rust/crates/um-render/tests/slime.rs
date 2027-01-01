use tiny_skia::{Color, Pixmap, PixmapPaint, Transform};
use um_core::{
    settings::BarFillMode,
    slime::{
        config::*,
        layout::{Item, ItemKind, View},
    },
    types::Rgba,
};
use um_render::{
    slime::*,
    text::{self, Span},
};

fn ai() -> AiData {
    let five = Limit {
        slot: 0,
        id: "5h".into(),
        color: [0.1, 0.2, 0.9, 1.0],
        label: "5시간".into(),
        used: 38.0,
        hours_left: Some(4.2),
        reset_at: None,
        window: 5.0,
    };
    let weekly = Limit {
        slot: 1,
        id: "weekly".into(),
        color: [0.1, 0.2, 0.9, 1.0],
        label: "주간".into(),
        used: 62.0,
        hours_left: Some(76.0),
        reset_at: None,
        window: 168.0,
    };
    let extra = Limit {
        slot: 2,
        id: "model:x:weekly".into(),
        color: [0.1, 0.2, 0.9, 1.0],
        label: "추가 한도".into(),
        used: 24.0,
        hours_left: Some(7.0),
        reset_at: None,
        window: 24.0,
    };
    AiData {
        id: "claude".into(),
        name: "Claude 이름이 아주 길어져도 안전하게 줄어듭니다".into(),
        plan: Some("Pro".into()),
        color: [0.85, 0.47, 0.34, 1.0],
        failed: false,
        five: Some(five.clone()),
        weekly: Some(weekly.clone()),
        extra: vec![extra.clone()],
        items: vec![five, weekly, extra],
    }
}

fn days(v: [f64; 7], text: fn(f64) -> String) -> DayBars {
    DayBars { days: "화수목금토일월".chars().zip(v).map(|(d, v)| (d.to_string(), v, text(v))).collect() }
}

fn data() -> SlimeData {
    let mut ais = vec![ai(); 4];
    for (i, (id, name, color)) in [
        ("claude", "Claude", [0.85, 0.47, 0.34, 1.0]),
        ("gemini", "Gemini", [0.26, 0.52, 0.96, 1.0]),
        ("codex", "Codex", [0.06, 0.64, 0.50, 1.0]),
        ("grok", "Grok", [0.49, 0.51, 0.58, 1.0]),
    ]
    .into_iter()
    .enumerate()
    {
        ais[i].id = id.into();
        ais[i].name = name.into();
        ais[i].color = color;
    }
    SlimeData {
        ais,
        main: "claude".into(),
        views: Default::default(),
        detail: None,
        simple: None,
        trends: vec![ChartData {
            ai: "claude".into(),
            name: "Claude".into(),
            title_wide: "Claude 24시간".into(),
            points: vec![
                (0.0, 5.0),
                (0.2, 14.0),
                (0.4, 38.0),
                (0.6, 4.0),
                (0.8, 18.0),
                (1.0, 38.0),
            ],
        }],
        reset: vec![("claude".into(), TextTile {
            label: ("다음 초기화".into(), "초기화".into()),
            value: ("4시간 12분".into(), "4시간".into()),
            note: ("Claude 5시간".into(), "Claude".into()),
        })],
        days: vec![("claude".into(), days([12.0, 8.0, 21.0, 0.0, 15.0, 4.0, 9.0], |v| format!("{v:.0}%")))],
        heat: vec![("claude".into(), HeatRows {
            rows: "일월화수목금토".chars().enumerate().map(|(d, n)| (n.to_string(), std::array::from_fn(|h| if (9..23).contains(&h) { ((d * 7 + h * 5) % 11) as f64 / 10.0 } else { 0.0 }))).collect(),
        })],
        token_days: Some(days([3.1, 2.4, 6.0, 0.4, 5.2, 1.0, 4.2], |v| format!("{v:.1}M"))),
        models: Some([("Opus 5.6", 0.56, "12.4M"), ("GPT-6.1 Sol", 0.3, "6.6M"), ("GPT-6.3 Astra", 0.1, "2.2M"), ("Haiku 5.5", 0.04, "880K")].into_iter()
            .map(|(n, share, t)| ModelShare { name: n.into(), share, text: t.into() }).collect()),
        pace: vec![("claude".into(), TextTile {
            label: ("이 속도라면".into(), "소진 예상".into()),
            value: ("17:40에 소진".into(), "17:40".into()),
            note: ("Claude 5시간".into(), "Claude".into()),
        })],
        tokens: TextTile {
            label: ("오늘 토큰".into(), "오늘 토큰".into()),
            value: ("4.2M".into(), "4.2M".into()),
            note: ("어제보다 12% 적음".into(), "어제 4.8M".into()),
        },
        toast: Some(ToastText {
            ai: "claude".into(),
            title: "Claude 5시간 한도 82% 사용".into(),
            body: "4시간 12분 뒤에 초기화됩니다".into(),
        }),
        words: Words::default(),
    }
}

fn paint(cfg: &SlimeConfig) -> Paint<'_> {
    Paint {
        cfg,
        words: &NO_WORDS,
        fill: BarFillMode::Used,
        look: Look::Solid,
        view: View::Glance,
        hover: None,
        wide_tools: false,
        head: (f64::INFINITY, false),
        chart_nav: false,
        edit: None,
    }
}

fn item(kind: ItemKind, w: f64, h: f64, cw: i32, ch: i32) -> Item {
    Item {
        kind,
        cw,
        ch,
        x: 0.0,
        y: 0.0,
        w,
        h,
    }
}
fn widget(t: Widget, w: f64, h: f64, cw: i32, ch: i32) -> Item {
    item(
        ItemKind::Widget {
            t,
            ai: if t == Widget::Ring {
                "claude".into()
            } else {
                String::new()
            },
            index: 0,
        },
        w,
        h,
        cw,
        ch,
    )
}
fn dimensions(size: RingSize) -> (f64, f64, f64) {
    match size {
        RingSize::M => (76.0, 80.0, 54.0),
        RingSize::S => (64.0, 68.0, 44.0),
        RingSize::Xs => (56.0, 56.0, 36.0),
    }
}

#[test]
fn 가운데_글자는_모든_크기와_겹수에서_안쪽_원_안에_있다() {
    for size in [RingSize::M, RingSize::S, RingSize::Xs] {
        for center in [Center::Num, Center::Time, Center::None] {
            for rings in [Rings::FiveHour, Rings::Both, Rings::All] {
                let cfg = SlimeConfig {
                    ring_size: size,
                    center,
                    rings,
                    rtrack: false,
                    warn: false,
                    color: "#ff0000".into(),
                    sub_mode: SubMode::Same,
                    under: Under::Name,
                    ..Default::default()
                };
                let (w, h, base) = dimensions(size);
                let sz = base;
                let it = widget(Widget::Ring, w, h, 1, 1);
                let d = SlimeData {
                    ais: vec![ai()],
                    ..Default::default()
                };
                let pm = render_item(&it, &d, &paint(&cfg), 2.0);
                let mut whites = 0;
                // 빨간 고리와 흰 글자를 픽셀로 구분한다.
                let mut inner = f64::INFINITY;
                let mut max_text = 0.0f64;
                for (i, p) in pm
                    .pixels()
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| p.alpha() > 20)
                {
                    let (x, y) = (
                        i as f64 % pm.width() as f64 / 2.0 + 0.25,
                        (i / pm.width() as usize) as f64 / 2.0 + 0.25,
                    );
                    let center_y = (h - 16.0 - if size == RingSize::M { 4.0 } else { 2.0 }) / 2.0;
                    if y >= center_y + sz / 2.0 + 0.5 {
                        continue;
                    }
                    let r = (x - w / 2.0)
                        .hypot(y - (h - 16.0 - if size == RingSize::M { 4.0 } else { 2.0 }) / 2.0);
                    if p.green() > 0 && p.green() == p.red() {
                        whites += 1;
                        max_text = max_text.max(r);
                    } else if p.red() > 0 && p.green() == 0 {
                        inner = inner.min(r);
                    }
                }
                if center == Center::None {
                    assert_eq!(whites, 0);
                } else {
                    assert!(
                        whites > 0,
                        "글꼴이나 글자가 없음: {size:?} {center:?} {rings:?}"
                    );
                    assert!(
                        max_text + 0.3 < inner,
                        "글자가 고리에 닿음: {size:?} {center:?} {rings:?}: {max_text} / {inner} (크기 {sz}/{base})"
                    );
                }
            }
        }
    }
}

#[test]
fn 작은_고리_가운데_글자는_12pt_이상이다() {
    let d = data();
    for size in [RingSize::S, RingSize::Xs] {
        for center in [Center::Num, Center::Time] {
            let (w, h, _) = dimensions(size);
            let cfg = SlimeConfig {
                ring_size: size,
                center,
                rings: Rings::All,
                rtrack: false,
                color: "#ff0000".into(),
                sub_mode: SubMode::Same,
                warn: false,
                ..Default::default()
            };
            let pm = render_item(&widget(Widget::Ring, w, h, 1, 1), &d, &paint(&cfg), 2.0);
            let (mut min_y, mut max_y) = (u32::MAX, 0);
            for (i, p) in pm.pixels().iter().enumerate() {
                let y = i as u32 / pm.width();
                // 이름 줄을 빼고 가운데 흰 글자만 잰다.
                if y < (h - 16.0) as u32 * 2
                    && p.alpha() > 30
                    && p.green() == p.red()
                    && p.green() > 0
                {
                    min_y = min_y.min(y);
                    max_y = max_y.max(y);
                }
            }
            assert!(
                max_y.saturating_sub(min_y) >= 14,
                "12pt보다 작은 글자: {size:?} {center:?}"
            );
        }
    }
}

#[test]
fn 이름은_칸_폭에_6pt를_더한_길이_안으로_줄인다() {
    for size in [RingSize::M, RingSize::S, RingSize::Xs] {
        let (w, _, _) = dimensions(size);
        for name in [
            "Claude",
            "아주 긴 한글 이름과 English 1234567890",
            "WWWWWWWWWWWWWWWWWWWW",
            "👩‍💻 한글 계정 이름",
        ] {
            let s = ellipsize(name, w + 6.0, 12.0, 500);
            let measured = text::measure(
                &[Span {
                    text: &s,
                    color: [1.0; 4],
                }],
                12.0,
                500,
                None,
            )
            .width as f64;
            assert!(measured <= w + 6.0);
            if name.contains("123456") {
                assert!(s.ends_with('…'));
            }
        }
    }
}

#[test]
fn 고리_선택과_색은_시안_순서를_따른다() {
    let mut a = ai();
    let mut cfg = SlimeConfig {
        rings: Rings::All,
        ring_color: RingColor::One,
        ..Default::default()
    };
    a.extra.push(a.extra[0].clone());
    let plan = ring_plan(&a, &cfg);
    assert_eq!(plan.main, Some(0));
    assert_eq!(
        plan.list.iter().map(|r| r.index).collect::<Vec<_>>(),
        vec![0, 1, 2]
    );
    assert_eq!(
        plan.list[1].color,
        [140.0 / 255.0, 140.0 / 255.0, 140.0 / 255.0, 1.0]
    );
    cfg.main_pos = MainPos::In;
    assert_eq!(
        ring_plan(&a, &cfg)
            .list
            .iter()
            .map(|r| r.index)
            .collect::<Vec<_>>(),
        vec![1, 2, 0]
    );
    cfg.ov = Overlap::Over;
    assert_eq!(ring_plan(&a, &cfg).list[0].index, 0);
    a.five = None;
    assert_eq!(ring_plan(&a, &cfg).main, Some(1));
    a.weekly = None;
    a.extra.clear();
    assert!(ring_plan(&a, &cfg).list.is_empty());
}

#[test]
fn hit는_단추_네_개와_틈을_구분한다() {
    let cfg = SlimeConfig::default();
    let it = widget(Widget::Tools, 76.0, 80.0, 1, 1);
    let mut p = paint(&cfg);
    for wide in [false, true] {
        p.wide_tools = wide;
        let actions = if wide {
            [
                Action::Refresh,
                Action::Analytics,
                Action::Lines,
                Action::Settings,
            ]
        } else {
            [
                Action::Detail,
                Action::Analytics,
                Action::Refresh,
                Action::Settings,
            ]
        };
        for (i, a) in actions.iter().enumerate() {
            assert_eq!(
                hit(
                    &it,
                    &p,
                    18.0 + (i % 2) as f64 * 40.0,
                    24.0 + (i / 2) as f64 * 32.0
                ),
                Some(HoverHit {
                    key: "tools:".into(),
                    action: Some(*a),
                    row: None,
                })
            );
        }
        assert_eq!(hit(&it, &p, 38.0, 40.0), None);
        assert_eq!(hit(&it, &p, -1.0, 24.0), None);
        assert_eq!(hit(&it, &p, 76.0, 24.0), None);
        assert_eq!(hit(&it, &p, f64::NAN, 24.0), None);
    }
    for w in [84.0, 149.0, 164.0, 216.0, 400.0] {
        let hd = item(ItemKind::Header, w, 28.0, 0, 0);
        assert_eq!(
            hit(&hd, &p, w - 14.0, 14.0).unwrap().action,
            Some(Action::Close)
        );
        assert_eq!(
            hit(&hd, &p, w - 42.0, 14.0).unwrap().action,
            Some(Action::Settings)
        );
        if w < 118.0 {
            p.view = View::Detail;
            assert_eq!(
                hit(&hd, &p, 14.0, 14.0).unwrap().action,
                Some(Action::Glance)
            );
            p.view = View::Glance;
        } else {
            assert_eq!(
                hit(&hd, &p, 14.0, 14.0).unwrap().action,
                Some(Action::Glance)
            );
            assert_eq!(
                hit(&hd, &p, 44.0, 14.0).unwrap().action,
                Some(Action::Simple)
            );
        }
    }
    let ring = widget(Widget::Ring, 76.0, 80.0, 1, 1);
    assert_eq!(
        hit(&ring, &p, 38.0, 40.0).unwrap().action,
        Some(Action::Detail)
    );
}

#[test]
fn 배율과_한도_끝값과_실패값을_모든_항목에서_그린다() {
    let mut d = data();
    let mut cfg = SlimeConfig::default();
    let items = vec![
        widget(Widget::Ring, 76.0, 80.0, 1, 1),
        widget(Widget::Ring, 160.0, 80.0, 2, 1),
        widget(Widget::Ring, 160.0, 168.0, 2, 2),
        widget(Widget::Chart, 160.0, 80.0, 2, 1),
        widget(Widget::Reset, 76.0, 80.0, 1, 1),
        widget(Widget::Pace, 160.0, 80.0, 2, 1),
        widget(Widget::Tokens, 76.0, 80.0, 1, 1),
        widget(Widget::Tools, 76.0, 80.0, 1, 1),
        item(ItemKind::Header, 311.5, 28.0, 0, 0),
        item(ItemKind::Detail, 400.0, 340.0, 0, 0),
        item(ItemKind::Detail, 240.0, 600.0, 0, 0),
        item(ItemKind::Toast, 316.0, 84.0, 0, 0),
    ];
    for used in [0.0, 100.0] {
        for failed in [false, true] {
            d.ais[0].failed = failed;
            d.ais[0].five.as_mut().unwrap().used = used;
            for look in [Look::Solid, Look::Glass, Look::Light] {
                for shape in [RingShape::Full, RingShape::Gauge, RingShape::Seg] {
                    cfg.shape = shape;
                    for scale in [1.0, 1.25, 2.0] {
                        let p = Paint {
                            look,
                            ..paint(&cfg)
                        };
                        for it in &items {
                            let pm = render_item(it, &d, &p, scale);
                            assert_eq!(
                                (pm.width(), pm.height()),
                                (
                                    (it.w * scale as f64).round() as u32,
                                    (it.h * scale as f64).round() as u32
                                )
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn 차트는_두_점부터_선을_그린다() {
    let mut d = data();
    let cfg = SlimeConfig::default();
    let p = paint(&cfg);
    let it = widget(Widget::Chart, 160.0, 80.0, 2, 1);
    d.trends[0].points.clear();
    let empty = render_item(&it, &d, &p, 1.0);
    d.trends[0].points.push((0.2, 20.0));
    assert_eq!(empty, render_item(&it, &d, &p, 1.0));
    d.trends[0].points.push((0.9, 80.0));
    assert_ne!(empty, render_item(&it, &d, &p, 1.0));
}

#[test]
fn 위젯은_넘겨_본_ai와_정해_둔_ai_차례로_보인다() {
    let mut d = data();
    let mut it = widget(Widget::Pace, 76.0, 80.0, 1, 1);
    let set = |it: &mut Item, id: &str| if let ItemKind::Widget { ai, .. } = &mut it.kind { *ai = id.into() };
    set(&mut it, "");
    assert_eq!(d.seen(&it).unwrap().id, "claude");
    set(&mut it, "codex");
    assert_eq!(d.seen(&it).unwrap().id, "codex");
    d.views.insert(it.key(), "grok".into());
    assert_eq!(d.seen(&it).unwrap().id, "grok");
    // 로그아웃한 AI를 정해 두었으면 자동으로 고른 AI를 보인다.
    d.views.clear();
    set(&mut it, "gone");
    assert_eq!(d.seen(&it).unwrap().id, "claude");
}

#[test]
fn 호버는_이름과_단추_배경을_바꾼다() {
    let cfg = SlimeConfig::default();
    let d = data();
    let mut p = paint(&cfg);
    for it in [
        widget(Widget::Ring, 76.0, 80.0, 1, 1),
        widget(Widget::Tools, 76.0, 80.0, 1, 1),
    ] {
        let before = render_item(&it, &d, &p, 1.0);
        p.hover = Some(HoverHit {
            key: it.key(),
            action: Some(Action::Detail),
            row: None,
        });
        assert_ne!(before, render_item(&it, &d, &p, 1.0));
        p.hover = None;
    }
}

fn composite(items: &[Item], data: &SlimeData, p: &Paint<'_>, w: f64, h: f64, bg: Rgba) -> Pixmap {
    let scale = 2.0;
    let mut pm = Pixmap::new((w * scale) as u32, (h * scale) as u32).unwrap();
    pm.fill(Color::from_rgba(bg[0] as f32, bg[1] as f32, bg[2] as f32, bg[3] as f32).unwrap());
    for it in items {
        let tile = render_item(it, data, p, scale as f32);
        pm.draw_pixmap(
            (it.x * scale).round() as i32,
            (it.y * scale).round() as i32,
            tile.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            None,
        );
    }
    pm
}

#[test]
fn 요청하면_확정_시안_미리보기를_png로_저장한다() {
    let Some(dir) = std::env::var_os("SLIME_DUMP") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    let d = data();
    let cfg = SlimeConfig {
        ring_color: RingColor::Ai,
        ..Default::default()
    };
    let layouts = Layouts::base(&d.ais.iter().map(|a| a.id.clone()).collect::<Vec<_>>());
    for (name, grid, header) in [
        ("horizontal", &layouts.h, true),
        ("vertical", &layouts.v, false),
    ] {
        let top = if header { 40.0 } else { 12.0 };
        let w = 28.0 + grid.c as f64 * 84.0 - 8.0;
        let h = top + grid.r as f64 * 88.0 - 8.0 + 12.0;
        let mut items = Vec::new();
        for (index, cell) in grid.w.iter().enumerate() {
            items.push(Item {
                kind: ItemKind::Widget {
                    t: cell.t,
                    ai: cell.ai.clone(),
                    index,
                },
                cw: cell.w,
                ch: cell.h,
                x: 14.0 + cell.x as f64 * 84.0,
                y: top + cell.y as f64 * 88.0,
                w: cell.w as f64 * 84.0 - 8.0,
                h: cell.h as f64 * 88.0 - 8.0,
            });
        }
        if header {
            items.push(Item {
                x: 12.0,
                y: 4.0,
                ..item(ItemKind::Header, w - 24.0, 28.0, 0, 0)
            });
        }
        for look in [Look::Solid, Look::Light] {
            let p = Paint {
                look,
                wide_tools: header,
                head: (f64::INFINITY, false),
                ..paint(&cfg)
            };
            let bg = if look == Look::Light {
                [0.88, 0.9, 0.93, 1.0]
            } else {
                [0.0, 0.0, 0.0, 1.0]
            };
            composite(&items, &d, &p, w, h, bg)
                .save_png(dir.join(format!(
                    "{name}-{}.png",
                    if look == Look::Light {
                        "light"
                    } else {
                        "solid"
                    }
                )))
                .unwrap();
        }
    }
    // 추이와 막대 위젯을 크기마다 늘어놓는다.
    for (name, size, cw, ch) in [("widgets-m", RingSize::M, 76.0, 80.0), ("widgets-xs", RingSize::Xs, 56.0, 56.0)] {
        let cfg = SlimeConfig { ring_size: size, ..cfg.clone() };
        let mut d = d.clone();
        for (i, (id, off)) in [("gemini", 20.0), ("codex", 45.0), ("grok", 70.0)].into_iter().enumerate() {
            let mut t = d.trends[0].clone();
            t.ai = id.into();
            t.points.iter_mut().for_each(|p| p.1 = (p.1 * 0.5 + off).min(100.0));
            d.trends.push(t);
            d.ais[i + 1].five.as_mut().unwrap().used = off + 19.0;
        }
        let mut items = Vec::new();
        for (row, t) in [Widget::Chart, Widget::Percent, Widget::Trend, Widget::Trends, Widget::Bars, Widget::Pace].into_iter().enumerate() {
            let mut x = 8.0;
            for (c, r) in [(1, 1), (2, 1), (3, 1), (2, 2), (3, 2), (4, 3)] {
                if t == Widget::Pace && r > 2 { continue; }
                let (w, h) = (c as f64 * (cw + 8.0) - 8.0, r as f64 * (ch + 8.0) - 8.0);
                items.push(Item { x, y: 8.0 + row as f64 * (ch + 8.0) * 3.0, ..widget(t, w, h, c, r) });
                x += w + 8.0;
            }
        }
        let p = Paint { chart_nav: true, ..paint(&cfg) };
        composite(&items, &d, &p, 15.0 * (cw + 8.0) + 8.0, 18.0 * (ch + 8.0), [0.0, 0.0, 0.0, 1.0]).save_png(dir.join(format!("{name}.png"))).unwrap();
        let mut items = Vec::new();
        for (row, t) in [Widget::Reset, Widget::Limits, Widget::Week, Widget::Days, Widget::Heat, Widget::Resets, Widget::TokenDays, Widget::Models, Widget::Detail, Widget::Simple].into_iter().enumerate() {
            let mut x = 8.0;
            for (c, r) in [(1, 1), (2, 1), (3, 1), (2, 2), (3, 2), (4, 3)] {
                if t == Widget::Reset && r > 2 { continue; }
                let (w, h) = (c as f64 * (cw + 8.0) - 8.0, r as f64 * (ch + 8.0) - 8.0);
                items.push(Item { x, y: 8.0 + row as f64 * (ch + 8.0) * 3.0, ..widget(t, w, h, c, r) });
                x += w + 8.0;
            }
        }
        composite(&items, &d, &p, 15.0 * (cw + 8.0) + 8.0, 30.0 * (ch + 8.0), [0.0, 0.0, 0.0, 1.0]).save_png(dir.join(format!("{name}-new.png"))).unwrap();
    }
    for (name, kind, w, h) in [
        ("detail", ItemKind::Detail, 400.0, 340.0),
        ("detail-vertical", ItemKind::Detail, 240.0, 600.0),
        ("simple", ItemKind::Simple, 224.0, 36.0),
        ("toast", ItemKind::Toast, 316.0, 84.0),
    ] {
        let mut items = vec![item(kind, w, h, 0, 0)];
        if name.starts_with("detail") {
            items.push(Item {
                x: 12.0,
                y: 4.0,
                ..item(ItemKind::Header, w - 24.0, 28.0, 0, 0)
            });
        }
        composite(
            &items,
            &d,
            &Paint {
                view: if name.starts_with("detail") { View::Detail } else { View::Glance },
                ..paint(&cfg)
            },
            w,
            h,
            [0.0, 0.0, 0.0, 1.0],
        )
        .save_png(dir.join(format!("{name}.png")))
        .unwrap();
    }
}

#[test]
fn 남은_양과_쓴_양은_같은_기존_변환을_쓴다() {
    let cfg = SlimeConfig {
        warn: false,
        ..Default::default()
    };
    let it = widget(Widget::Ring, 76.0, 80.0, 1, 1);
    let mut d = data();
    for used in [0.0, 38.0, 100.0] {
        d.ais[0].five.as_mut().unwrap().used = used;
        d.ais[0].weekly.as_mut().unwrap().used = used;
        let remain = render_item(
            &it,
            &d,
            &Paint {
                fill: BarFillMode::Remaining,
                ..paint(&cfg)
            },
            1.25,
        );
        d.ais[0].five.as_mut().unwrap().used = 100.0 - used;
        d.ais[0].weekly.as_mut().unwrap().used = 100.0 - used;
        assert_eq!(remain, render_item(&it, &d, &paint(&cfg), 1.25));
    }
}

#[test]
fn 겹침과_방향과_페이스_표시도_모든_크기에_들어간다() {
    let mut d = data();
    for size in [RingSize::M, RingSize::S, RingSize::Xs] {
        let (w, h, _) = dimensions(size);
        let it = widget(Widget::Ring, w, h, 1, 1);
        for ov in [Overlap::Sep, Overlap::Touch, Overlap::Over] {
            for dir in [Dir::Cw, Dir::Ccw] {
                for center in [Center::Time, Center::Num, Center::None] {
                    let cfg = SlimeConfig {
                        ring_size: size,
                        ov,
                        dir,
                        center,
                        pace: true,
                        rings: Rings::All,
                        main: MainRing::Weekly,
                        main_pos: MainPos::In,
                        ..Default::default()
                    };
                    let pm = render_item(&it, &d, &paint(&cfg), 1.0);
                    assert!(pm.pixels().iter().any(|p| p.alpha() > 0));
                }
            }
        }
    }
    d.ais[0].five = None;
    let cfg = SlimeConfig::default();
    assert!(
        render_item(
            &widget(Widget::Ring, 76.0, 80.0, 1, 1),
            &d,
            &paint(&cfg),
            1.0
        )
        .pixels()
        .iter()
        .any(|p| p.alpha() > 0)
    );
    d.ais[0].weekly = None;
    assert!(
        render_item(
            &widget(Widget::Ring, 76.0, 80.0, 1, 1),
            &SlimeData::default(),
            &paint(&cfg),
            1.0
        )
        .pixels()
        .iter()
        .all(|p| p.alpha() == 0)
    );
}

#[test]
fn 편집이_없으면_기존_바이트를_유지한다() {
    let cfg = SlimeConfig::default();
    let d = SlimeData::default();
    let mut hashes = Vec::new();
    for look in [Look::Solid, Look::Glass, Look::Light] {
        for t in [
            Widget::Ring,
            Widget::Chart,
            Widget::Reset,
            Widget::Pace,
            Widget::Tokens,
            Widget::Tools,
        ] {
            let pm = render_item(
                &widget(t, 76.0, 80.0, 1, 1),
                &d,
                &Paint {
                    look,
                    ..paint(&cfg)
                },
                1.0,
            );
            hashes.push(pm.data().iter().fold(0xcbf29ce484222325u64, |h, b| {
                (h ^ *b as u64).wrapping_mul(0x100000001b3)
            }));
        }
    }
    // 편집 구현 전 기록한 바이트 해시(단추 묶음은 톱니 도형과 고정 단추를 바꾸며 다시 기록). 글꼴 차이를 피하려고 자료 없는 판과 아이콘을 쓴다.
    assert_eq!(
        hashes,
        vec![
            429418067236228901,
            11899172563867165585,
            11899172563867165585,
            11899172563867165585,
            11899172563867165585,
            8450168965098205300,
            429418067236228901,
            9215589194601599451,
            9215589194601599451,
            9215589194601599451,
            9215589194601599451,
            16846695862171023397,
            429418067236228901,
            8800193159963890737,
            8800193159963890737,
            8800193159963890737,
            8800193159963890737,
            16360944830739994785,
        ]
    );
}

#[test]
fn 편집_손잡이의_그림과_판정은_작은_상자에서도_일치한다() {
    let cfg = SlimeConfig {
        ring_size: RingSize::Xs,
        ..Default::default()
    };
    let d = SlimeData::default();
    for look in [Look::Solid, Look::Glass, Look::Light] {
        for t in [
            Widget::Ring,
            Widget::Chart,
            Widget::Reset,
            Widget::Pace,
            Widget::Tokens,
            Widget::Tools,
        ] {
            let it = widget(t, 56.0, 56.0, 1, 1);
            let p = Paint {
                look,
                edit: Some(EditPaint {
                    selected: None,
                    dragging: None,
                }),
                ..paint(&cfg)
            };
            for scale in [0.5, 1.0, 1.25, 2.0] {
                let pm = render_item(&it, &d, &p, scale);
                let pixel = |x: f64, y: f64| {
                    pm.pixel((x * scale as f64) as u32, (y * scale as f64) as u32)
                        .unwrap()
                };
                assert_eq!(edit_hit(&it, 44.0, 12.0), Some(EditHit::Remove));
                assert!(
                    pixel(39.0, 12.0).red() > 200,
                    "흰 삭제 원: {look:?} {t:?} {scale}"
                );
                let cross = pixel(44.0, 12.0);
                assert!(cross.red() < 180 && cross.green() < 180 && cross.blue() < 180);
                assert_eq!(edit_hit(&it, 32.0, 23.99), Some(EditHit::Remove));
                assert_eq!(edit_hit(&it, 32.0, 24.0), Some(EditHit::Body));
                assert_eq!(edit_hit(&it, 31.99, 12.0), Some(EditHit::Body));
                assert_eq!(edit_hit(&it, 44.0, 31.99), Some(EditHit::Body));
                if t == Widget::Tools {
                    assert_eq!(edit_hit(&it, 44.0, 44.0), Some(EditHit::Body));
                } else {
                    assert_eq!(edit_hit(&it, 44.0, 32.0), Some(EditHit::Resize));
                    assert_eq!(edit_hit(&it, 44.0, 44.0), Some(EditHit::Resize));
                    assert_eq!(edit_hit(&it, 48.0, 42.0), Some(EditHit::Resize));
                    let handle = pixel(48.0, 42.0);
                    if look == Look::Light {
                        assert!(handle.red() < 100);
                    } else {
                        assert!(
                            handle.red() > if scale < 1.0 { 100 } else { 200 },
                            "손잡이 선: {look:?} {t:?} {scale} {handle:?}"
                        );
                    }
                }
                for (x, y) in [
                    (-1.0, 0.0),
                    (56.0, 0.0),
                    (0.0, 56.0),
                    (f64::NAN, 2.0),
                    (1.0, f64::INFINITY),
                ] {
                    assert_eq!(edit_hit(&it, x, y), None);
                }
            }
        }
    }
    // 48pt보다 작은 판에서도 삭제와 크기 영역은 맞닿기만 한다.
    let tiny = widget(Widget::Chart, 20.0, 30.0, 1, 1);
    assert_eq!(edit_hit(&tiny, 10.0, 14.99), Some(EditHit::Remove));
    assert_eq!(edit_hit(&tiny, 10.0, 15.0), Some(EditHit::Resize));
    for kind in [ItemKind::Header, ItemKind::Detail, ItemKind::Toast] {
        assert_eq!(edit_hit(&item(kind, 56.0, 56.0, 0, 0), 44.0, 12.0), None);
    }
}

#[test]
fn 편집은_선택과_끌기와_빈_고리를_그리고_호버를_억제한다() {
    let cfg = SlimeConfig::default();
    let mut d = data();
    for look in [Look::Solid, Look::Glass, Look::Light] {
        let mut p = Paint {
            look,
            edit: Some(EditPaint {
                selected: None,
                dragging: None,
            }),
            ..paint(&cfg)
        };
        for it in [
            widget(Widget::Ring, 56.0, 56.0, 1, 1),
            widget(Widget::Tools, 56.0, 56.0, 1, 1),
        ] {
            let plain = render_item(&it, &d, &p, 1.0);
            p.hover = Some(HoverHit {
                key: it.key(),
                action: Some(Action::Detail),
                row: None,
            });
            assert_eq!(plain.data(), render_item(&it, &d, &p, 1.0).data());
            p.hover = None;
            p.edit.as_mut().unwrap().selected = Some(it.key());
            let selected = render_item(&it, &d, &p, 1.0);
            assert_ne!(plain, selected);
            let edge = selected.pixel(0, 28).unwrap();
            assert_eq!(edge.alpha(), 255);
            assert_eq!(edge.red(), if look == Look::Light { 0 } else { 255 });
            p.edit.as_mut().unwrap().selected = None;
            p.edit.as_mut().unwrap().dragging = Some(it.key());
            let dragged = render_item(&it, &d, &p, 1.0);
            assert_ne!(plain, dragged);
            p.edit.as_mut().unwrap().dragging = None;
        }
        let hd = item(ItemKind::Header, 300.0, 28.0, 0, 0);
        let before = render_item(&hd, &d, &p, 1.0);
        p.edit = None;
        assert_eq!(before, render_item(&hd, &d, &p, 1.0));
    }
    d.ais.clear();
    let it = widget(Widget::Ring, 56.0, 56.0, 1, 1);
    let mut p = paint(&cfg);
    assert!(
        render_item(&it, &d, &p, 1.0)
            .pixels()
            .iter()
            .all(|p| p.alpha() == 0)
    );
    p.edit = Some(EditPaint {
        selected: None,
        dragging: None,
    });
    let missing = render_item(&it, &d, &p, 1.0);
    assert!(missing.pixel(4, 28).unwrap().alpha() > 0);
    let mut no_id = it.clone();
    if let ItemKind::Widget { ai, .. } = &mut no_id.kind {
        ai.clear();
    }
    assert_ne!(missing, render_item(&no_id, &d, &p, 1.0));
}

#[test]
fn 놓을_자리는_배율과_허용_상태에_맞는_둥근_판이다() {
    for scale in [0.5, 1.0, 1.25, 2.0] {
        for look in [Look::Solid, Look::Glass, Look::Light] {
            for ok in [false, true] {
                let pm = render_drop(56.0, 56.0, ok, look, scale);
                let size = (56.0 * scale).round() as u32;
                assert_eq!((pm.width(), pm.height()), (size, size));
                assert_eq!(pm.pixel(0, 0).unwrap().alpha(), 0);
                let center = pm.pixel(size / 2, size / 2).unwrap();
                assert_eq!(
                    center.alpha(),
                    if !ok {
                        84
                    } else if look == Look::Light {
                        31
                    } else {
                        51
                    }
                );
                if !ok {
                    assert!(center.red() > center.green() && center.green() > center.blue());
                } else if look == Look::Light {
                    assert_eq!(center.red(), 0);
                } else {
                    assert_eq!(center.red(), center.alpha());
                }
            }
        }
    }
}

#[test]
fn 추이_화살표는_넓은_칸과_좁은_칸에서_눌린다() {
    let cfg = SlimeConfig::default();
    let mut p = paint(&cfg);
    for (w, cw) in [(160.0, 2), (76.0, 1)] {
        let it = widget(Widget::Chart, w, 80.0, cw, 1);
        p.chart_nav = false;
        assert_eq!(hit(&it, &p, w - 16.0, 50.0), None);
        p.chart_nav = true;
        // AI 이름이 있는 제목 줄에 나란히 있다.
        let y = 16.0;
        let prev = if cw > 1 { w - 40.0 } else { 14.0 };
        assert_eq!(hit(&it, &p, prev, y).unwrap().action, Some(Action::ChartPrev));
        assert_eq!(hit(&it, &p, w - 14.0, y).unwrap().action, Some(Action::ChartNext));
        // 화살표가 아닌 곳은 누를 일이 없다.
        assert_eq!(hit(&it, &p, w / 2.0, 34.0).unwrap().action, None);
    }
}

#[test]
fn 자세히_보기는_고른_방식대로_색을_칠한다() {
    let d = data();
    let it = item(ItemKind::Detail, 300.0, 320.0, 0, 0);
    let shot = |cfg: &SlimeConfig| render_item(&it, &d, &paint(cfg), 1.0);
    let has = |pm: &Pixmap, c: [u8; 3]| {
        pm.pixels().iter().any(|p| p.alpha() == 255 && [p.red(), p.green(), p.blue()] == c)
    };
    let mut cfg = SlimeConfig {
        ring_color: RingColor::One,
        ..Default::default()
    };
    let one = shot(&cfg);
    cfg.ai_colors.insert("claude".into(), "#123456".into());
    cfg.detail_color = DetailColor::Ai;
    let ai = shot(&cfg);
    assert_ne!(one, ai);
    assert!(has(&ai, [0x12, 0x34, 0x56]));
    cfg.detail_color = DetailColor::Item;
    cfg.item_colors = vec!["#102030".into(), "#405060".into()];
    let items = shot(&cfg);
    assert!(has(&items, [0x10, 0x20, 0x30]) && has(&items, [0x40, 0x50, 0x60]));
    assert!(!has(&items, [0x12, 0x34, 0x56]));
    cfg.item_colors.clear();
    assert!(has(&shot(&cfg), [0x12, 0x34, 0x56]));
    cfg.detail_color = DetailColor::Sub;
    assert!(has(&shot(&cfg), [26, 51, 230]));
}

#[test]
fn 추가_계정은_서비스의_색을_따르고_따로_고를_수도_있다() {
    let mut d = data();
    d.ais.truncate(1);
    d.ais[0].id = "claude-2".into();
    let it = item(ItemKind::Detail, 300.0, 200.0, 0, 0);
    let mut cfg = SlimeConfig::default();
    cfg.ai_colors.insert("claude".into(), "#123456".into());
    let service = render_item(&it, &d, &paint(&cfg), 1.0);
    cfg.ai_colors.insert("claude-2".into(), "#654321".into());
    let own = render_item(&it, &d, &paint(&cfg), 1.0);
    assert_ne!(service, own);
}

#[test]
fn 색을_통일하면_마우스를_댄_곳만_제_색으로_켜진다() {
    let d = data();
    let mut cfg = SlimeConfig {
        ring_color: RingColor::One,
        ..Default::default()
    };
    let has = |pm: &Pixmap, c: [u8; 3]| {
        pm.pixels().iter().any(|p| p.alpha() == 255 && [p.red(), p.green(), p.blue()] == c)
    };
    let (claude, gemini) = ([217, 120, 87], [66, 133, 245]);
    let tile = widget(Widget::Ring, 76.0, 80.0, 1, 1);
    let detail = item(ItemKind::Detail, 300.0, 400.0, 0, 0);
    let shot = |cfg: &SlimeConfig, it: &Item, hover| render_item(it, &d, &Paint { hover, ..paint(cfg) }, 1.0);
    let over = hit(&tile, &paint(&cfg), 30.0, 30.0);
    assert!(!has(&shot(&cfg, &tile, None), claude));
    assert!(has(&shot(&cfg, &tile, over.clone()), claude));
    // 오른쪽 칸(Gemini)에 대면 Gemini만 켜진다.
    let row = detail_hit(&detail, &d, &cfg, 200.0, 60.0);
    assert_eq!(row.as_ref().unwrap().row, Some(1));
    let lit = shot(&cfg, &detail, row.clone());
    assert!(has(&lit, gemini) && !has(&lit, claude));
    assert!(detail_hit(&detail, &d, &cfg, 200.0, 20.0).is_none());
    cfg.hover_color = false;
    assert!(!has(&shot(&cfg, &tile, over), claude));
    assert!(detail_hit(&detail, &d, &cfg, 200.0, 60.0).is_none());
    // AI마다 색이 다르면 다시 그릴 것이 없다.
    assert!(detail_hit(&detail, &d, &SlimeConfig::default(), 200.0, 60.0).is_none());
}

#[test]
fn 메인_색을_끄면_흰색_계열만_남고_경고_색은_따로다() {
    let d = data();
    let colored = |pm: &Pixmap| {
        pm.pixels().iter().any(|p| p.red().max(p.green()).max(p.blue()) - p.red().min(p.green()).min(p.blue()) > 24)
    };
    for detail_color in [DetailColor::Ring, DetailColor::Ai, DetailColor::Shade, DetailColor::Item, DetailColor::Sub] {
        let on = SlimeConfig { detail_color, warn: false, ..Default::default() };
        let off = SlimeConfig { main_color: false, ..on.clone() };
        for it in [widget(Widget::Ring, 76.0, 80.0, 1, 1), widget(Widget::Chart, 160.0, 80.0, 2, 1), item(ItemKind::Detail, 400.0, 400.0, 0, 0)] {
            assert!(colored(&render_item(&it, &d, &paint(&on), 1.0)));
            assert!(!colored(&render_item(&it, &d, &paint(&off), 1.0)));
        }
        // 마우스를 대면 그 AI만 제 색으로 켜진다.
        let row = detail_hit(&item(ItemKind::Detail, 400.0, 400.0, 0, 0), &d, &off, 20.0, 60.0);
        assert!(row.is_some());
    }
    let mut hot = data();
    hot.ais[0].five.as_mut().unwrap().used = 95.0;
    let cfg = SlimeConfig { main_color: false, ..Default::default() };
    assert!(colored(&render_item(&widget(Widget::Ring, 76.0, 80.0, 1, 1), &hot, &paint(&cfg), 1.0)));
}

#[test]
fn 새_위젯은_자료가_없어도_모든_크기에서_그려진다() {
    let full = data();
    let empty = SlimeData { ais: full.ais.clone(), ..Default::default() };
    for size in [RingSize::M, RingSize::S, RingSize::Xs] {
        let cfg = SlimeConfig { ring_size: size, ..Default::default() };
        for t in [Widget::Reset, Widget::Limits, Widget::Week, Widget::Days, Widget::Heat, Widget::Resets, Widget::TokenDays, Widget::Models, Widget::Detail, Widget::Simple] {
            for (c, r) in [(1, 1), (2, 1), (6, 3)] {
                let it = widget(t, c as f64 * 64.0 - 8.0, r as f64 * 64.0 - 8.0, c, r);
                let a = render_item(&it, &full, &paint(&cfg), 1.0);
                let b = render_item(&it, &empty, &paint(&cfg), 1.0);
                assert!(a.pixels().iter().any(|p| p.alpha() > 0), "{t:?}");
                if !matches!(t, Widget::Limits | Widget::Week | Widget::Resets | Widget::Detail | Widget::Simple) { assert_ne!(a.data(), b.data(), "{t:?}"); }
            }
        }
    }
}

#[test]
fn 단추_모양은_폭이_아니라_설정을_따른다() {
    // 단추마다 (하는 일, 폭)을 왼쪽부터 읽는다.
    let read = |cfg: &SlimeConfig, w: f64, view: View| {
        let p = Paint { view, ..paint(cfg) };
        let hd = item(ItemKind::Header, w, 28.0, 0, 0);
        let mut out: Vec<(Action, f64)> = vec![];
        for x in 0..w as i32 {
            let Some(a) = hit(&hd, &p, x as f64 + 0.5, 14.0).and_then(|h| h.action) else { continue };
            match out.last_mut() { Some(l) if l.0 == a => l.1 += 1.0, _ => out.push((a, 1.0)) }
        }
        out
    };
    let mut cfg = SlimeConfig::default();
    let names = |v: &[(Action, f64)]| v.iter().map(|b| b.0).collect::<Vec<_>>();
    let all = [Action::Glance, Action::Simple, Action::Detail, Action::Settings, Action::Close];
    // 세로의 한눈에(162)와 자세히(214), 가로(374) 모두 같은 아이콘 다섯 개. 좁으면 폭만 줄어든다.
    for w in [122.0, 162.0, 214.0, 374.0] {
        for view in [View::Glance, View::Detail, View::Simple] {
            let got = read(&cfg, w, view);
            assert_eq!(names(&got), all, "{w}");
            assert!(got.iter().all(|b| if w > 148.0 { b.1 == 28.0 } else { b.1 >= 22.0 }));
        }
    }
    cfg.head_btn = BtnLook::Text;
    assert_eq!(names(&read(&cfg, 374.0, View::Glance)), all);
    // Windows는 한글 글꼴이 넓어 세로의 자세히(214)에 탭 셋이 다 들어가지 않으면 단추 하나로 넘긴다.
    let got = names(&read(&cfg, 214.0, View::Glance));
    assert!(got == all || cfg!(windows) && got == [Action::Simple, Action::Settings, Action::Close], "{got:?}");
    for (view, next) in [(View::Glance, Action::Simple), (View::Simple, Action::Detail), (View::Detail, Action::Glance)] {
        assert_eq!(names(&read(&cfg, 162.0, view)), [next, Action::Settings, Action::Close]);
    }
    assert!(read(&cfg, 162.0, View::Glance)[0].1 > 28.0);
    cfg.tool_btn = BtnLook::Text;
    let it = widget(Widget::Tools, 76.0, 80.0, 1, 1);
    let p = paint(&cfg);
    let got: Vec<_> = [10.0, 30.0, 50.0, 70.0].map(|y| hit(&it, &p, 38.0, y).unwrap().action.unwrap()).into();
    assert_eq!(got, [Action::Detail, Action::Analytics, Action::Refresh, Action::Settings]);
}

#[test]
fn 아이콘만_있는_단추에만_이름표_자리가_있다() {
    let head = Item { kind: ItemKind::Header, x: 0.0, y: 0.0, w: 300.0, h: 28.0, cw: 1, ch: 1 };
    for (look, icons) in [(BtnLook::Icon, true), (BtnLook::Text, false)] {
        let cfg = SlimeConfig { head_btn: look, ..Default::default() };
        let p = paint(&cfg);
        for a in [Action::Glance, Action::Simple, Action::Detail, Action::Settings, Action::Close] {
            assert_eq!(icon_button(&head, &p, a).is_some(), icons, "{a:?}");
        }
    }
    for a in [Action::Refresh, Action::Analytics, Action::Lines, Action::ChartPrev, Action::ChartNext] { assert!(!NO_WORDS.action(a).is_empty()); }
}

#[test]
fn 세_보기의_머리줄_단추는_폭이_달라도_같은_자리다() {
    use um_render::slime::{Action, button_at};
    for look in [BtnLook::Icon, BtnLook::Text] {
        let cfg = SlimeConfig { head_btn: look, ..SlimeConfig::default() };
        for right in [false, true] {
            for min in [122.0, 148.0, 200.0, 330.0] {
                let mut p = paint(&cfg);
                p.head = (min, right);
                for a in [Action::Glance, Action::Simple, Action::Detail] {
                    // 글자 단추 셋이 다 들어가지 않는 폭은 단추 하나로 차례로 넘긴다.
                    let x = |w: f64| button_at(&item(ItemKind::Header, w, 28.0, 0, 0), &p, a).unwrap().0 - if right { w } else { 0.0 };
                    if look == BtnLook::Text && min < 300.0 { continue; }
                    for w in [min + 40.0, min + 250.0] {
                        assert!((x(w) - x(min)).abs() < 0.01, "{look:?} {right} {min} {w} {a:?}: {} {}", x(min), x(w));
                    }
                }
            }
        }
    }
}

#[test]
fn 자세히와_간단히는_고른_것만_고른_차례로_그리고_한눈에_항목은_그대로다() {
    let full = data();
    let pick = vec![full.ais[2].clone(), full.ais[0].clone()];
    let only = SlimeData { ais: pick.clone(), ..data() };
    let chosen = SlimeData { detail: Some(pick.clone()), simple: Some(pick), ..data() };
    for cols in 0..=3 {
        let mut cfg = SlimeConfig::default();
        (cfg.detail_view.cols, cfg.simple_view.cols) = (cols, cols);
        for it in [item(ItemKind::Detail, 400.0, 340.0, 0, 0), item(ItemKind::Detail, 604.0, 340.0, 0, 0), item(ItemKind::Simple, 224.0, 80.0, 0, 0)] {
            let got = render_item(&it, &chosen, &paint(&cfg), 1.0);
            assert_eq!(got, render_item(&it, &only, &paint(&cfg), 1.0), "{:?} {cols}", it.kind);
            assert_ne!(got, render_item(&it, &full, &paint(&cfg), 1.0), "{:?} {cols}", it.kind);
        }
        let it = widget(Widget::Simple, 244.0, 80.0, 3, 1);
        assert_eq!(render_item(&it, &chosen, &paint(&cfg), 1.0), render_item(&it, &full, &paint(&SlimeConfig::default()), 1.0));
    }
}

#[test]
fn 고른_것이_모두_로그아웃돼_있으면_안내를_보인다() {
    let mut d = data();
    (d.detail, d.simple, d.words.no_data) = (Some(vec![]), Some(vec![]), "기록 없음".into());
    let cfg = SlimeConfig::default();
    for it in [item(ItemKind::Detail, 400.0, 118.0, 0, 0), item(ItemKind::Simple, 172.0, 36.0, 0, 0)] {
        assert!(render_item(&it, &d, &paint(&cfg), 1.0).pixels().iter().any(|p| p.alpha() > 0), "{:?}", it.kind);
    }
}

fn text_ais<'a>(a: &'a AiData, lit: bool) -> Vec<TextAi<'a>> {
    let rows = a.items.iter().map(|limit| TextRow { limit, at: "1/5 12:00".into(), dot: false, lit }).collect();
    vec![TextAi { ai: a, rows, pace: None, note: String::new(), lit: false }]
}

#[test]
fn 글자_카드는_줄_수대로_자라고_안쪽_여백을_지킨다() {
    let cfg = SlimeConfig::default();
    let (p, a) = (paint(&cfg), ai());
    let (one, w, h) = text_card(&text_ais(&a, false), true, "", &p, 2.0);
    // 이름 24 + 한도 세 줄 60 + 위아래 여백 24.
    assert_eq!(h, 108.0);
    assert_eq!((one.width(), one.height()), ((w * 2.0).round() as u32, 216));
    for (i, px) in one.pixels().iter().enumerate() {
        let x = i as u32 % one.width();
        if !(30..one.width() - 30).contains(&x) { assert_eq!(px.alpha(), 0, "여백에 글자가 있음 x={x}"); }
    }
    let mut two = text_ais(&a, false);
    two.extend(text_ais(&a, false));
    two[1].pace = Some(("2시간 뒤".into(), true));
    assert_eq!(text_card(&two, true, "", &p, 1.0).2, 108.0 + 12.0 + 84.0 + 20.0);
}

#[test]
fn 글자_카드에서_끈_열은_자리도_없앤다() {
    let cfg = SlimeConfig::default();
    let (p, mut a) = (paint(&cfg), ai());
    a.name = "Claude".into();
    a.items[2].label = "아주 길어서 카드 너비를 정하는 한도 이름입니다".into();
    let full = text_card(&text_ais(&a, false), true, "", &p, 1.0).1;
    let no_time = text_card(&text_ais(&a, false), false, "", &p, 1.0).1;
    assert!(no_time < full, "{no_time} {full}");
    let mut bare = text_ais(&a, false);
    for r in &mut bare[0].rows { r.at.clear(); }
    assert!(text_card(&bare, false, "", &p, 1.0).1 < no_time);
}

#[test]
fn 글자_카드의_강조는_크기를_바꾸지_않는다() {
    let cfg = SlimeConfig::default();
    let (p, a) = (paint(&cfg), ai());
    let (off, w0, h0) = text_card(&text_ais(&a, false), true, "", &p, 1.0);
    let (on, w1, h1) = text_card(&text_ais(&a, true), true, "", &p, 1.0);
    assert_eq!((w0, h0), (w1, h1));
    assert_ne!(off, on);
    let (empty, _, h) = text_card(&[], true, "로그인된 AI 없음", &p, 1.0);
    assert_eq!(h, 44.0);
    assert!(empty.pixels().iter().any(|p| p.alpha() > 0));
}

#[test]
fn 간단히와_자세히의_떼어_놓은_칸은_내용과_빼기_단추를_함께_그린다() {
    let cfg = SlimeConfig::default();
    let d = data();
    for (view, w, h) in [(View::Simple, 54.0, 42.0), (View::Detail, 200.0, 133.0)] {
        let it = item(ItemKind::Part { ai: d.ais[0].id.clone(), index: 0 }, w, h, 0, 0);
        let mut p = Paint { view, edit: Some(EditPaint { selected: None, dragging: None }), ..paint(&cfg) };
        let plain = render_item(&it, &d, &p, 2.0);
        let other = item(ItemKind::Part { ai: "없음".into(), index: 0 }, w, h, 0, 0);
        assert_ne!(plain, render_item(&other, &d, &p, 2.0), "{view:?}");
        p.edit.as_mut().unwrap().selected = Some(it.key());
        assert_ne!(plain, render_item(&it, &d, &p, 2.0), "{view:?}");
        assert_eq!(edit_hit(&it, w - 5.0, 5.0), Some(EditHit::Remove));
        assert_eq!(edit_hit(&it, w - 5.0, h - 5.0), Some(EditHit::Body));
        if let Ok(dir) = std::env::var("UM_PART_PNG") { plain.save_png(format!("{dir}/part-{view:?}.png")).unwrap(); }
    }
}
