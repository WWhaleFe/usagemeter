//! macOS 핫코너 설정 읽기(시스템 설정 > 데스크탑 및 Dock > 핫 코너). 읽기만 한다.

use objc2::AllocAnyThread;
use objc2_foundation::{NSString, NSUserDefaults, ns_string};

/// 동작이 정해진 꼭짓점: 왼쪽 위, 오른쪽 위, 왼쪽 아래, 오른쪽 아래.
pub fn hot() -> [bool; 4] {
    let Some(dock) = NSUserDefaults::initWithSuiteName(NSUserDefaults::alloc(), Some(ns_string!("com.apple.dock"))) else { return [false; 4] };
    // 0 = 정하지 않음, 1 = '-'(아무 일도 하지 않음).
    ["tl", "tr", "bl", "br"].map(|c| dock.integerForKey(&NSString::from_str(&format!("wvous-{c}-corner"))) > 1)
}
