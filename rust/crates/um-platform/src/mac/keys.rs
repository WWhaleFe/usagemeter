//! 솟는 상자의 전역 단축키와 닫는 키.
//! - 단축키와 Esc: Carbon `RegisterEventHotKey`. 권한이 필요 없고, 누른 키는 쓰던 앱으로 가지 않는다.
//! - Delete·Backspace: 쓰던 앱에도 그대로 가야 하므로 전역 감시만 한다. 입력 모니터링 권한이 있을 때만 된다.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::c_void;
use std::ptr::NonNull;
use std::rc::Rc;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::{NSEvent, NSEventMask, NSEventModifierFlags};

#[repr(C)]
#[derive(Clone, Copy)]
struct EventTypeSpec { class: u32, kind: u32 }
#[repr(C)]
#[derive(Clone, Copy)]
struct EventHotKeyId { signature: u32, id: u32 }

type Handler = extern "C-unwind" fn(*mut c_void, *mut c_void, *mut c_void) -> i32;

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C-unwind" {
    fn GetApplicationEventTarget() -> *mut c_void;
    fn InstallEventHandler(target: *mut c_void, handler: Handler, n: usize, list: *const EventTypeSpec, data: *mut c_void, out: *mut *mut c_void) -> i32;
    fn RegisterEventHotKey(code: u32, mods: u32, id: EventHotKeyId, target: *mut c_void, options: u32, out: *mut *mut c_void) -> i32;
    fn UnregisterEventHotKey(key: *mut c_void) -> i32;
    fn GetEventParameter(e: *mut c_void, name: u32, kind: u32, actual: *mut u32, size: usize, actual_size: *mut usize, out: *mut c_void) -> i32;
}

const SIGNATURE: u32 = u32::from_be_bytes(*b"UMsl");
const KEYBOARD: u32 = u32::from_be_bytes(*b"keyb");
const PARAM_DIRECT: u32 = u32::from_be_bytes(*b"----");
const TYPE_HOTKEY_ID: u32 = u32::from_be_bytes(*b"hkid");
const NOT_HANDLED: i32 = -9874;

type Callback = Rc<dyn Fn()>;

thread_local! {
    static CALLBACKS: RefCell<HashMap<u32, Callback>> = RefCell::new(HashMap::new());
    static INSTALLED: RefCell<(bool, u32)> = const { RefCell::new((false, 0)) };
}

extern "C-unwind" fn on_hotkey(_: *mut c_void, event: *mut c_void, _: *mut c_void) -> i32 {
    let mut id = EventHotKeyId { signature: 0, id: 0 };
    let r = unsafe {
        GetEventParameter(event, PARAM_DIRECT, TYPE_HOTKEY_ID, std::ptr::null_mut(), size_of::<EventHotKeyId>(), std::ptr::null_mut(), (&raw mut id).cast())
    };
    // 같은 앱의 다른 단축키(있다면)는 건드리지 않는다.
    if r != 0 || id.signature != SIGNATURE { return NOT_HANDLED; }
    let f = CALLBACKS.with(|c| c.borrow().get(&id.id).cloned());
    if let Some(f) = f { f(); }
    0
}

/// 맥 가상 키 번호와 Carbon 조합 키.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Combo { pub code: u32, pub mods: u32 }

impl Combo {
    const CTRL: u32 = 1 << 12;
    const OPTION: u32 = 1 << 11;
    /// ⌃⌥U
    pub const CTRL_OPT_U: Self = Self { code: 32, mods: Self::CTRL | Self::OPTION };
    /// ⌥Space
    pub const OPT_SPACE: Self = Self { code: 49, mods: Self::OPTION };
    /// ⌃`
    pub const CTRL_TICK: Self = Self { code: 50, mods: Self::CTRL };
    pub const ESC: Self = Self { code: 53, mods: 0 };
}

/// 등록한 단축키. 버리면 풀린다.
pub struct HotKey { key: *mut c_void, id: u32 }

impl HotKey {
    /// 메인 스레드에서만. 다른 앱이 이미 쓰면 None.
    pub fn register(combo: Combo, f: impl Fn() + 'static) -> Option<Self> {
        objc2::MainThreadMarker::new()?;
        let id = INSTALLED.with(|i| {
            let mut i = i.borrow_mut();
            if !i.0 {
                let spec = EventTypeSpec { class: KEYBOARD, kind: 5 }; // kEventHotKeyPressed
                let r = unsafe { InstallEventHandler(GetApplicationEventTarget(), on_hotkey, 1, &spec, std::ptr::null_mut(), std::ptr::null_mut()) };
                if r != 0 { return None; }
                i.0 = true;
            }
            i.1 += 1;
            Some(i.1)
        })?;
        let mut key = std::ptr::null_mut();
        let r = unsafe { RegisterEventHotKey(combo.code, combo.mods, EventHotKeyId { signature: SIGNATURE, id }, GetApplicationEventTarget(), 0, &mut key) };
        if r != 0 || key.is_null() { return None; }
        CALLBACKS.with(|c| c.borrow_mut().insert(id, Rc::new(f)));
        Some(Self { key, id })
    }
}

impl Drop for HotKey {
    fn drop(&mut self) {
        unsafe { UnregisterEventHotKey(self.key) };
        CALLBACKS.with(|c| c.borrow_mut().remove(&self.id));
    }
}

/// 입력 모니터링 권한이 이미 있는지. 묻는 창은 띄우지 않는다.
pub fn can_listen() -> bool { objc2_core_graphics::CGPreflightListenEventAccess() }

/// Delete·Backspace를 가로채지 않고 듣기만 한다. 버리면 멈춘다.
pub struct DeleteWatch { monitors: Vec<Retained<AnyObject>> }

impl DeleteWatch {
    pub fn start(f: impl Fn() + 'static) -> Self {
        let f = Rc::new(f);
        let is_delete = |e: &NSEvent| matches!(e.keyCode(), 51 | 117);
        let g = f.clone();
        let global = block2::RcBlock::new(move |e: NonNull<NSEvent>| if is_delete(unsafe { e.as_ref() }) { g() });
        let local = block2::RcBlock::new(move |e: NonNull<NSEvent>| -> *mut NSEvent {
            if is_delete(unsafe { e.as_ref() }) { f() }
            e.as_ptr()
        });
        let mut monitors = vec![];
        monitors.extend(NSEvent::addGlobalMonitorForEventsMatchingMask_handler(NSEventMask::KeyDown, &global));
        monitors.extend(unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(NSEventMask::KeyDown, &local) });
        Self { monitors }
    }
}

impl Drop for DeleteWatch {
    fn drop(&mut self) {
        for m in &self.monitors { unsafe { NSEvent::removeMonitor(m) }; }
    }
}

/// 지금 누르고 있는 조합 키: (alt, ctrl, meta, shift).
pub fn modifiers() -> (bool, bool, bool, bool) {
    let f = NSEvent::modifierFlags_class();
    (f.contains(NSEventModifierFlags::Option), f.contains(NSEventModifierFlags::Control), f.contains(NSEventModifierFlags::Command), f.contains(NSEventModifierFlags::Shift))
}

/// 마우스 단추를 누르고 있는지.
pub fn mouse_down() -> bool { NSEvent::pressedMouseButtons() != 0 }
