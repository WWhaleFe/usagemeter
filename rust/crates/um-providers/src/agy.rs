//! Antigravity CLI(`agy`) 쿼터 조회의 순수 부분. (Swift AgyIntegration.swift `AgyQuotaFetcher`)
//!
//! 프로세스 실행·12초 제한·동시 호출 합치기는 호출자(앱) 몫이다. 여기서는 실행 파일 후보,
//! 명령줄, 출력 파서만 둔다.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use chrono::{DateTime, Utc};
use serde_json::Value;
use um_core::model::{UsageModelBucket, UsageSnapshot, UsageStatus};

use crate::parse::parse_iso;

/// 실행 제한 시간(초). (AgyIntegration.swift `runProcess` timeoutSeconds)
/// Windows는 큰 실행 파일의 첫 실행이 백신 검사로 늦어 12초를 넘기면 웹 조회로 떨어져 세부 항목이 빠졌다.
pub const TIMEOUT_SECS: u64 = if cfg!(windows) { 30 } else { 12 };
/// 같은 리셋 주기 안에서 이만큼 미만의 상승은 레플리카 차이로 보고 무시한다.
pub const MONOTONIC_EPSILON: f64 = 0.12;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Os {
    Unix,
    Windows,
}

impl Os {
    pub fn current() -> Self {
        if cfg!(windows) { Os::Windows } else { Os::Unix }
    }
}

/// 후보 경로 목록(우선순위 순). 존재 여부는 보지 않는다.
///
/// - Unix: `~/.local/bin/agy`, `~/.gemini/antigravity-cli/bin/agy`, `/opt/homebrew/bin`, `/usr/local/bin`,
///   `/usr/bin`, 그 뒤 PATH 각 디렉터리의 `agy`. (AgyIntegration.swift `findAgyExecutable`)
/// - Windows: `%USERPROFILE%\.local\bin\agy.exe`, `%USERPROFILE%\.gemini\antigravity-cli\bin\agy.exe|agy.cmd`,
///   그 뒤 PATH 각 디렉터리 x PATHEXT. (계획서 6장)
pub fn candidates(os: Os, home: &str, path_env: Option<&str>, pathext: Option<&str>) -> Vec<PathBuf> {
    let mut out: Vec<String> = Vec::new();
    match os {
        Os::Unix => {
            out.push(format!("{home}/.local/bin/agy"));
            out.push(format!("{home}/.gemini/antigravity-cli/bin/agy"));
            for d in ["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"] {
                out.push(format!("{d}/agy"));
            }
            for dir in path_env.unwrap_or("").split(':').filter(|d| !d.is_empty()) {
                out.push(format!("{dir}/agy"));
            }
        }
        Os::Windows => {
            out.push(format!("{home}\\.local\\bin\\agy.exe"));
            out.push(format!("{home}\\.local\\bin\\agy.cmd"));
            out.push(format!("{home}\\.gemini\\antigravity-cli\\bin\\agy.exe"));
            out.push(format!("{home}\\.gemini\\antigravity-cli\\bin\\agy.cmd"));
            let exts: Vec<&str> = pathext.filter(|p| !p.is_empty()).unwrap_or(".COM;.EXE;.BAT;.CMD").split(';').filter(|e| !e.is_empty()).collect();
            for dir in path_env.unwrap_or("").split(';').map(|d| d.trim_matches('"')).filter(|d| !d.is_empty()) {
                let dir = dir.trim_end_matches('\\');
                for ext in &exts {
                    out.push(format!("{dir}\\agy{ext}"));
                }
            }
        }
    }
    out.into_iter().map(PathBuf::from).collect()
}

/// 조회가 끝난 뒤 이 시간 안에 온 파일 변화는 조회가 남긴 것으로 본다(감시 이벤트가 늦게 도착한다).
const OWN_ACTIVITY_TAIL: Duration = Duration::from_secs(2);

/// 언제 `agy`를 다시 불러도 되는지.
///
/// - `agy -p /usage`는 끝날 때마다 마지막 대화의 `.db-wal`을 만들었다 지운다. 이것을 사용자의 활동으로 보면
///   조회가 다음 조회를 불러 끝없이 돈다.
/// - 로그인이 풀렸을 때 부르면 `agy`가 매번 브라우저 로그인 탭을 연다. 실패하면 정기 주기까지 쉰다.
#[derive(Debug, Default)]
pub struct Gate {
    running: bool,
    finished: Option<Instant>,
    retry_at: Option<Instant>,
}

impl Gate {
    pub fn begin(&mut self) {
        self.running = true;
    }

    /// `pause`: 실패했을 때 쉴 시간. 성공이면 None.
    pub fn finish(&mut self, now: Instant, pause: Option<Duration>) {
        self.running = false;
        self.finished = Some(now);
        self.retry_at = pause.map(|p| now + p);
    }

    /// 사용자가 다시 확인을 눌렀다. 쉬지 않고 바로 부른다.
    pub fn retry_now(&mut self) { self.retry_at = None; }

    /// 실패한 뒤 쉬는 중인가.
    pub fn paused(&self, now: Instant) -> bool {
        self.retry_at.is_some_and(|t| now < t)
    }

    /// 지금 온 파일 변화가 우리 조회 때문인가.
    pub fn own_activity(&self, now: Instant) -> bool {
        self.running || self.finished.is_some_and(|t| now.saturating_duration_since(t) < OWN_ACTIVITY_TAIL)
    }
}

/// 실행 가능한 파일인가(Unix는 실행 비트, Windows는 일반 파일).
pub fn is_executable(p: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(p) else { return false };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.is_file() && meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        meta.is_file()
    }
}

/// 현재 환경에서 첫 번째 실행 가능한 `agy`를 찾는다.
pub fn find_executable(os: Os, home: &str) -> Option<PathBuf> {
    let path_env = std::env::var("PATH").ok();
    let pathext = std::env::var("PATHEXT").ok();
    candidates(os, home, path_env.as_deref(), pathext.as_deref()).into_iter().find(|p| is_executable(p))
}

/// 명령줄 인자. `--log-file`로 로그 파일이 남지 않게 한다(NUL/`/dev/null`).
pub fn args(os: Os) -> Vec<String> {
    let null = if os == Os::Windows { "NUL" } else { "/dev/null" };
    ["--log-file", null, "-p", "/usage", "--output-format", "json"].map(String::from).to_vec()
}

/// 작업 폴더. Unix `/tmp`, Windows는 `%TEMP%`(없으면 None이라 호출자가 시스템 임시 폴더를 쓴다).
pub fn work_dir(os: Os, temp_env: Option<&str>) -> Option<String> {
    match os {
        Os::Unix => Some("/tmp".into()),
        Os::Windows => temp_env.map(String::from),
    }
}

/// 자식 프로세스 PATH. GUI 앱은 PATH가 좁아 Unix에서는 주요 경로를 앞에 붙인다. (AgyIntegration.swift `runProcess`)
pub fn child_path_unix(home: &str, existing: Option<&str>) -> String {
    let extra = format!("{home}/.local/bin:/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin");
    match existing.filter(|e| !e.is_empty()) {
        Some(e) => format!("{extra}:{e}"),
        None => extra,
    }
}

/// 출력에서 JSON 본문만. Windows 콘솔 출력의 UTF-8 BOM이나 앞에 붙은 안내 줄을 건너뛴다.
pub fn json_body(data: &[u8]) -> &[u8] {
    let data = data.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(data);
    match data.iter().position(|&b| b == b'{') {
        Some(i) => &data[i..],
        None => data,
    }
}

#[derive(Debug)]
struct Latest {
    ratio: f64,
    reset_time: String,
}

/// `agy -p /usage --output-format json` 출력 파서. 버킷별 최소 잔여율을 기억해 단조 규칙을 적용한다.
///
/// 같은 `reset_time` 안에서 직전보다 0.12 미만으로 오른 값은 직전 값을 유지한다(백엔드 레플리카 간 캐시 차이로
/// 잠깐 튀는 현상 방지). `reset_time`이 바뀌었거나 0.12 이상 오르면 새 값을 받는다. (AgyIntegration.swift `parseUsageJSON`)
#[derive(Debug, Default)]
pub struct AgyParser {
    monotonic: HashMap<String, Latest>,
}

/// 대표 잔여율 후보(잔여율, 리셋 시각).
type Cand = (f64, Option<DateTime<Utc>>);

/// 버킷 번호에서 창 구분을 뗀 묶음 키. "3p-weekly" -> "3p".
fn family(bid: &str) -> &str {
    bid.strip_suffix("-5h").or_else(|| bid.strip_suffix("-weekly")).unwrap_or(bid)
}

/// 서버 그룹 이름을 표시 이름으로. "Claude and GPT models" -> "Claude and GPT".
fn group_label(name: &str) -> String {
    let t = name.trim();
    let cut = t.len().checked_sub(" models".len())
        .filter(|&i| t.is_char_boundary(i) && t[i..].eq_ignore_ascii_case(" models"))
        .map_or(t, |i| t[..i].trim_end());
    if cut.is_empty() { t.to_string() } else { cut.to_string() }
}

impl AgyParser {
    pub fn new() -> Self {
        Self::default()
    }

    /// 출력 바이트 -> 스냅샷. 상태가 SUCCESS가 아니거나 그룹이 없으면 None(웹 조회로 폴백).
    pub fn parse(&mut self, data: &[u8], provider_id: &str, now: DateTime<Utc>) -> Option<UsageSnapshot> {
        let root: Value = serde_json::from_slice(json_body(data)).ok()?;
        if root.get("status").and_then(Value::as_str) != Some("SUCCESS") {
            return None;
        }
        let groups = root.pointer("/command/data/groups")?.as_array().filter(|g| !g.is_empty())?;

        let mut gemini_5h: Option<Cand> = None;
        let mut gemini_weekly: Option<Cand> = None;
        let mut model_buckets: Vec<UsageModelBucket> = Vec::new();
        let mut raw_buckets: BTreeMap<String, f64> = BTreeMap::new();
        let mut urgent: Vec<Cand> = Vec::new();

        // 5시간·주간 대표가 될 묶음: 번호가 gemini인 것, 없으면 이름, 그것도 없으면 맨 앞 묶음.
        // 이름과 번호 가운데 하나가 바뀌어도 같은 묶음을 찾는다.
        let ids = |g: &Value| -> Vec<String> {
            g.get("buckets").and_then(Value::as_array).into_iter().flatten().filter_map(|b| b.get("id")?.as_str().map(|s| family(s).to_string())).collect()
        };
        let name_of = |g: &Value| g.get("name").and_then(Value::as_str).unwrap_or("").to_string();
        let core = groups.iter().position(|g| ids(g).iter().any(|k| k == "gemini"))
            .or_else(|| groups.iter().position(|g| name_of(g).to_lowercase().contains("gemini models")))
            .unwrap_or(0);
        let main_label = Some(group_label(&name_of(&groups[core]))).filter(|l| !l.is_empty());

        for (gi, g) in groups.iter().enumerate() {
            let group_name = g.get("name").and_then(Value::as_str).unwrap_or("");
            let group_lc = group_name.to_lowercase();
            let Some(buckets) = g.get("buckets").and_then(Value::as_array) else { continue };
            let is_core = gi == core;

            for b in buckets {
                let Some(rem) = b.get("remaining_fraction").and_then(Value::as_f64) else { continue };
                let raw_ratio = rem.clamp(0.0, 1.0);
                let bid = b.get("id").and_then(Value::as_str).unwrap_or("");
                let window = b.get("window").and_then(Value::as_str).unwrap_or("").to_lowercase();
                let reset_str = b.get("reset_time").and_then(Value::as_str).unwrap_or("");
                // 아직 시작되지 않은 창은 리셋 시각이 1970-01-01로 온다. 시각 없음으로 본다.
                let reset = if reset_str.is_empty() { None } else { parse_iso(reset_str).filter(|t| t.timestamp() > 0) };
                let is_5h = window == "5h" || bid.ends_with("-5h");
                // 5시간도 주간도 아닌 새 창은 따로 한 항목이 된다.
                let known_window = is_5h || window.is_empty() || window == "weekly";

                let ratio = match self.monotonic.get(bid) {
                    Some(prev) if !bid.is_empty() && prev.reset_time == reset_str && raw_ratio > prev.ratio && raw_ratio - prev.ratio < MONOTONIC_EPSILON => {
                        prev.ratio
                    }
                    _ => {
                        if !bid.is_empty() {
                            self.monotonic.insert(bid.to_string(), Latest { ratio: raw_ratio, reset_time: reset_str.to_string() });
                        }
                        raw_ratio
                    }
                };
                if !bid.is_empty() {
                    raw_buckets.insert(bid.to_string(), ratio);
                }

                if is_core && known_window && is_5h && gemini_5h.is_none() {
                    gemini_5h = Some((ratio, reset));
                    urgent.push((ratio, reset));
                } else if is_core && known_window && !is_5h && gemini_weekly.is_none() {
                    gemini_weekly = Some((ratio, reset));
                    urgent.push((ratio, reset));
                } else {
                    // 별도 모델 그룹(예: "Gemini 4 Argon", "Claude and GPT models"). 모델 구성이 자주 바뀌므로
                    // 고정 이름을 붙이지 않고 서버가 준 그룹 이름을 그대로 쓴다(끝의 " models"만 뗀다).
                    let label = if !group_name.is_empty() {
                        group_label(group_name)
                    } else {
                        b.get("name").and_then(Value::as_str).unwrap_or(bid).to_string()
                    };
                    let window_name = b.get("name").and_then(Value::as_str).unwrap_or(&window).trim_end_matches(" Limit Remaining");
                    let label = if known_window { label } else { format!("{label} {window_name}") };
                    // 새 창은 이름에 기간이 들어 있다.
                    let window_secs = (!known_window).then_some(0);
                    let key = if known_window { family(bid) } else { bid };
                    let key = Some(key.to_string()).filter(|k| !k.is_empty());
                    model_buckets.push(UsageModelBucket { key, label, remaining_ratio: ratio, reset_at: reset, is_five_hour: is_5h, window_secs });
                    // Gemini 계열 버킷은 Gemini 대표 잔여율(가장 급한 비율) 후보에 포함.
                    if bid.to_lowercase().contains("gemini") || group_lc.contains("gemini") {
                        urgent.push((ratio, reset));
                    }
                }
            }
        }

        // Gemini 후보가 없으면 전체 버킷 중 가장 급한 것을 쓴다.
        if urgent.is_empty() {
            urgent.extend(model_buckets.iter().map(|b| (b.remaining_ratio, b.reset_at)));
        }
        // 동률이면 먼저 나온 것(Swift `min(by:)`와 같다).
        let most_urgent = urgent.iter().copied().min_by(|a, b| a.0.total_cmp(&b.0))?;

        Some(UsageSnapshot {
            id: provider_id.to_string(),
            remaining_ratio: most_urgent.0,
            secondary_ratio: gemini_weekly.map(|w| w.0),
            opus_ratio: None,
            reset_at: most_urgent.1,
            secondary_reset_at: gemini_weekly.and_then(|w| w.1),
            opus_reset_at: None,
            status: UsageStatus::Ok,
            last_updated: now,
            plan: None,
            main_label,
            model_buckets: if model_buckets.is_empty() { None } else { Some(model_buckets) },
            five_hour_ratio: gemini_5h.map(|g| g.0),
            five_hour_reset_at: gemini_5h.and_then(|g| g.1),
            five_idle: false,
            five_secs: None,
            secondary_secs: None,
            raw_buckets: if raw_buckets.is_empty() { None } else { Some(raw_buckets) },
        })
    }
}
