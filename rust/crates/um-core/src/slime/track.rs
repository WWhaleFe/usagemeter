//! 외부 시계(초)로 여닫는 마우스 상태 기계.
use super::{
    Rect,
    config::{CloseBy, HotAt, ModKey, Mode, Open, Place, TapAt},
    layout::{Ctx, Layout, TOUCH, Target, View, clamp, in_rect},
    motion::Phase,
};

#[derive(Debug, Clone, Copy, Default)]
pub struct Mods {
    pub alt: bool,
    pub ctrl: bool,
    pub meta: bool,
    pub shift: bool,
}
impl Mods {
    fn held(self, k: ModKey) -> bool {
        match k {
            ModKey::Alt => self.alt,
            ModKey::Ctrl => self.ctrl,
            ModKey::Meta => self.meta,
            ModKey::Shift => self.shift,
        }
    }
}
#[derive(Debug, Clone, Default)]
pub struct Tracker {
    pub hover: Option<Target>,
    pub peek: Option<Target>,
    pub view: View,
    /// 열 때마다 처음 보일 화면.
    pub base: View,
    pub mute: bool,
    pub t_in: Option<f64>,
    pub t_out: Option<f64>,
    pub toast_until: Option<f64>,
    pub mouse: (f64, f64),
    pub cur_tg: Option<Target>,
    pub last: Option<(Phase, Layout)>,
    pub blocked: bool,
    mods: Mods,
    close_press: bool,
    /// 마우스가 마지막으로 움직인 자리와 시각.
    still: ((f64, f64), f64),
    /// 상자가 마우스를 따라 가장자리에 있던 마지막 시각.
    edge_at: f64,
}
const BAND: f64 = 96.;
/// 메뉴바가 있는 위쪽 끝은 메뉴를 누르러 가다 스치기 쉬워 이만큼은 머물러야 열린다(초).
const MENU_DWELL: f64 = 0.4;
/// 단축키로 열면 마우스가 상자 밖에 있으므로 적어도 이만큼 보여 준다(초).
const KEY_HOLD: f64 = 4.;
/// 열린 채 마우스가 이만큼 움직이지 않으면 자리를 비운 것으로 보고 닫는다(초).
const IDLE: f64 = 8.;
/// 손이 흔들려 가장자리에서 잠깐 떨어져도 이어진 것으로 보는 시간(초).
const EDGE_GAP: f64 = 0.3;
impl Tracker {
    fn context<'a>(&self, ctx: &'a Ctx<'a>) -> Ctx<'a> {
        Ctx {
            env: ctx.env,
            cfg: ctx.cfg,
            layouts: ctx.layouts,
            view: self.view,
            detail_rows: ctx.detail_rows,
            simple: ctx.simple,
        }
    }
    fn how(&self, ctx: &Ctx<'_>) -> Open {
        match ctx.cfg.open {
            Open::Mod => {
                if self.mods.held(ctx.cfg.mod_key) {
                    Open::Hover
                } else {
                    Open::Off
                }
            }
            o => o,
        }
    }
    fn open_peek(&mut self, ctx: &Ctx<'_>, now: f64) {
        if let Some(p) = self.peek.take() {
            let c = self.context(ctx);
            let t = Some(c.landing(p)).filter(|t| c.solve(t, false).is_ok()).unwrap_or(p);
            if t.key {
                self.t_out = Some(Self::hold(ctx, now));
            }
            self.hover = Some(t);
            self.cur_tg = Some(t);
            self.t_in = None;
        }
    }
    /// 마우스가 상자 밖에 있어도 보여 줄 시각.
    fn hold(ctx: &Ctx<'_>, now: f64) -> f64 {
        now + KEY_HOLD.max(ctx.cfg.close_delay as f64 / 1000.)
    }
    fn shut(&mut self) {
        self.t_out = None;
        self.hover = None;
        self.view = self.base;
    }
    pub fn want(&mut self, ctx: &Ctx<'_>) -> (Phase, Option<Layout>) {
        let c = self.context(ctx);
        let mut result = (Phase::Closed, None);
        if !(self.blocked && ctx.cfg.menu_away) && ctx.cfg.mode != Mode::Line {
            if self.toast_until.is_some() {
                for p in [Place::T, Place::Tr, Place::R, Place::L, Place::B]
                    .into_iter()
                    .chain(ctx.cfg.places.iter().copied())
                {
                    if !ctx.cfg.places.contains(&p) {
                        continue;
                    }
                    if let Some(t) = c.aim(p, true)
                        && let Ok(l) = c.solve(&t, true)
                    {
                        result = (Phase::Toast, Some(l));
                        break;
                    }
                }
            }
            if result.1.is_none() {
                let target = self
                    .hover
                    .map(|t| (Phase::Open, t))
                    .or(self.peek.map(|t| (Phase::Peek, t)));
                if let Some((phase, t)) = target
                    && let Ok(l) = c.solve(&t, false)
                {
                    result = (phase, Some(l));
                }
            }
        }
        if let Some(l) = &result.1 {
            self.last = Some((result.0, l.clone()));
        } else if let Some((p, _)) = &mut self.last {
            *p = Phase::Closed;
        }
        result
    }
    pub fn interactive_at(&self, x: f64, y: f64) -> bool {
        self.last.as_ref().is_some_and(|(p, l)| {
            *p == Phase::Open && (in_rect(l.a, x, y, 0.) || in_rect(l.b, x, y, 0.))
        })
    }
    fn reach(ctx: &Ctx<'_>, r: Rect, p: Place) -> Rect {
        if p == Place::M {
            return r;
        }
        // 떨어진 상자까지 가는 길(메뉴바, Dock 두께와 간격)은 얼마든 이어진 것으로 본다.
        let band = if ctx.cfg.floats() { f64::INFINITY } else { BAND };
        [
            if p.left() && r[0] < band { 0. } else { r[0] },
            if p.top() && r[1] < band { 0. } else { r[1] },
            if p.right() && r[2] > ctx.env.w - band {
                ctx.env.w
            } else {
                r[2]
            },
            if p.bottom() && r[3] > ctx.env.h - band {
                ctx.env.h
            } else {
                r[3]
            },
        ]
    }
    fn inside(ctx: &Ctx<'_>, l: &Layout, x: f64, y: f64) -> bool {
        if in_rect(l.ea, x, y, 14.) || in_rect(l.eb, x, y, 14.) {
            return true;
        }
        let a = l.a;
        let r = if l.p == Place::M {
            None
        } else if ctx.cfg.floats() {
            Some(Self::reach(ctx, a, l.p))
        } else if l.isl.is_some() {
            Some([a[0], 0., a[2], a[3]])
        } else {
            match l.p {
                Place::B => Some([a[0], a[1], a[2], ctx.env.h]),
                Place::L => Some([0., a[1], a[2], a[3]]),
                Place::R => Some([a[0], a[1], ctx.env.w, a[3]]),
                _ => None,
            }
        };
        r.is_some_and(|r| in_rect(r, x, y, 0.))
    }
    fn edge_points(ctx: &Ctx<'_>, x: f64, y: f64) -> ([(f64, f64); 4], usize) {
        let d = [y, ctx.env.h - y, x, ctx.env.w - x];
        let mut i = 0;
        for j in 1..4 {
            if d[j] < d[i] {
                i = j;
            }
        }
        (
            [(x, 1.), (x, ctx.env.h - 1.), (1., y), (ctx.env.w - 1., y)],
            i,
        )
    }
    /// 열린 상자를 마우스가 있는 자리로 옮길 목표. 꼭짓점 상자는 자리가 정해져 있어 그대로 둔다.
    fn tow(ctx: &Ctx<'_>, g: Target, l: Option<&Layout>) -> Option<Target> {
        let mid = Target { slide: true, ..g };
        ctx.solve(&mid, false).ok()?;
        (!(g.p.is_corner() && l.is_some_and(|l| l.p == g.p))).then_some(mid)
    }
    /// 상자가 붙은 변의 화면 끝, 또는 떨어진 상자와 그 변 사이에 마우스가 있는가.
    fn along(ctx: &Ctx<'_>, l: &Layout, x: f64, y: f64) -> bool {
        let (d, near) = match l.p {
            Place::T => (y, l.a[1]),
            Place::B => (ctx.env.h - y, ctx.env.h - l.a[3]),
            Place::L => (x, l.a[0]),
            Place::R => (ctx.env.w - x, ctx.env.w - l.a[2]),
            _ => return false,
        };
        d < TOUCH || ctx.cfg.floats() && d < near && d >= near - ctx.cfg.float_gap
    }
    pub fn near_bump(&self, ctx: &Ctx<'_>, x: f64, y: f64) -> bool {
        let Some((Phase::Peek, l)) = &self.last else {
            return false;
        };
        let Some(t) = self.peek else {
            return false;
        };
        // 화면 끝에 닿아 있으면 버튼이 옆으로 비켜 있어도 누른 것으로 본다.
        if ctx.cfg.open == Open::Click && ctx.zone_at(x, y, false).is_some() {
            return true;
        }
        let tap = ctx.tap(l, t.x, t.y);
        if ctx.cfg.open == Open::Click {
            // 버튼에서 가까운 화면 끝까지만 받는다. 그 옆의 Dock과 메뉴는 그대로 누를 수 있다.
            let far = |v: f64, d: f64, edge: f64| if d > 0. { v.min(0.) } else if d < 0. { v.max(edge) } else { v };
            let reach = |q: Rect| {
                let (dx, dy) = tap.dir;
                [far(q[0], dx.max(0.), 0.), far(q[1], dy.max(0.), 0.), far(q[2], dx.min(0.), ctx.env.w), far(q[3], dy.min(0.), ctx.env.h)]
            };
            return in_rect(reach(tap.a), x, y, 8.) || in_rect(reach(tap.b), x, y, 8.);
        }
        let (a, b) = (tap.a, tap.b);
        let f = |q: Rect| {
            [
                q[0].min(if l.p.left() { 0. } else { 1e9 }),
                q[1].min(if l.p.top() { 0. } else { 1e9 }),
                q[2].max(if l.p.right() { ctx.env.w } else { 0. }),
                q[3].max(if l.p.bottom() { ctx.env.h } else { 0. }),
            ]
        };
        in_rect(f(a), x, y, 12.) || in_rect(f(b), x, y, 12.)
    }
    pub fn pointer(&mut self, ctx: &Ctx<'_>, x: f64, y: f64, down: bool, mods: Mods, now: f64) {
        self.mouse = (x, y);
        if self.hover.is_none() || (x - self.still.0.0).abs().max((y - self.still.0.1).abs()) > 1. {
            self.still = ((x, y), now);
        }
        self.mods = mods;
        self.close_press = ctx.cfg.close_by == CloseBy::Press;
        if ctx.cfg.mode == Mode::Line || self.blocked && ctx.cfg.menu_away {
            return;
        }
        let c = self.context(ctx);
        let mut z = c.zone_at(x, y, down);
        if self.mute {
            if z.is_some() {
                return;
            }
            self.mute = false;
        }
        if let Some(hover) = self.hover {
            if !self.close_press && now - self.still.1 >= IDLE {
                self.close_now(&c);
                return;
            }
            if hover.key {
                if self.interactive_at(x, y) {
                    self.t_out = None;
                } else if z.is_some() && ctx.cfg.box_away() {
                    // 떨어진 버튼에 마우스를 두고 있는 동안은 닫지 않고, 떠난 뒤 상자까지 갈 시간을 준다.
                    self.t_out = Some(Self::hold(ctx, now));
                } else {
                    self.wait_out(now, ctx.cfg.close_delay);
                }
                return;
            }
            let l = self.last.as_ref().map(|(_, l)| l);
            let over = self.last.as_ref().is_some_and(|(p, l)| {
                *p == Phase::Open
                    && (in_rect(Self::reach(&c, l.a, l.p), x, y, 6.)
                        || in_rect(Self::reach(&c, l.b, l.p), x, y, 6.))
            });
            if ctx.cfg.glide
                && ctx.cfg.tap_at == TapAt::Edge
                && !(down && ctx.cfg.drag_off)
            {
                let g = c.zone_at(x, y, false);
                let deep = g.is_some_and(|g| {
                    g.p.is_corner()
                        && l.is_none_or(|l| g.p != l.p)
                        && x.min(ctx.env.w - x) < 14.
                        && y.min(ctx.env.h - y) < 14.
                });
                // 변을 따라 움직이는 동안은 늘 마우스를 가운데에 둔다. 상자 안으로 들어오면 멈춰 누르기 쉽다.
                if !deep && let Some(l) = l.filter(|l| Self::along(&c, l, x, y)) && (over || g.is_none()) {
                    let n = Target { p: l.p, x, y, free: false, slide: true, key: false };
                    if c.solve(&n, false).is_ok() {
                        self.hover = Some(n);
                        self.cur_tg = Some(n);
                    }
                    self.edge_at = now;
                    self.t_out = None;
                    return;
                }
                if over && !deep {
                    self.t_out = None;
                    return;
                }
                // 가장자리를 떠나지 않았거나, 다른 가장자리에 가서 멈췄다.
                let come = now - self.edge_at < EDGE_GAP
                    || now - self.still.1 >= ctx.cfg.delay as f64 / 1000.;
                if let Some(g) = g.filter(|_| come) {
                    self.edge_at = now;
                    let n = Self::tow(&c, g, l);
                    self.t_out = None;
                    if let Some(n) = n {
                        self.hover = Some(n);
                        self.cur_tg = Some(n);
                    }
                    return;
                }
            }
            if self
                .last
                .as_ref()
                .is_some_and(|(p, l)| *p == Phase::Open && Self::inside(&c, l, x, y))
            {
                self.t_out = None;
            } else {
                self.wait_out(now, ctx.cfg.close_delay);
            }
            return;
        }
        let how = self.how(&c);
        if how == Open::Off {
            z = None;
        }
        if let Some(z) = z {
            if c.solve(&z, false).is_err() {
                if self.peek.is_some() {
                    self.peek = None;
                    self.t_in = None;
                }
                return;
            }
            if self.peek.is_none() && how == Open::Hover {
                self.t_in = Some(
                    now + if ctx.cfg.open == Open::Mod {
                        0.
                    } else if y < TOUCH && ctx.env.menu_h > 0. {
                        MENU_DWELL.max(ctx.cfg.delay as f64 / 1000.)
                    } else {
                        ctx.cfg.delay as f64 / 1000.
                    },
                );
            }
            self.peek = Some(z);
        } else if self.peek.is_some() {
            if how == Open::Click && self.near_bump(&c, x, y) {
                return;
            }
            self.peek = None;
            self.t_in = None;
        } else if self
            .last
            .as_ref()
            .is_some_and(|(p, l)| *p == Phase::Open && l.p != Place::M)
            && self.interactive_at(x, y)
        {
            self.hover = self.last.as_ref().and_then(|(_, l)| c.aim(l.p, false)).map(|t| c.landing(t));
        }
    }
    pub fn press(&mut self, ctx: &Ctx<'_>, x: f64, y: f64, now: f64) -> bool {
        if self.blocked && ctx.cfg.menu_away || ctx.cfg.mode == Mode::Line {
            return false;
        }
        if self.peek.is_some() && self.how(ctx) == Open::Click {
            self.open_peek(ctx, now);
            true
        } else if self.peek.is_some() {
            // 열리기 전에 눌렀으면 그 자리의 메뉴를 쓰려는 것이다.
            self.close_now(ctx);
            false
        } else if self.hover.is_some() && !self.interactive_at(x, y) {
            self.close_now(ctx);
            true
        } else {
            false
        }
    }
    pub fn leave(&mut self, now: f64, delay_ms: u32) {
        if self.peek.take().is_some() {
            self.t_in = None;
        }
        if self.hover.is_some() {
            self.wait_out(now, delay_ms);
        }
    }
    /// 벗어난 때부터 닫힐 시각을 한 번만 잡는다.
    fn wait_out(&mut self, now: f64, delay_ms: u32) {
        if !self.close_press && self.t_out.is_none() {
            self.t_out = Some(now + delay_ms as f64 / 1000.);
        }
    }
    /// 상자 안에서 무언가 눌렀다. 마우스가 멈춰 있어도 쓰는 중으로 본다.
    pub fn touch(&mut self, now: f64) {
        self.still.1 = now;
    }
    pub fn close_now(&mut self, ctx: &Ctx<'_>) {
        self.t_in = None;
        self.t_out = None;
        self.peek = None;
        // 마우스가 상자 안에 있어도 곧바로 다시 열리지 않게 닫힌 것으로 적는다.
        if let Some((p, _)) = &mut self.last {
            *p = Phase::Closed;
        }
        self.mute = ctx.zone_at(self.mouse.0, self.mouse.1, false).is_some();
        self.shut();
    }
    pub fn hotkey(&mut self, ctx: &Ctx<'_>, now: f64) -> bool {
        if !ctx.cfg.hot_on {
            return false;
        }
        if self.hover.is_some() {
            self.close_now(ctx);
            return true;
        }
        if ctx.cfg.mode == Mode::Line || self.blocked {
            return false;
        }
        let c = self.context(ctx);
        let mut z = match ctx.cfg.hot_at {
            HotAt::Mouse => Some(Target {
                p: Place::M,
                x: self.mouse.0,
                y: self.mouse.1,
                free: false,
                slide: false,
                key: false,
            }),
            HotAt::Fixed => Some(c.spot(ctx.cfg.hot_place, ctx.cfg.hot_pos)),
            HotAt::Near => {
                let x = clamp(self.mouse.0, 1., ctx.env.w - 1.);
                let y = clamp(self.mouse.1, 1., ctx.env.h - 1.);
                let (points, i) = Self::edge_points(&c, x, y);
                let mut z = None;
                for j in std::iter::once(i).chain((0..4).filter(|&j| j != i)) {
                    if let Some(g) = c.zone_at(points[j].0, points[j].1, false)
                        && c.solve(&Target { slide: true, ..g }, false).is_ok()
                    {
                        z = Some(g);
                        break;
                    }
                }
                // 이 화면의 자리를 모두 껐어도 단축키로는 열린다.
                z.or_else(|| c.button()).or_else(|| c.aim(ctx.cfg.hot_place, false))
            }
        };
        if let Some(t) = &mut z {
            t.key = true;
            t.slide = true;
        }
        z.is_some_and(|z| self.open_held(ctx, z, now))
    }
    /// 메뉴바·트레이 아이콘이 있는 변에서 연다.
    pub fn open_under(&mut self, ctx: &Ctx<'_>, p: Place, x: f64, y: f64, now: f64) -> bool {
        let t = Target {
            p,
            x,
            y,
            free: true,
            slide: true,
            key: true,
        };
        self.open_held(ctx, t, now)
    }
    /// 마우스가 상자 밖에 있어도 잠시 보여 준다.
    fn open_held(&mut self, ctx: &Ctx<'_>, z: Target, now: f64) -> bool {
        if self.context(ctx).solve(&z, false).is_err() {
            return false;
        }
        self.peek = None;
        self.t_in = None;
        self.hover = Some(z);
        self.cur_tg = Some(z);
        self.still.1 = now;
        self.t_out = (ctx.cfg.close_by != CloseBy::Press)
            .then(|| Self::hold(ctx, now));
        true
    }
    pub fn set_view(&mut self, ctx: &Ctx<'_>, view: View) -> bool {
        if self.view == view {
            return false;
        }
        let old = self.view;
        self.view = view;
        if let Some(t) = self.hover.or(self.cur_tg)
            && self.context(ctx).solve(&t, false).is_err()
        {
            self.view = old;
            return false;
        }
        true
    }
    pub fn toast(&mut self, now: f64, dur: f64) {
        self.toast_until = Some(now + dur);
    }
    pub fn tick(&mut self, ctx: &Ctx<'_>, now: f64) {
        if self.toast_until.is_some_and(|t| now >= t) {
            self.toast_until = None;
        }
        if self.t_in.is_some_and(|t| now >= t) {
            self.open_peek(ctx, now);
            self.t_in = None;
        }
        if self.t_out.is_some_and(|t| now >= t) {
            self.shut();
        }
        self.close_press = ctx.cfg.close_by == CloseBy::Press;
    }
    pub fn next_deadline(&self) -> Option<f64> {
        [self.t_in, self.t_out, self.toast_until]
            .into_iter()
            .flatten()
            .min_by(f64::total_cmp)
    }
}
