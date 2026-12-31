//! 호버 패널과 메뉴바 정보 패널(계획서 5-3, 5-4, 결정 D1).
//! - 테두리 호버: 커서가 선이 있는 변 근처면 커서 옆에 사용량 글을 띄운다(Swift HoverInfoController).
//! - 메뉴바 아이콘 호버: 같은 글을 아이콘 아래에.
//! - 메뉴바 클릭 설정에 따라 정보 카드 패널 또는 카드가 포함된 전체 메뉴를 연다.
//!
//! 창 조작과 강조 갱신은 두 플랫폼 모두 메인 스레드에서 한다.
//! 패널 좌표는 왼쪽 아래 원점이며 Windows에서는 물리 픽셀과 반전한 y를 쓴다.

use std::cell::RefCell;
use std::sync::atomic::{AtomicUsize, Ordering};

static MENU_TRACKING: AtomicUsize = AtomicUsize::new(0);

use chrono::{Local, Utc};
use tauri::AppHandle;
use um_core::slime::config::TrayDo;
use um_core::menu_text;
use um_core::settings::{AppAppearance, Settings};
use um_platform::InfoPanel;
use um_platform::display::{self, DisplayInfo};
use um_platform::mouse::{MouseKind, MouseMonitor};
use um_render::panel::{self, Theme};

use crate::state::AppState;

/// 호버 패널 모서리. 맥은 솟는 상자와 같은 그림을 담으므로 더 둥글다.
const HOVER_CORNER: f64 = if cfg!(target_os = "macos") { 20.0 } else { 7.0 };
/// 패널을 커서·아이콘에서 띄우는 거리(Swift HoverInfoController.swift:137-159).
const CURSOR_GAP: f64 = 14.0;
const BAR_GAP: f64 = 6.0;
/// 메뉴 안에 그대로 넣는 카드의 최대 폭(pt).
const MENU_CARD_MAX: f64 = 340.0;

/// 트레이 아이콘 영역(왼쪽 아래 원점, macOS는 pt, Windows는 물리 픽셀).
#[derive(Clone, Copy)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    fn contains(&self, x: f64, y: f64) -> bool {
        x >= self.x && x <= self.x + self.w && y >= self.y && y <= self.y + self.h
    }
}

struct Panels {
    hover: InfoPanel,
    card: InfoPanel,
    card_open: bool,
    tray: Option<Rect>,
    /// Windows: 트레이 아이콘 신호(Enter/Move)가 알려 준 아이콘 영역. 호버를 띄운 동안만 있다.
    #[cfg(windows)]
    tray_hover_rect: Option<Rect>,
    /// 마지막으로 그린 호버 글(같으면 위치만 옮긴다).
    hover_key: String,
    emphasis: Vec<(String, Option<String>)>,
    emphasis_timer: Option<EmphasisTimer>,
    #[cfg(windows)]
    app: AppHandle,
    emphasis_line: bool,
    displays: Vec<DisplayInfo>,
    _mouse: MouseMonitor,
    #[cfg(target_os = "macos")]
    _menu_observers: Vec<objc2::rc::Retained<objc2::runtime::ProtocolObject<dyn objc2_foundation::NSObjectProtocol>>>,
}

thread_local! {
    static PANELS: RefCell<Option<Panels>> = const { RefCell::new(None) };
}

/// 앱 시작 때 한 번(메인 스레드).
pub fn init(app: &AppHandle) {
    let (Ok(hover), Ok(card)) = (InfoPanel::new(HOVER_CORNER), InfoPanel::new(HOVER_CORNER)) else {
        tracing::warn!("정보 패널을 만들지 못했습니다");
        return;
    };
    #[cfg(target_os = "macos")]
    let observers = {
        let center = objc2_foundation::NSNotificationCenter::defaultCenter();
        let mut observers = vec![];
        for (name, tracking) in unsafe { [(objc2_app_kit::NSMenuDidBeginTrackingNotification, true), (objc2_app_kit::NSMenuDidEndTrackingNotification, false)] } {
            let h = app.clone();
            let block = block2::RcBlock::new(move |note: std::ptr::NonNull<objc2_foundation::NSNotification>| {
                if tracking { MENU_TRACKING.fetch_add(1, Ordering::Relaxed); }
                else if MENU_TRACKING.load(Ordering::Relaxed) > 0 { MENU_TRACKING.fetch_sub(1, Ordering::Relaxed); }
                if tracking {
                    menu_opening();
                    let note = unsafe { note.as_ref() };
                    if let Some(object) = note.object()
                        && let Some(menu) = object.downcast_ref::<objc2_app_kit::NSMenu>()
                    {
                        install_menu_card(&h, menu);
                    }
                } else if MENU_TRACKING.load(Ordering::Relaxed) == 0 {
                    MENU_CARD.with(|c| c.borrow_mut().take());
                }
            });
            observers.push(unsafe { center.addObserverForName_object_queue_usingBlock(Some(name), None, None, &block) });
        }
        observers
    };
    let h = app.clone();
    let mouse = MouseMonitor::start(move |x, y, kind| {
        #[cfg(target_os = "macos")]
        self::mouse(&h, x, y, kind);
        #[cfg(windows)]
        {
            let app = h.clone();
            let _ = h.run_on_main_thread(move || self::mouse(&app, x, y, kind));
        }
    });
    PANELS.with(|p| {
        *p.borrow_mut() = Some(Panels { hover, card, card_open: false, tray: None, hover_key: String::new(), emphasis: vec![], emphasis_timer: None, emphasis_line: false, displays: display::displays(), _mouse: mouse,
            #[cfg(windows)] app: app.clone(),
            #[cfg(windows)] tray_hover_rect: None,
            #[cfg(target_os = "macos")] _menu_observers: observers })
    });
}

/// 화면 구성이 바뀌면 다시 읽는다.
pub fn refresh_displays() {
    PANELS.with(|p| {
        if let Some(p) = p.borrow_mut().as_mut() {
            p.displays = display::displays();
        }
    });
}

fn theme(s: &Settings) -> Theme {
    Theme {
        dark: match s.appearance {
            AppAppearance::Dark => true,
            AppAppearance::Light => false,
            AppAppearance::System => um_platform::system_dark(),
        },
    }
}

fn screen_of(ds: &[DisplayInfo], x: f64, y: f64) -> Option<(&DisplayInfo, f64, f64)> {
    ds.iter().find_map(|d| d.to_local(x, native_y(y)).map(|(lx, ly)| (d, lx, ly)))
}

/// 패널을 화면 안에 들어가게 놓을 위치(전역 좌표, 왼쪽 아래 기준).
fn clamp_to_screen(d: &DisplayInfo, x: f64, y: f64, w: f64, h: f64) -> (f64, f64) {
    let (left, top) = screen_top(d);
    let (right, bottom) = (left + extent(d.width_pt, d.scale), top - extent(d.height_pt, d.scale));
    clamp_in_screen(Rect { x: left, y: bottom, w: right - left, h: top - bottom }, x, y, w, h)
}

fn clamp_in_screen(bounds: Rect, x: f64, y: f64, w: f64, h: f64) -> (f64, f64) {
    (x.clamp(bounds.x + 4.0, (bounds.x + bounds.w - w - 4.0).max(bounds.x + 4.0)),
     y.clamp(bounds.y + 4.0, (bounds.y + bounds.h - h).max(bounds.y + 4.0)))
}

/// 커서 옆(+14, 위로). 화면을 넘으면 반대쪽으로. (Swift HoverInfoController.swift:148-159)
fn near_cursor(d: &DisplayInfo, cx: f64, cy: f64, w: f64, h: f64) -> (f64, f64) {
    let (left, top) = screen_top(d);
    let right = left + extent(d.width_pt, d.scale);
    let gap = extent(CURSOR_GAP, d.scale);
    let mut x = cx + gap;
    let mut y = cy + gap;
    if x + w > right {
        x = cx - w - gap;
    }
    if y + h > top {
        y = cy - h - gap;
    }
    // 상자처럼 메뉴바와 Dock(작업 표시줄)을 가리지 않는다.
    let (mut l, mut r, mut b, mut t) = (left, right, top - extent(d.height_pt, d.scale), top - extent(d.menu_h, d.scale));
    if let Some(bar) = d.taskbar {
        use um_platform::display::TaskbarSide::*;
        let n = extent(bar.thickness, d.scale);
        match bar.side { Left => l += n, Right => r -= n, Bottom => b += n, Top => t -= n }
    }
    clamp_in_screen(Rect { x: l, y: b, w: r - l, h: t - b }, x, y, w, h)
}

/// 솟는 상자(`Slime::apply_look`)와 같은 글자 모습과 바탕색. Windows는 뒤를 흐리게 할 수 없어 거의 불투명하게 깐다.
pub fn slime_back(st: &AppState) -> (um_render::slime::Look, [u8; 4]) {
    use um_render::slime::Look;
    let Some(c) = st.slime.box_rgb() else { return theme_back(st) };
    let [r, g, b] = c.map(|v| (v * 255.0).round() as u8);
    let k = if st.slime.mat == um_core::slime::config::Material::Glass { 0.8 } else { 1.0 };
    (if um_core::slime::config::pale(c) { Look::Light } else { Look::Glass }, [r, g, b, (255.0 * k * (1.0 - st.slime.clear / 100.0)) as u8])
}

/// 고른 바탕색을 빼고 재질과 테마로만 정한 모습. 분석 창이 쓴다.
pub fn theme_back(st: &AppState) -> (um_render::slime::Look, [u8; 4]) {
    use um_core::slime::config::{Material, Tone};
    use um_render::slime::Look;
    let cfg = &st.slime;
    let dark = match cfg.tone { Tone::Auto => theme(&st.main).dark, Tone::Dark => true, Tone::Light => false };
    let (look, [r, g, b, a]) = match cfg.mat {
        Material::Solid => (Look::Solid, [0, 0, 0, 255]),
        _ if dark => (Look::Glass, [16, 18, 24, if cfg!(windows) { 240 } else { 143 }]),
        _ => (Look::Light, [250, 251, 253, if cfg!(windows) { 240 } else { 158 }]),
    };
    (look, [r, g, b, (f64::from(a) * (1.0 - cfg.clear / 100.0)) as u8])
}

/// 메뉴와 메뉴바 정보 카드에 글자로 보일 항목(`LINE_INFO` 차례).
pub fn menu_info(s: &um_core::settings::Settings) -> [bool; 7] {
    [s.menu_show_5h, s.menu_show_weekly, s.menu_show_opus, s.menu_show_countdown, s.menu_show_reset, s.menu_show_pace, s.menu_show_updated]
}

/// 정보 카드 한 장. 솟는 상자와 같은 자료, 바탕, 글자로 그린다. `border`면 선에서 숨긴 AI를 글자로 볼 때 뺀다. `bare`면 바탕을 깔지 않는다(메뉴 안).
fn info_card(app: &AppHandle, st: &AppState, scale: f32, emphasis: &[(String, Option<String>)], border: bool, bare: bool) -> panel::Rendered {
    use um_core::slime::layout::{Ctx, Env, ItemKind, View};
    use um_render::slime::{HoverHit, Look, Paint, render_item};
    let cfg = &st.slime;
    let shown = if border { cfg.line_view } else { cfg.card_view };
    let data = crate::slime_data::build(app, st, &Default::default());
    let (look, [r, g, b, alpha]) = if bare { (if theme(&st.main).dark { Look::Glass } else { Look::Light }, [0; 4]) } else { slime_back(st) };
    let back = [r, g, b, alpha].map(|v| f64::from(v) / 255.0);
    let sheet = |w: f64, h: f64| {
        let mut pm = tiny_skia::Pixmap::new((w * scale as f64).round() as u32, (h * scale as f64).round() as u32).expect("정보 카드 크기");
        // 맥은 패널 창이 모서리를 깎고, Windows는 그림에서 깎는다.
        panel::fill_rrect(&mut pm, scale, 0.0, 0.0, w as f32, h as f32, if cfg!(windows) { HOVER_CORNER as f32 } else { 0.0 }, back);
        pm
    };
    let paint = |view, hover| Paint { cfg, words: &data.words, fill: st.main.bar_fill_mode, look, view, hover, wide_tools: false, head: (f64::INFINITY, false), chart_nav: false, edit: None };
    if data.ais.is_empty() || shown == um_core::slime::config::CardView::Text {
        let (img, w, h) = text_image(st, &data, emphasis, border, bare, &paint(View::Glance, None), scale);
        let mut pm = sheet(w, h);
        pm.draw_pixmap(0, 0, img.as_ref(), &tiny_skia::PixmapPaint::default(), tiny_skia::Transform::identity(), None);
        return panel::Rendered { width: pm.width() as f32 / scale, height: pm.height() as f32 / scale, pixmap: pm };
    }
    let emphasis = emphasis.first().map(|e| e.0.as_str());
    let rows: Vec<usize> = data.detail_ais().iter().map(|a| a.items.len()).collect();
    let layouts = crate::slime_edit::current(st);
    let mut view = View::from(shown);
    let env = Env { w: 0.0, h: 0.0, menu_h: 0.0, task_h: 0.0, windows: false, dock: None, notch: None, island: false, hot: [false; 4], off: [false; 8] };
    let ctx = Ctx { env: &env, cfg, layouts: &layouts, view, detail_rows: &rows, simple: data.simple_ais().len() };
    let (mut w, mut h, mut items) = ctx.card();
    // 넓은 배치를 그대로 넣으면 메뉴 전체가 넓어진다.
    if bare && w > MENU_CARD_MAX {
        view = View::Simple;
        (w, h, items) = Ctx { view, ..ctx }.card();
    }
    let mut pm = sheet(w, h);
    let row = emphasis.and_then(|id| data.detail_ais().iter().position(|a| a.id == id));
    for i in &items {
        let ring = matches!(&i.kind, ItemKind::Widget { ai, .. } if !ai.is_empty() && Some(ai.as_str()) == emphasis);
        let hover = (ring || i.kind == ItemKind::Detail && row.is_some()).then(|| HoverHit { key: i.key(), action: None, row });
        let img = render_item(i, &data, &paint(view, hover), scale);
        let at = |v: f64| (v * scale as f64).round() as i32;
        pm.draw_pixmap(at(i.x), at(i.y), img.as_ref(), &tiny_skia::PixmapPaint::default(), tiny_skia::Transform::identity(), None);
    }
    panel::Rendered { width: pm.width() as f32 / scale, height: pm.height() as f32 / scale, pixmap: pm }
}

/// 글자로 보는 정보 카드의 내용. 세부 항목의 메뉴 칸에서 끈 한도는 뺀다.
fn text_image(st: &AppState, data: &um_render::slime::SlimeData, emphasis: &[(String, Option<String>)], border: bool, bare: bool, p: &um_render::slime::Paint<'_>, scale: f32) -> (tiny_skia::Pixmap, f64, f64) {
    use um_core::i18n::{tf, tr};
    use um_render::slime::{TextAi, TextRow, text_card};
    let (s, lang, now) = (&st.main, st.main.language, Utc::now());
    let [five, week, models, countdown, reset, pace, updated] = if border { um_core::slime::config::LINE_INFO.map(|k| st.slime.line_info.iter().any(|x| x == k)) } else { menu_info(s) };
    let now_s = now.timestamp_millis() as f64 / 1000.0;
    let clock = |t| menu_text::clock(t, now, &Local);
    let mut ais: Vec<TextAi> = vec![];
    for a in data.ais.iter().filter(|a| !border || !s.border_hidden_ids.contains(&a.id)) {
        let snap = st.snapshots.get(&a.id);
        // `items`는 메뉴 칸에서 끄지 않은 한도를 같은 차례로 담는다.
        let ids: Vec<String> = snap.map(|x| x.sub_items()).unwrap_or_default().into_iter().map(|i| i.id)
            .filter(|i| !s.sub_item_menu_hidden.contains(&um_core::model::UsageSubItem::settings_key(&a.id, i))).collect();
        let lit = |item: Option<&String>| emphasis.iter().any(|e| e.0 == a.id && e.1.as_ref() == item);
        let rows = a.items.iter().enumerate()
            .filter(|(_, l)| match l.slot { 0 => five, 1 => week, _ => models })
            .map(|(i, l)| TextRow {
                limit: l,
                at: l.reset_at.filter(|_| reset).and_then(|t| chrono::DateTime::from_timestamp(t, 0)).map(clock).unwrap_or_default(),
                // 점은 선에 그린 색과 맞춰 볼 때만 뜻이 있다.
                dot: st.slime.line_on() && s.sub_item_split_ids.contains(&a.id),
                lit: ids.get(i).is_some_and(|id| lit(Some(id))),
            }).collect();
        let pace = st.history.as_ref().filter(|_| pace).and_then(|db| db.pace(&a.id, now_s).ok().flatten()).map(|x| {
            let soon = snap.and_then(|x| x.reset_at).map(|r| x.depletion < r.timestamp_millis() as f64 / 1000.0);
            let text = tf("pace.depleteFmt", lang, &data.words.time_left(Some((x.depletion - now_s) / 3600.0)));
            (match soon { Some(b) => format!("{text} · {}", tr(if b { "pace.warnReset" } else { "pace.okReset" }, lang)), None => text }, soon == Some(true))
        });
        let note = if a.failed { data.words.retrying.clone() } else { snap.filter(|_| updated).map(|x| tf("card.updatedFmt", lang, &clock(x.last_updated))).unwrap_or_default() };
        ais.push(TextAi { ai: a, rows, pace, note, lit: lit(None) });
    }
    text_card(&ais, countdown, &tr(if bare { "menu.noAI" } else { "hover.noAI" }, lang), p, scale)
}

fn show_hover_at(p: &mut Panels, app: &AppHandle, st: &AppState, scale: f32, border: bool, place: impl Fn(f64, f64) -> (f64, f64)) {
    if !border { set_emphasis(p, None, false); }
    let emphasis = if border && st.main.hover_text_emphasis { p.emphasis.clone() } else { vec![] };
    // 마우스가 움직일 때마다 다시 만들지 않도록 내용이 달라질 때만 그린다(남은 시간 때문에 1분마다도).
    let s = &st.main;
    let text = (s.language, menu_info(s));
    let key = format!("{scale}:{border}:{}:{emphasis:?}:{}:{text:?}:{:?}:{:?}:{:?}", theme(s).dark, Utc::now().timestamp() / 60, s.sub_item_menu_hidden, st.slime, st.snapshots);
    if key == p.hover_key && p.hover.is_visible() {
        let (w, h) = p.hover.size();
        let (x, y) = place(w, h);
        p.hover.move_to(x, y);
        return;
    }
    let r = info_card(app, st, scale, &emphasis, border, false);
    let (x, y) = place(extent(r.width as f64, scale as f64), extent(r.height as f64, scale as f64));
    if p.hover.show(r.pixmap.data(), r.pixmap.width(), r.pixmap.height(), scale as f64, x, y).is_ok() { p.hover_key = key; }
}

thread_local! {
    /// "식별하기"로 띄운 모니터별 번호 패널과 그 세대(다시 누르면 앞 타이머가 닫지 않게).
    static IDENTIFY: RefCell<(u64, Vec<InfoPanel>)> = const { RefCell::new((0, Vec::new())) };
}

/// 설정 창 "식별하기": 연결된 모니터마다 가운데에 번호(설정 창 목록 순서)와 이름을 3초 동안 띄운다.
/// `labels` = 화면 id → 설정 창이 보여 주는 이름. 메인 스레드에서 부른다.
pub fn identify_displays(app: &AppHandle, labels: &std::collections::BTreeMap<String, String>) {
    let th = theme(&crate::shared(app).lock().unwrap().main);
    let mut panels = vec![];
    for (i, d) in display::displays().iter().enumerate() {
        let Ok(p) = InfoPanel::new(16.0) else { continue };
        let scale = d.scale as f32;
        let name = labels.get(&d.id).cloned().unwrap_or_else(|| d.name.clone());
        let r = backdrop(panel::render_identify(&(i + 1).to_string(), &name, th, scale), th, scale, 16.0);
        let (w, h) = (extent(r.width as f64, d.scale), extent(r.height as f64, d.scale));
        let (left, top) = screen_top(d);
        let (sw, sh) = (extent(d.width_pt, d.scale), extent(d.height_pt, d.scale));
        let (x, y) = (left + (sw - w) / 2.0, top - (sh + h) / 2.0);
        if p.show(r.pixmap.data(), r.pixmap.width(), r.pixmap.height(), scale as f64, x, y).is_ok() {
            panels.push(p);
        }
    }
    let generation = IDENTIFY.with(|v| {
        let mut v = v.borrow_mut();
        for p in &v.1 { p.hide(); }
        v.0 += 1;
        v.1 = panels;
        v.0
    });
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(3));
        let _ = app.run_on_main_thread(move || IDENTIFY.with(|v| {
            let mut v = v.borrow_mut();
            if v.0 != generation { return; }
            for p in &v.1 { p.hide(); }
            v.1.clear();
        }));
    });
}

/// `line` = 호버한 선을 띠에 강조(선 강조 옵션). 글 강조만 켜져 있으면 후보만 골라 호버 글에 쓴다.
fn set_emphasis(p: &mut Panels, hit: Option<(&str, f64, f64)>, line: bool) {
    let emphasis = crate::OVERLAY.with(|o| o.borrow_mut().hover_at(hit, line));
    if p.emphasis == emphasis && p.emphasis_line == line { return; }
    p.emphasis = emphasis;
    p.emphasis_line = line;
    p.emphasis_timer.take();
    // 글은 후보를 모두 강조하고 선만 번갈아 그린다.
    if line && p.emphasis.len() > 1 {
        #[cfg(target_os = "macos")]
        {
            let block = block2::RcBlock::new(move |_: std::ptr::NonNull<objc2_foundation::NSTimer>| {
                crate::OVERLAY.with(|o| o.borrow_mut().cycle_hover());
            });
            p.emphasis_timer = Some(EmphasisTimer(unsafe {
                objc2_foundation::NSTimer::scheduledTimerWithTimeInterval_repeats_block(1.5, true, &block)
            }));
        }
        #[cfg(windows)]
        { p.emphasis_timer = Some(EmphasisTimer::start(&p.app)); }
    }
}

/// 설정·사용량·화면 구성이 바뀌면 이전 장면의 호버와 타이머를 버린다.
pub fn reset_hover() -> bool {
    with(|p| {
        let active = !p.emphasis.is_empty();
        if active { hide_hover(p); }
        active
    }).unwrap_or(false)
}

/// 커서가 멈춰 있어도 사용량 갱신 후 새 장면에 맞춰 강조를 복원한다.
pub fn refresh_hover(app: &AppHandle) {
    if let Some((x, y)) = um_platform::mouse::cursor_position() {
        on_mouse(app, x, native_y(y), MouseKind::Move);
    }
}

fn hide_hover(p: &mut Panels) {
    set_emphasis(p, None, false);
    if p.hover.is_visible() {
        p.hover.hide();
    }
}

fn with<R>(f: impl FnOnce(&mut Panels) -> R) -> Option<R> {
    PANELS.with(|p| p.borrow_mut().as_mut().map(f))
}

/// 마우스 소식(OS 전역 좌표)을 상자에 먼저 넘기고, 상자가 쓰지 않으면 정보 창이 쓴다.
pub fn mouse(app: &AppHandle, x: f64, y: f64, kind: MouseKind) {
    if !crate::slime::on_mouse(app, x, y, kind) { on_mouse(app, x, native_y(y), kind); }
}

pub fn on_mouse(app: &AppHandle, x: f64, y: f64, kind: MouseKind) {
    let st = crate::shared(app);
    let Ok(st) = st.try_lock() else { return };
    let tray = app.tray_by_id(crate::TRAY_ID).and_then(|t| t.rect().ok().flatten()).map(|r| crate::tray_rect(app, &r));
    with(|p| {
        if let Some(rect) = tray { p.tray = Some(rect); }
        if MENU_TRACKING.load(Ordering::Relaxed) > 0 {
            hide_hover(p);
            #[cfg(windows)]
            if p.card_open { position_beside_menu(p); }
            return;
        }
        if kind != MouseKind::Move {
            let (fx, fy, fw, fh) = p.card.frame();
            let in_card = Rect { x: fx, y: fy, w: fw, h: fh }.contains(x, y);
            let in_tray = p.tray.is_some_and(|r| r.contains(x, y));
            if p.card_open && !in_card && !in_tray {
                p.card.hide();
                p.card_open = false;
            }
            return;
        }
        if p.card_open {
            hide_hover(p);
            return;
        }
        // Windows: 아이콘이 숨김 메뉴(^) 안에 있으면 트레이 영역이 ^ 버튼으로 잡혀, 영역 추정으로 띄우면
        // ^에 올리기만 해도 카드가 떠 숨김 메뉴를 가렸다. 띄우기는 아이콘 신호로만 하고, 여기서는
        // 신호가 알려 준 아이콘 영역을 벗어나면 Leave를 기다리지 않고 닫는다(숨김 메뉴가 닫히면 Leave가 안 온다).
        #[cfg(windows)]
        if let Some(r) = p.tray_hover_rect {
            if r.contains(x, y) { return; }
            p.tray_hover_rect = None;
        }
        #[cfg(target_os = "macos")]
        if st.slime.tray_hover && !crate::slime::is_open()
            && let Some(r) = p.tray
            && let Some((d, _, _)) = screen_of(&p.displays, r.x + r.w / 2.0, r.y + r.h / 2.0)
        {
            let pad = (d.width_pt * 0.006).clamp(8.0, 24.0);
            let top = screen_top(d).1;
            let bar_h = (top - r.y).max(r.h);
            let below = (bar_h * 0.25).max(4.0);
            let zone = Rect { x: r.x - pad, y: r.y - below, w: r.w + pad * 2.0, h: bar_h + below + 1.0 };
            if zone.contains(x, y) {
                let d = d.clone();
                return show_hover_at(p, app, &st, d.scale as f32, false, |w, h| clamp_to_screen(&d, x - w / 2.0, r.y - h - BAR_GAP, w, h));
            }
        }

        let Some((d, lx, ly)) = screen_of(&p.displays, x, y) else { return hide_hover(p) };
        // 상자를 쓰면 테두리 호버 글은 상자가 대신한다.
        let enabled = !st.disabled_displays.contains(&d.id) && !st.slime.box_on();
        let mut ds = st.settings_for_display(&d.id);
        // 실제 띠가 없는 AI는 로그아웃·숨김 모두 호버 영역에서 제외한다.
        ds.border_hidden_ids.extend(st.main.provider_order.iter().filter(|id| !st.snapshots.contains_key(*id)).map(|id| id.to_string()));
        let side = crate::overlay::taskbar_settings(&mut ds, d.taskbar, cfg!(windows));
        if enabled && um_core::hover::border_hover_hit_positioned(&ds, &ds, d.width_pt, d.height_pt, lx, ly, side.edge()) && !at_hot_corner(&st, d, lx, ly) {
            let d = d.clone();
            let (line, text) = (st.main.hover_emphasis_enabled, st.main.hover_text_emphasis);
            set_emphasis(p, ((line || text) && !st.hide_overlay).then_some((d.id.as_str(), lx, ly)), line);
            show_hover_at(p, app, &st, d.scale as f32, true, |w, h| near_cursor(&d, x, y, w, h));
        } else {
            hide_hover(p);
        }
    });
}

/// 핫코너가 설정된 꼭짓점인가(상자와 같은 거리로 본다).
fn at_hot_corner(st: &AppState, d: &DisplayInfo, x: f64, y: f64) -> bool {
    let near = |v: f64| v < st.slime.corner;
    let (l, r, t, b) = (near(x), near(d.width_pt - x), near(y), near(d.height_pt - y));
    [t && l, t && r, b && l, b && r].iter().zip(crate::slime::hot_corners(st)).any(|(at, hot)| *at && hot)
}

/// 메뉴바·트레이 아이콘을 누르면 할 일. 버튼마다 고르고, 상자를 끈 동안 '상자'는 정보 카드가 대신한다.
pub fn tray_does(st: &AppState, left: bool) -> TrayDo {
    match if left { st.slime.tray_left } else { st.slime.tray_right } {
        TrayDo::Box if !st.slime.box_on() => TrayDo::Card,
        d => d,
    }
}

/// 메뉴와 정보 카드를 함께 보이는가.
pub fn menu_with_card(st: &AppState) -> bool { st.slime.tray_info }

/// 트레이 아이콘에 커서가 들어오거나 나감. `rect`는 패널 전역 좌표.
pub fn tray_hover(app: &AppHandle, rect: Rect, inside: bool) {
    let st = crate::shared(app);
    let Ok(st) = st.try_lock() else { return };
    with(|p| {
        p.tray = Some(rect);
        #[cfg(windows)]
        { p.tray_hover_rect = inside.then_some(rect); }
        if MENU_TRACKING.load(Ordering::Relaxed) > 0 || !inside || p.card_open || !st.slime.tray_hover || crate::slime::is_open() {
            return hide_hover(p);
        }
        let ds = p.displays.clone();
        let cx = rect.x + rect.w / 2.0;
        show_hover_at(p, app, &st, screen_of(&ds, cx, rect.y + rect.h / 2.0).map(|(d, _, _)| d.scale).unwrap_or(2.0) as f32, false, |w, h| {
            let y = rect.y - h - BAR_GAP;
            match screen_of(&ds, cx, rect.y + rect.h / 2.0) {
                Some((d, _, _)) => tray_position(d, rect, w, h),
                None => (cx - w / 2.0, y),
            }
        });
    });
}

/// 클릭으로 메뉴가 열릴 때: 호버·정보 패널을 숨긴다(Swift는 드롭다운이 열려 있는 동안 호버를 막음).
pub fn menu_opening() {
    with(|p| {
        hide_hover(p);
        if p.card_open {
            p.card.hide();
            p.card_open = false;
        }
    });
}

/// 정보 카드를 연다(이미 열려 있으면 그대로). 트레이 메뉴의 새로고침 결과를 보여 줄 때 쓴다.
#[cfg(windows)]
pub fn open_card(app: &AppHandle) {
    let Some(rect) = app.tray_by_id(crate::TRAY_ID).and_then(|t| t.rect().ok().flatten()).map(|r| crate::tray_rect(app, &r)) else { return };
    if with(|p| p.card_open).unwrap_or(true) { return; }
    toggle_card(app, rect);
}

/// 메뉴바 클릭 설정의 카드 버튼: 정보 패널 열기/닫기.
pub fn toggle_card(app: &AppHandle, rect: Rect) {
    let st = crate::shared(app);
    let Ok(st) = st.lock() else { return };
    with(|p| {
        p.tray = Some(rect);
        if p.card_open {
            p.card.hide();
            p.card_open = false;
            return;
        }
        hide_hover(p);
        let scale = screen_of(&p.displays, rect.x + rect.w / 2.0, rect.y + rect.h / 2.0).map(|(d, _, _)| d.scale).unwrap_or(2.0) as f32;
        let r = info_card(app, &st, scale, &[], false, false);
        let (w, h) = (extent(r.width as f64, scale as f64), extent(r.height as f64, scale as f64));
        let cx = rect.x + rect.w / 2.0;
        let (mut x, mut y) = (cx - w / 2.0, rect.y - h - BAR_GAP);
        if let Some((d, _, _)) = screen_of(&p.displays, cx, rect.y + rect.h / 2.0) {
            (x, y) = card_position(d, rect, w, h);
        }
        if p.card.show(r.pixmap.data(), r.pixmap.width(), r.pixmap.height(), scale as f64, x, y).is_ok() {
            p.card_open = true;
        }
    });
}


/// 네이티브 메뉴의 카드 자리 식별자. 표시 전 사용자 뷰로 바꾼다.
#[cfg(target_os = "macos")]
pub const MENU_CARD_TITLE: &str = "UsageMeter";

#[cfg(target_os = "macos")]
thread_local! {
    static MENU_CARD: RefCell<Option<objc2::rc::Retained<objc2_app_kit::NSImageView>>> = const { RefCell::new(None) };
}

/// Swift의 NSMenuItem.view와 같이 카드를 메뉴 안에 넣는다.
#[cfg(target_os = "macos")]
fn install_menu_card(app: &AppHandle, menu: &objc2_app_kit::NSMenu) {
    use objc2::{MainThreadMarker, MainThreadOnly};
    use objc2_app_kit::NSImageView;
    let st = crate::shared(app);
    let Ok(st) = st.try_lock() else { return };
    if !menu_with_card(&st) { return; }
    let Some(item) = menu.itemAtIndex(0) else { return };
    if item.title().to_string() != MENU_CARD_TITLE { return; }
    let Some(mtm) = MainThreadMarker::new() else { return };
    let view = NSImageView::initWithFrame(NSImageView::alloc(mtm), objc2_foundation::NSRect::ZERO);
    paint_menu_card(app, &view, &st);
    item.setView(Some(&view));
    MENU_CARD.with(|c| *c.borrow_mut() = Some(view));
}

#[cfg(target_os = "macos")]
fn paint_menu_card(app: &AppHandle, view: &objc2_app_kit::NSImageView, st: &AppState) {
    use objc2::AllocAnyThread;
    use objc2_app_kit::NSImage;
    use objc2_foundation::{NSData, NSPoint, NSRect, NSSize};
    let scale = view.window().map(|w| w.backingScaleFactor() as f32).unwrap_or(2.0);
    let r = info_card(app, st, scale, &[], false, true);
    let Ok(png) = r.pixmap.encode_png() else { return };
    let data = NSData::with_bytes(&png);
    let Some(image) = NSImage::initWithData(NSImage::alloc(), &data) else { return };
    let size = NSSize::new(r.width as f64, r.height as f64);
    image.setSize(size);
    view.setFrame(NSRect::new(NSPoint::ZERO, size));
    view.setImage(Some(&image));
}

/// 데이터·설정 갱신을 열린 정보 패널과 메뉴 카드에 바로 반영한다.
pub fn refresh_cards(app: &AppHandle, st: &AppState) {
    // 클릭으로 연 정보 패널도 커서를 움직이지 않아도 즉시 갱신한다.
    with(|p| {
        if !p.card_open { return; }
        let Some(rect) = p.tray else { return };
        let cx = rect.x + rect.w / 2.0;
        let screen = screen_of(&p.displays, cx, rect.y + rect.h / 2.0);
        let scale = screen.map(|(d, _, _)| d.scale).unwrap_or(2.0) as f32;
        let r = info_card(app, st, scale, &[], false, false);
        let (w, h) = (extent(r.width as f64, scale as f64), extent(r.height as f64, scale as f64));
        let (mut x, mut y) = (cx - w / 2.0, rect.y - h - BAR_GAP);
        if let Some((d, _, _)) = screen { (x, y) = card_position(d, rect, w, h); }
        let _ = p.card.show(r.pixmap.data(), r.pixmap.width(), r.pixmap.height(), scale as f64, x, y);
        #[cfg(windows)]
        if menu_tracking() { position_beside_menu(p); }
    });
    #[cfg(target_os = "macos")]
    MENU_CARD.with(|c| {
        if let Some(view) = c.borrow().as_ref() { paint_menu_card(app, view, st); }
    });
}

// Windows 전역 좌표는 물리 픽셀을 유지하고 y축만 반전한다. DPI는 길이에만 적용한다.
pub fn native_y(y: f64) -> f64 {
    if cfg!(windows) { -y } else { y }
}

fn extent(value: f64, scale: f64) -> f64 {
    if cfg!(windows) { value * scale } else { value }
}

fn screen_top(d: &DisplayInfo) -> (f64, f64) {
    let (x, y) = d.to_global(0.0, 0.0);
    (x, native_y(y))
}

fn tray_position(d: &DisplayInfo, rect: Rect, w: f64, h: f64) -> (f64, f64) {
    #[cfg(target_os = "macos")]
    { clamp_to_screen(d, rect.x + rect.w / 2.0 - w / 2.0, rect.y - h - BAR_GAP, w, h) }
    #[cfg(windows)]
    {
        let (left, top) = screen_top(d);
        let right = left + extent(d.width_pt, d.scale);
        let bottom = top - extent(d.height_pt, d.scale);
        windows_tray_position(Rect { x: left, y: bottom, w: right - left, h: top - bottom }, rect, w, h, BAR_GAP * d.scale)
    }
}

fn card_position(d: &DisplayInfo, rect: Rect, w: f64, h: f64) -> (f64, f64) {
    #[cfg(target_os = "macos")]
    {
        let (x, y) = (rect.x + rect.w / 2.0 - w / 2.0, rect.y - h - BAR_GAP);
        (clamp_to_screen(d, x, y, w, h).0, y)
    }
    #[cfg(windows)]
    { tray_position(d, rect, w, h) }
}

#[cfg(any(windows, test))]
fn windows_tray_position(bounds: Rect, rect: Rect, w: f64, h: f64, gap: f64) -> (f64, f64) {
    let cx = rect.x + rect.w / 2.0;
    let cy = rect.y + rect.h / 2.0;
    let distances = [bounds.y + bounds.h - cy, cy - bounds.y, cx - bounds.x, bounds.x + bounds.w - cx];
    let edge = distances.iter().enumerate().min_by(|a, b| a.1.total_cmp(b.1)).map(|(i, _)| i).unwrap_or(0);
    let (x, y) = match edge {
        0 => (cx - w / 2.0, rect.y - h - gap),
        1 => (cx - w / 2.0, rect.y + rect.h + gap),
        2 => (rect.x + rect.w + gap, cy - h / 2.0),
        _ => (rect.x - w - gap, cy - h / 2.0),
    };
    clamp_in_screen(bounds, x, y, w, h)
}

fn backdrop(r: panel::Rendered, theme: Theme, scale: f32, corner: f32) -> panel::Rendered {
    #[cfg(windows)]
    { panel::with_background(r, theme, scale, corner) }
    #[cfg(target_os = "macos")]
    { let _ = (theme, scale, corner); r }
}

#[cfg(target_os = "macos")]
struct EmphasisTimer(objc2::rc::Retained<objc2_foundation::NSTimer>);
#[cfg(target_os = "macos")]
impl Drop for EmphasisTimer {
    fn drop(&mut self) { self.0.invalidate(); }
}

#[cfg(windows)]
struct EmphasisTimer(std::sync::Arc<std::sync::atomic::AtomicBool>);
#[cfg(windows)]
impl EmphasisTimer {
    fn start(app: &AppHandle) -> Self {
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let cancelled = stop.clone();
        let app = app.clone();
        std::thread::spawn(move || {
            // 짧게 나눠 기다려 호버가 끝난 뒤 스레드도 곧바로 종료한다.
            while !cancelled.load(Ordering::Relaxed) {
                for _ in 0..30 {
                    std::thread::sleep(std::time::Duration::from_millis(50));
                    if cancelled.load(Ordering::Relaxed) { return; }
                }
                let cancelled = cancelled.clone();
                let _ = app.run_on_main_thread(move || {
                    if !cancelled.load(Ordering::Relaxed) {
                        crate::OVERLAY.with(|o| o.borrow_mut().cycle_hover());
                    }
                });
            }
        });
        Self(stop)
    }
}
#[cfg(windows)]
impl Drop for EmphasisTimer {
    fn drop(&mut self) { self.0.store(true, Ordering::Relaxed); }
}

/// Windows 메뉴는 별도 창이다. 메뉴의 실제 영역 옆에 카드를 놓고 메뉴가 닫힐 때 함께 닫는다.
#[cfg(windows)]
pub fn show_menu(app: &AppHandle, rect: Rect, together: bool) {
    if menu_tracking() { return; }
    menu_opening();
    if together { toggle_card(app, rect); }
    MENU_TRACKING.store(1, Ordering::Relaxed);
    if let Some(tray) = app.tray_by_id(crate::TRAY_ID) {
        let _ = tray.with_inner_tray_icon(|t| t.show_menu());
    }
    MENU_TRACKING.store(0, Ordering::Relaxed);
    menu_opening();
    // 고른 항목은 메뉴가 닫힌 뒤 WM_COMMAND로 따로 온다. 여기서 바로 메뉴를 바꾸면 새 메뉴에서 옛 항목 번호를
    // 못 찾아 선택이 버려졌다(설정·종료 등 무반응). 그 메시지가 처리된 뒤에 바꾼다.
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(300));
        let h = app.clone();
        let _ = app.run_on_main_thread(move || {
            if menu_tracking() { return; }
            crate::menu::rebuild(&h);
            crate::redraw(&h);
        });
    });
}

#[cfg(windows)]
fn position_beside_menu(p: &mut Panels) {
    let Some((mx, my, mw, mh)) = um_platform::mouse::menu_frame() else { return };
    let Some((d, _, _)) = screen_of(&p.displays, mx + mw / 2.0, -my - mh / 2.0) else { return };
    let (w, h) = p.card.size();
    let (left, _) = screen_top(d);
    let gap = BAR_GAP * d.scale;
    let x = if mx - gap - w >= left { mx - gap - w } else { mx + mw + gap };
    let (x, y) = clamp_to_screen(d, x, -my - h, w, h);
    p.card.move_to(x, y);
}

/// 네이티브 메뉴가 트레이 내부를 빌린 동안에는 메뉴 교체를 닫힌 뒤로 미룬다.
pub fn menu_tracking() -> bool { MENU_TRACKING.load(Ordering::Relaxed) > 0 }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 작업표시줄_네_방향과_혼합_dpi_음수_원점에서_카드를_화면_안에_놓는다() {
        for scale in [1.0, 1.25, 1.5, 2.0] {
            let bounds = Rect { x: -1920.0, y: -1080.0, w: 1920.0, h: 1080.0 };
            let size = 24.0 * scale;
            let (w, h) = (320.0 * scale, 240.0 * scale);
            let trays = [
                Rect { x: -300.0, y: -size, w: size, h: size },
                Rect { x: -300.0, y: -1080.0, w: size, h: size },
                Rect { x: -1920.0, y: -500.0, w: size, h: size },
                Rect { x: -size, y: -500.0, w: size, h: size },
            ];
            for (edge, tray) in trays.into_iter().enumerate() {
                let (x, y) = windows_tray_position(bounds, tray, w, h, 6.0 * scale);
                assert!(x >= bounds.x && x + w <= bounds.x + bounds.w);
                assert!(y >= bounds.y && y + h <= bounds.y + bounds.h);
                match edge {
                    0 => assert!(y + h < tray.y),
                    1 => assert!(y > tray.y + tray.h),
                    2 => assert!(x > tray.x + tray.w),
                    _ => assert!(x + w < tray.x),
                }
            }
        }
    }
}
