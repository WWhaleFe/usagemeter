//! 작업 표시줄의 색(맥 `wallpaper`와 같은 이름). 화면에 보이는 색을 그대로 읽어 상자를 "작업 표시줄과 같은 색"으로 칠한다.

use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, GdiFlush, GetDC, HGDIOBJ,
    MONITOR_DEFAULTTONEAREST, MonitorFromPoint, ReleaseDC, SRCCOPY, SelectObject,
};
use windows::Win32::UI::WindowsAndMessaging::GetWindowRect;

pub use crate::strip::{CELLS, Strip};

/// 물리 픽셀 (x, y)가 있는 화면의 작업 표시줄 색("#rrggbb")과 시스템이 어두운지. 색이 바뀌었는지 보는 열쇠로도 쓴다.
pub fn source(x: f64, y: f64) -> Option<(String, bool)> {
    let dark = super::slime::personalize("SystemUsesLightTheme") == Some(0);
    let monitor = unsafe { MonitorFromPoint(POINT { x: x as i32, y: y as i32 }, MONITOR_DEFAULTTONEAREST) };
    let [r, g, b] = super::overlay::taskbar_on(monitor).and_then(sample).unwrap_or(if dark { [0x20; 3] } else { [0xee; 3] });
    Some((format!("#{r:02x}{g:02x}{b:02x}"), dark))
}

/// 작업 표시줄 안쪽 가장자리의 한 줄을 읽어 밝기가 가운데인 색을 고른다(아이콘이 걸려도 바탕색이 나온다).
fn sample(bar: HWND) -> Option<[u8; 3]> {
    let mut r = RECT::default();
    unsafe { GetWindowRect(bar, &mut r) }.ok()?;
    let (w, h) = (r.right - r.left, r.bottom - r.top);
    // 자동 숨김으로 내려가 있으면 읽을 것이 없다.
    if w.min(h) < 12 { return None; }
    let (x, y, w, h) = if w > h { (r.left, r.top + 4, w, 1) } else { (r.left + 4, r.top, 1, h) };
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default()
        },
        ..Default::default()
    };
    let mut colors: Vec<[u8; 3]> = unsafe {
        let screen = GetDC(None);
        let mem = CreateCompatibleDC(Some(screen));
        let mut bits = std::ptr::null_mut();
        let read = CreateDIBSection(Some(screen), &info, DIB_RGB_COLORS, &mut bits, None, 0).ok().and_then(|bmp| {
            let old = SelectObject(mem, HGDIOBJ(bmp.0));
            let copied = BitBlt(mem, 0, 0, w, h, Some(screen), x, y, SRCCOPY).is_ok() && GdiFlush().as_bool();
            // 픽셀은 BGRA 순서다.
            let out = copied.then(|| std::slice::from_raw_parts(bits as *const [u8; 4], (w * h) as usize).iter().map(|p| [p[2], p[1], p[0]]).collect());
            SelectObject(mem, old);
            let _ = DeleteObject(HGDIOBJ(bmp.0));
            out
        });
        let _ = DeleteDC(mem);
        ReleaseDC(None, screen);
        read?
    };
    let mid = colors.len() / 2;
    Some(*colors.select_nth_unstable_by_key(mid, |c| c.iter().map(|v| *v as u32).sum::<u32>()).1)
}

/// `source`가 읽은 색을 띠로.
pub fn strip(color: &str, _dark: bool, _w: f64, _h: f64, _bar: f64) -> Option<Strip> {
    let v = u32::from_str_radix(color.strip_prefix('#')?, 16).ok()?;
    Some(Strip { rgba: [(v >> 16) as u8, (v >> 8) as u8, v as u8, 255].repeat(CELLS) })
}
