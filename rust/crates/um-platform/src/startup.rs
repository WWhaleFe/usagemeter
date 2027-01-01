//! MSIX(Microsoft Store) 앱의 로그인 시 자동 실행. 패키지 앱의 레지스트리 쓰기는 앱 전용 공간에 갇혀 `Run` 키가
//! 듣지 않으므로 매니페스트의 StartupTask를 켜고 끈다. 패키지가 아니면 모두 `None`이라 부르는 쪽이 원래 방식을 쓴다.

/// 켜져 있는지.
pub fn enabled() -> Option<bool> {
    #[cfg(windows)]
    {
        crate::toast::packaged().then(|| imp::run(None).unwrap_or(false))
    }
    #[cfg(not(windows))]
    None
}

/// 켜거나 끄고 그 뒤의 상태를 돌려준다. 사용자가 Windows 시작프로그램에서 끈 것은 앱이 다시 켤 수 없어 `false`가 온다.
pub fn set(on: bool) -> Option<Result<bool, String>> {
    #[cfg(windows)]
    {
        crate::toast::packaged().then(|| imp::run(Some(on)).map_err(|e| e.to_string()))
    }
    #[cfg(not(windows))]
    {
        let _ = on;
        None
    }
}

#[cfg(windows)]
mod imp {
    use windows::ApplicationModel::{StartupTask, StartupTaskState};
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
    use windows::core::{Result, h};

    /// 화면 스레드(STA)에서 기다리다 멈추지 않게 따로 만든 스레드에서 부른다.
    pub fn run(on: Option<bool>) -> Result<bool> {
        std::thread::spawn(move || {
            unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            }
            // AppxManifest.xml의 TaskId와 같아야 한다.
            let task = StartupTask::GetAsync(h!("UsageMeterStartup"))?.join()?;
            let state = match on {
                Some(true) => task.RequestEnableAsync()?.join()?,
                Some(false) => {
                    task.Disable()?;
                    task.State()?
                }
                None => task.State()?,
            };
            Ok(state == StartupTaskState::Enabled || state == StartupTaskState::EnabledByPolicy)
        })
        .join()
        .unwrap_or(Ok(false))
    }
}
