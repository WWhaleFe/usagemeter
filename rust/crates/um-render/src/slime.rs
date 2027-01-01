//! 확정 시안 v3의 상자 내용. 좌표와 글자 크기는 줄이기 전 pt.

use std::collections::HashMap;

use std::borrow::Cow;

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use kurbo::{Arc, BezPath, PathEl, Point, Shape, Vec2};
use tiny_skia::{FillRule, LineCap, LineJoin, PathBuilder, Pixmap, Stroke, Transform};
use um_core::{
    settings::BarFillMode,
    slime::{
        config::*,
        edit::limits,
        layout::{self, Item, ItemKind, PART_PAD, SIMPLE, View, simple_rows},
    },
    types::Rgba,
};

use crate::text::{self, Span};

/// 상자에 보일 AI 한 곳. 값은 쓴 비율(0~100).
#[derive(Clone, Debug)]
pub struct AiData {
    pub id: String,
    pub name: String,
    pub plan: Option<String>,
    pub color: Rgba,
    pub failed: bool,
    pub five: Option<Limit>,
    pub weekly: Option<Limit>,
    pub extra: Vec<Limit>,
    pub items: Vec<Limit>,
}

#[derive(Clone, Debug)]
pub struct Limit {
    /// 색 차례: 5시간 0, 주간 1, 그 밖의 한도 2부터.
    pub slot: usize,
    /// 세부 항목 id("weekly", "model:Fable:weekly").
    pub id: String,
    /// 세부 항목 화면에서 정한 색.
    pub color: Rgba,
    pub label: String,
    pub used: f64,
    /// 초기화까지 남은 시간. 모르면 None.
    pub hours_left: Option<f64>,
    /// 초기화 시각(Unix 초).
    pub reset_at: Option<i64>,
    /// 전체 창 길이(시간).
    pub window: f64,
}

#[derive(Clone, Debug)]
pub struct ToastText {
    pub ai: String,
    pub title: String,
    pub body: String,
}

/// 넓을 때와 좁을 때의 글.
#[derive(Clone, Debug, Default)]
pub struct TextTile {
    pub label: (String, String),
    pub value: (String, String),
    pub note: (String, String),
}

#[derive(Clone, Debug)]
pub struct ChartData {
    pub ai: String,
    pub name: String,
    pub title_wide: String,
    /// x는 0~1, y는 쓴 비율.
    pub points: Vec<(f64, f64)>,
}

/// 하루마다의 막대. 마지막이 오늘이다.
#[derive(Clone, Debug, Default)]
pub struct DayBars {
    /// (요일, 값, 값의 글)
    pub days: Vec<(String, f64, String)>,
}

/// 요일마다 24시간의 농도(0~1).
#[derive(Clone, Debug, Default)]
pub struct HeatRows {
    pub rows: Vec<(String, [f64; 24])>,
}

/// 모델 하나가 쓴 몫.
#[derive(Clone, Debug, Default)]
pub struct ModelShare {
    pub name: String,
    pub share: f64,
    pub text: String,
}

#[derive(Clone, Debug)]
pub struct Words {
    pub glance: String,
    pub detail: String,
    pub simple: String,
    pub settings: String,
    pub close: String,
    /// 배치 편집을 끝내는 단추.
    pub done: String,
    pub refresh: String,
    pub analytics: String,
    pub lines: String,
    /// 그래프 화살표.
    pub prev: String,
    pub next: String,
    pub retrying: String,
    pub five: String,
    pub weekly: String,
    pub day: String,
    pub hour: String,
    pub minute: String,
    pub all: String,
    pub all_wide: String,
    pub ago: String,
    pub now: String,
    pub week_pace: String,
    /// `%@` 자리에 %가 들어간다.
    pub spare: String,
    pub ahead: String,
    pub even: String,
    pub days: String,
    pub today: String,
    pub heat: String,
    pub resets: String,
    pub token_days: String,
    pub models: String,
    pub no_data: String,
    pub logs_off: String,
}

/// 자료를 만들기 전에 쓰는 글.
pub static NO_WORDS: std::sync::LazyLock<Words> = std::sync::LazyLock::new(Words::default);

impl Words {
    /// 단추에 적을 글.
    pub fn action(&self, a: Action) -> &str {
        match a {
            Action::Glance => &self.glance,
            Action::Detail => &self.detail,
            Action::Simple => &self.simple,
            Action::Settings => &self.settings,
            Action::Close => &self.close,
            Action::Refresh => &self.refresh,
            Action::Analytics => &self.analytics,
            Action::Lines => &self.lines,
            Action::ChartPrev => &self.prev,
            Action::ChartNext => &self.next,
        }
    }
}

impl Default for Words {
    fn default() -> Self {
        Self {
            glance: "한눈에".into(),
            detail: "자세히".into(),
            simple: "간단히".into(),
            settings: "설정".into(),
            close: "닫기".into(),
            done: "편집 닫기".into(),
            refresh: "새로고침".into(),
            analytics: "분석".into(),
            lines: "테두리 선".into(),
            prev: "이전 AI".into(),
            next: "다음 AI".into(),
            retrying: "다시 시도 중".into(),
            five: "5시간".into(),
            weekly: "주간".into(),
            day: "일".into(),
            hour: "시간".into(),
            minute: "분".into(),
            all: "모든 AI".into(),
            all_wide: "모든 AI 24시간".into(),
            ago: "24시간 전".into(),
            now: "지금".into(),
            week_pace: "주간 페이스".into(),
            spare: "%@ 여유".into(),
            ahead: "%@ 빠름".into(),
            even: "딱 맞음".into(),
            days: "하루 사용량".into(),
            today: "오늘".into(),
            heat: "시간대".into(),
            resets: "초기화 차례".into(),
            token_days: "토큰 7일".into(),
            models: "모델별 토큰 7일".into(),
            no_data: "아직 없음".into(),
            logs_off: "기록 꺼짐".into(),
        }
    }
}

impl Words {
    /// 시안의 남은 시간 문구.
    pub fn time_left(&self, hours: Option<f64>) -> String {
        let Some(h) = hours.filter(|h| h.is_finite()) else {
            return "-".into();
        };
        let minutes = (h.max(0.0) * 60.0).round() as u64;
        let (d, h, m) = (minutes / 1440, minutes / 60 % 24, minutes % 60);
        if d > 0 {
            format!("{d}{} {h}{}", self.day, self.hour)
        } else if h > 0 {
            format!("{h}{} {m}{}", self.hour, self.minute)
        } else {
            format!("{m}{}", self.minute)
        }
    }

    fn short_time(&self, hours: Option<f64>) -> String {
        let Some(h) = hours.filter(|h| h.is_finite()) else {
            return "-".into();
        };
        let m = (h.max(0.0) * 60.0).round() as u64;
        if m >= 1440 {
            format!("{}{}", m / 1440, self.day)
        } else {
            format!("{}:{:02}", m / 60, m % 60)
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct SlimeData {
    pub ais: Vec<AiData>,
    /// 자세히·간단히 보기에 고른 것만 고른 차례로. 없으면 `ais`.
    pub detail: Option<Vec<AiData>>,
    pub simple: Option<Vec<AiData>>,
    /// AI마다 하나씩.
    pub trends: Vec<ChartData>,
    /// AI를 정하지 않은 항목이 보일 AI.
    pub main: String,
    /// 화살표로 잠깐 넘겨 보는 AI(항목 열쇠 → AI).
    pub views: HashMap<String, String>,
    /// AI마다 하나씩(AI, 글).
    pub reset: Vec<(String, TextTile)>,
    pub pace: Vec<(String, TextTile)>,
    pub tokens: TextTile,
    /// AI마다 하루에 쓴 주간 한도.
    pub days: Vec<(String, DayBars)>,
    pub heat: Vec<(String, HeatRows)>,
    /// 로컬 기록 읽기를 켜지 않았으면 None.
    pub token_days: Option<DayBars>,
    pub models: Option<Vec<ModelShare>>,
    pub toast: Option<ToastText>,
    pub words: Words,
}

impl SlimeData {
    pub fn detail_ais(&self) -> &[AiData] { self.detail.as_deref().unwrap_or(&self.ais) }
    pub fn simple_ais(&self) -> &[AiData] { self.simple.as_deref().unwrap_or(&self.ais) }
    /// `Widget::turns` 항목이 지금 보이는 AI: 넘겨 본 AI, 정해 둔 AI, 자동 순서.
    pub fn seen(&self, item: &Item) -> Option<&AiData> {
        let ItemKind::Widget { ai, .. } = &item.kind else { return None };
        let find = |id: &str| self.ais.iter().find(|a| a.id == id);
        self.views.get(&item.key()).and_then(|v| find(v)).or_else(|| find(ai)).or_else(|| find(&self.main)).or(self.ais.first())
    }

    /// 화살표로 `step`만큼 넘겼을 때 보일 AI.
    pub fn turn(&self, item: &Item, step: isize) -> Option<String> {
        let id = &self.seen(item)?.id;
        let i = self.ais.iter().position(|a| a.id == *id)? as isize;
        Some(self.ais[(i + step).rem_euclid(self.ais.len() as isize) as usize].id.clone())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    Glance,
    Detail,
    Simple,
    Settings,
    Refresh,
    Analytics,
    Lines,
    ChartPrev,
    ChartNext,
    Close,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HoverHit {
    pub key: String,
    pub action: Option<Action>,
    /// 자세히 보기에서 가리킨 AI의 차례.
    pub row: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Solid,
    Glass,
    Light,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditPaint {
    pub selected: Option<String>,
    pub dragging: Option<String>,
}

pub struct Paint<'a> {
    pub cfg: &'a SlimeConfig,
    pub words: &'a Words,
    pub fill: BarFillMode,
    pub look: Look,
    pub view: View,
    pub hover: Option<HoverHit>,
    pub wide_tools: bool,
    /// 머리줄 단추 크기를 정하는 폭(세 화면 가운데 가장 좁은 머리줄)과, 단추를 오른쪽 끝에 맞출지.
    pub head: (f64, bool),
    /// 추이 그래프에 AI를 넘기는 화살표를 둘지(AI가 둘 이상).
    pub chart_nav: bool,
    pub edit: Option<EditPaint>,
}

#[derive(Clone, Debug)]
pub struct PlannedRing {
    /// 0은 5시간, 1은 주간, 2는 첫 추가 한도.
    pub index: usize,
    pub used: f64,
    pub main: bool,
    pub color: Rgba,
}

#[derive(Clone, Debug)]
pub struct RingPlan {
    pub main: Option<usize>,
    pub list: Vec<PlannedRing>,
}

fn limit(ai: &AiData, index: usize) -> Option<&Limit> {
    match index {
        0 => ai.five.as_ref(),
        1 => ai.weekly.as_ref(),
        n => ai.extra.get(n - 2),
    }
}

fn hex(s: &str) -> Rgba {
    let s = s.strip_prefix('#').unwrap_or(s);
    if s.len() != 6 || !s.is_ascii() {
        return [1.0; 4];
    }
    let mut c = [1.0; 4];
    for i in 0..3 {
        c[i] = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).unwrap_or(255) as f64 / 255.0;
    }
    c
}

/// 상자에서 고른 AI 색. 추가 계정은 따로 고르지 않았으면 그 서비스의 색을 쓴다.
pub fn ai_color(ai: &AiData, cfg: &SlimeConfig) -> Rgba {
    cfg.ai_colors
        .get(&ai.id)
        .or_else(|| cfg.ai_colors.get(um_core::accounts::service_of(&ai.id)?))
        .map_or(ai.color, |c| hex(c))
}

/// 자세히 보기에서 한도 하나의 색.
fn detail_color(ai: &AiData, l: &Limit, cfg: &SlimeConfig) -> Rgba {
    match cfg.detail_color {
        DetailColor::Ring => base_color(ai, cfg),
        DetailColor::Ai => ai_color(ai, cfg),
        DetailColor::Shade => {
            let t = (l.slot as f64 * 0.28).min(0.7);
            let c = ai_color(ai, cfg);
            [c[0] + (1.0 - c[0]) * t, c[1] + (1.0 - c[1]) * t, c[2] + (1.0 - c[2]) * t, c[3]]
        }
        DetailColor::Item if !cfg.item_colors.is_empty() => hex(&cfg.item_colors[l.slot % cfg.item_colors.len()]),
        DetailColor::Item => ai_color(ai, cfg),
        DetailColor::Sub => l.color,
    }
}

/// 그릴 때 쓰는 색 설정. 메인 색을 껐으면 흰색 하나로 맞춘 것과 같다.
fn shown(cfg: &SlimeConfig) -> Cow<'_, SlimeConfig> {
    if cfg.main_color {
        return Cow::Borrowed(cfg);
    }
    Cow::Owned(SlimeConfig {
        main_color: true,
        ring_color: RingColor::One,
        color: "#ffffff".into(),
        sub_mode: SubMode::Dark,
        detail_color: DetailColor::Ring,
        ..cfg.clone()
    })
}

/// 색을 하나로 맞춘 상자에서 마우스를 댄 AI를 제 색으로 켤 설정. 이미 AI마다 색이 다르면 None.
fn lit(ai: &AiData, cfg: &SlimeConfig) -> Option<SlimeConfig> {
    let cfg = &*shown(cfg);
    let gray = |c: Rgba| c[0].max(c[1]).max(c[2]) - c[0].min(c[1]).min(c[2]) < 0.06;
    let own = gray(ai_color(ai, cfg));
    let items = cfg.detail_color == DetailColor::Item && cfg.item_colors.iter().all(|c| gray(hex(c)));
    if !cfg.hover_color || !(cfg.ring_color == RingColor::One || own || items) {
        return None;
    }
    let mut c = cfg.clone();
    c.ring_color = RingColor::Ai;
    if own {
        c.ai_colors.clear();
    }
    if items {
        c.detail_color = DetailColor::Ai;
    }
    Some(c)
}

fn base_color(ai: &AiData, cfg: &SlimeConfig) -> Rgba {
    if cfg.ring_color == RingColor::Ai {
        ai_color(ai, cfg)
    } else {
        hex(&cfg.color)
    }
}

fn tone(ai: &AiData, used: f64, cfg: &SlimeConfig, color: Option<Rgba>) -> Rgba {
    if cfg.warn && used >= 90.0 {
        hex(&cfg.w90)
    } else if cfg.warn && used >= 75.0 {
        hex(&cfg.w75)
    } else {
        color.unwrap_or_else(|| base_color(ai, cfg))
    }
}

fn sub_color(ai: &AiData, n: usize, cfg: &SlimeConfig) -> Rgba {
    let c = base_color(ai, cfg);
    if cfg.sub_mode == SubMode::Custom {
        return hex(if n == 1 { &cfg.sub1 } else { &cfg.sub2 });
    }
    if cfg.sub_mode == SubMode::Same {
        return c;
    }
    let light = cfg.sub_mode == SubMode::Light && c[0] * 0.3 + c[1] * 0.59 + c[2] * 0.11 <= 0.85;
    let t = (cfg.sub_amt / 100.0 * if n == 1 { 1.0 } else { 1.45 }).clamp(0.0, 0.82);
    let target = if light { 1.0 } else { 0.0 };
    let mut out = c;
    for v in &mut out[..3] {
        *v = ((*v + (target - *v) * t) * 255.0).round() / 255.0;
    }
    out
}

/// 시안 ringPlan. 없는 한도는 빼고, 바깥에서 안쪽 순서로 돌려준다.
pub fn ring_plan(ai: &AiData, cfg: &SlimeConfig) -> RingPlan {
    let indices: Vec<_> = (0..3)
        .filter(|&i| {
            limit(ai, i).is_some()
                && match cfg.rings {
                    Rings::Both => i < 2,
                    Rings::FiveHour => i == 0,
                    Rings::Weekly => i == 1,
                    Rings::All => true,
                }
        })
        .collect();
    let main = if cfg.main == MainRing::Weekly && indices.contains(&1) {
        Some(1)
    } else {
        indices.first().copied()
    };
    let mut list = Vec::new();
    if let Some(main) = main {
        let order = std::iter::once(main).chain(indices.into_iter().filter(|&i| i != main));
        let mut n = 0;
        for index in order {
            let used = limit(ai, index).unwrap().used;
            let is_main = index == main;
            let color = if is_main {
                tone(ai, used, cfg, None)
            } else {
                n += 1;
                let c = sub_color(ai, n, cfg);
                if cfg.warn_sub {
                    tone(ai, used, cfg, Some(c))
                } else {
                    c
                }
            };
            list.push(PlannedRing {
                index,
                used,
                main: is_main,
                color,
            });
        }
        if cfg.main_pos == MainPos::In && cfg.ov != Overlap::Over {
            list.rotate_left(1);
        }
    }
    RingPlan { main, list }
}

#[derive(Clone, Copy)]
struct Palette {
    fg: Rgba,
    secondary: Rgba,
    muted: Rgba,
    card: Rgba,
    hover: Rgba,
    track: Rgba,
}

impl Palette {
    fn new(look: Look) -> Self {
        match look {
            Look::Solid => Self {
                fg: hex("ffffff"),
                secondary: hex("c9ccd2"),
                muted: hex("a6aab2"),
                card: hex("17181b"),
                hover: hex("26272b"),
                track: hex("313338"),
            },
            // 맑은 유리 위 글자는 흰색에 가깝게 두고, 칸은 어둡게 눌러 구분한다.
            Look::Glass => Self {
                fg: hex("ffffff"),
                secondary: hex("ffffff"),
                muted: hex("f1f3f6"),
                card: [0.0, 0.0, 0.0, 0.16],
                hover: [1.0, 1.0, 1.0, 0.16],
                track: [1.0, 1.0, 1.0, 0.24],
            },
            Look::Light => Self {
                fg: hex("101318"),
                secondary: hex("2a2d34"),
                muted: hex("3e434b"),
                card: [1.0, 1.0, 1.0, 0.3],
                hover: [16.0 / 255.0, 19.0 / 255.0, 24.0 / 255.0, 0.1],
                track: [16.0 / 255.0, 19.0 / 255.0, 24.0 / 255.0, 0.18],
            },
        }
    }
}

fn filtered(mut c: Rgba, look: Look) -> Rgba {
    if look == Look::Light {
        // CSS brightness(.72) 다음 saturate(1.35).
        let l = c[0] * 0.213 + c[1] * 0.715 + c[2] * 0.072;
        for v in &mut c[..3] {
            *v = ((l + (*v - l) * 1.35) * 0.72).clamp(0.0, 1.0);
        }
    }
    if look == Look::Glass {
        // 뒤가 비치는 유리에서 짙은 선이 묻히지 않게 흰색을 섞는다.
        for v in &mut c[..3] {
            *v += (1.0 - *v) * 0.15;
        }
    }
    c
}

fn ink(c: Rgba) -> tiny_skia::Paint<'static> {
    let mut p = tiny_skia::Paint {
        anti_alias: true,
        ..Default::default()
    };
    p.set_color(
        tiny_skia::Color::from_rgba(
            c[0].clamp(0.0, 1.0) as f32,
            c[1].clamp(0.0, 1.0) as f32,
            c[2].clamp(0.0, 1.0) as f32,
            c[3].clamp(0.0, 1.0) as f32,
        )
        .unwrap_or(tiny_skia::Color::TRANSPARENT),
    );
    p
}

fn path(elements: impl IntoIterator<Item = PathEl>) -> Option<tiny_skia::Path> {
    let mut b = PathBuilder::new();
    for e in elements {
        match e {
            PathEl::MoveTo(p) => b.move_to(p.x as f32, p.y as f32),
            PathEl::LineTo(p) => b.line_to(p.x as f32, p.y as f32),
            PathEl::QuadTo(a, p) => b.quad_to(a.x as f32, a.y as f32, p.x as f32, p.y as f32),
            PathEl::CurveTo(a, bp, p) => b.cubic_to(
                a.x as f32,
                a.y as f32,
                bp.x as f32,
                bp.y as f32,
                p.x as f32,
                p.y as f32,
            ),
            PathEl::ClosePath => b.close(),
        }
    }
    b.finish()
}

struct Canvas {
    pm: Pixmap,
    scale: f32,
}

impl Canvas {
    fn rect(&mut self, r: [f64; 4], radius: f64, c: Rgba) {
        if r[2] <= 0.0 || r[3] <= 0.0 {
            return;
        }
        let rect = kurbo::RoundedRect::new(
            r[0],
            r[1],
            r[0] + r[2],
            r[1] + r[3],
            radius.min(r[2] / 2.0).min(r[3] / 2.0),
        );
        if let Some(path) = path(rect.path_elements(0.05)) {
            self.pm.fill_path(
                &path,
                &ink(c),
                FillRule::Winding,
                Transform::from_scale(self.scale, self.scale),
                None,
            );
        }
    }

    fn stroke(&mut self, path: &tiny_skia::Path, width: f64, round: bool, c: Rgba) {
        self.pm.stroke_path(
            path,
            &ink(c),
            &Stroke {
                width: width as f32,
                line_cap: if round { LineCap::Round } else { LineCap::Butt },
                line_join: LineJoin::Round,
                ..Default::default()
            },
            Transform::from_scale(self.scale, self.scale),
            None,
        );
    }

    fn line(&mut self, a: (f64, f64), b: (f64, f64), width: f64, c: Rgba) {
        if let Some(p) = path([
            PathEl::MoveTo(Point::new(a.0, a.1)),
            PathEl::LineTo(Point::new(b.0, b.1)),
        ]) {
            self.stroke(&p, width, false, c);
        }
    }

    fn text(&mut self, s: &str, x: f64, cy: f64, size: f64, weight: u16, c: Rgba) {
        let (image, bounds) = text_image(s, size, weight, c, self.scale);
        if let Some([_, top, _, bottom]) = bounds {
            self.pm.draw_pixmap(
                (x * self.scale as f64).round() as i32,
                (cy * self.scale as f64 - (top + bottom) as f64 / 2.0).round() as i32,
                image.as_ref(),
                &tiny_skia::PixmapPaint::default(),
                Transform::identity(),
                None,
            );
        }
    }

    /// 여러 글을 한 줄에 놓을 때. 글자 모양이 아니라 숫자의 가운데를 `cy`에 두어 y, / 같은 글자가 있어도 밑줄이 맞는다.
    fn row(&mut self, s: &str, x: f64, cy: f64, size: f64, weight: u16, c: Rgba) {
        let Some([_, top, _, bottom]) = text_image("0", size, weight, c, self.scale).1 else { return };
        let (image, _) = text_image(s, size, weight, c, self.scale);
        let (x, y) = ((x * self.scale as f64).round() as i32, (cy * self.scale as f64 - (top + bottom) as f64 / 2.0).round() as i32);
        self.pm.draw_pixmap(x, y, image.as_ref(), &tiny_skia::PixmapPaint::default(), Transform::identity(), None);
    }

    fn centered(&mut self, s: &str, cx: f64, cy: f64, size: f64, c: Rgba) {
        let (image, bounds) = text_image(s, size, 600, c, self.scale);
        if let Some([left, top, right, bottom]) = bounds {
            self.pm.draw_pixmap(
                (cx * self.scale as f64 - (left + right) as f64 / 2.0).round() as i32,
                (cy * self.scale as f64 - (top + bottom) as f64 / 2.0).round() as i32,
                image.as_ref(),
                &tiny_skia::PixmapPaint::default(),
                Transform::identity(),
                None,
            );
        }
    }
}

fn width(s: &str, size: f64, weight: u16) -> f64 {
    text::measure(
        &[Span {
            text: s,
            color: [1.0; 4],
        }],
        size as f32,
        weight,
        None,
    )
    .width as f64
}
/// `max`에 다 들어가는 글자 크기. 4분의 1까지만 줄이고, 그래도 넘치면 줄임표에 맡긴다.
fn fit(s: &str, max: f64, size: f64, weight: u16) -> f64 {
    let w = width(s, size, weight);
    if w <= max { size } else { size * (max / w * 0.99).max(0.75) }
}

/// 칸보다 긴 이름을 글자 단위로 줄인다.
pub fn ellipsize(s: &str, max: f64, size: f64, weight: u16) -> String {
    if width(s, size, weight) <= max {
        return s.into();
    }
    let mut out = s.to_string();
    while !out.is_empty() {
        out.pop();
        let candidate = format!("{out}…");
        if width(&candidate, size, weight) <= max {
            return candidate;
        }
    }
    if width("…", size, weight) <= max {
        "…".into()
    } else {
        String::new()
    }
}

fn text_image(s: &str, size: f64, weight: u16, c: Rgba, scale: f32) -> (Pixmap, Option<[u32; 4]>) {
    let margin = (size * scale as f64).ceil() as u32;
    let w = (width(s, size, weight) * scale as f64).ceil() as u32 + margin * 2 + 2;
    let h = (text::line_height(size as f32) * scale).ceil() as u32 + margin * 2 + 2;
    let mut pm = Pixmap::new(w.max(1), h.max(1)).unwrap();
    text::draw(
        &mut pm,
        margin as f32 / scale,
        margin as f32 / scale,
        &[Span { text: s, color: c }],
        size as f32,
        weight,
        scale,
        None,
    );
    let mut bounds: Option<[u32; 4]> = None;
    for (i, _) in pm
        .pixels()
        .iter()
        .enumerate()
        .filter(|(_, p)| p.alpha() > 0)
    {
        let (x, y) = (i as u32 % w, i as u32 / w);
        let b = bounds.get_or_insert([x, y, x + 1, y + 1]);
        b[0] = b[0].min(x);
        b[1] = b[1].min(y);
        b[2] = b[2].max(x + 1);
        b[3] = b[3].max(y + 1);
    }
    // 왼쪽 패딩은 배치 좌표에서 빼야 한다.
    if let Some(b) = bounds {
        let mut cropped = Pixmap::new((b[2] - margin).max(1), h).unwrap();
        cropped.draw_pixmap(
            -(margin as i32),
            0,
            pm.as_ref(),
            &tiny_skia::PixmapPaint::default(),
            Transform::identity(),
            None,
        );
        (
            cropped,
            Some([b[0].saturating_sub(margin), b[1], b[2] - margin, b[3]]),
        )
    } else {
        (pm, None)
    }
}

fn value(used: f64, fill: BarFillMode) -> f64 {
    fill.fill_ratio(1.0 - used.clamp(0.0, 100.0) / 100.0) * 100.0
}

// 칸 너비, 높이, 기본 고리, 이름 없는 고리, 넓은 칸, 긴 칸.
fn sizes(cfg: &SlimeConfig) -> [f64; 6] {
    match cfg.ring_size {
        RingSize::M => [76., 80., 54., 64., 60., 70.],
        RingSize::S => [64., 68., 44., 52., 48., 58.],
        RingSize::Xs => [56., 56., 36., 44., 40., 48.],
    }
}

struct RingGeometry {
    radii: Vec<(f64, f64)>,
    free: f64,
}

fn geometry(plan: &RingPlan, cfg: &SlimeConfig, size: f64, need: f64) -> RingGeometry {
    let (m, k, mut q) = (size / 2.0, size / 54.0, 1.0);
    loop {
        let mut r = m - 0.5;
        let radii: Vec<_> = plan
            .list
            .iter()
            .map(|x| {
                let w = (if x.main {
                    cfg.th
                } else {
                    cfg.th * cfg.th_sub / 100.0
                }) * k
                    * q;
                if cfg.ov == Overlap::Over {
                    (m - 0.5 - cfg.th * k * q / 2.0, w)
                } else {
                    let out = (r - w / 2.0, w);
                    r -= w + if cfg.ov == Overlap::Touch {
                        0.0
                    } else {
                        2.0 * k * if need > 0.0 { q } else { 1.0 }
                    };
                    out
                }
            })
            .collect();
        let free = if cfg.ov == Overlap::Over {
            m - 0.5 - cfg.th * k * q
        } else {
            radii.last().map_or(m - 0.5, |(r, w)| r - w / 2.0)
        };
        if free >= (12.0 * k).max(need) || q < 0.3 {
            return RingGeometry { radii, free };
        }
        q -= 0.05;
    }
}

#[allow(clippy::too_many_arguments)]
fn arc(
    c: &mut Canvas,
    cx: f64,
    cy: f64,
    r: f64,
    start: f64,
    sweep: f64,
    w: f64,
    round: bool,
    color: Rgba,
) {
    if r <= 0.0 || sweep.abs() < 1e-8 {
        return;
    }
    if let Some(path) =
        path(Arc::new(Point::new(cx, cy), Vec2::new(r, r), start, sweep, 0.0).path_elements(0.03))
    {
        c.stroke(&path, w, round, color);
    }
}

#[allow(clippy::too_many_arguments)]
fn ring(
    c: &mut Canvas,
    ai: &AiData,
    p: &Paint<'_>,
    words: &Words,
    x: f64,
    y: f64,
    sz: f64,
    need: f64,
) {
    let cfg = p.cfg;
    let plan = ring_plan(ai, cfg);
    let Some(main) = plan.main.and_then(|i| limit(ai, i)) else {
        return;
    };
    let pal = Palette::new(p.look);
    let t = match cfg.center {
        Center::None => String::new(),
        _ if ai.failed => "-".into(),
        Center::Num => format!("{:.0}", value(main.used, p.fill)),
        Center::Time => words.short_time(main.hours_left),
    };
    let mut g = geometry(&plan, cfg, sz, need);
    let factor = if cfg.center == Center::Time {
        0.22
    } else {
        0.28
    };
    let free_factor = if cfg.center == Center::Time {
        0.72
    } else {
        1.05
    };
    let mut fs = (sz * factor).min(g.free * free_factor);
    if need > 0.0 {
        fs = fs.max(12.0);
    }
    if !t.is_empty() {
        let (_, bounds) = text_image(&t, fs, 600, pal.fg, c.scale);
        if let Some(b) = bounds {
            let need =
                ((b[2] - b[0]) as f64).hypot((b[3] - b[1]) as f64) / c.scale as f64 / 2.0 + 1.0;
            // 긴 시간도 글자를 줄이지 않고 안쪽 공간부터 확보한다.
            if need > g.free {
                g = geometry(&plan, cfg, sz, need);
            }
        }
    }
    let (cx, cy, k) = (x + sz / 2.0, y + sz / 2.0, sz / 54.0);
    let sw = if cfg.shape == RingShape::Gauge {
        0.75
    } else {
        1.0
    };
    let rot = if cfg.shape == RingShape::Gauge {
        PI * 0.75
    } else {
        -FRAC_PI_2
    };
    // SVG의 좌우 반전은 회전 뒤의 전체 도형에 적용된다.
    let (start, dir) = if cfg.dir == Dir::Ccw {
        (PI - rot, -1.0)
    } else {
        (rot, 1.0)
    };
    let color = |color: Rgba| filtered(if color == [1.0; 4] { pal.fg } else { color }, p.look);
    for (i, (entry, &(r, w))) in plan.list.iter().zip(&g.radii).enumerate() {
        if ai.failed {
            if cfg.ov == Overlap::Over && i > 0 {
                continue;
            }
            for j in 0..13 {
                let from = j as f64 * 0.08;
                if from >= 1.0 {
                    break;
                }
                arc(
                    c,
                    cx,
                    cy,
                    r,
                    start + dir * TAU * from,
                    dir * TAU * 0.03,
                    w,
                    false,
                    filtered(hex("4b4e55"), p.look),
                );
            }
            continue;
        }
        let round = cfg.cap == Cap::Round && cfg.shape != RingShape::Seg;
        let mut draw = |v: f64, col: Rgba| {
            if cfg.shape == RingShape::Seg {
                let n = (v / 100.0 * 12.0).round() as usize;
                for j in 0..n.min(12) {
                    arc(
                        c,
                        cx,
                        cy,
                        r,
                        start + dir * TAU * j as f64 / 12.0,
                        dir * TAU * (1.0 / 12.0 - 0.022),
                        w,
                        false,
                        col,
                    );
                }
            } else {
                arc(
                    c,
                    cx,
                    cy,
                    r,
                    start,
                    dir * TAU * sw * v / 100.0,
                    w,
                    round,
                    col,
                );
            }
        };
        if cfg.rtrack && !(cfg.ov == Overlap::Over && i > 0) {
            draw(100.0, filtered(pal.track, p.look));
        }
        let v = value(entry.used, p.fill);
        if v > 0.0 {
            draw(v, color(entry.color));
        }
    }
    if cfg.pace
        && !ai.failed
        && let Some(hours) = main.hours_left.filter(|h| h.is_finite())
        && let Some(index) = plan.list.iter().position(|e| e.main)
    {
        let (r, w) = g.radii[index];
        let elapsed = if main.window > 0.0 {
            (hours / main.window).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let v = if p.fill == BarFillMode::Remaining {
            elapsed
        } else {
            1.0 - elapsed
        };
        let a = start + dir * v * sw * TAU;
        let at = |rr: f64| (cx + a.cos() * rr, cy + a.sin() * rr);
        c.line(
            at(r - w / 2.0 - 1.2 * k),
            at(r + w / 2.0 + 0.5),
            4.0 * k,
            filtered(hex("000000"), p.look),
        );
        c.line(
            at(r - w / 2.0 - 1.2 * k),
            at(r + w / 2.0 + 0.5),
            1.7 * k,
            filtered(hex("ffffff"), p.look),
        );
    }
    c.centered(&t, cx, cy, fs, filtered(pal.fg, p.look));
}

fn ring_tile(c: &mut Canvas, item: &Item, ai: &AiData, data: &SlimeData, p: &Paint<'_>) {
    let cfg = p.cfg;
    let s = sizes(cfg);
    let wide = item.cw > 1 && item.ch == 1;
    let need = if cfg.ring_size == RingSize::M || cfg.center == Center::None {
        0.0
    } else if cfg.center == Center::Time {
        14.2
    } else {
        11.8
    };
    let sz = if wide {
        s[4]
    } else if item.ch > 1 && item.cw > 1 {
        item.w.min(item.h - 24.0) - 8.0
    } else if item.ch > 1 {
        s[5]
    } else if cfg.under == Under::None {
        s[3]
    } else {
        s[2]
    };
    let pal = Palette::new(p.look);
    if wide {
        let x = 10.0;
        ring(c, ai, p, &data.words, x, (item.h - sz) / 2.0, sz, need);
        let tx = x + sz + 12.0;
        c.text(
            &ellipsize(&ai.name, item.w - tx, 13.0, 600),
            tx,
            item.h / 2.0 - 18.0,
            13.0,
            600,
            pal.fg,
        );
        if let Some(five) = &ai.five {
            c.text(
                &ellipsize(
                    &format!(
                        "{} {}",
                        if five.window == 5.0 { &data.words.five } else { &five.label },
                        data.words.time_left(five.hours_left)
                    ),
                    item.w - tx,
                    12.0,
                    500,
                ),
                tx,
                item.h / 2.0,
                12.0,
                500,
                pal.muted,
            );
        }
        if let Some(wk) = &ai.weekly {
            c.text(
                &format!("{} {:.0}%", if wk.window == 168.0 { &data.words.weekly } else { &wk.label }, value(wk.used, p.fill)),
                tx,
                item.h / 2.0 + 18.0,
                12.0,
                500,
                pal.muted,
            );
        }
    } else {
        let label = cfg.under != Under::None;
        let gap = if cfg.ring_size == RingSize::M {
            4.0
        } else {
            2.0
        };
        let y = (item.h - sz - if label { 16.0 + gap } else { 0.0 }) / 2.0;
        ring(c, ai, p, &data.words, (item.w - sz) / 2.0, y, sz, need);
        if label {
            let time = if ai.failed {
                data.words.retrying.clone()
            } else {
                data.words.time_left(
                    ring_plan(ai, cfg)
                        .main
                        .and_then(|i| limit(ai, i))
                        .and_then(|l| l.hours_left),
                )
            };
            let hover = p.edit.is_none() && p.hover.as_ref().is_some_and(|h| h.key == item.key());
            let s = match (cfg.under, hover) {
                (Under::Time, false) | (Under::Name, true) => &time,
                _ => &ai.name,
            };
            let s = ellipsize(s, item.w + 6.0, 12.0, 500);
            let x = (item.w - width(&s, 12.0, 500)) / 2.0;
            c.text(
                &s,
                x,
                y + sz + gap + 8.0,
                12.0,
                500,
                if hover { pal.fg } else { pal.secondary },
            );
        }
    }
}

#[derive(Clone, Copy)]
struct Button {
    action: Action,
    r: [f64; 4],
    label: bool,
}

/// 머리줄 단추. 모양은 폭이 아니라 설정(`head_btn`)만 따른다. 글자가 들어가지 않는 좁은 상자에서만 아이콘으로 바꾼다.
fn header(w: f64, p: &Paint<'_>) -> Vec<Button> {
    use Action::*;
    // 좁은 상자에서는 단추 하나가 세 화면을 차례로 넘긴다.
    let toggle = match p.view {
        View::Glance => Simple,
        View::Detail => Glance,
        View::Simple => Detail,
    };
    let sum = |b: &[(Action, f64)]| b.iter().map(|b| b.1).sum::<f64>();
    let place = |left: &[(Action, f64)], right: &[(Action, f64)], label, gap: f64| {
        let mut out = Vec::new();
        // 오른쪽에 붙은 상자는 왼쪽으로 자라므로 단추를 모두 오른쪽 끝에 맞춘다.
        let mut x = if p.head.1 { (w - sum(right) - gap - sum(left) - 2.0 * (left.len() - 1) as f64).max(0.0) } else { 0.0 };
        for &(action, width) in left {
            out.push(Button { action, r: [x, 0.0, width, 28.0], label });
            x += width + 2.0;
        }
        x = w - sum(right);
        for &(action, width) in right {
            out.push(Button { action, r: [x, 0.0, width, 28.0], label });
            x += width;
        }
        out
    };
    if p.cfg.head_btn == BtnLook::Text {
        let text = |a| width(p.words.action(a), 13.0, 500);
        let all = [Glance, Simple, Detail, Settings, Close];
        let fit = |w: f64| ((w - 12.0 - all.iter().map(|a| text(*a)).sum::<f64>()) / 10.0).min(8.0);
        let pad = if fit(p.head.0) >= 4.0 { fit(w.min(p.head.0)) } else { fit(w) };
        if pad >= 4.0 {
            let b = all.map(|a| (a, text(a) + pad * 2.0));
            return place(&b[..3], &b[3..], true, 8.0);
        }
        let three = [toggle, Settings, Close];
        let pad = ((w - three.iter().map(|a| text(*a)).sum::<f64>()) / 6.0).min(8.0);
        if pad >= 3.0 {
            let b = three.map(|a| (a, text(a) + pad * 2.0));
            return place(&b[..1], &b[1..], true, 0.0);
        }
    }
    let right = [(Settings, 28.0), (Close, 28.0)];
    match w {
        // 세로 한눈에(122)에서도 탭 셋이 다 보이게 단추 폭만 조금 줄인다.
        w if w >= 120.0 => {
            let m = if p.head.0 >= 120.0 { w.min(p.head.0) } else { w };
            let b = ((m - 6.0) / 5.0).min(28.0);
            place(&[(Glance, b), (Simple, b), (Detail, b)], &[(Settings, b), (Close, b)], false, (m - 5.0 * b - 4.0).min(12.0))
        }
        w if w >= 84.0 => place(&[(toggle, 28.0)], &right, false, 0.0),
        _ => place(&[(Settings, 28.0)], &[(Close, 28.0)], false, 0.0),
    }
}

fn buttons(item: &Item, p: &Paint<'_>) -> Vec<Button> {
    if matches!(item.kind, ItemKind::Header) {
        header(item.w, p)
    } else if matches!(
        item.kind,
        ItemKind::Widget {
            t: Widget::Tools,
            ..
        }
    ) {
        let actions = if p.wide_tools {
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
        if p.cfg.tool_btn == BtnLook::Text {
            let h = item.h / 4.0;
            return actions
                .into_iter()
                .enumerate()
                .map(|(i, action)| Button { action, r: [0.0, i as f64 * h, item.w, h], label: true })
                .collect();
        }
        let gap = if p.cfg.ring_size == RingSize::Xs {
            0.0
        } else {
            4.0
        };
        let y = (item.h - 56.0 - gap) / 2.0;
        actions
            .into_iter()
            .enumerate()
            .map(|(i, action)| Button {
                action,
                r: [
                    (item.w - gap) / 4.0 - 14.0 + (i % 2) as f64 * (item.w + gap) / 2.0,
                    y + (i / 2) as f64 * (28.0 + gap),
                    28.0,
                    28.0,
                ],
                label: false,
            })
            .collect()
    } else if turns(item) && p.chart_nav && p.edit.is_none() {
        // 화살표는 바뀌는 AI 이름과 같은 줄에 둔다. 넓은 칸은 줄 오른쪽 끝, 좁은 칸은 이름 양옆.
        let cy = name_line(item, p);
        let half = 12f64.min(item.h - cy);
        let b = |action, x, w| Button { action, r: [x, cy - half, w, half * 2.0], label: false };
        if item.cw > 1 {
            vec![b(Action::ChartPrev, item.w - 52.0, 24.0), b(Action::ChartNext, item.w - 28.0, 24.0)]
        } else {
            let w = item.w / 3.0;
            vec![b(Action::ChartPrev, 0.0, w), b(Action::ChartNext, item.w - w, w)]
        }
    } else {
        Vec::new()
    }
}

/// 좁은 칸에서 이름 양옆 화살표의 가운데와 칸 끝 사이(pt).
fn nav_inset(p: &Paint<'_>) -> f64 {
    if p.cfg.ring_size == RingSize::Xs { 4.0 } else { 7.0 }
}

/// 글 항목의 [글자 크기, 줄 높이].
fn text_size(item: &Item, p: &Paint<'_>) -> (f64, f64) {
    match (p.cfg.ring_size == RingSize::Xs, item.cw <= 1) {
        (true, true) => (14.0, 18.0),
        (true, false) => (16.0, 20.0),
        (false, true) => (16.0, 22.0),
        (false, false) => (18.0, 24.0),
    }
}

/// 보고 있는 AI의 이름이 적힌 줄의 가운데 높이. 글 항목은 맨 아래 줄, 나머지는 제목 줄.
fn name_line(item: &Item, p: &Paint<'_>) -> f64 {
    if matches!(item.kind, ItemKind::Widget { t: Widget::Reset | Widget::Pace, .. }) {
        item.h / 2.0 + text_size(item, p).1 / 2.0 + 8.0
    } else {
        inset(item, p).1 + 8.0
    }
}

/// 화살표로 AI를 넘겨 보는 항목.
fn turns(item: &Item) -> bool {
    matches!(item.kind, ItemKind::Widget { t, .. } if t.turns())
}

/// 글자 없이 아이콘만 있는 단추의 자리(항목 안 pt: x, y, 폭, 높이).
pub fn icon_button(item: &Item, p: &Paint<'_>, action: Action) -> Option<[f64; 4]> {
    buttons(item, p).into_iter().find(|b| b.action == action && !b.label).map(|b| b.r)
}

/// 항목 안 좌표(pt)에서 누를 수 있는 것.
/// 이 동작을 하는 단추의 가운데(항목 안 좌표). 그 단추가 없으면 첫 단추.
pub fn button_at(item: &Item, p: &Paint<'_>, action: Action) -> Option<(f64, f64)> {
    let b = buttons(item, p);
    let r = b.iter().find(|b| b.action == action).or(b.first())?.r;
    Some((r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))
}

pub fn hit(item: &Item, p: &Paint<'_>, x: f64, y: f64) -> Option<HoverHit> {
    if !x.is_finite() || !y.is_finite() || x < 0.0 || y < 0.0 || x >= item.w || y >= item.h {
        return None;
    }
    for b in buttons(item, p) {
        if x >= b.r[0] && y >= b.r[1] && x < b.r[0] + b.r[2] && y < b.r[1] + b.r[3] {
            return Some(HoverHit {
                key: item.key(),
                action: Some(b.action),
                row: None,
            });
        }
    }
    if matches!(
        item.kind,
        ItemKind::Simple
            | ItemKind::Widget {
                t: Widget::Ring | Widget::Simple,
                ..
            }
    ) {
        Some(HoverHit {
            key: item.key(),
            action: Some(Action::Detail),
            row: None,
        })
    } else if turns(item) && p.chart_nav {
        Some(HoverHit {
            key: item.key(),
            action: None,
            row: None,
        })
    } else {
        None
    }
}

fn icon(c: &mut Canvas, action: Action, x: f64, y: f64, color: Rgba) {
    let svg = match action {
        Action::Settings => {
            "M10.37 5.19L10.55 2.31L13.45 2.31L13.63 5.19L15.66 6.03L17.83 4.12L19.88 6.17L17.97 8.34L18.81 10.37L21.69 10.55L21.69 13.45L18.81 13.63L17.97 15.66L19.88 17.83L17.83 19.88L15.66 17.97L13.63 18.81L13.45 21.69L10.55 21.69L10.37 18.81L8.34 17.97L6.17 19.88L4.12 17.83L6.03 15.66L5.19 13.63L2.31 13.45L2.31 10.55L5.19 10.37L6.03 8.34L4.12 6.17L6.17 4.12L8.34 6.03z"
        }
        Action::Refresh => "M20 11a8 8 0 1 0-2 6M20 5v6h-6",
        Action::Analytics => "M5 20v-8M12 20V5M19 20v-5",
        Action::Glance => "M20 12a8 8 0 1 1-16 0a8 8 0 1 1 16 0M15.5 12a3.5 3.5 0 1 1-7 0a3.5 3.5 0 1 1 7 0",
        Action::Detail => "M8 6h12M8 12h12M8 18h12M4 6h.01M4 12h.01M4 18h.01",
        Action::Simple => "M6 9h12M6 15h7",
        Action::Lines => "M4 9h16",
        Action::ChartPrev => "M14 7l-5 5 5 5",
        Action::ChartNext => "M10 7l5 5-5 5",
        Action::Close => "M7 7l10 10M17 7L7 17",
    };
    let transform = kurbo::Affine::translate((x, y)) * kurbo::Affine::scale(16.0 / 24.0);
    if let Ok(mut bp) = BezPath::from_svg(svg) {
        bp.apply_affine(transform);
        if let Some(path) = path(bp) {
            c.stroke(
                &path,
                if action == Action::Lines {
                    2.0
                } else {
                    1.6 * 16.0 / 24.0
                },
                true,
                color,
            );
        }
    }
    if action == Action::Settings {
        let circle = kurbo::Circle::new((12.0, 12.0), 3.0);
        if let Some(path) = path(circle.path_elements(0.03).map(|e| transform * e)) {
            c.stroke(&path, 1.6 * 16.0 / 24.0, true, color);
        }
    } else if action == Action::Lines {
        let rect = kurbo::RoundedRect::new(4.0, 5.0, 20.0, 19.0, 2.0);
        if let Some(path) = path(rect.path_elements(0.03).map(|e| transform * e)) {
            c.stroke(&path, 1.6 * 16.0 / 24.0, true, color);
        }
    }
}

fn tools(c: &mut Canvas, item: &Item, p: &Paint<'_>) {
    let pal = Palette::new(p.look);
    for b in buttons(item, p) {
        let hovered = p.edit.is_none()
            && p.hover
                .as_ref()
                .is_some_and(|h| h.key == item.key() && h.action == Some(b.action));
        let active = matches!(item.kind, ItemKind::Header) && match b.action {
            Action::Glance => p.view == View::Glance,
            Action::Detail => p.view == View::Detail,
            Action::Simple => p.view == View::Simple,
            _ => false,
        };
        let color = if hovered || active {
            pal.fg
        } else if p.look == Look::Solid {
            hex(if b.label { "b4b7bd" } else { "d6d8dc" })
        } else {
            pal.secondary
        };
        if hovered || active {
            // 마우스만 올린 단추는 옅게 칠해 선택된 단추와 구분한다.
            let mut back = pal.hover;
            if !active {
                back[3] *= 0.5;
            }
            c.rect(b.r, 8.0, back);
        }
        if b.label {
            let size = if b.r[3] < 28.0 { 12.0 } else { 13.0 };
            let label = ellipsize(p.words.action(b.action), b.r[2], size, 500);
            c.text(&label, b.r[0] + (b.r[2] - width(&label, size, 500)) / 2.0, b.r[1] + b.r[3] / 2.0, size, 500, color);
        } else {
            icon(c, b.action, b.r[0] + (b.r[2] - 16.0) / 2.0, b.r[1] + 6.0, color);
        }
    }
}

/// 항목의 바탕.
fn card(c: &mut Canvas, item: &Item, p: &Paint<'_>) {
    c.rect(
        [0.0, 0.0, item.w, item.h],
        if p.cfg.ring_size == RingSize::Xs { 10.0 } else { 12.0 },
        edit_background(item, p).unwrap_or(Palette::new(p.look).card),
    );
}

/// AI 하나의 추이. `Percent`는 지금 %를 크게, `Trend`는 남은 시간과 눈금까지 보인다.
fn chart(c: &mut Canvas, item: &Item, t: Widget, data: &SlimeData, p: &Paint<'_>) {
    let pal = Palette::new(p.look);
    let small = item.cw <= 1;
    let xs = p.cfg.ring_size == RingSize::Xs;
    card(c, item, p);
    let pad = if small { 8.0 } else { 12.0 };
    let top = if xs { 4.0 } else { 8.0 };
    let Some(ai) = data.seen(item) else { return };
    let trend = data.trends.iter().find(|t| t.ai == ai.id);
    let title = trend.filter(|_| !small).map_or(&ai.name, |t| &t.title_wide);
    let nav = if small || buttons(item, p).is_empty() { 0.0 } else { 48.0 };
    if small && !buttons(item, p).is_empty() {
        between(c, item, &ai.name, p);
    } else {
        c.text(&ellipsize(title, item.w - pad * 2.0 - nav, 12.0, 500), pad, top + 8.0, 12.0, 500, pal.muted);
    }
    let points: &[(f64, f64)] = trend.map_or(&[], |t| &t.points);
    let used = main_used(ai).filter(|_| !ai.failed);
    let color = tone(ai, used.or(points.last().map(|l| l.1)).unwrap_or(0.0), p.cfg, None);
    let color = if color == [1.0; 4] { pal.fg } else { color };
    let now = used.map_or("-".into(), |u| format!("{:.0}%", value(u, p.fill)));
    let bottom = if xs { 6.0 } else { 10.0 };
    if t == Widget::Chart {
        let y = top + if xs { 18.0 } else { 20.0 };
        plot(c, points, [pad, y, item.w - pad * 2.0, item.h - y - bottom], color, p);
    } else if small {
        // 좁으면 숫자가 먼저다. 추이는 아래에 가늘게 남긴다.
        let y = top + 26.0;
        c.text(&now, pad, y, 16.0, 600, pal.fg);
        let y = y + 12.0;
        trace(c, points, [pad, y, item.w - pad * 2.0, item.h - y - bottom], color, p);
    } else if item.ch <= 1 {
        let (size, y) = if xs { (18.0, top + 16.0) } else { (24.0, top + 20.0) };
        let h = item.h - y - bottom;
        c.text(&now, pad, y + h / 2.0, size, 600, pal.fg);
        // 숫자가 바뀌어도 그래프가 움직이지 않게 자리를 고정한다.
        let left = pad + width("100%", size, 600) + 8.0;
        plot(c, points, [left, y, item.w - pad - left, h], color, p);
    } else {
        let y = top + 32.0;
        c.text(&now, pad, y, 24.0, 600, pal.fg);
        let x = pad + width(&now, 24.0, 600) + 8.0;
        if let Some(l) = ai.five.as_ref().or(ai.weekly.as_ref()) {
            let left = data.words.time_left(l.hours_left);
            let fits = |s: &String| width(s, 12.0, 500) <= item.w - pad - x;
            if let Some(s) = [format!("{} · {left}", l.label), left, data.words.short_time(l.hours_left)].into_iter().find(fits) {
                c.text(&s, x, y + 3.0, 12.0, 500, pal.muted);
            }
        }
        if t == Widget::Trend {
            let r = axes(c, item, [pad, y + 18.0], &data.words, p);
            plot(c, points, r, color, p);
        } else {
            let y = y + 20.0;
            plot(c, points, [pad, y, item.w - pad * 2.0, item.h - y - bottom], color, p);
        }
    }
}

fn main_used(ai: &AiData) -> Option<f64> {
    ai.five.as_ref().or(ai.weekly.as_ref()).map(|l| l.used)
}

/// 큰 추이의 눈금 글자. 그래프를 그릴 자리를 돌려준다.
fn axes(c: &mut Canvas, item: &Item, [pad, top]: [f64; 2], words: &Words, p: &Paint<'_>) -> [f64; 4] {
    let pal = Palette::new(p.look);
    let r = [pad + 40.0, top + 6.0, item.w - pad * 2.0 - 40.0, item.h - top - 6.0 - 28.0];
    for (i, s) in ["100%", "50%", "0%"].iter().enumerate() {
        c.text(s, r[0] - 6.0 - width(s, 12.0, 500), r[1] + r[3] * i as f64 / 2.0, 12.0, 500, pal.muted);
    }
    c.line((r[0], r[1]), (r[0] + r[2], r[1]), 1.0, filtered(pal.track, p.look));
    let y = item.h - 14.0;
    c.text(&words.ago, r[0], y, 12.0, 500, pal.muted);
    let now = width(&words.now, 12.0, 500);
    if width(&words.ago, 12.0, 500) + 8.0 + now > r[2] {
        return r;
    }
    c.text(&words.now, r[0] + r[2] - now, y, 12.0, 500, pal.muted);
    r
}

/// 아래와 가운데 눈금, 추이 선.
fn plot(c: &mut Canvas, points: &[(f64, f64)], [x0, y0, w, h]: [f64; 4], color: Rgba, p: &Paint<'_>) {
    let track = filtered(Palette::new(p.look).track, p.look);
    for y in [y0 + h, y0 + h / 2.0] {
        c.line((x0, y), (x0 + w, y), 1.0, track);
    }
    trace(c, points, [x0, y0, w, h], color, p);
}

fn trace(c: &mut Canvas, points: &[(f64, f64)], [x0, y0, w, h]: [f64; 4], color: Rgba, p: &Paint<'_>) {
    let mut b = PathBuilder::new();
    let mut n = 0;
    for &(x, y) in points.iter().filter(|(x, y)| x.is_finite() && y.is_finite()) {
        let x = (x0 + x.clamp(0.0, 1.0) * w) as f32;
        let y = (y0 + (1.0 - value(y, p.fill) / 100.0) * h) as f32;
        if n == 0 { b.move_to(x, y) } else { b.line_to(x, y) }
        n += 1;
    }
    if n > 1 && let Some(path) = b.finish() {
        c.stroke(&path, 2.0, false, filtered(color, p.look));
    }
}

/// AI의 이름표 글.
type Label<'a> = &'a dyn Fn(&AiData) -> String;

/// 모든 AI의 추이를 한 그래프에. 이름표는 칸에 들어가는 만큼 자세히 적는다.
fn all_chart(c: &mut Canvas, item: &Item, data: &SlimeData, [pad, top]: [f64; 2], p: &Paint<'_>) {
    const DOT: f64 = 11.0;
    const GAP: f64 = 10.0;
    const LINE: f64 = 16.0;
    let pal = Palette::new(p.look);
    let marks = marks(&data.ais, p);
    let small = item.cw <= 1;
    let room = item.w - pad * 2.0;
    let num = |a: &AiData| main_used(a).filter(|_| !a.failed).map_or("-".into(), |u| format!("{:.0}%", value(u, p.fill)));
    let full = |a: &AiData| format!("{} {}", a.name, num(a));
    let span = |s: &str| DOT + width(s, 12.0, 500) + GAP;
    let put = |c: &mut Canvas, s: &str, col: Rgba, x: f64, cy: f64| {
        c.rect([x, cy - 3.5, 7.0, 7.0], 3.5, filtered(col, p.look));
        c.text(s, x + DOT, cy, 12.0, 500, pal.secondary);
    };
    let title = if small { &data.words.all } else { &data.words.all_wide };
    let mut y = top + 8.0;
    if item.ch > 1 {
        c.text(&ellipsize(title, room, 12.0, 500), pad, y, 12.0, 500, pal.muted);
        // 그래프가 반 넘게 남도록 이름표 줄 수를 정한다.
        let lines = ((item.h * 0.5 - 24.0) / LINE).max(1.0) as usize;
        let (mut x, mut line) = (pad, 1);
        y += 20.0;
        // 다 들어가는 표기 가운데 가장 자세한 것을 쓴다.
        let rows = |f: Label| {
            let (mut x, mut n) = (pad, 1);
            for (a, _) in &marks {
                let w = span(&f(a));
                if x > pad && x + w - GAP > item.w - pad { (x, n) = (pad, n + 1); }
                x += w;
            }
            n
        };
        let forms: [Label; 3] = [&full, &|a| a.name.clone(), &num];
        let form = forms.into_iter().find(|f| rows(*f) <= lines).unwrap_or(&num);
        for (a, col) in &marks {
            let s = ellipsize(&form(a), item.w - pad * 2.0 - DOT, 12.0, 500);
            if x > pad && x + span(&s) - GAP > item.w - pad {
                if line == lines { break; }
                (x, y, line) = (pad, y + LINE, line + 1);
            }
            put(c, &s, *col, x, y);
            x += span(&s);
        }
        y += 14.0;
    } else {
        let tw = width(title, 12.0, 500) + 14.0;
        let wide = |f: Label| marks.iter().map(|m| span(&f(m.0))).sum::<f64>() - GAP;
        let forms: [(bool, Label); 4] = [(true, &full), (true, &|a| a.name.clone()), (false, &|a| a.name.clone()), (false, &num)];
        let form = forms.iter().find(|(t, f)| !small && wide(*f) + if *t { tw } else { 0.0 } <= room);
        if form.is_none_or(|f| f.0) {
            c.text(&ellipsize(title, room, 12.0, 500), pad, y, 12.0, 500, pal.muted);
        }
        if let Some((t, f)) = form {
            let mut x = pad + if *t { tw } else { 0.0 };
            for (a, col) in &marks {
                let s = f(a);
                put(c, &s, *col, x, y);
                x += span(&s);
            }
        }
        y += 14.0;
    }
    // 이름표를 두고 남은 높이가 넉넉할 때만 눈금을 둔다.
    let r = if item.cw > 1 && item.h - y - 34.0 >= 40.0 { axes(c, item, [pad, y], &data.words, p) } else { [pad, y, item.w - pad * 2.0, item.h - y - top - 2.0] };
    plot(c, &[], r, pal.fg, p);
    for (a, col) in marks.iter().rev() {
        if let Some(t) = data.trends.iter().find(|t| t.ai == a.id) {
            trace(c, &t.points, r, *col, p);
        }
    }
}

/// 여러 AI를 한 그림에 그릴 때 AI마다 쓰는 색.
fn marks<'a>(ais: &'a [AiData], p: &Paint<'_>) -> Vec<(&'a AiData, Rgba)> {
    let pal = Palette::new(p.look);
    let mut seen: Vec<Rgba> = Vec::new();
    ais.iter().map(|a| {
        // 같은 서비스의 여러 계정은 색이 같으므로 차례로 밝혀 가른다.
        let base = ai_color(a, p.cfg);
        let same = seen.iter().filter(|c| **c == base).count();
        seen.push(base);
        let t = (same as f64 * 0.35).min(0.8);
        let col = if base == [1.0; 4] { pal.fg } else { [0, 1, 2, 3].map(|i| if i < 3 { base[i] + (1.0 - base[i]) * t } else { base[3] }) };
        (a, col)
    }).collect()
}

/// 모든 AI의 이름, 막대, %. 줄이 모자라면 앞에서부터 들어가는 만큼 보인다.
fn bars(c: &mut Canvas, item: &Item, data: &SlimeData, p: &Paint<'_>) {
    let pal = Palette::new(p.look);
    let small = item.cw <= 1;
    card(c, item, p);
    let (px, py) = (if small { 8.0 } else { 12.0 }, if p.cfg.ring_size == RingSize::Xs { 3.0 } else { 6.0 });
    let n = data.ais.len().min(((item.h - py * 2.0) / 16.0) as usize).max(1);
    let step = (item.h - py * 2.0) / n as f64;
    let right = item.w - px;
    let num_w = width("100%", 12.0, 600);
    let name_w = data.ais.iter().map(|a| width(&a.name, 12.0, 500)).fold(0.0, f64::max);
    // 좁아서 이름이 잘리면 이름 대신 색 점으로 가른다.
    let room = if small { right - px - num_w - 4.0 } else { (right - px - num_w) * 0.65 };
    let dots = small && name_w > room;
    let name_w = name_w.min(room);
    for (i, (a, col)) in marks(&data.ais, p).into_iter().take(n).enumerate() {
        let y = py + step * (i as f64 + 0.5);
        let used = main_used(a).filter(|_| !a.failed);
        let num = used.map_or("-".into(), |u| format!("{:.0}%", value(u, p.fill)));
        // 좁은 칸은 이름 아래에 막대를 둔다. 그럴 높이도 없으면 막대를 뺀다.
        let (cy, bar) = match (small, step >= 28.0) {
            (false, _) => (y, Some([px + name_w + 8.0, y - 3.0, right - num_w - px - name_w - 16.0])),
            (true, true) => (y - 5.0, Some([px, y + 6.0, right - px])),
            _ => (y, None),
        };
        if dots {
            c.rect([px, cy - 4.0, 8.0, 8.0], 4.0, filtered(col, p.look));
        } else {
            c.text(&ellipsize(&a.name, name_w, 12.0, 500), px, cy, 12.0, 500, pal.secondary);
        }
        c.text(&num, right - width(&num, 12.0, 600), cy, 12.0, 600, pal.fg);
        let Some([x, top, w]) = bar else { continue };
        c.rect([x, top, w, 6.0], 3.0, filtered(pal.track, p.look));
        let v = used.map_or(0.0, |u| value(u, p.fill)) / 100.0;
        if v > 0.0 {
            let warn = used.is_some_and(|u| p.cfg.warn && u >= 75.0);
            let col = if warn { tone(a, used.unwrap(), p.cfg, None) } else { col };
            c.rect([x, top, (w * v).max(6.0), 6.0], 3.0, filtered(col, p.look));
        }
    }
}

/// 간단히 보기: AI마다 이름, %, 가는 막대만. 자리가 모자라면 막대를 빼고, 더 좁으면 한 줄씩 적는다.
/// `cols`는 고른 열 수(0이면 자리에 맞춤).
fn simple(c: &mut Canvas, [x, y, w, h]: [f64; 4], ais: &[(&AiData, Rgba)], cols: u8, p: &Paint<'_>) {
    let pal = Palette::new(p.look);
    let n = ais.len().max(1);
    let rows = simple_rows(n, w, cols);
    let (cols, step) = (if cols > 0 { n.min(cols as usize) } else { n.div_ceil(rows) }, (h + SIMPLE.1) / rows as f64);
    let stacked = w / cols as f64 >= 46.0 && step >= 36.0;
    // 한 줄씩 적을 때는 높이에 들어가는 만큼 세로로 쌓고 남으면 옆 칸으로 넘긴다.
    let lines = if stacked { rows } else { n.min((h / 16.0) as usize).max(1) };
    let cols = if stacked { cols } else { n.div_ceil(lines) };
    let step = if stacked { step } else { h / lines as f64 };
    let cell = w / cols as f64;
    let num_w = width("100%", 12.0, 600);
    let name_w = ais.iter().map(|(a, _)| width(&a.name, 12.0, 500)).fold(0.0, f64::max);
    for (i, &(a, col)) in ais.iter().enumerate() {
        let used = main_used(a).filter(|_| !a.failed);
        let num = used.map_or("-".into(), |u| format!("{:.0}%", value(u, p.fill)));
        let warn = used.is_some_and(|u| p.cfg.warn && u >= 75.0);
        let col = filtered(if warn { tone(a, used.unwrap(), p.cfg, None) } else { col }, p.look);
        if !stacked {
            let (cx, cy) = (x + (i / lines) as f64 * cell, y + step * ((i % lines) as f64 + 0.5));
            let right = cx + cell - if cols > 1 { 6.0 } else { 0.0 };
            if name_w + num_w + 6.0 <= right - cx {
                c.text(&a.name, cx, cy, 12.0, 500, pal.secondary);
            } else {
                c.rect([cx, cy - 3.5, 7.0, 7.0], 3.5, col);
            }
            c.text(&num, right - width(&num, 12.0, 600), cy, 12.0, 600, pal.fg);
            continue;
        }
        let (cx, top) = (x + ((i % cols) as f64 + 0.5) * cell, y + (i / cols) as f64 * step);
        let name = ellipsize(&a.name, cell - 4.0, 12.0, 500);
        c.text(&name, cx - width(&name, 12.0, 500) / 2.0, top + 8.0, 12.0, 500, pal.secondary);
        c.text(&num, cx - width(&num, 14.0, 600) / 2.0, top + 23.0, 14.0, 600, pal.fg);
        if step >= SIMPLE.0 - 2.0 {
            let bar = (cell - 16.0).min(40.0);
            c.rect([cx - bar / 2.0, top + 33.0, bar, 3.0], 1.5, filtered(pal.track, p.look));
            let v = used.map_or(0.0, |u| value(u, p.fill)) / 100.0;
            if v > 0.0 {
                c.rect([cx - bar / 2.0, top + 33.0, (bar * v).max(3.0), 3.0], 1.5, col);
            }
        }
    }
}

/// 그림에 쓰는 AI의 색. 흰색이면 바탕에 맞는 글자색으로 바꾼다.
fn mark(ai: &AiData, used: f64, p: &Paint<'_>) -> Rgba {
    let c = tone(ai, used, p.cfg, None);
    if c == [1.0; 4] { Palette::new(p.look).fg } else { c }
}

/// 제목 줄. 제목 아래에서 내용이 시작하는 높이를 돌려준다.
fn title(c: &mut Canvas, item: &Item, wide: &str, small: &str, p: &Paint<'_>) -> f64 {
    let (pad, top) = inset(item, p);
    let turn = !buttons(item, p).is_empty();
    if item.cw <= 1 && turn {
        between(c, item, small, p);
        return top + 18.0;
    }
    let nav = if turn { 48.0 } else { 0.0 };
    let s = if item.cw <= 1 { small } else { wide };
    c.text(&ellipsize(s, item.w - pad * 2.0 - nav, 12.0, 500), pad, top + 8.0, 12.0, 500, Palette::new(p.look).muted);
    top + 18.0
}

/// 좁은 칸의 제목: 양옆 화살표 사이 가운데에 AI 이름을 적는다.
fn between(c: &mut Canvas, item: &Item, name: &str, p: &Paint<'_>) {
    let s = ellipsize(name, item.w - (nav_inset(p) + 4.0) * 2.0, 12.0, 500);
    c.text(&s, (item.w - width(&s, 12.0, 500)) / 2.0, name_line(item, p), 12.0, 500, Palette::new(p.look).muted);
}

/// 항목 안쪽 여백 [좌우, 위].
fn inset(item: &Item, p: &Paint<'_>) -> (f64, f64) {
    (if item.cw <= 1 { 8.0 } else { 12.0 }, if p.cfg.ring_size == RingSize::Xs { 4.0 } else { 8.0 })
}

fn message(c: &mut Canvas, item: &Item, top: f64, s: &str, p: &Paint<'_>) {
    let (pad, _) = inset(item, p);
    c.text(&ellipsize(s, item.w - pad * 2.0, 12.0, 500), pad, (top + item.h) / 2.0 - 2.0, 12.0, 500, Palette::new(p.look).secondary);
}

struct Row {
    dot: Option<Rgba>,
    name: String,
    note: String,
    /// 막대의 길이(0~100)와 색.
    bar: Option<(f64, Rgba)>,
    num: String,
}

/// 이름, 막대, 덧글, 값의 목록. 자리가 모자라면 덧글, 막대 차례로 빼고 줄은 앞에서부터 보인다.
fn list(c: &mut Canvas, item: &Item, rows: &[Row], top: f64, p: &Paint<'_>) {
    let pal = Palette::new(p.look);
    let (pad, edge) = inset(item, p);
    let high = item.h - top - edge + 2.0;
    let n = rows.len().min((high / 16.0) as usize).max(1);
    let step = (high / n as f64).min(30.0);
    let rows = &rows[..n.min(rows.len())];
    let most = |f: &dyn Fn(&Row) -> f64| rows.iter().map(f).fold(0.0, f64::max);
    let room = item.w - pad * 2.0;
    let dot = if rows.iter().any(|r| r.dot.is_some()) { 12.0 } else { 0.0 };
    let num_w = most(&|r| width(&r.num, 12.0, 600));
    let bar = rows.iter().any(|r| r.bar.is_some());
    let full = most(&|r| width(&r.name, 12.0, 500));
    let note_w = most(&|r| width(&r.note, 12.0, 500));
    let least = if bar { 48.0 } else { 0.0 };
    let note = note_w > 0.0 && dot + full + note_w + num_w + least + 24.0 <= room;
    let free = room - dot - num_w - 8.0 - if note { note_w + 8.0 } else { 0.0 };
    let name_w = full.min(if bar && free >= 80.0 { free - 40.0 } else { free });
    let bar_w = free - name_w - 8.0;
    let right = item.w - pad;
    for (i, r) in rows.iter().enumerate() {
        let y = top + step * (i as f64 + 0.5);
        if let Some(col) = r.dot {
            c.rect([pad, y - 3.5, 7.0, 7.0], 3.5, filtered(col, p.look));
        }
        c.text(&ellipsize(&r.name, name_w, 12.0, 500), pad + dot, y, 12.0, 500, pal.secondary);
        c.text(&r.num, right - width(&r.num, 12.0, 600), y, 12.0, 600, pal.fg);
        if note {
            c.text(&r.note, right - num_w - 8.0 - width(&r.note, 12.0, 500), y, 12.0, 500, pal.muted);
        }
        if let Some((v, col)) = r.bar.filter(|_| bar_w >= 24.0) {
            let x = pad + dot + name_w + 8.0;
            c.rect([x, y - 3.0, bar_w, 6.0], 3.0, filtered(pal.track, p.look));
            if v > 0.0 {
                c.rect([x, y - 3.0, (bar_w * v / 100.0).clamp(6.0, bar_w), 6.0], 3.0, filtered(col, p.look));
            }
        }
    }
}

/// AI의 한도: 보이기로 한 세부 항목, 없으면 가진 것 모두.
fn all_limits(ai: &AiData) -> Vec<&Limit> {
    if ai.items.is_empty() { ai.five.iter().chain(&ai.weekly).chain(&ai.extra).collect() } else { ai.items.iter().collect() }
}

fn limits_tile(c: &mut Canvas, item: &Item, ai: &AiData, data: &SlimeData, p: &Paint<'_>) {
    let top = title(c, item, &ai.name, &ai.name, p);
    let limits = all_limits(ai);
    if ai.failed || limits.is_empty() {
        return message(c, item, top, if ai.failed { &data.words.retrying } else { &data.words.no_data }, p);
    }
    let fg = Palette::new(p.look).fg;
    let rows: Vec<Row> = limits.into_iter().map(|l| {
        let col = tone(ai, l.used, p.cfg, Some(detail_color(ai, l, p.cfg)));
        let v = value(l.used, p.fill);
        Row { dot: None, name: l.label.clone(), note: data.words.time_left(l.hours_left), bar: Some((v, if col == [1.0; 4] { fg } else { col })), num: format!("{v:.0}%") }
    }).collect();
    list(c, item, &rows, top, p);
}

/// 모든 AI의 한도를 초기화가 가까운 차례로.
fn resets_tile(c: &mut Canvas, item: &Item, data: &SlimeData, p: &Paint<'_>) {
    let small = item.cw <= 1;
    let top = title(c, item, &data.words.resets, &data.words.resets, p);
    let mut all: Vec<(f64, Row)> = marks(&data.ais, p).into_iter().filter(|(a, _)| !a.failed).flat_map(|(a, col)| {
        all_limits(a).into_iter().filter_map(move |l| Some((l.hours_left?, Row {
            dot: Some(col),
            name: if small { a.name.clone() } else { format!("{} {}", a.name, l.label) },
            note: String::new(),
            bar: None,
            num: if small { data.words.short_time(l.hours_left) } else { data.words.time_left(l.hours_left) },
        })))
    }).collect();
    if all.is_empty() {
        return message(c, item, top, &data.words.no_data, p);
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    list(c, item, &all.into_iter().map(|r| r.1).collect::<Vec<_>>(), top, p);
}

fn models_tile(c: &mut Canvas, item: &Item, data: &SlimeData, p: &Paint<'_>) {
    let top = title(c, item, &data.words.models, &data.words.models, p);
    let fg = Palette::new(p.look).fg;
    match &data.models {
        Some(m) if !m.is_empty() => {
            let most = m.iter().map(|m| m.share).fold(f64::MIN_POSITIVE, f64::max);
            let rows: Vec<Row> = m.iter().map(|m| Row { dot: None, name: m.name.clone(), note: format!("{:.0}%", m.share * 100.0), bar: Some((m.share / most * 100.0, fg)), num: m.text.clone() }).collect();
            list(c, item, &rows, top, p);
        }
        m => message(c, item, top, if m.is_some() { &data.words.no_data } else { &data.words.logs_off }, p),
    }
}

/// 주간 한도에서 쓴 만큼과 지난 시간의 차이(양수 = 시간보다 덜 썼다).
fn week_gap(l: &Limit) -> Option<(f64, f64)> {
    let gone = (1.0 - l.hours_left? / l.window).clamp(0.0, 1.0) * 100.0;
    Some((gone, gone - l.used))
}

fn week_tile(c: &mut Canvas, item: &Item, ai: &AiData, data: &SlimeData, p: &Paint<'_>) {
    let pal = Palette::new(p.look);
    let w = &data.words;
    let (pad, _) = inset(item, p);
    let top = title(c, item, &format!("{} {}", ai.name, w.week_pace), &ai.name, p);
    let Some((l, (gone, gap))) = ai.weekly.as_ref().filter(|_| !ai.failed).and_then(|l| Some((l, week_gap(l)?))) else {
        return message(c, item, top, if ai.failed { &w.retrying } else { &w.no_data }, p);
    };
    let room = item.w - pad * 2.0;
    let pct = format!("{:.0}%", gap.abs());
    let text = if gap.abs() < 1.0 { w.even.clone() } else { if gap > 0.0 { &w.spare } else { &w.ahead }.replace("%@", &pct) };
    let size = if item.cw <= 1 || p.cfg.ring_size == RingSize::Xs { 14.0 } else { 18.0 };
    let bar_y = item.h - if p.cfg.ring_size == RingSize::Xs { 12.0 } else { 18.0 };
    let note = item.ch > 1;
    let cy = (top + bar_y - 5.0) / 2.0 - if note { 10.0 } else { 0.0 };
    c.text(&ellipsize(&text, room, size, 600), pad, cy, size, 600, pal.fg);
    if note {
        let s = format!("{:.0}%, {}", value(l.used, p.fill), w.time_left(l.hours_left));
        c.text(&ellipsize(&s, room, 12.0, 500), pad, cy + 22.0, 12.0, 500, pal.muted);
    }
    // 막대는 지금 값, 세로 금은 고르게 썼을 때의 자리.
    c.rect([pad, bar_y - 3.0, room, 6.0], 3.0, filtered(pal.track, p.look));
    let v = value(l.used, p.fill);
    if v > 0.0 {
        c.rect([pad, bar_y - 3.0, (room * v / 100.0).max(6.0), 6.0], 3.0, filtered(mark(ai, l.used, p), p.look));
    }
    let x = pad + (room * value(gone, p.fill) / 100.0).clamp(1.0, room - 1.0);
    c.rect([x - 1.0, bar_y - 7.0, 2.0, 14.0], 1.0, pal.fg);
}

/// 하루마다의 막대. 오늘만 색을 주고, 자리가 넉넉하면 막대 위에 값을 적는다.
#[allow(clippy::too_many_arguments)]
fn day_bars(c: &mut Canvas, item: &Item, wide: &str, small: &str, bars: Result<&DayBars, &String>, color: Rgba, data: &SlimeData, p: &Paint<'_>) {
    let pal = Palette::new(p.look);
    let (pad, edge) = inset(item, p);
    let mut top = title(c, item, wide, small, p);
    let days = match bars {
        Ok(b) if b.days.iter().any(|d| d.1 > 0.0) => &b.days,
        b => return message(c, item, top, b.err().unwrap_or(&data.words.no_data), p),
    };
    let col = (item.w - pad * 2.0) / days.len() as f64;
    let names = col >= 14.0 && item.h - top >= 48.0;
    let nums = item.ch > 1 && days.iter().all(|d| width(&d.2, 12.0, 500) <= col - 2.0);
    if let Some(d) = days.last().filter(|_| !nums && item.cw > 1) {
        // 값을 막대마다 적을 수 없으면 오늘 값만 제목 옆에 적는다.
        let s = format!("{} {}", data.words.today, d.2);
        let x = pad + width(wide, 12.0, 500) + 8.0;
        let nav = if buttons(item, p).is_empty() { 0.0 } else { 48.0 };
        if x + width(&s, 12.0, 600) <= item.w - pad - nav {
            c.text(&s, x, edge + 8.0, 12.0, 600, pal.fg);
        }
    }
    top += if nums { 20.0 } else { 4.0 };
    let bottom = item.h - edge - if names { 16.0 } else { 0.0 };
    let most = days.iter().map(|d| d.1).fold(f64::MIN_POSITIVE, f64::max);
    let w = (col * 0.6).min(24.0);
    let rest = [pal.muted[0], pal.muted[1], pal.muted[2], pal.muted[3] * 0.5];
    for (i, (name, v, text)) in days.iter().enumerate() {
        let (x, today) = (pad + col * (i as f64 + 0.5), i + 1 == days.len());
        let h = ((bottom - top) * v / most).max(2.0);
        c.rect([x - w / 2.0, bottom - h, w, h], (w / 4.0).min(h / 2.0), filtered(if today { color } else { rest }, p.look));
        if nums && *v > 0.0 {
            c.text(text, x - width(text, 12.0, 500) / 2.0, bottom - h - 10.0, 12.0, 500, if today { pal.fg } else { pal.muted });
        }
        if names {
            c.text(name, x - width(name, 12.0, 500) / 2.0, item.h - edge - 5.0, 12.0, 500, if today { pal.fg } else { pal.muted });
        }
    }
}

/// 요일과 시간대. 칸이 좁으면 여러 시간을 한 칸으로 묶는다.
fn heat_tile(c: &mut Canvas, item: &Item, ai: &AiData, data: &SlimeData, p: &Paint<'_>) {
    let pal = Palette::new(p.look);
    let (pad, edge) = inset(item, p);
    let top = title(c, item, &format!("{} {}", ai.name, data.words.heat), &ai.name, p) + 4.0;
    let Some(rows) = data.heat.iter().find(|h| h.0 == ai.id).map(|h| &h.1.rows).filter(|r| r.iter().any(|r| r.1.iter().any(|v| *v > 0.0))) else {
        return message(c, item, top, &data.words.no_data, p);
    };
    let wide = item.cw > 1 && item.ch > 1;
    let bottom = item.h - edge - if wide { 16.0 } else { 0.0 };
    let rh = (bottom - top) / rows.len() as f64;
    let left = pad + if wide && rh >= 13.0 { 20.0 } else { 0.0 };
    let room = item.w - pad - left;
    let group = [1, 2, 3, 4].into_iter().find(|g| room / (24 / g) as f64 >= 6.0).unwrap_or(6);
    let cw = room / (24 / group) as f64;
    let gap = if cw.min(rh) >= 10.0 { 2.0 } else { 1.0 };
    let color = mark(ai, 0.0, p);
    for (y, (name, hours)) in rows.iter().enumerate() {
        let cy = top + rh * y as f64;
        if left > pad {
            c.text(name, pad, cy + rh / 2.0, 12.0, 500, pal.muted);
        }
        for (x, part) in hours.chunks(group).enumerate() {
            let v = part.iter().copied().fold(0.0, f64::max);
            let r = [left + cw * x as f64, cy, cw - gap, rh - gap];
            c.rect(r, 2.0, filtered([pal.track[0], pal.track[1], pal.track[2], pal.track[3] * 0.6], p.look));
            if v > 0.0 {
                c.rect(r, 2.0, filtered([color[0], color[1], color[2], 0.15 + 0.85 * v], p.look));
            }
        }
    }
    if wide {
        for h in [0, 6, 12, 18] {
            c.text(&h.to_string(), left + room * h as f64 / 24.0, item.h - edge - 5.0, 12.0, 500, pal.muted);
        }
    }
}

/// AI를 넘기는 화살표.
fn chart_nav(c: &mut Canvas, item: &Item, p: &Paint<'_>) {
    let pal = Palette::new(p.look);
    let hover = p.hover.as_ref().filter(|h| h.key == item.key());
    for b in buttons(item, p) {
        let on = hover.is_some_and(|h| h.action == Some(b.action));
        // 좁은 칸은 누르는 자리가 이름과 겹치므로 바탕을 칠하지 않는다.
        let cx = if item.cw > 1 {
            if on { c.rect(b.r, 8.0, pal.hover); }
            b.r[0] + 12.0
        } else if b.action == Action::ChartPrev {
            nav_inset(p)
        } else {
            item.w - nav_inset(p)
        };
        icon(c, b.action, cx - 8.0, b.r[1] + b.r[3] / 2.0 - 8.0, if on { pal.fg } else { pal.muted });
    }
}

fn text_tile(c: &mut Canvas, item: &Item, tile: &TextTile, p: &Paint<'_>) {
    let pal = Palette::new(p.look);
    let small = item.cw <= 1;
    card(c, item, p);
    let select = |s: &(String, String)| if small { s.1.clone() } else { s.0.clone() };
    let (size, line) = text_size(item, p);
    let nav = !buttons(item, p).is_empty();
    for (s, cy, fs, weight, col) in [
        (
            select(&tile.label),
            item.h / 2.0 - line / 2.0 - 8.0,
            12.0,
            500,
            pal.muted,
        ),
        (select(&tile.value), item.h / 2.0, size, 600, pal.fg),
        (
            select(&tile.note),
            item.h / 2.0 + line / 2.0 + 8.0,
            12.0,
            500,
            pal.muted,
        ),
    ] {
        let nav = match nav && cy > item.h / 2.0 {
            true if small => (nav_inset(p) + 4.0) * 2.0 - 8.0,
            true => 48.0,
            false => 0.0,
        };
        let max = item.w - nav - if small { 8.0 } else { 24.0 };
        let fs = if weight == 600 { fit(&s, max, fs, weight) } else { fs };
        let s = ellipsize(&s, max, fs, weight);
        let x = if small {
            (item.w - width(&s, fs, weight)) / 2.0
        } else {
            12.0
        };
        c.text(&s, x, cy, fs, weight, col);
    }
}

/// 자세히 보기에서 AI마다 차지하는 자리 [x, y, 폭, 높이].
fn detail_cells(item: &Item, ais: &[AiData]) -> Vec<[f64; 4]> {
    layout::detail_cells(item.w, &ais.iter().map(|a| a.items.len()).collect::<Vec<_>>())
}

/// 자세히 보기에서 가리킨 AI. 색을 하나로 맞췄을 때만 알려 준다(다시 그릴 일이 있을 때).
pub fn detail_hit(item: &Item, data: &SlimeData, cfg: &SlimeConfig, x: f64, y: f64) -> Option<HoverHit> {
    if item.kind != ItemKind::Detail {
        return None;
    }
    let ais = data.detail_ais();
    let row = detail_cells(item, ais)
        .iter()
        .position(|r| x >= r[0] && y >= r[1] && x < r[0] + r[2] && y < r[1] + r[3])?;
    lit(&ais[row], cfg)?;
    Some(HoverHit { key: item.key(), action: None, row: Some(row) })
}

fn detail(c: &mut Canvas, item: &Item, data: &SlimeData, p: &Paint<'_>) {
    if data.detail_ais().is_empty() { return message(c, item, 40.0, &data.words.no_data, p); }
    for (n, (ai, [x, y, w, _])) in data.detail_ais().iter().zip(detail_cells(item, data.detail_ais())).enumerate() {
        let on = p.hover.as_ref().is_some_and(|h| h.key == item.key() && h.row == Some(n));
        let lit = if on { lit(ai, p.cfg) } else { None };
        let limits: Vec<_> = ai.items.iter().collect();
        ai_block(c, ai, &limits, [x, y, w, w], 34.0, lit.as_ref().unwrap_or(p.cfg), data, p);
    }
}

/// 자세히·간단히를 고치는 동안 떼어 놓은 AI 한 칸.
fn part(c: &mut Canvas, item: &Item, id: &str, data: &SlimeData, p: &Paint<'_>) {
    if let Some(bg) = edit_background(item, p) { c.rect([0.0, 0.0, item.w, item.h], 12.0, bg); }
    if p.view == View::Simple {
        let (x, y) = PART_PAD[1];
        let all = marks(data.simple_ais(), p);
        if let Some(a) = all.iter().find(|a| a.0.id == id) {
            // 좁은 칸에서는 이름이 빼기 단추에 가리므로 %를 단추 옆에, 이름을 그 아래에 둔다.
            if item.w < width(&a.0.name, 12.0, 500) + EDIT_HANDLE * 2.0 {
                let pal = Palette::new(p.look);
                let num = main_used(a.0).filter(|_| !a.0.failed).map_or("-".into(), |u| format!("{:.0}%", value(u, p.fill)));
                c.text(&num, 6.0, 12.0, 12.0, 600, pal.fg);
                c.text(&ellipsize(&a.0.name, item.w - 10.0, 12.0, 500), 6.0, 30.0, 12.0, 500, pal.secondary);
                return;
            }
            simple(c, [x, y, item.w - x * 2.0, SIMPLE.0 - SIMPLE.1], &[*a], 1, p);
        }
    } else if let Some(a) = data.detail_ais().iter().find(|a| a.id == id) {
        let ((x, y), limits) = (PART_PAD[0], a.items.iter().collect::<Vec<_>>());
        let w = item.w - x * 2.0;
        // 이름과 요금제가 빼기 단추에 가리지 않게 한다.
        ai_block(c, a, &limits, [x, y, w, w - EDIT_HANDLE + x], 34.0, p.cfg, data, p);
    }
}

/// 자세히 보기의 AI 한 칸을 항목으로. 자리가 모자라면 줄 사이를 좁히고, 그래도 넘치면 앞에서부터 보인다.
fn detail_tile(c: &mut Canvas, item: &Item, ai: &AiData, data: &SlimeData, p: &Paint<'_>) {
    let (pad, top) = inset(item, p);
    let nav = if item.cw <= 1 || buttons(item, p).is_empty() { 0.0 } else { 48.0 };
    let (w, y) = (item.w - pad * 2.0, top - 2.0);
    let limits = all_limits(ai);
    let high = item.h - y - 24.0 - top + 6.0;
    let n = limits.len().min((high / 27.0) as usize).max(1);
    // 좁으면 이름이 화살표 사이로 가고, 한 칸에는 한도만 그린다.
    let small = item.cw <= 1 && !buttons(item, p).is_empty();
    if small { between(c, item, &ai.name, p); }
    ai_block(c, ai, &limits[..n.min(limits.len())], [pad, y, w, if small { 0.0 } else { w - nav }], (high / n as f64).min(34.0), p.cfg, data, p);
    if limits.is_empty() {
        message(c, item, y + 24.0, if ai.failed { &data.words.retrying } else { &data.words.no_data }, p);
    }
}

/// 이름과 요금제, 그 아래 한도마다 이름, 남은 시간, 값, 막대. `[x, y, 폭, 제목 폭]`이고 제목 폭이 0이면 이름을 뺀다.
#[allow(clippy::too_many_arguments)]
fn ai_block(c: &mut Canvas, ai: &AiData, limits: &[&Limit], [x, y, col_w, name_w]: [f64; 4], step: f64, cfg: &SlimeConfig, data: &SlimeData, p: &Paint<'_>) {
    let pal = Palette::new(p.look);
    // 막대가 AI 색이 아닐 때는 이름 앞 점이 다른 뜻으로 읽히므로 뺀다.
    let dot = match p.cfg.detail_color {
        DetailColor::Ring => p.cfg.ring_color == RingColor::Ai,
        DetailColor::Ai | DetailColor::Shade => true,
        DetailColor::Item | DetailColor::Sub => false,
    };
    if name_w > 0.0 {
        if dot {
            c.rect([x, y + 6.5, 7.0, 7.0], 3.5, ai_color(ai, p.cfg));
        }
        let tx = x + if dot { 13.0 } else { 0.0 };
        let name = ellipsize(&ai.name, name_w - (tx - x), 14.0, 600);
        c.text(&name, tx, y + 10.0, 14.0, 600, pal.fg);
        if let Some(plan) = &ai.plan {
            let px = tx + width(&name, 14.0, 600) + 6.0;
            c.text(&ellipsize(plan, (x + name_w - px).max(0.0), 12.0, 500), px, y + 10.0, 12.0, 500, pal.muted);
        }
    }
    for (i, l) in limits.iter().enumerate() {
        let yy = y + 24.0 + i as f64 * step;
        let number = format!("{:.0}%", value(l.used, p.fill));
        let nw = width(&number, 12.0, 600);
        let max = col_w - nw - 8.0;
        let label = ellipsize(&l.label, max, 12.0, 500);
        c.text(&label, x, yy + 9.0, 12.0, 500, pal.secondary);
        let lx = x + width(&label, 12.0, 500) + 4.0;
        let time = data.words.time_left(l.hours_left);
        let muted = if p.look == Look::Solid { hex("8f939b") } else { pal.muted };
        c.text(&ellipsize(&time, (x + max - lx).max(0.0), 12.0, 500), lx, yy + 9.0, 12.0, 500, muted);
        c.text(&number, x + col_w - nw, yy + 9.0, 12.0, 600, pal.fg);
        let track = if p.look == Look::Solid { hex("33353a") } else { pal.track };
        c.rect([x, yy + 20.0, col_w, 4.0], 2.0, track);
        let color = if ai.failed { hex("777777") } else { tone(ai, l.used, cfg, Some(detail_color(ai, l, cfg))) };
        c.rect([x, yy + 20.0, col_w * value(l.used, p.fill) / 100.0, 4.0], 2.0, color);
    }
}

/// 글자로 보는 정보 카드의 한 줄. `dot`은 선의 색과 맞춰 보는 점.
pub struct TextRow<'a> { pub limit: &'a Limit, pub at: String, pub dot: bool, pub lit: bool }

/// 글자로 보는 정보 카드의 AI 하나. `pace`의 참은 초기화 전에 다 쓴다는 뜻이다.
pub struct TextAi<'a> { pub ai: &'a AiData, pub rows: Vec<TextRow<'a>>, pub pace: Option<(String, bool)>, pub note: String, pub lit: bool }

/// 고리와 막대 없이 글자만 둔 정보 카드. 이름, %, 남은 시간, 초기화 시각의 열을 모든 AI에서 맞춘다. 반환 = (그림, 폭, 높이).
pub fn text_card(ais: &[TextAi<'_>], left: bool, empty: &str, p: &Paint<'_>, scale: f32) -> (Pixmap, f64, f64) {
    const PAD: f64 = 16.0;
    const HEAD: f64 = 24.0;
    const ROW: f64 = 20.0;
    const GAP: f64 = 12.0;
    const COL: f64 = 16.0;
    let cfg = &*shown(p.cfg);
    let pal = Palette::new(p.look);
    let rows = || ais.iter().flat_map(|a| &a.rows);
    let wide = |f: &dyn Fn(&TextRow) -> f64| rows().map(f).fold(0.0, f64::max);
    let num = |l: &Limit| format!("{:.0}%", value(l.used, p.fill));
    let time = |l: &Limit| if left && l.hours_left.is_some() { p.words.time_left(l.hours_left) } else { String::new() };
    let col = |w: f64| if w > 0.0 { w + COL } else { 0.0 };
    let dots = if rows().any(|r| r.dot) { 12.0 } else { 0.0 };
    let name_w = wide(&|r| width(&r.limit.label, 13.0, 500));
    let num_w = wide(&|r| width(&num(r.limit), 13.0, 600));
    let time_w = wide(&|r| width(&time(r.limit), 13.0, 500));
    let at_w = wide(&|r| width(&r.at, 13.0, 500));
    let head_w = |a: &TextAi| 13.0 + width(&a.ai.name, 14.0, 600) + a.ai.plan.as_ref().map_or(0.0, |s| 6.0 + width(s, 12.0, 500)) + col(width(&a.note, 12.0, 500));
    let heads = ais.iter().map(|a| head_w(a).max(a.pace.as_ref().map_or(0.0, |s| width(&s.0, 13.0, 500)))).fold(0.0, f64::max);
    let inner = if ais.is_empty() { width(empty, 13.0, 500) } else { (dots + name_w + col(num_w) + col(time_w) + col(at_w)).max(heads).max(168.0) }.ceil();
    let lines = |a: &TextAi| HEAD + (a.rows.len() + a.pace.is_some() as usize) as f64 * ROW;
    let h = if ais.is_empty() { ROW } else { ais.iter().map(lines).sum::<f64>() + GAP * (ais.len() - 1) as f64 } + 24.0;
    let w = inner + PAD * 2.0;
    let mut c = Canvas { pm: Pixmap::new((w * scale as f64).round() as u32, (h * scale as f64).round() as u32).expect("정보 카드 크기"), scale };
    if ais.is_empty() { c.row(empty, PAD, h / 2.0, 13.0, 500, pal.secondary); }
    let (right, mut y) = (PAD + inner, 12.0);
    let lit = |c: &mut Canvas, y: f64, h: f64| c.rect([PAD - 8.0, y, inner + 16.0, h], 6.0, filtered(pal.track, p.look));
    for a in ais {
        if a.lit { lit(&mut c, y, HEAD - 2.0); }
        let cy = y + 11.0;
        c.rect([PAD, cy - 3.5, 7.0, 7.0], 3.5, filtered(ai_color(a.ai, cfg), p.look));
        let x = PAD + 13.0;
        c.row(&a.ai.name, x, cy, 14.0, 600, pal.fg);
        if let Some(plan) = &a.ai.plan { c.row(plan, x + width(&a.ai.name, 14.0, 600) + 6.0, cy, 12.0, 500, pal.muted); }
        c.row(&a.note, right - width(&a.note, 12.0, 500), cy, 12.0, 500, pal.muted);
        y += HEAD;
        for r in &a.rows {
            if r.lit { lit(&mut c, y, ROW); }
            let (l, cy) = (r.limit, y + ROW / 2.0);
            if r.dot { c.rect([PAD + 0.5, cy - 3.0, 6.0, 6.0], 3.0, filtered(l.color, p.look)); }
            let mut x = PAD + dots;
            c.row(&l.label, x, cy, 13.0, 500, pal.secondary);
            x += name_w + col(num_w);
            let n = num(l);
            c.row(&n, x - width(&n, 13.0, 600), cy, 13.0, 600, if cfg.warn && l.used >= 75.0 { filtered(tone(a.ai, l.used, cfg, None), p.look) } else { pal.fg });
            c.row(&time(l), x + COL, cy, 13.0, 500, pal.secondary);
            c.row(&r.at, right - width(&r.at, 13.0, 500), cy, 13.0, 500, pal.muted);
            y += ROW;
        }
        if let Some((s, soon)) = &a.pace {
            c.row(s, PAD, y + ROW / 2.0, 13.0, 500, if *soon && cfg.warn { filtered(hex(&cfg.w75), p.look) } else { pal.muted });
            y += ROW;
        }
        y += GAP;
    }
    (c.pm, w, h)
}

fn toast(c: &mut Canvas, item: &Item, data: &SlimeData, p: &Paint<'_>) {
    let Some(toast) = &data.toast else { return };
    let pal = Palette::new(p.look);
    if let Some(ai) = data.ais.iter().find(|a| a.id == toast.ai) {
        ring(
            c,
            ai,
            p,
            &data.words,
            18.0,
            (item.h - 56.0) / 2.0,
            56.0,
            0.0,
        );
    }
    let x = 18.0 + 56.0 + 14.0;
    c.text(
        &ellipsize(&toast.title, item.w - x - 18.0, 15.0, 600),
        x,
        item.h / 2.0 - 9.0,
        15.0,
        600,
        pal.fg,
    );
    c.text(
        &ellipsize(&toast.body, item.w - x - 18.0, 13.0, 500),
        x,
        item.h / 2.0 + 12.0,
        13.0,
        500,
        if p.look == Look::Solid {
            hex("b4b7bd")
        } else {
            pal.secondary
        },
    );
}

/// 항목 하나를 투명 배경에 그린다. scale은 화면 배율과 항목 배율의 곱.
pub fn render_item(item: &Item, data: &SlimeData, p: &Paint<'_>, scale: f32) -> Pixmap {
    let cfg = shown(p.cfg);
    let p = &Paint { cfg: &cfg, hover: p.hover.clone(), edit: p.edit.clone(), ..*p };
    let scale = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    };
    let w = (item.w * scale as f64).round().max(1.0) as u32;
    let h = (item.h * scale as f64).round().max(1.0) as u32;
    let mut c = Canvas {
        pm: Pixmap::new(w, h).expect("상자 항목 크기"),
        scale,
    };
    if matches!(
        item.kind,
        ItemKind::Widget {
            t: Widget::Ring | Widget::Tools,
            ..
        }
    ) && let Some(bg) = edit_background(item, p)
    {
        c.rect([0.0, 0.0, item.w, item.h], 12.0, bg);
    }
    match &item.kind {
        ItemKind::Header => tools(&mut c, item, p),
        ItemKind::Detail => detail(&mut c, item, data, p),
        ItemKind::Simple if data.simple_ais().is_empty() => message(&mut c, item, 4.0, &data.words.no_data, p),
        ItemKind::Simple => simple(&mut c, [0.0, 0.0, item.w, item.h], &marks(data.simple_ais(), p), p.cfg.simple_view.cols, p),
        ItemKind::Part { ai, .. } => part(&mut c, item, ai, data, p),
        ItemKind::Toast => toast(&mut c, item, data, p),
        ItemKind::Widget { t, ai, .. } => match t {
            Widget::Ring => {
                if let Some(ai) = data.ais.iter().find(|a| a.id == *ai) {
                    let on = p.edit.is_none() && p.hover.as_ref().is_some_and(|h| h.key == item.key());
                    match lit(ai, p.cfg).filter(|_| on) {
                        Some(cfg) => ring_tile(&mut c, item, ai, data, &Paint { cfg: &cfg, hover: p.hover.clone(), edit: None, ..*p }),
                        None => ring_tile(&mut c, item, ai, data, p),
                    }
                } else if p.edit.is_some() {
                    let label = ellipsize(ai, (item.w - 12.0).max(0.0), 12.0, 500);
                    c.text(
                        &label,
                        (item.w - width(&label, 12.0, 500)) / 2.0,
                        item.h / 2.0,
                        12.0,
                        500,
                        Palette::new(p.look).fg,
                    );
                }
            }
            Widget::Chart | Widget::Percent | Widget::Trend => {
                chart(&mut c, item, *t, data, p);
                chart_nav(&mut c, item, p);
            }
            Widget::Trends => {
                let xs = p.cfg.ring_size == RingSize::Xs;
                card(&mut c, item, p);
                all_chart(&mut c, item, data, [if item.cw <= 1 { 8.0 } else { 12.0 }, if xs { 4.0 } else { 8.0 }], p);
            }
            Widget::Bars => bars(&mut c, item, data, p),
            Widget::Simple => {
                card(&mut c, item, p);
                let (x, y) = inset(item, p);
                // 큰 칸에서는 늘리지 않고 가운데에 모아 둔다.
                let w = item.w - x * 2.0;
                let full = simple_rows(data.ais.len(), w, 0) as f64 * SIMPLE.0 - SIMPLE.1;
                let h = (item.h - y * 2.0).min(full);
                simple(&mut c, [x, (item.h - h) / 2.0, w, h], &marks(&data.ais, p), 0, p);
            }
            Widget::Reset | Widget::Pace => {
                let tiles = if *t == Widget::Reset { &data.reset } else { &data.pace };
                let tile = data.seen(item).and_then(|a| tiles.iter().find(|t| t.0 == a.id));
                text_tile(&mut c, item, tile.map_or(&TextTile::default(), |t| &t.1), p);
                chart_nav(&mut c, item, p);
            }
            Widget::Tokens => text_tile(&mut c, item, &data.tokens, p),
            Widget::Tools => tools(&mut c, item, p),
            Widget::Limits | Widget::Week | Widget::Days | Widget::Heat | Widget::Detail => {
                card(&mut c, item, p);
                if let Some(a) = data.seen(item) {
                    match t {
                        Widget::Limits => limits_tile(&mut c, item, a, data, p),
                        Widget::Detail => detail_tile(&mut c, item, a, data, p),
                        Widget::Week => week_tile(&mut c, item, a, data, p),
                        Widget::Days => {
                            let none = DayBars::default();
                            let b = data.days.iter().find(|d| d.0 == a.id).map_or(&none, |d| &d.1);
                            day_bars(&mut c, item, &format!("{} {}", a.name, data.words.days), &a.name, Ok(b), mark(a, 0.0, p), data, p);
                        }
                        _ => heat_tile(&mut c, item, a, data, p),
                    }
                }
                chart_nav(&mut c, item, p);
            }
            Widget::Resets => {
                card(&mut c, item, p);
                resets_tile(&mut c, item, data, p);
            }
            Widget::TokenDays => {
                card(&mut c, item, p);
                let w = &data.words;
                day_bars(&mut c, item, &w.token_days, &w.token_days, data.token_days.as_ref().ok_or(&w.logs_off), Palette::new(p.look).fg, data, p);
            }
            Widget::Models => {
                card(&mut c, item, p);
                models_tile(&mut c, item, data, p);
            }
        },
    }
    if p.edit.is_some() && matches!(item.kind, ItemKind::Widget { .. } | ItemKind::Part { .. }) {
        edit_frame(&mut c, item, p);
    }
    c.pm
}

const EDIT_HANDLE: f64 = 24.0;
const EDIT_CIRCLE: f64 = 18.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditHit {
    Remove,
    Resize,
    Body,
}

fn resizable(item: &Item) -> bool {
    if let ItemKind::Widget { t, .. } = item.kind {
        let m = limits(t);
        m[2] > m[0] || m[3] > m[1]
    } else {
        false
    }
}

// 위아래 영역을 나누므로 48pt보다 작은 항목에서도 두 손잡이가 겹치지 않는다.
fn edit_area(item: &Item, bottom: bool) -> [f64; 4] {
    let w = EDIT_HANDLE.min(item.w);
    let h = EDIT_HANDLE.min(item.h / 2.0);
    [item.w - w, if bottom { item.h - h } else { 0.0 }, w, h]
}

/// 항목 안 좌표(pt)의 편집 동작. 그림과 같은 손잡이 영역을 쓴다.
pub fn edit_hit(item: &Item, x: f64, y: f64) -> Option<EditHit> {
    if !matches!(item.kind, ItemKind::Widget { .. } | ItemKind::Part { .. })
        || !x.is_finite()
        || !y.is_finite()
        || x < 0.0
        || y < 0.0
        || x >= item.w
        || y >= item.h
    {
        return None;
    }
    let inside = |r: [f64; 4]| x >= r[0] && y >= r[1] && x < r[0] + r[2] && y < r[1] + r[3];
    Some(if inside(edit_area(item, false)) {
        EditHit::Remove
    } else if resizable(item) && inside(edit_area(item, true)) {
        EditHit::Resize
    } else {
        EditHit::Body
    })
}

fn edit_background(item: &Item, p: &Paint<'_>) -> Option<Rgba> {
    p.edit.as_ref().map(|edit| {
        if edit.dragging.as_deref() == Some(item.key().as_str()) {
            match p.look {
                Look::Solid => hex("2c2e33"),
                Look::Light => [1.0, 1.0, 1.0, 0.6],
                _ => [1.0, 1.0, 1.0, 0.2],
            }
        } else {
            Palette::new(p.look).card
        }
    })
}

fn edit_frame(c: &mut Canvas, item: &Item, p: &Paint<'_>) {
    let selected = p
        .edit
        .as_ref()
        .is_some_and(|e| e.selected.as_deref() == Some(item.key().as_str()));
    let color = if selected {
        if p.look == Look::Light {
            hex("000000")
        } else {
            hex("ffffff")
        }
    } else {
        hex(if p.look == Look::Light {
            "777b83"
        } else {
            "4b4e55"
        })
    };
    let thickness = if selected { 2.0 } else { 1.0 };
    let inset = thickness / 2.0;
    let radius = if p.cfg.ring_size == RingSize::Xs
        && !matches!(item.kind, ItemKind::Widget { t: Widget::Ring | Widget::Tools, .. })
    {
        10.0
    } else {
        12.0
    };
    let rect =
        kurbo::RoundedRect::new(inset, inset, item.w - inset, item.h - inset, radius - inset);
    if let Some(path) = path(rect.path_elements(0.05)) {
        c.stroke(&path, thickness, false, color);
    }
    let r = edit_area(item, false);
    let (cx, cy) = (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0);
    let d = EDIT_CIRCLE.min(r[2]).min(r[3]);
    c.rect([cx - d / 2.0, cy - d / 2.0, d, d], d / 2.0, hex("ffffff"));
    let half = 3.0 * (d / EDIT_CIRCLE);
    c.line(
        (cx - half, cy - half),
        (cx + half, cy + half),
        1.25,
        hex("000000"),
    );
    c.line(
        (cx + half, cy - half),
        (cx - half, cy + half),
        1.25,
        hex("000000"),
    );
    if resizable(item) {
        let r = edit_area(item, true);
        let (x, y) = (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0);
        let half = 4.0_f64.min(r[2] / 4.0).min(r[3] / 4.0);
        let mut b = BezPath::new();
        b.move_to((x + half, y - half));
        b.line_to((x + half, y + half - 2.0));
        b.quad_to((x + half, y + half), (x + half - 2.0, y + half));
        b.line_to((x - half, y + half));
        if let Some(path) = path(b) {
            c.stroke(&path, 2.0, false, Palette::new(p.look).fg);
        }
    }
}

/// 머리줄이 없는 상자의 닫기 단추 한 변(pt).
pub const CLOSE: f64 = 24.0;

/// 머리줄이 없는 상자 모퉁이에 얹는 닫기 단추.
pub fn render_close(hovered: bool, look: Look, scale: f32) -> Pixmap {
    let side = (CLOSE * scale as f64).round().max(1.0) as u32;
    let mut c = Canvas {
        pm: Pixmap::new(side, side).expect("닫기 단추 크기"),
        scale,
    };
    let pal = Palette::new(look);
    if hovered {
        c.rect([0.0, 0.0, CLOSE, CLOSE], 8.0, pal.hover);
    }
    icon(&mut c, Action::Close, 4.0, 4.0, if hovered { pal.fg } else { pal.secondary });
    c.pm
}

/// 편집 닫기 단추의 크기(pt).
pub fn done_size(words: &Words) -> (f64, f64) {
    ((width(&words.done, 13.0, 600) + 28.0).ceil(), 32.0)
}

/// 편집 중에만 상자 옆에 뜨는 편집 닫기 단추. 바탕은 상자와 같은 재질이라 글자와 마우스 올림만 그린다.
pub fn render_done(words: &Words, hovered: bool, scale: f32) -> Pixmap {
    let (w, h) = done_size(words);
    let px = |v: f64| (v * scale as f64).round().max(1.0) as u32;
    let mut c = Canvas {
        pm: Pixmap::new(px(w), px(h)).expect("편집 닫기 단추 크기"),
        scale,
    };
    // 편집 중임을 놓치지 않게 어느 재질에서나 빨간 바탕에 흰 글씨로 그린다.
    let red = if hovered { [180.0 / 255.0, 35.0 / 255.0, 24.0 / 255.0, 1.0] } else { [217.0 / 255.0, 45.0 / 255.0, 32.0 / 255.0, 1.0] };
    c.rect([0.0, 0.0, w, h], h / 2.0, red);
    c.text(&words.done, 14.0, h / 2.0, 13.0, 600, [1.0; 4]);
    c.pm
}

/// 아이콘 단추의 이름표 크기(pt).
pub fn tip_size(s: &str) -> (f64, f64) {
    ((width(s, 12.0, 500) + 20.0).ceil(), 24.0)
}

/// 아이콘 단추에 마우스를 올리면 뜨는 이름표. 뒤의 내용과 겹쳐도 읽히게 비치지 않는 바탕에 그린다.
pub fn render_tip(s: &str, look: Look, scale: f32) -> Pixmap {
    let (w, h) = tip_size(s);
    let px = |v: f64| (v * scale as f64).round().max(1.0) as u32;
    let mut c = Canvas { pm: Pixmap::new(px(w), px(h)).expect("이름표 크기"), scale };
    let (line, back, fg) = if look == Look::Light { (hex("c9ccd2"), hex("ffffff"), hex("101318")) } else { (hex("55585f"), hex("2b2d32"), hex("ffffff")) };
    c.rect([0.0, 0.0, w, h], h / 2.0, line);
    c.rect([1.0, 1.0, w - 2.0, h - 2.0], h / 2.0 - 1.0, back);
    c.text(s, 10.0, h / 2.0, 12.0, 500, fg);
    c.pm
}

/// 끄는 중 놓일 자리를 보여 주는 둥근 판.
/// 눌러서 여는 버튼 안의 그림: 작은 화살표, 점 셋.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TapArt { Arrow, Dots }
/// 그림 한 변(pt).
pub const TAP_ART: f64 = 40.0;
/// `dir`은 화면 안쪽 방향.
pub fn render_tap(art: TapArt, dir: (f64, f64), look: Look, scale: f32) -> Pixmap {
    let side = (TAP_ART * scale as f64).round().max(1.0) as u32;
    let mut c = Canvas { pm: Pixmap::new(side, side).expect("버튼 그림 크기"), scale };
    let fg = Palette::new(look).fg;
    let at = |x: f64, y: f64| Point::new(TAP_ART / 2.0 + x * dir.1 + y * dir.0, TAP_ART / 2.0 - x * dir.0 + y * dir.1);
    if art == TapArt::Dots {
        for x in [-7.0, 0.0, 7.0] {
            let p = at(x, 0.0);
            c.rect([p.x - 1.75, p.y - 1.75, 3.5, 3.5], 1.75, fg);
        }
        return c.pm;
    }
    let (x, y) = (5.0, 2.5);
    if let Some(p) = path([PathEl::MoveTo(at(-x, -y)), PathEl::LineTo(at(0.0, y)), PathEl::LineTo(at(x, -y))]) {
        c.stroke(&p, 2.0, true, fg);
    }
    c.pm
}

pub fn render_drop(w: f64, h: f64, ok: bool, look: Look, scale: f32) -> Pixmap {
    let scale = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    };
    let mut c = Canvas {
        pm: Pixmap::new(
            (w * scale as f64).round().max(1.0) as u32,
            (h * scale as f64).round().max(1.0) as u32,
        )
        .expect("미리보기 크기"),
        scale,
    };
    let color = if !ok {
        [1.0, 69.0 / 255.0, 58.0 / 255.0, 0.33]
    } else if look == Look::Light {
        [0.0, 0.0, 0.0, 0.12]
    } else {
        [1.0, 1.0, 1.0, 0.2]
    };
    c.rect([0.0, 0.0, w, h], 12.0, color);
    c.pm
}

#[cfg(test)]
mod fit_tests {
    use super::*;
    #[test]
    fn slightly_wide_value_shrinks_instead_of_being_cut() {
        for s in ["여유 있음", "Plenty left", "余裕あり", "517K"] {
            let max = width(s, 18.0, 600) * 0.8;
            assert_eq!(ellipsize(s, max, fit(s, max, 18.0, 600), 600), s);
            assert_eq!(fit(s, max * 2.0, 18.0, 600), 18.0);
        }
    }
}
