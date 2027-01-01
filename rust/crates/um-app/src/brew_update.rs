//! Homebrew로 업데이트한다(macOS GitHub판). Homebrew가 없으면 쓰지 않고 zip 내려받기(`update::download`)만 남는다.

use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use tauri::AppHandle;

use crate::update::{DownloadState, UpdateState, current_version};

/// 탭까지 적은 이름이면 brew가 탭을 더하고 이 앱 하나만 신뢰로 등록한다.
const CASK: &str = "wwhalefe/tap/usagemeter";

/// 설치된 brew 실행 파일(Apple 실리콘, Intel 순서).
pub fn path() -> Option<PathBuf> {
    ["/opt/homebrew/bin/brew", "/usr/local/bin/brew"].into_iter().map(PathBuf::from).find(|p| p.exists())
}

/// Homebrew로 설치한 앱이면 upgrade, zip으로 설치한 앱이면 그 자리에 덮어써서 Homebrew 관리로 바꾼다.
fn args(prefix: &Path, bundle: Option<&Path>) -> Vec<String> {
    if prefix.join("Caskroom").join("usagemeter").is_dir() {
        return ["upgrade", "--cask", CASK].map(String::from).to_vec();
    }
    let mut v = ["install", "--cask", "--force"].map(String::from).to_vec();
    if let Some(dir) = bundle.and_then(Path::parent).filter(|d| d.ends_with("Applications")) {
        v.push(format!("--appdir={}", dir.display()));
    }
    v.push(CASK.into());
    v
}

fn brew(brew: &Path, args: &[String]) -> bool {
    // 설치가 끝나면 앱이 다시 켜진다. 그때 brew가 함께 끊기지 않게 출력은 파일로, 프로세스 묶음은 따로 둔다.
    let log = std::env::temp_dir().join("usagemeter-brew.log");
    let Ok(out) = std::fs::File::create(&log) else { return false };
    let Ok(err) = out.try_clone() else { return false };
    let bin = brew.parent().unwrap_or(Path::new("/"));
    let ok = Command::new(brew)
        .args(args)
        .env("PATH", format!("{}:/usr/bin:/bin:/usr/sbin:/sbin", bin.display()))
        .envs([("NONINTERACTIVE", "1"), ("HOMEBREW_NO_ASK", "1"), ("HOMEBREW_NO_AUTO_UPDATE", "1"), ("HOMEBREW_NO_INSTALL_CLEANUP", "1"), ("HOMEBREW_NO_ENV_HINTS", "1")])
        .current_dir("/")
        .stdin(Stdio::null()).stdout(out).stderr(err)
        .process_group(0)
        .status().is_ok_and(|s| s.success());
    let text = std::fs::read_to_string(&log).unwrap_or_default();
    let tail: Vec<_> = text.lines().rev().take(8).collect();
    tracing::info!("brew {}: {ok} {:?}", args.join(" "), tail.into_iter().rev().collect::<Vec<_>>());
    ok
}

/// brew를 돌리고 새 버전이 놓인 앱을 돌려준다. 탭이 새 버전을 아직 따라가지 못했으면 brew는 성공해도 None이다.
fn run(exe: &Path, bundle: Option<&Path>) -> Option<PathBuf> {
    // 탭 하나의 갱신이 실패해도 앱의 탭은 갱신됐을 수 있어 결과와 관계없이 이어 간다.
    brew(exe, &["update".into()]);
    let prefix = exe.parent()?.parent()?;
    if !brew(exe, &args(prefix, bundle)) { return None; }
    bundle.into_iter().chain([Path::new("/Applications/UsageMeter.app")])
        .find(|p| crate::install::info(p).is_some_and(|(_, v)| um_core::update::is_newer(&v, current_version())))
        .map(PathBuf::from)
}

fn install(app: &AppHandle, exe: PathBuf, manual: bool) {
    {
        let st = crate::shared(app);
        let mut st = st.lock().unwrap();
        if st.download == DownloadState::Downloading { return; }
        st.download = DownloadState::Downloading;
    }
    crate::ipc::changed(app);
    let app = app.clone();
    std::thread::spawn(move || {
        let bundle = std::env::current_exe().ok().and_then(|e| e.ancestors().nth(3).filter(|p| p.extension().is_some_and(|x| x == "app")).map(PathBuf::from));
        let next = match run(&exe, bundle.as_deref()) {
            Some(new) => {
                // 지금 앱 자리가 바뀌었으면 `watch_bundle_replacement`가 다시 연다. 다른 자리면 새 앱을 열고, 새 앱이 이 앱을 정리한다.
                if Some(&new) != bundle.as_ref() { let _ = Command::new("/usr/bin/open").arg("-n").arg(&new).spawn(); }
                DownloadState::Done(new)
            }
            // 자동 업데이트는 다음 확인 때 다시 시도한다.
            None if manual => DownloadState::Failed,
            None => DownloadState::Idle,
        };
        crate::shared(&app).lock().unwrap().download = next;
        crate::ipc::changed(&app);
    });
}

/// 확인 결과를 반영한다: 새 버전이면 알림과 자동 설치(각각 설정이 켜져 있을 때).
/// `now`('지금 업데이트')면 자동 업데이트 설정과 관계없이 바로 설치한다.
pub fn after_check(app: &AppHandle, exe: PathBuf, state: &UpdateState, now: bool) {
    let UpdateState::Available { version, .. } = state else { return };
    let (notify, auto) = {
        let st = crate::shared(app);
        let st = st.lock().unwrap();
        (st.main.auto_check_update, st.main.auto_brew_update)
    };
    if notify && !now { crate::notifications::update(app, version); }
    if auto || now { install(app, exe, now); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 설치한_방법에_따라_명령이_다르다() {
        let dir = std::env::temp_dir().join(format!("um-brew-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let app = Path::new("/Users/a/Applications/UsageMeter.app");
        assert_eq!(args(&dir, Some(app)), ["install", "--cask", "--force", "--appdir=/Users/a/Applications", CASK]);
        assert_eq!(args(&dir, Some(Path::new("/Users/a/Downloads/UsageMeter.app"))), ["install", "--cask", "--force", CASK]);
        std::fs::create_dir_all(dir.join("Caskroom").join("usagemeter")).unwrap();
        assert_eq!(args(&dir, Some(app)), ["upgrade", "--cask", CASK]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// 실제 brew로 확인한다: UM_TEST_BREW=<따로 받은 brew> UM_TEST_APP=<Applications 안의 앱> cargo test -- --ignored
    #[test]
    #[ignore = "실제 brew와 네트워크가 필요하다"]
    fn 실제_brew로_바꾼다() {
        let (exe, app) = (std::env::var("UM_TEST_BREW").unwrap(), std::env::var("UM_TEST_APP").unwrap());
        let bundle = Path::new(&app);
        let prefix = Path::new(&exe).parent().unwrap().parent().unwrap();
        println!("{:?}", args(prefix, Some(bundle)));
        brew(Path::new(&exe), &["update".into()]);
        let ok = brew(Path::new(&exe), &args(prefix, Some(bundle)));
        println!("{}", std::fs::read_to_string(std::env::temp_dir().join("usagemeter-brew.log")).unwrap());
        println!("{:?}", crate::install::info(bundle));
        assert!(ok);
    }
}
