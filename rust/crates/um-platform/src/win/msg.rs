//! 단축키와 틀 알림을 받는 보이지 않는 창. 메인 스레드에 하나 두고, 트레이 메뉴가 열려 메시지 고리가 바뀌어도 그대로 받는다.

use std::cell::Cell;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, HWND_MESSAGE, RegisterClassW, WINDOW_EX_STYLE, WINDOW_STYLE, WM_APP, WM_HOTKEY, WM_TIMER, WNDCLASSW,
};
use windows::core::w;

/// 새 틀을 그릴 때(wparam = `Ticker` 번호).
pub const WM_TICK: u32 = WM_APP + 1;

thread_local! { static WINDOW: Cell<Option<HWND>> = const { Cell::new(None) }; }

unsafe extern "system" fn wndproc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_HOTKEY => super::keys::fire(w.0 as i32),
        WM_TIMER => super::keys::poll_delete(w.0),
        WM_TICK => super::slime::fire(w.0, f64::from_bits(l.0 as u64)),
        _ => return unsafe { DefWindowProcW(h, m, w, l) },
    }
    LRESULT(0)
}

/// 부른 스레드의 알림 창(처음 부를 때 만든다). 메인 스레드에서만 부른다.
pub fn window() -> Option<HWND> {
    if let Some(h) = WINDOW.get() { return Some(h); }
    let class = w!("UsageMeterMessages");
    let hwnd = unsafe {
        let inst = GetModuleHandleW(None).ok()?;
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(wndproc), hInstance: inst.into(), lpszClassName: class, ..Default::default() });
        CreateWindowExW(WINDOW_EX_STYLE(0), class, w!("UsageMeter"), WINDOW_STYLE(0), 0, 0, 0, 0, Some(HWND_MESSAGE), None, Some(inst.into()), None).ok()?
    };
    WINDOW.set(Some(hwnd));
    Some(hwnd)
}
