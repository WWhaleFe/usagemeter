//! 실제 창으로 띄우기. 앱의 `slime.rs`에서 설정·편집·미리보기를 뺀 뼈대다.

use std::cell::RefCell;
use std::rc::Rc;

use um_platform::display::{self, DisplayInfo, TaskbarSide};
use um_platform::keys::{self, Combo, DeleteWatch, HotKey};
use um_platform::mouse::{MouseKind, MouseMonitor, cursor_position};
use um_platform::slime::{Backdrop, SlimeWindow, Ticker, media_time, reduce_flags};
use um_platform::wallpaper;

use super::*;

struct Live { demo: Demo, win: SlimeWindow, d: DisplayInfo, last: f64, slow: f64, esc: Option<HotKey>, del: Option<DeleteWatch> }

pub fn run() {
    use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
    use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, GetMessageW, MSG, TranslateMessage};
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) }.expect("DPI 설정");
    let d = display::displays().into_iter().next().expect("화면이 없습니다");
    let cfg = config();
    let (w, h) = (d.width_pt, d.height_pt);
    let bar = d.taskbar.filter(|t| t.thickness > 0.0);
    let same = cfg.mat == Material::Bar && cfg.dock_way == DockWay::Behind && bar.is_some_and(|t| t.side == TaskbarSide::Bottom);
    let dock = bar.filter(|_| !same).and_then(|t| Some(match t.side {
        TaskbarSide::Bottom => (Place::B, [0.0, h - t.thickness, w, h]),
        TaskbarSide::Left => (Place::L, [0.0, 0.0, t.thickness, h]),
        TaskbarSide::Right => (Place::R, [w - t.thickness, 0.0, w, h]),
        TaskbarSide::Top => return None,
    }));
    let env = Env { w, h, windows: true, task_h: if same { bar.unwrap().thickness } else { 0.0 }, dock, ..Env::default() };
    let (x, y) = d.to_global(w / 2.0, h / 2.0);
    let source = wallpaper::source(x, y).expect("작업 표시줄 색");
    let strip = wallpaper::strip(&source.0, source.1, w, h, 48.0).expect("작업 표시줄 색");
    let [r, g, b] = strip.mean();
    let fill = if cfg.mat == Material::Bar { [r, g, b, 1.0] } else { [0.0, 0.0, 0.0, 1.0 - cfg.clear / 100.0] };
    println!("화면 {w}x{h}pt 배율 {} 작업 표시줄 {bar:?} 색 {} (동작 줄이기, 투명 끄기) {:?}", d.scale, source.0, reduce_flags());

    let mut win = SlimeWindow::new().expect("상자 창");
    win.place(d.strip_frame(0.0, 0.0, w, h), d.scale);
    win.set_look(fill, Backdrop::None, false);
    let live = Rc::new(RefCell::new(Live { demo: Demo::new(env, cfg, fill, strip.light()), win, d, last: 0.0, slow: 0.0, esc: None, del: None }));
    um_platform::keep_strips_on_top();

    let l = live.clone();
    let _hot = HotKey::register(Combo::CTRL_OPT_U, move || { let mut l = l.borrow_mut(); let now = media_time(); l.with(|t, c| { t.hotkey(c, now); }); });
    if _hot.is_none() { println!("Ctrl+Alt+U는 다른 프로그램이 쓰고 있습니다"); }
    let clicks = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let seen = clicks.clone();
    let _mouse = MouseMonitor::start(move |x, y, kind| if kind != MouseKind::Move { seen.lock().unwrap().push((x, y, kind)); });
    let l = live.clone();
    let _ticker = Ticker::start(x, y, move |t| {
        // 키 등록을 풀고 거는 일은 상자를 빌리지 않은 채로 한다.
        let open = {
            let mut l = l.borrow_mut();
            for c in clicks.lock().unwrap().drain(..) { l.click(c); }
            l.tick(t);
            l.demo.shown.0 == Phase::Open
        };
        if open == l.borrow().esc.is_some() { return; }
        let close = |l: &Rc<RefCell<Live>>| { let l = l.clone(); move || l.borrow_mut().with(|t, c| t.close_now(c)) };
        let keys = if open { (HotKey::register(Combo::ESC, close(&l)), Some(DeleteWatch::start(close(&l)))) } else { (None, None) };
        let old = { let mut l = l.borrow_mut(); (std::mem::replace(&mut l.esc, keys.0), std::mem::replace(&mut l.del, keys.1)) };
        drop(old);
    }).expect("화면 주기");
    println!("화면 가장자리에 마우스를 대 보세요. Ctrl+C로 끝냅니다.");
    let mut msg = MSG::default();
    while unsafe { GetMessageW(&mut msg, None, 0, 0) }.0 > 0 { unsafe { let _ = TranslateMessage(&msg); DispatchMessageW(&msg); } }
}

impl Live {
    fn with(&mut self, f: impl FnOnce(&mut Tracker, &Ctx<'_>)) {
        let Demo { env, cfg, layouts, rows, tracker, .. } = &mut self.demo;
        let view = tracker.view;
        f(tracker, &Ctx { env, cfg, layouts, view, detail_rows: rows });
    }

    fn click(&mut self, (x, y, kind): (f64, f64, MouseKind)) {
        let Some((x, y)) = self.d.to_local(x, y) else { return };
        if !self.demo.tracker.interactive_at(x, y) { let now = media_time(); return self.with(|t, c| { t.press(c, x, y, now); }); }
        let hit = self.demo.hit(x, y);
        println!("클릭 {x:.0},{y:.0} {kind:?} {hit:?}");
        match hit {
            _ if kind == MouseKind::RightDown => self.with(|t, c| t.close_now(c)),
            Some(Action::Close) => self.with(|t, c| t.close_now(c)),
            Some(a @ (Action::Glance | Action::Detail)) => {
                self.with(|t, c| { t.set_view(c, if a == Action::Detail { View::Detail } else { View::Glance }); });
                self.win.retain_items(|_| false);
            }
            _ => {}
        }
    }

    fn tick(&mut self, now: f64) {
        let began = std::time::Instant::now();
        let dt = if self.last > 0.0 { (now - self.last).clamp(0.0, 0.033) } else { 1.0 / 60.0 };
        self.last = now;
        let at = cursor_position().and_then(|(x, y)| self.d.to_local(x, y));
        let (alt, ctrl, meta, shift) = keys::modifiers();
        let delay = self.demo.cfg.close_delay;
        self.with(|t, c| {
            match at { Some((x, y)) => t.pointer(c, x, y, keys::mouse_down(), um_core::slime::track::Mods { alt, ctrl, meta, shift }, now), None => t.leave(now, delay) }
            t.tick(c, now);
        });
        self.win.set_interactive(at.is_some_and(|(x, y)| self.demo.tracker.interactive_at(x, y)));
        let mut want = (Phase::Closed, None);
        self.with(|t, c| want = t.want(c));
        let peek = self.demo.tracker.peek;
        if want != self.demo.shown || want.0 == Phase::Peek {
            let Demo { env, cfg, layouts, rows, tracker, motion, .. } = &mut self.demo;
            motion.retarget(&Ctx { env, cfg, layouts, view: tracker.view, detail_rows: rows }, want.0, want.1.as_ref(), peek.as_ref());
            if self.demo.shown.0 == Phase::Closed && want.0 != Phase::Closed { self.win.show(); }
            if let Some(l) = &want.1 { self.win.set_under(self.demo.cfg.dock_way == DockWay::Behind && self.demo.env.dock.is_some_and(|(p, _)| p == l.p), false); }
            self.demo.shown = want;
        }
        let phase = self.demo.shown.0;
        let Some(l) = self.demo.shown.1.clone().or_else(|| self.demo.tracker.last.as_ref().map(|l| l.1.clone())) else { return };
        let visible = matches!(phase, Phase::Open | Phase::Toast);
        let moving = self.demo.motion.step(dt, visible, l.k == Kind::V, l.k == Kind::C, self.demo.cfg.bounce, reduce_flags().0);
        if phase == Phase::Closed && !moving { if self.win.is_visible() { self.win.hide(); } return; }
        if visible {
            for i in &l.items {
                let key = i.key();
                if self.win.has_item(&key) { continue; }
                let p = self.demo.render(i, &l, self.d.scale);
                self.win.set_item(&key, p.data(), p.width(), p.height(), self.d.scale).expect("항목 그림");
            }
        }
        let ctx = self.demo.ctx();
        let outline = self.demo.motion.outline(&ctx, &l, phase, false);
        let keys: Vec<_> = l.items.iter().filter_map(|i| { let k = i.key(); self.demo.motion.item_pos(&k).map(|(x, y)| (k, x, y)) }).collect();
        let items: Vec<_> = keys.iter().map(|(k, x, y)| (k.as_str(), *x, *y)).collect();
        self.win.frame(&outline, &[], ctx.work(), self.demo.motion.content_alpha(&l, visible), &items);
        // 한 틀이 화면 주기를 넘기면 알린다.
        let ms = began.elapsed().as_secs_f64() * 1000.0;
        if ms > 16.0 && now - self.slow > 1.0 { self.slow = now; println!("느린 틀 {ms:.1}ms"); }
    }
}
