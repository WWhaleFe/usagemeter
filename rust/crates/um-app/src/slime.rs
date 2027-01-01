//! 솟는 상자(3.0) 제어: 마우스·단축키 → `Tracker` → `Motion` → 상자 창. 메인 스레드 전용.
//!
//! 닫혀 있을 때는 시계도 창도 없다. 마우스가 화면 가장자리에 닿으면 깨어나 화면 주기로 돌고,
//! 다 가라앉으면 창을 숨기고 시계를 버린다.

use std::cell::RefCell;
use std::collections::HashMap;

use tauri::{AppHandle, Manager};
use um_core::slime::config::{DockWay, Hotkey, Kind, Layouts, Material, MenuWay, Open, Place, PosMode, SlimeConfig, TapAt, TapMark, TapShape, Tone, pale};
use um_core::slime::edit::{self, Op};
use um_core::slime::layout::{Ctx, Env, G, Item, ItemKind, Layout, Target, View, cell_size};
use um_core::slime::motion::{self, Motion, Phase, Spring};
use um_core::slime::track::{Mods, Tracker};
use um_platform::display::{self, DisplayInfo, TaskbarSide};
use um_platform::keys::{self, Combo, DeleteWatch, HotKey};
use um_platform::mouse::MouseKind;
use um_platform::scene::{self, Scene};
use um_platform::wallpaper::{self, Strip};
use um_platform::slime::{Backdrop, SlimeWindow, Ticker, glass_supported, reduce_flags};
use um_render::slime::{self as draw, Action, EditHit, EditPaint, HoverHit, Look, Paint, SlimeData};

use crate::slime_edit::Act;
use crate::state::AppState;

/// 가장자리로 치는 거리(`Ctx::zone_at`과 같음).
const EDGE: f64 = um_core::slime::layout::TOUCH;
/// 열린 메뉴·전체 화면을 다시 살피는 간격(초).
const SCENE_EVERY: f64 = 0.25;
/// 끌어 놓을 자리를 보이는 그림의 열쇠.
const DROP: &str = "drop";
const CLOSE: &str = "close";
const DONE: &str = "done";
const TAP: &str = "tap";
const TIP: &str = "tip";
/// 아이콘 단추에 마우스를 이만큼(초) 두면 이름표가 뜬다.
const TIP_WAIT: f64 = 0.4;
/// 이름표와 단추 사이(pt).
const TIP_GAP: f64 = 4.0;
/// 편집 닫기 단추와 상자 사이(pt).
const DONE_GAP: f64 = 12.0;
/// 편집을 끝낸 뒤 고친 상자를 적어도 이만큼 보여 준다(초).
const DONE_HOLD: f64 = 4.0;
/// 배치를 고친 뒤 상자를 이만큼 더 보여 준다(초).
const EDIT_HOLD: f64 = 6.0;
/// 이만큼(초) 꾹 누르면 배치를 고친다. 그 전에 이만큼(pt) 움직이면 누르지 않은 것으로 본다.
const PRESS_HOLD: f64 = 0.45;
/// 다른 변으로 넘어가는 동안 한 틀에 항목을 그리는 시간(초).
const PAINT_SLICE: f64 = 0.004;
const PRESS_SLOP: f64 = 8.0;

/// 상자의 항목을 누르고 있는 중. 떼면 원래 할 일을, 꾹 누르면 고치기를 한다.
struct Hold { at: f64, x: f64, y: f64, i: usize, action: Option<Action> }

/// 편집 중 끌고 있는 항목.
struct Drag {
    i: usize,
    key: String,
    resize: bool,
    /// 누른 곳과 그때 항목이 있던 자리(화면 안 pt).
    from: (f64, f64),
    at: (f64, f64),
    /// 놓으면 할 일.
    op: Option<Act>,
    /// 놓을 자리(x, y, w, h, 놓을 수 있는지). x, y는 화면 안, w, h는 배율 전 pt.
    drop: Option<(f64, f64, f64, f64, bool)>,
}

/// 설정 창이 보여 달라고 한 자리와 보기(없으면 처음 보일 내용). `tap`이면 상자 대신 여는 버튼을 보인다. `avoid`가 있으면 그 창(주 화면 왼쪽 위 원점)을 가장 덜 가리는 자리로 옮긴다.
struct Preview { place: Place, avoid: Option<[f64; 4]>, tap: bool, view: Option<View> }

struct Slime {
    app: AppHandle,
    win: SlimeWindow,
    tracker: Tracker,
    motion: Motion,
    /// Dock과 메뉴바 뒤에 둘지: 바라는 값과 지금 창의 값.
    want_under: (bool, bool),
    under: (bool, bool),
    ticker: Option<Ticker>,
    displays: Vec<DisplayInfo>,
    /// 상자가 있는(또는 마지막으로 있던) 화면.
    display: Option<DisplayInfo>,
    env: Env,
    cfg: SlimeConfig,
    layouts: Layouts,
    detail_rows: Vec<usize>,
    simple: usize,
    data: Option<SlimeData>,
    fill: um_core::settings::BarFillMode,
    /// 자료·설정이 바뀔 때마다 늘어 항목 그림을 다시 그리게 한다.
    revision: u64,
    shown: (Phase, Option<Layout>),
    painted: HashMap<String, String>,
    hover: Option<HoverHit>,
    /// 지금 가리키는 것에 마우스를 올린 시각.
    hover_at: f64,
    /// 보이는 이름표의 글과 자리(화면 안 pt).
    tip: Option<(String, [f64; 4])>,
    scene: Scene,
    scene_at: f64,
    last_tick: f64,
    moving: bool,
    /// 아직 그리지 않은 항목이 남았다. 애니메이션을 끄면 움직임이 한 틀에 끝나므로, 이것까지 봐야 빈 상자로 멈추지 않는다.
    unpainted: bool,
    dark: bool,
    reduce: (bool, bool),
    hotkey: Option<(Hotkey, HotKey)>,
    esc: Option<HotKey>,
    delete: Option<DeleteWatch>,
    close_keys: bool,
    /// 설정 창이 열어 두라고 한 자리. 클릭과 닫는 키는 받지 않는다.
    preview: Option<Preview>,
    /// 배치 편집 중이면 (종류, 보기, 고른 항목).
    edit: Option<(Kind, View, Option<usize>)>,
    /// 편집에서 마지막으로 무언가 바꾼 시각.
    held_at: f64,
    /// 배치 편집 중 마지막으로 본 마우스 자리.
    edit_cursor: Option<(f64, f64)>,
    /// 눌러서 상자를 닫은 시각. 같은 클릭으로 아이콘이 다시 열지 않게 한다.
    closed_at: f64,
    drag: Option<Drag>,
    /// 그래프 화살표로 넘겨 보는 AI. 상자가 닫히면 설정한 AI로 돌아간다.
    /// 화살표로 잠깐 넘겨 보는 AI(항목 열쇠 → AI).
    views: HashMap<String, String>,
    hold: Option<Hold>,
    /// 뜬 상자를 꾹 눌러 고치는 중이면 그 상자의 자리.
    home: Option<Target>,
    /// 꾹 누른 손가락을 떼지 않고 바로 끌 항목과 누른 곳.
    grab: Option<(usize, f64, f64)>,
    /// 상자를 빌린 채로 할 수 없어 틀이 끝난 뒤 옮길 일.
    commit: Option<Press>,
    /// 설정이 바뀌어 용수철 목표를 다시 잡아야 한다.
    dirty: bool,
    /// 상자와 따로 고른 버튼 색으로 칠한 상태.
    tap_look: bool,
    /// 메뉴바 색 재질이 쓰는 배경 그림 띠와 그 출처(그림이 바뀌면 다시 읽는다).
    strip: Option<((String, bool, String), Option<Strip>)>,
}

thread_local! {
    static SLIME: RefCell<Option<Slime>> = const { RefCell::new(None) };
}

fn with<R>(f: impl FnOnce(&mut Slime) -> R) -> Option<R> {
    SLIME.with(|s| s.try_borrow_mut().ok()?.as_mut().map(f))
}

/// 앱 시작 때 한 번(메인 스레드).
pub fn init(app: &AppHandle) {
    let win = match SlimeWindow::new() {
        Ok(w) => w,
        Err(e) => return tracing::warn!("상자 창을 만들지 못했습니다: {e}"),
    };
    let none = um_core::slime::config::Grid { c: 0, r: 0, w: vec![] };
    SLIME.with(|s| {
        *s.borrow_mut() = Some(Slime {
            app: app.clone(), win, tracker: Tracker::default(), motion: Motion::default(), want_under: (false, false), under: (false, false), ticker: None, displays: display::displays(), display: None,
            env: Env::default(), cfg: SlimeConfig::default(), layouts: Layouts { h: none.clone(), v: none.clone(), c: none }, detail_rows: vec![], simple: 0,
            data: None, fill: Default::default(), revision: 0, shown: (Phase::Closed, None), painted: HashMap::new(), hover: None, hover_at: 0.0, tip: None,
            scene: Scene::default(), scene_at: 0.0, last_tick: 0.0, moving: false, unpainted: false, dark: true, reduce: (false, false), hotkey: None, esc: None, delete: None, close_keys: false, preview: None, edit: None, held_at: 0.0, edit_cursor: None, closed_at: f64::NEG_INFINITY, drag: None, views: HashMap::new(), hold: None, home: None, grab: None, commit: None, dirty: false, tap_look: false, strip: None,
        })
    });
}

pub fn refresh_displays() {
    with(|s| {
        s.displays = display::displays();
        // 상자가 있던 화면이 사라지거나 크기가 바뀌면 닫는다.
        if let Some(d) = &s.display && !s.displays.contains(d) { s.reset(); }
    });
}

/// 설정이나 사용량이 바뀌었다. 열려 있으면 바로 다시 그린다.
pub fn refresh(st: &AppState) {
    with(|s| {
        s.dirty |= s.cfg != st.slime;
        let edit = st.slime_edit.as_ref().map(|e| (e.kind, e.view, e.sel));
        let on = |e: (Kind, View, _)| (e.0, e.1);
        if edit.map(on) != s.edit.map(on) {
            // 열려 있던 상자는 접고 편집할 상자만 남긴다.
            let (t, ctx) = s.split();
            t.close_now(&ctx);
            t.view = edit.map_or(View::Glance, |e| e.1);
            s.drag = None;
            s.dirty = true;
            if edit.is_none() { (s.home, s.grab) = (None, None); }
        }
        if (edit.is_some() || s.preview.is_some()) && (edit != s.edit || s.cfg != st.slime) { s.held_at = now(); }
        s.edit = edit;
        s.cfg = st.slime.clone();
        s.sync_hotkey();
        if s.ticker.is_none() && s.held() { s.wake_preview(st); }
        if s.ticker.is_some() {
            s.load(st);
            s.moving = true;
        }
    });
}

/// 설정 창에서 바꾼 모습을 잠깐 보여 준다. None이면 가라앉는다. `fixed`면 설정 창을 가려도 그 자리에 띄우고, `tap`이면 여는 버튼을 보인다.
pub fn preview(app: &AppHandle, place: Option<Place>, fixed: bool, tap: bool, view: Option<View>) {
    let avoid = app.get_webview_window("settings").filter(|_| !fixed).and_then(|w| {
        let (p, s) = (w.outer_position().ok()?, w.outer_size().ok()?);
        let k = if cfg!(windows) { 1.0 } else { w.scale_factor().ok()? };
        let (x, y) = (p.x as f64 / k, p.y as f64 / k);
        Some([x, y, x + s.width as f64 / k, y + s.height as f64 / k])
    });
    let st = crate::shared(app);
    let Ok(st) = st.lock() else { return };
    with(|s| {
        s.preview = place.map(|place| Preview { place, avoid, tap, view });
        if place.is_some() { s.held_at = now(); }
        if place.is_some() && s.ticker.is_none() { s.wake_preview(&st); }
        if place.is_some() { s.rest_view(); (s.dirty, s.moving) = (true, true); }
    });
}

/// 메뉴에서 "상자 열기·닫기", 단축키.
pub fn toggle(app: &AppHandle) {
    let st = crate::shared(app);
    let Ok(st) = st.try_lock() else { return };
    with(|s| {
        if s.edit.is_some() { return; }
        let Some((x, y)) = cursor_position() else { return };
        if s.ticker.is_none() && !s.wake(&st, x, y) { return; }
        let now = now();
        let (tracker, ctx) = s.split();
        tracker.hotkey(&ctx, now);
    });
}

/// 비켜 갈 핫코너. 설정에서 끄면 없는 것으로 본다.
pub fn hot_corners(st: &AppState) -> [bool; 4] {
    if st.slime.hot_away { um_platform::corners::hot() } else { [false; 4] }
}

/// 고른 단축키를 다른 앱이 쓰고 있어 등록하지 못했는가.
static HOTKEY_TAKEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn hotkey_taken() -> bool { HOTKEY_TAKEN.load(std::sync::atomic::Ordering::Relaxed) }
fn set_hotkey_taken(app: &AppHandle, taken: bool) {
    use tauri::Emitter;
    if HOTKEY_TAKEN.swap(taken, std::sync::atomic::Ordering::Relaxed) != taken { let _ = app.emit("ui-state", ()); }
}

/// 상자가 솟아 있는가.
pub fn is_open() -> bool { with(|s| s.tracker.hover.is_some()).unwrap_or(false) }

/// 메뉴바·트레이 아이콘 클릭. 아이콘이 있는 변에서 솟고, 열려 있었으면 닫는다.
pub fn tray_click(app: &AppHandle, rect: crate::panels::Rect) {
    let st = crate::shared(app);
    let Ok(st) = st.lock() else { return };
    let (x, y) = (rect.x + rect.w / 2.0, crate::panels::native_y(rect.y + rect.h / 2.0));
    with(|s| {
        if s.edit.is_some() || now() - s.closed_at < 0.5 { return; }
        let Some((id, lx, ly, p)) = s.screen_of(x, y).map(|(d, lx, ly)| (d.id.clone(), lx, ly, match d.taskbar.filter(|_| cfg!(windows)).map(|t| t.side) {
            Some(TaskbarSide::Bottom) => Place::B,
            Some(TaskbarSide::Left) => Place::L,
            Some(TaskbarSide::Right) => Place::R,
            _ => Place::T,
        })) else { return };
        if (s.ticker.is_none() || s.display.as_ref().is_none_or(|d| d.id != id)) && !s.wake(&st, x, y) { return; }
        let now = now();
        let (tracker, ctx) = s.split();
        if tracker.hover.is_some() { return tracker.close_now(&ctx); }
        // 작업 표시줄 자리에서 열지 않기로 했으면 위에서 솟는다.
        if !tracker.open_under(&ctx, p, lx, ly, now) { tracker.open_under(&ctx, Place::T, lx, 0.0, now); }
    });
}

/// 마우스 감시에서 부른다. OS 전역 좌표. 상자가 처리한 클릭이면 true.
pub fn on_mouse(app: &AppHandle, x: f64, y: f64, kind: MouseKind) -> bool {
    #[cfg(debug_assertions)]
    if script::other(x, y) { return false; }
    match kind {
        MouseKind::Move => {
            // 깨어 있으면 시계가 직접 커서를 읽는다.
            let near = with(|s| s.ticker.is_none() && s.cfg.box_on() && s.cfg.open != Open::Off && s.at_edge(x, y)).unwrap_or(false);
            if near && let Ok(st) = crate::shared(app).try_lock() {
                with(|s| {
                    // 고치는 중에 가장자리에 대면 고치던 상자를 다시 보여 준다.
                    if s.edit.is_some() { s.held_at = now(); }
                    s.wake(&st, x, y)
                });
            }
            false
        }
        MouseKind::Down | MouseKind::RightDown => match with(|s| s.press(x, y, kind == MouseKind::RightDown)) {
            // 바깥을 눌러 끝낸 클릭은 원래 앱에도 그대로 간다.
            None | Some(Press::Pass) => false,
            Some(p) => { let outside = matches!(p, Press::Finish(false)); run(app, p); !outside }
        },
    }
}

enum Press {
    Act(Action),
    Edit(Act),
    /// 뜬 상자에서 고치기 시작(종류, 보기, 누른 항목).
    Begin(Kind, View, usize),
    /// 편집 닫기 단추. 고치기만 끝내고 상자는 남긴다.
    Done,
    /// 뜬 상자에서 고치기 끝. 상자 안을 눌러 끝냈으면 true.
    Finish(bool),
    /// 오른쪽 클릭으로 닫기. 고치던 중이면 고치기도 끝낸다.
    Close,
    Handled,
    Pass,
}

fn run(app: &AppHandle, p: Press) {
    match p {
        Press::Act(a) => act(app, a),
        Press::Edit(a) => crate::slime_edit::run(app, a),
        Press::Begin(kind, view, i) => crate::slime_edit::begin(app, kind, view, i),
        Press::Finish(_) => crate::slime_edit::end(app),
        Press::Done => {
            let Some((home, view)) = with(|s| (s.home, s.tracker.view)) else { return };
            crate::slime_edit::end(app);
            with(|s| {
                let now = now();
                // 커서가 상자 밖의 단추 위에 있으므로 단축키로 연 상자처럼 잠시 둔다.
                s.tracker.hover = home.map(|t| Target { key: true, ..t });
                s.tracker.t_out = Some(now + DONE_HOLD);
                s.tracker.view = view;
                s.tracker.touch(now);
                (s.dirty, s.moving) = (true, true);
            });
        }
        Press::Close => {
            crate::slime_edit::end(app);
            with(|s| {
                s.held_at = f64::NEG_INFINITY;
                close_if_open(s);
                s.closed_at = now();
            });
        }
        Press::Handled | Press::Pass => {}
    }
}

fn act(app: &AppHandle, a: Action) {
    match a {
        Action::Glance => { with(|s| s.set_view(View::Glance, a)); }
        Action::Detail => { with(|s| s.set_view(View::Detail, a)); }
        Action::Simple => { with(|s| s.set_view(View::Simple, a)); }
        Action::Close => close(),
        Action::Settings => { close(); crate::windows::open(app, "settings"); }
        Action::Analytics => { close(); crate::windows::open(app, "analytics"); }
        Action::Refresh => { let app = app.clone(); std::thread::spawn(move || crate::refresh_all(&app)); }
        Action::Lines => crate::menu::toggle_lines(app),
        Action::ChartPrev | Action::ChartNext => {
            let st = crate::shared(app);
            let Ok(st) = st.lock() else { return };
            with(|s| s.turn_chart(&st, if a == Action::ChartNext { 1 } else { -1 }));
        }
    }
}

/// 키나 단추로 닫는다. 마우스가 가장자리를 떠났다 와야 다시 열린다.
pub fn close() {
    with(|s| {
        s.held_at = f64::NEG_INFINITY;
        let (t, ctx) = s.split();
        t.close_now(&ctx);
    });
}

fn cursor_position() -> Option<(f64, f64)> {
    #[cfg(debug_assertions)]
    if let Some(p) = script::position() { return Some(p); }
    um_platform::mouse::cursor_position()
}

fn mouse_down() -> bool {
    #[cfg(debug_assertions)]
    if let Some(h) = script::held() { return h; }
    keys::mouse_down()
}

/// 개발용: `UM_SLIME_SCRIPT="초:x,y[!] 초:x,y ..."`면 실제 마우스 대신 이 길을 따라간다(주 화면, 왼쪽 위 원점 pt, `!`는 클릭, `@`는 단축키, `~`는 다음 줄까지 누르고 있기).
#[cfg(debug_assertions)]
pub mod script {
    use super::*;
    use std::sync::OnceLock;
    use std::time::Duration;

    struct Step { t: f64, x: f64, y: f64, click: bool, right: bool, key: bool, hold: bool }
    static STEPS: OnceLock<Vec<Step>> = OnceLock::new();
    static START: OnceLock<f64> = OnceLock::new();

    pub fn start(app: &AppHandle) {
        let Ok(text) = std::env::var("UM_SLIME_SCRIPT") else { return };
        let steps = text.split_whitespace().filter_map(|s| {
            let (t, p) = s.split_once(':')?;
            let (click, right, key, hold) = (p.contains('!'), p.contains('^'), p.contains('@'), p.contains('~'));
            let (x, y) = p.trim_end_matches(['!', '^', '@', '~']).split_once(',')?;
            Some(Step { t: t.parse().ok()?, x: x.parse().ok()?, y: y.parse().ok()?, click, right, key, hold })
        }).collect();
        let _ = STEPS.set(steps);
        tracing::info!("시험 시작");
        let _ = START.set(now());
        // 개발용: UM_SLIME_EDIT=h|v|c면 그 배치의 편집을 켠 채 시작한다.
        if let Ok(k) = std::env::var("UM_SLIME_EDIT") {
            let h = app.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_secs(2));
                if k == "preview" {
                    let g = h.clone();
                    let _ = h.run_on_main_thread(move || super::preview(&g, Some(super::Place::T), true, false, None));
                    return;
                }
                let _ = crate::slime_edit::command(&h, serde_json::json!({ "cmd": "start", "kind": k }));
            });
        }
        let app = app.clone();
        std::thread::spawn(move || {
            let (mut done, mut last) = (0, 0);
            loop {
                std::thread::sleep(Duration::from_millis(16));
                let t = now() - START.get().unwrap();
                let steps = STEPS.get().unwrap();
                while done < steps.len() && steps[done].t <= t { done += 1; }
                let fire: Vec<(bool, bool, bool)> = steps[last..done].iter().filter(|s| s.click || s.right || s.key).map(|s| (s.click, s.right, s.key)).collect();
                last = done;
                let h = app.clone();
                let _ = app.run_on_main_thread(move || {
                    let Some((x, y)) = position() else { return };
                    // 로그인이 없는 시험 폴더에서도 선이 나오게 한다.
                    if std::env::var_os("UM_SLIME_SAMPLE").is_some() && let Ok(mut st) = crate::shared(&h).try_lock() {
                        for s in crate::slime_data::sample::snapshots(chrono::Utc::now()) { st.snapshots.entry(s.id.clone()).or_insert(s); }
                    }
                    crate::panels::mouse(&h, x, y, MouseKind::Move);
                    for (click, right, key) in fire {
                        if right { on_mouse(&h, x, y, MouseKind::RightDown); }
                        if click { tracing::info!("시험 클릭 {x},{y} 처리={}", on_mouse(&h, x, y, MouseKind::Down)); }
                        if key { toggle(&h); }
                    }
                });
            }
        });
    }

    /// 길을 따라가는 동안 들어온 실제 마우스인지.
    pub fn other(x: f64, y: f64) -> bool {
        position().is_some_and(|p| (p.0 - x).hypot(p.1 - y) > 30.0)
    }

    pub fn active() -> bool { START.get().is_some() }

    pub fn held() -> Option<bool> {
        let (steps, t) = (STEPS.get()?, now() - START.get()?);
        Some(steps.iter().rfind(|s| s.t <= t).is_some_and(|s| s.hold))
    }

    pub fn position() -> Option<(f64, f64)> {
        let (steps, t) = (STEPS.get()?, now() - START.get()?);
        let i = steps.iter().rposition(|s| s.t <= t)?;
        let (a, b) = (&steps[i], steps.get(i + 1).unwrap_or(&steps[i]));
        let k = if b.t > a.t { ((t - a.t) / (b.t - a.t)).clamp(0.0, 1.0) } else { 0.0 };
        static MAIN: OnceLock<Option<DisplayInfo>> = OnceLock::new();
        let main = MAIN.get_or_init(|| display::displays().into_iter().next()).as_ref()?;
        Some(main.to_global(a.x + (b.x - a.x) * k, a.y + (b.y - a.y) * k))
    }
}

/// 단조 증가 시각(초). 화면 주기 시각과 같은 시계다.
fn now() -> f64 { um_platform::slime::media_time() }

fn env_of(d: &DisplayInfo, cfg: &SlimeConfig, hot: [bool; 4]) -> Env {
    let (w, h) = (d.width_pt, d.height_pt);
    let windows = cfg!(windows);
    let bar = |side| d.taskbar.filter(|t| t.side == side).map_or(0.0, |t| t.thickness);
    // 작업 표시줄과 같은 색이면 그 뒤가 아니라 바로 위에서 자라 한 덩어리로 보이게 한다.
    let grow = windows && cfg.mat == Material::Bar && cfg.dock_way == DockWay::Behind;
    let task_h = if grow { bar(TaskbarSide::Bottom) } else { 0.0 };
    // Dock의 실제 폭은 추가 권한 없이 알 수 없어 변 전체를 Dock 자리로 본다.
    let dock = d.taskbar.filter(|t| t.thickness > 0.0 && task_h == 0.0).and_then(|t| Some(match t.side {
        TaskbarSide::Bottom => (Place::B, [0.0, h - t.thickness, w, h]),
        TaskbarSide::Left => (Place::L, [0.0, 0.0, t.thickness, h]),
        TaskbarSide::Right => (Place::R, [w - t.thickness, 0.0, w, h]),
        TaskbarSide::Top => return None,
    }));
    Env { w, h, menu_h: d.menu_h + bar(TaskbarSide::Top), task_h, windows, dock, notch: d.notch.map(|n| (n.width, n.height)), island: false, hot, off: [false; 8] }
}

/// 다른 화면과 맞닿은 변인지. 마우스가 멈추지 않는 변에서는 상자를 열지 않는다.
fn shared_edge(ds: &[DisplayInfo], d: &DisplayInfo, x: f64, y: f64) -> bool {
    let beyond = [(x < EDGE, -2.0, y), (d.width_pt - x < EDGE, d.width_pt + 2.0, y), (y < EDGE, x, -2.0), (d.height_pt - y < EDGE, x, d.height_pt + 2.0)];
    beyond.iter().filter(|b| b.0).any(|&(_, bx, by)| {
        let (gx, gy) = d.to_global(bx, by);
        ds.iter().any(|o| o.id != d.id && o.to_local(gx, gy).is_some())
    })
}

/// 창 목록과 같은 좌표의 화면 자리(x, y, 폭, 높이).
pub fn screen_rect(ds: &[DisplayInfo], d: &DisplayInfo) -> [f64; 4] {
    let primary = ds.first().map_or(d.height_pt, |p| p.height_pt);
    let (x, y) = d.to_global(0.0, 0.0);
    if cfg!(windows) { return [x, y, d.width_pt * d.scale, d.height_pt * d.scale]; }
    [x, primary - y, d.width_pt, d.height_pt]
}

/// 다른 화면과 이어져 마우스가 멈추지 않는 자리. 일부만 이어진 변은 나머지에서 열리므로 넣지 않는다.
pub fn joined(ds: &[DisplayInfo], d: &DisplayInfo, corner: f64) -> Vec<Place> {
    let (w, h, c) = (d.width_pt, d.height_pt, corner);
    let all = |from: (f64, f64), to: (f64, f64)| (1..20).all(|i| {
        let t = i as f64 / 20.0;
        shared_edge(ds, d, from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t)
    });
    let (r, b) = (w - 0.5, h - 0.5);
    Place::EDGES.into_iter().filter(|p| match p {
        Place::T => all((c, 0.0), (w - c, 0.0)),
        Place::B => all((c, b), (w - c, b)),
        Place::L => all((0.0, c), (0.0, h - c)),
        Place::R => all((r, c), (r, h - c)),
        _ => {
            let (x, y) = (if p.right() { r } else { 0.0 }, if p.bottom() { b } else { 0.0 });
            let (ix, iy) = (if p.right() { w - c } else { c }, if p.bottom() { h - c } else { c });
            all((x, y), (ix, y)) && all((x, y), (x, iy))
        }
    }).collect()
}

impl Slime {
    fn split(&mut self) -> (&mut Tracker, Ctx<'_>) {
        let Slime { tracker, env, cfg, layouts, detail_rows, simple, .. } = self;
        let view = tracker.view;
        (tracker, Ctx { env, cfg, layouts, view, detail_rows, simple: *simple })
    }

    fn ctx(&self) -> Ctx<'_> {
        Ctx { env: &self.env, cfg: &self.cfg, layouts: &self.layouts, view: self.tracker.view, detail_rows: &self.detail_rows, simple: self.simple }
    }

    fn screen_of(&self, x: f64, y: f64) -> Option<(&DisplayInfo, f64, f64)> {
        // 화면 맨 위·오른쪽 끝에서는 커서 좌표가 화면 크기와 같게 나오므로 살짝 안쪽으로 본다.
        [(0.0, 0.0), (0.0, -0.5), (-0.5, 0.0), (-0.5, -0.5), (0.0, 0.5), (-0.5, 0.5)].iter()
            .find_map(|(dx, dy)| self.displays.iter().find_map(|d| d.to_local(x + dx, y + dy).map(|(lx, ly)| (d, lx, ly))))
    }

    /// 이 화면에서 마우스로 열지 않기로 한 자리.
    fn off_at(&self, d: &DisplayInfo) -> [bool; 8] {
        self.cfg.off_at(&d.id, &self.displays.iter().map(|d| (d.id.as_str(), d.is_primary)).collect::<Vec<_>>())
    }

    fn at_edge(&self, x: f64, y: f64) -> bool {
        self.screen_of(x, y).is_some_and(|(d, lx, ly)| {
            // 한 곳에서만 열면 그 둘레에 닿았을 때만 깨어난다.
            if self.cfg.tap_at == TapAt::Spot {
                let env = env_of(d, &self.cfg, [false; 4]);
                if (Ctx { env: &env, ..self.ctx() }).zone_at(lx, ly, false).is_none() { return false; }
            }
            (lx < EDGE || ly < EDGE || d.width_pt - lx < EDGE || d.height_pt - ly < EDGE) && !shared_edge(&self.displays, d, lx, ly)
                && self.off_at(d) != [true; 8]
        })
    }

    /// 자료와 설정을 앱 상태에서 다시 읽는다.
    fn load(&mut self, st: &AppState) {
        self.cfg = st.slime.clone();
        self.fill = st.main.bar_fill_mode;
        let data = crate::slime_data::build(&self.app, st, &self.views);
        self.detail_rows = data.detail_ais().iter().map(|a| a.items.len()).collect();
        self.simple = data.simple_ais().len();
        self.layouts = edit::snug(crate::slime_edit::current(st));
        if let Some(d) = &self.display { self.env = Env { off: self.off_at(d), ..env_of(d, &self.cfg, hot_corners(st)) }; }
        self.data = Some(data);
        self.tracker.base = self.cfg.open_view.into();
        // 닫혀 있을 때만 바꾼다. 열린 상자의 화면과 편집 중인 배치는 그대로 둔다.
        self.rest_view();
        self.revision += 1;
    }

    /// 마우스로 연 상자가 아니면 처음 보일 내용이나 미리 볼 보기로 둔다.
    fn rest_view(&mut self) {
        if self.tracker.hover.is_none() && self.edit.is_none() { self.tracker.view = self.preview.as_ref().filter(|_| self.held()).and_then(|p| p.view).unwrap_or(self.tracker.base); }
    }

    /// 커서가 있는 화면에서 깨어난다. 열 수 없는 상황이면 false.
    fn wake(&mut self, st: &AppState, x: f64, y: f64) -> bool {
        let Some((d, _, _)) = self.screen_of(x, y) else { return false };
        let d = d.clone();
        if !st.slime.box_on() { return false; }
        self.scene = scene::scene(self.global_rect(&d));
        self.scene_at = now();
        if st.slime.full && self.scene.full_screen && !self.held() { return false; }
        self.dark = um_platform::system_dark();
        self.reduce = reduce_flags();
        self.win.place(d.strip_frame(0.0, 0.0, d.width_pt, d.height_pt), d.scale);
        self.display = Some(d);
        self.load(st);
        self.motion = Motion::default();
        self.shown = (Phase::Closed, None);
        self.painted.clear();
        self.last_tick = 0.0;
        self.tap_look = false;
        self.apply_look();
        let app = self.app.clone();
        self.ticker = Ticker::start(x, y, move |t| {
            if let Some(Some(p)) = with(|s| { s.tick(t); s.commit.take() }) { run(&app, p); }
        });
        self.ticker.is_some()
    }

    /// 설정 창이 상자를 보여 주는 중인지. 창이 가려지면 웹뷰의 타이머가 멈추므로 시간은 여기서 잰다.
    fn held(&self) -> bool {
        (self.preview.is_some() || self.edit.is_some()) && (self.drag.is_some() || now() - self.held_at < EDIT_HOLD)
    }

    /// 설정 창이 보여 주는 상자가 떠 있는지(마우스로 연 상자와 배치 편집은 아님).
    fn previewing(&self) -> bool {
        self.edit.is_none() && self.shown.0 == Phase::Open && self.tracker.hover.is_none() && self.held()
    }

    /// 커서(설정 창을 쓰는 중)가 있는 화면에서 미리보기로 깨어난다.
    fn wake_preview(&mut self, st: &AppState) {
        if let Some((x, y)) = cursor_position() { self.wake(st, x, y); }
    }

    /// 미리보기 자리. 쓰지 않는 자리를 달라고 하면 쓰는 자리 중 첫 곳.
    fn preview_layout(&self) -> Option<Layout> {
        if !self.cfg.box_on() || !self.held() || self.edit.is_none() && self.preview.as_ref().is_some_and(|p| p.tap) { return None; }
        let places = &self.cfg.places;
        let order: Vec<Place> = match self.edit {
            // 편집할 종류의 자리. 켜 둔 자리를 먼저 쓰고, 다 꺼져 있어도 편집은 된다.
            Some((k, ..)) => {
                let of = |on: bool| [Place::T, Place::B, Place::L, Place::R, Place::Tl, Place::Tr, Place::Bl, Place::Br].into_iter()
                    .filter(move |p| p.kind() == k && places.contains(p) == on);
                of(true).chain(of(false)).collect()
            }
            None => std::iter::once(self.preview.as_ref()?.place).filter(|p| places.contains(p)).chain(places.iter().copied()).collect(),
        };
        let ctx = self.ctx();
        // 뜬 상자에서 고치면 그 자리에 그대로 둔다.
        if let Some(l) = self.edit.and(self.home.as_ref()).and_then(|t| ctx.solve(t, false).ok()) { return Some(l); }
        // 열리는 자리를 하나로 정했으면 그 자리에 보인다.
        if self.edit.is_none() && self.preview.as_ref().is_some_and(|p| p.avoid.is_some()) && (self.cfg.pos_mode == PosMode::Spot || self.cfg.tap_at == TapAt::Spot)
            && let Ok(l) = ctx.solve(&ctx.landing(ctx.spot(Place::T, 50.0)), false) { return Some(l); }
        let mut spots = order.into_iter().filter_map(|p| {
            let mut t = ctx.aim(p, false)?;
            t.free = self.cfg.pos_mode != PosMode::Fixed;
            ctx.solve(&t, false).ok()
        });
        let avoid = self.preview.as_ref().filter(|_| self.edit.is_none()).and_then(|p| p.avoid).zip(self.display.as_ref());
        let Some((w, d)) = avoid else { return spots.next() };
        let g = self.global_rect(d);
        let k = g[2] / d.width_pt;
        let hidden = |l: &Layout| [l.a, l.b].iter().map(|r| {
            let side = |a: f64, b: f64, c: f64, d: f64| (b.min(d) - a.max(c)).max(0.0);
            side(r[0] * k, r[2] * k, w[0] - g[0], w[2] - g[0]) * side(r[1] * k, r[3] * k, w[1] - g[1], w[3] - g[1])
        }).sum::<f64>();
        spots.min_by(|a, b| hidden(a).total_cmp(&hidden(b)))
    }

    /// 이 보기의 AI 칸들. 한눈에 보기에는 없다.
    fn parts(&self, l: &Layout) -> Vec<Item> {
        let Some(d) = &self.data else { return vec![] };
        let (ais, cols) = if self.tracker.view == View::Simple { (d.simple_ais(), self.cfg.simple_view.cols) } else { (d.detail_ais(), self.cfg.detail_view.cols) };
        let ais: Vec<_> = ais.iter().map(|a| (a.id.clone(), a.items.len())).collect();
        l.items.iter().flat_map(|i| um_core::slime::layout::parts(i, &ais, cols)).collect()
    }

    /// 간단히·자세히를 고치는 동안에는 한 덩어리를 AI 칸으로 바꿔 놓는다.
    fn apart(&self, mut l: Layout) -> Layout {
        let parts = if self.edit.is_some() { self.parts(&l) } else { vec![] };
        if !parts.is_empty() {
            l.items.retain(|i| !matches!(i.kind, ItemKind::Detail | ItemKind::Simple));
            l.items.extend(parts);
        }
        l
    }

    /// 여는 버튼 미리보기. 한 곳에서만 나오면 그 자리, 아니면 켜 둔 첫 자리.
    fn preview_tap(&self) -> Option<(Target, Layout)> {
        let place = self.preview.as_ref().filter(|p| p.tap && self.edit.is_none() && self.held())?.place;
        if !self.cfg.box_on() || self.cfg.open == Open::Off { return None; }
        let ctx = self.ctx();
        let places = &self.cfg.places;
        let order = std::iter::once(place).filter(|p| places.contains(p)).chain(places.iter().copied());
        ctx.button().into_iter().chain(order.filter_map(|p| Some(Target { free: self.cfg.pos_mode != PosMode::Fixed, ..ctx.aim(p, false)? })))
            .find_map(|t| Some((t, ctx.solve(&t, false).ok()?)))
    }

    /// 창 목록과 같은 좌표(주 화면 왼쪽 위 원점. 맥은 pt, Windows는 물리 픽셀).
    fn global_rect(&self, d: &DisplayInfo) -> [f64; 4] { screen_rect(&self.displays, d) }

    /// 한 틀.
    fn tick(&mut self, t: f64) {
        let dt = if self.last_tick > 0.0 { (t - self.last_tick).clamp(0.0, 0.033) } else { 1.0 / 60.0 };
        self.last_tick = t;
        let now = now();
        if now - self.scene_at > SCENE_EVERY && let Some(d) = &self.display {
            self.scene = scene::scene(self.global_rect(d));
            self.scene_at = now;
        }
        self.tracker.blocked = self.scene.menu_open || crate::panels::menu_tracking();

        let cursor = cursor_position().and_then(|(x, y)| {
            let (d, lx, ly) = self.screen_of(x, y)?;
            (Some(&d.id) == self.display.as_ref().map(|d| &d.id)).then(|| (lx, ly, shared_edge(&self.displays, d, lx, ly)))
        });
        let at = cursor.map(|c| (c.0, c.1));
        self.hold_on(at, now);
        if self.home.is_some() && self.edit.is_some() && !self.held() { self.commit = Some(Press::Finish(true)); }
        let (alt, ctrl, meta, shift) = keys::modifiers();
        let close_delay = self.cfg.close_delay;
        let open = self.shown.0 == Phase::Open;
        let cursor = cursor.filter(|_| self.edit.is_none());
        let (tracker, ctx) = self.split();
        match cursor {
            Some((x, y, edge)) if open || !edge => tracker.pointer(&ctx, x, y, mouse_down(), Mods { alt, ctrl, meta, shift }, now),
            _ => tracker.leave(now, close_delay),
        }
        tracker.tick(&ctx, now);
        let near = cursor.is_some_and(|(x, y, _)| ctx.zone_at(x, y, false).is_some());
        self.settle(at);
        self.drag_to(at);

        let (phase, visible) = (self.shown.0, matches!(self.shown.0, Phase::Open | Phase::Toast));
        if self.moving {
            let l = self.shown.1.clone().or_else(|| self.tracker.last.as_ref().map(|l| l.1.clone()));
            let k = l.as_ref().map(|l| l.k);
            // 시안의 "여는 중" 판정은 내용이 보이는 단계(목표 O=1)다.
            self.moving = self.motion.step(dt, visible, k == Some(Kind::V), k == Some(Kind::C), self.cfg.bounce, self.reduce.0) || visible && self.unpainted;
            if let Some(l) = &l { self.present(l, phase, visible); }
        }
        if phase == Phase::Closed && !self.moving { self.rest_view(); }
        // 다 가라앉았고 기다리는 것도 없으면 잠든다. 키를 기다리는 중이면 가장자리에 있는 동안 깨어 있는다.
        let waiting = self.held() && self.cfg.box_on() || self.tracker.hover.is_some() || self.tracker.peek.is_some() || self.tracker.next_deadline().is_some();
        if phase == Phase::Closed && !self.moving && !waiting && !(near && (self.cfg.open == Open::Mod || self.tracker.mute)) { self.sleep(); }
    }

    /// 상태를 화면 목표로 옮긴다. 자리가 바뀌었을 때만 용수철과 항목 그림을 고친다.
    fn settle(&mut self, cursor: Option<(f64, f64)>) {
        let hover = cursor.and_then(|(x, y)| self.hit(x, y)).filter(|h| self.edit.is_none() || h.key == DONE);
        if hover != self.hover { (self.hover, self.hover_at) = (hover, now()); self.moving = true; }
        let (tracker, ctx) = self.split();
        let (mut phase, mut layout) = tracker.want(&ctx);
        let on = cursor.is_some_and(|(x, y)| tracker.interactive_at(x, y) || (ctx.cfg.open == Open::Click && tracker.near_bump(&ctx, x, y)));
        let mut peek = tracker.peek;
        if self.edit.is_none() { self.win.set_interactive(on); }
        // 마우스로 연 상자가 막 닫혔으면 미리 볼 보기로 바꾼 뒤 크기를 잰다.
        if phase == Phase::Closed && self.held() { self.rest_view(); }
        if phase == Phase::Closed && let Some((t, l)) = self.preview_tap() {
            self.tracker.last = Some((Phase::Closed, l.clone()));
            self.win.set_interactive(false);
            (phase, layout, peek) = (Phase::Peek, Some(l), Some(t));
        } else if phase == Phase::Closed && let Some(l) = self.preview_layout().map(|l| self.apart(l)) {
            // Closed로 적어 두면 클릭은 뒤로 흐르고, 가라앉을 때 쓸 모양은 남는다.
            self.tracker.last = Some((Phase::Closed, l.clone()));
            if self.edit.is_some() {
                let on = self.drag.is_some() || cursor.is_some_and(|(x, y)| on_box(&l, x, y) || self.on_done(&l, x, y));
                // 상자 위에서 움직이는 동안만 늘린다. 마우스를 세워 두면 가라앉는다.
                if on && cursor != self.edit_cursor { self.held_at = now(); }
                self.edit_cursor = cursor;
                self.win.set_interactive(on);
            } else {
                self.win.set_interactive(cursor.is_some_and(|(x, y)| on_box(&l, x, y)));
            }
            (phase, layout) = (Phase::Open, Some(l));
        } else if self.edit.is_some() {
            self.win.set_interactive(false);
        }
        let changed = (phase, &layout) != (self.shown.0, &self.shown.1) || std::mem::take(&mut self.dirty);
        if changed || phase == Phase::Peek {
            let ctx = Ctx { env: &self.env, cfg: &self.cfg, layouts: &self.layouts, view: self.tracker.view, detail_rows: &self.detail_rows, simple: self.simple };
            self.motion.retarget(&ctx, phase, layout.as_ref(), peek.as_ref());
            self.moving = true;
        }
        if changed {
            if let Some(l) = &layout {
                let behind = self.env.dock.is_some_and(|(p, _)| match p { Place::B => l.p.bottom(), Place::L => l.p.left(), _ => l.p.right() })
                    && self.cfg.dock_way == DockWay::Behind && !self.cfg.floats();
                // 눌러서 여는 버튼은 Dock과 메뉴바보다 위에 둔다. 아래에 두면 그 자리의 Dock 앱이나 메뉴도 함께 눌린다.
                let tap = phase == Phase::Peek && self.cfg.open == Open::Click;
                self.want_under = (behind && !tap, self.cfg.menu_way == MenuWay::Behind && !self.cfg.floats() && l.p.top() && !tap);
            }
            if self.shown.0 == Phase::Closed && phase != Phase::Closed { self.win.show(); }
            let menu = self.under_menu();
            self.shown = (phase, layout);
            // 메뉴 글자 뒤에 놓일 때와 아닐 때 색이 다를 수 있다. 가라앉는 동안에는 그대로 둔다.
            let tap = phase == Phase::Peek && self.cfg.tap_rgb().is_some();
            if phase != Phase::Closed && (menu != self.under_menu() || tap != self.tap_look) { self.tap_look = tap; self.painted.clear(); self.apply_look(); }
        }
        // 다른 변으로 넘어가는 동안에는 뒤에 있던 상자를 그대로 둔다. 바로 올리면 아직 Dock에 걸친 상자가 앞으로 튀어나온다.
        let hold = self.motion.turning();
        let under = (self.want_under.0 || hold && self.under.0, self.want_under.1 || hold && self.under.1);
        if under != self.under { self.under = under; self.win.set_under(under.0, under.1); }
        self.sync_close_keys();
        // 버튼과, 작업 표시줄 위로 겹친 상자의 클릭이 작업 표시줄의 프로그램에 함께 들어가지 않게 한다.
        let on_dock = |(x, y): (f64, f64)| self.env.dock.is_some_and(|(_, d)| x >= d[0] && y >= d[1] && x <= d[2] && y <= d[3]);
        let grab = cursor.filter(|c| on && self.edit.is_none() && under == (false, false) && (self.shown.0 == Phase::Peek || on_dock(*c)));
        self.win.set_grab(grab);
        let catch = (self.shown.0 == Phase::Peek && on).then_some(cursor).flatten();
        self.win.set_catch(catch.map(|(x, y)| [x - 6.0, y - 6.0, x + 6.0, y + 6.0]));
        if self.shown.0 == Phase::Peek { self.paint_tap(); }
        let tip = self.tip_now();
        if tip != self.tip { self.tip = tip; self.moving = true; }
        if (self.moving || self.drag.is_some()) && matches!(self.shown.0, Phase::Open | Phase::Toast) { self.paint_items(); }
    }

    /// 메뉴바 글자가 상자 위에 놓이는 자리인지.
    fn under_menu(&self) -> bool {
        self.cfg.menu_way == MenuWay::Behind && !self.cfg.floats() && self.shown.1.as_ref().is_some_and(|l| l.p.top())
    }

    fn look(&self) -> Look {
        // 직접 고른 바탕색에서는 그 색 위에서 읽히는 글자를 쓴다.
        if self.tap_look && let Some(c) = self.cfg.tap_rgb() { return if pale(c) { Look::Light } else { Look::Solid }; }
        if let Some(c) = self.cfg.box_rgb() { return if pale(c) { Look::Light } else { Look::Glass }; }
        let light = || self.strip.as_ref().and_then(|s| s.1.as_ref()).map_or(!self.dark, Strip::light);
        // 메뉴 글자색은 맥이 배경 그림에 맞춰 정하므로, 그 글자가 읽히는 쪽으로 상자 색을 맞춘다.
        if self.under_menu() {
            return match (light(), self.cfg.mat) {
                (true, _) => Look::Light,
                (false, Material::Glass | Material::Bar) if !self.reduce.1 => Look::Glass,
                _ => Look::Solid,
            };
        }
        match self.cfg.mat {
            Material::Bar => if light() { Look::Light } else { Look::Glass },
            Material::Glass if !self.reduce.1 => {
                let dark = match self.cfg.tone { Tone::Auto => self.dark, Tone::Dark => true, Tone::Light => false };
                if dark { Look::Glass } else { Look::Light }
            }
            _ => Look::Solid,
        }
    }

    fn apply_look(&mut self) {
        let soft = self.cfg.blur && !self.reduce.1;
        let blur = |on: bool, dark| if on && soft { Backdrop::Blur { dark } } else { Backdrop::None };
        if self.tap_look && let Some([r, g, b]) = self.cfg.tap_rgb() {
            let back = blur(self.cfg.tap_clear > 0.0, !pale([r, g, b]));
            return self.win.set_look([r, g, b, 1.0 - self.cfg.tap_clear / 100.0], back, false);
        }
        if self.cfg.mat == Material::Bar || self.under_menu() { self.read_strip(); }
        let k = 1.0 - self.cfg.clear / 100.0;
        let look = self.look();
        // 맥 유리는 색을 옅게만 깔고 글자는 둘레 그림자로 읽히게 한다(`SlimeWindow::set_look`). 투명도가 끝(60)이면 어두운 유리는 덧칠이 없어 독과 같고, 밝은 유리는 검은 글자가 읽히게 흰색을 남긴다. 옛 맥의 흐림에는 더 짙게 깐다.
        let glass = glass_supported();
        let pale_glass = 1.0 - self.cfg.clear / 60.0;
        let (dark, light) = if glass { (0.16 * pale_glass, 0.3 + 0.12 * pale_glass) } else { (0.4 * k, 0.5 * k) };
        let own = self.cfg.box_rgb();
        let (fill, back, rim) = match (self.cfg.mat, look) {
            // 유리에 고른 색을 물들인다. 투명도 0%면 고른 색 그대로이고, 검은 글자를 쓰는 밝은 색은 끝까지 올려도 더 짙게 남긴다.
            (Material::Glass, _) if !self.reduce.1 && let Some([r, g, b]) = own => {
                let low = if look == Look::Light { 0.6 } else { 0.4 };
                ([r, g, b, low + (1.0 - low) * pale_glass], Backdrop::Glass { dark: look != Look::Light }, !glass)
            }
            _ if let Some([r, g, b]) = own => ([r, g, b, k], blur(self.cfg.clear > 0.0, look != Look::Light), false),
            // 뒤의 실제 화면이 비치는 유리에 메뉴바의 평균색만 물들인다. Windows는 작업 표시줄에서 읽은 색 그대로 채운다.
            (Material::Bar, _) => {
                let dark = look != Look::Light;
                let [r, g, b] = self.strip.as_ref().and_then(|s| s.1.as_ref()).map_or([if dark { 0.1 } else { 0.95 }; 3], Strip::mean);
                let a = if self.reduce.1 || cfg!(windows) { 1.0 } else if glass { 0.25 + 0.2 * pale_glass } else { 0.6 * k };
                ([r, g, b, a], if self.reduce.1 { Backdrop::None } else { Backdrop::Glass { dark } }, false)
            }
            (_, Look::Glass) => ([16.0 / 255.0, 18.0 / 255.0, 24.0 / 255.0, dark], Backdrop::Glass { dark: true }, !glass),
            (Material::Glass, Look::Light) if !self.reduce.1 => ([250.0 / 255.0, 251.0 / 255.0, 253.0 / 255.0, light], Backdrop::Glass { dark: false }, !glass),
            _ => {
                let dark = look != Look::Light;
                let c = if dark { 0.0 } else { 0.97 };
                ([c, c, c, k], blur(self.cfg.clear > 0.0, dark), false)
            }
        };
        self.win.set_look(fill, back, rim);
        self.win.set_glow(self.cfg.glow / 100.0, self.cfg.glow_w);
    }

    fn read_strip(&mut self) {
        let Some(d) = &self.display else { return };
        let (x, y) = d.to_global(d.width_pt / 2.0, d.height_pt / 2.0);
        let Some((path, dark)) = wallpaper::source(x, y) else { return };
        let src = (path, dark, d.id.clone());
        if self.strip.as_ref().is_some_and(|s| s.0 == src) { return; }
        let strip = wallpaper::strip(&src.0, src.1, d.width_pt, d.height_pt, d.menu_h.max(24.0));
        self.strip = Some((src, strip));
    }

    fn paint(&self) -> Paint<'_> {
        Paint {
            cfg: &self.cfg, words: self.data.as_ref().map_or(&draw::NO_WORDS, |d| &d.words), fill: self.fill, look: self.look(), view: self.tracker.view,
            edit: self.edit.map(|(_, _, sel)| EditPaint {
                selected: sel.and_then(|i| self.shown.1.as_ref()?.items.iter().find(|w| index(w) == Some(i)).map(|w| w.key())),
                dragging: self.drag.as_ref().map(|d| d.key.clone()),
            }),
            chart_nav: self.data.as_ref().is_some_and(|d| d.ais.len() > 1),
            hover: self.hover.clone(), wide_tools: self.cfg.header && self.shown.1.as_ref().is_some_and(|l| l.items.iter().any(|i| i.kind == ItemKind::Header && i.w >= 84.0)),
            head: self.shown.1.as_ref().map_or((f64::INFINITY, false), |l| self.head(l)),
        }
    }

    /// 자료나 설정이 바뀌었으면 색을 다시 입히고 그림을 모두 새로 그리게 한다.
    fn renew(&mut self) {
        if self.painted.get("").is_some_and(|r| *r == self.revision.to_string()) { return; }
        self.painted.clear();
        self.painted.insert(String::new(), self.revision.to_string());
        self.tap_look = self.shown.0 == Phase::Peek && self.cfg.tap_rgb().is_some();
        self.apply_look();
    }

    /// 모습이 바뀐 항목만 다시 그린다.
    fn paint_items(&mut self) {
        self.unpainted = self.motion.swapping();
        if self.unpainted { return; }
        let (Some(l), Some(scale)) = (self.shown.1.clone(), self.display.as_ref().map(|d| d.scale)) else { return };
        self.renew();
        // 한 틀에 몰아 그리면 넘어가는 움직임이 끊긴다.
        let (start, spread) = (now(), self.motion.hidden() || self.motion.content_alpha(&l, true) <= 0.0);
        for i in &l.items {
            if spread && now() - start > PAINT_SLICE { self.unpainted = true; return; }
            let key = i.key();
            let hover = self.hover.as_ref().filter(|h| h.key == key);
            let dragging = self.drag.as_ref().is_some_and(|d| d.key == key);
            let sig = format!("{:?}{}x{}{:?}{}{:?}{hover:?}{dragging}{}", i.kind, i.w, i.h, (i.cw, i.ch), l.s, self.tracker.view, l.p.right());
            if self.painted.get(&key) == Some(&sig) && self.win.has_item(&key) { continue; }
            let Some(data) = &self.data else { return };
            let s = scale * l.s;
            let pm = draw::render_item(i, data, &self.paint(), s as f32);
            if let Err(e) = self.win.set_item(&key, pm.data(), pm.width(), pm.height(), scale) { tracing::warn!("상자 항목 그리기 실패: {e}"); }
            self.win.set_z(&key, if dragging { 2.0 } else { 0.0 });
            self.painted.insert(key, sig);
        }
        self.motion.painted();
        let drop = self.drag.as_ref().and_then(|d| d.drop);
        if let Some((_, _, w, h, ok)) = drop {
            let sig = format!("{w}x{h}{ok}{}", l.s);
            if self.painted.get(DROP) != Some(&sig) || !self.win.has_item(DROP) {
                let pm = draw::render_drop(w, h, ok, self.look(), (scale * l.s) as f32);
                if let Err(e) = self.win.set_item(DROP, pm.data(), pm.width(), pm.height(), scale) { tracing::warn!("놓을 자리 그리기 실패: {e}"); }
                self.win.set_z(DROP, 1.0);
                self.painted.insert(DROP.into(), sig);
            }
        }
        let close = self.close_at(&l).is_some();
        if close {
            let hover = self.hover.as_ref().is_some_and(|h| h.key == CLOSE);
            let sig = hover.to_string();
            if self.painted.get(CLOSE) != Some(&sig) || !self.win.has_item(CLOSE) {
                let pm = draw::render_close(hover, self.look(), scale as f32);
                if let Err(e) = self.win.set_item(CLOSE, pm.data(), pm.width(), pm.height(), scale) { tracing::warn!("닫기 단추 그리기 실패: {e}"); }
                self.win.set_z(CLOSE, 3.0);
                self.painted.insert(CLOSE.into(), sig);
            }
        }
        let done = self.done_at(&l).is_some();
        if done && let Some(data) = &self.data {
            let hover = self.hover.as_ref().is_some_and(|h| h.key == DONE);
            let sig = hover.to_string();
            if self.painted.get(DONE) != Some(&sig) || !self.win.has_item(DONE) {
                let pm = draw::render_done(&data.words, hover, scale as f32);
                if let Err(e) = self.win.set_item(DONE, pm.data(), pm.width(), pm.height(), scale) { tracing::warn!("편집 닫기 단추 그리기 실패: {e}"); }
                self.win.set_z(DONE, 3.0);
                self.painted.insert(DONE.into(), sig);
            }
        }
        if let Some((s, _)) = &self.tip {
            let sig = format!("{s}{:?}", self.look());
            if self.painted.get(TIP) != Some(&sig) || !self.win.has_item(TIP) {
                let pm = draw::render_tip(s, self.look(), scale as f32);
                if let Err(e) = self.win.set_item(TIP, pm.data(), pm.width(), pm.height(), scale) { tracing::warn!("이름표 그리기 실패: {e}"); }
                self.win.set_z(TIP, 4.0);
                self.painted.insert(TIP.into(), sig);
            }
        }
        let tip = self.tip.is_some();
        self.win.retain_items(|k| k == DONE && done || k == TIP && tip || k == DROP && drop.is_some() || k == CLOSE && close || l.items.iter().any(|i| i.key() == k));
    }

    /// 버튼 안에 그릴 그림. 얇은 버튼에는 자리가 없고, 화살표는 그 자체가 그림이다.
    fn tap_mark(&self) -> Option<draw::TapArt> {
        if self.cfg.open != Open::Click { return None; }
        match (self.cfg.tap_shape, self.cfg.tap_mark) {
            (TapShape::Thin | TapShape::Arrow, _) | (_, TapMark::None) => None,
            (_, TapMark::Arrow) => Some(draw::TapArt::Arrow),
            (_, TapMark::Dots) => Some(draw::TapArt::Dots),
        }
    }

    fn paint_tap(&mut self) {
        self.renew();
        let (Some(art), Some((_, dir)), Some(scale)) = (self.tap_mark(), self.motion.tap_mark(), self.display.as_ref().map(|d| d.scale)) else { return };
        let sig = format!("{art:?}{dir:?}{}{:?}", self.cfg.tap_size, self.look());
        if self.painted.get(TAP) == Some(&sig) && self.win.has_item(TAP) { return; }
        let pm = draw::render_tap(art, dir, self.look(), (scale * self.cfg.tap_size / 100.0) as f32);
        if let Err(e) = self.win.set_item(TAP, pm.data(), pm.width(), pm.height(), scale) { tracing::warn!("버튼 그림 그리기 실패: {e}"); }
        self.painted.insert(TAP.into(), sig);
    }

    fn present(&self, l: &Layout, phase: Phase, visible: bool) {
        let ctx = self.ctx();
        let mut outline = self.motion.outline(&ctx, l, phase, self.reduce.0);
        let done = self.done_at(l);
        outline.extend(done.map(pill));
        let rim = if self.cfg.mat == Material::Glass { motion::rim(&outline, ctx.work()) } else { vec![] };
        // 이름표는 상자 밖으로 나갈 수 있어 그 자리도 윤곽에 넣는다. 도는 방향이 다르면 겹친 곳이 비므로 상자에 맞춘다.
        if let Some((_, r)) = &self.tip {
            let mut p = pill(*r);
            if outline.first().is_some_and(|o| turn(o) != turn(&p)) { p.reverse(); }
            outline.push(p);
        }
        let mut items: Vec<(&str, f64, f64)> = self.motion.items.iter().map(|(k, q)| (k.as_str(), q.0.x, q.1.x)).collect();
        items.extend(self.drag.as_ref().and_then(|d| d.drop).map(|d| (DROP, d.0, d.1)));
        items.extend(self.close_at(l).map(|(x, y)| (CLOSE, x, y)));
        items.extend(done.map(|r| (DONE, r[0], r[1])));
        items.extend(self.tip.as_ref().map(|(_, r)| (TIP, r[0], r[1])));
        let mut alpha = self.motion.content_alpha(l, visible);
        // 버튼은 열리지 않고 물러날 때까지 그림을 달고 있는다.
        if let Some(((x, y), _)) = self.motion.tap_mark().filter(|_| self.tap_mark().is_some()) {
            let half = draw::TAP_ART * self.cfg.tap_size / 200.0;
            items = vec![(TAP, x - half, y - half)];
            alpha = 1.0;
        }
        self.win.frame(&outline, &rim, ctx.work(), alpha, &items);
    }

    /// 마우스를 올려 둔 아이콘 단추의 이름표. 단추 아래에 두되, 두 줄 단추의 윗줄은 아랫줄을 가리지 않게 위에 둔다.
    fn tip_now(&self) -> Option<(String, [f64; 4])> {
        let h = self.hover.as_ref().filter(|_| self.edit.is_none() && self.hold.is_none() && now() - self.hover_at >= TIP_WAIT)?;
        let l = self.shown.1.as_ref().filter(|_| self.shown.0 == Phase::Open && !self.motion.turning())?;
        let action = h.action?;
        let mut up = false;
        let r = if h.key == CLOSE {
            let (x, y) = self.close_at(l)?;
            [x, y, draw::CLOSE, draw::CLOSE]
        } else {
            let i = l.items.iter().find(|i| i.key() == h.key)?;
            let r = draw::icon_button(i, &self.paint(), action)?;
            up = matches!(i.kind, ItemKind::Widget { t: um_core::slime::config::Widget::Tools, .. }) && r[1] + r[3] / 2.0 < i.h / 2.0;
            [l.ox + (i.x + r[0]) * l.s, l.oy + (i.y + r[1]) * l.s, r[2] * l.s, r[3] * l.s]
        };
        let s = self.data.as_ref()?.words.action(action).to_string();
        let at = tip_at(r, draw::tip_size(&s), self.ctx().work(), up);
        Some((s, at))
    }

    /// 머리줄이 없는 상자의 닫기 단추 자리(왼쪽 위). 화면 끝에서 먼 모퉁이에 둔다.
    fn close_at(&self, l: &Layout) -> Option<(f64, f64)> {
        if self.held() || l.items.iter().any(|i| matches!(i.kind, ItemKind::Header | ItemKind::Toast)) { return None; }
        let (near, far) = (4.0, draw::CLOSE + 4.0);
        Some((if l.p.right() { l.a[0] + near } else { l.a[2] - far }, if l.p.top() { l.a[3] - far } else { l.a[1] + near }))
    }

    /// 편집 닫기 단추 자리. 뜬 상자를 고치는 동안에만 있고, 정보와 손잡이를 가리지 않게 상자 바깥에 둔다.
    fn done_at(&self, l: &Layout) -> Option<[f64; 4]> {
        if self.edit.is_none() || self.home.is_none() { return None; }
        let (w, h) = draw::done_size(self.data.as_ref().map_or(&draw::NO_WORDS, |d| &d.words));
        let work = self.ctx().work();
        // ㄱ자 상자는 세로 팔 끝에 붙인다.
        let arm = if l.a[3] - l.a[1] > l.b[3] - l.b[1] { l.a } else { l.b };
        let (top, bottom) = (l.a[1].min(l.b[1]), l.a[3].max(l.b[3]));
        let (left, right) = (l.a[0].min(l.b[0]), l.a[2].max(l.b[2]));
        let x = ((arm[0] + arm[2] - w) / 2.0).clamp(work[0] + DONE_GAP, work[2] - DONE_GAP - w);
        let below = [x, bottom + DONE_GAP, x + w, bottom + DONE_GAP + h];
        let above = [x, top - DONE_GAP - h, x + w, top - DONE_GAP];
        let y = (top + bottom - h) / 2.0;
        let beside = if l.p.right() { [left - DONE_GAP - w, y, left - DONE_GAP, y + h] } else { [right + DONE_GAP, y, right + DONE_GAP + w, y + h] };
        let dock = self.env.dock.map(|d| d.1);
        let fits = |r: &[f64; 4]| r[1] >= work[1] + 4.0 && r[3] <= work[3] - 4.0
            && dock.is_none_or(|d| r[2] <= d[0] || r[0] >= d[2] || r[3] <= d[1] || r[1] >= d[3]);
        let order = if l.p.bottom() { [above, below] } else { [below, above] };
        Some(order.into_iter().find(fits).unwrap_or(beside))
    }

    fn on_done(&self, l: &Layout, x: f64, y: f64) -> bool {
        self.done_at(l).is_some_and(|r| x >= r[0] && y >= r[1] && x < r[2] && y < r[3])
    }

    fn hit(&self, x: f64, y: f64) -> Option<HoverHit> {
        let l = self.shown.1.as_ref().filter(|_| self.shown.0 == Phase::Open)?;
        if self.on_done(l, x, y) { return Some(HoverHit { key: DONE.into(), action: None, row: None }); }
        if self.close_at(l).is_some_and(|(cx, cy)| x >= cx && y >= cy && x < cx + draw::CLOSE && y < cy + draw::CLOSE) {
            return Some(HoverHit { key: CLOSE.into(), action: Some(Action::Close), row: None });
        }
        let p = self.paint();
        // 머리줄 단추가 자세히 화면 위에 있으므로 뒤에 놓인 것부터 본다.
        l.items.iter().rev().find_map(|i| {
            let (x, y) = ((x - l.ox) / l.s - i.x, (y - l.oy) / l.s - i.y);
            draw::hit(i, &p, x, y).or_else(|| draw::detail_hit(i, self.data.as_ref()?, &self.cfg, x, y))
        })
    }

    fn press(&mut self, x: f64, y: f64, right: bool) -> Press {
        let was_open = self.tracker.hover.is_some();
        let r = self.press_at(x, y, right);
        if was_open && self.tracker.hover.is_none() { self.closed_at = now(); }
        r
    }

    fn press_at(&mut self, x: f64, y: f64, right: bool) -> Press {
        if self.ticker.is_none() { return Press::Pass; }
        let Some((lx, ly)) = self.display.as_ref().and_then(|d| d.to_local(x, y).or_else(|| d.to_local(x, y - 0.5))) else {
            close_if_open(self);
            return Press::Pass;
        };
        if right && self.shown.1.as_ref().is_some_and(|l| on_box(l, lx, ly)) { return Press::Close; }
        if let Some((kind, ..)) = self.edit { return self.edit_press(kind, lx, ly); }
        // 설정 창이 보여 주는 상자는 누르면 닫힌다.
        if self.previewing() && self.shown.1.as_ref().is_some_and(|l| on_box(l, lx, ly)) {
            self.held_at = f64::NEG_INFINITY;
            return Press::Handled;
        }
        if self.tracker.interactive_at(lx, ly) {
            self.tracker.touch(now());
            let action = self.hit(lx, ly).and_then(|h| h.action);
            // 항목은 떼었을 때 움직인다. 꾹 누르면 배치를 고친다.
            if let Some(i) = self.item_at(lx, ly) {
                self.hold = Some(Hold { at: now(), x: lx, y: ly, i, action });
                return Press::Handled;
            }
            return action.map_or(Press::Handled, Press::Act);
        }
        let now = now();
        let was_peek = self.tracker.peek.is_some();
        let (tracker, ctx) = self.split();
        let near = tracker.near_bump(&ctx, lx, ly);
        // 돌기를 누르면 열고, 상자 바깥을 누르면 닫는다. 바깥 클릭은 원래 앱에도 그대로 간다.
        if was_peek && !near && ctx.cfg.open == Open::Click { return Press::Pass; }
        if tracker.press(&ctx, lx, ly, now) && was_peek { Press::Handled } else { Press::Pass }
    }

    /// 열린 상자에서 이 자리에 있는 배치 항목.
    fn item_at(&self, x: f64, y: f64) -> Option<usize> {
        let l = self.shown.1.as_ref().filter(|_| self.shown.0 == Phase::Open)?;
        let (x, y) = ((x - l.ox) / l.s, (y - l.oy) / l.s);
        l.items.iter().chain(&self.parts(l)).find(|w| index(w).is_some() && x >= w.x && y >= w.y && x < w.x + w.w && y < w.y + w.h).and_then(index)
    }

    /// 누르고 있는 항목을 살핀다. 떼면 원래 할 일, 오래 누르면 그 자리에서 고치기 시작.
    fn hold_on(&mut self, cursor: Option<(f64, f64)>, now: f64) {
        let Some(h) = &self.hold else { return };
        let near = cursor.is_some_and(|(x, y)| (x - h.x).hypot(y - h.y) < PRESS_SLOP);
        if near && mouse_down() && now - h.at < PRESS_HOLD { return self.tracker.touch(now); }
        let Some(h) = self.hold.take().filter(|_| near) else { return };
        if !mouse_down() {
            self.commit = h.action.map(Press::Act);
        } else if let (Some(t), Some(l)) = (self.tracker.hover, &self.shown.1) {
            let kind = self.cfg.board(l.k);
            (self.home, self.grab) = (Some(t), Some((h.i, h.x, h.y)));
            self.commit = Some(Press::Begin(kind, self.tracker.view, h.i));
        }
    }

    /// 가리킨 항목이 보일 AI를 앞뒤로 넘긴다.
    fn turn_chart(&mut self, st: &AppState, step: isize) {
        let Some(d) = &self.data else { return };
        let Some(item) = self.hover.as_ref().and_then(|h| self.shown.1.as_ref()?.items.iter().find(|i| i.key() == h.key)) else { return };
        let Some(next) = d.turn(item, step) else { return };
        self.views.insert(item.key(), next);
        self.load(st);
        self.moving = true;
    }

    /// 편집 중에 누름: 빼기, 길이 바꾸기, 끌기 시작. 상자 바깥은 원래 앱으로 흘린다.
    fn edit_press(&mut self, kind: Kind, x: f64, y: f64) -> Press {
        let own = self.home.is_some();
        if self.shown.1.as_ref().is_some_and(|l| self.on_done(l, x, y)) { return Press::Done; }
        let Some(l) = self.shown.1.as_ref().filter(|l| on_box(l, x, y)) else { return if own { Press::Finish(false) } else { Press::Pass } };
        if own && self.hit(x, y).and_then(|h| h.action) == Some(Action::Close) { return Press::Finish(true); }
        let hit = l.items.iter().rev().find_map(|w| Some((w, draw::edit_hit(w, (x - l.ox) / l.s - w.x, (y - l.oy) / l.s - w.y)?)));
        let Some((w, hit)) = hit else { return Press::Handled };
        let (Some(i), key) = (index(w), w.key()) else { return Press::Handled };
        match hit {
            EditHit::Remove => return Press::Edit(match &w.kind { ItemKind::Part { ai, .. } => Act::Hide(ai.clone()), _ => Act::Op(Op::Remove { i }) }),
            EditHit::Resize if kind == Kind::C => return Press::Edit(Act::Op(Op::Cycle { i })),
            _ => {}
        }
        let at = self.motion.item_pos(&key).unwrap_or((x, y));
        self.drag = Some(Drag { i, key, resize: hit == EditHit::Resize, from: (x, y), at, op: None, drop: None });
        self.moving = true;
        Press::Edit(Act::Select(i))
    }

    /// 끄는 항목을 커서에 붙이고 놓을 자리를 정한다. 손을 떼면 `commit`에 남긴다.
    fn drag_to(&mut self, cursor: Option<(f64, f64)>) {
        if self.edit.is_some() && let Some((i, x, y)) = self.grab.take() && mouse_down()
            && let Some(key) = self.shown.1.as_ref().and_then(|l| l.items.iter().find(|w| index(w) == Some(i))).map(|w| w.key()) {
            let at = self.motion.item_pos(&key).unwrap_or((x, y));
            self.drag = Some(Drag { i, key, resize: false, from: (x, y), at, op: None, drop: None });
        }
        if self.drag.is_none() { return; }
        self.moving = true;
        if !mouse_down() {
            self.commit = self.drag.take().and_then(|d| d.op).map(Press::Edit);
            self.dirty = true;
            return;
        }
        let (Some((x, y)), Some(l), Some((kind, view, _)), Some(d)) = (cursor, &self.shown.1, self.edit, &mut self.drag) else { return };
        let (dx, dy) = (x - d.from.0, y - d.from.1);
        if !d.resize && let Some(q) = self.motion.items.get_mut(&d.key) { *q = (Spring::new(d.at.0 + dx), Spring::new(d.at.1 + dy)); }
        // 살짝 누른 것은 고르기만 한다.
        if d.drop.is_none() && dx.hypot(dy) < 4.0 { return; }
        let at = |ix: f64, iy: f64, w, h, ok| Some((l.ox + ix * l.s, l.oy + iy * l.s, w, h, ok));
        if kind == Kind::C || view != View::Glance {
            let far = |w: &um_core::slime::layout::Item| (l.ox + (w.x + w.w / 2.0) * l.s - x).hypot(l.oy + (w.y + w.h / 2.0) * l.s - y);
            let Some((to, w)) = l.items.iter().filter_map(|w| Some((index(w)?, w))).min_by(|a, b| far(a.1).total_cmp(&far(b.1))) else { return };
            let id = |i| l.items.iter().find_map(|w| match &w.kind { ItemKind::Part { ai, index } if *index == i => Some(ai.clone()), _ => None });
            d.op = (to != d.i).then(|| match (id(d.i), id(to)) {
                (Some(ai), Some(at)) => Act::Shift { ai, to: at, sel: to },
                _ => Act::Op(Op::Order { i: d.i, to }),
            });
            d.drop = at(w.x, w.y, w.w, w.h, true);
            return;
        }
        let room = if d.resize { self.layouts.clone() } else { edit::roomy(self.layouts.clone()) };
        let g = room.get(kind);
        let (Some(c), Some(w)) = (g.w.get(d.i), l.items.iter().find(|w| index(w) == Some(d.i))) else { return };
        let sz = cell_size(self.cfg.ring_size);
        let (sx, sy) = (sz.cw + G, sz.ch + G);
        let p = edit::plan(kind, g, d.i, (dx / l.s / sx).round() as i32, (dy / l.s / sy).round() as i32, d.resize);
        d.op = (p.ok && (p.x, p.y, p.w, p.h) != (c.x, c.y, c.w, c.h)).then_some(Act::Op(if d.resize { Op::Resize { i: d.i, dw: p.w - c.w, dh: p.h - c.h } } else { Op::Place { i: d.i, x: p.x, y: p.y, w: p.w, h: p.h } }));
        d.drop = at(w.x + (p.x - c.x) as f64 * sx, w.y + (p.y - c.y) as f64 * sy, p.w as f64 * sx - G, p.h as f64 * sy - G, p.ok);
    }

    fn set_view(&mut self, v: View, a: Action) {
        // 머리줄 단추를 눌렀으면 그 단추가 마우스 밑에 그대로 있게 상자를 놓는다.
        let from = self.shown.1.as_ref().filter(|_| self.hover.as_ref().is_some_and(|h| h.key == "hd")).and_then(|l| self.head_at(l, a));
        let (t, ctx) = self.split();
        if !t.set_view(&ctx, v) { return; }
        self.revision += 1;
        self.moving = true;
        let Some((from, t)) = from.zip(self.tracker.hover) else { return };
        if let Some(n) = self.ctx().pinned(&t, from, |l| self.head_at(l, a)) {
            self.tracker.hover = Some(n);
            self.tracker.cur_tg = Some(n);
        }
    }

    fn head(&self, l: &Layout) -> (f64, bool) { (self.ctx().head_min(l.p), l.p.right()) }

    /// 머리줄에서 이 동작을 하는 단추의 가운데(화면 안 좌표).
    fn head_at(&self, l: &Layout, a: Action) -> Option<(f64, f64)> {
        let i = l.items.iter().find(|i| i.kind == ItemKind::Header)?;
        let (x, y) = draw::button_at(i, &Paint { head: self.head(l), ..self.paint() }, a)?;
        Some((l.ox + (i.x + x) * l.s, l.oy + (i.y + y) * l.s))
    }

    /// 등록하지 못하면 설정 창이 알린다.
    fn sync_hotkey(&mut self) {
        let want = (self.cfg.hot_on && self.cfg.box_on()).then_some(self.cfg.hotkey);
        if want == self.hotkey.as_ref().map(|h| h.0) { return; }
        self.hotkey = None;
        let Some(k) = want else { return set_hotkey_taken(&self.app, false) };
        let combo = match k { Hotkey::Ctrl => Combo::CTRL_OPT_U, Hotkey::Alt => Combo::OPT_SPACE, Hotkey::Tick => Combo::CTRL_TICK };
        let app = self.app.clone();
        match HotKey::register(combo, move || toggle(&app)) {
            Some(h) => self.hotkey = Some((k, h)),
            None => tracing::warn!("상자 단축키를 등록하지 못했습니다(다른 앱이 쓰는 중): {k:?}"),
        }
        set_hotkey_taken(&self.app, self.hotkey.is_none());
    }

    /// 닫는 키는 상자가 열려 있을 때만 받는다.
    fn sync_close_keys(&mut self) {
        let open = self.ticker.is_some() && (self.previewing() || self.home.is_some() && self.held() || self.tracker.last.as_ref().is_some_and(|l| l.0 == Phase::Open));
        if open == self.close_keys { return; }
        self.close_keys = open;
        #[cfg(debug_assertions)]
        if script::active() { return; }
        if !open { self.esc = None; self.delete = None; return; }
        if self.cfg.esc_on && self.esc.is_none() { self.esc = HotKey::register(Combo::ESC, close); }
        if self.cfg.del_on && self.delete.is_none() && keys::can_listen() { self.delete = Some(DeleteWatch::start(close)); }
    }

    fn sleep(&mut self) {
        self.win.hide();
        self.ticker = None;
        self.painted.clear();
        self.data = None;
        self.hover = None;
        self.tip = None;
        self.drag = None;
        self.views.clear();
        self.hold = None;
        self.sync_close_keys();
        crate::tidy();
    }

    fn reset(&mut self) {
        self.tracker = Tracker::default();
        self.motion = Motion::default();
        self.shown = (Phase::Closed, None);
        self.moving = false;
        self.display = None;
        self.sleep();
    }
}

fn close_if_open(s: &mut Slime) {
    if s.tracker.hover.is_some() { let (t, ctx) = s.split(); t.close_now(&ctx); }
}

/// 배치에서 몇 번째 항목인지. 머리줄 같은 것은 None.
fn index(i: &um_core::slime::layout::Item) -> Option<usize> {
    if let ItemKind::Widget { index, .. } | ItemKind::Part { index, .. } = i.kind { Some(index) } else { None }
}

/// 양 끝이 둥근 단추의 윤곽.
fn pill(r: [f64; 4]) -> Vec<(f64, f64)> {
    let (k, cy) = ((r[3] - r[1]) / 2.0, (r[1] + r[3]) / 2.0);
    let half = |cx: f64, from: f64| (0..=16).map(move |i| {
        let a = from + std::f64::consts::PI * i as f64 / 16.0;
        (cx + k * a.cos(), cy + k * a.sin())
    });
    let q = std::f64::consts::FRAC_PI_2;
    half(r[2] - k, -q).chain(half(r[0] + k, q)).collect()
}

/// 다각형이 도는 방향.
fn turn(p: &[(f64, f64)]) -> bool {
    p.iter().zip(p.iter().cycle().skip(1)).map(|(a, b)| a.0 * b.1 - b.0 * a.1).sum::<f64>() > 0.0
}

/// 단추(x, y, 폭, 높이)에 붙일 이름표의 자리. `work` 밖으로 나가지 않는다. `up`이면 위를 먼저 본다.
fn tip_at(b: [f64; 4], (w, h): (f64, f64), work: [f64; 4], up: bool) -> [f64; 4] {
    let x = (b[0] + (b[2] - w) / 2.0).min(work[2] - 4.0 - w).max(work[0] + 4.0);
    let (above, below) = (b[1] - TIP_GAP - h, b[1] + b[3] + TIP_GAP);
    let y = if up && above >= work[1] + 4.0 || below + h > work[3] - 4.0 { above } else { below };
    [x, y, x + w, y + h]
}

fn on_box(l: &Layout, x: f64, y: f64) -> bool {
    [l.a, l.b].iter().any(|r| x >= r[0] && x <= r[2] && y >= r[1] && y <= r[3])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 이어진_변은_고를_수_없다() {
        let at = |id: &str, x, y, w, h| { let mut d = DisplayInfo::for_test((x, y), w, h, 1.0); d.id = id.into(); d };
        // 같은 높이의 두 화면이 나란히 있다.
        let ds = [at("a", 0.0, 0.0, 1600.0, 1000.0), at("b", 1600.0, 0.0, 1600.0, 1000.0)];
        assert_eq!(joined(&ds, &ds[0], 220.0), [Place::R]);
        assert_eq!(joined(&ds, &ds[1], 220.0), [Place::L]);
        // 어긋나게 붙으면 이어지지 않은 나머지에서 열 수 있다.
        let ds = [at("a", 0.0, 0.0, 1600.0, 1000.0), at("b", 1600.0, 500.0, 1600.0, 1000.0)];
        assert!(joined(&ds, &ds[0], 220.0).is_empty());
        assert!(joined(&ds[..1], &ds[0], 220.0).is_empty());
        // 가운데 화면은 양쪽이 모두 이어진다.
        let ds = [at("a", 0.0, 0.0, 1600.0, 1000.0), at("b", -1600.0, 0.0, 1600.0, 1000.0), at("c", 1600.0, 0.0, 1600.0, 1000.0)];
        assert_eq!(joined(&ds, &ds[0], 220.0), [Place::L, Place::R]);
    }

    #[test]
    fn 이름표는_화면_안에서_단추를_가리지_않는다() {
        let work = [0.0, 30.0, 400.0, 300.0];
        for b in [[0.0, 30.0, 28.0, 28.0], [372.0, 30.0, 28.0, 28.0], [0.0, 272.0, 28.0, 28.0], [180.0, 100.0, 28.0, 28.0]] {
            for up in [false, true] {
                let r = tip_at(b, (90.0, 24.0), work, up);
                assert!(r[0] >= work[0] && r[1] >= work[1] && r[2] <= work[2] && r[3] <= work[3], "{b:?} {r:?}");
                assert!(r[1] >= b[1] + b[3] || r[3] <= b[1], "{b:?} {r:?}");
            }
        }
    }
}
