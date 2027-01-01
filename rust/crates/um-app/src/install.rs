//! 앱이 두 개가 되지 않게 한다(macOS GitHub판).
//! 내려받은 zip을 풀어 그대로 열거나 Finder에서 "둘 다 유지"를 고르면 옛 앱이 남는다. 새 앱이 켜질 때
//! 옛 앱 자리로 들어가고 옛것은 휴지통으로 보낸다. 옛 앱이 없으면 아무것도 옮기지 않는다.

use std::ffi::{CStr, c_char, c_int, c_void};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use objc2::rc::Retained;
use objc2_app_kit::NSRunningApplication;
use objc2_foundation::{NSFileManager, NSString, NSURL};

#[derive(Debug, Clone, PartialEq)]
struct Copy {
    path: PathBuf,
    version: String,
}

/// 남길 자리와 휴지통으로 보낼 앱들. 더 새 앱이 있거나 겹치는 앱이 없으면 None.
fn plan(me: &Copy, others: &[Copy]) -> Option<(PathBuf, Vec<PathBuf>)> {
    if others.is_empty() || others.iter().any(|o| um_core::update::is_newer(&o.version, &me.version)) {
        return None;
    }
    let in_apps = |p: &Path| p.parent().is_some_and(|d| d.ends_with("Applications"));
    // 응용 프로그램 폴더 먼저, 그다음 이름이 짧은 쪽("UsageMeter.app"이 "UsageMeter 2.app"보다 먼저).
    let target = others.iter().chain([me]).map(|c| &c.path).min_by_key(|p| (!in_apps(p), p.file_name().map(|n| n.len()), p.to_path_buf()))?;
    Some((target.clone(), others.iter().map(|o| o.path.clone()).collect()))
}

pub(crate) fn info(bundle: &Path) -> Option<(String, String)> {
    let v = plist::Value::from_file(bundle.join("Contents").join("Info.plist")).ok()?;
    let get = |k: &str| v.as_dictionary()?.get(k)?.as_string().map(String::from);
    Some((get("CFBundleIdentifier")?, get("CFBundleShortVersionString")?))
}

/// 격리된 앱은 macOS가 임시 자리에서 실행한다(App Translocation). 원래 자리를 돌려준다.
fn original_path(bundle: &Path) -> Option<PathBuf> {
    if !bundle.to_string_lossy().contains("/AppTranslocation/") {
        return Some(bundle.to_path_buf());
    }
    unsafe extern "C" {
        fn dlopen(path: *const c_char, mode: c_int) -> *mut c_void;
        fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
    }
    type Original = unsafe extern "C" fn(*const NSURL, *mut *mut c_void) -> *mut NSURL;
    const LIB: &CStr = c"/System/Library/Frameworks/Security.framework/Security";
    let url = NSURL::fileURLWithPath(&NSString::from_str(&bundle.to_string_lossy()));
    // SAFETY: 이 함수는 CFURL(NSURL과 같은 객체)을 받아 소유권이 있는 CFURL이나 null을 돌려준다. 없으면 건너뛴다.
    let original = unsafe {
        let f = dlsym(dlopen(LIB.as_ptr(), 1), c"SecTranslocateCreateOriginalPathForURL".as_ptr());
        if f.is_null() { return None; }
        Retained::from_raw(std::mem::transmute::<*mut c_void, Original>(f)(&*url, std::ptr::null_mut()))
    }?;
    original.path().map(|p| PathBuf::from(p.to_string()))
}

fn trash(path: &Path) -> bool {
    let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
    match NSFileManager::defaultManager().trashItemAtURL_resultingItemURL_error(&url, None) {
        Ok(()) => true,
        Err(e) => {
            tracing::warn!("옛 앱을 휴지통으로 옮기지 못함: {}", e.localizedDescription());
            false
        }
    }
}

/// 켜져 있는 옛 앱을 끄고 끝날 때까지 기다린다.
fn quit(apps: &[Retained<NSRunningApplication>]) -> bool {
    unsafe extern "C" {
        fn kill(pid: c_int, sig: c_int) -> c_int;
    }
    for a in apps { a.terminate(); }
    // SAFETY: 신호 0은 프로세스가 있는지만 확인한다.
    let alive = || apps.iter().any(|a| unsafe { kill(a.processIdentifier(), 0) } == 0);
    for _ in 0..50 {
        if !alive() { return true; }
        std::thread::sleep(Duration::from_millis(200));
    }
    false
}

/// 로그인 시 자동 실행이 휴지통으로 간 앱을 가리키면 남은 앱으로 고친다.
fn fix_autostart(removed: &[PathBuf], target: &Path) {
    let Some(file) = directories::UserDirs::new().map(|u| u.home_dir().join("Library").join("LaunchAgents").join("UsageMeter.plist")) else { return };
    let Ok(text) = std::fs::read_to_string(&file) else { return };
    let new = removed.iter().fold(text.clone(), |t, r| t.replace(&format!("{}/Contents/", r.display()), &format!("{}/Contents/", target.display())));
    if new != text { let _ = std::fs::write(&file, new); }
}

/// 겹친 앱을 하나로 합친다. true면 남은 자리의 앱을 다시 여는 중이므로 바로 끝내야 한다.
pub fn settle() -> bool {
    if std::env::var_os("UM_DATA_DIR").is_some() { return false; }
    let Ok(exe) = std::env::current_exe() else { return false };
    let Some(running) = exe.ancestors().nth(3).filter(|p| p.extension().is_some_and(|e| e == "app")) else { return false };
    let Some((id, version)) = info(running) else { return false };
    let original = original_path(running);
    let me = Copy { path: original.clone().unwrap_or_else(|| running.to_path_buf()), version };

    let pid = std::process::id() as i32;
    let live: Vec<_> = NSRunningApplication::runningApplicationsWithBundleIdentifier(&NSString::from_str(&id)).iter().filter(|a| a.processIdentifier() != pid).collect();
    let mut found: Vec<PathBuf> = live.iter().filter_map(|a| original_path(Path::new(&a.bundleURL()?.path()?.to_string()))).collect();
    let home = directories::UserDirs::new().map(|u| u.home_dir().join("Applications"));
    for dir in [Some(PathBuf::from("/Applications")), home].into_iter().flatten() {
        let Ok(entries) = std::fs::read_dir(dir) else { continue };
        found.extend(entries.flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "app")));
    }
    found.sort();
    found.dedup();
    let others: Vec<Copy> = found.into_iter().filter(|p| *p != me.path)
        .filter_map(|path| { let (i, version) = info(&path)?; (i == id).then_some(Copy { path, version }) }).collect();
    let Some((target, old)) = plan(&me, &others) else { return false };

    if target == me.path {
        if !quit(&live) { return false; }
        let gone: Vec<_> = old.into_iter().filter(|p| trash(p)).collect();
        fix_autostart(&gone, &target);
        return false;
    }
    // 새 앱을 옛 앱 옆에 다 복사한 뒤에만 옛 앱을 치운다.
    let temp = target.with_file_name(".UsageMeter-update.app");
    let _ = std::fs::remove_dir_all(&temp);
    let copied = Command::new("/usr/bin/ditto").arg(running).arg(&temp).status().is_ok_and(|s| s.success())
        && info(&temp).is_some_and(|(i, v)| i == id && v == me.version);
    if !copied || !quit(&live) || !trash(&target) || std::fs::rename(&temp, &target).is_err() {
        tracing::warn!("옛 앱 자리로 옮기지 못해 지금 자리에서 실행");
        let _ = std::fs::remove_dir_all(&temp);
        return false;
    }
    // 사용자가 이미 열기를 허용한 앱이다. 격리 표시가 남으면 제자리가 아니라 임시 자리에서 계속 실행된다.
    let _ = Command::new("/usr/bin/xattr").args(["-dr", "com.apple.quarantine"]).arg(&target).status();
    let mut gone: Vec<_> = old.into_iter().filter(|p| *p != target && trash(p)).collect();
    if let Some(p) = original.filter(|p| trash(p)) { gone.push(p); }
    fix_autostart(&gone, &target);
    tracing::info!("옛 앱을 새 버전으로 바꿈: {}", target.display());
    Command::new("/bin/sh")
        .args(["-c", "while kill -0 \"$0\" 2>/dev/null; do sleep 0.2; done; exec /usr/bin/open \"$1\""])
        .arg(std::process::id().to_string()).arg(&target).spawn().is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(path: &str, version: &str) -> Copy { Copy { path: path.into(), version: version.into() } }
    const APP: &str = "/Applications/UsageMeter.app";

    #[test]
    fn 새_앱이_옛_앱_자리로_들어간다() {
        let old = c(APP, "3.1.0");
        for me in ["/Users/a/Downloads/UsageMeter.app", "/Applications/UsageMeter 2.app"] {
            assert_eq!(plan(&c(me, "3.2.1"), std::slice::from_ref(&old)), Some((APP.into(), vec![APP.into()])));
        }
    }

    #[test]
    fn 제자리의_새_앱은_다른_옛_앱만_치운다() {
        for other in ["/Applications/UsageMeter 2.app", "/Users/a/Downloads/UsageMeter.app"] {
            assert_eq!(plan(&c(APP, "3.2.1"), &[c(other, "3.2.0")]), Some((APP.into(), vec![other.into()])));
        }
    }

    #[test]
    fn 겹치지_않거나_더_새_앱이_있으면_건드리지_않는다() {
        assert_eq!(plan(&c("/Users/a/Downloads/UsageMeter.app", "3.2.1"), &[]), None);
        assert_eq!(plan(&c("/Users/a/Downloads/UsageMeter.app", "3.1.0"), &[c(APP, "3.2.1")]), None);
    }
}
