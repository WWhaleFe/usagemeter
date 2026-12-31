use serde_json::{Value, json};
use um_core::slime::{
    config::*,
    layout::*,
    motion::{Motion, Phase, Spring, rim},
    track::{Mods, Tracker},
};
fn fixture() -> Value {
    serde_json::from_str(include_str!("data/slime_ref.json")).unwrap()
}
fn layouts() -> Layouts {
    Layouts::base(&[
        "claude".into(),
        "gemini".into(),
        "codex".into(),
        "grok".into(),
    ])
}
fn env(c: &Value) -> Env {
    let os = c["os"].as_str().unwrap();
    Env {
        w: c["w"].as_f64().unwrap(),
        h: c["h"].as_f64().unwrap(),
        menu_h: if os == "win" { 0. } else { 32. },
        task_h: if os == "win" { 44. } else { 0. },
        windows: os == "win",
        notch: (os == "notch").then_some((186., 32.)),
        island: os == "island",
        hot: [false; 4],
        off: [false; 8],
        dock: c.get("dock").map(|r| {
            let p = match c["ds"].as_str().unwrap() {
                "bottom" => Place::B,
                "left" => Place::L,
                _ => Place::R,
            };
            (p, serde_json::from_value(r.clone()).unwrap())
        }),
    }
}
fn target(c: &Value) -> Target {
    let g = &c["tg"];
    Target {
        p: serde_json::from_value(g["p"].clone()).unwrap(),
        x: g["x"].as_f64().unwrap(),
        y: g["y"].as_f64().unwrap(),
        free: g["free"].as_bool().unwrap_or(false),
        slide: g["slide"].as_bool().unwrap_or(false),
        key: false,
    }
}
/// 시안의 세로 상자에는 머리줄이 없었다.
fn config(c: &Value) -> SlimeConfig {
    let mut cfg: SlimeConfig = serde_json::from_value(c["cfg"].clone()).unwrap();
    cfg.header &= target(c).p.kind() != Kind::V;
    // 시안에서는 끈 꼭짓점에서 옆 변의 상자가 열렸다.
    cfg.corner_quiet = false;
    cfg
}
fn no_name(no: No) -> &'static str {
    match no {
        No::Notch => "노치",
        No::Island => "아일랜드",
        No::Dock => "Dock",
        No::Room => "자리 부족",
        No::Empty => "빈 상자",
    }
}
/// 머리줄은 둥근 모서리에 잘리지 않게 시안(12, 4)보다 안으로 들였다.
fn mock(i: &Item) -> Item {
    if i.kind != ItemKind::Header {
        return i.clone();
    }
    Item { x: 12., y: 4., w: i.w + (i.x - 12.) * 2., ..i.clone() }
}
/// 아래쪽 상자의 머리줄은 붙은 변 쪽에 있다. 비교할 때는 시안처럼 위로 되돌린다.
fn upright(l: &Layout) -> Vec<Item> {
    let foot = l.p.bottom() && l.items.iter().any(|i| i.kind == ItemKind::Header);
    l.items.iter().cloned().map(|mut i| {
        if foot { i.y = if i.kind == ItemKind::Header { 6. } else { i.y + HD + 4. - PT }; }
        i
    }).collect()
}
fn value(l: &Layout) -> Value {
    json!({"p":l.p,"k":l.k,"ell":l.ell,"a":l.a,"b":l.b,"ea":l.ea,"eb":l.eb,"fa":l.fa,"fb":l.fb,"s":l.s,"ox":l.ox,"oy":l.oy,"gap":l.gap,"isl":l.isl,"neck":l.neck,"wy":l.wy,"items":upright(l).iter().map(|i|{let i=&mock(i);let index=if let ItemKind::Widget{index,..}=&i.kind{Some(*index)}else{None};json!([i.key(),i.cw,i.ch,i.x,i.y,i.w,i.h,index])}).collect::<Vec<_>>()})
}
fn compare(a: &Value, b: &Value, path: &str, eps: f64) {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => assert!(
            (a.as_f64().unwrap() - b.as_f64().unwrap()).abs() <= eps,
            "{path}: {a} != {b}"
        ),
        (Value::Array(a), Value::Array(b)) => {
            assert_eq!(a.len(), b.len(), "{path}");
            for (i, (a, b)) in a.iter().zip(b).enumerate() {
                compare(a, b, &format!("{path}[{i}]"), eps);
            }
        }
        (Value::Object(a), Value::Object(b)) => {
            for (k, b) in b {
                compare(
                    a.get(k).unwrap_or(&Value::Null),
                    b,
                    &format!("{path}.{k}"),
                    eps,
                );
            }
        }
        _ => assert_eq!(a, b, "{path}"),
    }
}
#[test]
fn 시안과_모든_자리_계산이_같다() {
    let f = fixture();
    for (i, c) in f["cases"].as_array().unwrap().iter().enumerate() {
        let layouts: Layouts =
            serde_json::from_value(f["layouts"][c["lay"].as_str().unwrap_or("base")].clone())
                .unwrap();
        let env = env(c);
        let cfg = config(c);
        // 시안은 메뉴바 색이면 글자 뒤로 솟기를 이어지기처럼 놓았다. 지금은 재질과 자리를 따로 고른다.
        if cfg.menu_way == MenuWay::Behind && cfg.mat == Material::Bar {
            continue;
        }
        let ctx = Ctx {
            env: &env,
            cfg: &cfg,
            layouts: &layouts,
            view: if c["view"] == "detail" {
                View::Detail
            } else {
                View::Glance
            },
            detail_rows: &[3, 3, 2, 2], simple: 4,
        };
        // 사각형 꼭짓점은 시안과 달리 위·아래 배치를 그대로 쓴다.
        let tg = target(c);
        if cfg.cshape == CornerShape::Rect
            && (tg.p.is_corner() || tg.p == Place::M)
            && ctx.view == View::Glance
            && c["toast"] != true
        {
            continue;
        }
        let r = match ctx.solve(&target(c), c["toast"].as_bool().unwrap_or(false)) {
            Ok(l) => value(&l),
            Err(no) => json!({"no":no_name(no)}),
        };
        compare(&r, &c["result"], &format!("case {i} {}", c["tg"]), 1e-6);
    }
}
fn metrics(p: &[Vec<(f64, f64)>]) -> (usize, f64, [f64; 4]) {
    let mut count = 0;
    let mut area = 0.;
    let mut bounds = [
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    ];
    for q in p {
        count += q.len();
        for i in 0..q.len() {
            let (x, y) = q[i];
            let (x1, y1) = q[(i + 1) % q.len()];
            area += x * y1 - x1 * y;
            bounds[0] = bounds[0].min(x);
            bounds[1] = bounds[1].min(y);
            bounds[2] = bounds[2].max(x);
            bounds[3] = bounds[3].max(y);
        }
    }
    (count, area.abs() / 2., bounds)
}
#[test]
fn 정지한_윤곽과_빛나는_테두리가_같다() {
    let f = fixture();
    let layouts = layouts();
    for row in f["outlines"].as_array().unwrap() {
        let c = &f["cases"][row["case"].as_u64().unwrap() as usize];
        let env = env(c);
        let cfg = config(c);
        // 시안은 메뉴바 색이면 글자 뒤로 솟기를 이어지기처럼 놓았다. 지금은 재질과 자리를 따로 고른다.
        if cfg.menu_way == MenuWay::Behind && cfg.mat == Material::Bar {
            continue;
        }
        let ctx = Ctx {
            env: &env,
            cfg: &cfg,
            layouts: &layouts,
            view: View::Glance,
            detail_rows: &[3, 3, 2, 2], simple: 4,
        };
        let l = ctx
            .solve(&target(c), c["toast"].as_bool().unwrap_or(false))
            .unwrap();
        let mut m = Motion::default();
        m.retarget(&ctx, Phase::Open, Some(&l), None);
        m.step(
            1. / 60.,
            true,
            l.k == Kind::V,
            l.k == Kind::C,
            cfg.bounce,
            true,
        );
        let a = m.outline(&ctx, &l, Phase::Open, true);
        let b: Vec<Vec<(f64, f64)>> = serde_json::from_value(row["polygons"].clone()).unwrap();
        let (ma, mb) = (metrics(&a), metrics(&b));
        assert_eq!(ma.0, mb.0, "{}", c["tg"]);
        assert!(
            (ma.1 - mb.1).abs() <= 0.1,
            "{} area {} {}",
            c["tg"],
            ma.1,
            mb.1
        );
        for (i, x) in ma.2.iter().enumerate() {
            assert!((x - mb.2[i]).abs() <= 0.1);
        }
        assert_eq!(rim(&a, ctx.work()), rim(&b, ctx.work()));
    }
}
#[test]
fn 사십_프레임의_용수철이_같다() {
    let f = fixture();
    let layouts = layouts();
    for row in f["motions"].as_array().unwrap() {
        let c = &f["cases"][row["case"].as_u64().unwrap() as usize];
        let env = env(c);
        let cfg = config(c);
        let ctx = Ctx {
            env: &env,
            cfg: &cfg,
            layouts: &layouts,
            view: View::Glance,
            detail_rows: &[3, 3, 2, 2], simple: 4,
        };
        let l = ctx.solve(&target(c), false).unwrap();
        let mut m = Motion::default();
        m.retarget(&ctx, Phase::Open, Some(&l), None);
        for _ in 0..40 {
            m.step(
                1. / 60.,
                true,
                l.k == Kind::V,
                l.k == Kind::C,
                cfg.bounce,
                false,
            );
        }
        let mut values: Vec<Spring> =
            m.a.into_iter()
                .chain(m.b)
                .chain([m.e, m.f, m.o, m.g])
                .collect();
        for (item, up) in l.items.iter().zip(upright(&l)) {
            let (mut x, mut y) = *m.items.get(&item.key()).unwrap();
            let old = mock(&up);
            for (q, d) in [(&mut x, item.x - old.x), (&mut y, item.y - old.y)] {
                q.x -= d * l.s;
                q.t -= d * l.s;
            }
            values.extend([x, y]);
        }
        let values: Vec<_> = values.iter().map(|q| [q.x, q.v, q.t]).collect();
        compare(
            &json!(values),
            &row["values"],
            &format!("motion {}", c["tg"]),
            1e-6,
        );
    }
}
fn screen() -> Env {
    Env {
        w: 1512.,
        h: 982.,
        menu_h: 32.,
        ..Default::default()
    }
}
fn with_ctx(f: impl FnOnce(&Ctx<'_>)) {
    let env = screen();
    let cfg = SlimeConfig::default();
    let layouts = layouts();
    let ctx = Ctx {
        env: &env,
        cfg: &cfg,
        layouts: &layouts,
        view: View::Glance,
        detail_rows: &[3, 3, 2, 2], simple: 4,
    };
    f(&ctx);
}
fn open(t: &mut Tracker, c: &Ctx<'_>) {
    t.pointer(c, 756., 1., false, Mods::default(), 0.);
    assert_eq!(t.want(c).0, Phase::Peek);
    t.tick(c, 0.4);
    assert_eq!(t.want(c).0, Phase::Open);
}
#[test]
fn 옆은_영점일이초_메뉴바는_영점사초_머물면_열림() {
    with_ctx(|c| {
        for (x, y, wait) in [(1., 500., 0.12), (756., 1., 0.4)] {
            let mut t = Tracker::default();
            t.pointer(c, x, y, false, Mods::default(), 1.);
            t.tick(c, 1. + wait - 0.001);
            assert_eq!(t.want(c).0, Phase::Peek);
            t.tick(c, 1. + wait);
            assert_eq!(t.want(c).0, Phase::Open);
            assert!(t.next_deadline().is_none());
        }
    });
}
#[test]
fn 끝에_닿지_않으면_열리지_않음() {
    with_ctx(|c| {
        for (x, y) in [(756., 3.), (756., 12.), (3., 500.), (1509., 500.), (3., 3.)] {
            let mut t = Tracker::default();
            t.pointer(c, x, y, false, Mods::default(), 0.);
            t.tick(c, 5.);
            assert_eq!(t.want(c).0, Phase::Closed, "{x},{y}");
        }
    });
}
#[test]
fn 열리기_전에_누르면_메뉴에_양보함() {
    with_ctx(|c| {
        let mut t = Tracker::default();
        t.pointer(c, 756., 1., false, Mods::default(), 0.);
        assert!(!t.press(c, 756., 1., 0.1));
        t.pointer(c, 757., 1., false, Mods::default(), 0.2);
        t.tick(c, 5.);
        assert_eq!(t.want(c).0, Phase::Closed);
    });
}
#[test]
fn 상자_옆_메뉴바로_비켜도_닫힘() {
    with_ctx(|c| {
        let mut t = Tracker::default();
        open(&mut t, c);
        let right = t.want(c).1.unwrap().a[2];
        t.pointer(c, right + 60., 12., false, Mods::default(), 1.);
        assert_eq!(t.t_out, Some(3.));
        t.pointer(c, right + 80., 12., false, Mods::default(), 2.);
        t.tick(c, 3.);
        assert_eq!(t.want(c).0, Phase::Closed);
    });
}
#[test]
fn 멈춘_마우스는_팔초_뒤_닫고_누르면_이어짐() {
    with_ctx(|c| {
        let mut t = Tracker::default();
        open(&mut t, c);
        t.pointer(c, 756., 40., false, Mods::default(), 1.);
        t.pointer(c, 756., 40., false, Mods::default(), 8.9);
        assert_eq!(t.want(c).0, Phase::Open);
        t.touch(8.9);
        t.pointer(c, 756., 40., false, Mods::default(), 16.8);
        assert_eq!(t.want(c).0, Phase::Open);
        t.pointer(c, 756., 40., false, Mods::default(), 17.);
        assert_eq!(t.want(c).0, Phase::Closed);
    });
}
#[test]
fn 상자_위에서는_멈춤() {
    with_ctx(|c| {
        let mut t = Tracker::default();
        open(&mut t, c);
        let h = t.hover;
        t.pointer(c, 800., 40., false, Mods::default(), 1.);
        assert_eq!(t.hover, h);
        assert!(t.t_out.is_none());
    });
}
#[test]
fn 가장자리에서는_늘_마우스가_가운데다() {
    with_ctx(|c| {
        let mut t = Tracker::default();
        open(&mut t, c);
        // 상자 안쪽에 있든, 끝을 넘었든 같다.
        for x in [760., 800., 1000., 700.] {
            t.pointer(c, x, 1., false, Mods::default(), 1.);
            let l = t.want(c).1.unwrap();
            assert!(((l.a[0] + l.a[2]) / 2. - x).abs() < 1e-6, "{x} {:?}", l.a);
        }
    });
}
#[test]
fn 벗어나고_이초_뒤_닫힘() {
    with_ctx(|c| {
        let mut t = Tracker::default();
        open(&mut t, c);
        t.pointer(c, 756., 500., false, Mods::default(), 1.);
        t.tick(c, 2.999);
        assert_eq!(t.want(c).0, Phase::Open);
        t.tick(c, 3.);
        assert_eq!(t.want(c).0, Phase::Closed);
    });
}
#[test]
fn 상자_안에서_닫아도_다시_열리지_않음() {
    with_ctx(|c| {
        let mut t = Tracker::default();
        open(&mut t, c);
        t.pointer(c, 756., 40., false, Mods::default(), 1.);
        t.close_now(c);
        t.pointer(c, 757., 40., false, Mods::default(), 1.1);
        assert_eq!(t.want(c).0, Phase::Closed);
    });
}
#[test]
fn 닫은_뒤_가장자리를_떠나야_다시_열림() {
    with_ctx(|c| {
        let mut t = Tracker::default();
        open(&mut t, c);
        t.close_now(c);
        t.pointer(c, 756., 1., false, Mods::default(), 1.);
        assert_eq!(t.want(c).0, Phase::Closed);
        t.pointer(c, 756., 400., false, Mods::default(), 2.);
        t.pointer(c, 756., 1., false, Mods::default(), 3.);
        t.tick(c, 3.4);
        assert_eq!(t.want(c).0, Phase::Open);
    });
}
#[test]
fn 단축키로_열고_닫기() {
    with_ctx(|c| {
        let mut t = Tracker::default();
        assert!(t.hotkey(c, 0.));
        assert_eq!(t.want(c).0, Phase::Open);
        assert!(t.hover.unwrap().key);
        t.pointer(c, 756., 500., false, Mods::default(), 1.);
        t.tick(c, 3.9);
        assert_eq!(t.want(c).0, Phase::Open);
        assert!(t.hotkey(c, 3.9));
        assert_eq!(t.want(c).0, Phase::Closed);
        // 그대로 두면 사 초 뒤 스스로 닫힌다.
        assert!(t.hotkey(c, 5.));
        t.pointer(c, 756., 500., false, Mods::default(), 5.1);
        t.tick(c, 9.);
        assert_eq!(t.want(c).0, Phase::Closed);
    });
}
#[test]
fn 메뉴바_아이콘_아래로_열리고_사초_뒤_닫힘() {
    with_ctx(|c| {
        let mut t = Tracker::default();
        assert!(t.open_under(c, Place::T, 1100., 0., 1.));
        let (phase, l) = t.want(c);
        let l = l.unwrap();
        assert_eq!((phase, l.p), (Phase::Open, Place::T));
        assert!(l.a[0] < 1100. && l.a[2] > 1100.);
        t.pointer(c, 300., 500., false, Mods::default(), 1.1);
        t.tick(c, 4.9);
        assert_eq!(t.want(c).0, Phase::Open);
        t.tick(c, 5.);
        assert_eq!(t.want(c).0, Phase::Closed);
    });
}
#[test]
fn 눌러_열기() {
    with_ctx(|c| {
        let cfg = SlimeConfig {
            open: Open::Click,
            ..c.cfg.clone()
        };
        let c = Ctx { cfg: &cfg, ..*c };
        let mut t = Tracker::default();
        t.pointer(&c, 756., 1., false, Mods::default(), 0.);
        assert_eq!(t.want(&c).0, Phase::Peek);
        t.tick(&c, 10.);
        assert_eq!(t.want(&c).0, Phase::Peek);
        assert!(t.press(&c, 756., 10., 10.));
        assert_eq!(t.want(&c).0, Phase::Open);
        assert!(t.press(&c, 756., 500., 11.));
        assert_eq!(t.want(&c).0, Phase::Closed);
    });
}
#[test]
fn 키를_누른_채_열기() {
    with_ctx(|c| {
        let cfg = SlimeConfig {
            open: Open::Mod,
            ..c.cfg.clone()
        };
        let c = Ctx { cfg: &cfg, ..*c };
        let mut t = Tracker::default();
        t.pointer(&c, 756., 1., false, Mods::default(), 0.);
        assert_eq!(t.want(&c).0, Phase::Closed);
        t.pointer(
            &c,
            756.,
            1.,
            false,
            Mods {
                alt: true,
                ..Default::default()
            },
            1.,
        );
        t.tick(&c, 1.);
        assert_eq!(t.want(&c).0, Phase::Open);
    });
}
#[test]
fn 비하인드_독에서_모든_항목이_겹치지_않음() {
    for count in [4, 14, 25] {
        for (ds, r) in [
            (Place::B, [0., 910., 1512., 982.]),
            (Place::L, [0., 0., 72., 982.]),
            (Place::R, [1440., 0., 1512., 982.]),
        ] {
            for p in Place::EDGES {
                for shape in [CornerShape::Bend, CornerShape::Rect] {
                    for view in [View::Glance, View::Detail] {
                        let env = Env {
                            dock: Some((ds, r)),
                            ..screen()
                        };
                        let cfg = SlimeConfig {
                            cshape: shape,
                            ..Default::default()
                        };
                        let layouts = Layouts::base(
                            &(0..count).map(|i| format!("ai{i}")).collect::<Vec<_>>(),
                        );
                        let detail_rows = vec![3; count];
                        let c = Ctx {
                            env: &env,
                            cfg: &cfg,
                            layouts: &layouts,
                            view,
                            detail_rows: &detail_rows, simple: count,
                        };
                        let t = c.aim(p, false).unwrap();
                        let l = c.solve(&t, false).unwrap();
                        for i in &l.items {
                            let rect = [
                                l.ox + i.x * l.s,
                                l.oy + i.y * l.s,
                                l.ox + (i.x + i.w) * l.s,
                                l.oy + (i.y + i.h) * l.s,
                            ];
                            assert!(
                                !cross(rect, r),
                                "{ds:?} {p:?} {shape:?} {view:?} {} {rect:?}",
                                i.key()
                            );
                        }
                    }
                }
            }
        }
    }
}
#[test]
fn 사각형_꼭짓점은_위쪽_상자와_같은_배치() {
    with_ctx(|c| {
        let cfg = SlimeConfig {
            cshape: CornerShape::Rect,
            ..c.cfg.clone()
        };
        let c = Ctx { cfg: &cfg, ..*c };
        let look = |p| {
            let l = c.solve(&c.aim(p, false).unwrap(), false).unwrap();
            assert_eq!(l.p, p);
            let at: Vec<_> = upright(&l).iter().map(|i| (i.key(), i.x, i.y, i.w, i.h)).collect();
            (l.s, at)
        };
        let top = look(Place::T);
        for p in [Place::B, Place::Tl, Place::Tr, Place::Bl, Place::Br] {
            assert_eq!(look(p), top, "{p:?}");
        }
    });
}
#[test]
fn 메뉴바에서_띄우지_않기() {
    with_ctx(|c| {
        let cfg = SlimeConfig {
            menu_way: MenuWay::Hide,
            ..c.cfg.clone()
        };
        let c = Ctx { cfg: &cfg, ..*c };
        for (x, y) in [(756., 0.), (0., 0.), (1511., 0.), (0., 10.)] {
            assert!(c.zone_at(x, y, false).is_none(), "{x},{y}");
        }
        assert_eq!(c.zone_at(0., 60., false).unwrap().p, Place::L);
        assert_eq!(c.zone_at(756., 981., false).unwrap().p, Place::B);
        // 메뉴바 아이콘으로는 열린다.
        assert!(Tracker::default().open_under(&c, Place::T, 1100., 0., 1.));
    });
}
#[test]
fn 글자_뒤로_솟기와_메뉴바에서_이어지기는_다르다() {
    with_ctx(|c| {
        let at = |menu_way, mat| {
            let cfg = SlimeConfig { menu_way, mat, ..c.cfg.clone() };
            let c = Ctx { cfg: &cfg, ..*c };
            (c.work()[1], c.pad_t())
        };
        let h = c.env.menu_h;
        assert!(h > 0.);
        for mat in [Material::Solid, Material::Glass, Material::Bar] {
            assert_eq!(at(MenuWay::Behind, mat), (0., h));
            assert_eq!(at(MenuWay::Below, mat), (h, 0.));
        }
    });
}
#[test]
fn 가장자리를_따라가면_마우스에_붙어_다닌다() {
    with_ctx(|c| {
        // 왼쪽 끝에서 열고 위로 1000pt/초로 움직인다.
        let (mut t, mut m, dt) = (Tracker::default(), Motion::default(), 1. / 60.);
        let mut tick = |t: &mut Tracker, y: f64, now: f64| {
            t.pointer(c, 1., y, false, Mods::default(), now);
            t.tick(c, now);
            let peek = t.peek;
            let (p, l) = t.want(c);
            m.retarget(c, p, l.as_ref(), peek.as_ref());
            m.step(dt, p == Phase::Open, true, false, c.cfg.bounce, false);
            (p, l.unwrap(), m.a[1])
        };
        let mut now = 0.;
        for _ in 0..90 {
            now += dt;
            tick(&mut t, 740., now);
        }
        let (mut worst, mut last, mut moved, mut first) = (0f64, 0f64, 0, None);
        for i in 1..=30 {
            now += dt;
            let (p, l, top) = tick(&mut t, 740. - i as f64 * 1000. * dt, now);
            assert_eq!((p, l.p), (Phase::Open, Place::L));
            let start = *first.get_or_insert(top.t);
            if top.t < start {
                moved += 1;
                worst = worst.max(top.x - top.t);
                last = top.x - top.t;
            }
        }
        println!("뒤처짐 최대 {worst:.0}pt, 끝 {last:.0}pt, {moved}틀");
        assert!(moved > 5 && worst < 30. && last < 1., "{worst} {last} {moved}");
    });
}
#[test]
fn 노치_옆으로_비키기() {
    with_ctx(|c| {
        let env = Env {
            notch: Some((186., 32.)),
            ..c.env.clone()
        };
        let c = Ctx { env: &env, ..*c };
        let l = c
            .solve(
                &Target {
                    p: Place::T,
                    x: 756.,
                    y: 1.,
                    free: false,
                    slide: false,
                    key: false,
                },
                false,
            )
            .unwrap();
        assert!(!cross(l.a, c.notch_box().unwrap()));
    });
}
#[test]
fn 열고_닫기_백회_뒤_상태가_처음과_같음() {
    with_ctx(|c| {
        let mut t = Tracker::default();
        for i in 0..100 {
            assert!(t.hotkey(c, i as f64));
            assert_eq!(t.want(c).0, Phase::Open);
            assert!(t.hotkey(c, i as f64 + 0.5));
            assert_eq!(t.want(c).0, Phase::Closed);
            assert!(t.hover.is_none() && t.peek.is_none() && t.view == View::Glance);
            assert_eq!(t.next_deadline(), None);
        }
        let mut m = Motion::default();
        for _ in 0..100 {
            t.hotkey(c, 0.);
            let (p, l) = t.want(c);
            m.retarget(c, p, l.as_ref(), None);
            m.step(1. / 60., true, false, false, 55., true);
            t.hotkey(c, 0.);
            t.want(c);
            m.retarget(c, Phase::Closed, None, None);
            m.step(1. / 60., false, false, false, 55., true);
            assert_eq!(m.o, Spring::new(0.));
        }
    });
}

#[test]
fn 예고와_이동과_닫힘을_반복해도_시안과_같다() {
    let f = fixture();
    for seq in f["sequences"].as_array().unwrap() {
        let mut m = Motion::default();
        // 마우스를 따라 옮기는 속도는 시안보다 빠르다. 옮긴 뒤에는 도착할 자리만 정확히 보고, 멎기 직전의 값은 3pt까지 봐준다.
        let mut moved = false;
        for (step, expected) in seq["steps"]
            .as_array()
            .unwrap()
            .iter()
            .zip(seq["values"].as_array().unwrap())
        {
            let c = &step["c"];
            let env = env(c);
            let cfg = config(c);
            let layouts = layouts();
            let ctx = Ctx {
                env: &env,
                cfg: &cfg,
                layouts: &layouts,
                view: View::Glance,
                detail_rows: &[3, 3, 2, 2], simple: 4,
            };
            let l = ctx.solve(&target(c), false).unwrap();
            let phase = match step["phase"].as_str().unwrap() {
                "open" => Phase::Open,
                "peek" => Phase::Peek,
                _ => Phase::Closed,
            };
            let t = target(c);
            m.retarget(
                &ctx,
                phase,
                (phase != Phase::Closed).then_some(&l),
                (phase == Phase::Peek).then_some(&t),
            );
            for _ in 0..40 {
                m.step(
                    1. / 60.,
                    m.o.t > 0.,
                    l.k == Kind::V,
                    l.k == Kind::C,
                    cfg.bounce,
                    false,
                );
            }
            let springs: Vec<_> =
                m.a.into_iter()
                    .chain(m.b)
                    .chain([m.e, m.f, m.o, m.g])
                    .map(|q| [q.x, q.v, q.t])
                    .collect();
            compare(
                &json!(springs),
                &expected["springs"],
                &format!("sequence {} {:?}", c["tg"], phase),
                if moved { 3. } else { 1e-6 },
            );
            let goals = |v: &Value| v.as_array().unwrap().iter().map(|q| q[2].clone()).collect::<Value>();
            compare(&goals(&json!(springs)), &goals(&expected["springs"]), "목표", 1e-6);
            assert_eq!(m.slid, expected["slid"].as_bool().unwrap());
            assert_eq!(m.items.len(), expected["items"].as_array().unwrap().len());
            for item in expected["items"].as_array().unwrap() {
                let q = m.items.get(item[0].as_str().unwrap()).unwrap();
                compare(&json!([q.0.x, q.0.v, q.0.t]), &item[1], "item x", if moved { 3. } else { 1e-6 });
                compare(&json!([q.1.x, q.1.v, q.1.t]), &item[2], "item y", if moved { 3. } else { 1e-6 });
            }
            moved = true;
        }
    }
}
#[test]
fn 자세히_화면은_계정_수를_따른다() {
    with_ctx(|c| {
        // 보일 AI가 없으면 안내 한 줄의 자리(한도 하나인 AI와 같은 높이)를 둔다.
        let none = Ctx { detail_rows: &[], simple: 0, ..*c };
        assert_eq!(none.detail_size(Kind::H).1, Ctx { detail_rows: &[1], ..none }.detail_size(Kind::H).1);
        for rows in [&[2][..], &[2, 3, 1][..], &[2, 3, 1, 4, 2][..]] {
            let c = Ctx {
                detail_rows: rows, simple: rows.len(),
                ..*c
            };
            let (w, h) = c.detail_size(Kind::H);
            assert_eq!(w, 400.);
            let expected = HD
                + 8.
                + rows
                    .chunks(2)
                    .map(|pair| 28. + 34. * (*pair.iter().max().unwrap() as f64) + 12.)
                    .sum::<f64>();
            assert_eq!(h, expected);
            assert_eq!(
                c.detail_size(Kind::V).1,
                HD + 8. + rows.iter().map(|&r| 28. + 34. * r as f64 + 8.).sum::<f64>() + 8.
            );
        }
    });
}
#[test]
fn 선_모드와_메뉴_차단은_상자를_열지_않는다() {
    with_ctx(|c| {
        let mut t = Tracker::default();
        open(&mut t, c);
        t.blocked = true;
        assert_eq!(t.want(c).0, Phase::Closed);
        t.blocked = false;
        assert_eq!(t.want(c).0, Phase::Open);
        let cfg = SlimeConfig {
            mode: Mode::Line,
            ..c.cfg.clone()
        };
        let c = Ctx { cfg: &cfg, ..*c };
        t.toast(0., 2.);
        assert_eq!(t.want(&c).0, Phase::Closed);
    });
}
#[test]
fn 자세히와_알림_마감() {
    with_ctx(|c| {
        let mut t = Tracker::default();
        open(&mut t, c);
        assert!(t.set_view(c, View::Detail));
        assert_eq!(t.want(c).1.unwrap().items[0].key(), "dt");
        t.toast(2., 1.);
        assert_eq!(t.next_deadline(), Some(3.));
        assert_eq!(t.want(c).0, Phase::Toast);
        t.tick(c, 3.);
        assert_eq!(t.want(c).0, Phase::Open);
        t.close_now(c);
        assert_eq!(t.want(c).0, Phase::Closed);
        assert_eq!(t.view, View::Glance);
    });
}
#[test]
fn 드래그와_고정_위치의_감지_범위() {
    with_ctx(|c| {
        assert!(c.zone_at(756., 1., true).is_none());
        let cfg = SlimeConfig {
            pos_mode: PosMode::Fixed,
            places: vec![Place::T],
            ..c.cfg.clone()
        };
        let c = Ctx { cfg: &cfg, ..*c };
        assert!(c.zone_at(756., 1., false).is_some());
        assert!(c.zone_at(10., 1., false).is_none());
    });
}

#[test]
fn 끈_자리와_끈_꼭짓점에서는_열지_않는다() {
    let layouts = Layouts::base(&["claude".to_string()]);
    let at = |cfg: &SlimeConfig, off, x, y| {
        let env = Env { off, ..screen() };
        let c = Ctx { env: &env, cfg, layouts: &layouts, view: View::Glance, detail_rows: &[2], simple: 1 };
        c.zone_at(x, y, false).map(|t| t.p)
    };
    let (w, h) = (screen().w, screen().h);
    let mut off = [false; 8];
    off[Place::Tr as usize] = true;
    off[Place::L as usize] = true;
    let mut cfg = SlimeConfig::default();
    assert_eq!(at(&cfg, off, w - 1.0, h / 2.0), Some(Place::R));
    assert_eq!(at(&cfg, off, 1.0, h / 2.0), None);
    assert_eq!(at(&cfg, off, 1.0, 1.0), Some(Place::Tl));
    assert_eq!(at(&cfg, off, w - 1.0, 1.0), None);
    // 비워 두지 않으면 옆 변의 상자가 대신 열린다.
    cfg.corner_quiet = false;
    assert_eq!(at(&cfg, off, w - 1.0, 1.0), Some(Place::T));
}

/// 버튼을 한 곳(아래 25%)에만 두고 상자 자리를 바꿔 가며 연다.
#[test]
fn 버튼과_상자의_자리를_따로_정한다() {
    let layouts = Layouts::base(&["claude".to_string()]);
    let env = screen();
    let base = SlimeConfig { open: Open::Click, tap_at: TapAt::Spot, tap_place: Place::B, tap_pos: 25., places: vec![Place::T], ..Default::default() };
    let (bx, by) = (env.w / 4., env.h - 1.);
    for (pos_mode, place, away) in [(PosMode::Cursor, Place::B, false), (PosMode::Fixed, Place::B, true), (PosMode::Spot, Place::Tr, true)] {
        let cfg = SlimeConfig { pos_mode, pos: 80., box_place: Place::Tr, ..base.clone() };
        let c = Ctx { env: &env, cfg: &cfg, layouts: &layouts, view: View::Glance, detail_rows: &[2], simple: 1 };
        // 정한 곳 둘레가 아니면 나오지 않는다.
        for (x, y) in [(env.w / 2., by), (bx, 1.), (1., env.h / 2.), (bx, env.h - 40.)] {
            assert!(c.zone_at(x, y, false).is_none(), "{pos_mode:?} {x},{y}");
        }
        let mut t = Tracker::default();
        t.pointer(&c, bx + 20., by, false, Mods::default(), 0.);
        let (phase, l) = t.want(&c);
        assert_eq!((phase, l.unwrap().p), (Phase::Peek, Place::B));
        // 마우스가 조금 움직여도 버튼은 제자리다.
        assert_eq!(t.peek.unwrap().x, bx);
        assert!(t.press(&c, bx, by, 1.));
        let (phase, l) = t.want(&c);
        let l = l.unwrap();
        assert_eq!((phase, l.p), (Phase::Open, place), "{pos_mode:?}");
        if pos_mode == PosMode::Fixed { assert!(l.a[0] > bx, "정한 위치에서 열린다"); }
        // 버튼에 마우스를 두고 있는 동안은 닫히지 않고, 떠나면 상자까지 갈 시간을 준 뒤 닫힌다.
        for i in 1..=6 {
            let now = 1. + i as f64;
            t.pointer(&c, bx + f64::from(i % 2) * 4., by, false, Mods::default(), now);
            t.tick(&c, now);
            assert_eq!(t.want(&c).0, Phase::Open, "{pos_mode:?} {now}");
        }
        let far = (env.w / 2., env.h / 2.);
        t.pointer(&c, far.0, far.1, false, Mods::default(), 7.5);
        t.tick(&c, 7.6);
        assert_eq!(t.want(&c).0, Phase::Open);
        t.tick(&c, 12.);
        assert_eq!(t.want(&c).0, Phase::Closed, "{pos_mode:?} {away}");
    }
}

#[test]
fn 어느_자리에_정해도_버튼을_눌러_연다() {
    let layouts = Layouts::base(&["claude".to_string(), "codex".to_string()]);
    for notch in [None, Some((200., 32.))] {
        let env = Env { notch, ..screen() };
        for tap_place in Place::EDGES {
            for tap_pos in [0., 5., 50., 95., 100.] {
                for (open, tap_shape) in [(Open::Hover, TapShape::Long), (Open::Click, TapShape::Long), (Open::Click, TapShape::Round), (Open::Click, TapShape::Thin), (Open::Click, TapShape::Arrow)] {
                    for box_place in [Place::T, Place::L, Place::Br] {
                        let cfg = SlimeConfig { open, tap_shape, tap_at: TapAt::Spot, tap_place, tap_pos, pos_mode: PosMode::Spot, box_place, box_pos: tap_pos, ..Default::default() };
                        let c = Ctx { env: &env, cfg: &cfg, layouts: &layouts, view: View::Glance, detail_rows: &[2, 2], simple: 2 };
                        let what = format!("{notch:?} {tap_place:?} {tap_pos} {open:?} {tap_shape:?} {box_place:?}");
                        let b = c.button().unwrap();
                        let (x, y) = (b.x.clamp(1., env.w - 1.), b.y.clamp(1., env.h - 1.));
                        let mut t = Tracker::default();
                        t.pointer(&c, x, y, false, Mods::default(), 0.);
                        let (phase, l) = t.want(&c);
                        assert_eq!(phase, Phase::Peek, "{what}");
                        let tap = c.tap(&l.unwrap(), b.x, b.y);
                        let near = |r: [f64; 4]| (r[0] - x).max(x - r[2]).max(0.).hypot((r[1] - y).max(y - r[3]).max(0.));
                        assert!(near(tap.a).min(near(tap.b)) < 90., "{what} {:?}", tap.a);
                        if open == Open::Click { assert!(t.press(&c, x, y, 0.1), "{what}"); }
                        t.tick(&c, 1.);
                        let (phase, l) = t.want(&c);
                        assert_eq!((phase, l.unwrap().p), (Phase::Open, box_place), "{what}");
                    }
                }
            }
        }
    }
}

#[test]
fn 핫코너가_있는_꼭짓점에서는_열지_않는다() {
    let cfg = SlimeConfig::default();
    let layouts = Layouts::base(&["claude".to_string()]);
    let at = |hot, x, y| {
        let env = Env { hot, ..screen() };
        let c = Ctx { env: &env, cfg: &cfg, layouts: &layouts, view: View::Glance, detail_rows: &[2], simple: 1 };
        c.zone_at(x, y, false).map(|t| t.p)
    };
    let (w, h) = (screen().w, screen().h);
    assert_eq!(at([false; 4], w - 1.0, h - 1.0), Some(Place::Br));
    let br = [false, false, false, true];
    assert_eq!(at(br, w - 1.0, h - 1.0), None);
    assert_eq!(at(br, w - cfg.corner + 5.0, h - 1.0), None);
    // 다른 꼭짓점과 변 가운데는 그대로다.
    assert_eq!(at(br, 0.0, h - 1.0), Some(Place::Bl));
    assert_eq!(at(br, w - 1.0, h / 2.0), Some(Place::R));
}

#[test]
fn windows_작업_표시줄이_어느_변에_있어도_상자를_연다() {
    let (w, h, bar) = (1536., 864., 48.);
    let lay = layouts();
    let base = Env { w, h, windows: true, ..Env::default() };
    let sides = [(Place::B, [0., h - bar, w, h]), (Place::L, [0., 0., bar, h]), (Place::R, [w - bar, 0., w, h])];
    for (p, r) in sides {
        let env = Env { dock: Some((p, r)), ..base.clone() };
        for (way, opens) in [(DockWay::Behind, true), (DockWay::Cover, true), (DockWay::Above, true), (DockWay::Side, false), (DockWay::Hide, false)] {
            let cfg = SlimeConfig { dock_way: way, ..Default::default() };
            let ctx = Ctx { env: &env, cfg: &cfg, layouts: &lay, view: View::Glance, detail_rows: &[2, 2, 2, 2], simple: 4 };
            let mut t = Tracker::default();
            assert_eq!(t.open_under(&ctx, p, 700., 400., 1.), opens, "{p:?} {way:?}");
            if way == DockWay::Behind {
                // 화면 끝까지 차지하되 정보는 작업 표시줄을 비켜 놓인다.
                let l = ctx.aim(p, false).and_then(|t| ctx.solve(&t, false).ok()).unwrap();
                assert!(match p { Place::B => l.a[3] == h, Place::L => l.a[0] == 0., _ => l.a[2] == w }, "{p:?} {:?}", l.a);
                for i in &l.items {
                    let q = [l.ox + i.x * l.s, l.oy + i.y * l.s, l.ox + (i.x + i.w) * l.s, l.oy + (i.y + i.h) * l.s];
                    assert!(!cross(q, r), "{p:?} {q:?}");
                }
            }
        }
    }
    // 작업 표시줄과 같은 색이면 바로 위에서 자란다. 위쪽에 두면 메뉴바처럼 그 아래에서 솟을 수 있다.
    let at = |env: &Env, cfg: &SlimeConfig, p| {
        let ctx = Ctx { env, cfg, layouts: &lay, view: View::Glance, detail_rows: &[], simple: 0 };
        ctx.aim(p, false).and_then(|t| ctx.solve(&t, false).ok()).unwrap().a
    };
    let same = SlimeConfig { mat: Material::Bar, ..Default::default() };
    assert_eq!(at(&Env { task_h: bar, ..base.clone() }, &same, Place::B)[3], h - bar);
    let below = SlimeConfig { menu_way: MenuWay::Below, ..Default::default() };
    assert_eq!(at(&Env { menu_h: bar, ..base }, &below, Place::T)[1], bar);
}
#[test]
fn 떨어진_상자는_모든_자리에서_메뉴바와_독_안쪽에_뜬다() {
    for (ds, r) in [(Place::B, [0., 910., 1512., 982.]), (Place::L, [0., 0., 72., 982.]), (Place::R, [1440., 0., 1512., 982.])] {
        for (view, p) in [View::Glance, View::Detail].into_iter().flat_map(|v| Place::EDGES.map(|p| (v, p))) {
            let env = Env { dock: Some((ds, r)), ..screen() };
            let cfg = SlimeConfig { box_form: BoxForm::Float, float_gap: 20., ..Default::default() };
            let layouts = Layouts::base(&["a".into(), "b".into(), "c".into()]);
            let c = Ctx { env: &env, cfg: &cfg, layouts: &layouts, view, detail_rows: &[3, 3, 2], simple: 3 };
            let l = c.solve(&c.aim(p, false).unwrap(), false).unwrap();
            let z = [
                if ds == Place::L { 92. } else { 20. },
                env.menu_h.max(env.notch.map_or(0., |n| n.1)) + 20.,
                if ds == Place::R { 1420. } else { 1492. },
                if ds == Place::B { 890. } else { 962. },
            ];
            let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
            assert!(l.a[0] >= z[0] - 1e-6 && l.a[1] >= z[1] - 1e-6 && l.a[2] <= z[2] + 1e-6 && l.a[3] <= z[3] + 1e-6, "{ds:?} {p:?} {:?}", l.a);
            // 연 변에서는 꼭 간격만큼 떨어진다.
            assert!(!p.top() || near(l.a[1], z[1]));
            assert!(!p.bottom() || near(l.a[3], z[3]));
            assert!(!p.left() || near(l.a[0], z[0]));
            assert!(!p.right() || near(l.a[2], z[2]));
        }
    }
}
#[test]
fn 떨어진_상자까지_가는_동안_닫히지_않고_닫으면_처음_화면으로_돌아간다() {
    with_ctx(|c| {
        let cfg = SlimeConfig { box_form: BoxForm::Float, float_gap: 80., close_delay: 300, ..c.cfg.clone() };
        let c = Ctx { cfg: &cfg, ..*c };
        let mut t = Tracker::default();
        (t.base, t.view) = (View::Detail, View::Detail);
        assert!(t.open_under(&c, Place::T, 700., 0., 0.));
        t.want(&c);
        let top = t.last.as_ref().unwrap().1.a[1];
        for i in 0..20 {
            t.pointer(&c, 700., top * i as f64 / 20., false, Mods::default(), 0.1 * i as f64);
            t.tick(&c, 0.1 * i as f64);
            assert!(t.hover.is_some(), "{i}");
        }
        t.set_view(&c, View::Glance);
        assert_eq!(t.view, View::Glance);
        t.close_now(&c);
        assert_eq!(t.view, View::Detail);
    });
}
#[test]
fn 다른_가장자리에_멈추면_따라간다() {
    with_ctx(|c| {
        let mut t = Tracker::default();
        open(&mut t, c);
        // 화면을 가로질러 왼쪽 끝으로 간다. 닿은 순간에는 그대로 있고, 멈춰 있으면 따라온다.
        t.pointer(c, 700., 600., false, Mods::default(), 1.);
        t.pointer(c, 1., 600., false, Mods::default(), 1.5);
        assert_eq!(t.want(c).1.unwrap().p, Place::T);
        t.pointer(c, 1., 600., false, Mods::default(), 1.8);
        assert_eq!(t.want(c).1.unwrap().p, Place::L);
        // 가장자리를 떠나지 않고 돌아가면 바로 따라온다.
        let mut t = Tracker::default();
        open(&mut t, c);
        for (i, (x, y)) in [(700., 1.), (400., 1.), (100., 1.), (1., 100.), (1., 400.), (1., 600.)].into_iter().enumerate() {
            t.pointer(c, x, y, false, Mods::default(), 1. + i as f64 * 0.1);
            t.want(c);
        }
        assert_eq!(t.want(c).1.unwrap().p, Place::L);
    });
}
#[test]
fn 여는_버튼은_상자_모양과_상관없이_마우스가_닿은_화면_끝에_있다() {
    let r = [0., 910., 1512., 982.];
    let env = Env { dock: Some((Place::B, r)), ..screen() };
    let layouts = Layouts::base(&["a".into(), "b".into(), "c".into()]);
    for box_form in [BoxForm::Slime, BoxForm::Float] {
        for dock_way in [DockWay::Behind, DockWay::Above, DockWay::Cover] {
            for (tap_form, tap_shape) in [TapForm::Slime, TapForm::Float].into_iter().flat_map(|f| [TapShape::Long, TapShape::Round, TapShape::Thin, TapShape::Arrow].map(|s| (f, s))) {
                let cfg = SlimeConfig { box_form, dock_way, tap_form, tap_shape, open: Open::Click, ..Default::default() };
                let c = Ctx { env: &env, cfg: &cfg, layouts: &layouts, view: View::Glance, detail_rows: &[3, 3, 2], simple: 3 };
                for (x, y) in [(500., 981.), (1., 500.), (1511., 500.), (300., 1.), (756., 1.), (1., 1.), (150., 1.), (1., 150.), (1511., 981.)] {
                    let mut t = Tracker::default();
                    t.pointer(&c, x, y, false, Mods::default(), 0.);
                    let (phase, l) = t.want(&c);
                    let l = l.unwrap();
                    let what = format!("{box_form:?} {dock_way:?} {tap_form:?} {tap_shape:?} {x},{y}");
                    assert_eq!(phase, Phase::Peek, "{what}");
                    // 화면 끝에 닿은 채로도 눌린다.
                    assert!(t.near_bump(&c, x, y), "{what}");
                    let mut m = Motion::default();
                    m.retarget(&c, phase, Some(&l), t.peek.as_ref());
                    for _ in 0..120 { m.step(1. / 60., false, l.k == Kind::V, l.k == Kind::C, 0., false); }
                    let o = m.outline(&c, &l, phase, true);
                    let b = o.iter().flatten().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, p| [b[0].min(p.0), b[1].min(p.1), b[2].max(p.0), b[3].max(p.1)]);
                    let far = (b[0] - x).max(x - b[2]).max(0.).hypot((b[1] - y).max(y - b[3]).max(0.));
                    // 노치 뒤에서는 노치 옆으로 비킨다.
                    let notch = x == 756. && y == 1.;
                    // 꼭짓점에서는 버튼이 화면 밖으로 나가지 않게 조금 물러난다.
                    let corner = x.min(1512. - x).max(y.min(982. - y)) < 2.;
                    assert!(far < if notch { 200. } else if corner { 30. } else { 10. }, "{what} 거리 {far}");
                    assert!(t.press(&c, x, y, 1.), "{what}");
                }
            }
        }
    }
}
#[test]
fn 세로로_바꾸지_않으면_옆면에도_가로_배치가_나온다() {
    let env = screen();
    let layouts = Layouts::base(&["a".into(), "b".into(), "c".into()]);
    for box_form in [BoxForm::Slime, BoxForm::Float] {
        let cfg = SlimeConfig { box_form, v_turn: false, ..Default::default() };
        for view in [View::Glance, View::Detail] {
            let c = Ctx { env: &env, cfg: &cfg, layouts: &layouts, view, detail_rows: &[3, 3, 2], simple: 3 };
            let at = |p: Place| {
                let l = c.solve(&c.aim(p, false).unwrap(), false).unwrap();
                assert!(l.a[0] >= 0. && l.a[2] <= env.w && l.a[1] >= 0. && l.a[3] <= env.h, "{p:?} {:?}", l.a);
                l.items.iter().map(|i| (i.key(), i.x, i.y, i.w, i.h)).collect::<Vec<_>>()
            };
            assert_eq!(at(Place::L), at(Place::T));
            assert_eq!(at(Place::R), at(Place::T));
        }
    }
}
#[test]
fn 간단히_보기는_모든_자리에서_작고_같은_모양이다() {
    let env = screen();
    let layouts = Layouts::base(&["a".into(), "b".into(), "c".into(), "d".into()]);
    for box_form in [BoxForm::Slime, BoxForm::Float] {
        for header in [true, false] {
            let cfg = SlimeConfig { box_form, header, ..Default::default() };
            let mut c = Ctx { env: &env, cfg: &cfg, layouts: &layouts, view: View::Simple, detail_rows: &[3, 3, 2, 1], simple: 4 };
            let at = |c: &Ctx<'_>, p: Place| c.solve(&c.aim(p, false).unwrap(), false).unwrap();
            let want = at(&c, Place::T).items;
            assert_eq!(want.len(), 1 + header as usize);
            for p in [Place::B, Place::L, Place::R, Place::Tl, Place::Br] {
                assert_eq!(upright(&at(&c, p)), want, "{p:?}");
            }
            let small = at(&c, Place::T).a;
            c.view = View::Glance;
            let big = at(&c, Place::T).a;
            assert!(small[2] - small[0] < big[2] - big[0] && small[3] - small[1] < big[3] - big[1]);
        }
    }
}
#[test]
fn 배치가_다른_변으로_넘어갈_때_내용은_흩어지지_않고_상자에_붙어_나타난다() {
    let env = screen();
    let cfg = SlimeConfig::default();
    let layouts = Layouts::base(&["a".into(), "b".into(), "c".into()]);
    let c = Ctx { env: &env, cfg: &cfg, layouts: &layouts, view: View::Glance, detail_rows: &[3, 3, 2], simple: 3 };
    let at = |p: Place| c.solve(&c.aim(p, false).unwrap(), false).unwrap();
    for (from, to) in [(Place::B, Place::R), (Place::R, Place::B), (Place::T, Place::L)] {
        let mut m = Motion::default();
        let run = |m: &mut Motion, l: &Layout| m.step(1. / 60., true, l.k == Kind::V, l.k == Kind::C, 55., false);
        let (a, b) = (at(from), at(to));
        m.retarget(&c, Phase::Open, Some(&a), None);
        for _ in 0..120 { run(&mut m, &a); }
        let old = m.items.clone();
        m.retarget(&c, Phase::Open, Some(&b), None);
        assert!(m.swapping() && m.turning());
        let mut frames = 0;
        loop {
            let busy = run(&mut m, &b);
            frames += 1;
            assert!(frames < 90, "{from:?} {to:?}");
            if m.swapping() {
                assert_eq!(m.items, old);
                continue;
            }
            // 그림을 늦게 다 그려도 그때까지는 보이지 않는다.
            if frames < 12 { assert_eq!(m.content_alpha(&b, true), 0.); } else { m.painted(); }
            let off: Vec<_> = b.items.iter().map(|i| {
                let (x, y) = m.item_pos(&i.key()).unwrap();
                (x - b.ox - i.x * b.s, y - b.oy - i.y * b.s)
            }).collect();
            assert!(m.items.len() == b.items.len() && off.iter().all(|o| (o.0 - off[0].0).abs() < 0.5 && (o.1 - off[0].1).abs() < 0.5), "{off:?}");
            if !busy { break; }
        }
        assert_eq!(m.content_alpha(&b, true), 1.);
        assert!(!m.turning());
    }
}

#[test]
fn 보기를_바꿔도_머리줄은_제자리에_있다() {
    let layouts = layouts();
    let env = Env { w: 1728., h: 1117., menu_h: 32., ..Env::default() };
    let views = [View::Simple, View::Detail, View::Glance, View::Detail, View::Simple, View::Glance];
    for form in [BoxForm::Slime, BoxForm::Float] {
        for pos_mode in [PosMode::Cursor, PosMode::Fixed] {
            for p in [Place::T, Place::B, Place::L, Place::R, Place::Tl, Place::Tr, Place::Bl, Place::Br, Place::M] {
                let cfg = SlimeConfig { box_form: form, pos_mode, cshape: CornerShape::Rect, header: true, ..SlimeConfig::default() };
                let mut c = Ctx { env: &env, cfg: &cfg, layouts: &layouts, view: View::Glance, detail_rows: &[3, 3, 2, 2], simple: 4 };
                // 오른쪽 상자는 단추를 오른쪽 끝에 맞춘다.
                let at = |l: &Layout| {
                    let i = l.items.iter().find(|i| i.kind == ItemKind::Header)?;
                    Some((l.ox + (i.x + if l.p.right() { i.w } else { 0. }) * l.s, l.oy + i.y * l.s))
                };
                let mut t = Target { p, x: 800., y: 420., free: false, slide: false, key: false };
                let first = at(&c.solve(&t, false).unwrap()).unwrap();
                for v in views {
                    c.view = v;
                    if let Some(n) = c.pinned(&t, first, at) { t = n; }
                    let now = at(&c.solve(&t, false).unwrap()).unwrap();
                    assert!((now.0 - first.0).abs() < 0.01 && (now.1 - first.1).abs() < 0.01, "{form:?} {pos_mode:?} {p:?} {v:?}: {first:?} -> {now:?}");
                }
            }
        }
    }
}

#[test]
fn 자세히와_간단히는_고른_것만_고른_차례로_고른_열에_놓는다() {
    use um_core::slime::config::ViewSet;
    let ids: Vec<String> = ["claude", "gemini", "codex"].map(String::from).to_vec();
    let mut v = ViewSet { order: vec!["codex".into()], off: vec!["gemini".into()], limits_off: vec!["codex/weekly".into()], ..Default::default() };
    assert_eq!(ViewSet::default().pick(&ids), ids);
    assert_eq!(v.pick(&ids), ["codex", "claude"]);
    // 고른 AI가 모두 로그아웃돼 있어도 숨긴 AI는 나오지 않는다.
    assert!(v.pick(&["gemini".into()]).is_empty());
    v.forget("codex");
    assert_eq!(v, ViewSet { off: vec!["gemini".into()], ..Default::default() });

    let (env, layouts) = (screen(), Layouts::base(&ids));
    let size = |d: u8, s: u8, view, k| {
        let mut cfg = SlimeConfig::default();
        (cfg.detail_view.cols, cfg.simple_view.cols) = (d, s);
        let c = Ctx { env: &env, cfg: &cfg, layouts: &layouts, view, detail_rows: &[3, 3, 2], simple: 3 };
        if view == View::Detail { c.detail_size(k) } else { let (w, h, _) = c.card(); (w, h) }
    };
    // 자동은 예전 크기와 같다.
    assert_eq!(size(0, 0, View::Detail, Kind::V), size(1, 0, View::Detail, Kind::H));
    assert_eq!(size(0, 0, View::Detail, Kind::H), size(2, 0, View::Detail, Kind::V));
    assert_eq!(size(3, 0, View::Detail, Kind::H).0, 604.);
    assert_eq!(size(0, 0, View::Simple, Kind::H), size(0, 3, View::Simple, Kind::H));
    // 한 열이면 세 줄이 되고, AI보다 많은 열은 AI 수만큼만 넓다.
    let (one, six) = (size(0, 1, View::Simple, Kind::H), size(0, 6, View::Simple, Kind::H));
    assert!(one.0 < six.0 && one.1 - six.1 == 88., "{one:?} {six:?}");
    assert_eq!(six, size(0, 3, View::Simple, Kind::H));
}
#[test]
fn 간단히와_자세히를_고칠_때_ai_칸은_서로_겹치지_않고_옮기고_뺄_수_있다() {
    use um_core::slime::config::ViewSet;
    use um_core::slime::layout::parts;
    let env = screen();
    let ids: Vec<String> = ["a", "b", "c", "d", "e"].map(String::from).into();
    let rows = [3, 1, 2, 2, 1];
    let layouts = Layouts::base(&ids);
    for n in 1..=5 {
        let ais: Vec<_> = ids.iter().cloned().zip(rows).take(n).collect();
        for cols in 0..=6 {
            for view in [View::Simple, View::Detail] {
                let set = ViewSet { cols: if view == View::Detail { cols.min(3) } else { cols }, ..Default::default() };
                let cfg = SlimeConfig { simple_view: set.clone(), detail_view: set.clone(), ..Default::default() };
                let c = Ctx { env: &env, cfg: &cfg, layouts: &layouts, view, detail_rows: &rows[..n], simple: n };
                for p in [Place::T, Place::L] {
                    let l = c.solve(&c.aim(p, false).unwrap(), false).unwrap();
                    let cells: Vec<_> = l.items.iter().flat_map(|i| parts(i, &ais, set.cols)).collect();
                    assert_eq!(cells.len(), n);
                    let (w, h) = ((l.a[2] - l.a[0]) / l.s, (l.a[3] - l.a[1]) / l.s);
                    for (i, a) in cells.iter().enumerate() {
                        assert!(a.x >= 0. && a.y >= 0. && a.x + a.w <= w && a.y + a.h <= h, "{view:?} {n} {cols} {a:?} {w}x{h}");
                        assert!(a.w >= 46. && a.h >= 40., "{a:?}");
                        for b in &cells[i + 1..] {
                            assert!(a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y, "{view:?} {n} {cols}");
                        }
                    }
                }
            }
        }
    }
    let show = |v: &ViewSet| v.pick(&ids).concat();
    let mut v = ViewSet { off: vec!["c".into()], order: vec!["gone".into()], ..Default::default() };
    v.shift(&ids, "a", "d");
    assert_eq!((show(&v).as_str(), v.order.concat().as_str()), ("bdae", "bcdaegone"));
    v.shift(&ids, "e", "b");
    assert_eq!(show(&v), "ebda");
    for id in ["e", "b", "d", "a", "a"] { v.hide(&ids, id); }
    assert_eq!(show(&v), "a", "마지막 하나는 남는다");
    v.off.retain(|o| o != "b");
    assert_eq!(show(&v), "ba", "다시 넣으면 있던 차례로 온다");
}
