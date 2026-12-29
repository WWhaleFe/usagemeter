//! 다른 앱 창의 상태(권한 없이 창 목록에서 읽는 높이와 자리만 쓴다): 열린 메뉴, 전체 화면.

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_core_foundation::CFRetained;
use objc2_core_graphics::{CGWindowListCopyWindowInfo, CGWindowListOption};
use objc2_foundation::{NSArray, NSDictionary, NSNumber, NSString};

/// 메뉴와 Dock 팝업의 창 높이(NSPopUpMenuWindowLevel).
const POPUP_LEVEL: i64 = 101;
const MENU_BAR_LEVEL: i64 = 24;

struct Win { level: i64, x: f64, y: f64, w: f64, h: f64 }

fn windows() -> Vec<Win> {
    let Some(list) = CGWindowListCopyWindowInfo(CGWindowListOption::OptionOnScreenOnly, 0) else { return vec![] };
    // SAFETY: CFArray는 NSArray로, 안의 CFDictionary는 NSDictionary로 그대로 쓸 수 있다.
    let list: &NSArray<NSDictionary<NSString, AnyObject>> = unsafe { &*(CFRetained::as_ptr(&list).as_ptr() as *const _) };
    let num = |v: Option<Retained<AnyObject>>| v.and_then(|v| v.downcast::<NSNumber>().ok()).map_or(0.0, |n| n.doubleValue());
    let (level, bounds) = (NSString::from_str("kCGWindowLayer"), NSString::from_str("kCGWindowBounds"));
    let keys = ["X", "Y", "Width", "Height"].map(NSString::from_str);
    list.iter().filter_map(|d| {
        let b = d.objectForKey(&bounds)?;
        // SAFETY: kCGWindowBounds는 문자열 열쇠의 숫자 사전이다.
        let b: &NSDictionary<NSString, AnyObject> = unsafe { &*(Retained::as_ptr(&b) as *const _) };
        let [x, y, w, h] = [0, 1, 2, 3].map(|i| num(b.objectForKey(&keys[i])));
        Some(Win { level: num(d.objectForKey(&level)) as i64, x, y, w, h })
    }).collect()
}

/// 화면 상태. `display` = 그 화면의 [x, y, 폭, 높이](주 화면 왼쪽 위 원점, pt).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Scene {
    /// 메뉴나 Dock 팝업이 열려 있다.
    pub menu_open: bool,
    /// 이 화면이 전체 화면 앱이다(메뉴바가 없고 창이 화면을 채움).
    pub full_screen: bool,
}

pub fn scene(display: [f64; 4]) -> Scene {
    judge(&windows(), display)
}

fn judge(ws: &[Win], [dx, dy, dw, dh]: [f64; 4]) -> Scene {
    let here = |w: &Win| w.x < dx + dw && w.x + w.w > dx && w.y < dy + dh && w.y + w.h > dy;
    let bar = ws.iter().any(|w| w.level == MENU_BAR_LEVEL && here(w) && w.y <= dy + 1.0 && w.w >= dw - 1.0);
    // 노치가 있는 화면의 전체 화면 창은 노치 아래부터 시작한다.
    let fills = ws.iter().any(|w| w.level == 0 && here(w) && w.w >= dw - 1.0 && w.h >= dh - 48.0 && w.y + w.h >= dy + dh - 1.0);
    Scene { menu_open: ws.iter().any(|w| w.level == POPUP_LEVEL && w.w > 1.0 && w.h > 1.0), full_screen: !bar && fills }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 메뉴와_전체_화면을_가린다() {
        let d = [0.0, 0.0, 1512.0, 982.0];
        let win = |level, x, y, w, h| Win { level, x, y, w, h };
        let bar = || win(24, 0.0, 0.0, 1512.0, 33.0);
        assert_eq!(judge(&[bar(), win(0, 0.0, 33.0, 1512.0, 949.0)], d), Scene::default(), "화면을 채운 보통 창");
        assert!(judge(&[win(0, 0.0, 33.0, 1512.0, 949.0)], d).full_screen, "노치 아래 전체 화면");
        assert!(!judge(&[win(0, 2000.0, 0.0, 1512.0, 982.0)], d).full_screen, "다른 화면");
        assert!(judge(&[bar(), win(101, 10.0, 33.0, 200.0, 300.0)], d).menu_open);
    }
}
