//! 버튼 위의 클릭을 작업 표시줄보다 먼저 받는다. 작업 표시줄도 "항상 위" 창이라 스스로 앞으로 나오는 순간이 있어,
//! 창의 앞뒤 순서만으로는 같은 클릭이 그 자리의 프로그램 단추에도 들어간다.
//! 마우스 훅은 상자가 보이는 동안만 걸고, 화면이 바빠도 마우스가 밀리지 않게 따로 도는 스레드에서 받는다.

use std::sync::{Mutex, MutexGuard, mpsc};

use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::{GetCurrentThread, GetCurrentThreadId, SetThreadPriority, THREAD_PRIORITY_HIGHEST};
use windows::Win32::UI::Input::KeyboardAndMouse::GetDoubleClickTime;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, GetSystemMetrics, MSG, MSLLHOOKSTRUCT, PM_NOREMOVE, PeekMessageW, PostThreadMessageW, SM_SWAPBUTTON,
    SetWindowsHookExW, UnhookWindowsHookEx, WH_MOUSE_LL, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MBUTTONUP, WM_QUIT,
    WM_RBUTTONDOWN, WM_RBUTTONUP,
};

use crate::grab::{Button, Grab};

static GRAB: Mutex<Grab> = Mutex::new(Grab::new());

fn state() -> MutexGuard<'static, Grab> { GRAB.lock().unwrap_or_else(|e| e.into_inner()) }

/// 가져온 클릭은 시스템의 단추 상태에 남지 않아 감시 스레드에 따로 알린다: (누르고 있는 단추, 새로 누른 단추).
pub(crate) fn buttons() -> (u8, u8) {
    let mut g = state();
    (g.held, std::mem::take(&mut g.fresh))
}

/// 클릭을 가져올 자리(가운데와 반지름, 화면 px).
pub(super) fn set_spot(spot: Option<(f64, f64, f64)>) { state().spot = spot; }

/// 걸려 있는 마우스 훅. 버리면 풀린다.
pub(super) struct Hook { thread: u32 }

impl Hook {
    pub fn start() -> Option<Self> {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || unsafe {
            let mut m = MSG::default();
            // 끝내라는 메시지를 받을 줄을 먼저 만든다.
            let _ = PeekMessageW(&mut m, None, 0, 0, PM_NOREMOVE);
            let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
            let hook = SetWindowsHookExW(WH_MOUSE_LL, Some(on_mouse), None, 0);
            let _ = tx.send(hook.is_ok().then(|| GetCurrentThreadId()));
            let Ok(hook) = hook else { return };
            while GetMessageW(&mut m, None, 0, 0).0 > 0 {}
            let _ = UnhookWindowsHookEx(hook);
        });
        let thread = rx.recv().ok().flatten()?;
        *state() = Grab::new();
        Some(Self { thread })
    }
}

impl Drop for Hook {
    fn drop(&mut self) {
        let _ = unsafe { PostThreadMessageW(self.thread, WM_QUIT, WPARAM(0), LPARAM(0)) };
        *state() = Grab::new();
    }
}

unsafe extern "system" fn on_mouse(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    let button = match w.0 as u32 {
        WM_LBUTTONDOWN => Some((0, true)),
        WM_LBUTTONUP => Some((0, false)),
        WM_RBUTTONDOWN => Some((1, true)),
        WM_RBUTTONUP => Some((1, false)),
        WM_MBUTTONDOWN => Some((2, true)),
        WM_MBUTTONUP => Some((2, false)),
        _ => None,
    };
    if code >= 0 && let Some((i, down)) = button {
        let e = unsafe { &*(l.0 as *const MSLLHOOKSTRUCT) };
        // 감시 스레드는 물리 단추로 센다. 왼손잡이 설정이면 왼쪽과 오른쪽이 바뀌어 온다.
        let i = if i < 2 && unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0 { 1 - i } else { i };
        let b = Button { bit: 1 << i, down, x: e.pt.x as f64, y: e.pt.y as f64, time: e.time };
        if state().take(b, unsafe { GetDoubleClickTime() }) { return LRESULT(1); }
    }
    unsafe { CallNextHookEx(None, code, w, l) }
}
