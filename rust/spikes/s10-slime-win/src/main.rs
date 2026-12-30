//! Windows에서 솟는 상자만 띄워 보는 시험 프로그램. 로그인도 설정 파일도 없이 보기용 숫자로 돈다.
//!
//!   s10-slime-win [--bar] [--clear 30] [--dock behind|above|cover|side|hide]
//!       화면 가장자리에 마우스를 대면 솟는다. Ctrl+Alt+U는 열고 닫기, Esc·Delete는 닫기, 콘솔에서 Ctrl+C로 끝낸다.
//!   s10-slime-win --png 폴더 [--bar] ...
//!       창 없이 여섯 자리의 모습을 그림으로 남긴다(맥에서도 된다. 배율 150%, 아래쪽 작업 표시줄 48pt).

use um_core::settings::BarFillMode;
use um_core::slime::config::{DockWay, Kind, Layouts, Material, Place, SlimeConfig};
use um_core::slime::edit;
use um_core::slime::layout::{Ctx, Env, Item, ItemKind, Layout, View};
use um_core::slime::motion::{Motion, Phase};
use um_core::slime::track::Tracker;
use um_render::slime::{self as draw, Action, AiData, ChartData, Limit, Look, Paint, SlimeData, TextTile, Words};

#[path = "../../../crates/um-platform/src/soft.rs"]
#[allow(dead_code)]
mod soft;

#[cfg_attr(not(windows), allow(dead_code))]
struct Demo { env: Env, cfg: SlimeConfig, layouts: Layouts, rows: Vec<usize>, data: SlimeData, tracker: Tracker, motion: Motion, shown: (Phase, Option<Layout>), fill: [f64; 4], look: Look }

fn sample() -> SlimeData {
    let limit = |slot, label: &str, used, hours| Limit { slot, color: [0.3, 0.7, 0.72, 1.0], label: label.into(), used, hours_left: Some(hours), reset_at: None, window: if slot == 0 { 5.0 } else { 168.0 } };
    let ais: Vec<AiData> = [("claude", "Claude", [0.85, 0.47, 0.34, 1.0], 38.0, 2.2, 55.0, 78.0), ("gemini", "Gemini", [0.26, 0.52, 0.96, 1.0], 4.0, 4.6, 7.0, 122.0),
        ("codex", "Codex", [0.06, 0.64, 0.5, 1.0], 78.0, 0.8, 46.0, 57.0), ("grok", "Grok", [0.6, 0.62, 0.68, 1.0], 22.0, 1.1, 31.0, 97.0)].into_iter().map(|(id, name, color, five, h, week, wh)| {
        let (five, weekly) = (limit(0, "5시간", five, h), limit(1, "주간", week, wh));
        AiData { id: id.into(), name: name.into(), plan: Some("Pro".into()), color, failed: false, items: vec![five.clone(), weekly.clone()], five: Some(five), weekly: Some(weekly), extra: vec![] }
    }).collect();
    let two = |s: &str| (s.to_string(), s.to_string());
    let tile = |l: &str, v: &str, n: &str| TextTile { label: two(l), value: two(v), note: two(n) };
    SlimeData {
        trends: ais.iter().enumerate().map(|(k, a)| ChartData { ai: a.id.clone(), name: a.name.clone(), title_wide: format!("{} 24시간", a.name),
            points: (0..=48).map(|i| { let t = i as f64 / 48.0; (t, (t * (3.0 + k as f64)).fract() * 80.0) }).collect() }).collect(),
        reset: ais.iter().map(|a| (a.id.clone(), tile("초기화", "2시간 14분", &a.name))).collect(),
        pace: ais.iter().map(|a| (a.id.clone(), tile("소진 예상", "여유 있음", &a.name))).collect(),
        tokens: tile("오늘 토큰", "4.2M", "어제 1M"), main: "claude".into(), words: Words::default(), ais, ..Default::default()
    }
}

/// 명령줄에서 `--이름 값`.
fn arg(name: &str) -> Option<String> { let a: Vec<String> = std::env::args().collect(); a.iter().position(|v| v == name).map(|i| a.get(i + 1).cloned().unwrap_or_default()) }

fn config() -> SlimeConfig {
    let dock_way = match arg("--dock").as_deref() { Some("above") => DockWay::Above, Some("cover") => DockWay::Cover, Some("side") => DockWay::Side, Some("hide") => DockWay::Hide, _ => DockWay::Behind };
    SlimeConfig {
        mat: if arg("--bar").is_some() { Material::Bar } else { Material::Solid }, clear: arg("--clear").and_then(|v| v.parse().ok()).unwrap_or(0.0), dock_way,
        places: [Place::T, Place::B, Place::L, Place::R, Place::Tl, Place::Tr, Place::Bl, Place::Br].to_vec(), ..Default::default()
    }
}

impl Demo {
    fn new(env: Env, cfg: SlimeConfig, fill: [f64; 4], light: bool) -> Self {
        let data = sample();
        let mut layouts = Layouts::base(&data.ais.iter().map(|a| a.id.clone()).collect::<Vec<_>>());
        layouts.v = edit::tall(&layouts.h);
        let look = match cfg.mat { Material::Bar if light => Look::Light, Material::Bar => Look::Glass, _ => Look::Solid };
        Self { env, cfg, layouts: edit::snug(layouts), rows: data.ais.iter().map(|a| a.items.len()).collect(), data, tracker: Tracker::default(), motion: Motion::default(), shown: (Phase::Closed, None), fill, look }
    }
    fn ctx(&self) -> Ctx<'_> { Ctx { env: &self.env, cfg: &self.cfg, layouts: &self.layouts, view: self.tracker.view, detail_rows: &self.rows } }
    fn paint(&self) -> Paint<'_> {
        Paint { cfg: &self.cfg, words: &self.data.words, fill: BarFillMode::Remaining, look: self.look, detail: self.tracker.view == View::Detail, hover: None,
            wide_tools: self.shown.1.as_ref().is_some_and(|l| l.items.iter().any(|i| i.kind == ItemKind::Header && i.w >= 84.0)), chart_nav: true, edit: None }
    }
    fn render(&self, i: &Item, l: &Layout, scale: f64) -> tiny_skia::Pixmap { draw::render_item(i, &self.data, &self.paint(), (scale * l.s) as f32) }
    #[cfg_attr(not(windows), allow(dead_code))]
    fn hit(&self, x: f64, y: f64) -> Option<Action> {
        let l = self.shown.1.as_ref()?;
        l.items.iter().rev().find_map(|i| draw::hit(i, &self.paint(), (x - l.ox) / l.s - i.x, (y - l.oy) / l.s - i.y))?.action
    }
}

fn shots(dir: &str) {
    let (w, h, bar, scale) = (1280.0, 720.0, 48.0, 1.5);
    let cfg = config();
    let same = cfg.mat == Material::Bar && cfg.dock_way == DockWay::Behind;
    let tone = [0.13, 0.14, 0.17, 1.0];
    let env = Env { w, h, windows: true, task_h: if same { bar } else { 0.0 }, dock: (!same).then_some((Place::B, [0.0, h - bar, w, h])), ..Env::default() };
    let fill = if cfg.mat == Material::Bar { tone } else { [0.0, 0.0, 0.0, 1.0 - cfg.clear / 100.0] };
    for (p, name) in [(Place::T, "t"), (Place::B, "b"), (Place::L, "l"), (Place::R, "r"), (Place::Tl, "tl"), (Place::Br, "br")] {
        let mut d = Demo::new(env.clone(), cfg.clone(), fill, false);
        let ctx = d.ctx();
        let Some(l) = ctx.aim(p, false).and_then(|t| ctx.solve(&t, false).ok()) else { println!("{name}: 뜨지 않음"); continue };
        let mut m = Motion::default();
        m.retarget(&ctx, Phase::Open, Some(&l), None);
        for _ in 0..240 { m.step(1.0 / 60.0, true, l.k == Kind::V, l.k == Kind::C, d.cfg.bounce, false); }
        let outline = m.outline(&ctx, &l, Phase::Open, false);
        d.shown = (Phase::Open, Some(l.clone()));
        let imgs: Vec<_> = l.items.iter().map(|i| (d.render(i, &l, scale), m.item_pos(&i.key()).unwrap())).collect();
        let items: Vec<_> = imgs.iter().map(|(p, (x, y))| (p.as_ref(), *x, *y)).collect();
        let t = std::time::Instant::now();
        let f = soft::compose(&outline, scale, (w * scale, h * scale), d.fill, 1.0, &items).unwrap();
        println!("{name}: {}x{} 합치기 {:.1}ms", f.pixmap.width(), f.pixmap.height(), t.elapsed().as_secs_f64() * 1000.0);
        let mut screen = tiny_skia::Pixmap::new((w * scale) as u32, (h * scale) as u32).unwrap();
        screen.fill(tiny_skia::Color::from_rgba8(92, 128, 158, 255));
        let mut paint = tiny_skia::Paint::default();
        paint.set_color(tiny_skia::Color::from_rgba(tone[0] as f32, tone[1] as f32, tone[2] as f32, 1.0).unwrap());
        let strip = tiny_skia::Rect::from_xywh(0.0, ((h - bar) * scale) as f32, (w * scale) as f32, (bar * scale) as f32).unwrap();
        let put = |s: &mut tiny_skia::Pixmap| s.draw_pixmap(f.x, f.y, f.pixmap.as_ref(), &Default::default(), Default::default(), None);
        // 뒤로 솟을 때만 작업 표시줄이 앞에 온다.
        if d.cfg.dock_way != DockWay::Behind { screen.fill_rect(strip, &paint, Default::default(), None); put(&mut screen); } else { put(&mut screen); screen.fill_rect(strip, &paint, Default::default(), None); }
        screen.save_png(std::path::Path::new(dir).join(format!("{name}.png"))).unwrap();
    }
}

#[cfg(windows)]
mod live;

fn main() {
    if let Some(dir) = arg("--png") { return shots(&dir); }
    #[cfg(windows)]
    live::run();
    #[cfg(not(windows))]
    eprintln!("창은 Windows에서만 뜹니다. --png 폴더로 그림을 뽑을 수 있습니다.");
}
