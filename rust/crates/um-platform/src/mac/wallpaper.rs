//! 메뉴바가 비추는 배경 그림의 맨 위 띠. 화면 녹화 권한 없이 배경 그림 파일에서 읽는다.
//! 상자를 "메뉴바와 같은 색"으로 물들일 때 쓴다(메뉴바는 뒤 창이 아니라 배경 그림을 비춘다).

use objc2::MainThreadMarker;
use objc2_app_kit::{NSScreen, NSWorkspace};
use objc2_core_foundation::{CFBoolean, CFDictionary, CFNumber, CFRetained, CFString, CFType, CFURL, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{CGBitmapContextCreate, CGColorSpace, CGContext, CGImage, CGImageAlphaInfo, CGInterpolationQuality, kCGColorSpaceSRGB};
use objc2_foundation::NSUserDefaults;
use objc2_foundation::ns_string;
use objc2_image_io::{
    CGImageSource, kCGImageSourceCreateThumbnailFromImageAlways, kCGImageSourceThumbnailMaxPixelSize,
};

pub use crate::strip::{CELLS, Strip};

/// 전역 좌표 (x, y)가 있는 화면의 배경 그림 경로와, 어두운 모드 그림을 써야 하는지. 바뀌었는지 보는 열쇠로도 쓴다.
pub fn source(x: f64, y: f64) -> Option<(String, bool)> {
    let mtm = MainThreadMarker::new()?;
    let screen = NSScreen::screens(mtm).iter().find(|s| {
        let f = s.frame();
        x >= f.origin.x && x < f.origin.x + f.size.width && y >= f.origin.y && y < f.origin.y + f.size.height
    })?;
    let path = NSWorkspace::sharedWorkspace().desktopImageURLForScreen(&screen)?.path()?.to_string();
    // 앱 테마가 아니라 시스템 테마를 본다.
    let dark = NSUserDefaults::standardUserDefaults().stringForKey(ns_string!("AppleInterfaceStyle")).is_some_and(|s| s.to_string() == "Dark");
    Some((path, dark))
}

/// `w`x`h`pt 화면을 채운 배경 그림의 위쪽 `bar`pt. 시간에 따라 바뀌는 그림처럼 어느 장인지 모르면 None.
pub fn strip(path: &str, dark: bool, w: f64, h: f64, bar: f64) -> Option<Strip> {
    let url = CFURL::from_file_path(path)?;
    // SAFETY: 옵션 사전의 열쇠와 값은 ImageIO가 정한 형식이고, 비트맵은 아래에서 만든 크기 그대로 읽는다.
    unsafe {
        let src = CGImageSource::with_url(&url, None)?;
        let index = match src.count() { 1 => 0, 2 => dark as usize, _ => return None };
        let keys: [&CFString; 2] = [kCGImageSourceCreateThumbnailFromImageAlways, kCGImageSourceThumbnailMaxPixelSize];
        let size = CFNumber::new_i32(1024);
        let values: [&CFType; 2] = [CFBoolean::new(true).as_ref(), size.as_ref()];
        let opts = CFDictionary::from_slices(&keys, &values);
        let img = src.thumbnail_at_index(index, Some(opts.as_opaque()))?;
        average(&img, w, h, bar)
    }
}

fn average(img: &CFRetained<CGImage>, w: f64, h: f64, bar: f64) -> Option<Strip> {
    let (iw, ih) = (CGImage::width(Some(img)) as f64, CGImage::height(Some(img)) as f64);
    let k = (w / iw).max(h / ih);
    let (dw, dh) = (iw * k, ih * k);
    let mut rgba = vec![0u8; CELLS * 4];
    // SAFETY: rgba는 CELLS x 1 RGBA 크기이고 ctx보다 오래 산다.
    unsafe {
        let cs = CGColorSpace::with_name(Some(kCGColorSpaceSRGB))?;
        let ctx = CGBitmapContextCreate(rgba.as_mut_ptr().cast(), CELLS, 1, 8, CELLS * 4, Some(&cs), CGImageAlphaInfo::PremultipliedLast.0)?;
        CGContext::set_interpolation_quality(Some(&ctx), CGInterpolationQuality::High);
        let (sx, sy) = (CELLS as f64 / w, 1.0 / bar);
        let r = CGRect {
            origin: CGPoint { x: (w - dw) / 2.0 * sx, y: (-(h - bar) - (dh - h) / 2.0) * sy },
            size: CGSize { width: dw * sx, height: dh * sy },
        };
        CGContext::draw_image(Some(&ctx), r, Some(img));
    }
    Some(Strip { rgba })
}
