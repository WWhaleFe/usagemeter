//! 상자 설정. 모르는 값·빠진 값은 기본값으로 읽는다(옛 파일과 새 파일이 섞여도 앱이 뜬다).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// 상자가 솟는 자리 여덟 곳과 마우스 옆.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    T, B, L, R, Tl, Tr, Bl, Br,
    /// 마우스 옆(단축키로만 연다).
    M,
}

/// 배치 종류: 가로(위·아래), 세로(왼쪽·오른쪽), 꼭짓점.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind { H, V, C }

impl Place {
    pub const EDGES: [Place; 8] = [Place::T, Place::B, Place::L, Place::R, Place::Tl, Place::Tr, Place::Bl, Place::Br];

    /// 시안의 `kind`: 두 글자 자리는 꼭짓점, 위·아래는 가로, 나머지('m' 포함)는 세로.
    pub fn kind(self) -> Kind {
        match self {
            Place::Tl | Place::Tr | Place::Bl | Place::Br => Kind::C,
            Place::T | Place::B => Kind::H,
            _ => Kind::V,
        }
    }
    pub fn is_corner(self) -> bool { self.kind() == Kind::C }
    /// 위쪽 변에 닿는가(꼭짓점 포함).
    pub fn top(self) -> bool { matches!(self, Place::T | Place::Tl | Place::Tr) }
    pub fn bottom(self) -> bool { matches!(self, Place::B | Place::Bl | Place::Br) }
    pub fn left(self) -> bool { matches!(self, Place::L | Place::Tl | Place::Bl) }
    pub fn right(self) -> bool { matches!(self, Place::R | Place::Tr | Place::Br) }
}

macro_rules! choice {
    ($(#[$m:meta])* $name:ident { $first:ident $(, $rest:ident)* $(,)? }) => {
        $(#[$m])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
        #[serde(rename_all = "camelCase")]
        pub enum $name { #[default] $first $(, $rest)* }
    };
}

choice!(/// 무엇을 보일지: 상자만, 테두리 선만, 둘 다.
    Mode { Box, Line, Both });
choice!(/// 여는 방법.
    Open { Hover, Click, Mod, Off });
choice!(/// 닫는 방법: 벗어나면, 눌러야.
    CloseBy { Leave, Press });
choice!(/// 상자가 열리는 자리: 버튼(마우스를 댄 곳)과 같게, 그 변의 정한 위치, 버튼과 다른 정한 자리.
    PosMode { Cursor, Fixed, Spot });
choice!(/// 마우스로 여는 자리(버튼이 나오는 자리): 켜 둔 변과 꼭짓점 어디서나, 정한 한 곳에서만.
    TapAt { Edge, Spot });
choice!(/// 마우스를 댔을 때 상자를 여는 화면: 모두, 주 화면만, 고른 화면만.
    Screens { All, Main, Pick });
choice!(/// 메뉴바 아이콘을 누르면 할 일: 빠른 설정 메뉴, 글자 정보 카드, 솟는 상자.
    TrayDo { Menu, Card, Box });
choice!(/// 꼭짓점 모양: ㄱ자, 사각형.
    CornerShape { Bend, Rect });
choice!(/// 팝업 모양: 화면 끝에 붙어 솟는 슬라임, 끝에서 떨어져 뜨는 상자.
    BoxForm { Slime, Float });
choice!(/// 눌러서 여는 버튼을 화면 끝에 붙일지, 조금 떼어 띄울지. 상자 모양(`BoxForm`)과 따로 고른다.
    TapForm { Slime, Float });
choice!(/// 눌러서 여는 버튼의 모양: 길쭉하게, 동그랗게, 길고 얇게, 화살표.
    TapShape { Long, Round, Thin, Arrow });
choice!(/// 버튼 안의 그림.
    TapMark { None, Arrow, Dots });
choice!(/// 노치·아일랜드가 아닌 장애물을 만났을 때.
    Avoid { Side, Hide, Over });
choice!(IslandWay { Swallow, Side, Hide });
choice!(IslandEdge { Attach, Float });
choice!(DockWay { Behind, Above, Cover, Side, Hide });
choice!(MenuWay { Cover, Behind, Below, Hide });
choice!(Material { Solid, Bar, Glass });
choice!(Tone { Auto, Dark, Light });
choice!(/// 단추를 그림으로 보일지 글자로 보일지.
    BtnLook { Icon, Text });
choice!(/// 단축키로 여는 곳.
    HotAt { Fixed, Mouse, Near });
choice!(ModKey { Alt, Ctrl, Meta, Shift });
choice!(/// ⌃⌥U, ⌥Space, ⌃`
    Hotkey { Ctrl, Alt, Tick });
choice!(/// 고리에 담을 한도.
    Rings { Both, FiveHour, Weekly, All });
choice!(MainRing { FiveHour, Weekly });
choice!(MainPos { Out, In });
choice!(Overlap { Sep, Touch, Over });
choice!(RingShape { Full, Gauge, Seg });
choice!(Cap { Round, Butt });
choice!(Dir { Cw, Ccw });
choice!(Center { Num, Time, None });
choice!(Under { Name, Time, None });
choice!(RingSize { M, S, Xs });
choice!(RingColor { One, Ai });
choice!(SubMode { Dark, Light, Same, Custom });
choice!(/// 자세히 보기의 막대 색: 고리와 같게, AI 색, AI 색을 단계로, 한도마다 다른 색, 세부 항목에서 정한 색.
    DetailColor { Ring, Ai, Shade, Item, Sub });
choice!(/// 항목 종류.
    /// Chart = 추이 선, Percent = 지금 %와 추이, Trend = 눈금까지 있는 추이, Trends = 모든 AI 추이, Bars = 모든 AI 막대,
    /// Limits = 한 AI의 모든 한도, Week = 주간 한도를 시간에 견준 빠르기, Days = 하루마다 쓴 양, Heat = 요일과 시간대,
    /// Detail = 자세히 보기의 AI 한 칸, Resets = 모든 한도의 초기화 차례, TokenDays = 하루마다 토큰, Models = 모델별 토큰,
    /// Simple = 간단히 보기(모든 AI의 이름과 %)를 항목으로.
    Widget { Ring, Chart, Percent, Trend, Trends, Bars, Reset, Pace, Tokens, Tools, Limits, Week, Days, Heat, Resets, TokenDays, Models, Detail, Simple });

impl Widget {
    /// 폭이 넓을수록 좋은 그림(그래프와 막대, 목록).
    pub fn graph(self) -> bool { !matches!(self, Self::Ring | Self::Reset | Self::Pace | Self::Tokens | Self::Tools) }
    /// AI 하나를 보이고 화살표로 넘기는 항목. `Cell::ai`가 비면 자동으로 고른다.
    pub fn turns(self) -> bool { matches!(self, Self::Chart | Self::Percent | Self::Trend | Self::Reset | Self::Pace | Self::Limits | Self::Week | Self::Days | Self::Heat | Self::Detail) }
}

/// 가로·세로 배치의 항목 하나. x, y, w, h는 칸 단위. `ai`는 고리와 `Widget::turns` 항목이 쓴다.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cell {
    pub t: Widget,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ai: String,
    #[serde(default)]
    pub x: i32,
    #[serde(default)]
    pub y: i32,
    pub w: i32,
    #[serde(default = "one")]
    pub h: i32,
}
fn one() -> i32 { 1 }

/// 칸 배치. 꼭짓점(`Kind::C`)은 순서와 길이(w)만 쓴다.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Grid { pub c: i32, pub r: i32, pub w: Vec<Cell> }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Layouts { pub h: Grid, pub v: Grid, pub c: Grid }

impl Layouts {
    pub fn get(&self, k: Kind) -> &Grid {
        match k { Kind::H => &self.h, Kind::V => &self.v, Kind::C => &self.c }
    }

    /// 시안의 기본 배치(고리, 추이, 단추). 고리는 넘겨받은 AI 순서대로 하나씩.
    pub fn base(ais: &[String]) -> Self {
        let n = ais.len() as i32;
        let ring = |a: &String, x, y| Cell { t: Widget::Ring, ai: a.clone(), x, y, w: 1, h: 1 };
        let cell = |t, x, y, w| Cell { t, ai: String::new(), x, y, w, h: 1 };
        let mut h: Vec<_> = ais.iter().enumerate().map(|(i, a)| ring(a, i as i32, 0)).collect();
        h.push(cell(Widget::Chart, n, 0, 2));
        let mut v: Vec<_> = ais.iter().enumerate().map(|(i, a)| ring(a, 0, i as i32)).collect();
        v.extend([cell(Widget::Reset, 0, n, 1), cell(Widget::Tools, 0, n + 1, 1)]);
        let mut c: Vec<_> = ais.iter().map(|a| ring(a, 0, 0)).collect();
        c.extend([cell(Widget::Chart, 0, 0, 2), cell(Widget::Reset, 0, 0, 1), cell(Widget::Tools, 0, 0, 1)]);
        Self { h: Grid { c: n + 2, r: 1, w: h }, v: Grid { c: 1, r: n + 2, w: v }, c: Grid { c: 0, r: 0, w: c } }
    }
}

/// 이름을 붙여 저장한 색 한 벌. `colors`는 상자 설정에 그대로 덮어쓸 값이다.
/// 글자로 보는 선 옆 정보 카드의 항목 이름. 앞의 다섯이 기본이다.
pub const LINE_INFO: [&str; 7] = ["fiveHour", "weekly", "models", "countdown", "reset", "pace", "updated"];
/// 보일 내용. 글자로는 정보 카드에만 쓴다(항목은 메뉴바 카드가 `menu_show_*`, 선 옆 카드가 `line_info`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CardView { Glance, Detail, Simple, Text }

/// 자세히·간단히 보기에서 AI를 놓는 차례와 보이지 않을 것. 한눈에 배치와는 서로 영향을 주지 않는다.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ViewSet {
    /// 한 줄에 놓을 AI 수. 0이면 자리에 맞춘다.
    pub cols: u8,
    /// 놓는 차례. 없는 AI는 앱의 표시 순서대로 뒤에 온다.
    pub order: Vec<String>,
    /// 보이지 않을 AI.
    pub off: Vec<String>,
    /// 보이지 않을 한도("claude/weekly"). 자세히 보기만 쓴다.
    pub limits_off: Vec<String>,
}

impl ViewSet {
    /// 지금 쓸 수 있는 AI에서 고른 것만 고른 차례로. 고른 AI가 모두 로그아웃돼 있어도 숨긴 것을 꺼내지 않는다.
    pub fn pick(&self, ids: &[String]) -> Vec<String> {
        let at = |id: &String| self.order.iter().position(|o| o == id).unwrap_or(usize::MAX);
        let mut on: Vec<String> = ids.iter().filter(|id| !self.off.contains(id)).cloned().collect();
        on.sort_by_key(at);
        on
    }
    /// `id`를 `to`가 있던 자리로 옮긴다. 숨긴 AI와 로그아웃한 AI의 차례도 잃지 않는다.
    pub fn shift(&mut self, ids: &[String], id: &str, to: &str) {
        let mut all = ViewSet { off: vec![], ..self.clone() }.pick(ids);
        let at = |id: &str| all.iter().position(|o| o == id);
        let (Some(a), Some(b)) = (at(id), at(to)) else { return };
        let moved = all.remove(a);
        all.insert(b, moved);
        all.extend(self.order.iter().filter(|o| !ids.contains(o)).cloned());
        self.order = all;
    }
    /// 보이지 않게 한다. 마지막 하나는 남긴다.
    pub fn hide(&mut self, ids: &[String], id: &str) {
        if self.pick(ids).len() > 1 && !self.off.iter().any(|o| o == id) { self.off.push(id.into()); }
    }
    /// 지운 계정의 번호를 새 계정이 다시 쓸 때 예전 설정이 붙지 않게 한다.
    pub fn forget(&mut self, id: &str) {
        self.order.retain(|o| o != id);
        self.off.retain(|o| o != id);
        self.limits_off.retain(|k| k.split_once('/').is_none_or(|(a, _)| a != id));
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ColorSet { pub name: String, pub colors: Map<String, Value> }
pub const MAX_COLOR_SETS: usize = 20;
/// 색 한 벌에 담는 설정 이름(화면의 `COLOR_KEYS`와 같다).
const COLOR_KEYS: [&str; 18] = ["mainColor", "ringColor", "color", "aiColors", "subMode", "subAmt", "sub1", "sub2", "warn", "warnSub", "w75", "w90", "detailColor", "itemColors", "bgOn", "bg", "tapOwn", "tapColor"];

/// 이름 붙여 저장한 상자 설정 한 벌(내 프리셋).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BoxSet { pub name: String, pub values: Map<String, Value> }
/// 내 프리셋에 담지 않는 설정 이름(화면의 `OWN_KEYS`와 같다): 저장 목록, 자리와 화면, 단축키 글쇠, 메뉴바와 정보 카드.
const OWN_KEYS: [&str; 24] = ["myColors", "myPresets", "places", "placeOff", "screens", "screenIds", "hotkey", "modKey", "tapAt", "tapPlace", "tapPos", "posMode", "pos", "boxPlace", "boxPos", "hotPlace", "hotPos", "trayLeft", "trayRight", "trayInfo", "trayHover", "cardView", "lineView", "lineInfo"];

/// 상자 설정 전부. 필드 이름은 시안 `settings.js`의 `DEF`와 같은 뜻이다.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SlimeConfig {
    pub mode: Mode,
    pub places: Vec<Place>,
    pub open: Open,
    /// 눌러서 여는 버튼(`Open::Click`): 자리, 모양, 그림, 크기(%), 떼는 거리(pt).
    pub tap_form: TapForm,
    pub tap_shape: TapShape,
    pub tap_mark: TapMark,
    pub tap_size: f64,
    pub tap_gap: f64,
    /// 버튼 색을 상자와 따로 고르기: 켬, "#rrggbb", 투명도(0~60).
    pub tap_own: bool,
    pub tap_color: String,
    pub tap_clear: f64,
    /// 마우스로 여는 자리. `TapAt::Spot`이면 `tap_place`의 `tap_pos`(0~100%) 한 곳에서만 열린다.
    pub tap_at: TapAt,
    pub tap_place: Place,
    pub tap_pos: f64,
    pub close_by: CloseBy,
    pub mod_key: ModKey,
    /// 여는 데 머무는 시간, 닫히기까지 기다리는 시간(ms).
    pub delay: u32,
    pub close_delay: u32,
    pub glide: bool,
    pub pos_mode: PosMode,
    /// 고정 위치(0~100%).
    pub pos: f64,
    /// `PosMode::Spot`에서 상자가 열리는 자리와 위치(0~100%).
    pub box_place: Place,
    pub box_pos: f64,
    pub hot_on: bool,
    pub hotkey: Hotkey,
    pub hot_at: HotAt,
    pub hot_place: Place,
    pub hot_pos: f64,
    pub esc_on: bool,
    pub del_on: bool,
    /// 전체 화면에서는 열지 않기, 끌 때는 반응하지 않기.
    pub full: bool,
    pub drag_off: bool,
    pub menu_away: bool,

    pub screens: Screens,
    /// `Screens::Pick`에서 고른 화면 id.
    pub screen_ids: Vec<String>,
    /// 화면마다 따로 끈 자리(화면 id → 자리). `places`에서 이만큼 뺀다.
    pub place_off: BTreeMap<String, Vec<Place>>,

    /// 꼭짓점으로 치는 거리(pt).
    pub corner: f64,
    /// 끈 꼭짓점 근처(`corner` 안)에서는 옆 변의 상자도 열지 않는다.
    pub corner_quiet: bool,
    pub cshape: CornerShape,
    /// macOS 핫코너가 설정된 꼭짓점에서는 상자도 정보 창도 띄우지 않는다.
    pub hot_away: bool,
    pub notch: Avoid,
    pub notch_gap: f64,
    pub dock_way: DockWay,
    pub menu_way: MenuWay,
    pub isl: IslandWay,
    pub isl_edge: IslandEdge,
    pub isl_w: f64,
    pub isl_h: f64,

    pub box_form: BoxForm,
    /// 떨어진 상자와 화면 끝(메뉴바, Dock) 사이(pt).
    pub float_gap: f64,
    /// 상자를 열었을 때 처음 보일 내용.
    pub open_view: CardView,
    pub detail_view: ViewSet,
    pub simple_view: ViewSet,

    pub mat: Material,
    pub tone: Tone,
    /// 투명도(0~60).
    pub clear: f64,
    pub blur: bool,
    /// 상자 바탕색을 직접 고르기: 켬, "#rrggbb". 메뉴바와 같은 색 재질에서는 쓰지 않는다.
    pub bg_on: bool,
    pub bg: String,
    /// 유리 테두리의 빛 번짐: 세기(0~200%)와 너비(pt).
    pub glow: f64,
    pub glow_w: f64,
    /// 기기의 창 모서리에 맞추기. 끄면 `radius`.
    pub fit_r: bool,
    pub radius: f64,
    pub flare: f64,
    /// 출렁임(0~100).
    pub bounce: f64,
    pub header: bool,

    pub rings: Rings,
    pub main: MainRing,
    pub main_pos: MainPos,
    pub ov: Overlap,
    pub shape: RingShape,
    pub ring_size: RingSize,
    pub th: f64,
    /// 보조 고리 두께(메인의 %).
    pub th_sub: f64,
    pub cap: Cap,
    pub dir: Dir,
    pub rtrack: bool,
    pub pace: bool,
    pub center: Center,
    pub under: Under,

    pub ring_color: RingColor,
    /// "#rrggbb"
    pub color: String,
    /// 상자에서만 쓰는 AI별 색(계정이나 서비스 이름 → "#rrggbb"). 없으면 앱에서 정한 AI 색.
    pub ai_colors: BTreeMap<String, String>,
    pub detail_color: DetailColor,
    /// 색을 하나로 맞췄을 때 마우스를 댄 고리와 막대를 AI 색으로 켠다.
    pub hover_color: bool,
    /// 메뉴바 아이콘의 정보 카드에 보일 내용.
    pub card_view: CardView,
    /// 상자를 끄고 선만 쓸 때(`Mode::Line`) 선 옆 정보 카드에 보일 내용과, 글자로 볼 때의 항목(`LINE_INFO`).
    pub line_view: CardView,
    pub line_info: Vec<String>,
    /// 끄면 고른 색은 남겨 둔 채 모두 흰색 계열로 그린다. 한도 경고 색은 `warn`이 따로 정한다.
    pub main_color: bool,
    /// `DetailColor::Item`의 색: 5시간, 주간, 그 밖의 한도 차례.
    pub item_colors: Vec<String>,
    pub my_colors: Vec<ColorSet>,
    pub my_presets: Vec<BoxSet>,
    pub sub_mode: SubMode,
    pub sub_amt: f64,
    pub sub1: String,
    pub sub2: String,
    pub warn: bool,
    pub warn_sub: bool,
    pub w75: String,
    pub w90: String,
    /// 추이 기간(시간).
    pub chart_h: u32,
    /// 추이 그래프에 보일 AI. 비어 있거나 로그아웃했으면 가장 급한 AI.
    pub chart_ai: String,

    /// 메뉴바 아이콘 왼쪽·오른쪽 클릭, 메뉴 맨 위의 정보, 마우스를 올렸을 때의 정보. 모두 상자와 따로 켜고 끈다.
    pub tray_left: TrayDo,
    pub tray_right: TrayDo,
    pub tray_info: bool,
    /// 윗줄 단추와 "단추 묶음" 항목의 모양.
    pub head_btn: BtnLook,
    pub tool_btn: BtnLook,
    /// 왼쪽·오른쪽 상자에 위·아래 상자와 같은 정보를 담는다. 세로 배치를 직접 고치면 꺼진다.
    pub v_same: bool,
    /// 왼쪽·오른쪽에서 세로 배치로 바꾼다. 끄면 위·아래와 같은 가로 배치가 그대로 나온다.
    pub v_turn: bool,
    pub tray_hover: bool,


    /// 없으면 로그인한 AI로 기본 배치를 만든다.
    pub layouts: Option<Layouts>,
}

impl Default for SlimeConfig {
    fn default() -> Self {
        // Windows에서는 오른쪽 클릭이 메뉴를 여는 단추다.
        let (tray_left, tray_right) = if cfg!(windows) { (TrayDo::Box, TrayDo::Menu) } else { (TrayDo::Menu, TrayDo::Box) };
        Self {
            mode: Mode::Box, places: Place::EDGES.to_vec(), open: Open::Hover,
            tap_form: TapForm::Slime, tap_shape: TapShape::Long, tap_mark: TapMark::None, tap_size: 100.0, tap_gap: 6.0,
            tap_own: false, tap_color: "#4a82e8".into(), tap_clear: 0.0, tap_at: TapAt::Edge, tap_place: Place::T, tap_pos: 50.0, close_by: CloseBy::Leave, mod_key: ModKey::Alt,
            delay: 120, close_delay: 2000, glide: true, pos_mode: PosMode::Cursor, pos: 50.0, box_place: Place::R, box_pos: 50.0,
            hot_on: true, hotkey: Hotkey::Ctrl, hot_at: HotAt::Fixed, hot_place: Place::R, hot_pos: 50.0, esc_on: true, del_on: true,
            full: true, drag_off: true, menu_away: true,
            screens: Screens::All, screen_ids: vec![], place_off: BTreeMap::new(),
            corner: 220.0, corner_quiet: true, cshape: CornerShape::Bend, hot_away: true, notch: Avoid::Side, notch_gap: 8.0, dock_way: DockWay::Behind, menu_way: MenuWay::Cover,
            isl: IslandWay::Swallow, isl_edge: IslandEdge::Attach, isl_w: 128.0, isl_h: 22.0,
            box_form: BoxForm::Slime, float_gap: 12.0, open_view: CardView::Glance, detail_view: ViewSet::default(), simple_view: ViewSet::default(),
            mat: Material::Solid, tone: Tone::Auto, clear: 0.0, blur: true, bg_on: false, bg: "#1f2a44".into(), glow: 40.0, glow_w: 9.0, fit_r: true, radius: 28.0, flare: 20.0, bounce: 55.0, header: true,
            rings: Rings::Both, main: MainRing::FiveHour, main_pos: MainPos::Out, ov: Overlap::Sep, shape: RingShape::Full, ring_size: RingSize::M,
            th: 5.0, th_sub: 60.0, cap: Cap::Round, dir: Dir::Cw, rtrack: true, pace: false, center: Center::Num, under: Under::Name,
            ring_color: RingColor::Ai, ai_colors: BTreeMap::new(), detail_color: DetailColor::Ring, hover_color: true, card_view: CardView::Glance, line_view: CardView::Glance, line_info: LINE_INFO[..5].iter().map(|s| s.to_string()).collect(), main_color: true,
            item_colors: ["#4ab4b7", "#4a82e8", "#dab2f4", "#f0a3c0", "#a9cf6a"].map(String::from).to_vec(), my_colors: vec![], my_presets: vec![],
            color: "#ffffff".into(), sub_mode: SubMode::Dark, sub_amt: 45.0, sub1: "#4ab4b7".into(), sub2: "#4a82e8".into(),
            warn: true, warn_sub: true, w75: "#ffab2e".into(), w90: "#ff5a4f".into(), chart_h: 24, chart_ai: String::new(), tray_left, tray_right, tray_info: false, head_btn: BtnLook::Icon, tool_btn: BtnLook::Icon, v_same: true, v_turn: true, tray_hover: false, layouts: None,
        }
    }
}

/// "#rrggbb"를 0~1 값으로.
fn rgb(s: &str) -> Option<[f64; 3]> {
    let h = s.strip_prefix('#').filter(|h| h.len() == 6)?;
    let n = u32::from_str_radix(h, 16).ok()?;
    Some([n >> 16, n >> 8 & 255, n & 255].map(|v| v as f64 / 255.0))
}

/// 이 바탕 위에서는 검은 글자가 흰 글자보다 잘 읽히는가(WCAG 상대 휘도).
pub fn pale(c: [f64; 3]) -> bool {
    let [r, g, b] = c.map(|v| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) });
    0.2126 * r + 0.7152 * g + 0.0722 * b > 0.19
}

impl SlimeConfig {
    /// 상자를 쓰는가 / 테두리 선을 쓰는가.
    pub fn box_on(&self) -> bool { self.mode != Mode::Line }
    pub fn floats(&self) -> bool { self.box_form == BoxForm::Float }
    /// 마우스로 연 상자가 버튼에서 떨어진 곳에 열리는가.
    pub fn box_away(&self) -> bool { self.pos_mode == PosMode::Spot || self.pos_mode == PosMode::Fixed && self.tap_at == TapAt::Spot }
    /// 직접 고른 상자 바탕색.
    pub fn box_rgb(&self) -> Option<[f64; 3]> { if self.bg_on && self.mat != Material::Bar { rgb(&self.bg) } else { None } }
    /// 상자와 따로 고른 버튼 색.
    pub fn tap_rgb(&self) -> Option<[f64; 3]> { if self.tap_own && self.open == Open::Click { rgb(&self.tap_color) } else { None } }
    /// 꼭짓점 상자가 위·아래 배치를 함께 쓰는가(사각형이거나 떨어진 상자).
    pub fn corner_as_h(&self) -> bool { self.floats() || self.cshape == CornerShape::Rect }
    /// 그 자리의 상자가 쓰는 배치.
    pub fn board(&self, k: Kind) -> Kind {
        match k {
            Kind::C if self.corner_as_h() => Kind::H,
            Kind::V if !self.v_turn => Kind::H,
            k => k,
        }
    }
    /// 이 화면에서 마우스로 열지 않는 자리(`Place` 차례). `all`은 연결된 화면의 (id, 주 화면인지).
    pub fn off_at(&self, id: &str, all: &[(&str, bool)]) -> [bool; 8] {
        let main = || all.iter().any(|d| d.0 == id && d.1);
        let used = match self.screens {
            Screens::All => true,
            Screens::Main => main(),
            // 고른 화면이 하나도 연결되어 있지 않으면 주 화면에서 연다.
            Screens::Pick if all.iter().any(|d| self.screen_ids.iter().any(|s| s == d.0)) => self.screen_ids.iter().any(|s| s == id),
            Screens::Pick => main(),
        };
        let off = self.place_off.get(id);
        Place::EDGES.map(|p| !used || match self.tap_at {
            TapAt::Edge => !self.places.contains(&p) || off.is_some_and(|o| o.contains(&p)),
            TapAt::Spot => p != self.tap_place,
        })
    }
    /// 화면 id가 바뀌었다(다른 단자에 꽂음).
    pub fn rename_screen(&mut self, old: &str, new: &str) {
        for s in &mut self.screen_ids { if s == old { *s = new.to_string(); } }
        if let Some(o) = self.place_off.remove(old) { self.place_off.insert(new.to_string(), o); }
    }
    pub fn line_on(&self) -> bool { self.mode != Mode::Box }

    /// 파일에서 읽은 값을 쓸 수 있는 범위로 맞춘다.
    pub fn normalize(&mut self) {
        // 상자를 계속 열어 두는 방식은 없앴다. 예전에 고른 값도 자동으로 닫히게 바꾼다.
        self.close_by = CloseBy::Leave;
        if self.open_view == CardView::Text { self.open_view = CardView::Glance; }
        self.detail_view.cols = self.detail_view.cols.min(3);
        for k in &mut self.detail_view.limits_off { *k = crate::item_names::current_key(k); }
        self.simple_view.cols = self.simple_view.cols.min(6);
        self.pos = self.pos.clamp(0.0, 100.0);
        self.hot_pos = self.hot_pos.clamp(0.0, 100.0);
        self.tap_pos = self.tap_pos.clamp(0.0, 100.0);
        self.box_pos = self.box_pos.clamp(0.0, 100.0);
        self.tap_clear = self.tap_clear.clamp(0.0, 60.0);
        // 마우스 옆은 단축키로만 여는 자리다.
        for p in [&mut self.tap_place, &mut self.box_place] { if *p == Place::M { *p = Place::T; } }
        self.clear = self.clear.clamp(0.0, 60.0);
        self.glow = self.glow.clamp(0.0, 200.0);
        self.glow_w = self.glow_w.clamp(2.0, 30.0);
        self.tap_size = self.tap_size.clamp(60.0, 180.0);
        self.tap_gap = self.tap_gap.clamp(2.0, 24.0);
        self.bounce = self.bounce.clamp(0.0, 100.0);
        self.corner = self.corner.clamp(80.0, 400.0);
        self.notch_gap = self.notch_gap.clamp(0.0, 240.0);
        self.float_gap = self.float_gap.clamp(4.0, 80.0);
        self.radius = self.radius.clamp(0.0, 60.0);
        self.flare = self.flare.clamp(0.0, 60.0);
        self.th = self.th.clamp(1.0, 12.0);
        self.th_sub = self.th_sub.clamp(20.0, 100.0);
        self.delay = self.delay.min(2000);
        self.close_delay = self.close_delay.min(10_000);
        self.chart_h = self.chart_h.clamp(1, 168);
        // 메뉴를 열 길이 하나는 있어야 앱을 끌 수 있다.
        if self.tray_left != TrayDo::Menu && self.tray_right != TrayDo::Menu { self.tray_right = TrayDo::Menu; }
        self.my_colors.truncate(MAX_COLOR_SETS);
        for set in &mut self.my_colors {
            set.name = set.name.trim().chars().take(40).collect();
            // 저장한 색 안에 저장 목록이나 배치가 섞여 들어가지 않게 한다.
            set.colors.retain(|k, _| COLOR_KEYS.contains(&k.as_str()));
        }
        self.my_presets.truncate(MAX_COLOR_SETS);
        for set in &mut self.my_presets {
            set.name = set.name.trim().chars().take(40).collect();
            set.values.retain(|k, _| !OWN_KEYS.contains(&k.as_str()));
        }
        self.places.retain(|p| *p != Place::M);
        self.place_off.retain(|_, o| !o.is_empty());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 빠진_값은_기본값으로_읽는다() {
        let c: SlimeConfig = serde_json::from_str(r#"{"ringSize":"xs","places":["t","br"],"나중에생긴값":1}"#).unwrap();
        assert_eq!(c.ring_size, RingSize::Xs);
        assert_eq!(c.places, vec![Place::T, Place::Br]);
        assert_eq!(c.delay, 120);
    }

    #[test]
    fn 화면마다_여는_자리를_고른다() {
        let all = [("a", true), ("b", false)];
        let on = |c: &SlimeConfig, id: &str| Place::EDGES.into_iter().zip(c.off_at(id, &all)).filter(|x| !x.1).map(|x| x.0).collect::<Vec<_>>();
        let mut c = SlimeConfig { places: vec![Place::T, Place::Br], ..Default::default() };
        assert_eq!((on(&c, "a"), on(&c, "b")), (c.places.clone(), c.places.clone()));
        c.place_off.insert("b".into(), vec![Place::Br]);
        assert_eq!((on(&c, "a"), on(&c, "b")), (c.places.clone(), vec![Place::T]));
        c.screens = Screens::Main;
        assert_eq!((on(&c, "a").len(), on(&c, "b").len()), (2, 0));
        c.screens = Screens::Pick;
        c.screen_ids = vec!["b".into()];
        assert_eq!((on(&c, "a").len(), on(&c, "b").len()), (0, 1));
        // 고른 화면을 뽑으면 주 화면에서 연다.
        c.rename_screen("b", "z");
        assert!(c.place_off.contains_key("z"));
        assert_eq!((on(&c, "a").len(), on(&c, "b").len()), (2, 0));
    }

    #[test]
    fn 한_곳에서만_열면_그_자리만_남는다() {
        let c = SlimeConfig { tap_at: TapAt::Spot, tap_place: Place::Br, places: vec![Place::T], ..Default::default() };
        let on = |id| Place::EDGES.into_iter().zip(c.off_at(id, &[("a", true)])).filter(|x| !x.1).map(|x| x.0).collect::<Vec<_>>();
        assert_eq!(on("a"), vec![Place::Br]);
    }

    #[test]
    fn 고른_바탕색에_맞는_글자색을_쓴다() {
        let mut c = SlimeConfig { bg_on: true, bg: "#ffd60a".into(), ..Default::default() };
        assert!(pale(c.box_rgb().unwrap()));
        c.bg = "#1f2a44".into();
        assert!(!pale(c.box_rgb().unwrap()));
        c.bg = "빨강".into();
        assert_eq!(c.box_rgb(), None);
        c = SlimeConfig { bg_on: true, mat: Material::Bar, tap_own: true, ..Default::default() };
        assert_eq!((c.box_rgb(), c.tap_rgb()), (None, None));
        c.open = Open::Click;
        assert!(c.tap_rgb().is_some());
    }

    #[test]
    fn 메뉴를_여는_클릭은_하나_남는다() {
        let mut c = SlimeConfig { tray_left: TrayDo::Card, tray_right: TrayDo::Box, ..Default::default() };
        c.normalize();
        assert_eq!((c.tray_left, c.tray_right), (TrayDo::Card, TrayDo::Menu));
    }

    #[test]
    fn 저장한_색은_색_값만_남긴다() {
        let mut c: SlimeConfig = serde_json::from_str(r##"{"myColors":[{"name":"  밤  ","colors":{"ringColor":"ai","aiColors":{"claude":"#112233"},"places":[],"myColors":[]}}]}"##).unwrap();
        c.normalize();
        assert_eq!(c.my_colors[0].name, "밤");
        assert_eq!(c.my_colors[0].colors.keys().collect::<Vec<_>>(), ["ringColor", "aiColors"]);
        c.my_colors = vec![c.my_colors[0].clone(); MAX_COLOR_SETS + 3];
        c.normalize();
        assert_eq!(c.my_colors.len(), MAX_COLOR_SETS);
    }

    #[test]
    fn 내_프리셋은_자리와_단축키와_저장_목록을_담지_않는다() {
        let mut c = SlimeConfig { mat: Material::Glass, layouts: Some(Layouts::base(&["claude".into()])), ..Default::default() };
        let Value::Object(all) = serde_json::to_value(&c).unwrap() else { unreachable!() };
        assert!(OWN_KEYS.iter().all(|k| all.contains_key(*k)), "없는 설정 이름");
        c.my_presets = vec![BoxSet { name: "  내 것 ".into(), values: all }; MAX_COLOR_SETS + 1];
        c.normalize();
        assert_eq!(c.my_presets.len(), MAX_COLOR_SETS);
        let p = &c.my_presets[0];
        assert_eq!(p.name, "내 것");
        assert!(p.values["mat"] == "glass" && p.values["layouts"].is_object());
        assert!(OWN_KEYS.iter().all(|k| !p.values.contains_key(*k)));
        assert_eq!(serde_json::from_str::<SlimeConfig>(&serde_json::to_string(&c).unwrap()).unwrap(), c);
    }

    #[test]
    fn 저장하고_읽으면_같다() {
        let c = SlimeConfig { layouts: Some(Layouts::base(&["claude".into(), "codex".into()])), ..Default::default() };
        assert_eq!(serde_json::from_str::<SlimeConfig>(&serde_json::to_string(&c).unwrap()).unwrap(), c);
    }
}
