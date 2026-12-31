//! 용수철과 시안의 marching squares 윤곽.
use super::{
    Rect,
    config::{Kind, Place},
    layout::{Ctx, Layout, Tap, Target, clamp},
};
use std::{cell::RefCell, collections::HashMap, f64::consts::FRAC_PI_2};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Closed,
    Peek,
    Open,
    Toast,
}
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Spring {
    pub x: f64,
    pub v: f64,
    pub t: f64,
}
impl Spring {
    pub fn new(x: f64) -> Self {
        Self { x, v: 0., t: x }
    }
    fn snap(&mut self, x: f64) {
        *self = Self::new(x);
    }
    fn step(&mut self, dt: f64, k: f64, z: f64, e: f64, reduce: bool) -> bool {
        if reduce {
            self.x = self.t;
            self.v = 0.;
            return false;
        }
        for _ in 0..4 {
            self.v += (-k * (self.x - self.t) - 2. * z * k.sqrt() * self.v) * dt / 4.;
            self.x += self.v * dt / 4.;
        }
        if (self.x - self.t).abs() > e || self.v.abs() > if e < 0.1 { 0.02 } else { 2. } {
            true
        } else {
            self.x = self.t;
            self.v = 0.;
            false
        }
    }
}
/// 마우스를 따라갈 때의 용수철 세기. 뒤처짐은 약 2/√k초(0.03초)다.
const CHASE_K: f64 = 4900.;
/// 그 세기에 이르는 시간(초).
const CHASE_IN: f64 = 0.12;
/// 멈춘 뒤 목표에서 손을 놓는 시간(초).
const GRIP_OUT: f64 = 0.3;
/// 배치가 다른 변으로 넘어갈 때 옛 내용이 사라지는 시간과 새 내용이 나타나는 시간(초).
const SWAP_OUT: f64 = 0.06;
const SWAP_IN: f64 = 0.12;
pub type Outline = Vec<Vec<(f64, f64)>>;
#[derive(Debug, Default, Clone)]
struct Scratch {
    f: Vec<f32>,
    next: Vec<usize>,
    points: Vec<Option<(f64, f64)>>,
    order: Vec<usize>,
}
#[derive(Debug, Default, Clone)]
pub struct Motion {
    pub a: [Spring; 4],
    pub b: [Spring; 4],
    pub e: Spring,
    pub f: Spring,
    pub o: Spring,
    pub g: Spring,
    pub slid: bool,
    /// 마우스를 따라 미끄러지는 정도(0~1). 1이면 따라가는 방향으로 거의 붙어 다닌다.
    chase: f64,
    /// 같은 변에서 같은 크기로 자리만 옮기는 중.
    sliding: bool,
    /// 목표와 함께 움직이는 정도(0~1). 1이면 뒤처짐이 없다.
    grip: f64,
    /// 이번 틀에 자리를 옮겼다.
    moved: bool,
    /// 따라가다 다른 변이나 꼭짓점으로 넘어가는 중.
    turning: bool,
    /// 배치가 다른 곳으로 넘어가는 중. 새 내용은 상자에 붙어 움직이고, 모양이 거의 맞으면 나타난다.
    fresh: bool,
    /// 옛 내용이 아직 사라지는 중이라 항목을 바꾸지 않았다.
    swap: bool,
    /// 새 내용의 그림을 다 그릴 때까지 가려 둔다.
    wait: bool,
    /// 넘어가느라 내용을 가린 정도(0~1).
    hide: f64,
    pub items: HashMap<String, (Spring, Spring)>,
    phase: Phase,
    /// 보이는 중이거나 열리지 않고 물러나는 중인 버튼.
    tap: Option<Tap>,
    layout: Option<Layout>,
    scratch: RefCell<Scratch>,
}
/// 목표를 옮긴다. `c`만큼은 용수철을 기다리지 않고 목표와 함께 움직인다.
fn carry(q: &mut Spring, t: f64, c: f64) {
    q.x += (t - q.t) * c;
    q.t = t;
}
fn targets(q: &mut [Spring; 4], r: Rect) {
    for (i, v) in r.into_iter().enumerate() {
        q[i].t = v;
    }
}
fn snap(q: &mut [Spring; 4], r: Rect) {
    for (i, v) in r.into_iter().enumerate() {
        q[i].snap(v);
    }
}
impl Motion {
    pub fn retarget(
        &mut self,
        ctx: &Ctx<'_>,
        phase: Phase,
        l: Option<&Layout>,
        peek: Option<&Target>,
    ) {
        // 버튼과 떨어진 곳에 열리는 상자는 화면을 가로질러 날아가지 않고 제 자리에서 솟는다.
        let apart = ctx.cfg.box_away() && matches!((self.phase, phase), (Phase::Peek, Phase::Open) | (Phase::Open, Phase::Peek));
        let was_shut = self.o.x < 0.02 && self.phase == Phase::Closed || apart;
        if phase == Phase::Closed {
            if let Some(l) = &self.layout {
                targets(&mut self.a, l.fa);
                targets(&mut self.b, l.fb);
            }
            self.f.t = ctx.cfg.flare;
            if let Some((r, f)) = self.tap.as_ref().and_then(|t| Some((t.out?, t.flare))) {
                targets(&mut self.a, r);
                targets(&mut self.b, r);
                self.f.t = f;
            }
            self.o.t = 0.;
            self.phase = phase;
            return;
        }
        let Some(l) = l else {
            return;
        };
        let tap = peek.filter(|_| phase == Phase::Peek).map(|t| ctx.tap(l, t.x, t.y));
        let size = |r: Rect| (r[2] - r[0], r[3] - r[1]);
        let near = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() < 0.5 && (a.1 - b.1).abs() < 0.5;
        let old = self.layout.as_ref().filter(|_| !was_shut && self.phase == phase);
        let same = old.is_some_and(|o| o.p == l.p && near(size(o.ea), size(l.ea)) && near(size(o.eb), size(l.eb)));
        if !same {
            self.sliding = false;
            self.chase = 0.;
            self.grip = 0.;
            self.turning = old.is_some_and(|o| o.p != l.p);
            if phase == Phase::Open && self.turning && old.is_some_and(|o| o.items != l.items || (o.s - l.s).abs() > 1e-6) {
                (self.fresh, self.swap) = (true, true);
            }
        } else if old.is_some_and(|o| o.ea != l.ea || o.eb != l.eb) {
            self.sliding = true;
            self.moved = true;
        }
        if was_shut {
            let (fa, fb) = if let Some(r) = tap.as_ref().and_then(|t| t.out) {
                (r, r)
            } else if let Some(i) = l.isl {
                (i, i)
            } else if let Some(tg) = peek {
                if l.k == Kind::C {
                    (l.fa, l.fb)
                } else {
                    let (mut q, _) = ctx.bump(l, tg.x, tg.y);
                    let (i, j) = match l.p {
                        Place::T => (3, 1),
                        Place::B => (1, 3),
                        Place::L => (2, 0),
                        _ => (0, 2),
                    };
                    q[i] = if l.gap != 0. { q[j] } else { l.fa[i] };
                    (q, q)
                }
            } else {
                (l.fa, l.fb)
            };
            snap(&mut self.a, fa);
            snap(&mut self.b, fb);
            self.e.x = l.ell;
            self.e.v = 0.;
            self.g.x = f64::from(l.gap > 0.);
            self.g.v = 0.;
            if let Some(t) = tap.as_ref().filter(|t| t.out.is_some()) {
                self.e.x = f64::from(t.a != t.b);
                self.g.x = 0.;
                self.f.snap(t.flare);
            }
            self.items.clear();
            (self.fresh, self.swap, self.hide) = (false, false, 0.);
            self.slid = false;
        } else if phase == Phase::Open && self.phase == Phase::Open {
            self.slid = true;
        }
        if phase == Phase::Peek {
            let (a, b) = tap.as_ref().map_or((l.fa, l.fb), |t| (t.a, t.b));
            targets(&mut self.a, a);
            targets(&mut self.b, b);
            self.f.t = tap.as_ref().map_or(44., |t| t.flare);
            self.o.t = 0.;
        } else {
            let c = if self.sliding { self.grip } else { 0. };
            for (q, r) in [(&mut self.a, l.ea), (&mut self.b, l.eb)] {
                for (q, v) in q.iter_mut().zip(r) {
                    carry(q, v, c);
                }
            }
            self.f.t = ctx.cfg.flare;
            self.o.t = 1.;
            for i in l.items.iter().filter(|_| !self.fresh) {
                let (x, y) = (l.ox + i.x * l.s, l.oy + i.y * l.s);
                let q = self
                    .items
                    .entry(i.key())
                    .or_insert((Spring::new(x), Spring::new(y)));
                carry(&mut q.0, x, c);
                carry(&mut q.1, y, c);
            }
            if !self.fresh {
                self.items
                    .retain(|key, _| l.items.iter().any(|i| i.key() == *key));
            }
        }
        self.g.t = f64::from(l.gap > 0.);
        self.e.t = l.ell;
        if let Some(t) = tap.as_ref().filter(|t| t.work.is_some()) {
            self.g.t = 0.;
            self.e.t = f64::from(t.a != t.b);
        }
        self.tap = tap;
        self.layout = Some(l.clone());
        self.phase = phase;
    }
    pub fn step(
        &mut self,
        dt: f64,
        opening: bool,
        vertical: bool,
        corner: bool,
        bounce: f64,
        reduce: bool,
    ) -> bool {
        let dt = dt.min(0.033);
        let mut k = if opening { 250. } else { 340. };
        let mut z = if opening {
            1. - 0.6 * bounce / 100.
        } else {
            1.
        };
        if self.turning {
            (k, z) = (700., z.max(0.85));
        }
        // 미끄러지기 시작할 때 튀지 않게 짧은 동안 단단해진다.
        if self.sliding && !self.fresh {
            self.chase = (self.chase + dt / CHASE_IN).min(1.);
        }
        // 멈추면 풀어서, 다음에 먼 자리로 옮길 때 순간 이동하지 않게 한다.
        let moved = std::mem::take(&mut self.moved);
        let way = if moved { dt / CHASE_IN } else { -dt / GRIP_OUT };
        self.grip = clamp(self.grip + way, 0., 1.);
        let c = self.chase;
        let along = |k: f64, z: f64| (k + (CHASE_K - k) * c, z + (1. - z) * c);
        let mut busy = false;
        for (i, q) in self.a.iter_mut().chain(self.b.iter_mut()).enumerate() {
            // 넘어가는 동안에는 네 변이 같은 빠르기로 움직여 모양이 찌그러지지 않는다.
            let kk = if opening && !corner && !self.turning && ((i % 2 == 0) != vertical) {
                k * 0.62
            } else {
                k
            };
            let (kk, z) = if corner || (i % 2 == 0) != vertical { along(kk, z) } else { (kk, z) };
            busy |= q.step(dt, kk, z, 0.15, reduce);
        }
        for (i, q) in [&mut self.e, &mut self.f, &mut self.o, &mut self.g]
            .into_iter()
            .enumerate()
        {
            let e = if i == 1 { 0.15 } else { 0.004 };
            busy |= q.step(dt, k, z, e, reduce);
        }
        for (x, y) in self.items.values_mut() {
            let (kx, zx) = if corner || !vertical { along(k, z) } else { (k, z) };
            let (ky, zy) = if corner || vertical { along(k, z) } else { (k, z) };
            busy |= x.step(dt, kx, zx, 0.15, reduce);
            busy |= y.step(dt, ky, zy, 0.15, reduce);
        }
        busy |= self.turn(dt, opening, vertical, corner, reduce);
        if !busy && !moved {
            self.grip = 0.;
        }
        busy
    }
    /// 다른 변으로 넘어가는 동안의 내용. 아직 할 일이 남았으면 true.
    fn turn(&mut self, dt: f64, opening: bool, vertical: bool, corner: bool, reduce: bool) -> bool {
        let edges = || self.a.iter().chain(&self.b);
        let near = edges().all(|q| (q.x - q.t).abs() < 8.);
        if self.swap {
            self.hide = if reduce { 1. } else { (self.hide + dt / SWAP_OUT).min(1.) };
            self.swap = self.hide < 1.;
            if self.swap {
                return true;
            }
            self.items.clear();
            self.wait = true;
        }
        if self.fresh && let Some(l) = &self.layout {
            // 변을 따라가는 쪽으로는 상자 가운데에 붙어 다닌다.
            let mid = |i: usize| ((self.a[i].x + self.a[i + 2].x - self.a[i].t - self.a[i + 2].t) / 2., (self.a[i].v + self.a[i + 2].v) / 2.);
            let (dx, dy) = if corner { ((0., 0.), (0., 0.)) } else if vertical { ((0., 0.), mid(1)) } else { (mid(0), (0., 0.)) };
            for i in &l.items {
                let q = |t: f64, (d, v): (f64, f64)| Spring { x: t + d, v, t };
                self.items.insert(i.key(), (q(l.ox + i.x * l.s, dx), q(l.oy + i.y * l.s, dy)));
            }
            let fits = |q: &[Spring; 4]| {
                (0..2).all(|i| {
                    let (now, want) = (q[i + 2].x - q[i].x, q[i + 2].t - q[i].t);
                    now.min(want) / now.max(want) > 0.8
                })
            };
            if reduce {
                self.hide = 0.;
            } else if !self.wait && fits(&self.a) && fits(&self.b) {
                self.hide = (self.hide - dt / SWAP_IN).max(0.);
            }
            self.fresh = self.hide > 0. || !(near || reduce);
        }
        if near && !self.fresh {
            self.turning = false;
        }
        opening && self.fresh
    }
    /// 옛 내용이 사라지는 중이라 새 항목을 아직 그리면 안 된다.
    pub fn swapping(&self) -> bool {
        self.swap
    }
    /// 새 내용이 다 가려져 있어 여러 틀에 나눠 그려도 되는 때.
    pub fn hidden(&self) -> bool {
        self.fresh && self.hide >= 1.
    }
    /// 새 내용의 그림을 다 그렸다.
    pub fn painted(&mut self) {
        self.wait = false;
    }
    /// 다른 변으로 넘어가는 중.
    pub fn turning(&self) -> bool {
        self.turning
    }
    pub fn item_pos(&self, key: &str) -> Option<(f64, f64)> {
        self.items.get(key).map(|q| (q.0.x, q.1.x))
    }
    /// 버튼 안에 그림을 놓을 가운데와 화면 안쪽 방향.
    pub fn tap_mark(&self) -> Option<((f64, f64), (f64, f64))> {
        let t = self.tap.as_ref()?;
        let q = self.a.map(|q| q.x);
        let (dx, dy) = t.dir;
        let at = |lo: f64, hi: f64, d: f64| {
            if t.free || d == 0. { (lo + hi) / 2. } else if d > 0. { hi - t.thick / 2. } else { lo + t.thick / 2. }
        };
        // ㄱ자 버튼은 두 팔이 만나는 모퉁이에 둔다.
        if t.a != t.b {
            let b = self.b.map(|q| q.x);
            return Some(((at(b[0], b[2], dx), at(q[1], q[3], dy)), t.dir));
        }
        Some(((at(q[0], q[2], dx), at(q[1], q[3], dy)), t.dir))
    }
    pub fn content_alpha(&self, l: &Layout, visible: bool) -> f64 {
        let f = |q: &[Spring; 4], r: Rect| {
            ((q[2].x - q[0].x) / (r[2] - r[0])).min((q[3].x - q[1].x) / (r[3] - r[1]))
        };
        let shown = 1. - self.hide;
        shown * if self.slid && visible {
            1.
        } else {
            clamp(
                (f(&self.a, l.ea).min(f(&self.b, l.eb)) - 0.72) / 0.24,
                0.,
                1.,
            ) * if visible { 1. } else { clamp(self.o.x, 0., 1.) }
        }
    }
    pub fn outline(&self, ctx: &Ctx<'_>, l: &Layout, phase: Phase, reduce: bool) -> Outline {
        let tap = self.tap.as_ref();
        if let Some(t) = tap.filter(|t| t.free || t.arrow) {
            let r = self.a.map(|q| q.x);
            return vec![match (t.arrow, t.free) {
                (true, true) => chevron(r, t.dir),
                (true, false) => peak(r, t.dir),
                _ => capsule(r),
            }];
        }
        let w0 = tap.and_then(|t| t.work).unwrap_or_else(|| ctx.work());
        let mut w = w0;
        if let Some(y) = l.wy {
            w[1] = y;
        }
        let a = self.a.map(|q| q.x);
        let b = self.b.map(|q| q.x);
        let jig = if reduce {
            0.
        } else {
            // 넘어갈 때는 훨씬 빠르게 움직이므로 출렁임을 줄인다.
            ctx.cfg.bounce / 55. * if self.turning { 0.006 } else { 0.02 }
        };
        let ba = self.a.map(|q| clamp(q.v * jig, -20., 20.));
        let bb = self.b.map(|q| clamp(q.v * jig, -20., 20.));
        let area = |q: Rect| ((q[2] - q[0]) * (q[3] - q[1])).max(1.);
        let grow = if phase == Phase::Closed || phase == Phase::Peek {
            0.
        } else {
            clamp(1. - area(a) / area(l.ea), 0., 1.)
        };
        let kf = (self.f.x + grow * 46.).max(1.);
        let radius = tap.and_then(|t| t.radius).unwrap_or_else(|| ctx.radius()) + grow * 50.;
        let kl = self.e.x.max(0.01) * ctx.radius().max(24.);
        let ell = self.e.x > 0.02
            || (a[0] - b[0]).abs()
                + (a[3] - b[3]).abs()
                + (a[2] - b[2]).abs()
                + (a[1] - b[1]).abs()
                > 1.;
        let x0 = w[0].max(a[0].min(b[0]) - kf - 22.);
        let x1 = w[2].min(a[2].max(b[2]) + kf + 22.);
        let y0 = w[1].max(a[1].min(b[1]) - kf - 22.);
        let y1 = w[3].min(a[3].max(b[3]) + kf + 22.);
        if x1 - x0 < 2. || y1 - y0 < 2. {
            return vec![];
        }
        // 작은 모서리는 촘촘히 재야 각져 보이지 않는다.
        let step = match tap.and_then(|t| t.radius) {
            Some(r) => clamp(r / 4., 1.5, 3.),
            None => clamp(ctx.radius() / 4., 3., 6.),
        };
        let axis = |a: f64, b: f64| {
            let n = ((b - a) / step).ceil() as usize;
            let mut r = Vec::with_capacity(n + 3);
            r.push(a);
            for i in 0..=n {
                r.push(a + (b - a) * i as f64 / n as f64);
            }
            r.push(b);
            r
        };
        let xs = axis(x0, x1);
        let ys = axis(y0, y1);
        let (n, m) = (xs.len(), ys.len());
        let sm = |a: f64, b: f64, k: f64| {
            let h = k - (a - b).abs();
            if h > 0. {
                a.min(b) - h * h / (4. * k)
            } else {
                a.min(b)
            }
        };
        let mk = |q: Rect, b: Rect, x: f64, y: f64| {
            let cx = (q[0] + q[2]) / 2.;
            let cy = (q[1] + q[3]) / 2.;
            let hw = ((q[2] - q[0]) / 2.).max(1.);
            let hh = ((q[3] - q[1]) / 2.).max(1.);
            let r = radius.min(hw).min(hh).max(0.);
            let u = clamp((x - cx) / hw, -1., 1.);
            let v = clamp((y - cy) / hh, -1., 1.);
            let a = 1. - v * v;
            let c = 1. - u * u;
            let dx = (q[0] + b[0] * a - x).max(x - q[2] - b[2] * a) + r;
            let dy = (q[1] + b[1] * c - y).max(y - q[3] - b[3] * c) + r;
            dx.max(0.).hypot(dy.max(0.)) + dx.max(dy).min(0.) - r
        };
        let mut blocks = Vec::with_capacity(4);
        if tap.is_none_or(|t| t.work.is_none())
            && let Some(r) = ctx.blocks_dock()
        {
            blocks.push(r);
        }
        if !self.slid
            && let Some(r) = ctx.notch_box()
        {
            blocks.push(r);
        }
        if let Some((a, b)) = l.neck {
            blocks.push([-99., -99., a, w0[1]]);
            blocks.push([b, -99., ctx.env.w + 99., w0[1]]);
        }
        let kd = kf * (1. - clamp(self.g.x, 0., 1.));
        let line = l.neck.is_some() && l.gap <= 0.;
        let mut scratch = self.scratch.borrow_mut();
        let Scratch {
            f,
            next,
            points,
            order,
        } = &mut *scratch;
        f.resize(n * m, 0.);
        next.resize(n * m * 2, usize::MAX);
        next.fill(usize::MAX);
        points.resize(n * m * 2, None);
        points.fill(None);
        order.clear();
        for (j, &y) in ys.iter().enumerate() {
            for (i, &x) in xs.iter().enumerate() {
                let o = j * n + i;
                if i == 0 || j == 0 || i == n - 1 || j == m - 1 {
                    f[o] = 3.;
                    continue;
                }
                let mut d = mk(a, ba, x, y);
                if ell {
                    d = sm(d, mk(b, bb, x, y), kl);
                }
                let mut e = d;
                if kd > 1. && d < kd {
                    for q in [x - w[0], w[2] - x, y - w[1], w[3] - y] {
                        if q < kd {
                            e = e.min(sm(q + 0.6, d, kd));
                        }
                    }
                }
                if line && d < kf && y >= w0[1] {
                    e = e.min(sm(y - w0[1] + 0.6, d, kf));
                }
                if line && y < w0[1] {
                    let h = w0[1] / 2.;
                    let u = h.min((y - h).abs());
                    let g = h - (h * h - u * u).sqrt();
                    let (a, b) = l.neck.unwrap();
                    e = e.max(a + 26. - g - x).max(x - b + 26. - g);
                }
                for q in &blocks {
                    e = e.max((x - q[0]).min(q[2] - x).min(y - q[1]).min(q[3] - y));
                }
                f[o] = if e == 0. { 1e-6 } else { e } as f32;
            }
        }
        const T: [&[usize]; 16] = [
            &[],
            &[3, 0],
            &[0, 1],
            &[3, 1],
            &[1, 2],
            &[3, 0, 1, 2],
            &[0, 2],
            &[3, 2],
            &[2, 3],
            &[2, 0],
            &[0, 1, 2, 3],
            &[2, 1],
            &[1, 3],
            &[1, 0],
            &[0, 3],
            &[],
        ];
        let mid = |a: f64, b: f64, va: f64, vb: f64| a + (b - a) * va / (va - vb);
        for j in 0..m - 1 {
            for i in 0..n - 1 {
                let o = j * n + i;
                let (a, b, c, d) = (
                    f[o] as f64,
                    f[o + 1] as f64,
                    f[o + n + 1] as f64,
                    f[o + n] as f64,
                );
                let t = T[usize::from(a < 0.)
                    | usize::from(b < 0.) << 1
                    | usize::from(c < 0.) << 2
                    | usize::from(d < 0.) << 3];
                for pair in t.as_chunks::<2>().0 {
                    let mut ids = [0; 2];
                    for (s, &e) in pair.iter().enumerate() {
                        let k = match e {
                            0 => o * 2,
                            2 => (o + n) * 2,
                            3 => o * 2 + 1,
                            _ => (o + 1) * 2 + 1,
                        };
                        if points[k].is_none() {
                            points[k] = Some(match e {
                                0 => (mid(xs[i], xs[i + 1], a, b), ys[j]),
                                2 => (mid(xs[i], xs[i + 1], d, c), ys[j + 1]),
                                3 => (xs[i], mid(ys[j], ys[j + 1], a, d)),
                                _ => (xs[i + 1], mid(ys[j], ys[j + 1], b, c)),
                            });
                        }
                        ids[s] = k;
                    }
                    if next[ids[0]] == usize::MAX {
                        order.push(ids[0]);
                    }
                    next[ids[0]] = ids[1];
                }
            }
        }
        let mut result = Vec::new();
        for &start in order.iter() {
            if next[start] == usize::MAX {
                continue;
            }
            let mut k = start;
            let mut poly = Vec::new();
            while next[k] != usize::MAX {
                let (x, y) = points[k].unwrap();
                poly.push(((x * 10.).round() / 10., (y * 10.).round() / 10.));
                let e = next[k];
                next[k] = usize::MAX;
                k = e;
            }
            if !poly.is_empty() {
                result.push(poly);
            }
        }
        result
    }
}
/// 화살표 버튼의 굵기. 짧은 변에 견준 비율이다.
const ARROW: f64 = 0.42;
/// 양 끝이 둥근 사각형. 정사각형이면 원이 된다.
pub fn capsule(r: Rect) -> Vec<(f64, f64)> {
    let (w, h) = ((r[2] - r[0]).max(0.), (r[3] - r[1]).max(0.));
    let k = w.min(h) / 2.;
    [(r[2] - k, r[1] + k), (r[2] - k, r[3] - k), (r[0] + k, r[3] - k), (r[0] + k, r[1] + k)]
        .into_iter()
        .enumerate()
        .flat_map(|(i, c)| arc(c, k, (i as f64 - 1.) * FRAC_PI_2, FRAC_PI_2))
        .collect()
}
fn arc(c: (f64, f64), r: f64, from: f64, turn: f64) -> impl Iterator<Item = (f64, f64)> {
    (0..=10).map(move |i| {
        let a = from + turn * i as f64 / 10.;
        (c.0 + r * a.cos(), c.1 + r * a.sin())
    })
}
/// `r` 안에서 `dir`을 가리키는 굵은 꺾쇠.
fn chevron(r: Rect, dir: (f64, f64)) -> Vec<(f64, f64)> {
    let c = ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.);
    let (long, short) = ((r[2] - r[0]).max(r[3] - r[1]), (r[2] - r[0]).min(r[3] - r[1]).max(0.));
    let k = short * ARROW / 2.;
    let (x, y) = (long / 2. - k, short / 2. - k);
    // 아래를 가리키는 꼴로 만든 뒤 돌린다. t는 팔이 가로에서 기운 각도.
    let t = (2. * y).atan2(x);
    let q = FRAC_PI_2;
    let mut p: Vec<_> = arc((x, -y), k, -q - t, 2. * q).collect();
    p.extend(arc((0., y), k, q - t, 2. * t));
    p.extend(arc((-x, -y), k, q + t, 2. * q));
    p.push((0., y - k / t.cos()));
    p.into_iter().map(|(x, y)| (c.0 + x * dir.1 + y * dir.0, c.1 - x * dir.0 + y * dir.1)).collect()
}
/// 화면 끝에 붙어 `dir`로 솟은 뾰족한 화살표. 자락은 화면 끝으로 번지고 끝은 둥글다.
fn peak(r: Rect, dir: (f64, f64)) -> Vec<(f64, f64)> {
    let c = ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.);
    let (w, h) = if dir.0 == 0. { (r[2] - r[0], r[3] - r[1]) } else { (r[3] - r[1], r[2] - r[0]) };
    let (l, h) = (w / 2., h / 2.);
    // 둥글린 만큼 낮아지므로 꼭대기를 그만큼 더 높게 잡는다.
    let (foot, top) = ((-l * 0.7, -h), (0., h * 1.2));
    let mix = |a: (f64, f64), b: (f64, f64), t: f64| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
    let quad = |a, b, c| (0..=10).map(move |i| i as f64 / 10.).map(move |t| mix(mix(a, b, t), mix(b, c, t), t));
    let (low, high) = (mix(foot, top, 0.3), mix(foot, top, 0.82));
    let left: Vec<_> = quad((-l, -h), foot, low).collect();
    let mut p = vec![(l, -h - 6.), (-l, -h - 6.)];
    p.extend(&left);
    p.extend(quad(high, top, (-high.0, high.1)));
    p.extend(left.iter().rev().map(|q| (-q.0, q.1)));
    p.into_iter().map(|(x, y)| (c.0 + x * dir.1 + y * dir.0, c.1 - x * dir.0 + y * dir.1)).collect()
}
pub fn rim(outline: &[Vec<(f64, f64)>], work: Rect) -> Outline {
    let on = |(x, y): (f64, f64)| {
        x <= work[0] + 2. || x >= work[2] - 2. || y <= work[1] + 2. || y >= work[3] - 2.
    };
    let mut lines = Vec::new();
    for poly in outline {
        if poly.len() < 3 {
            continue;
        }
        let mut line = Vec::new();
        for i in 0..poly.len() {
            let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
            if on(a) && on(b) {
                if !line.is_empty() {
                    lines.push(std::mem::take(&mut line));
                }
                continue;
            }
            if line.is_empty() {
                line.push(a);
            }
            line.push(b);
        }
        if !line.is_empty() {
            lines.push(line);
        }
    }
    lines
}
