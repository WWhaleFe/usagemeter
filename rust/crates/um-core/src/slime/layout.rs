//! 자리 계산(시안의 `solve`·`corner`·`tile`·`block`·`floating`).

use super::Rect;
use super::config::{BtnLook, CardView, Kind, Place, TapAt, Widget};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum View {
    #[default]
    Glance,
    Detail,
    /// 모든 AI의 이름과 %만.
    Simple,
}

impl From<CardView> for View {
    fn from(v: CardView) -> Self {
        match v {
            CardView::Glance | CardView::Text => Self::Glance,
            CardView::Detail => Self::Detail,
            CardView::Simple => Self::Simple,
        }
    }
}

/// 간단히 보기에서 AI 한 칸의 높이(아래 간격 포함)와 간격.
pub const SIMPLE: (f64, f64) = (44., 8.);

/// 자세히 보기의 열 수에 따른 폭(한 칸 184, 사이 20, 좌우 16. 한 열은 더 넓다).
pub const DETAIL_W: [f64; 3] = [240., 400., 604.];

/// 간단히 보기에서 이름이 들어가는 폭을 지키는 가장 적은 줄 수.
/// `cols`를 정했으면 그대로 따른다.
pub fn simple_rows(n: usize, w: f64, cols: u8) -> usize {
    if cols > 0 { return n.max(1).div_ceil(cols as usize); }
    (1..n).find(|r| w / n.div_ceil(*r) as f64 >= 46.).unwrap_or(n.max(1))
}

/// 자세히 보기에서 AI마다 차지하는 자리. `w`는 항목의 폭, `rows`는 AI마다의 한도 수.
pub fn detail_cells(w: f64, rows: &[usize]) -> Vec<Rect> {
    let columns = if w <= DETAIL_W[0] { 1 } else if w < DETAIL_W[2] { 2 } else { 3 };
    let cw = (w - 32. - 20. * (columns - 1) as f64) / columns as f64;
    let mut y = 44.;
    let mut out = Vec::new();
    for row in rows.chunks(columns) {
        let h = |n: &usize| 24. + *n as f64 * 34.;
        out.extend(row.iter().enumerate().map(|(col, n)| [16. + col as f64 * (cw + 20.), y, cw, h(n)]));
        y += row.iter().map(h).fold(0., f64::max) + 12.;
    }
    out
}

/// 고칠 때 칸의 테두리가 내용 밖으로 나가는 거리(좌우, 위). 간단히는 칸이 붙어 있어 좌우를 줄인다.
pub const PART_PAD: [(f64, f64); 2] = [(8., 4.), (-1., 3.)];

/// 자세히·간단히 항목을 고칠 수 있게 AI 칸으로 나눈다. `ais`는 보이는 차례의 AI와 한도 수. 다른 항목이면 비어 있다.
pub fn parts(item: &Item, ais: &[(String, usize)], cols: u8) -> Vec<Item> {
    let (cells, (px, py)): (Vec<Rect>, _) = match item.kind {
        ItemKind::Detail => (detail_cells(item.w, &ais.iter().map(|a| a.1).collect::<Vec<_>>()), PART_PAD[0]),
        ItemKind::Simple => {
            let n = ais.len().max(1);
            let rows = simple_rows(n, item.w, cols);
            let cols = if cols > 0 { n.min(cols as usize) } else { n.div_ceil(rows) };
            let (w, step) = (item.w / cols as f64, (item.h + SIMPLE.1) / rows as f64);
            ((0..n).map(|i| [(i % cols) as f64 * w, (i / cols) as f64 * step, w, step - SIMPLE.1]).collect(), PART_PAD[1])
        }
        _ => return vec![],
    };
    ais.iter().zip(cells).enumerate().map(|(index, ((ai, _), [x, y, w, h]))| Item {
        kind: ItemKind::Part { ai: ai.clone(), index },
        cw: 0, ch: 0,
        x: item.x + x - px, y: item.y + y - py, w: w + px * 2., h: h + py + 3.,
    }).collect()
}

/// 화면 상태. 앱이 `DisplayInfo`에서 만들어 넘긴다.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Env {
    pub w: f64,
    pub h: f64,
    /// 메뉴바(Windows는 위쪽에 둔 작업 표시줄) 높이. 없거나 자동 숨김이면 0. 시안의 `barT()`.
    pub menu_h: f64,
    /// 상자가 바로 위에서 자라는 아래쪽 Windows 작업 표시줄의 높이(맥은 0). 시안의 `barB()`.
    pub task_h: f64,
    pub windows: bool,
    /// Dock이 있는 변과 차지한 자리. 폭을 모르면 변 전체.
    pub dock: Option<(Place, Rect)>,
    /// 노치의 폭과 높이(화면 위 가운데).
    pub notch: Option<(f64, f64)>,
    /// 이 화면에서 마우스로 열지 않는 자리(`Place` 차례).
    pub off: [bool; 8],
    /// 다이나믹 아일랜드가 있는 화면.
    pub island: bool,
    /// 비켜 갈 꼭짓점(왼쪽 위, 오른쪽 위, 왼쪽 아래, 오른쪽 아래). 핫코너 자리.
    pub hot: [bool; 4],
}

/// 여는 자리.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Target {
    pub p: Place,
    pub x: f64,
    pub y: f64,
    /// 고정 위치 설정을 따르지 않는다.
    pub free: bool,
    /// 따라가는 중(막힌 곳에서 꺼지지 않고 비켜 간다).
    pub slide: bool,
    /// 단축키로 열었다.
    pub key: bool,
}

/// 못 놓는 이유.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum No {
    Notch,
    Island,
    Dock,
    Room,
    Empty,
}

/// 마우스가 화면 끝에 닿았다고 보는 거리(pt). 메뉴바 글자를 누르러 가는 길에 걸리지 않게 끝에만 둔다.
pub const TOUCH: f64 = 2.;

#[derive(Debug, Clone, PartialEq)]
pub enum ItemKind {
    /// 배치의 `index`번째 항목.
    Widget {
        t: Widget,
        ai: String,
        index: usize,
    },
    Header,
    Detail,
    Simple,
    /// 자세히·간단히를 고치는 동안 떼어 놓은 AI 한 칸(보이는 차례로 `index`번째).
    Part { ai: String, index: usize },
    Toast,
}

/// 상자 안 항목. x, y, w, h는 줄이기 전(`s`를 곱하기 전) pt, 원점은 `Layout.ox/oy`.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub kind: ItemKind,
    pub cw: i32,
    pub ch: i32,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Item {
    /// 항목을 알아보는 열쇠(시안의 `key`: "ring:claude", "chart:", "hd", "dt", "ts").
    pub fn key(&self) -> String {
        match &self.kind {
            ItemKind::Widget { t, ai, .. } => format!(
                "{}:{ai}",
                match t {
                    Widget::Ring => "ring",
                    Widget::Chart => "chart",
                    Widget::Percent => "percent",
                    Widget::Trend => "trend",
                    Widget::Trends => "trends",
                    Widget::Bars => "bars",
                    Widget::Reset => "reset",
                    Widget::Pace => "pace",
                    Widget::Tokens => "tokens",
                    Widget::Tools => "tools",
                    Widget::Limits => "limits",
                    Widget::Week => "week",
                    Widget::Days => "days",
                    Widget::Heat => "heat",
                    Widget::Resets => "resets",
                    Widget::TokenDays => "tokenDays",
                    Widget::Models => "models",
                    Widget::Detail => "detail",
                    Widget::Simple => "simple",
                }
            ),
            ItemKind::Header => "hd".into(),
            ItemKind::Detail => "dt".into(),
            ItemKind::Simple => "sm".into(),
            ItemKind::Part { ai, .. } => format!("part:{ai}"),
            ItemKind::Toast => "ts".into(),
        }
    }
}

/// 상자 하나의 자리. `a`·`b`는 가로 팔과 세로 팔(곧은 상자는 둘이 같다).
#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    pub p: Place,
    pub k: Kind,
    /// ㄱ자 정도(0 또는 1).
    pub ell: f64,
    /// 항목 배율.
    pub s: f64,
    pub ox: f64,
    pub oy: f64,
    pub items: Vec<Item>,
    /// 화면 끝에서 띄운 거리(0이면 붙음).
    pub gap: f64,
    pub a: Rect,
    pub b: Rect,
    /// 붙는 변을 화면 밖으로 늘린 자리(시안의 A·B)와 닫힌 모습(fA·fB).
    pub ea: Rect,
    pub eb: Rect,
    pub fa: Rect,
    pub fb: Rect,
    /// 삼킨 아일랜드, 메뉴바를 지나는 목의 좌우, 윤곽을 자를 위쪽 끝.
    pub isl: Option<Rect>,
    pub neck: Option<(f64, f64)>,
    pub wy: Option<f64>,
}
use super::config::{
    Open, TapForm, TapShape,
    Avoid, Cell, CornerShape, DockWay, IslandEdge, IslandWay, Layouts, Material, MenuWay, PosMode,
    RingSize, SlimeConfig,
};

pub const G: f64 = 8.0;
pub const PX: f64 = 14.0;
pub const PT: f64 = 12.0;
pub const HD: f64 = 36.0;
pub const EXT: f64 = 40.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CellSize {
    pub cw: f64,
    pub ch: f64,
    pub rings: [f64; 4],
}
pub fn cell_size(size: RingSize) -> CellSize {
    let a = match size {
        RingSize::M => [76., 80., 54., 64., 60., 70.],
        RingSize::S => [64., 68., 44., 52., 48., 58.],
        RingSize::Xs => [56., 56., 36., 44., 40., 48.],
    };
    CellSize {
        cw: a[0],
        ch: a[1],
        rings: [a[2], a[3], a[4], a[5]],
    }
}
pub(crate) fn clamp(v: f64, a: f64, b: f64) -> f64 {
    a.max(b.min(v))
}
pub fn cross(a: Rect, b: Rect) -> bool {
    a[0] < b[2] && a[2] > b[0] && a[1] < b[3] && a[3] > b[1]
}
pub fn in_rect(r: Rect, x: f64, y: f64, m: f64) -> bool {
    x > r[0] - m && x < r[2] + m && y > r[1] - m && y < r[3] + m
}
fn dodge(c: f64, len: f64, bounds: (f64, f64), ob: (f64, f64), hide: bool, u: f64) -> Option<f64> {
    if c + len / 2. <= ob.0 || c - len / 2. >= ob.1 {
        return Some(c);
    }
    if hide {
        return None;
    }
    let (a, b) = (ob.0 - len / 2., ob.1 + len / 2.);
    let (ok_a, ok_b) = (a - len / 2. >= bounds.0, b + len / 2. <= bounds.1);
    if !ok_a && !ok_b {
        None
    } else {
        Some(if ok_a && (!ok_b || u < (ob.0 + ob.1) / 2.) {
            a
        } else {
            b
        })
    }
}
/// 상자가 열리기 전에 화면 끝에 보이는 버튼. 좁은 사각형 둘(ㄱ자가 아니면 같다)로 나타낸다.
#[derive(Debug, Clone, PartialEq)]
pub struct Tap {
    pub a: Rect,
    pub b: Rect,
    /// 화면 밖으로 물러난 자리. 없으면 상자가 닫힐 때의 자리를 쓴다.
    pub out: Option<Rect>,
    /// 화면 끝과 이어지는 자락, 모서리 반지름(없으면 상자의 것).
    pub flare: f64,
    pub radius: Option<f64>,
    /// 화면 끝에서 떨어져 있는지, 화살표 모양인지.
    pub free: bool,
    pub arrow: bool,
    /// 화면 안쪽 방향과 두께(그림을 놓을 자리).
    pub dir: (f64, f64),
    pub thick: f64,
    /// 붙을 수 있는 자리. 없으면 상자와 같다.
    pub work: Option<Rect>,
}
pub struct Ctx<'a> {
    pub env: &'a Env,
    pub cfg: &'a SlimeConfig,
    pub layouts: &'a Layouts,
    pub view: View,
    pub detail_rows: &'a [usize],
    /// 간단히 보기에 나오는 AI 수.
    pub simple: usize,
}
impl Ctx<'_> {
    pub fn radius(&self) -> f64 {
        if self.cfg.fit_r {
            if self.env.windows { 12. } else { 26. }
        } else {
            self.cfg.radius
        }
    }
    pub fn dock_over(&self) -> bool {
        (self.cfg.dock_way == DockWay::Behind
            && !(self.env.windows && self.env.task_h > 0. && self.cfg.mat == Material::Bar))
            || self.cfg.dock_way == DockWay::Cover
    }
    pub fn blocks_dock(&self) -> Option<Rect> {
        self.env
            .dock
            .filter(|_| !self.dock_over())
            .map(|(_, r)| [r[0] - 3., r[1] - 3., r[2] + 3., r[3] + 3.])
    }
    pub fn work(&self) -> Rect {
        [
            0.,
            if self.cfg.menu_way == MenuWay::Below {
                self.env.menu_h
            } else {
                0.
            },
            self.env.w,
            if self.env.windows && !self.dock_over() {
                self.env.h - self.env.task_h
            } else {
                self.env.h
            },
        ]
    }
    pub fn pad_t(&self) -> f64 {
        if self.cfg.menu_way == MenuWay::Behind {
            self.env.menu_h
        } else {
            0.
        }
    }
    pub fn pad_b(&self) -> f64 {
        if self.cfg.dock_way == DockWay::Behind && self.dock_over() {
            self.env.task_h
        } else {
            0.
        }
    }
    pub fn notch_box(&self) -> Option<Rect> {
        self.env
            .notch
            // 떨어진 상자는 노치 아래에 뜨므로 비켜 갈 일이 없다.
            .filter(|_| self.cfg.notch != Avoid::Over && !self.cfg.floats())
            .map(|(nw, _)| {
                [
                    self.env.w / 2. - nw / 2. - self.cfg.notch_gap,
                    0.,
                    self.env.w / 2. + nw / 2. + self.cfg.notch_gap,
                    280.,
                ]
            })
    }
    pub fn island(&self) -> Option<Rect> {
        self.env.island.then_some([
            self.env.w / 2. - self.cfg.isl_w / 2.,
            5.,
            self.env.w / 2. + self.cfg.isl_w / 2.,
            5. + self.cfg.isl_h,
        ])
    }
    pub fn detail_size(&self, k: Kind) -> (f64, f64) {
        let hh = |n: usize| 28. + n as f64 * 34.;
        // 보일 AI가 없으면 안내 한 줄이 들어갈 자리를 둔다.
        let list = if self.detail_rows.is_empty() { &[1][..] } else { self.detail_rows };
        let cols = match self.cfg.detail_view.cols {
            0 if k == Kind::V => 1,
            0 => 2,
            c => (c as usize).min(list.len()),
        };
        if cols == 1 {
            (
                240.,
                HD + 8. + list.iter().map(|&n| hh(n) + 8.).sum::<f64>() + 8.,
            )
        } else {
            let rows = list.chunks(cols);
            let n = rows.len();
            (
                DETAIL_W[cols - 1],
                HD + 8.
                    + rows
                        .map(|a| a.iter().map(|&n| hh(n)).fold(0., f64::max))
                        .sum::<f64>()
                    + 12. * n as f64,
            )
        }
    }
    /// 배치 없이 정해진 화면(자세히, 간단히)의 크기와 항목.
    fn whole(&self, k: Kind) -> (f64, f64, Vec<Item>) {
        if self.view == View::Simple {
            return self.simple(self.cfg.header);
        }
        let (w, h) = self.detail_size(k);
        (w, h, vec![Self::special(ItemKind::Detail, 0., 0., w, h), self.header(w)])
    }
    /// 간단히 보기는 어느 자리에서나 같은 모양이다. 윗줄 단추가 다 들어가는 폭까지만 줄인다.
    fn simple(&self, head: bool) -> (f64, f64, Vec<Item>) {
        let (n, cols) = (self.simple, self.cfg.simple_view.cols);
        let wide = if cols > 0 { n.min(cols as usize).max(1) } else { n.clamp(1, 6) };
        let mut w = PX * 2. + wide as f64 * 56.;
        if head {
            let bar = if self.cfg.head_btn == BtnLook::Text { 268. } else { 148. };
            w = w.max(bar + self.header(0.).x * 2.);
        }
        let top = if head { HD + 4. } else { PT };
        let inner = w - PX * 2.;
        let h = simple_rows(n, inner, cols) as f64 * SIMPLE.0 - SIMPLE.1;
        let mut items = vec![Self::special(ItemKind::Simple, PX, top, inner, h)];
        if head {
            items.push(self.header(w));
        }
        (w, top + h + PT, items)
    }
    fn px(&self, n: i32) -> f64 {
        n as f64 * (cell_size(self.cfg.ring_size).cw + G) - G
    }
    fn py(&self, n: i32) -> f64 {
        n as f64 * (cell_size(self.cfg.ring_size).ch + G) - G
    }
    fn widget(&self, c: &Cell, index: usize, cw: i32, ch: i32, x: f64, y: f64) -> Item {
        Item {
            kind: ItemKind::Widget {
                t: c.t,
                ai: c.ai.clone(),
                index,
            },
            cw,
            ch,
            x,
            y,
            w: self.px(cw),
            h: self.py(ch),
        }
    }
    fn special(kind: ItemKind, x: f64, y: f64, w: f64, h: f64) -> Item {
        Item {
            kind,
            cw: 0,
            ch: 0,
            x,
            y,
            w,
            h,
        }
    }
    /// 윗줄 단추. 끝 단추(둥글기 8)가 상자의 둥근 모서리에서 5pt 떨어지게 안으로 들인다.
    fn header(&self, w: f64) -> Item {
        let r = self.radius();
        let x = if r > 14. { r - 8. - (2. * r - 27.).sqrt() } else { 0. }.max(12.);
        Self::special(ItemKind::Header, x, 6., w - x * 2., 28.)
    }
    /// 아래쪽에 붙은 상자는 머리줄을 아래에 둔다. 보기를 바꾸면 위로만 자라므로 단추가 제자리에 있다.
    fn foot(p: Place, h: f64, mut items: Vec<Item>) -> Vec<Item> {
        if p.bottom() && items.iter().any(|i| i.kind == ItemKind::Header) {
            for i in &mut items {
                i.y = if i.kind == ItemKind::Header { h - 6. - i.h } else { i.y - (HD + 4. - PT) };
            }
        }
        items
    }
    /// 세 화면의 머리줄 가운데 가장 좁은 폭. 단추 크기를 여기에 맞춰 화면을 바꿔도 같게 한다.
    pub fn head_min(&self, p: Place) -> f64 {
        let k = self.cfg.board(p.kind());
        let glance = if k == Kind::C { f64::INFINITY } else { self.grid(k, true).0 };
        let w = glance.min(self.simple(true).0).min(self.detail_size(k).0);
        self.header(w).w
    }
    /// 보기를 바꾼 상자에서 `at`이 가리키는 곳이 `from`에 그대로 오게 하는 자리. 꼭짓점은 늘 제자리라 없다.
    pub fn pinned(&self, t: &Target, from: (f64, f64), at: impl Fn(&Layout) -> Option<(f64, f64)>) -> Option<Target> {
        if t.p.is_corner() { return None; }
        let l = self.solve(t, false).ok()?;
        let to = at(&l)?;
        let (dx, dy) = (from.0 - to.0, from.1 - to.1);
        let x = (l.a[0] + l.a[2]) / 2. + dx;
        let y = if t.p == Place::M { l.a[1] - 18. } else { (l.a[1] + l.a[3]) / 2. } + dy;
        let n = Target { x, y, free: true, slide: true, ..*t };
        self.solve(&n, false).is_ok().then_some(n)
    }
    // 배치와 닫힌 자리를 시안 순서대로 만든다.
    #[allow(clippy::too_many_arguments)]
    fn pack(
        &self,
        p: Place,
        k: Kind,
        a: Rect,
        b: Rect,
        ell: f64,
        s: f64,
        ox: f64,
        oy: f64,
        items: Vec<Item>,
        gap: f64,
    ) -> Layout {
        let w = self.work();
        let ex = |r: Rect| {
            if gap != 0. {
                r
            } else {
                [
                    if r[0] <= w[0] { r[0] - EXT } else { r[0] },
                    if r[1] <= w[1] { r[1] - EXT } else { r[1] },
                    if r[2] >= w[2] { r[2] + EXT } else { r[2] },
                    if r[3] >= w[3] { r[3] + EXT } else { r[3] },
                ]
            }
        };
        let flat = |r: Rect, side: Place| {
            let (x, y) = ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.);
            match side {
                Place::T => [x - 30., r[1] - EXT, x + 30., r[1] - 16.],
                Place::B => {
                    if gap != 0. {
                        [x - 30., r[3], x + 30., r[3] - 1.]
                    } else {
                        [x - 30., r[3] + 16., x + 30., r[3] + EXT]
                    }
                }
                Place::L => {
                    if gap != 0. {
                        [r[0], y - 30., r[0] - 1., y + 30.]
                    } else {
                        [r[0] - EXT, y - 30., r[0] - 16., y + 30.]
                    }
                }
                _ => {
                    if gap != 0. {
                        [r[2], y - 30., r[2] - 1., y + 30.]
                    } else {
                        [r[2] + 16., y - 30., r[2] + EXT, y + 30.]
                    }
                }
            }
        };
        let side_a = if k == Kind::C {
            if p.top() { Place::T } else { Place::B }
        } else {
            p
        };
        let side_b = if k == Kind::C {
            if p.left() { Place::L } else { Place::R }
        } else {
            p
        };
        Layout {
            p,
            k,
            ell,
            s,
            ox,
            oy,
            items,
            gap,
            a,
            b,
            ea: ex(a),
            eb: ex(b),
            fa: flat(a, side_a),
            fb: flat(b, side_b),
            isl: None,
            neck: None,
            wy: None,
        }
    }
    fn dock_pad(&self, p: Place) -> f64 {
        self.env.dock.filter(|(d, _)| *d == p).map_or(0., |(_, r)| {
            4. + match p {
                Place::B => self.env.h - r[1],
                Place::L => r[2],
                Place::R => self.env.w - r[0],
                _ => 0.,
            }
        })
    }
    /// 가로·세로 칸 배치의 크기와 항목.
    /// 선 옆 정보 창의 내용(폭, 높이, 항목). 위·아래 상자의 배치에서 누를 수 없는 단추만 뺀다.
    pub fn card(&self) -> (f64, f64, Vec<Item>) {
        if self.view == View::Detail {
            // 창에는 머리줄이 없으므로 그 자리를 접는다.
            let (w, h) = self.detail_size(Kind::H);
            let mut item = Self::special(ItemKind::Detail, 0., 0., w, h);
            item.y = 4. - HD;
            return (w, h + 4. - HD, vec![item]);
        }
        if self.view == View::Simple {
            return self.simple(false);
        }
        let mut l = self.layouts.clone();
        l.h.w.retain(|c| c.t != Widget::Tools);
        let l = super::edit::snug(l);
        Ctx { layouts: &l, ..*self }.grid(Kind::H, false)
    }
    fn grid(&self, k: Kind, head: bool) -> (f64, f64, Vec<Item>) {
        let g = self.layouts.get(k);
        let top = if head { HD + 4. } else { PT };
        let cw = PX * 2. + self.px(g.c);
        let ch = top + self.py(g.r) + PT;
        let sz = cell_size(self.cfg.ring_size);
        let mut items: Vec<_> =
            g.w.iter()
                .enumerate()
                .map(|(i, c)| {
                    self.widget(
                        c,
                        i,
                        c.w,
                        c.h,
                        PX + c.x as f64 * (sz.cw + G),
                        top + c.y as f64 * (sz.ch + G),
                    )
                })
                .collect();
        if head {
            items.push(self.header(cw));
        }
        (cw, ch, items)
    }
    pub fn solve(&self, tg: &Target, toast: bool) -> Result<Layout, No> {
        let (p, k) = (tg.p, tg.p.kind());
        if p == Place::M {
            return self.floating(tg);
        }
        if self.cfg.floats() {
            return Ok(self.apart(tg, toast));
        }
        let simple = toast || self.view != View::Glance;
        if k == Kind::C && !simple {
            // 사각형은 위·아래 상자와 같은 배치를 써서, 옮겨 갈 때 내용이 뒤섞이지 않는다.
            let rect = self.cfg.cshape == CornerShape::Rect;
            let c = if rect {
                self.edge(tg, toast)
            } else {
                self.corner(tg, self.work(), self.notch_box())
            };
            if c.is_ok() {
                return c;
            }
            let h = if p.top() { Place::T } else { Place::B };
            let v = if p.left() { Place::L } else { Place::R };
            let sides = if rect || tg.y.min(self.env.h - tg.y) < tg.x.min(self.env.w - tg.x) {
                [h, v]
            } else {
                [v, h]
            };
            for q in sides {
                if let Ok(l) = self.solve(
                    &Target {
                        p: q,
                        free: true,
                        ..*tg
                    },
                    toast,
                ) {
                    return Ok(l);
                }
            }
            return c;
        }
        self.edge(tg, toast)
    }
    /// 화면 끝에서 떨어져 뜨는 상자. 메뉴바, 노치, Dock을 가리지 않는 안쪽에서 연 자리에 가장 가깝게 놓는다.
    fn apart(&self, tg: &Target, toast: bool) -> Layout {
        let (p, k, g) = (tg.p, tg.p.kind(), self.cfg.float_gap);
        let mut z = [
            g,
            self.env.menu_h.max(self.env.notch.map_or(0., |n| n.1)) + g,
            self.env.w - g,
            self.env.h - self.env.task_h - g,
        ];
        if let Some((d, r)) = self.env.dock {
            match d {
                Place::L => z[0] = r[2] + g,
                Place::R => z[2] = r[0] - g,
                Place::B => z[3] = r[1] - g,
                _ => {}
            }
        }
        let (cw, ch, items) = if toast {
            (316., 84., vec![Self::special(ItemKind::Toast, 0., 0., 316., 84.)])
        } else if self.view != View::Glance {
            self.whole(self.cfg.board(k))
        } else {
            self.grid(self.cfg.board(k), self.cfg.header)
        };
        let items = Self::foot(p, ch, items);
        let s = 1f64.min((z[2] - z[0]) / cw).min((z[3] - z[1]) / ch);
        let (w, h) = (cw * s, ch * s);
        // 변을 따라가는 쪽은 마우스(또는 고정 위치)를 가운데로 둔다.
        let along = |v: f64, lo: f64, hi: f64, len: f64| {
            let u = if self.cfg.pos_mode == PosMode::Fixed && !tg.free { lo + (hi - lo) * self.cfg.pos / 100. } else { v };
            clamp(u - len / 2., lo, hi - len)
        };
        let x = if p.left() { z[0] } else if p.right() { z[2] - w } else { along(tg.x, z[0], z[2], w) };
        let y = if p.top() { z[1] } else if p.bottom() { z[3] - h } else { along(tg.y, z[1], z[3], h) };
        let r = [x, y, x + w, y + h];
        let mut l = self.pack(p, k, r, r, 0., s, x, y, items, g);
        // 가까운 변의 가운데(꼭짓점은 그 모퉁이)에서 자라고 그리로 줄어든다. 끝이 뒤집힌 사각형은 그려지지 않는다.
        let c = if p.left() { x + 30. } else if p.right() { x + w - 30. } else { x + w / 2. };
        l.fa = match p {
            Place::L => [x, y + h / 2. - 30., x - 1., y + h / 2. + 30.],
            Place::R => [x + w, y + h / 2. - 30., x + w - 1., y + h / 2. + 30.],
            _ if p.top() => [c - 30., y, c + 30., y - 1.],
            _ => [c - 30., y + h, c + 30., y + h - 1.],
        };
        l.fb = l.fa;
        l
    }
    fn edge(&self, tg: &Target, toast: bool) -> Result<Layout, No> {
        let (p, k, w, nb, fl) = (
            tg.p,
            tg.p.kind(),
            self.work(),
            self.notch_box(),
            self.cfg.flare,
        );
        let simple = toast || self.view != View::Glance;
        let head = self.cfg.header;
        let (cw, chh, items) = if toast {
            (
                316.,
                84.,
                vec![Self::special(ItemKind::Toast, 0., 0., 316., 84.)],
            )
        } else if simple {
            self.whole(self.cfg.board(k))
        } else {
            self.grid(self.cfg.board(k), head)
        };
        let items = Self::foot(p, chh, items);
        let behind = self.cfg.dock_way == DockWay::Behind;
        if k == Kind::C {
            let mut pd = if p.top() { self.pad_t() } else { self.pad_b() };
            let mut pdx = 0.;
            if behind {
                if p.bottom() {
                    pd = pd.max(self.dock_pad(Place::B));
                }
                if p.left() {
                    pdx = self.dock_pad(Place::L);
                }
                if p.right() {
                    pdx = self.dock_pad(Place::R);
                }
            }
            let mut height = w[3] - w[1] - 24. - pd;
            let mut width = f64::INFINITY;
            if behind && let Some((ds, d)) = self.env.dock {
                if p.top() && ds == Place::B {
                    height = height.min(d[1] - w[1] - 8. - pd);
                }
                if p.left() && ds == Place::R {
                    width = d[0] - w[0] - 8.;
                }
                if p.right() && ds == Place::L {
                    width = w[2] - d[2] - 8.;
                }
            }
            let s = 1f64.min(height / chh).min(width / cw);
            let (ww, hh) = (cw * s + pdx, chh * s + pd);
            let x = if p.left() { w[0] } else { w[2] - ww };
            let y = if p.top() { w[1] } else { w[3] - hh };
            let r = [x, y, x + ww, y + hh];
            if nb.is_some_and(|n| p.top() && cross(r, n)) {
                return Err(No::Notch);
            }
            if !behind
                && self.cfg.dock_way != DockWay::Cover
                && self.env.dock.is_some_and(|(_, d)| cross(r, d))
            {
                return Err(No::Dock);
            }
            return Ok(self.pack(
                p,
                k,
                r,
                r,
                0.,
                s,
                x + if p.left() { pdx } else { 0. },
                y + if p.top() { pd } else { 0. },
                items,
                0.,
            ));
        }
        let vert = k == Kind::V;
        let mut lo = if vert { self.env.menu_h } else { w[0] };
        let mut hi = if vert {
            self.env.h - self.env.task_h
        } else {
            w[2]
        };
        if behind && let Some((d, r)) = self.env.dock {
            match (vert, d) {
                (true, Place::B) => hi = hi.min(r[1] - 8.),
                (false, Place::L) => lo = lo.max(r[2] + 8.),
                (false, Place::R) => hi = hi.min(r[0] - 8.),
                _ => {}
            }
        }
        let (mut len, mut dep) = if vert { (chh, cw) } else { (cw, chh) };
        let mut depth_scale = if vert { w[2] - w[0] - 20. } else { w[3] - w[1] - 20. } / dep;
        if behind && let Some((ds, d)) = self.env.dock {
            let room = match (p, ds) {
                (Place::T, Place::B) => d[1] - w[1] - 8. - self.pad_t(),
                (Place::L, Place::R) => d[0] - w[0] - 8.,
                (Place::R, Place::L) => w[2] - d[2] - 8.,
                _ => f64::INFINITY,
            };
            depth_scale = depth_scale.min(room / dep);
        }
        let s = 1f64.min((hi - lo - 2. * fl - 8.) / len).min(depth_scale);
        len *= s;
        dep *= s;
        let u = if self.cfg.pos_mode == PosMode::Fixed && !tg.free {
            lo + (hi - lo) * self.cfg.pos / 100.
        } else if vert {
            tg.y
        } else {
            tg.x
        };
        let mut c = clamp(u, lo + len / 2. + fl + 4., hi - len / 2. - fl - 4.);
        let mut gap = 0.;
        let mut pad = if p == Place::T {
            self.pad_t()
        } else if p == Place::B {
            self.pad_b()
        } else {
            0.
        };
        if p == Place::T
            && let Some(nb) = nb
        {
            let hide = self.cfg.notch == Avoid::Hide && !tg.slide;
            if u > nb[0] && u < nb[2] && hide {
                return Err(No::Notch);
            }
            c = dodge(c, len, (lo, hi), (nb[0] - fl, nb[2] + fl), hide, u).ok_or(No::Notch)?;
        }
        if p == Place::T
            && self.cfg.notch == Avoid::Over
            && w[1] == 0.
            && let Some((nw, nh)) = self.env.notch
            && c - len / 2. < self.env.w / 2. + nw / 2.
            && c + len / 2. > self.env.w / 2. - nw / 2.
        {
            pad = pad.max(nh + 2.);
        }
        if p == Place::T
            && self.cfg.mat != Material::Bar
            && let Some(i) = self.island()
            && c - len / 2. < i[2] + 8.
            && c + len / 2. > i[0] - 8.
        {
            match self.cfg.isl {
                IslandWay::Hide if !tg.slide => return Err(No::Island),
                IslandWay::Side | IslandWay::Hide => {
                    c = dodge(c, len, (lo, hi), (i[0] - fl - 8., i[2] + fl + 8.), false, u)
                        .ok_or(No::Island)?;
                }
                IslandWay::Swallow => {
                    c = if len > i[2] - i[0] + 28. {
                        clamp(c, i[2] + 14. - len / 2., i[0] - 14. + len / 2.)
                    } else {
                        self.env.w / 2.
                    };
                    let (a, b) = (c - len / 2., c + len / 2.);
                    let flo = self.cfg.isl_edge == IslandEdge::Float;
                    let g = if flo { 5. } else { 0. };
                    let mut l = if w[1] > 0. {
                        let y = w[1] + if flo { 6. } else { 0. };
                        let r = [a, if flo { y } else { y - 30. }, b, y + dep];
                        let n = [
                            i[0] - 7.,
                            if flo { i[1] - 3. } else { -EXT },
                            i[2] + 7.,
                            y + 26.,
                        ];
                        let mut l = self.pack(p, k, r, n, 1., s, a, y, items, g);
                        l.eb = n;
                        l.neck = Some((
                            n[0] - if flo { 0. } else { 26. },
                            n[2] + if flo { 0. } else { 26. },
                        ));
                        l
                    } else {
                        let y = if flo { i[1] - 3. } else { 0. };
                        let pd = i[3].max(self.pad_t()) - y;
                        let r = [a, y, b, y + pd + dep];
                        self.pack(p, k, r, r, 0., s, a, y + pd, items, g)
                    };
                    l.isl = Some(i);
                    l.wy = Some(0.);
                    l.fa = i;
                    l.fb = i;
                    return Ok(l);
                }
            }
        }
        if let Some((d, r)) = self.env.dock
            && d == p
        {
            let o = if vert {
                (r[1] - 8., r[3] + 8.)
            } else {
                (r[0] - 8., r[2] + 8.)
            };
            let touch = c + len / 2. + fl > o.0 && c - len / 2. - fl < o.1;
            let thick = match p {
                Place::B => self.env.h - r[1],
                Place::L => r[2],
                _ => self.env.w - r[0],
            };
            match self.cfg.dock_way {
                DockWay::Cover => {}
                DockWay::Behind => {
                    if touch {
                        pad = 4. + thick;
                    }
                }
                DockWay::Above => {
                    if touch {
                        gap = 8. + thick;
                    }
                }
                opt => {
                    c = dodge(
                        c,
                        len,
                        (lo, hi),
                        (o.0 - fl, o.1 + fl),
                        opt == DockWay::Hide && !tg.slide,
                        u,
                    )
                    .ok_or(No::Dock)?;
                }
            }
        }
        dep += pad;
        let (a, b) = (c - len / 2., c + len / 2.);
        let r = match p {
            Place::T => [a, w[1], b, w[1] + dep],
            Place::B => {
                let y = if gap != 0. { self.env.h - gap } else { w[3] };
                [a, y - dep, b, y]
            }
            Place::L => {
                let x = if gap != 0. { gap } else { w[0] };
                [x, a, x + dep, b]
            }
            _ => {
                let x = if gap != 0. { self.env.w - gap } else { w[2] };
                [x - dep, a, x, b]
            }
        };
        if !behind
            && self.cfg.dock_way != DockWay::Cover
            && self.env.dock.is_some_and(|(_, d)| cross(r, d))
        {
            return Err(No::Dock);
        }
        if nb.is_some_and(|n| cross(r, n)) {
            return Err(No::Notch);
        }
        Ok(self.pack(
            p,
            k,
            r,
            r,
            0.,
            s,
            r[0] + if p == Place::L { pad } else { 0. },
            r[1] + if p == Place::T { pad } else { 0. },
            items,
            gap,
        ))
    }
    fn corner(&self, tg: &Target, w: Rect, nb: Option<Rect>) -> Result<Layout, No> {
        let p = tg.p;
        let (lf, tp) = (p.left(), p.top());
        let ls = &self.layouts.c.w;
        let n = ls.len();
        if n == 0 {
            return Err(No::Empty);
        }
        let dx = if lf { tg.x - w[0] } else { w[2] - tg.x };
        let dy = if tp { tg.y - w[1] } else { w[3] - tg.y };
        let t = clamp((dx.max(0.) - dy.max(0.)) / self.cfg.corner, -1., 1.) / 2. + 0.5;
        let mut pd = if tp { self.pad_t() } else { self.pad_b() };
        let mut pdx = 0.;
        let behind = self.cfg.dock_way == DockWay::Behind;
        if behind {
            if !tp {
                pd = pd.max(self.dock_pad(Place::B));
            }
            pdx = self.dock_pad(if lf { Place::L } else { Place::R });
        }
        let mut max_w = w[2] - w[0] - 24. - pdx;
        let mut max_h = self.env.h - self.env.menu_h - self.env.task_h - 24.;
        if tp && let Some(nb) = nb {
            max_w = if lf { nb[0] } else { self.env.w - nb[2] } - self.cfg.flare - pdx;
        }
        if !behind
            && self.cfg.dock_way != DockWay::Cover
            && let Some((ds, d)) = self.env.dock
        {
            if !tp && ds == Place::B {
                max_w = if lf { d[0] } else { self.env.w - d[2] } - 8. - self.cfg.flare;
            }
            if ds == if lf { Place::L } else { Place::R } {
                max_h = if tp { d[1] - w[1] } else { w[3] - d[3] } - 8. - self.cfg.flare - pd;
            }
        }
        // Dock 뒤쪽의 정보는 두께만큼 안으로 옮긴다.
        if behind {
            max_h -= pd - if tp { self.pad_t() } else { self.pad_b() };
            if let Some((ds, d)) = self.env.dock {
                if tp && ds == Place::B {
                    max_h = max_h.min(d[1] - w[1] - 8. - pd);
                }
                if lf && ds == Place::R {
                    max_w = max_w.min(d[0] - w[0] - 8.);
                } else if !lf && ds == Place::L {
                    max_w = max_w.min(w[2] - d[2] - 8.);
                }
            }
        }
        let m = n - 1;
        let cn = |j: usize| {
            if p == Place::Tl {
                0
            } else if p == Place::Br {
                m
            } else {
                j
            }
        };
        let arms = |j: usize| {
            let rest: Vec<_> = (0..n).filter(|i| *i != cn(j)).collect();
            let (mut v, mut h) = if lf {
                (rest[..j].to_vec(), rest[j..].to_vec())
            } else {
                (rest[j..].to_vec(), rest[..j].to_vec())
            };
            if !tp {
                v.reverse();
            }
            if !lf {
                h.reverse();
            }
            (v, h)
        };
        let ln = |i: usize, v: bool| {
            if v && ls[i].t.graph() {
                1
            } else {
                ls[i].w
            }
        };
        let len = |j| {
            let (v, h) = arms(j);
            (
                PX * 2. + self.px(1 + h.iter().map(|&i| ln(i, false)).sum::<i32>()),
                PT * 2. + self.py(1 + v.iter().map(|&i| ln(i, true)).sum::<i32>()),
            )
        };
        let want = if lf { 1. - t } else { t } * m as f64;
        let (mut j, mut best) = (0, 1e9);
        for i in 0..n {
            let (ww, hh) = len(i);
            let cost =
                ((ww - max_w).max(0.) + (hh - max_h).max(0.)) * 100. + (i as f64 - want).abs();
            if cost < best {
                best = cost;
                j = i;
            }
        }
        let (lw, lh) = len(j);
        let s = 1f64.min(max_w / lw).min(max_h / lh);
        if s < 0.6 {
            return Err(No::Room);
        }
        let sz = cell_size(self.cfg.ring_size);
        let mut items = Vec::new();
        let mut put = |i: usize, off: i32, arm: Kind| {
            let c = if arm == Kind::H { ln(i, false) } else { 1 };
            let r = if arm == Kind::V { ln(i, true) } else { 1 };
            let ww = self.px(c);
            let hh = self.py(r);
            let x = if arm == Kind::H {
                off as f64 * (sz.cw + G)
            } else {
                0.
            };
            let y = if arm == Kind::V {
                off as f64 * (sz.ch + G)
            } else {
                0.
            };
            items.push(self.widget(
                &ls[i],
                i,
                c,
                r,
                if lf { PX + x } else { -PX - x - ww },
                if tp { PT + y } else { -PT - y - hh },
            ));
        };
        put(cn(j), 0, Kind::C);
        let (v, h) = arms(j);
        let mut o = 1;
        for i in h {
            put(i, o, Kind::H);
            o += ln(i, false);
        }
        o = 1;
        for i in v {
            put(i, o, Kind::V);
            o += ln(i, true);
        }
        let (cx, cy) = (if lf { w[0] } else { w[2] }, if tp { w[1] } else { w[3] });
        let (tt, u, ww, hh) = (
            (PX * 2. + sz.cw) * s + pdx,
            (PT * 2. + sz.ch) * s + pd,
            lw * s + pdx,
            lh * s + pd,
        );
        let a = [
            if lf { cx } else { cx - ww },
            if tp { cy } else { cy - u },
            if lf { cx + ww } else { cx },
            if tp { cy + u } else { cy },
        ];
        let b = [
            if lf { cx } else { cx - tt },
            if tp { cy } else { cy - hh },
            if lf { cx + tt } else { cx },
            if tp { cy + hh } else { cy },
        ];
        Ok(self.pack(
            p,
            Kind::C,
            a,
            b,
            1.,
            s,
            cx + if lf { pdx } else { -pdx },
            if tp { cy + pd } else { cy - pd },
            items,
            0.,
        ))
    }
    fn tile(&self, ls: &[Cell], max_w: f64, max_h: f64) -> Result<(f64, f64, f64, Vec<Item>), No> {
        let min_c = ls.iter().map(|c| c.w).max().ok_or(No::Empty)?;
        let sum = ls.iter().map(|c| c.w).sum::<i32>();
        let mut best = None;
        for cols in min_c..=sum {
            let mut rows: Vec<Vec<(usize, i32)>> = vec![vec![]];
            let mut used = 0;
            for (i, c) in ls.iter().enumerate() {
                if used + c.w > cols {
                    rows.push(vec![]);
                    used = 0;
                }
                rows.last_mut().unwrap().push((i, c.w));
                used += c.w;
            }
            let gap: i32 = rows
                .iter()
                .map(|r| cols - r.iter().map(|i| i.1).sum::<i32>())
                .sum();
            let ww = PX * 2. + self.px(cols);
            let hh = PT * 2. + self.py(rows.len() as i32);
            let s = 1f64.min(max_w / ww).min(max_h / hh);
            let cost = gap as f64 * 0.7 + (ww / hh / 1.6).ln().abs() + (1. - s) * 20.;
            if best.as_ref().is_none_or(|(b, _, _, _, _, _)| cost < *b) {
                best = Some((cost, cols, rows, ww, hh, s));
            }
        }
        let (_, cols, rows, ww, hh, s) = best.ok_or(No::Empty)?;
        let mut items = Vec::new();
        let sz = cell_size(self.cfg.ring_size);
        for (y, mut r) in rows.into_iter().enumerate() {
            let rest = cols - r.iter().map(|i| i.1).sum::<i32>();
            if rest != 0 {
                let rank = |t| match t {
                    Widget::Reset => 1,
                    Widget::Pace => 2,
                    Widget::Tokens => 3,
                    Widget::Ring => 4,
                    Widget::Tools => 5,
                    _ => 0,
                };
                if let Some(i) = r
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, a)| rank(ls[a.0].t))
                    .map(|a| a.0)
                {
                    r[i].1 += rest;
                }
            }
            let mut x = 0;
            for (i, c) in r {
                items.push(self.widget(
                    &ls[i],
                    i,
                    c,
                    1,
                    PX + x as f64 * (sz.cw + G),
                    PT + y as f64 * (sz.ch + G),
                ));
                x += c;
            }
        }
        Ok((ww, hh, s, items))
    }
    fn floating(&self, tg: &Target) -> Result<Layout, No> {
        let mut z = [
            12.,
            self.env.menu_h + 8.,
            self.env.w - 12.,
            self.env.h - self.env.task_h - 8.,
        ];
        if let Some((d, r)) = self.env.dock {
            match d {
                Place::L => z[0] += r[2],
                Place::R => z[2] = r[0] - 12.,
                Place::B => z[3] = r[1] - 8.,
                _ => {}
            }
        }
        let (ww, hh, s, items) = if self.view != View::Glance {
            let (ww, hh, items) = self.whole(Kind::H);
            let s = 1f64.min((z[3] - z[1]) / hh).min((z[2] - z[0]) / ww);
            (ww, hh, s, items)
        } else if self.cfg.cshape == CornerShape::Rect {
            let (ww, hh, items) = self.grid(Kind::H, self.cfg.header);
            let s = 1f64.min((z[3] - z[1]) / hh).min((z[2] - z[0]) / ww);
            (ww, hh, s, items)
        } else {
            self.tile(&self.layouts.c.w, z[2] - z[0], z[3] - z[1])?
        };
        let (w, h) = (ww * s, hh * s);
        let x = clamp(tg.x - w / 2., z[0], z[2] - w);
        let mut y = tg.y + 18.;
        if y + h > z[3] && !(tg.slide && tg.free) {
            y = tg.y - 18. - h;
        }
        y = clamp(y, z[1], z[3] - h);
        let r = [x, y, x + w, y + h];
        let mut l = self.pack(
            Place::M,
            if self.view != View::Glance {
                Kind::H
            } else {
                Kind::C
            },
            r,
            r,
            0.,
            s,
            x,
            y,
            items,
            1.,
        );
        let (mx, my) = (clamp(tg.x, x, x + w), clamp(tg.y, y, y + h));
        l.fa = [mx - 14., my - 10., mx + 14., my + 10.];
        l.fb = l.fa;
        Ok(l)
    }
    pub fn aim(&self, p: Place, toast: bool) -> Option<Target> {
        if p.is_corner() {
            return Some(Target {
                p,
                x: if p.left() { 0. } else { self.env.w },
                y: if p.top() { 0. } else { self.env.h },
                free: true,
                slide: false,
                key: false,
            });
        }
        for f in [0.5, 0.2, 0.8, 0.12, 0.88] {
            let t = Target {
                p,
                x: self.env.w * f,
                y: self.env.h * f,
                free: true,
                slide: false,
                key: false,
            };
            if self.solve(&t, toast).is_ok() {
                return Some(t);
            }
        }
        None
    }
    /// 변의 `pos`(0~100%) 자리나 꼭짓점. 막힌 곳에서는 비켜 간다.
    pub fn spot(&self, p: Place, pos: f64) -> Target {
        let f = pos / 100.;
        Target {
            p,
            x: if p.left() { 0. } else if p.right() { self.env.w } else { self.env.w * f },
            y: if p.top() { 0. } else if p.bottom() { self.env.h } else { self.env.h * f },
            free: true,
            slide: true,
            key: false,
        }
    }
    /// 버튼이 한 곳에서만 나올 때 그 자리.
    pub fn button(&self) -> Option<Target> {
        if self.cfg.tap_at != TapAt::Spot { return None; }
        let mut t = self.spot(self.cfg.tap_place, self.cfg.tap_pos);
        if t.p == Place::T { t.x = self.off_notch(t.x, self.tap_half()); }
        Some(t)
    }
    /// 버튼에서 연 상자가 놓일 자리. 버튼과 떨어진 곳이면 마우스가 상자 밖에 있으므로 단축키로 연 상자처럼 다룬다.
    pub fn landing(&self, t: Target) -> Target {
        let away = self.cfg.box_away();
        if self.cfg.pos_mode == PosMode::Spot {
            return Target { key: away, ..self.spot(self.cfg.box_place, self.cfg.box_pos) };
        }
        self.button().map_or(t, |b| Target { free: self.cfg.pos_mode != PosMode::Fixed, key: away, ..b })
    }
    fn tap_half(&self) -> f64 {
        if self.cfg.open != Open::Click { return 42.; }
        (if self.cfg.tap_shape == TapShape::Thin { 72. } else { 42. }) * self.cfg.tap_size / 100.
    }
    /// 노치 뒤에 숨지 않게 가까운 옆으로 비킨다.
    fn off_notch(&self, c: f64, half: f64) -> f64 {
        let Some((nw, _)) = self.env.notch else { return c };
        let (mid, far) = (self.env.w / 2., nw / 2. + half + 8.);
        if (c - mid).abs() >= far { c } else if c < mid { mid - far } else { mid + far }
    }
    /// 화면 끝에 보일 버튼. 눌러서 열 때는 상자 모양이나 Dock과 상관없이 마우스가 닿은 화면 끝에 둔다.
    pub fn tap(&self, l: &Layout, tx: f64, ty: f64) -> Tap {
        let dir = |p: Place| {
            let (x, y) = (f64::from(p.left()) - f64::from(p.right()), f64::from(p.top()) - f64::from(p.bottom()));
            let n = x.hypot(y).max(1.);
            (x / n, y / n)
        };
        if self.cfg.open != Open::Click || l.isl.is_some() {
            let (a, b) = self.bump(l, tx, ty);
            return Tap { a, b, out: None, flare: 44., radius: None, free: false, arrow: false, dir: dir(l.p), thick: 20., work: None };
        }
        let (cfg, k) = (self.cfg, self.cfg.tap_size / 100.);
        let arrow = cfg.tap_shape == TapShape::Arrow;
        let free = cfg.tap_form == TapForm::Float;
        // 반 길이, 두께, 자락, 모서리.
        let (half, d, flare, radius) = match (cfg.tap_shape, free) {
            (TapShape::Long, false) => (42., 20., 44., None),
            (TapShape::Long, true) => (38., 20., 1., None),
            (TapShape::Round, false) => (24., 24., 16., Some(24. * k)),
            (TapShape::Round, true) => (15., 30., 1., None),
            (TapShape::Thin, false) => (72., 6., 10., Some(6. * k)),
            (TapShape::Thin, true) => (72., 6., 1., None),
            (TapShape::Arrow, false) => (20., 13., 1., None),
            (TapShape::Arrow, true) => (14., 15., 1., None),
        };
        let (half, d) = (half * k, d * k);
        let slime = !cfg.floats();
        let work = [
            0.,
            if slime && cfg.menu_way == MenuWay::Below { self.env.menu_h } else { 0. },
            self.env.w,
            self.env.h - if self.env.windows { self.env.task_h } else { 0. },
        ];
        // 꼭짓점 상자도 버튼은 마우스가 닿은 변에 둔다.
        let (dx, dy) = (tx.min(self.env.w - tx), ty.min(self.env.h - ty));
        let side = match l.p {
            p if !p.is_corner() => p,
            p if dy <= dx => if p.top() { Place::T } else { Place::B },
            p => if p.left() { Place::L } else { Place::R },
        };
        let flat = side.kind() == Kind::H;
        let (lf, tp) = (l.p.left(), l.p.top());
        // 붙은 버튼은 꼭짓점 가까이에서 두 변에 함께 걸친다.
        if l.p.is_corner() && !free && !arrow && dx.max(dy) < 66. * k {
            let e = if cfg.tap_shape == TapShape::Round { d } else { half * 1.5714285714285714 };
            let arm = |w: f64, h: f64| [
                if lf { -EXT } else { work[2] - w },
                if tp { work[1] - EXT } else { work[3] - h },
                if lf { w } else { work[2] + EXT },
                if tp { work[1] + h } else { work[3] + EXT },
            ];
            let legacy = slime && cfg.tap_shape == TapShape::Long;
            return Tap { a: arm(e, d), b: arm(d, e), out: (!legacy).then(|| arm(-4., -4.)), flare, radius, free, arrow, dir: dir(l.p), thick: d, work: Some(work) };
        }
        let (lo, hi) = if flat { (0., self.env.w) } else { (work[1], work[3]) };
        let mut c = if flat { tx } else { ty };
        if slime && !l.p.is_corner() {
            let r = if flat { (l.a[0], l.a[2]) } else { (l.b[1], l.b[3]) };
            c = clamp(c, r.0 + 20., r.1 - 20.);
        }
        if free || arrow {
            let m = half + if free { cfg.tap_gap } else { 0. };
            c = clamp(c, lo + m, hi - m);
        }
        if side == Place::T { c = self.off_notch(c, half); }
        // 변에서 안쪽으로 `u`부터 `v`까지.
        let band = |u: f64, v: f64| match side {
            Place::T => [c - half, work[1] + u, c + half, work[1] + v],
            Place::B => [c - half, work[3] - v, c + half, work[3] - u],
            Place::L => [u, c - half, v, c + half],
            _ => [work[2] - v, c - half, work[2] - u, c + half],
        };
        let (a, out) = if free {
            (band(cfg.tap_gap, cfg.tap_gap + d), band(-d - 6., -6.))
        } else if arrow {
            (band(0., d), band(-d - 6., -6.))
        } else {
            (band(-EXT, d), band(-EXT, -4.))
        };
        let legacy = slime && !free && cfg.tap_shape == TapShape::Long && !l.p.is_corner() && l.gap == 0.;
        Tap { a, b: a, out: (!legacy).then_some(out), flare, radius, free, arrow, dir: dir(side), thick: d, work: Some(work) }
    }
    pub fn bump(&self, l: &Layout, tx: f64, ty: f64) -> (Rect, Rect) {
        let w = self.work();
        let x = clamp(tx, l.a[0] + 20., l.a[2] - 20.);
        let y = clamp(ty, l.b[1] + 20., l.b[3] - 20.);
        let d = 20.;
        if let Some(i) = l.isl {
            let q = [
                i[0] - 6.,
                if l.gap != 0. { i[1] - 3. } else { -EXT },
                i[2] + 6.,
                i[3] + if l.neck.is_some() { 16. } else { 12. },
            ];
            return (q, q);
        }
        if self.cfg.floats() {
            // 떨어진 상자는 돌기도 상자가 놓일 자리에 따로 뜬다.
            let a = l.a;
            let q = match l.p {
                Place::L => [a[0], y - 42., a[0] + d, y + 42.],
                Place::R => [a[2] - d, y - 42., a[2], y + 42.],
                p => {
                    let x = if p.left() { a[0] + 42. } else if p.right() { a[2] - 42. } else { x };
                    if p.top() { [x - 42., a[1], x + 42., a[1] + d] } else { [x - 42., a[3] - d, x + 42., a[3]] }
                }
            };
            return (q, q);
        }
        if l.k == Kind::C {
            let (lf, tp, e) = (l.p.left(), l.p.top(), 66.);
            return (
                [
                    if lf { -EXT } else { w[2] - e },
                    if tp { w[1] - EXT } else { w[3] - d },
                    if lf { e } else { w[2] + EXT },
                    if tp { w[1] + d } else { w[3] + EXT },
                ],
                [
                    if lf { -EXT } else { w[2] - d },
                    if tp { w[1] - EXT } else { w[3] - e },
                    if lf { d } else { w[2] + EXT },
                    if tp { w[1] + e } else { w[3] + EXT },
                ],
            );
        }
        let r = match l.p {
            Place::T => [x - 42., w[1] - EXT, x + 42., w[1] + d],
            Place::B => [
                x - 42.,
                l.a[3] - d,
                x + 42.,
                if l.gap != 0. { l.a[3] } else { l.a[3] + EXT },
            ],
            Place::L => [
                if l.gap != 0. { l.a[0] } else { -EXT },
                y - 42.,
                l.a[0] + d,
                y + 42.,
            ],
            _ => [
                l.a[2] - d,
                y - 42.,
                if l.gap != 0. { l.a[2] } else { l.a[2] + EXT },
                y + 42.,
            ],
        };
        (r, r)
    }
    pub fn zone_at(&self, x: f64, y: f64, down: bool) -> Option<Target> {
        if down && self.cfg.drag_off {
            return None;
        }
        if let Some(t) = self.button() {
            let (dx, dy) = ((x - t.x).abs(), (y - t.y).abs());
            let hot = [Place::Tl, Place::Tr, Place::Bl, Place::Br].iter().position(|p| *p == t.p).is_some_and(|i| self.env.hot[i]);
            // 버튼이 놓인 변에 닿았고 버튼 둘레 안인가. 꼭짓점은 두 변 모두에서 받는다.
            let touch = t.p.kind() != Kind::V && dy < TOUCH || t.p.kind() != Kind::H && dx < TOUCH;
            let near = dx.max(dy) < self.tap_half() + if t.p.is_corner() { 48. } else { 18. };
            return (touch && near && !hot && !self.env.off[t.p as usize]).then_some(t);
        }
        // 메뉴바에서 띄우지 않기: 위쪽 끝은 닿지 않은 것으로 보고, 옆 끝에서도 위 꼭짓점으로 가지 않는다.
        let bar = self.cfg.menu_way == MenuWay::Hide && self.env.menu_h > 0.;
        if bar && y < self.env.menu_h {
            return None;
        }
        let (t, b, l, r) = (y < TOUCH, self.env.h - y < TOUCH, x < TOUCH, self.env.w - x < TOUCH);
        if !(t || b || l || r) {
            return None;
        }
        let cz = self.cfg.corner;
        let (nl, nr, nt, nb) = (x < cz, self.env.w - x < cz, y < cz && !bar, self.env.h - y < cz);
        let cn = if (t || b) && (nl || nr) {
            Some(match (t, nl) {
                (true, true) => Place::Tl,
                (true, false) => Place::Tr,
                (false, true) => Place::Bl,
                _ => Place::Br,
            })
        } else if (l || r) && (nt || nb) {
            Some(match (nt, l) {
                (true, true) => Place::Tl,
                (true, false) => Place::Tr,
                (false, true) => Place::Bl,
                _ => Place::Br,
            })
        } else {
            None
        };
        if let Some(i) = cn.and_then(|c| [Place::Tl, Place::Tr, Place::Bl, Place::Br].iter().position(|p| *p == c))
            && self.env.hot[i]
        {
            return None;
        }
        let on = |p: &Place| self.cfg.places.contains(p) && !self.env.off[*p as usize];
        if self.cfg.corner_quiet && cn.is_some_and(|c| !on(&c)) {
            return None;
        }
        let p = cn.filter(on).unwrap_or(if t {
            Place::T
        } else if b {
            Place::B
        } else if l {
            Place::L
        } else {
            Place::R
        });
        if !on(&p) {
            return None;
        }
        let g = Target {
            p,
            x,
            y,
            free: false,
            slide: false,
            key: false,
        };
        if !p.is_corner()
            && self.cfg.pos_mode == PosMode::Fixed
            && let Ok(q) = self.solve(&g, false)
            && (if p.kind() == Kind::V {
                y < q.a[1] || y > q.a[3]
            } else {
                x < q.a[0] || x > q.a[2]
            })
        {
            return None;
        }
        Some(g)
    }
}
