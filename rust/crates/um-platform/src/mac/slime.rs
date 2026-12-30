//! macOS 솟는 상자 창(3.0). 화면을 덮는 투명 패널 하나에 레이어로 그린다.
//! 창은 평소 마우스를 통과시키고, 커서가 상자 위에 있을 때만 앱이 `set_interactive(true)`로 바꾼다.
//! 모양은 매 틀 `CAShapeLayer` 경로로, 항목은 한 번 그린 그림을 옮기기만 한다(그림을 다시 그리지 않음).
//!
//! 좌표는 화면 안 pt(왼쪽 위 원점)로 받고, 레이어에 넣을 때 y를 뒤집는다.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSAppearanceCustomization,
    NSBackingStoreType, NSColor, NSGlassEffectView, NSPanel, NSScreen, NSView, NSVisualEffectBlendingMode,
    NSVisualEffectMaterial, NSVisualEffectState, NSVisualEffectView, NSWindowCollectionBehavior, NSWindowStyleMask, NSWorkspace,
};
use objc2_core_foundation::{CFData, CFRetained, CGAffineTransform, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{
    CGBitmapInfo, CGColor, CGColorRenderingIntent, CGColorSpace, CGDataProvider, CGImage, CGImageAlphaInfo, CGLineCap, CGLineJoin, CGMutablePath, CGPath,
};
use objc2_foundation::{NSPoint, NSRect, NSRunLoop, NSRunLoopCommonModes, NSSize};
use objc2_quartz_core::{CADisplayLink, CALayer, CAShapeLayer, CATransaction};

use crate::{PlatformError, StripFrame};

/// 메뉴바(24)보다 위, Dock(20)보다 아래.
const LEVEL_OVER: isize = 25;
const LEVEL_UNDER_MENU: isize = 23;
const LEVEL_UNDER_DOCK: isize = 19;

/// 상자 뒤에 까는 시스템 재질.
#[derive(Debug, Clone, PartialEq)]
pub enum Backdrop {
    None,
    /// 뒤 화면을 흐리게(투명도와 함께 쓴다).
    Blur { dark: bool },
    /// macOS 26부터 있는 유리. 옛 버전에서는 흐림으로 대신한다.
    Glass { dark: bool },
}

/// `set_variant:`에서 독과 같은 유리의 번호(macOS 27.3에서 같은 배경에 독과 나란히 놓고 색을 재어 고름).
const DOCK_VARIANT: isize = 3;

/// 빛 번짐 100%일 때 (번지는 빛, 가는 선)의 세기.
const GLOW: (f64, f64) = (0.95, 0.5);

/// 맥 유리 한 장. 솟는 윤곽을 비공개 `_setPath:`로 그대로 넘겨, 굴절과 테두리 빛이 순간마다 그 모양을 따라가게 한다.
/// 공개된 두 유리 가운데 Regular는 젖빛이고 Clear는 뒤 글자가 그대로 비치므로, 독이 쓰는 투명한 유리를 비공개 `set_variant:`로 고른다.
/// 두 이름이 없는 맥은 유리를 못 쓰는 것으로 본다(`glass_supported`).
struct Glass { host: Retained<NSView>, body: Retained<NSGlassEffectView>, light: Retained<NSView>, glow: [Retained<CALayer>; 2], line: Retained<CAShapeLayer>, width: f64 }

impl Glass {
    fn new(mtm: MainThreadMarker, r: NSRect, dark: bool) -> Self {
        let body = NSGlassEffectView::initWithFrame(NSGlassEffectView::alloc(mtm), r);
        let _: () = unsafe { msg_send![&*body, set_variant: DOCK_VARIANT] };
        body.setAppearance(objc2_app_kit::NSAppearance::appearanceNamed(unsafe {
            if dark { objc2_app_kit::NSAppearanceNameDarkAqua } else { objc2_app_kit::NSAppearanceNameAqua }
        }).as_deref());
        let host = NSView::initWithFrame(NSView::alloc(mtm), r);
        let light = NSView::initWithFrame(NSView::alloc(mtm), r);
        light.setWantsLayer(true);
        // 테두리에서 안쪽으로 번지는 빛: 가는 선과, 선 모양의 흐린 그림자(흰색). 바깥쪽은 `effect_mask`가 자른다.
        // 그림자 하나는 100%까지만 밝아지므로 그 위는 둘째 그림자가 더한다.
        let (glow, line) = ([CALayer::new(), CALayer::new()], CAShapeLayer::new());
        for g in &glow {
            g.setShadowColor(Some(&cg_color([1.0, 1.0, 1.0, 1.0])));
            g.setShadowOffset(CGSize { width: 0.0, height: 0.0 });
        }
        line.setFillColor(None);
        line.setLineWidth(1.5);
        if let Some(l) = light.layer() {
            for g in &glow { l.addSublayer(g); }
            l.addSublayer(&line);
        }
        host.addSubview(&body);
        host.addSubview(&light);
        Self { host, body, light, glow, line, width: 0.0 }
    }

    /// 빛 번짐의 세기(1 = 100%, 최대 2)와 너비(pt).
    fn set_glow(&mut self, power: f64, width: f64) {
        self.width = width;
        for (g, k) in self.glow.iter().zip([power.min(1.0), (power - 1.0).max(0.0)]) {
            g.setShadowRadius(width);
            g.setShadowOpacity((k * GLOW.0) as f32);
        }
        self.line.setStrokeColor(Some(&cg_color([1.0, 1.0, 1.0, (power * GLOW.1).min(1.0)])));
    }

    /// `outline`은 화면 안 윤곽, `rim`은 그중 화면 끝에 닿지 않은 선.
    fn shape(&self, outline: &[Vec<(f64, f64)>], rim: &CGMutablePath, work: [f64; 4], height: f64) {
        /// 화면 끝에 닿은 점을 밖으로 내미는 길이. 끝을 따라 테두리 빛이 생기지 않는다.
        const OUT: f64 = 40.0;
        let out = |(x, y): (f64, f64)| (
            if x <= work[0] + 2.0 { work[0] - OUT } else if x >= work[2] - 2.0 { work[2] + OUT } else { x },
            if y <= work[1] + 2.0 { work[1] - OUT } else if y >= work[3] - 2.0 { work[3] + OUT } else { y },
        );
        let lines: Vec<Vec<(f64, f64)>> = outline.iter().map(|l| l.iter().map(|p| out(*p)).collect()).collect();
        let all = lines.iter().flatten().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |q, p| [q[0].min(p.0), q[1].min(p.1), q[2].max(p.0), q[3].max(p.1)]);
        self.host.setHidden(lines.is_empty());
        if lines.is_empty() { return; }
        self.body.setFrame(NSRect::new(NSPoint::new(all[0], height - all[3]), NSSize::new(all[2] - all[0], all[3] - all[1])));
        let local: Vec<Vec<(f64, f64)>> = lines.iter().map(|l| l.iter().map(|p| (p.0 - all[0], p.1 - all[1])).collect()).collect();
        let p = path(&local, true, all[3] - all[1]);
        let _: () = unsafe { msg_send![&*self.body, _setPath: &**p as &CGPath] };
        self.line.setPath(Some(rim));
        let band = unsafe { CGPath::new_copy_by_stroking_path(Some(rim), std::ptr::null(), self.width, CGLineCap::Round, CGLineJoin::Round, 10.0) };
        for g in &self.glow { g.setShadowPath(band.as_deref()); }
    }
}

enum Effect { Visual(Retained<NSVisualEffectView>), Glass(Glass) }

impl Effect {
    fn view(&self) -> &NSView {
        match self { Effect::Visual(v) => v, Effect::Glass(v) => &v.host }
    }
}

struct ItemLayer { layer: Retained<CALayer>, size: (f64, f64) }

pub struct SlimeWindow {
    panel: Retained<NSPanel>,
    root: Retained<NSView>,
    canvas: Retained<NSView>,
    effect: Option<Effect>,
    effect_mask: Retained<CAShapeLayer>,
    backdrop: Backdrop,
    fill: Retained<CAShapeLayer>,
    rim: Retained<CAShapeLayer>,
    content: Retained<CALayer>,
    content_mask: Retained<CAShapeLayer>,
    items: HashMap<String, ItemLayer>,
    height: f64,
    interactive: bool,
}

fn quiet(f: impl FnOnce()) {
    CATransaction::begin();
    CATransaction::setDisableActions(true);
    f();
    CATransaction::commit();
}

fn cg_color(c: [f64; 4]) -> CFRetained<CGColor> {
    CGColor::new_srgb(c[0], c[1], c[2], c[3])
}

/// 미리곱한 RGBA로 그림을 만든다.
fn image(rgba: &[u8], w: u32, h: u32, cs: Option<CFRetained<CGColorSpace>>) -> Result<CFRetained<CGImage>, PlatformError> {
    let expected = w as usize * h as usize * 4;
    if rgba.len() != expected { return Err(PlatformError::BadPixels { got: rgba.len(), expected }); }
    let data = CFData::from_bytes(rgba);
    let provider = CGDataProvider::with_cf_data(Some(&data)).ok_or_else(|| PlatformError::Os("CGDataProvider".into()))?;
    let cs = cs.ok_or_else(|| PlatformError::Os("CGColorSpace".into()))?;
    unsafe {
        CGImage::new(w as usize, h as usize, 8, 32, w as usize * 4, Some(&cs), CGBitmapInfo(CGImageAlphaInfo::PremultipliedLast.0),
            Some(&provider), std::ptr::null(), false, CGColorRenderingIntent::RenderingIntentDefault)
    }
    .ok_or_else(|| PlatformError::Os("CGImage".into()))
}

/// 화면 안 좌표(왼쪽 위 원점)를 높이 `height`인 레이어의 경로로.
fn path(lines: &[Vec<(f64, f64)>], close: bool, height: f64) -> CFRetained<CGMutablePath> {
    let p = CGMutablePath::new();
    for line in lines {
        for (i, (x, y)) in line.iter().enumerate() {
            let y = height - y;
            unsafe {
                if i == 0 { CGMutablePath::move_to_point(Some(&p), std::ptr::null::<CGAffineTransform>(), *x, y) }
                else { CGMutablePath::add_line_to_point(Some(&p), std::ptr::null::<CGAffineTransform>(), *x, y) }
            }
        }
        if close && !line.is_empty() { CGMutablePath::close_subpath(Some(&p)); }
    }
    p
}

impl SlimeWindow {
    /// 숨긴 채로 만든다. 메인 스레드에서만.
    pub fn new() -> Result<Self, PlatformError> {
        let mtm = MainThreadMarker::new().ok_or(PlatformError::NotMainThread)?;
        let rect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(10.0, 10.0));
        let panel = SlimePanel::alloc(mtm).set_ivars(());
        let panel: Retained<SlimePanel> = unsafe {
            msg_send![super(panel), initWithContentRect: rect, styleMask: NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel,
                backing: NSBackingStoreType::Buffered, defer: false]
        };
        let panel = panel.into_super();
        unsafe { panel.setReleasedWhenClosed(false) };
        panel.setOpaque(false);
        panel.setBackgroundColor(Some(&NSColor::clearColor()));
        panel.setHasShadow(false);
        panel.setHidesOnDeactivate(false);
        panel.setIgnoresMouseEvents(true);
        panel.setLevel(LEVEL_OVER);
        panel.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces | NSWindowCollectionBehavior::Stationary
                | NSWindowCollectionBehavior::FullScreenAuxiliary | NSWindowCollectionBehavior::IgnoresCycle,
        );
        let view = || {
            let v = NSView::initWithFrame(NSView::alloc(mtm), rect);
            v.setWantsLayer(true);
            v
        };
        let (root, canvas) = (view(), view());
        root.addSubview(&canvas);
        panel.setContentView(Some(&root));
        let host = canvas.layer().ok_or_else(|| PlatformError::Os("layer 없음".into()))?;
        let (fill, rim, content, content_mask, effect_mask) =
            (CAShapeLayer::new(), CAShapeLayer::new(), CALayer::new(), CAShapeLayer::new(), CAShapeLayer::new());
        rim.setFillColor(None);
        rim.setLineWidth(1.2);
        rim.setStrokeColor(Some(&cg_color([1.0, 1.0, 1.0, 0.34])));
        unsafe { content.setMask(Some(&content_mask)) };
        host.addSublayer(&fill);
        host.addSublayer(&rim);
        host.addSublayer(&content);
        Ok(Self { panel, root, canvas, effect: None, effect_mask, backdrop: Backdrop::None, fill, rim, content, content_mask,
            items: HashMap::new(), height: 10.0, interactive: false })
    }

    /// 화면 전체에 맞춘다(전역 좌표, 왼쪽 아래 기준).
    pub fn place(&mut self, f: StripFrame, scale: f64) {
        self.height = f.h;
        let r = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(f.w, f.h));
        self.panel.setFrame_display(NSRect::new(NSPoint::new(f.x, f.y), NSSize::new(f.w, f.h)), false);
        self.root.setFrame(r);
        self.canvas.setFrame(r);
        if let Some(e) = &self.effect { e.view().setFrame(r); }
        if let Some(Effect::Glass(g)) = &self.effect { g.light.setFrame(r); }
        let cr = CGRect { origin: CGPoint { x: 0.0, y: 0.0 }, size: CGSize { width: f.w, height: f.h } };
        quiet(|| {
            for l in [&*self.fill as &CALayer, &self.rim, &self.content, &self.content_mask, &self.effect_mask] {
                l.setFrame(cr);
                l.setContentsScale(scale);
            }
        });
    }

    /// Dock 뒤나 메뉴바 글자 뒤에서 솟을지, 메뉴바까지 덮을지.
    pub fn set_under(&self, dock: bool, menu: bool) {
        self.panel.setLevel(if dock { LEVEL_UNDER_DOCK } else if menu { LEVEL_UNDER_MENU } else { LEVEL_OVER });
    }

    /// 채우는 색과 뒤에 까는 재질. 바뀐 때만 창을 고친다.
    pub fn set_look(&mut self, fill: [f64; 4], backdrop: Backdrop, rim: bool) {
        quiet(|| {
            self.fill.setFillColor(Some(&cg_color(fill)));
            self.rim.setHidden(!rim);
        });
        if backdrop == self.backdrop { self.tint(fill); return; }
        // 맑은 유리 위 글자는 둘레에만 옅은 그림자를 둘러 읽히게 한다(어두운 유리는 검게, 밝은 유리는 희게).
        let halo = match backdrop { Backdrop::Glass { dark } if glass_supported() => Some(if dark { 0.0 } else { 1.0 }), _ => None };
        quiet(|| {
            self.content.setShadowOpacity(if halo.is_some() { 1.0 } else { 0.0 });
            self.content.setShadowOffset(CGSize { width: 0.0, height: 0.0 });
            self.content.setShadowRadius(1.8);
            if let Some(c) = halo { self.content.setShadowColor(Some(&cg_color([c, c, c, 1.0]))); }
        });
        self.backdrop = backdrop.clone();
        if let Some(e) = self.effect.take() { e.view().removeFromSuperview(); }
        let Some(mtm) = MainThreadMarker::new() else { return };
        let r = self.root.frame();
        let visual = |material, dark: Option<bool>| {
            let v = NSVisualEffectView::initWithFrame(NSVisualEffectView::alloc(mtm), r);
            v.setMaterial(material);
            v.setBlendingMode(NSVisualEffectBlendingMode::BehindWindow);
            v.setState(NSVisualEffectState::Active);
            if let Some(d) = dark { v.setAppearance(appearance(d).as_deref()); }
            Effect::Visual(v)
        };
        let effect = match backdrop {
            Backdrop::None => return,
            Backdrop::Blur { dark } => visual(NSVisualEffectMaterial::HUDWindow, Some(dark)),
            Backdrop::Glass { dark } if glass_supported() => {
                Effect::Glass(Glass::new(mtm, r, dark))
            }
            Backdrop::Glass { dark } => visual(NSVisualEffectMaterial::HUDWindow, Some(dark)),
        };
        let v = effect.view();
        v.setWantsLayer(true);
        if let Some(l) = v.layer() { unsafe { l.setMask(Some(&self.effect_mask)) }; }
        self.root.addSubview_positioned_relativeTo(v, objc2_app_kit::NSWindowOrderingMode::Below, Some(&self.canvas));
        self.effect = Some(effect);
        self.tint(fill);
    }

    /// 유리 테두리의 빛 번짐. 재질을 바꾸면 유리를 새로 만들므로 `set_look` 다음에 부른다.
    pub fn set_glow(&mut self, power: f64, width: f64) {
        if let Some(Effect::Glass(g)) = &mut self.effect { quiet(|| g.set_glow(power, width)); }
    }

    /// 유리에서는 색을 위에 덮지 않고 유리에 물들인다.
    fn tint(&self, c: [f64; 4]) {
        let Some(Effect::Glass(g)) = &self.effect else { return };
        let color = NSColor::colorWithSRGBRed_green_blue_alpha(c[0], c[1], c[2], c[3]);
        g.body.setTintColor(Some(&color));
        quiet(|| self.fill.setFillColor(None));
    }

    /// 한 틀: 윤곽(닫힌 다각형들), 유리 테두리(열린 선들), 내용 투명도를 한 번에 바꾼다.
    /// `items` = (열쇠, x, y): 항목 왼쪽 위 자리(화면 안 pt).
    pub fn frame(&self, outline: &[Vec<(f64, f64)>], rim: &[Vec<(f64, f64)>], work: [f64; 4], alpha: f64, items: &[(&str, f64, f64)]) {
        let shape = path(outline, true, self.height);
        quiet(|| {
            let rim = path(rim, false, self.height);
            if let Some(Effect::Glass(g)) = &self.effect { g.shape(outline, &rim, work, self.height); }
            self.fill.setPath(Some(&shape));
            self.content_mask.setPath(Some(&shape));
            if self.effect.is_some() { self.effect_mask.setPath(Some(&shape)); }
            if !self.rim.isHidden() { self.rim.setPath(Some(&rim)); }
            self.content.setOpacity(alpha as f32);
            for (key, x, y) in items {
                if let Some(i) = self.items.get(*key) {
                    i.layer.setPosition(CGPoint { x: *x, y: self.height - y - i.size.1 });
                }
            }
        });
    }

    /// 항목 그림(미리곱한 RGBA)을 새로 올린다. `scale` = 그림 픽셀 / 화면 pt.
    pub fn set_item(&mut self, key: &str, rgba: &[u8], w: u32, h: u32, scale: f64) -> Result<(), PlatformError> {
        // 색 맞춤 없는 기기 RGB(테두리 띠와 같은 방식).
        let img = image(rgba, w, h, CGColorSpace::new_device_rgb())?;
        let size = (w as f64 / scale, h as f64 / scale);
        let content = &self.content;
        let item = self.items.entry(key.to_string()).or_insert_with(|| {
            let layer = CALayer::new();
            layer.setAnchorPoint(CGPoint { x: 0.0, y: 0.0 });
            quiet(|| content.addSublayer(&layer));
            ItemLayer { layer, size }
        });
        item.size = size;
        quiet(|| {
            item.layer.setBounds(CGRect { origin: CGPoint { x: 0.0, y: 0.0 }, size: CGSize { width: size.0, height: size.1 } });
            item.layer.setContentsScale(scale);
            let obj: &AnyObject = unsafe { &*(CFRetained::as_ptr(&img).as_ptr() as *const AnyObject) };
            unsafe { item.layer.setContents(Some(obj)) };
        });
        Ok(())
    }

    /// 목록에 없는 항목을 뺀다.
    pub fn retain_items(&mut self, keep: impl Fn(&str) -> bool) {
        self.items.retain(|k, i| {
            let k = keep(k);
            if !k { quiet(|| i.layer.removeFromSuperlayer()); }
            k
        });
    }

    /// 끄는 항목을 다른 항목 위로 올린다.
    pub fn set_z(&self, key: &str, z: f64) {
        if let Some(i) = self.items.get(key) { quiet(|| i.layer.setZPosition(z)); }
    }

    /// 투명한 곳의 클릭도 받을 자리. 맥은 `set_interactive`만으로 창 전체가 받는다.
    pub fn set_catch(&mut self, _r: Option<[f64; 4]>) {}

    /// 클릭을 다른 창보다 먼저 받을 자리. 맥은 창의 앞뒤 순서로 충분하다.
    pub fn set_grab(&mut self, _at: Option<(f64, f64)>) {}

    pub fn has_item(&self, key: &str) -> bool { self.items.contains_key(key) }

    /// 클릭을 받을지(커서가 상자 위) 뒤 창으로 흘릴지.
    pub fn set_interactive(&mut self, on: bool) {
        if on != self.interactive {
            self.interactive = on;
            self.panel.setIgnoresMouseEvents(!on);
        }
    }

    pub fn show(&self) { self.panel.orderFrontRegardless(); }

    /// 숨기고 그림을 놓는다.
    pub fn hide(&mut self) {
        self.set_interactive(false);
        self.panel.orderOut(None);
        self.retain_items(|_| false);
    }

    pub fn is_visible(&self) -> bool { self.panel.isVisible() }
}

impl Drop for SlimeWindow {
    fn drop(&mut self) {
        self.panel.orderOut(None);
        self.panel.close();
    }
}

fn appearance(dark: bool) -> Option<Retained<objc2_app_kit::NSAppearance>> {
    let name = unsafe { if dark { objc2_app_kit::NSAppearanceNameVibrantDark } else { objc2_app_kit::NSAppearanceNameVibrantLight } };
    objc2_app_kit::NSAppearance::appearanceNamed(name)
}

/// `NSGlassEffectView`가 있는 macOS(26 이상)인지.
pub fn glass_supported() -> bool {
    objc2::runtime::AnyClass::get(c"NSGlassEffectView")
        .is_some_and(|c| [sel!(set_variant:), sel!(_setPath:)].into_iter().all(|s| c.instance_method(s).is_some()))
}

/// 시스템 손쉬운 사용: (동작 줄이기, 투명도 줄이기).
pub fn reduce_flags() -> (bool, bool) {
    let w = NSWorkspace::sharedWorkspace();
    (w.accessibilityDisplayShouldReduceMotion(), w.accessibilityDisplayShouldReduceTransparency())
}

/// 화면 주기(`Ticker`)가 주는 시각과 같은 시계(초).
pub fn media_time() -> f64 { objc2_quartz_core::CACurrentMediaTime() }

define_class!(
    // SAFETY: NSPanel의 상속 조건을 어기지 않고 Drop을 만들지 않는다.
    #[unsafe(super(NSPanel))]
    #[thread_kind = MainThreadOnly]
    struct SlimePanel;

    impl SlimePanel {
        /// macOS는 활성 창에서만 유리를 맑게 그린다. 상자는 입력 초점을 뺏지 않으므로 모양만 활성으로 답한다.
        /// 공개되지 않은 이름이라 앞으로 없어질 수 있고, 그때는 흐린 유리로 보인다.
        #[unsafe(method(_hasActiveAppearance))]
        fn has_active_appearance(&self) -> bool { true }
    }
);

type Tick = Rc<RefCell<dyn FnMut(f64)>>;

struct TickIvars { f: Tick }

define_class!(
    // SAFETY: NSObject는 상속 조건이 없고 Drop을 만들지 않는다.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = TickIvars]
    struct TickTarget;

    impl TickTarget {
        #[unsafe(method(tick:))]
        fn tick(&self, link: &CADisplayLink) {
            let f = self.ivars().f.clone();
            // 앞 틀이 아직 끝나지 않았으면(중첩된 이벤트 루프) 건너뛴다.
            if let Ok(mut f) = f.try_borrow_mut() { f(link.targetTimestamp()); }
        }
    }
);

/// 화면 주기에 맞춰 부르는 시계. 버리면 멈춘다. 상자가 닫혀 있을 때는 두지 않는다.
pub struct Ticker { link: Retained<CADisplayLink> }

impl Ticker {
    /// `x`, `y`가 있는 화면의 주기로 `f(시각 초)`를 부른다. 메인 스레드에서만.
    pub fn start(x: f64, y: f64, f: impl FnMut(f64) + 'static) -> Option<Self> {
        let mtm = MainThreadMarker::new()?;
        let screens = NSScreen::screens(mtm);
        let screen = screens.iter().find(|s| {
            let r = s.frame();
            x >= r.origin.x && x <= r.origin.x + r.size.width && y >= r.origin.y && y <= r.origin.y + r.size.height
        }).or_else(|| NSScreen::mainScreen(mtm))?;
        let this = TickTarget::alloc(mtm).set_ivars(TickIvars { f: Rc::new(RefCell::new(f)) });
        let target: Retained<TickTarget> = unsafe { msg_send![super(this), init] };
        let link = unsafe { screen.displayLinkWithTarget_selector(&target, sel!(tick:)) };
        unsafe { link.addToRunLoop_forMode(&NSRunLoop::mainRunLoop(), NSRunLoopCommonModes) };
        Some(Self { link })
    }
}

impl Drop for Ticker {
    fn drop(&mut self) { self.link.invalidate(); }
}
