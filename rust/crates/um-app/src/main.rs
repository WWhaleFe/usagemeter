#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! UsageMeter (Rust) 앱 진입점. 계획서 3장 `um-app`.
//! 지금 단계: 트레이(전체 메뉴·정보 패널) + 화면별 테두리 + 호버 + 로그인·로그아웃 + 사용량 실시간 조회 + 업데이트 확인.

mod agy_activity;
mod analytics_ui;
#[cfg(all(target_os = "macos", not(feature = "store")))]
mod brew_update;
mod chart_colors;
mod data;
mod direct;
mod export;
mod diagnostics;
#[cfg(all(target_os = "macos", not(feature = "store")))]
mod install;
mod ipc;
mod locallogs;
mod menu;
#[cfg(target_os = "macos")]
mod native_color;
mod notifications;
mod overlay;
mod panels;
#[cfg(target_os = "macos")]
mod widgets;
mod slime;
mod slime_data;
mod slime_edit;
mod state;
#[cfg(all(windows, feature = "store"))]
mod store_update;
mod symbols;
#[cfg(target_os = "macos")]
mod tray_title;
mod update;
mod web;
mod windows;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tauri::image::Image;
use tauri::tray::TrayIconBuilder;
use tauri::tray::{MouseButton, MouseButtonState, TrayIconEvent};
use tauri::{AppHandle, Manager};
use um_core::slime::config::TrayDo;
use um_core::i18n::tr;
use um_core::model::UsageSnapshot;
use um_providers::agy::AgyParser;

use overlay::Overlay;
use state::AppState;

type Shared = Arc<Mutex<AppState>>;
/// agy 단조 규칙 상태(Swift AgyQuotaFetcher.monotonicBuckets).
#[derive(Default)]
struct Agy {
    parser: Mutex<AgyParser>,
    flight: Mutex<(bool, Option<UsageSnapshot>)>,
    ready: std::sync::Condvar,
    gate: Mutex<um_providers::agy::Gate>,
}

impl Agy {
    /// 실행 중인 agy 요청은 결과를 함께 쓴다. 파서 잠금은 해석할 때만 잡는다.
    /// `period`: 정기 새로고침 주기. 실패하면 그때까지 다시 부르지 않는다.
    fn fetch(&self, period: Duration) -> Option<UsageSnapshot> {
        if self.gate.lock().unwrap().paused(Instant::now()) { return None; }
        let mut flight = self.flight.lock().unwrap();
        if flight.0 {
            while flight.0 { flight = self.ready.wait(flight).unwrap(); }
            return flight.1.clone();
        }
        flight.0 = true;
        drop(flight);
        // 오프라인이면 부르지 않는다. 로그인 갱신에 실패한 agy가 브라우저 로그인 탭을 연다.
        let result = if data::google_reachable() {
            self.gate.lock().unwrap().begin();
            let result = data::fetch_agy(&self.parser);
            // 정기 주기 직전에 풀어 다음 정기 조회는 막지 않는다.
            let pause = result.is_none().then(|| period.saturating_sub(Duration::from_secs(10)));
            self.gate.lock().unwrap().finish(Instant::now(), pause);
            result
        } else {
            tracing::info!("인터넷 연결 없음: agy 조회 건너뜀");
            None
        };
        let mut flight = self.flight.lock().unwrap();
        *flight = (false, result.clone());
        self.ready.notify_all();
        result
    }
}
/// 직접 호출용 HTTP 클라이언트(AI별, 쿠키는 메모리에만). 실패하면 버리고 다시 만든다.
struct DirectClients(Mutex<BTreeMap<String, DirectSession>>);

#[derive(Default)]
struct DirectSession {
    generation: u64,
    client: Option<reqwest::blocking::Client>,
    no_cookies: bool,
    removing: bool,
}

fn session_generation(app: &AppHandle, id: &str) -> u64 {
    app.state::<DirectClients>().0.lock().unwrap().get(id).map_or(0, |s| s.generation)
}

fn account_removing(app: &AppHandle, id: &str) -> bool {
    app.state::<DirectClients>().0.lock().unwrap().get(id).is_some_and(|s| s.removing)
}

/// 쿠키 캐시와 진행 중인 옛 조회를 함께 무효화한다(Swift WebSession.swift:380-389).
fn invalidate_session(app: &AppHandle, id: &str) {
    let cache = app.state::<DirectClients>();
    let mut cache = cache.0.lock().unwrap();
    let session = cache.entry(id.to_string()).or_default();
    session.generation += 1;
    session.client = None;
    session.no_cookies = false;
}

fn apply_current(app: &AppHandle, id: &str, generation: u64, snap: UsageSnapshot) {
    apply_checked(app, id, generation, snap, false);
}

/// `from_login`: 로그인 창이 직접 읽은 결과. 창 파기(destroy)는 메인 스레드에서 늦게 처리돼
/// 이 시점에도 창이 남아 있을 수 있으므로 "로그인 창이 열려 있으면 버림" 검사를 건너뛴다.
fn apply_checked(app: &AppHandle, id: &str, generation: u64, snap: UsageSnapshot, from_login: bool) {
    let cache = app.state::<DirectClients>();
    let cache = cache.0.lock().unwrap();
    if cache.get(id).is_some_and(|s| s.removing) || cache.get(id).map_or(0, |s| s.generation) != generation
        || (!from_login && app.get_webview_window(&format!("login-{id}")).is_some()) { return; }
    if !um_core::accounts::is_local(id) && !shared(app).lock().unwrap().main.provider_order.iter().any(|p| p == id) { return; }
    apply(app, id, snap);
    drop(cache);
    record_history(&mut shared(app).lock().unwrap());
    ipc::changed(app);
}

/// 직접 호출 경로를 쓸지(기본 켬, 0단계 S3·S5 통과: rust/docs/adr/0004). `UM_DIRECT=0`이면 웹뷰만.
fn direct_enabled() -> bool {
    std::env::var("UM_DIRECT").map_or(true, |v| v != "0")
}

/// 직접 호출: 만들어 둔 클라이언트 → 실패하면 쿠키를 새로 읽어 한 번 더. 둘 다 실패하면 None(웹뷰로 넘어감).
fn fetch_direct(app: &AppHandle, acct: &web::Acct) -> Option<serde_json::Value> {
    let cache = app.state::<DirectClients>();
    let generation = session_generation(app, &acct.id);
    for attempt in 0..2 {
        let cached = cache.0.lock().unwrap().get(&acct.id).and_then(|s| s.client.clone());
        let c = match cached {
            Some(c) if attempt == 0 => c,
            _ => {
                let c = match direct::client(app, acct) {
                    Ok(c) => c,
                    Err(direct::ClientError::NoCookies) => {
                        mark_no_cookies(app, &acct.id, generation);
                        return Some(serde_json::json!({"ok": false, "reason": "not_logged_in"}));
                    }
                    Err(direct::ClientError::Build) => return None,
                };
                let mut sessions = cache.0.lock().unwrap();
                let session = sessions.entry(acct.id.clone()).or_default();
                if session.generation != generation { return None; }
                session.client = Some(c.clone());
                c
            }
        };
        let raw = direct::probe_with(&c, acct.spec);
        if raw["ok"] == true {
            return Some(raw);
        }
        let mut sessions = cache.0.lock().unwrap();
        let session = sessions.entry(acct.id.clone()).or_default();
        if session.generation != generation { return None; }
        session.client = None;
    }
    None
}

/// 로그인으로 세션이 바뀔 때까지 빈 쿠키 저장소를 다시 열지 않는다.
fn mark_no_cookies(app: &AppHandle, id: &str, generation: u64) {
    let cache = app.state::<DirectClients>();
    let mut sessions = cache.0.lock().unwrap();
    let session = sessions.entry(id.to_string()).or_default();
    if session.generation == generation { session.no_cookies = true; }
}

thread_local! {
    /// 띠 창은 메인 스레드에서만 만지므로 여기 둔다.
    static OVERLAY: RefCell<Overlay> = RefCell::new(Overlay::default());
}

const TRAY_ID: &str = "main";
/// 조회 하나의 최대 대기(Gemini DOM 대기 최대 6초 + 로드 여유).
const PROBE_TIMEOUT: Duration = Duration::from_secs(25);

/// 개발·측정용: 테두리·트레이 없이 조회와 기록만(24시간 측정 등). `UM_HEADLESS=1`.
fn headless() -> bool {
    std::env::var("UM_HEADLESS").is_ok_and(|v| v == "1")
}

fn shared(app: &AppHandle) -> Shared {
    app.state::<Shared>().inner().clone()
}

fn redraw(app: &AppHandle) {
    if headless() {
        return;
    }
    let st = shared(app);
    let h = app.clone();
    let _ = app.run_on_main_thread(move || {
        let st = st.lock().unwrap();
        let _ = panels::reset_hover();
        OVERLAY.with(|o| o.borrow_mut().redraw(&st));
        slime::refresh(&st);
        update_tray(&h, &st);
        drop(st);
        panels::refresh_hover(&h);
    });
}

/// 트레이 아이콘·툴팁. (Swift StatusBarController.swift:847-858, 813-842)
fn update_tray(app: &AppHandle, st: &AppState) {
    #[cfg(windows)]
    if panels::menu_tracking() { panels::refresh_cards(app, st); return; }
    let lang = st.main.language;
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };
    {
        let menu = |left| cfg!(target_os = "macos") && panels::tray_does(st, left) == TrayDo::Menu;
        let (left, right) = (menu(true), menu(false));
        let _ = tray.with_inner_tray_icon(move |t| {
            t.set_show_menu_on_left_click(left);
            t.set_show_menu_on_right_click(right);
        });
        panels::refresh_cards(app, st);
    }

    let pick = st
        .snapshots
        .get(&st.main.menu_bar_icon_id)
        .map(|s| (st.main.menu_bar_icon_id.clone(), s))
        .or_else(|| {
            st.snapshots
                .iter()
                .min_by(|a, b| a.1.remaining_ratio.total_cmp(&b.1.remaining_ratio))
                .map(|(k, v)| (k.clone(), v))
        });
    let (ratio, color) = match &pick {
        Some((id, s)) => (
            Some(s.remaining_ratio),
            um_render::border::provider_color(&st.main, id),
        ),
        None => (None, [0.55, 0.55, 0.58, 1.0]),
    };
    // 메뉴바 % 표시: 선택 AI들의 표시 %를 'AI 표시 순서'대로. 아이콘을 다시 걸 때 클릭 영역이 제목 폭까지 늘어나므로 먼저 건다.
    #[cfg(target_os = "macos")]
    {
        let mut shown: Vec<(&String, &UsageSnapshot)> = st
            .snapshots
            .iter()
            .filter(|(id, _)| st.main.menu_bar_percent_ids.contains(*id))
            .collect();
        shown.sort_by_key(|(id, _)| st.main.order_index(id));
        let shown: Vec<(i64, [f64; 4])> = shown
            .into_iter()
            .map(|(id, s)| {
                ((st.main.bar_fill_mode.display_ratio(s.remaining_ratio) * 100.0).round() as i64, um_render::border::provider_color(&st.main, id))
            })
            .collect();
        let _ = tray.with_inner_tray_icon(move |t| {
            if let Some(item) = t.ns_status_item() {
                tray_title::apply(&item, &shown);
            }
        });
    }
    let pm = um_render::icon::ring_for_mode(ratio, st.main.bar_fill_mode, color, 2.0);
    let _ = tray.set_icon(Some(Image::new_owned(
        um_render::icon::to_straight_rgba(&pm),
        pm.width(),
        pm.height(),
    )));
    let mut tip: Vec<String> = st
        .snapshots
        .iter()
        .map(|(id, s)| {
            let name = st.main.account_name(id);
            let mark = if st.seeds.contains_key(id) { " *" } else { "" };
            format!("{name} {}%{mark}", (st.main.bar_fill_mode.display_ratio(s.remaining_ratio) * 100.0).round())
        })
        .collect();
    if tip.is_empty() {
        tip.push(tr("menu.noAI", lang));
    }
    // 호버 패널을 쓰는 동안 시스템 툴팁이 겹치지 않게 한다.
    let _ = tray.set_tooltip(if cfg!(target_os = "macos") || st.slime.tray_hover { None } else { Some(tip.join("\n")) });
}

/// 조회할 계정: 목록에 있는 것과, 아직 없더라도 이 컴퓨터에서 읽어 볼 Antigravity.
fn fetch_ids(app: &AppHandle) -> Vec<String> {
    let mut ids = shared(app).lock().unwrap().main.provider_order.clone();
    if !ids.iter().any(|id| um_core::accounts::is_local(id)) { ids.push(um_core::accounts::ANTIGRAVITY.into()); }
    ids
}

/// Antigravity는 agy로만 읽는다. 실패해도 다른 값으로 대신하지 않고 마지막 값을 둔다.
fn fetch_antigravity(app: &AppHandle) -> Option<UsageSnapshot> {
    use state::AgyState;
    if shared(app).lock().unwrap().agy == AgyState::Off { return None; }
    // 진단: UM_NO_AGY=1이면 agy가 없는 것으로 본다.
    let found = !std::env::var("UM_NO_AGY").is_ok_and(|v| v == "1") && data::find_agy().is_some();
    let (snap, now) = if found {
        let period = Duration::from_secs(shared(app).lock().unwrap().main.effective_refresh_minutes() as u64 * 60);
        let snap = app.state::<Agy>().fetch(period);
        let agy = if snap.is_some() { AgyState::Ok } else { AgyState::Failed };
        (snap, agy)
    } else {
        (None, AgyState::Missing)
    };
    let changed = shared(app).lock().unwrap().set_agy(now);
    if changed { ipc::changed(app); }
    snap
}

/// AI 하나 조회. (Swift WebSession.fetchUsage)
fn fetch_one(app: &AppHandle, id: &str) -> Option<UsageSnapshot> {
    if um_core::accounts::is_local(id) { return fetch_antigravity(app); }
    let acct = web::Acct::new(id)?;
    let sp = acct.spec;
    if account_removing(app, id) { return None; }
    if !shared(app).lock().unwrap().main.provider_order.iter().any(|p| p == id) { return None; }
    if app.get_webview_window(&format!("login-{id}")).is_some() {
        return None;
    }
    let no_cookies = app.state::<DirectClients>().0.lock().unwrap().get(id).is_some_and(|s| s.no_cookies);
    if no_cookies {
        return Some(um_providers::parse::snapshot_from_probe(id, &serde_json::json!({"ok": false, "reason": "not_logged_in"}), chrono::Utc::now()));
    }
    if direct_enabled() && sp.direct_fetch && !std::env::var("UM_S3").is_ok_and(|v| v == "1")
    {
        let t = std::time::Instant::now();
        if let Some(raw) = fetch_direct(app, &acct) {
            tracing::info!("{id} 직접 조회 {:.1}초 ok={}", t.elapsed().as_secs_f64(), raw["ok"] == true);
            return Some(um_providers::parse::snapshot_from_probe(
                id,
                &raw,
                chrono::Utc::now(),
            ));
        }
        tracing::info!("{id} 직접 조회 실패 → 웹뷰로");
    }
    let t0 = std::time::Instant::now();
    let generation = session_generation(app, id);
    let raw = web::probe(app, &acct, PROBE_TIMEOUT);
    if raw["no_cookies"] == true { mark_no_cookies(app, id, generation); }
    tracing::info!(
        "{id} 웹 조회 {:.1}초 ok={}",
        t0.elapsed().as_secs_f64(),
        raw["ok"]
    );
    // 0단계 S3: UM_S3=1이면 직접 호출도 해서 결과를 비교한다(상태·잔여율만 기록, 쿠키·토큰은 기록 안 함).
    if std::env::var("UM_S3").is_ok_and(|v| v == "1") && sp.direct_fetch {
        let t1 = std::time::Instant::now();
        let dr = direct::probe(app, &acct);
        let now = chrono::Utc::now();
        let (a, b) = (
            um_providers::parse::snapshot_from_probe(id, &raw, now),
            um_providers::parse::snapshot_from_probe(id, &dr, now),
        );
        tracing::info!(
            "S3 {id} 직접 {:.1}초 ok={} reason={} status={} | 웹 ok={} | 5h 같음={} 주간 같음={}",
            t1.elapsed().as_secs_f64(),
            dr["ok"],
            dr["reason"],
            dr["status"],
            raw["ok"],
            (a.remaining_ratio - b.remaining_ratio).abs() < 1e-9,
            a.secondary_ratio == b.secondary_ratio
        );
    }
    if raw["ok"] != true {
        tracing::info!("{id} 조회 실패: 인증 만료={}", raw["reason"] == "not_logged_in");
    }
    Some(um_providers::parse::snapshot_from_probe(
        id,
        &raw,
        chrono::Utc::now(),
    ))
}

/// 결과 반영(Swift ProviderManager.apply). 첫 실시간 결과가 오면 그 AI의 이력 값은 버린다.
fn apply(app: &AppHandle, id: &str, snap: UsageSnapshot) {
    let ok = snap.status == um_core::model::UsageStatus::Ok;
    let snap = {
        let st = shared(app);
        let mut st = st.lock().unwrap();
        st.apply_snapshot(id, snap);
        st.save();
        st.providers.get(id).and_then(|p| p.snapshot.clone())
    };
    // 키와 쉬는 중을 가린 뒤의 값으로 알린다.
    if ok && let Some(s) = snap { notifications::usage(app, id, &s); }
}

fn refresh_ids(app: &AppHandle, ids: &[String]) {
    std::thread::scope(|scope| {
        for id in ids {
            scope.spawn(move || {
                let generation = session_generation(app, id);
                if let Some(s) = fetch_one(app, id) { apply_current(app, id, generation, s); }
            });
        }
    });
    tidy();
}

/// 상자나 창이 닫히고 조회가 끝난 뒤 남은 메모리를 정리한다. 화면이 다 사라진 뒤에 하도록 조금 기다리고, 겹친 요청은 한 번만 한다.
fn tidy() {
    use std::sync::atomic::{AtomicBool, Ordering};
    static WAITING: AtomicBool = AtomicBool::new(false);
    if WAITING.swap(true, Ordering::SeqCst) { return; }
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_secs(3));
        WAITING.store(false, Ordering::SeqCst);
        um_render::text::trim();
        um_platform::release_memory();
    });
}

fn refresh_all(app: &AppHandle) {
    let ids = fetch_ids(app);
    refresh_ids(app, &ids);
}

/// 시작 재시도도 AI별로 진행한다(Swift ProviderManager.swift refreshWithRetry).
fn refresh_with_retry(app: &AppHandle) {
    let ids = fetch_ids(app);
    std::thread::scope(|scope| {
        for id in ids {
            scope.spawn(move || {
                for attempt in 0..um_providers::state::START_RETRY_ATTEMPTS {
                    if attempt > 0 {
                        std::thread::sleep(Duration::from_secs(um_providers::state::START_RETRY_INTERVAL_SECS));
                    }
                    let generation = session_generation(app, &id);
                    let Some(s) = fetch_one(app, &id) else { break };
                    let retry = um_providers::state::should_retry(&s);
                    apply_current(app, &id, generation, s);
                    if !retry { break; }
                }
            });
        }
    });
}

fn record_history(st: &mut AppState) {
    let now = chrono::Utc::now().timestamp_millis() as f64 / 1000.0;
    let live: Vec<(String, UsageSnapshot)> = st
        .providers
        .iter()
        .filter_map(|(k, p)| p.active_snapshot().map(|s| (k.clone(), s.clone())))
        .collect();
    let ratios = live
        .iter()
        .map(|(k, v)| (k.clone(), v.remaining_ratio))
        .collect();
    let buckets = live
        .iter()
        .filter_map(|(k, v)| v.raw_buckets.clone().map(|b| (k.clone(), b)))
        .collect();
    let items = live
        .iter()
        .map(|(k, v)| {
            (
                k.clone(),
                v.sub_items()
                    .into_iter()
                    .map(|i| (i.id, i.remaining_ratio))
                    .collect(),
            )
        })
        .collect();
    if let Some(db) = st.history.as_mut() {
        let _ = db.record(now, &ratios, &buckets, &items);
    }
}

/// 로그인/로그아웃 메뉴 클릭.
/// `ask`: 트레이 메뉴에서 눌렀을 때 Windows는 로그아웃 전에 묻는다(메뉴는 눌렀는지 알기 어렵고 되돌리려면 다시 로그인해야 한다).
fn toggle_account(app: &AppHandle, id: String, ask: bool) {
    let Some(acct) = web::Acct::new(&id) else { return };
    if account_removing(app, &id) { return; }
    let app = app.clone();
    std::thread::spawn(move || {
        let (logged_in, lang) = {
            let st = shared(&app);
            let st = st.lock().unwrap();
            (st.is_logged_in(&id), st.main.language)
        };
        #[cfg(windows)]
        if logged_in && ask {
            let name = shared(&app).lock().unwrap().main.account_name(&id);
            if !um_platform::dialog::confirm("UsageMeter", &um_core::i18n::tf("acct.logoutConfirm", lang, &name)) { return; }
        }
        #[cfg(not(windows))]
        let _ = ask;
        if logged_in {
            invalidate_session(&app, &id);
            web::logout(&app, &acct);
            // 쿠키 삭제 중에 시작된 직접 호출도 다시 무효화한다.
            invalidate_session(&app, &id);
            let st = shared(&app);
            let mut st = st.lock().unwrap();
            if let Some(p) = st.providers.get_mut(&id) {
                p.logout();
            }
            st.seeds.remove(&id);
            st.rebuild_snapshots();
            drop(st);
            ipc::changed(&app);
        } else {
            // 사전 확인 없이 바로 창을 띄운다. 쿠키만 보고 건너뛰면 Gemini처럼 쿠키는 남았는데 조회가 실패할 때
            // 창이 끝내 안 뜨고, 확인용 숨은 웹뷰 때문에 창도 최대 2초 늦게 떴다.
            // 이미 로그인돼 있으면 로그인 창이 첫 판정에서 스스로 닫히고 조회한다.
            login_and_refresh(&app, &acct, lang);
        }
    });
}

/// 로그인 창을 띄우고, 로그인이 확인되면(창은 자동으로 닫힘) 그 AI를 바로 조회한다.
fn login_and_refresh(
    app: &AppHandle,
    acct: &web::Acct,
    lang: um_core::types::AppLanguage,
) -> bool {
    if account_removing(app, &acct.id) || !shared(app).lock().unwrap().main.provider_order.contains(&acct.id) { return false; }
    let generation = session_generation(app, &acct.id);
    let t = std::time::Instant::now();
    let name = shared(app).lock().unwrap().main.account_name(&acct.id);
    let result = web::login(app, acct, &format!("{}  {}", name, tr("acct.login", lang)));
    tracing::info!(
        "{} 로그인 창 결과 ok={} 사용량={} {:.1}초",
        &acct.id,
        result.is_some(),
        result.as_ref().is_some_and(Option::is_some),
        t.elapsed().as_secs_f64()
    );
    let Some(raw) = result else { return false };
    if session_generation(app, &acct.id) != generation { return false; }
    // 쿠키가 바뀌었으니 직접 호출 클라이언트를 버린다.
    invalidate_session(app, &acct.id);
    match raw {
        // 로그인 창에서 이미 읽은 사용량을 바로 쓴다(숨은 조회 창을 다시 띄우지 않음).
        Some(raw) => {
            let generation = session_generation(app, &acct.id);
            apply_checked(app, &acct.id, generation, um_providers::parse::snapshot_from_probe(&acct.id, &raw, chrono::Utc::now()), true);
        }
        None => {
            // 로그인 창 파기가 끝나야 fetch_one이 조회를 건너뛰지 않는다(최대 3초 기다림).
            let label = format!("login-{}", acct.id);
            for _ in 0..30 {
                if app.get_webview_window(&label).is_none() { break; }
                std::thread::sleep(Duration::from_millis(100));
            }
            refresh_ids(app, std::slice::from_ref(&acct.id));
        }
    }
    true
}

/// 트레이 아이콘 영역(Tauri: 물리 px, 왼쪽 위 원점) → 전역 AppKit 좌표(pt, 왼쪽 아래 원점).
#[cfg(target_os = "macos")]
fn tray_rect(app: &AppHandle, r: &tauri::Rect) -> panels::Rect {
    // 서로 다른 배율의 모니터 사이에서도 AppKit의 실제 버튼 좌표를 우선한다.
    if let Some(rect) = app.tray_by_id(TRAY_ID).and_then(|tray| tray.with_inner_tray_icon(|t| {
        let mtm = objc2::MainThreadMarker::new()?;
        let item = t.ns_status_item()?;
        let button = item.button(mtm)?;
        let window = button.window()?;
        let rect = window.convertRectToScreen(button.convertRect_toView(button.bounds(), None));
        Some(panels::Rect { x: rect.origin.x, y: rect.origin.y, w: rect.size.width, h: rect.size.height })
    }).ok().flatten()) { return rect; }
    let scale = app.primary_monitor().ok().flatten().map(|m| m.scale_factor()).unwrap_or(2.0);
    let pos = r.position.to_logical::<f64>(scale);
    let size = r.size.to_logical::<f64>(scale);
    let primary_h = um_platform::display::displays().first().map(|d| d.height_pt).unwrap_or(0.0);
    panels::Rect { x: pos.x, y: primary_h - pos.y - size.height, w: size.width, h: size.height }
}

/// Windows 트레이 영역은 물리 픽셀을 유지하고 y축만 패널 기준으로 바꾼다.
#[cfg(windows)]
fn tray_rect(_app: &AppHandle, r: &tauri::Rect) -> panels::Rect {
    let pos = r.position.to_physical::<f64>(1.0);
    let size = r.size.to_physical::<f64>(1.0);
    panels::Rect { x: pos.x, y: -pos.y - size.height, w: size.width, h: size.height }
}

/// 패널 글꼴 로케일을 앱 언어에 맞춘다(같은 한자도 언어별 글꼴 모양).
fn apply_text_locale(lang: um_core::types::AppLanguage) {
    um_render::text::set_locale(match lang {
        um_core::types::AppLanguage::Korean => "ko-KR",
        um_core::types::AppLanguage::English => "en-US",
        um_core::types::AppLanguage::Japanese => "ja-JP",
    });
}

fn main() {
    let log_path = diagnostics::init();
    tracing::info!("UsageMeter {} 시작 (OS={}, 로그={})", update::current_version(), std::env::consts::OS, log_path.display());
    // 단일 인스턴스 검사보다 먼저: 옛 앱이 켜져 있으면 새 앱이 넘기고 꺼지기 때문이다.
    #[cfg(all(target_os = "macos", not(feature = "store")))]
    if install::settle() { return; }
    // Windows: 자동 감지(WPAD)만 켜진 PC에서 WebView2가 프록시를 찾느라 20초 넘게 멈추지 않게 하고,
    // 숨은 조회 창의 백그라운드 제한을 끈다.
    // 웹뷰를 하나도 만들기 전에 정해야 하고, 사용자가 직접 정한 값은 건드리지 않는다.
    #[cfg(windows)]
    if std::env::var_os("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS").is_none() {
        let args = um_platform::webview_proxy::current_browser_args();
        tracing::info!("WebView2 인자: {args}");
        // SAFETY: 다른 스레드를 만들기 전(main 시작)이라 환경 변수를 바꿔도 경쟁이 없다.
        unsafe { std::env::set_var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS", args) };
    }
    // 설정·이력은 setup에서 읽는다. 단일 인스턴스 플러그인이 먼저 돌아야 두 번째 실행(바로가기 등)이
    // 무거운 로드와 설정 저장 없이 곧바로 기존 앱에 설정 창을 넘기고 끝난다.
    let shared_state: Shared = Arc::new(Mutex::new(AppState::unloaded()));

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            windows::open(app, "settings#login");
        }))
        .manage(shared_state.clone())
        .manage(Agy::default())
        .manage(DirectClients(Mutex::new(BTreeMap::new())))
        .manage(ipc::Editing::default())
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, None))
        .invoke_handler(tauri::generate_handler![ipc::ui_state, ipc::ui_set, ipc::ui_action, analytics_ui::ui_analytics, locallogs::ui_locallogs, locallogs::ui_locallogs_set, locallogs::ui_tokens, symbols::ui_symbol, export::ui_export])
        .setup(move |app| {
            {
                let mut st = shared_state.lock().unwrap();
                *st = AppState::load();
                let ids = st.main.provider_order.clone();
                let seeds = st
                    .history
                    .as_ref()
                    .map(|db| data::seed_from_history(db, &ids, &st.names, chrono::Utc::now()))
                    .unwrap_or_default();
                if st.main.keep_logged_in { st.seeds = seeds; }
                st.rebuild_snapshots();
            }
            let dir = shared_state.lock().unwrap().dir.clone();
            app.manage(locallogs::LocalLogs::new(&dir));
            locallogs::start(app.handle());
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            #[cfg(target_os = "macos")]
            notifications::init();
            let lang = shared_state.lock().unwrap().main.language;
            apply_text_locale(lang);
            let menu = menu::build(app.handle(), &shared_state.lock().unwrap())?;
            if !headless() {
                #[cfg(all(target_os = "macos", not(feature = "store")))]
                update::watch_bundle_replacement(app.handle());
                let pm = um_render::icon::ring(None, [0.55, 0.55, 0.58, 1.0], 2.0);
                TrayIconBuilder::with_id(TRAY_ID)
                    .icon(Image::new_owned(um_render::icon::to_straight_rgba(&pm), pm.width(), pm.height()))
                    .menu(&menu)
                    // 클릭 설정은 첫 redraw에서 적용한다.
                    .show_menu_on_left_click(false)
                    .on_tray_icon_event(|tray, e| {
                        {
                            let app = tray.app_handle();
                            match e {
                                TrayIconEvent::Enter { rect, .. } => panels::tray_hover(app, tray_rect(app, &rect), true),
                                #[cfg(windows)]
                                TrayIconEvent::Move { rect, .. } => panels::tray_hover(app, tray_rect(app, &rect), true),
                                TrayIconEvent::Leave { rect, .. } => panels::tray_hover(app, tray_rect(app, &rect), false),
                                TrayIconEvent::Click { button, button_state, rect, .. } if matches!(button, MouseButton::Left | MouseButton::Right) => {
                                    let st = shared(app);
                                    let does = panels::tray_does(&st.lock().unwrap(), button == MouseButton::Left);
                                    if does == TrayDo::Box {
                                        if button_state == MouseButtonState::Up { slime::tray_click(app, tray_rect(app, &rect)); }
                                        return;
                                    }
                                    let card = does == TrayDo::Card;
                                    if card && button_state == MouseButtonState::Up {
                                        panels::toggle_card(app, tray_rect(app, &rect));
                                    } else if !card {
                                        #[cfg(target_os = "macos")]
                                        if button_state == MouseButtonState::Down { panels::menu_opening(); }
                                        #[cfg(windows)]
                                        if button_state == MouseButtonState::Up {
                                            let app = app.clone();
                                            let rect = tray_rect(&app, &rect);
                                            let together = panels::menu_with_card(&st.lock().unwrap());
                                            let _ = tray.app_handle().run_on_main_thread(move || panels::show_menu(&app, rect, together));
                                        }
                                    }
                                }
                                _ => {}
                            }
                        }
                    })
                    .on_menu_event(|app, e| menu::on_event(app, e.id().as_ref()))
                    .build(app)?;
                panels::init(app.handle());
                slime::init(app.handle());
                #[cfg(target_os = "macos")]
                widgets::init(app.handle());
                #[cfg(debug_assertions)]
                slime::script::start(app.handle());
            }
            // 작업 표시줄이 앞으로 오면 테두리 띠를 다시 그 위로 올린다.
            #[cfg(windows)]
            um_platform::keep_strips_on_top();
            shared_state.lock().unwrap().sync_displays(&um_platform::display::displays());
            // 3.7.0까지 Store판은 듣지 않는 레지스트리에 자동 실행을 적었다. 켜 두었던 사람은 StartupTask로 옮긴다.
            #[cfg(windows)]
            {
                use tauri_plugin_autostart::ManagerExt;
                let al = app.autolaunch();
                if um_platform::startup::enabled() == Some(false) && al.is_enabled().unwrap_or(false) {
                    let _ = um_platform::startup::set(true);
                    let _ = al.disable();
                }
            }
            web::cleanup_stores(app.handle(), &shared_state.lock().unwrap().main.extra_accounts);
            agy_activity::start(app.handle());
            redraw(app.handle());
            // 개발용: UM_OPEN_WINDOW=settings[#탭] 또는 analytics로 시작하면 그 창을 바로 연다.
            if let Ok(page) = std::env::var("UM_OPEN_WINDOW") {
                windows::open(app.handle(), &page);
            }

            // 시작 조회(재시도 포함) 후 갱신 주기마다 전체 조회.
            let h = app.handle().clone();
            std::thread::spawn(move || {
                if !shared(&h).lock().unwrap().main.keep_logged_in {
                    let ids = shared(&h).lock().unwrap().main.provider_order.clone();
                    for id in ids {
                        if let Some(acct) = web::Acct::new(&id) {
                            invalidate_session(&h, &id);
                            web::logout(&h, &acct);
                        }
                    }
                    let st = shared(&h);
                    let mut st = st.lock().unwrap();
                    st.seeds.clear();
                    st.rebuild_snapshots();
                    drop(st);
                    ipc::changed(&h);
                }
                refresh_with_retry(&h);
                #[cfg(windows)]
                if !headless() {
                    let st = shared(&h);
                    let st = st.lock().unwrap();
                    let needs_login = st.snapshots.is_empty() && !st.providers.values().any(|p| p.logged_in);
                    drop(st);
                    if needs_login { windows::open(&h, "settings#login"); }
                }
                // 개발용: UM_TEST_LOGIN=<id>면 로그인 창을 강제로 띄워 자동 판정·닫힘을 확인한다.
                if let Some(acct) = std::env::var("UM_TEST_LOGIN")
                    .ok()
                    .and_then(|id| web::Acct::new(&id))
                {
                    let lang = shared(&h).lock().unwrap().main.language;
                    login_and_refresh(&h, &acct, lang);
                }
                loop {
                    let mins = shared(&h).lock().unwrap().main.effective_refresh_minutes();
                    // 개발용: UM_REFRESH_SECS로 주기를 짧게(메모리·누수 측정).
                    let secs = std::env::var("UM_REFRESH_SECS")
                        .ok()
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(mins as u64 * 60);
                    // 1초씩 기다리며 주기 설정이 바뀌면 새 주기로 다시 시작(Swift는 주기 변경 시 타이머 재설정).
                    let mut waited = 0;
                    while waited < secs {
                        std::thread::sleep(Duration::from_secs(1));
                        waited += 1;
                        if shared(&h).lock().unwrap().main.effective_refresh_minutes() != mins {
                            break;
                        }
                    }
                    if waited >= secs {
                        refresh_all(&h);
                    }
                }
            });
            // 분석 내용 자동 저장(설정 "내보내기" 탭에서 켬).
            if !headless() {
                export::start(app.handle().clone());
            }
            // 업데이트 자동 확인: 시작 때 + 24시간마다(설정으로 끔). (Swift UpdateChecker.swift:88-98)
            // Windows Store판은 6시간마다 Store에 묻는다(Store는 하루 10번까지만 새로 확인한다). macOS Store판은 없음.
            if update::ENABLED && !headless() {
                let h = app.handle().clone();
                let every = if update::STORE_WIN { 6 * 3600 } else { 24 * 3600 };
                std::thread::spawn(move || {
                    loop {
                        if update::wants_check(&shared(&h).lock().unwrap().main) {
                            menu::check_update(&h);
                        }
                        std::thread::sleep(Duration::from_secs(every));
                    }
                });
            }
            // 화면 연결·해제·해상도·Dock·작업 표시줄 변경 감지(3초 간격 비교).
            let h = app.handle().clone();
            std::thread::spawn(move || {
                loop {
                    std::thread::sleep(Duration::from_secs(3));
                    let h2 = h.clone();
                    let _ = h.run_on_main_thread(move || {
                        // 훅이 놓친 경우(예: 다른 항상 위 창)에도 3초 안에 다시 맨 앞으로.
                        #[cfg(windows)]
                        um_platform::raise_strips();
                        if OVERLAY.with(|o| o.borrow_mut().check_displays()) {
                            shared(&h2).lock().unwrap().sync_displays(&um_platform::display::displays());
                            panels::refresh_displays();
                            slime::refresh_displays();
                            ipc::changed(&h2);
                        }
                    });
                }
            });
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("UsageMeter 시작 실패")
        .run(|_, e| {
            if let tauri::RunEvent::ExitRequested { api, code, .. } = e {
                // 창을 모두 닫아도 트레이 앱은 계속 돈다. 명시적 종료(code 있음)만 허용.
                if code.is_none() {
                    api.prevent_exit();
                }
            }
        });
}
