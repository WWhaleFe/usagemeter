//! Windows 솟는 상자 창(맥 `slime`과 같은 이름). 테두리 띠와 같은 레이어드 창에 매 틀 완성한 그림을 올린다.
//! 창은 상자가 놓인 자리만 차지하고, 평소 마우스를 통과시키다가 커서가 상자 위에 있을 때만 클릭을 받는다.
//! 유리와 뒤 배경 흐림은 없다: 레이어드 창에는 모양대로 흐리게 하는 방법이 없어 투명도만 지원한다.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use tiny_skia::Mask;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::UI::WindowsAndMessaging::{
    PostMessageW, SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
};
use windows::core::{BOOL, HSTRING};

use super::{grab, msg};
use super::overlay::{Order, OverlayStrip, Surface};
use crate::{PlatformError, StripFrame, soft};

/// 상자 뒤에 까는 시스템 재질. Windows에서는 모두 없는 것으로 본다.
#[derive(Debug, Clone, PartialEq)]
pub enum Backdrop { None, Blur { dark: bool }, Glass { dark: bool } }

struct Item { img: soft::Image, z: f64 }

pub struct SlimeWindow {
    strip: OverlayStrip,
    screen: StripFrame,
    scale: f64,
    fill: [f64; 4],
    items: HashMap<String, Item>,
    interactive: bool,
    catch: Option<[f64; 4]>,
    hook: Option<grab::Hook>,
    visible: Cell<bool>,
    /// 틀마다 다시 쓰는 그림 자리. 숨기면 놓는다.
    canvas: RefCell<(Option<Surface>, Option<Mask>)>,
}

impl SlimeWindow {
    /// 숨긴 채로 만든다. 메인 스레드에서만.
    pub fn new() -> Result<Self, PlatformError> {
        let screen = StripFrame { x: 0.0, y: 0.0, w: 1.0, h: 1.0 };
        let strip = OverlayStrip::new(screen)?;
        strip.set_order(Order::Box);
        Ok(Self { strip, screen, scale: 1.0, fill: [0.0; 4], items: HashMap::new(), interactive: false, catch: None, hook: None, visible: Cell::new(false), canvas: Default::default() })
    }

    /// 상자가 놓일 화면(물리 픽셀).
    pub fn place(&mut self, f: StripFrame, scale: f64) { (self.screen, self.scale) = (f, scale); }

    /// 작업 표시줄 뒤에서 솟을지.
    pub fn set_under(&self, dock: bool, menu: bool) {
        self.strip.set_order(if dock || menu { Order::UnderTaskbar } else { Order::Box });
    }

    pub fn set_look(&mut self, fill: [f64; 4], _backdrop: Backdrop, _rim: bool) { self.fill = fill; }

    pub fn set_glow(&mut self, _power: f64, _width: f64) {}

    /// 한 틀: 윤곽(닫힌 다각형들), 내용 투명도, 항목 자리(열쇠, x, y. 화면 안 pt)를 한 번에 바꾼다.
    pub fn frame(&self, outline: &[Vec<(f64, f64)>], _rim: &[Vec<(f64, f64)>], _work: [f64; 4], alpha: f64, items: &[(&str, f64, f64)]) {
        let mut list: Vec<_> = items.iter().filter_map(|(k, x, y)| self.items.get(*k).map(|i| (i.z, (&i.img, *x, *y)))).collect();
        list.sort_by(|a, b| a.0.total_cmp(&b.0));
        let list: Vec<_> = list.into_iter().map(|i| i.1).collect();
        let Some(f) = soft::frame(outline, self.scale, (self.screen.w, self.screen.h), self.catch) else { return self.clear() };
        let (surface, mask) = &mut *self.canvas.borrow_mut();
        if surface.as_ref().is_none_or(|s| (s.w, s.h) != (f.w, f.h)) { *surface = Surface::new(f.w, f.h).ok(); }
        let Some(s) = surface else { return };
        f.paint(s.pixels(), mask, self.scale, &soft::Content { fill: self.fill, alpha, items: &list, catch: self.catch });
        let _ = self.strip.present_surface(self.screen.x as i32 + f.x, self.screen.y as i32 + f.y, s);
    }

    /// 아무것도 보이지 않는 한 점만 남긴다.
    fn clear(&self) {
        let _ = self.strip.present_at(StripFrame { w: 1.0, h: 1.0, ..self.screen }, &[0; 4], 1, 1);
    }

    /// 항목 그림(미리곱한 RGBA)을 새로 올린다. 그림은 이미 화면 픽셀 크기다.
    pub fn set_item(&mut self, key: &str, rgba: &[u8], w: u32, h: u32, _scale: f64) -> Result<(), PlatformError> {
        let img = soft::Image::from_rgba(rgba, w, h)
            .ok_or(PlatformError::BadPixels { got: rgba.len(), expected: w as usize * h as usize * 4 })?;
        let z = self.items.get(key).map_or(0.0, |i| i.z);
        self.items.insert(key.to_string(), Item { img, z });
        Ok(())
    }

    /// 목록에 없는 항목을 뺀다.
    pub fn retain_items(&mut self, keep: impl Fn(&str) -> bool) { self.items.retain(|k, _| keep(k)); }

    /// 끄는 항목을 다른 항목 위로 올린다.
    pub fn set_z(&mut self, key: &str, z: f64) {
        if let Some(i) = self.items.get_mut(key) { i.z = z; }
    }

    /// 투명한 곳의 클릭도 받을 자리(화면 안 pt). 레이어드 창은 완전히 투명한 픽셀의 클릭을 뒤로 흘린다.
    pub fn set_catch(&mut self, r: Option<[f64; 4]>) { self.catch = r; }

    /// 커서가 있는 이 자리(화면 안 pt)의 클릭을 작업 표시줄보다 먼저 받는다. 훅은 처음 쓸 때 걸어 숨길 때 푼다.
    pub fn set_grab(&mut self, at: Option<(f64, f64)>) {
        if at.is_some() && self.hook.is_none() { self.hook = grab::Hook::start(); }
        if self.hook.is_some() {
            grab::set_spot(at.map(|(x, y)| (self.screen.x + x * self.scale, self.screen.y + y * self.scale, 16.0 * self.scale)));
        }
    }

    pub fn has_item(&self, key: &str) -> bool { self.items.contains_key(key) }

    /// 클릭을 받을지(커서가 상자 위) 뒤 창으로 흘릴지.
    pub fn set_interactive(&mut self, on: bool) {
        if on != self.interactive {
            self.interactive = on;
            self.strip.set_click_through(!on);
        }
    }

    pub fn show(&self) {
        self.visible.set(true);
        self.strip.show();
    }

    /// 숨기고 그림을 놓는다.
    pub fn hide(&mut self) {
        self.set_interactive(false);
        self.catch = None;
        self.hook = None;
        self.visible.set(false);
        self.strip.hide();
        self.items.clear();
        self.canvas.take();
        // 다음에 보일 때 앞의 그림이 비치지 않게 한다.
        self.clear();
    }

    pub fn is_visible(&self) -> bool { self.visible.get() }
}

pub fn glass_supported() -> bool { false }

/// HKCU 개인 설정의 숫자 값.
pub(super) fn personalize(name: &str) -> Option<u32> {
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
    let (mut v, mut n) = (0u32, size_of::<u32>() as u32);
    let r = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, windows::core::w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            &HSTRING::from(name), RRF_RT_REG_DWORD, None, Some((&raw mut v).cast()), Some(&mut n))
    };
    r.is_ok().then_some(v)
}

/// 시스템 접근성 설정: (애니메이션 끄기, 투명 효과 끄기).
pub fn reduce_flags() -> (bool, bool) {
    let mut on = BOOL(1);
    let read = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some((&raw mut on).cast()), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) };
    (read.is_ok() && !on.as_bool(), personalize("EnableTransparency") == Some(0))
}

/// 단조 증가 시각(초).
pub fn media_time() -> f64 {
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

type Tick = (Rc<RefCell<dyn FnMut(f64)>>, Arc<AtomicBool>);

thread_local! {
    static TICKS: RefCell<HashMap<usize, Tick>> = RefCell::new(HashMap::new());
    static NEXT: Cell<usize> = const { Cell::new(1) };
}

/// 화면 주기에 맞춰 부르는 시계. 버리면 멈춘다. 상자가 닫혀 있을 때는 두지 않는다.
/// 따로 도는 스레드가 화면 주기를 기다려 메인 스레드에 알린다. 앞의 알림을 처리하기 전에는 또 보내지 않는다.
pub struct Ticker { id: usize, stop: Arc<AtomicBool> }

impl Ticker {
    /// 화면 주기로 `f(시각 초)`를 부른다. 메인 스레드에서만.
    pub fn start(_x: f64, _y: f64, f: impl FnMut(f64) + 'static) -> Option<Self> {
        let hwnd = msg::window()?.0 as isize;
        let id = NEXT.with(|n| n.replace(n.get() + 1));
        let (stop, waiting) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
        TICKS.with(|t| t.borrow_mut().insert(id, (Rc::new(RefCell::new(f)), waiting.clone())));
        let done = stop.clone();
        std::thread::spawn(move || {
            let mut early = 0;
            while !done.load(Ordering::Relaxed) {
                let began = Instant::now();
                // 화면이 꺼지거나 원격이면 기다리지 않고 바로 돌아오므로 스스로 쉰다.
                // 한두 번 일찍 돌아온 것은 화면 주기 직전에 부른 것이라, 그때 쉬면 틀을 건너뛴다.
                let failed = unsafe { DwmFlush() }.is_err();
                early = if began.elapsed() < Duration::from_millis(1) { early + 1 } else { 0 };
                if failed || early > 3 { std::thread::sleep(Duration::from_millis(15)); }
                if waiting.swap(true, Ordering::AcqRel) { continue; }
                if unsafe { PostMessageW(Some(HWND(hwnd as *mut _)), msg::WM_TICK, WPARAM(id), LPARAM(media_time().to_bits() as isize)) }.is_err() { waiting.store(false, Ordering::Release); }
            }
        });
        Some(Self { id, stop })
    }
}

impl Drop for Ticker {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        TICKS.with(|t| t.borrow_mut().remove(&self.id));
    }
}

/// `at`은 화면 주기가 온 시각이다. 메인 스레드가 늦게 받아도 움직임의 간격은 고르게 한다.
pub(super) fn fire(id: usize, at: f64) {
    let Some((f, waiting)) = TICKS.with(|t| t.borrow().get(&id).cloned()) else { return };
    // 앞 틀이 아직 끝나지 않았으면(중첩된 메시지 고리) 건너뛴다.
    if let Ok(mut f) = f.try_borrow_mut() { f(at); }
    waiting.store(false, Ordering::Release);
}
