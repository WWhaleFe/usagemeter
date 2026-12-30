//! 다른 앱 창의 상태(맥 `scene`과 같은 이름): 열린 메뉴, 전체 화면.

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GWL_STYLE, GetClassNameW, GetForegroundWindow, GetWindowLongPtrW, GetWindowRect, IsWindowVisible, WS_CAPTION,
};
use windows::core::w;

/// 화면 상태. `display` = 그 화면의 [x, y, 폭, 높이](가상 화면 물리 픽셀).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Scene {
    /// 메뉴가 열려 있다.
    pub menu_open: bool,
    /// 이 화면이 전체 화면 앱이다.
    pub full_screen: bool,
}

pub fn scene(display: [f64; 4]) -> Scene {
    // 표준 메뉴 창의 클래스 이름.
    let menu = unsafe { FindWindowW(w!("#32768"), None) }.is_ok_and(|h| unsafe { IsWindowVisible(h) }.as_bool());
    Scene { menu_open: menu, full_screen: full_screen(unsafe { GetForegroundWindow() }, display) }
}

fn full_screen(h: HWND, [x, y, w, h_px]: [f64; 4]) -> bool {
    if h.is_invalid() { return false; }
    let mut r = RECT::default();
    if unsafe { GetWindowRect(h, &mut r) }.is_err() { return false; }
    let covers = r.left as f64 <= x && r.top as f64 <= y && r.right as f64 >= x + w && r.bottom as f64 >= y + h_px;
    // 작업 표시줄이 숨은 화면에서 최대화한 창도 화면을 채우지만 제목 줄이 있다.
    let titled = unsafe { GetWindowLongPtrW(h, GWL_STYLE) } as u32 & WS_CAPTION.0 == WS_CAPTION.0;
    let mut buf = [0u16; 32];
    let n = unsafe { GetClassNameW(h, &mut buf) } as usize;
    let class = String::from_utf16_lossy(&buf[..n]);
    covers && !titled && !["Progman", "WorkerW", "Shell_TrayWnd", "Shell_SecondaryTrayWnd"].contains(&class.as_str())
}
