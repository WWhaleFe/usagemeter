//! 솟는 상자의 전역 단축키와 닫는 키(맥 `keys`와 같은 이름).
//! - 단축키와 Esc: `RegisterHotKey`. 누른 키는 쓰던 앱으로 가지 않는다.
//! - Delete·Backspace: 쓰던 앱에도 그대로 가야 하므로 상자가 열려 있는 동안 두 키의 눌림만 살핀다(키보드 훅은 쓰지 않는다).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, RegisterHotKey, UnregisterHotKey, VIRTUAL_KEY,
    VK_BACK, VK_CONTROL, VK_DELETE, VK_ESCAPE, VK_LWIN, VK_MENU, VK_OEM_3, VK_RWIN, VK_SHIFT, VK_SPACE, VK_U,
};
use windows::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};

use super::msg;

type Callback = Rc<dyn Fn()>;

thread_local! {
    static CALLBACKS: RefCell<HashMap<usize, Callback>> = RefCell::new(HashMap::new());
    static NEXT: std::cell::Cell<usize> = const { std::cell::Cell::new(1) };
}

fn next_id() -> usize { NEXT.with(|n| n.replace(n.get() + 1)) }

fn call(id: usize) {
    // 부르는 동안 등록이 풀릴 수 있어 빌린 채로 부르지 않는다.
    let f = CALLBACKS.with(|c| c.borrow().get(&id).cloned());
    if let Some(f) = f { f(); }
}

pub(super) fn fire(id: i32) { call(id as usize) }

/// 가상 키 번호와 조합 키.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Combo { pub code: u32, pub mods: u32 }

impl Combo {
    const fn new(key: VIRTUAL_KEY, mods: u32) -> Self { Self { code: key.0 as u32, mods } }
    /// Ctrl+Alt+U
    pub const CTRL_OPT_U: Self = Self::new(VK_U, MOD_CONTROL.0 | MOD_ALT.0);
    /// Ctrl+Alt+Space. Alt+Space는 Windows 창 메뉴가 쓴다.
    pub const OPT_SPACE: Self = Self::new(VK_SPACE, MOD_CONTROL.0 | MOD_ALT.0);
    /// Ctrl+`
    pub const CTRL_TICK: Self = Self::new(VK_OEM_3, MOD_CONTROL.0);
    pub const ESC: Self = Self::new(VK_ESCAPE, 0);
}

/// 등록한 단축키. 버리면 풀린다.
pub struct HotKey { id: usize }

impl HotKey {
    /// 메인 스레드에서만. 다른 앱이 이미 쓰면 None.
    pub fn register(combo: Combo, f: impl Fn() + 'static) -> Option<Self> {
        let (hwnd, id) = (msg::window()?, next_id());
        unsafe { RegisterHotKey(Some(hwnd), id as i32, HOT_KEY_MODIFIERS(combo.mods) | MOD_NOREPEAT, combo.code) }.ok()?;
        CALLBACKS.with(|c| c.borrow_mut().insert(id, Rc::new(f)));
        Some(Self { id })
    }
}

impl Drop for HotKey {
    fn drop(&mut self) {
        let _ = unsafe { UnregisterHotKey(msg::window(), self.id as i32) };
        CALLBACKS.with(|c| c.borrow_mut().remove(&self.id));
    }
}

/// Windows는 키 눌림을 보는 데 권한이 필요 없다.
pub fn can_listen() -> bool { true }

/// Delete·Backspace를 가로채지 않고 살핀다. 버리면 멈춘다.
pub struct DeleteWatch { id: usize }

const DELETE_KEYS: [VIRTUAL_KEY; 2] = [VK_DELETE, VK_BACK];

/// 지금 눌렸거나, 마지막으로 물은 뒤 눌린 적이 있다.
fn pressed(k: VIRTUAL_KEY) -> bool { unsafe { GetAsyncKeyState(k.0 as i32) != 0 } }

impl DeleteWatch {
    pub fn start(f: impl Fn() + 'static) -> Self {
        let id = next_id();
        // 상자가 열리기 전에 누른 기록은 버린다.
        for k in DELETE_KEYS { pressed(k); }
        CALLBACKS.with(|c| c.borrow_mut().insert(id, Rc::new(f)));
        unsafe { SetTimer(msg::window(), id, 30, None) };
        Self { id }
    }
}

impl Drop for DeleteWatch {
    fn drop(&mut self) {
        let _ = unsafe { KillTimer(msg::window(), self.id) };
        CALLBACKS.with(|c| c.borrow_mut().remove(&self.id));
    }
}

pub(super) fn poll_delete(id: usize) {
    // 두 키의 기록을 모두 비우려고 끝까지 묻는다.
    if DELETE_KEYS.map(pressed).contains(&true) { call(id); }
}

fn down(k: VIRTUAL_KEY) -> bool { unsafe { GetAsyncKeyState(k.0 as i32) < 0 } }

/// 지금 누르고 있는 조합 키: (alt, ctrl, meta, shift).
pub fn modifiers() -> (bool, bool, bool, bool) { (down(VK_MENU), down(VK_CONTROL), down(VK_LWIN) || down(VK_RWIN), down(VK_SHIFT)) }

/// 마우스 단추를 누르고 있는지.
pub fn mouse_down() -> bool { crate::mouse::HELD.load(std::sync::atomic::Ordering::Relaxed) }
