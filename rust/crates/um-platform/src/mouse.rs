//! 전역 마우스 위치 감시(호버 판정용, 계획서 5-4).
//! - macOS: NSEvent 전역·로컬 mouseMoved 감시(Swift HoverInfoController.swift:73-78와 같음, 권한 불필요). 콜백은 메인 스레드.
//! - Windows: `GetCursorPos`·버튼 상태 폴링. 정지 중에도 패널 위치를 갱신하며 콜백은 별도 스레드.
//!
//! 좌표는 OS 전역 좌표(`display::DisplayInfo::to_local`로 화면 안 좌표로 바꾼다).

/// 마우스 사건 종류.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseKind {
    Move,
    /// 아무 버튼이나 눌림(패널 바깥 클릭으로 닫기용).
    Down,
    /// 오른쪽 버튼이 눌림.
    RightDown,
}

pub struct MouseMonitor {
    #[cfg(target_os = "macos")]
    monitors: Vec<objc2::rc::Retained<objc2::runtime::AnyObject>>,
    #[cfg(windows)]
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl MouseMonitor {
    /// 마우스가 움직이거나 눌릴 때마다 `f(x, y, 종류)`를 부른다. 돌려받은 값을 버리면 감시가 멈춘다.
    #[cfg(target_os = "macos")]
    pub fn start(f: impl Fn(f64, f64, MouseKind) + Send + Sync + 'static) -> Self {
        use block2::RcBlock;
        use objc2_app_kit::{NSEvent, NSEventMask, NSEventType};
        use std::ptr::NonNull;
        use std::sync::Arc;
        let f = Arc::new(f);
        let mask = NSEventMask::MouseMoved
            | NSEventMask::LeftMouseDragged
            | NSEventMask::LeftMouseDown
            | NSEventMask::RightMouseDown;
        let kind = |e: NonNull<NSEvent>| {
            let t = unsafe { e.as_ref() }.r#type();
            match t { NSEventType::LeftMouseDown => MouseKind::Down, NSEventType::RightMouseDown => MouseKind::RightDown, _ => MouseKind::Move }
        };
        let g = f.clone();
        let global = RcBlock::new(move |e: NonNull<NSEvent>| {
            let p = NSEvent::mouseLocation();
            g(p.x, p.y, kind(e));
        });
        let l = f.clone();
        let local = RcBlock::new(move |e: NonNull<NSEvent>| -> *mut NSEvent {
            let p = NSEvent::mouseLocation();
            l(p.x, p.y, kind(e));
            e.as_ptr()
        });
        let mut monitors = vec![];
        if let Some(m) = NSEvent::addGlobalMonitorForEventsMatchingMask_handler(mask, &global) {
            monitors.push(m);
        }
        if let Some(m) = unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(mask, &local) } {
            monitors.push(m);
        }
        Self { monitors }
    }

    #[cfg(windows)]
    pub fn start(f: impl Fn(f64, f64, MouseKind) + Send + Sync + 'static) -> Self {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicBool, Ordering};
        use windows::Win32::Foundation::POINT;
        use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
        let stop = Arc::new(AtomicBool::new(false));
        let s = stop.clone();
        std::thread::spawn(move || {
            let mut last = (i32::MIN, i32::MIN);
            let mut buttons = 0;
            let mut idle_ticks = 0;
            while !s.load(Ordering::Relaxed) {
                let mut p = POINT::default();
                idle_ticks += 1;
                if unsafe { GetCursorPos(&mut p) }.is_ok() && ((p.x, p.y) != last || idle_ticks >= 6) {
                    idle_ticks = 0;
                    last = (p.x, p.y);
                    f(p.x as f64, p.y as f64, MouseKind::Move);
                }
                use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON, VK_MBUTTON};
                use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_SWAPBUTTON};
                let (mut pressed, mut fresh) = (0u8, 0u8);
                for (i, key) in [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON].iter().enumerate() {
                    let v = unsafe { GetAsyncKeyState(key.0 as i32) };
                    pressed |= ((v < 0) as u8) << i;
                    // 살피는 사이에 눌렀다 뗀 짧은 클릭도 놓치지 않는다.
                    fresh |= ((v & 1 != 0) as u8) << i;
                }
                let (held, taken) = crate::win::grab::buttons();
                (pressed, fresh) = (pressed | held, fresh | taken);
                let new = pressed & !buttons | fresh;
                HELD.store(pressed != 0, std::sync::atomic::Ordering::Relaxed);
                if new != 0 && unsafe { GetCursorPos(&mut p) }.is_ok() {
                    // 물리 단추로 읽히므로 왼손잡이 설정이면 오른쪽 클릭이 0번이다.
                    let right = if unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0 { 1 } else { 2 };
                    f(p.x as f64, p.y as f64, if new == right { MouseKind::RightDown } else { MouseKind::Down });
                }
                buttons = pressed;
                std::thread::sleep(std::time::Duration::from_millis(16));
            }
        });
        Self { stop }
    }
}

impl Drop for MouseMonitor {
    fn drop(&mut self) {
        #[cfg(target_os = "macos")]
        for m in &self.monitors {
            unsafe { objc2_app_kit::NSEvent::removeMonitor(m) };
        }
        #[cfg(windows)]
        self.stop.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

/// 마우스 단추를 누르고 있는지. 감시 스레드만 단추를 묻는다(다른 곳에서 물으면 "짧은 클릭" 기록이 지워진다).
#[cfg(windows)]
pub(crate) static HELD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// 현재 전역 커서 위치. Windows의 y축 변환은 패널 층에서 한 번만 한다.
pub fn cursor_position() -> Option<(f64, f64)> {
    #[cfg(target_os = "macos")]
    {
        let p = objc2_app_kit::NSEvent::mouseLocation();
        Some((p.x, p.y))
    }
    #[cfg(windows)]
    {
        let mut p = windows::Win32::Foundation::POINT::default();
        unsafe { windows::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut p) }.ok()?;
        Some((p.x as f64, p.y as f64))
    }
}

/// 열린 네이티브 팝업 메뉴의 물리 픽셀 영역. 함께 띄운 카드를 옆에 놓는 데 쓴다.
#[cfg(windows)]
pub fn menu_frame() -> Option<(f64, f64, f64, f64)> {
    use windows::Win32::Foundation::RECT;
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, GetWindowRect};
    let hwnd = unsafe { FindWindowW(windows::core::w!("#32768"), None) }.ok()?;
    let mut r = RECT::default();
    unsafe { GetWindowRect(hwnd, &mut r) }.ok()?;
    Some((r.left as f64, r.top as f64, (r.right - r.left) as f64, (r.bottom - r.top) as f64))
}
