//! Windows 테두리 띠 창. 클릭 통과·최상위·작업표시줄에 안 보이는 레이어드 창에
//! `UpdateLayeredWindow`로 픽셀별 알파를 올린다(계획서 5-2, 6장).
//! 띠와 패널은 그린 뒤 DIB를 바로 지운다: DWM이 사본을 가진다(계획서 4-3 ②). 솟는 상자만 떠 있는 동안 다시 쓴다.
//!
//! 작업 표시줄도 "항상 위" 창이라, 작업 표시줄을 누르거나 자동 숨김에서 다시 나타나면 그쪽이 맨 앞으로 오고
//! 띠가 그 뒤로 숨는다. `keep_strips_on_top`이 작업 표시줄·앞 창이 바뀌는 순간을 받아 띠를 다시 맨 앞으로 올린다.

use std::sync::{Mutex, Once};

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION, CreateCompatibleDC, CreateDIBSection,
    DIB_RGB_COLORS, DeleteDC, DeleteObject, HBITMAP, HDC, HGDIOBJ, HMONITOR, MONITOR_DEFAULTTONEAREST, MonitorFromWindow, SelectObject,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, HWND_TOPMOST, IDC_ARROW, LoadCursorW, RegisterClassW, SW_HIDE, SW_SHOWNOACTIVATE,
    SWP_NOACTIVATE, SetWindowPos, ShowWindow, ULW_ALPHA, UpdateLayeredWindow, WNDCLASSW, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::core::w;

use crate::{PlatformError, StripFrame};

const CLASS: windows::core::PCWSTR = w!("UsageMeterOverlayStrip");
static REGISTER: Once = Once::new();
/// 다시 올릴 때의 순서. 뒤에 적은 것이 앞에 놓인다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Order {
    /// 작업 표시줄 바로 뒤.
    UnderTaskbar,
    Strip,
    /// 솟는 상자.
    Box,
    /// 정보 패널(호버·카드).
    Panel,
}

/// 살아 있는 띠 창(HWND 값, 순서). 작업 표시줄보다 앞으로 다시 올릴 대상.
static STRIPS: Mutex<Vec<(isize, Order)>> = Mutex::new(Vec::new());
static HOOK: Once = Once::new();

/// 보이는 띠 창을 모두 "항상 위" 무리의 맨 앞으로 다시 올린다(포커스·위치·크기는 그대로).
pub fn raise_strips() {
    use windows::Win32::UI::WindowsAndMessaging::IsWindowVisible;
    let mut list = STRIPS.lock().map(|v| v.clone()).unwrap_or_default();
    list.sort_by_key(|&(_, order)| order);
    for (h, order) in list {
        let hwnd = HWND(h as *mut core::ffi::c_void);
        unsafe {
            if IsWindowVisible(hwnd).as_bool() { raise(hwnd, order); }
        }
    }
}

/// 자리와 크기는 그대로 두고 "항상 위" 무리의 맨 앞(또는 작업 표시줄 바로 뒤)으로 옮긴다.
fn raise(hwnd: HWND, order: Order) {
    use windows::Win32::UI::WindowsAndMessaging::{SWP_NOMOVE, SWP_NOOWNERZORDER, SWP_NOSIZE};
    let bar = (order == Order::UnderTaskbar).then(|| taskbar_on(unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) })).flatten();
    let _ = unsafe { SetWindowPos(hwnd, Some(bar.unwrap_or(HWND_TOPMOST)), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER) };
}

/// 그 화면의 작업 표시줄 창.
pub(crate) fn taskbar_on(monitor: HMONITOR) -> Option<HWND> {
    use windows::Win32::UI::WindowsAndMessaging::FindWindowExW;
    for class in [w!("Shell_TrayWnd"), w!("Shell_SecondaryTrayWnd")] {
        let mut after = None;
        while let Ok(h) = unsafe { FindWindowExW(None, after, class, None) } {
            if unsafe { MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST) } == monitor { return Some(h); }
            after = Some(h);
        }
    }
    None
}

fn is_taskbar(hwnd: HWND) -> bool {
    use windows::Win32::UI::WindowsAndMessaging::GetClassNameW;
    let mut buf = [0u16; 64];
    let n = unsafe { GetClassNameW(hwnd, &mut buf) } as usize;
    let name = String::from_utf16_lossy(&buf[..n.min(buf.len())]);
    name == "Shell_TrayWnd" || name == "Shell_SecondaryTrayWnd"
}

unsafe extern "system" fn on_win_event(
    _hook: windows::Win32::UI::Accessibility::HWINEVENTHOOK, event: u32, hwnd: HWND, id_object: i32, _child: i32, _thread: u32, _time: u32,
) {
    use windows::Win32::UI::WindowsAndMessaging::{EVENT_SYSTEM_FOREGROUND, OBJID_WINDOW};
    if hwnd.is_invalid() || id_object != OBJID_WINDOW.0 { return; }
    // 앞 창이 바뀌면(작업 표시줄을 누른 경우 포함) 언제나, 그 밖의 표시·순서·위치 변화는 작업 표시줄일 때만.
    if event == EVENT_SYSTEM_FOREGROUND { watch_taskbar(); }
    if event == EVENT_SYSTEM_FOREGROUND || is_taskbar(hwnd) { raise_strips(); }
}

/// 작업 표시줄이 앞으로 오는 순간마다 띠를 다시 맨 앞으로 올리는 훅을 건다. 메시지 루프가 있는
/// 메인 스레드에서 한 번 부른다(여러 번 불러도 한 번만 건다).
pub fn keep_strips_on_top() {
    use windows::Win32::UI::Accessibility::SetWinEventHook;
    use windows::Win32::UI::WindowsAndMessaging::{EVENT_SYSTEM_FOREGROUND, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS};
    HOOK.call_once(|| {
        let _ = unsafe { SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, None, Some(on_win_event), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS) };
        watch_taskbar();
    });
}

/// 작업 표시줄의 표시·순서·위치 변화를 받는다. 모든 앱의 것을 받으면 마우스가 움직일 때마다 메인 스레드가 깨어나
/// 상자의 움직임이 밀리므로, 작업 표시줄이 있는 스레드의 것만 받는다. 탐색기가 다시 켜지면 스레드가 바뀌어 다시 건다.
fn watch_taskbar() {
    use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
    use windows::Win32::UI::WindowsAndMessaging::{
        EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_SHOW, FindWindowW, GetWindowThreadProcessId, WINEVENT_OUTOFCONTEXT,
    };
    thread_local! { static ON: std::cell::Cell<(u32, HWINEVENTHOOK)> = const { std::cell::Cell::new((0, HWINEVENTHOOK(std::ptr::null_mut()))) }; }
    let Ok(bar) = (unsafe { FindWindowW(w!("Shell_TrayWnd"), None) }) else { return };
    let mut pid = 0;
    let thread = unsafe { GetWindowThreadProcessId(bar, Some(&mut pid)) };
    let (old, hook) = ON.get();
    if thread == 0 || thread == old { return; }
    unsafe {
        if !hook.is_invalid() { let _ = UnhookWinEvent(hook); }
        // SHOW(0x8002)부터 LOCATIONCHANGE(0x800B)까지(REORDER 포함): 자동 숨김 작업 표시줄이 나타나거나 앞으로 올라오는 경우.
        let new = SetWinEventHook(EVENT_OBJECT_SHOW, EVENT_OBJECT_LOCATIONCHANGE, None, Some(on_win_event), pid, thread, WINEVENT_OUTOFCONTEXT);
        ON.set((if new.is_invalid() { 0 } else { thread }, new));
    }
}

unsafe extern "system" fn wndproc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe { DefWindowProcW(h, m, w, l) }
}

fn os(e: windows::core::Error) -> PlatformError {
    PlatformError::Os(e.to_string())
}

/// 창에 올릴 그림을 그리는 자리(미리곱한 BGRA, 위에서 아래로). 크기가 같으면 여러 틀에 다시 쓴다.
pub(crate) struct Surface { dc: HDC, dib: HBITMAP, old: HGDIOBJ, bits: *mut [u8; 4], pub w: u32, pub h: u32 }

impl Surface {
    pub fn new(w: u32, h: u32) -> Result<Self, PlatformError> {
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w as i32,
                biHeight: -(h as i32), // 위에서 아래로
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        unsafe {
            let dc = CreateCompatibleDC(None);
            let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
            let dib = CreateDIBSection(Some(dc), &bmi, DIB_RGB_COLORS, &mut bits, None, 0).map_err(|e| {
                let _ = DeleteDC(dc);
                os(e)
            })?;
            let old = SelectObject(dc, HGDIOBJ(dib.0));
            Ok(Self { dc, dib, old, bits: bits.cast(), w, h })
        }
    }

    pub fn pixels(&mut self) -> &mut [[u8; 4]] {
        unsafe { std::slice::from_raw_parts_mut(self.bits, self.w as usize * self.h as usize) }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(HGDIOBJ(self.dib.0));
            let _ = DeleteDC(self.dc);
        }
    }
}

pub struct OverlayStrip {
    hwnd: HWND,
    frame: StripFrame,
}

impl OverlayStrip {
    /// 띠 창을 만든다(아직 보이지 않음). 프로세스는 Per-Monitor v2 DPI 인식이어야 한다(앱 매니페스트).
    pub fn new(frame: StripFrame) -> Result<Self, PlatformError> {
        unsafe {
            let inst = GetModuleHandleW(None).map_err(os)?;
            REGISTER.call_once(|| {
                let wc = WNDCLASSW { lpfnWndProc: Some(wndproc), hInstance: inst.into(), lpszClassName: CLASS, hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(), ..Default::default() };
                RegisterClassW(&wc);
            });
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                CLASS,
                w!("UsageMeter"),
                WS_POPUP,
                frame.x as i32,
                frame.y as i32,
                frame.w as i32,
                frame.h as i32,
                None,
                None,
                Some(inst.into()),
                None,
            )
            .map_err(os)?;
            if let Ok(mut v) = STRIPS.lock() { v.push((hwnd.0 as isize, Order::Strip)); }
            Ok(Self { hwnd, frame })
        }
    }

    pub fn set_frame(&mut self, frame: StripFrame) {
        self.frame = frame;
        unsafe {
            let _ = SetWindowPos(self.hwnd, Some(HWND_TOPMOST), frame.x as i32, frame.y as i32, frame.w as i32, frame.h as i32, SWP_NOACTIVATE);
        }
    }

    /// 미리곱한 RGBA 픽셀을 올린다(Windows는 BGRA라 순서를 바꿔 복사). `scale`은 Windows에선 쓰지 않는다
    /// (프레임이 이미 물리 픽셀).
    pub fn present(&self, rgba_premul: &[u8], width_px: u32, height_px: u32, _scale: f64) -> Result<(), PlatformError> {
        self.present_at(self.frame, rgba_premul, width_px, height_px)
    }

    /// `at` 자리로 옮기면서 그림을 바꾼다(한 번에 바뀌어 어긋난 틀이 보이지 않는다).
    pub(crate) fn present_at(&self, at: StripFrame, rgba_premul: &[u8], width_px: u32, height_px: u32) -> Result<(), PlatformError> {
        let expected = width_px as usize * height_px as usize * 4;
        if rgba_premul.len() != expected {
            return Err(PlatformError::BadPixels { got: rgba_premul.len(), expected });
        }
        let mut s = Surface::new(width_px, height_px)?;
        for (d, s) in s.pixels().iter_mut().zip(rgba_premul.as_chunks::<4>().0) { *d = [s[2], s[1], s[0], s[3]]; }
        self.present_surface(at.x as i32, at.y as i32, &s)
    }

    /// 다 그린 그림을 화면의 (x, y)에 올린다.
    pub(crate) fn present_surface(&self, x: i32, y: i32, s: &Surface) -> Result<(), PlatformError> {
        let (pos, src) = (POINT { x, y }, POINT { x: 0, y: 0 });
        let size = SIZE { cx: s.w as i32, cy: s.h as i32 };
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
        unsafe { UpdateLayeredWindow(self.hwnd, None, Some(&pos), Some(&size), Some(s.dc), Some(&src), COLORREF(0), Some(&blend), ULW_ALPHA) }.map_err(os)
    }

    /// 정보 패널로 쓰는 창이라고 표시한다(다시 올릴 때 테두리 띠보다 앞에 둔다).
    pub(crate) fn mark_panel(&self) { self.set_order(Order::Panel); }

    /// 다른 창과의 앞뒤 순서. 바뀌면 바로 옮긴다.
    pub(crate) fn set_order(&self, order: Order) {
        let Ok(mut v) = STRIPS.lock() else { return };
        let Some(h) = v.iter_mut().find(|h| h.0 == self.hwnd.0 as isize) else { return };
        if h.1 == order { return; }
        h.1 = order;
        drop(v);
        raise(self.hwnd, order);
    }

    /// 마우스를 뒤 창으로 흘릴지 이 창이 받을지.
    pub(crate) fn set_click_through(&self, on: bool) {
        use windows::Win32::UI::WindowsAndMessaging::{GWL_EXSTYLE, GetWindowLongPtrW, SetWindowLongPtrW};
        unsafe {
            let bit = WS_EX_TRANSPARENT.0 as isize;
            let old = GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE);
            SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, if on { old | bit } else { old & !bit });
        }
    }

    pub fn show(&self) {
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
        }
        let order = STRIPS.lock().ok().and_then(|v| v.iter().find(|h| h.0 == self.hwnd.0 as isize).map(|h| h.1));
        raise(self.hwnd, order.unwrap_or(Order::Strip));
    }

    pub fn hide(&self) {
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }
}

impl Drop for OverlayStrip {
    fn drop(&mut self) {
        if let Ok(mut v) = STRIPS.lock() { v.retain(|h| h.0 != self.hwnd.0 as isize); }
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}
