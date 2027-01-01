//! 앱 상태: 설정(주·화면별), 사용량 스냅샷, 이력 DB. 저장 위치와 Swift 버전 가져오기.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use um_core::history::HistoryDb;
use um_core::model::UsageSnapshot;
use um_core::settings::{SavedPreset, Settings};
use um_providers::state::ProviderState;

/// 정식판은 Swift 폴더에 Rust 파일만 추가한다. Swift 설정·history.json은 읽기만 한다.
#[cfg(feature = "production")]
const DATA_DIR_NAME: &str = "UsageMeter";
/// 개발 중에는 Swift 버전과 섞이지 않게 따로 저장한다.
#[cfg(not(feature = "production"))]
const DATA_DIR_NAME: &str = "UsageMeter-rs";

pub struct AppState {
    pub dir: PathBuf,
    pub sent_notifications: std::collections::BTreeSet<String>,
    pub main: Settings,
    /// 화면 id → 그 화면 테두리 설정(테두리 필드만 의미 있음, 나머지는 `main`을 따른다).
    pub displays: BTreeMap<String, Settings>,
    pub main_display_id: Option<String>,
    display_widths: BTreeMap<String, f64>,
    /// 화면 id → 모니터 모델 키(Windows EDID). 다른 단자에 꽂아 id가 바뀐 같은 모니터를 알아본다.
    display_models: BTreeMap<String, String>,
    /// 지금 연결된 화면 id(화면 순서). `sync_displays`가 채운다.
    pub connected_displays: Vec<String>,
    pub disabled_displays: Vec<String>,
    /// 테두리·트레이에 그릴 스냅샷(`rebuild_snapshots`가 만든다).
    pub snapshots: BTreeMap<String, UsageSnapshot>,
    /// AI별 로그인·조회 상태(Swift ProviderManager.states).
    pub providers: BTreeMap<String, ProviderState>,
    /// 이력에서 되살린 마지막 값. 그 AI의 첫 실시간 결과가 오면 지운다.
    pub seeds: BTreeMap<String, UsageSnapshot>,
    pub hide_overlay: bool,
    /// 솟는 상자(3.0) 설정. 2.3으로 되돌려도 남도록 `slime.json`에 따로 둔다.
    pub slime: um_core::slime::config::SlimeConfig,
    /// 상자 배치를 고치는 중이면 그 상태(저장하지 않는다).
    pub slime_edit: Option<crate::slime_edit::SlimeEdit>,
    pub history: Option<HistoryDb>,
    /// 저장 프리셋(최대 10개)과 "기본 상태"(설정 창에서 저장·되돌리기).
    pub presets: Vec<SavedPreset>,
    pub default_snapshot: Option<um_core::settings::SettingsSnapshot>,
    pub update: crate::update::UpdateState,
    pub download: crate::update::DownloadState,
    /// 화면에 보일 최신 버전(Windows Store판). 확인 전이면 None.
    pub latest_version: Option<String>,
    /// 세부 항목의 이름표(키 → 서버가 마지막으로 준 이름).
    pub names: um_core::item_names::ItemNames,
    pub agy: AgyState,
    /// Windows Store판: Store 설정 때문에 조용히 설치하지 못했다.
    pub install_blocked: bool,
}

/// Antigravity CLI(`agy`)의 상태. 계정 화면에서 연결 방법을 안내할 때 쓴다.
#[derive(Debug, Clone, Copy, PartialEq, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum AgyState {
    #[default]
    Unknown,
    /// 설치돼 있지 않다.
    Missing,
    /// 설치돼 있지만 읽지 못했다(로그인이 풀렸거나 응답이 없다).
    Failed,
    Ok,
    /// 사용자가 연결을 끊었다. 다시 연결할 때까지 `agy`를 실행하지 않는다.
    Off,
}

/// 연결을 끊어 둔 표시. `agy`의 로그인과는 상관없다.
const AGY_OFF: &str = "antigravity_off";

/// 설정 파일과 이력을 `back`에 복사한다.
fn backup(dir: &Path, back: &Path, db: &HistoryDb) -> std::result::Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all(back.join("displays"))?;
    for (from, to) in [(dir.to_path_buf(), back.to_path_buf()), (dir.join("displays"), back.join("displays"))] {
        for e in std::fs::read_dir(from).into_iter().flatten().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "json")) {
            std::fs::copy(e.path(), to.join(e.file_name()))?;
        }
    }
    let copy = back.join("history.db");
    if copy.exists() { std::fs::remove_file(&copy)?; }
    db.backup_to(&copy)?;
    Ok(())
}

/// 3.7: 한도의 키와 기간을 다시 정리하기 전에 쓰던 자료의 사본을 한 번 남긴다.
fn backup_37(dir: &Path) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let back = dir.join("backup-before-3.7.0");
    if back.join("done").exists() { return Ok(()); }
    backup(dir, &back, &HistoryDb::open(dir.join("history.db"))?)?;
    std::fs::write(back.join("done"), "1")?;
    Ok(())
}

/// 3.4: 예전에 "gemini"에 함께 담던 `agy` 자료를 Antigravity로 옮긴다. 옮기기 전에 폴더 안에 사본을 남기고, 끝나면 다시 하지 않는다.
fn split_antigravity(dir: &Path) -> std::result::Result<(), Box<dyn std::error::Error>> {
    use um_core::service_split as split;
    let mark = dir.join("antigravity_split_done");
    if mark.exists() { return Ok(()); }
    let back = dir.join("backup-before-3.4.0");
    let done = back.join("done");
    // 못 읽는 파일은 멈추고, 내용이 깨진 파일은 앱도 쓰지 못하므로 건너뛴다.
    let read = |p: &Path| -> std::io::Result<Option<serde_json::Value>> {
        match std::fs::read_to_string(p) {
            Ok(t) => Ok(serde_json::from_str(&t).ok()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        }
    };
    let mut db = HistoryDb::open(dir.join("history.db"))?;
    let known = read(&dir.join("known_items.json"))?;
    // 사본만 있고 표시가 없으면 옮기다 끊긴 것이라 이어서 한다.
    let used = done.exists() || db.has_agy()? || known.as_ref().is_some_and(|v| v["gemini"].to_string().contains("\"model:"));
    if used {
        let displays: Vec<PathBuf> = std::fs::read_dir(dir.join("displays")).into_iter().flatten().flatten().map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
        if !done.exists() {
            backup(dir, &back, &db)?;
            std::fs::write(&done, "1")?;
        }
        let apply = |db: &mut HistoryDb| -> std::result::Result<usize, Box<dyn std::error::Error>> {
            let moved = db.split_agy()?;
            let edit = |p: PathBuf, f: &dyn Fn(&mut serde_json::Value)| -> std::io::Result<()> {
                let Some(mut v) = read(&p)? else { return Ok(()) };
                f(&mut v);
                let tmp = p.with_extension("json.tmp");
                std::fs::write(&tmp, v.to_string())?;
                std::fs::rename(tmp, p)
            };
            for p in displays.iter().cloned().chain([dir.join("settings.json")]) { edit(p, &split::settings)?; }
            edit(dir.join("presets.json"), &|v| {
                if !v.is_object() { return; }
                for p in v["presets"].as_array_mut().into_iter().flatten() { split::settings(&mut p["snapshot"]); }
                split::settings(&mut v["default"]);
            })?;
            edit(dir.join("slime.json"), &split::slime)?;
            edit(dir.join("known_items.json"), &split::known_items)?;
            edit(dir.join("notifications.json"), &split::notifications)?;
            Ok(moved)
        };
        match apply(&mut db) {
            Ok(moved) => tracing::info!("Antigravity 분리: 이력 표본 {moved}개를 옮김"),
            Err(e) => {
                // 반만 옮긴 자료로 앱이 돌지 않게 사본으로 되돌리고, 다음 시작에 처음부터 다시 한다.
                drop(db);
                for f in ["history.db-wal", "history.db-shm"] { let _ = std::fs::remove_file(dir.join(f)); }
                for e in std::fs::read_dir(&back)?.flatten().filter(|e| e.path().is_file() && e.file_name() != "done") {
                    std::fs::copy(e.path(), dir.join(e.file_name()))?;
                }
                for e in std::fs::read_dir(back.join("displays"))?.flatten() { std::fs::copy(e.path(), dir.join("displays").join(e.file_name()))?; }
                std::fs::remove_file(&done)?;
                return Err(e);
            }
        }
    }
    std::fs::write(mark, "1")?;
    Ok(())
}

impl AppState {
    fn new(dir: PathBuf) -> Self {
        Self {
            dir,
            sent_notifications: Default::default(),
            main: Settings::default(),
            displays: BTreeMap::new(),
            main_display_id: None,
            display_widths: BTreeMap::new(),
            display_models: BTreeMap::new(),
            connected_displays: Vec::new(),
            disabled_displays: vec![],
            snapshots: BTreeMap::new(),
            providers: BTreeMap::new(),
            seeds: BTreeMap::new(),
            hide_overlay: false,
            slime: Default::default(),
            slime_edit: None,
            history: None,
            presets: vec![],
            default_snapshot: None,
            update: Default::default(),
            download: Default::default(),
            latest_version: None,
            install_blocked: false,
            names: Default::default(),
            agy: AgyState::default(),
        }
    }

    /// 파일을 읽기 전 빈 상태. 두 번째 실행이 기존 앱에 넘기고 끝날 때까지 디스크를 건드리지 않으려고 쓴다.
    pub fn unloaded() -> Self {
        Self::new(data_dir())
    }

    /// 선 옆 정보 카드는 메뉴바 정보 카드와 한 값을 썼다. 이제 따로 고르므로 보이던 그대로 한 번만 옮긴다.
    fn split_line_card(&mut self) {
        if std::fs::read_to_string(self.dir.join("slime.json")).is_ok_and(|t| t.contains("\"lineView\"")) { return; }
        self.slime.line_view = self.slime.card_view;
        self.slime.line_info = um_core::slime::config::LINE_INFO.iter().zip(crate::panels::menu_info(&self.main)).filter(|x| x.1).map(|x| x.0.to_string()).collect();
    }

    pub fn load() -> Self {
        let dir = data_dir();
        let _ = std::fs::create_dir_all(dir.join("displays"));
        let first_run = !dir.join("settings.json").exists();
        if !first_run && let Err(e) = split_antigravity(&dir) { tracing::warn!("Antigravity 분리 실패, 다음 시작에 다시 한다: {e}"); }
        // 사본을 남기지 못하면 이력과 기억한 항목을 바꾸지 않고 다음 시작에 다시 한다.
        let kept = first_run || backup_37(&dir).inspect_err(|e| tracing::warn!("자료 사본을 남기지 못함: {e}")).is_ok();
        let mut st = Self::new(dir.clone());
        // 쓰던 사람은 테두리 선과 상자를 함께, 새로 설치하면 상자만으로 시작한다.
        let known_user = !first_run || um_core::settings::default_swift_plist_path().is_some_and(|p| p.exists());
        st.slime = read_slime(&dir, known_user);
        if first_run {
            st.import_swift();
        } else {
            st.read_files();
        }
        #[cfg(windows)]
        {
            // 이전 버전이 displays.json에 남긴 장치 경로도 새 ID에 맞춘다.
            use um_platform::display::file_id;
            st.main_display_id = st.main_display_id.map(|id| file_id(&id));
            st.disabled_displays = st.disabled_displays.into_iter().map(|id| file_id(&id)).collect();
            st.display_widths = st.display_widths.into_iter().map(|(id, w)| (file_id(&id), w)).collect();
        }
        // 3.0에서는 선을 끈 화면에서 상자도 열리지 않았다. 이제 따로 고르므로 한 번만 옮긴다.
        if std::fs::read_to_string(dir.join("slime.json")).is_ok_and(|t| !t.contains("\"placeOff\"")) {
            st.slime.place_off = st.disabled_displays.iter().map(|id| (id.clone(), um_core::slime::config::Place::EDGES.to_vec())).collect();
        }
        // 자세히 보기는 "세부 항목"의 메뉴 칸을 따랐다. 이제 따로 고르므로 보이던 그대로 한 번만 옮긴다.
        if !std::fs::read_to_string(dir.join("slime.json")).is_ok_and(|t| t.contains("\"detailView\"")) {
            st.slime.detail_view.limits_off = st.main.sub_item_menu_hidden.iter().cloned().collect();
        }
        if dir.join(AGY_OFF).exists() { st.agy = AgyState::Off; }
        st.split_line_card();
        st.main.apply_platform_rules(cfg!(windows));
        for s in st.displays.values_mut() {
            s.apply_platform_rules(cfg!(windows));
        }
        // 2.2.1: "호버 영역을 배치 영역과 같게"를 기본으로 켠다. 2.2.0이 꺼짐으로 저장해 둔 값도 한 번만 켠다.
        let follow_mark = dir.join("hover_follow_default_on");
        if !follow_mark.exists() {
            st.main.hover_follow_layout = true;
            let _ = std::fs::write(&follow_mark, "1");
        }
        // 쓰던 사람은 보던 줄이 사라지지 않게 모두, 새로 설치하면 빠듯한 모델만.
        if !known_user { st.main.sub_item_tight_models = true; }
        st.hide_overlay = st.main.hide_overlay_on_launch;
        st.history = HistoryDb::open(dir.join("history.db"))
            .map_err(|e| tracing::warn!("이력 DB 열기 실패: {e}"))
            .ok();
        if first_run {
            st.import_swift_history();
        }
        if let Some(n) = std::fs::read_to_string(dir.join("item_names.json")).ok().and_then(|t| serde_json::from_str(&t).ok()) { st.names = n; }
        if kept { st.rename_items(); }
        for (id, p) in &st.providers { st.names.seed(id, p.known_items.iter().map(|k| k.id.clone())); }
        st.sync_accounts();
        st.save();
        // Swift 버전에서 가져온 자료도 나눈다.
        if first_run && known_user && dir.join("settings.json").exists() {
            drop(st);
            return Self::load();
        }
        // 새로 설치하면 처음부터 나뉘어 있어 옮길 것이 없다.
        if first_run { let _ = std::fs::write(dir.join("antigravity_split_done"), "1"); }
        st
    }

    /// 이름이 키였던 때의 이력과 기억한 항목을 지금 키로 바꾼다. 두 번 해도 같다.
    fn rename_items(&mut self) {
        use um_core::item_names::current_id;
        for id in &self.main.provider_order {
            let service = um_core::accounts::service_of(id).unwrap_or(id);
            if service != "grok" { continue; }
            if let Some(db) = self.history.as_mut() {
                for old in ["5h", "model:grok-4:5h", "model:grok-4:weekly", "model:grok-3:5h", "model:grok-3:weekly"] {
                    if let Err(e) = db.rename_item(id, old, &current_id(service, old)) { tracing::warn!("{id} 이력의 이름을 바꾸지 못함: {e}"); }
                }
            }
            for k in self.providers.get_mut(id).into_iter().flat_map(|p| &mut p.known_items) { k.id = current_id(service, &k.id); }
        }
    }

    /// 첫 실행: Swift 버전 설정을 가져온다(계획서 7장). 원본은 건드리지 않는다.
    fn import_swift(&mut self) {
        let Some(path) = um_core::settings::default_swift_plist_path().filter(|p| p.exists())
        else {
            return;
        };
        match um_core::settings::import_from_plist(&path) {
            Ok(imp) => {
                if let Some(cur) = imp.usable_current() {
                    self.main = Settings::from_snapshot(cur);
                }
                for (id, snap) in &imp.displays {
                    self.displays
                        .insert(id.clone(), Settings::from_snapshot(snap));
                }
                self.main_display_id = imp.main_display_uuid.clone();
                self.disabled_displays = imp.disabled_displays.clone();
                self.presets = imp.presets.clone();
                // 세부 항목을 기억해 두면 로그아웃 중에도 설정 탭에서 항목을 고칠 수 있다(Swift knownSubItems).
                for (id, items) in &imp.known_sub_items {
                    self.providers.entry(id.clone()).or_default().known_items =
                        items.iter().map(|k| um_providers::state::KnownItem { id: k.id.clone(), ratio: k.ratio }).collect();
                }
                self.default_snapshot = imp.default_settings.clone();
                for w in &imp.warnings {
                    tracing::warn!("Swift 설정 가져오기: {w}");
                }
            }
            Err(e) => tracing::warn!("Swift 설정 가져오기 실패: {e}"),
        }
    }

    fn import_swift_history(&mut self) {
        let Some(db) = self.history.as_mut() else {
            return;
        };
        let Some(home) = directories::BaseDirs::new() else {
            return;
        };
        let p = home.data_dir().join("UsageMeter").join("history.json");
        if p.exists() {
            match db.import_swift_history_json(&p) {
                Ok(s) => tracing::info!("Swift 이력 가져옴: 표본 {}개", s.samples),
                Err(e) => tracing::warn!("Swift 이력 가져오기 실패: {e}"),
            }
        }
    }

    fn read_files(&mut self) {
        self.sent_notifications = std::fs::read_to_string(self.dir.join("notifications.json")).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        if let Some(s) = read_json(&self.dir.join("settings.json")) {
            self.main = s;
        }
        if let Ok(rd) = std::fs::read_dir(self.dir.join("displays")) {
            for e in rd.flatten() {
                let p = e.path();
                if let (Some(id), Some(s)) = (p.file_stem().and_then(|x| x.to_str()), read_json(&p))
                {
                    self.displays.insert(id.to_string(), s);
                }
            }
        }
        if let Ok(t) = std::fs::read_to_string(self.dir.join("known_items.json")) {
            let known = serde_json::from_str::<BTreeMap<String, Vec<um_providers::state::KnownItem>>>(&t)
                .or_else(|_| serde_json::from_str::<BTreeMap<String, Vec<(String, f64)>>>(&t).map(|v| {
                    v.into_iter().map(|(id, items)| (id, items.into_iter().map(|(id, ratio)| um_providers::state::KnownItem { id, ratio }).collect())).collect()
                }));
            if let Ok(known) = known {
                for (id, items) in known { self.providers.entry(id).or_default().known_items = items; }
            }
        }
        if let Ok(t) = std::fs::read_to_string(self.dir.join("presets.json"))
            && let Ok(v) = serde_json::from_str::<serde_json::Value>(&t)
        {
            self.presets = serde_json::from_value(v["presets"].clone()).unwrap_or_default();
            self.default_snapshot = serde_json::from_value(v["default"].clone()).ok().flatten();
        }
        if let Ok(t) = std::fs::read_to_string(self.dir.join("displays.json"))
            && let Ok(v) = serde_json::from_str::<serde_json::Value>(&t)
        {
            self.main_display_id = v["main"].as_str().map(String::from);
            self.display_widths = serde_json::from_value(v["widths"].clone()).unwrap_or_default();
            self.display_models = serde_json::from_value(v["models"].clone()).unwrap_or_default();
            self.disabled_displays = v["disabled"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(String::from))
                        .collect()
                })
                .unwrap_or_default();
        }
    }

    pub fn save(&self) {
        if let Ok(t) = serde_json::to_string(&self.sent_notifications) {
            let _ = std::fs::write(self.dir.join("notifications.json"), t);
        }
        if let Ok(t) = self.main.to_json() {
            let _ = std::fs::write(self.dir.join("settings.json"), t);
        }
        for (id, s) in &self.displays {
            if let Ok(t) = s.to_json() {
                let _ = std::fs::write(self.dir.join("displays").join(format!("{}.json", um_platform::display::file_id(id))), t);
            }
        }
        if let Ok(t) = serde_json::to_string_pretty(&self.slime) {
            let _ = std::fs::write(self.dir.join("slime.json"), t);
        }
        // Swift는 UserDefaults JSON을 사용한다. 가져온 스냅샷 형식을 그대로 보존한다(OverlaySettings.swift:1348-1357).
        let presets = serde_json::json!({"presets": self.presets, "default": self.default_snapshot});
        let _ = std::fs::write(self.dir.join("presets.json"), presets.to_string());
        let known: BTreeMap<_, _> = self.providers.iter().map(|(id, p)| (id, &p.known_items)).collect();
        if let Ok(t) = serde_json::to_string(&known) {
            let _ = std::fs::write(self.dir.join("known_items.json"), t);
        }
        if let Ok(t) = serde_json::to_string(&self.names) {
            let _ = std::fs::write(self.dir.join("item_names.json"), t);
        }
        let v =
            serde_json::json!({ "main": self.main_display_id, "disabled": self.disabled_displays, "widths": self.display_widths, "models": self.display_models });
        let _ = std::fs::write(self.dir.join("displays.json"), v.to_string());
    }

    /// 첫 실행·새 화면 맞춤과 기존 화면 해상도 적응(Swift OverlaySettings.swift:985-1092).
    pub fn sync_displays(&mut self, ds: &[um_platform::display::DisplayInfo]) {
        use um_core::settings::{ScreenInfo, NotchInfo, device_fit, adapt_to_screen_change};
        self.adopt_known_displays(&ds.iter().map(|d| (d.id.as_str(), d.legacy_id.as_deref(), d.model_key.as_deref())).collect::<Vec<_>>());
        if self.main_display_id.is_none() {
            self.main_display_id = ds.iter().find(|d| d.is_builtin).or_else(|| ds.first()).map(|d| d.id.clone());
        }
        self.connected_displays = ds.iter().map(|d| d.id.clone()).collect();
        for d in ds {
            let notch = d.notch.map(|n| NotchInfo { width: n.width, height: n.height });
            let old = self.display_widths.get(&d.id).copied();
            let is_main = self.main_display_id.as_deref() == Some(d.id.as_str());
            let known = is_main || self.displays.contains_key(&d.id);
            let s = if is_main { &mut self.main } else { self.displays.entry(d.id.clone()).or_insert_with(|| self.main.clone()) };
            if !known || (old.is_none() && !self.dir.join("display_fit_done").exists()) {
                device_fit(s, &ScreenInfo { width_pt: d.width_pt, notch });
            } else {
                adapt_to_screen_change(s, old.unwrap_or(0.0), d.width_pt, notch);
            }
            s.apply_platform_rules(cfg!(windows));
            self.display_widths.insert(d.id.clone(), d.width_pt);
            if let Some(m) = &d.model_key { self.display_models.insert(d.id.clone(), m.clone()); }
        }
        if !ds.is_empty() { let _ = std::fs::write(self.dir.join("display_fit_done"), "1"); }
        self.save();
    }

    /// 이 id로 저장된 화면 설정(주 화면·테두리·끔·폭)이 있는지.
    fn display_known(&self, id: &str) -> bool {
        self.main_display_id.as_deref() == Some(id) || self.displays.contains_key(id)
            || self.disabled_displays.iter().any(|d| d == id) || self.display_widths.contains_key(id)
    }

    /// 처음 보는 id의 화면이 사실은 이미 설정한 모니터면 그 설정을 새 id로 옮긴다. 모니터를 뺐다 꽂거나
    /// 단자를 바꿔도 테두리 설정·끔이 그대로 유지되고, 저장된 화면 목록이 늘어나지 않는다.
    /// 찾는 순서: 이전 버전 id(Windows GDI 이름 `DISPLAY1`), 그다음 지금 연결되지 않은 같은 모델 키의 화면.
    ///
    /// `ds` = 연결된 화면의 (id, 이전 id, 모델 키).
    fn adopt_known_displays(&mut self, ds: &[(&str, Option<&str>, Option<&str>)]) {
        let connected: Vec<&str> = ds.iter().map(|d| d.0).collect();
        for &(id, legacy, model) in ds {
            if self.display_known(id) { continue; }
            let free = |x: &str| !connected.contains(&x);
            let legacy = legacy.filter(|l| free(l) && self.display_known(l)).map(String::from);
            let by_model = || model.and_then(|m| {
                self.display_models.iter().find(|(k, mk)| mk.as_str() == m && free(k) && self.display_known(k)).map(|(k, _)| k.clone())
            });
            if let Some(old) = legacy.or_else(by_model) {
                tracing::info!("화면 설정 이어받기: {old} → {id}");
                self.rename_display(&old, id);
            }
        }
    }

    fn rename_display(&mut self, old: &str, new: &str) {
        if self.main_display_id.as_deref() == Some(old) { self.main_display_id = Some(new.to_string()); }
        if let Some(s) = self.displays.remove(old) {
            self.displays.insert(new.to_string(), s);
            let _ = std::fs::remove_file(self.dir.join("displays").join(format!("{}.json", um_platform::display::file_id(old))));
        }
        for d in &mut self.disabled_displays { if d == old { *d = new.to_string(); } }
        self.slime.rename_screen(old, new);
        if let Some(w) = self.display_widths.remove(old) { self.display_widths.insert(new.to_string(), w); }
        if let Some(m) = self.display_models.remove(old) { self.display_models.insert(new.to_string(), m); }
    }

    /// 메뉴와 설정에 보일 AI. `agy`가 없거나 연결을 끊었으면 Antigravity는 계정 화면에만 나온다(설정과 이력은 남는다).
    pub fn shown_ids(&self) -> impl Iterator<Item = &String> {
        self.main.provider_order.iter().filter(|id| !matches!(self.agy, AgyState::Missing | AgyState::Off) || !um_core::accounts::is_local(id))
    }

    /// Antigravity 연결을 끊거나 다시 잇는다. 순서·색·이력은 남겨 다시 이으면 그대로 돌아온다.
    pub fn connect_agy(&mut self, on: bool) -> std::io::Result<()> {
        let mark = self.dir.join(AGY_OFF);
        if on {
            if mark.exists() { std::fs::remove_file(mark)?; }
            if self.agy == AgyState::Off { self.agy = AgyState::Unknown; }
        } else {
            std::fs::write(mark, "1")?;
            self.agy = AgyState::Off;
        }
        self.rebuild_snapshots();
        Ok(())
    }

    /// 조회 결과를 적는다. 조회하는 사이에 연결을 끊었으면 끊은 채로 둔다. 바뀌었으면 true.
    pub fn set_agy(&mut self, now: AgyState) -> bool {
        if self.agy == AgyState::Off || self.agy == now { return false; }
        self.agy = now;
        self.rebuild_snapshots();
        true
    }

    pub fn apply_snapshot(&mut self, id: &str, mut snap: UsageSnapshot) {
        self.seeds.remove(id);
        if snap.status == um_core::model::UsageStatus::Ok {
            let first = self.providers.get(id).is_none_or(|p| p.known_items.is_empty());
            let had = self.names.clone();
            self.names.adopt(id, &mut snap);
            // 새 모델을 저절로 보이지 않게 했으면 처음 나온 것을 꺼 둔다. 처음 연결한 AI의 항목은 새 모델이 아니다.
            if !self.main.sub_item_auto_show && !first {
                for i in snap.sub_items().iter().filter(|i| i.model_label.is_some() && !had.known(id, &i.id)) {
                    let key = um_core::model::UsageSubItem::settings_key(id, &i.id);
                    self.slime.detail_view.limits_off.push(key.clone());
                    self.main.sub_item_menu_hidden.insert(key.clone());
                    for s in self.displays.values_mut().chain([&mut self.main]) { s.sub_item_bar_hidden.insert(key.clone()); }
                }
            }
            if self.main.adopt_local(id) { for s in self.displays.values_mut() { s.adopt_local(id); } }
        }
        self.providers.entry(id.to_string()).or_default().apply(snap);
        self.rebuild_snapshots();
    }

    /// 디스플레이별 테두리에서도 계정 목록과 순서는 주 설정을 따른다.
    pub fn sync_accounts(&mut self) {
        for settings in self.displays.values_mut() {
            settings.extra_accounts.clone_from(&self.main.extra_accounts);
            settings.account_labels.clone_from(&self.main.account_labels);
            settings.account_tags.clone_from(&self.main.account_tags);
            settings.provider_order.clone_from(&self.main.provider_order);
        }
    }

    /// 그릴 스냅샷 = 로그인돼 정상 조회된 AI + 아직 실시간 결과가 없는 AI의 이력 값.
    pub fn rebuild_snapshots(&mut self) {
        self.sync_accounts();
        let mut out = BTreeMap::new();
        for id in self.shown_ids() {
            if let Some(s) = self.providers.get(id).and_then(|p| p.active_snapshot()) {
                out.insert(id.clone(), s.clone());
            } else if let Some(s) = self.seeds.get(id) {
                out.insert(id.clone(), s.clone());
            }
        }
        self.snapshots = out;
    }

    /// 설정·분석에 보일 세부 항목(지금 값이면 true). 기억해 둔 항목에는 마지막 이름을 붙인다.
    pub fn sub_items(&self, id: &str) -> (Vec<um_core::model::UsageSubItem>, bool) {
        let (items, live) = self.providers.get(id).map(|p| p.sub_items()).unwrap_or_default();
        if live { return (items, true); }
        (items.into_iter().map(|i| self.names.item(id, &i.id, i.remaining_ratio, i.reset_at).unwrap_or(i)).collect(), false)
    }

    pub fn is_logged_in(&self, id: &str) -> bool {
        self.providers.get(id).is_some_and(|p| p.logged_in)
    }

    /// 이 화면에 쓸 설정: 주 설정(전역 값) + 그 화면의 테두리 값. 주 화면이면 주 설정 그대로.
    pub fn settings_for_display(&self, id: &str) -> Settings {
        let mut s = self.main.clone();
        if self.main_display_id.as_deref() != Some(id)
            && let Some(d) = self.displays.get(id)
        {
            s.copy_border_from(d);
        }
        s
    }
}

fn read_json(p: &Path) -> Option<Settings> {
    Settings::from_json(&std::fs::read_to_string(p).ok()?).ok()
}

impl AppState {
    /// 테두리 선이 숨겨져 있는가(상자만 쓰는 것도 숨긴 것이다).
    pub fn lines_hidden(&self) -> bool { self.hide_overlay || !self.slime.line_on() }

    /// 선 숨기기. 상자가 있으면 상자만 남기고, 선만 쓰는 중이면 다음에 켤 때도 숨긴 채로 둔다.
    pub fn hide_lines(&mut self, on: bool) {
        use um_core::slime::config::Mode;
        match self.slime.mode {
            Mode::Line => { self.hide_overlay = on; self.main.hide_overlay_on_launch = on; }
            _ => { self.hide_overlay = false; self.slime.mode = if on { Mode::Box } else { Mode::Both }; }
        }
    }
}

/// 상자 설정을 읽는다. 읽을 수 없는 파일은 지우지 않고 옆으로 옮겨 둔다.
fn read_slime(dir: &Path, known_user: bool) -> um_core::slime::config::SlimeConfig {
    use um_core::slime::config::{DockWay, Material, Mode, SlimeConfig};
    let path = dir.join("slime.json");
    let mut c = match std::fs::read_to_string(&path).map(|t| serde_json::from_str::<SlimeConfig>(&t)) {
        Ok(Ok(c)) => c,
        Ok(Err(e)) => {
            tracing::warn!("slime.json을 읽지 못해 기본값을 씁니다: {e}");
            let _ = std::fs::rename(&path, dir.join("slime.json.bad"));
            SlimeConfig::default()
        }
        Err(_) => SlimeConfig { mode: if known_user { Mode::Both } else { Mode::Box }, ..Default::default() },
    };
    // 유리는 맥에만 있다.
    if cfg!(windows) && c.mat == Material::Glass { c.mat = Material::Solid; }
    // Windows 작업 표시줄은 변 전체를 차지해 옆으로 비킬 곳이 없다.
    if cfg!(windows) && c.dock_way == DockWay::Side { c.dock_way = DockWay::Behind; }
    c.normalize();
    c
}

pub fn data_dir() -> PathBuf {
    // 개발용: UM_DATA_DIR로 쓰던 자료와 떨어진 폴더에서 띄운다.
    #[cfg(debug_assertions)]
    if let Some(p) = std::env::var_os("UM_DATA_DIR") { return PathBuf::from(p); }
    directories::BaseDirs::new()
        .map(|b| b.data_dir().join(DATA_DIR_NAME))
        .unwrap_or_else(|| PathBuf::from(DATA_DIR_NAME))
}

#[cfg(test)]
mod tests {
    use super::*;
    use um_core::model::UsageStatus;
    use um_providers::state::KnownItem;

    #[test]
    fn 선_숨기기는_상자와_선만_쓸_때_모두_통한다() {
        use um_core::slime::config::Mode;
        let mut st = AppState::new(PathBuf::new());
        st.slime.mode = Mode::Both;
        st.hide_lines(true);
        assert_eq!((st.slime.mode, st.lines_hidden()), (Mode::Box, true));
        st.hide_lines(false);
        assert_eq!((st.slime.mode, st.lines_hidden()), (Mode::Both, false));
        st.slime.mode = Mode::Line;
        st.hide_lines(true);
        assert_eq!((st.slime.mode, st.lines_hidden(), st.main.hide_overlay_on_launch), (Mode::Line, true, true));
        st.hide_lines(false);
        assert!(!st.lines_hidden() && !st.main.hide_overlay_on_launch);
    }

    #[test]
    fn 계정_목록과_표시_순서는_모든_화면에서_같다() {
        let mut st = AppState::new(PathBuf::new());
        st.displays.insert("화면".into(), Settings::default());
        let id = st.main.add_account("grok").unwrap();
        st.main.rename_account(&id, "업무");
        st.main.provider_order.rotate_right(1);
        st.rebuild_snapshots();
        assert_eq!(st.displays["화면"].provider_order, st.main.provider_order);
        assert_eq!(st.displays["화면"].account_name(&id), "업무");
        assert_eq!(st.settings_for_display("화면").extra_accounts, [id]);
    }

    #[test]
    #[cfg(not(windows))]
    fn 상자_설정은_쓰던_사람과_새_사람의_시작이_다르고_깨진_파일은_남긴다() {
        use um_core::slime::config::Mode;
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("target").join("parity-tests").join(crate::menu::new_id());
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(read_slime(&dir, true).mode, Mode::Both);
        assert_eq!(read_slime(&dir, false).mode, Mode::Box);
        std::fs::write(dir.join("slime.json"), r#"{"mode":"line","clear":900}"#).unwrap();
        let c = read_slime(&dir, false);
        assert_eq!((c.mode, c.clear), (Mode::Line, 60.0));
        std::fs::write(dir.join("slime.json"), "{").unwrap();
        read_slime(&dir, false);
        assert_eq!(std::fs::read_to_string(dir.join("slime.json.bad")).unwrap(), "{");
    }

    #[test]
    #[cfg(not(windows))]
    fn 선_옆_카드는_함께_쓰던_값에서_시작해_따로_저장된다() {
        use um_core::slime::config::CardView;
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("target").join("parity-tests").join(crate::menu::new_id());
        std::fs::create_dir_all(dir.join("displays")).unwrap();
        let read = || {
            let mut st = AppState::new(dir.clone());
            st.slime = read_slime(&dir, true);
            st.read_files();
            st.split_line_card();
            st
        };
        let mut st = AppState::new(dir.clone());
        st.main.menu_show_reset = false;
        st.main.menu_show_pace = true;
        st.save();
        // 3.5.0이 남긴 파일에는 lineView가 없다.
        std::fs::write(dir.join("slime.json"), r#"{"mode":"line","cardView":"text"}"#).unwrap();
        let mut st = read();
        assert_eq!(st.slime.line_view, CardView::Text);
        assert_eq!(st.slime.line_info, ["fiveHour", "weekly", "models", "countdown", "pace"]);
        st.slime.card_view = CardView::Detail;
        st.main.menu_show_pace = false;
        st.save();
        let st = read();
        assert_eq!((st.slime.card_view, st.slime.line_view), (CardView::Detail, CardView::Text));
        assert!(st.slime.line_info.iter().any(|x| x == "pace"));
    }

    #[test]
    fn 프리셋과_기억_항목과_알림키_재시작_복원() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("target").join("parity-tests").join(crate::menu::new_id());
        std::fs::create_dir_all(dir.join("displays")).unwrap();
        let mut st = AppState::new(dir.clone());
        st.presets.push(SavedPreset { id: "preset-1".into(), name: "테스트".into(), snapshot: st.main.to_snapshot() });
        st.default_snapshot = Some(st.main.to_snapshot());
        st.providers.entry("claude".into()).or_default().known_items = vec![KnownItem { id: "5h".into(), ratio: 0.4 }];
        st.sent_notifications.insert("claude|75|na".into());
        st.save();
        let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join("known_items.json")).unwrap()).unwrap();
        assert_eq!(json["claude"][0]["id"], "5h");
        let mut loaded = AppState::new(dir.clone());
        loaded.read_files();
        assert_eq!(loaded.presets, st.presets);
        assert_eq!(loaded.default_snapshot, st.default_snapshot);
        assert_eq!(loaded.providers["claude"].known_items, st.providers["claude"].known_items);
        assert_eq!(loaded.sent_notifications, st.sent_notifications);
        // 이전 Rust 튜플 형식도 계속 읽는다.
        std::fs::write(dir.join("known_items.json"), r#"{"claude":[["weekly",0.2]]}"#).unwrap();
        loaded.read_files();
        assert_eq!(loaded.providers["claude"].known_items[0].id, "weekly");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn 다시_연결한_모니터는_기존_설정을_이어받는다() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("target").join("parity-tests").join(crate::menu::new_id());
        std::fs::create_dir_all(dir.join("displays")).unwrap();
        let mut st = AppState::new(dir.clone());
        st.main_display_id = Some("DISPLAY1".into());
        let side = Settings { thickness: 9.0, ..Settings::default() };
        st.displays.insert("DISPLAY2".into(), side.clone());
        st.disabled_displays.push("DISPLAY2".into());
        st.slime.screen_ids.push("DISPLAY2".into());
        // 이전 버전 id(GDI 이름)에서 새 장치 경로 id로.
        st.adopt_known_displays(&[("A#1", Some("DISPLAY1"), Some("DEL-0001")), ("B#2", Some("DISPLAY2"), Some("DEL-0002"))]);
        assert_eq!(st.main_display_id.as_deref(), Some("A#1"));
        assert_eq!(st.displays.get("B#2").map(|s| s.thickness), Some(9.0));
        assert!(!st.displays.contains_key("DISPLAY2"));
        assert_eq!(st.disabled_displays, vec!["B#2".to_string()]);
        assert_eq!(st.slime.screen_ids, st.disabled_displays);
        st.display_models.insert("B#2".into(), "DEL-0002".into());
        // 같은 모니터를 다른 단자에 꽂아 id가 바뀌어도 모델 키로 이어받는다.
        st.adopt_known_displays(&[("A#1", None, Some("DEL-0001")), ("B#9", Some("DISPLAY7"), Some("DEL-0002"))]);
        assert!(st.displays.contains_key("B#9") && !st.displays.contains_key("B#2"));
        assert_eq!(st.disabled_displays, vec!["B#9".to_string()]);
        // 처음 보는 모니터는 아무것도 이어받지 않는다.
        st.adopt_known_displays(&[("A#1", None, Some("DEL-0001")), ("B#9", None, Some("DEL-0002")), ("C#3", Some("DISPLAY3"), Some("SAM-0003"))]);
        assert!(!st.display_known("C#3"));
        std::fs::remove_dir_all(dir).unwrap();
    }

    fn agy_snap(label: &str) -> UsageSnapshot {
        let mut s = UsageSnapshot::failed("antigravity", UsageStatus::Ok, chrono::Utc::now());
        (s.remaining_ratio, s.five_hour_ratio, s.secondary_ratio, s.main_label) = (0.5, Some(0.9), Some(0.5), Some("Gemini".into()));
        s.model_buckets = Some(vec![um_core::model::UsageModelBucket { key: Some("3p".into()), label: label.into(), remaining_ratio: 0.7, reset_at: None, is_five_hour: false, window_secs: None }]);
        s
    }

    #[test]
    fn 안티그래비티는_처음_읽혔을_때_들어오고_실패는_마지막_값을_둔다() {
        let mut st = AppState::new(PathBuf::new());
        st.displays.insert("화면".into(), Settings::default());
        let before = st.main.provider_order.clone();
        st.apply_snapshot("antigravity", UsageSnapshot::failed("antigravity", UsageStatus::Unavailable("no_agy".into()), chrono::Utc::now()));
        assert_eq!(st.main.provider_order, before);
        st.apply_snapshot("antigravity", agy_snap("Claude and GPT"));
        assert_eq!(st.main.provider_order.last().map(String::as_str), Some("antigravity"));
        assert_eq!(st.displays["화면"].provider_order, st.main.provider_order);
        assert!(st.displays["화면"].provider_layouts.contains_key("antigravity"));
        assert!(!st.snapshots.contains_key("gemini"));
        st.apply_snapshot("antigravity", UsageSnapshot::failed("antigravity", UsageStatus::Unavailable("x".into()), chrono::Utc::now()));
        assert_eq!(st.snapshots["antigravity"].remaining_ratio, 0.5);
        // 저장한 순서와 프리셋을 거쳐도 남는다.
        let again = Settings::from_json(&st.main.to_json().unwrap()).unwrap();
        assert_eq!(again.provider_order, st.main.provider_order);
        let place = st.main.provider_layouts["antigravity"].clone();
        st.main.apply_preset(&Settings::default().to_snapshot());
        assert_eq!(st.main.provider_layouts.get("antigravity"), Some(&place));
        assert!(st.main.provider_order.iter().any(|p| p == "antigravity"));
    }

    #[test]
    fn 읽지_못할_때도_항목은_마지막_이름으로_보인다() {
        let mut st = AppState::new(PathBuf::new());
        st.apply_snapshot("antigravity", agy_snap("Claude and GPT"));
        st.apply_snapshot("antigravity", agy_snap("Partner"));
        st.providers.get_mut("antigravity").unwrap().snapshot = None;
        let (items, live) = st.sub_items("antigravity");
        assert!(!live);
        assert_eq!(items.iter().map(|i| i.name("남음".into())).collect::<Vec<_>>(), ["Gemini 남음", "Gemini 남음", "Partner 남음"]);
        assert_eq!(items[2].id, "model:3p:weekly");
    }

    #[test]
    fn 쓰던_자료를_나누기_전에_사본을_남기고_한_번만_한다() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("target").join("parity-tests").join(crate::menu::new_id());
        std::fs::create_dir_all(dir.join("displays")).unwrap();
        let mut old = Settings::default();
        old.sub_item_colors.insert("gemini/model:Claude and GPT:weekly".into(), [1.0, 0.0, 0.0, 1.0]);
        for f in ["settings.json", "displays/A.json"] { std::fs::write(dir.join(f), old.to_json().unwrap()).unwrap(); }
        let known = r#"{"gemini":[{"id":"5h","ratio":1.0},{"id":"model:Claude and GPT:weekly","ratio":0.7}]}"#;
        std::fs::write(dir.join("known_items.json"), known).unwrap();
        split_antigravity(&dir).unwrap();
        let mut st = AppState::new(dir.clone());
        st.read_files();
        for s in [&st.main, &st.displays["A"]] {
            assert_eq!(s.provider_order, ["claude", "antigravity", "gemini", "codex", "grok", "muse", "kimi"]);
            assert!(s.sub_item_colors.contains_key("antigravity/model:3p:weekly"));
        }
        assert_eq!(st.providers["antigravity"].known_items.len(), 2);
        let back = dir.join("backup-before-3.4.0");
        assert_eq!(std::fs::read_to_string(back.join("known_items.json")).unwrap(), known);
        assert_eq!(std::fs::read_to_string(back.join("displays").join("A.json")).unwrap(), old.to_json().unwrap());
        // 표시가 있으면 다시 건드리지 않는다.
        std::fs::write(dir.join("known_items.json"), known).unwrap();
        split_antigravity(&dir).unwrap();
        assert_eq!(std::fs::read_to_string(dir.join("known_items.json")).unwrap(), known);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn 옮기다_실패하면_사본으로_되돌리고_다음에_다시_한다() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("target").join("parity-tests").join(crate::menu::new_id());
        std::fs::create_dir_all(dir.join("displays")).unwrap();
        let set = Settings::default().to_json().unwrap();
        let known = r#"{"gemini":[{"id":"model:Claude and GPT:weekly","ratio":0.7}]}"#;
        std::fs::write(dir.join("settings.json"), &set).unwrap();
        std::fs::write(dir.join("known_items.json"), known).unwrap();
        let item = |x: f64| [("gemini".to_string(), [("gemini-5h".to_string(), x)].into())].into();
        HistoryDb::open(dir.join("history.db")).unwrap().record(1000.0, &[("gemini".to_string(), 0.5)].into(), &item(0.5), &Default::default()).unwrap();
        // 임시 파일 자리를 폴더로 막아 이력과 설정을 옮긴 뒤에 실패하게 한다.
        std::fs::create_dir(dir.join("known_items.json.tmp")).unwrap();
        assert!(split_antigravity(&dir).is_err());
        assert_eq!(std::fs::read_to_string(dir.join("settings.json")).unwrap(), set);
        assert!(HistoryDb::open(dir.join("history.db")).unwrap().has_agy().unwrap());
        assert!(!dir.join("antigravity_split_done").exists());
        std::fs::remove_dir(dir.join("known_items.json.tmp")).unwrap();
        split_antigravity(&dir).unwrap();
        assert!(std::fs::read_to_string(dir.join("known_items.json")).unwrap().contains("model:3p:weekly"));
        assert!(!HistoryDb::open(dir.join("history.db")).unwrap().has_agy().unwrap());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn agy가_없으면_숨기고_못_읽으면_마지막_값을_둔다() {
        let mut st = AppState::new(PathBuf::new());
        st.main.adopt_local("antigravity");
        st.seeds.insert("antigravity".into(), agy_snap("Claude and GPT"));
        st.agy = AgyState::Failed;
        st.rebuild_snapshots();
        assert!(st.snapshots.contains_key("antigravity"));
        st.agy = AgyState::Missing;
        st.rebuild_snapshots();
        assert!(!st.snapshots.contains_key("antigravity") && !st.shown_ids().any(|i| i == "antigravity"));
        assert!(st.main.provider_order.iter().any(|i| i == "antigravity"));
        // 다시 설치하면 그대로 돌아온다.
        st.agy = AgyState::Ok;
        st.rebuild_snapshots();
        assert!(st.snapshots.contains_key("antigravity"));
    }

    #[test]
    fn 연결을_끊으면_숨고_조회가_늦게_끝나도_돌아오지_않는다() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("target").join("parity-tests").join(crate::menu::new_id());
        std::fs::create_dir_all(&dir).unwrap();
        let mut st = AppState::new(dir.clone());
        st.apply_snapshot("antigravity", agy_snap("Claude and GPT"));
        assert!(st.set_agy(AgyState::Ok));
        st.connect_agy(false).unwrap();
        assert!(dir.join(AGY_OFF).exists());
        assert!(!st.snapshots.contains_key("antigravity") && !st.shown_ids().any(|i| i == "antigravity"));
        // 끊기 전에 시작한 조회가 뒤늦게 끝난다.
        assert!(!st.set_agy(AgyState::Ok));
        st.apply_snapshot("antigravity", agy_snap("Claude and GPT"));
        assert!(!st.snapshots.contains_key("antigravity"));
        assert!(st.main.provider_order.iter().any(|i| i == "antigravity"));
        st.connect_agy(true).unwrap();
        assert!(!dir.join(AGY_OFF).exists() && st.agy == AgyState::Unknown);
        assert!(st.snapshots.contains_key("antigravity"));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn 안티그래비티를_안_쓰던_사람의_자료는_그대로다() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("target").join("parity-tests").join(crate::menu::new_id());
        std::fs::create_dir_all(&dir).unwrap();
        let (set, known) = (Settings::default().to_json().unwrap(), r#"{"gemini":[{"id":"5h","ratio":1.0}]}"#);
        std::fs::write(dir.join("settings.json"), &set).unwrap();
        std::fs::write(dir.join("known_items.json"), known).unwrap();
        split_antigravity(&dir).unwrap();
        assert_eq!(std::fs::read_to_string(dir.join("settings.json")).unwrap(), set);
        assert_eq!(std::fs::read_to_string(dir.join("known_items.json")).unwrap(), known);
        assert!(!dir.join("backup-before-3.4.0").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn 쓰던_자료의_사본을_한_번_남기고_그록의_옛_이름을_바꾼다() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("target").join("parity-tests").join(crate::menu::new_id());
        std::fs::create_dir_all(dir.join("displays")).unwrap();
        let old = Settings { sub_item_menu_hidden: ["grok/5h", "claude/5h"].map(String::from).into(), ..Default::default() };
        // 새 설정이 없던 때의 파일.
        let mut set: serde_json::Value = serde_json::from_str(&old.to_json().unwrap()).unwrap();
        for k in ["subItemTightModels", "subItemAutoShow"] { set.as_object_mut().unwrap().remove(k); }
        let set = &set.to_string();
        std::fs::write(dir.join("settings.json"), set).unwrap();
        std::fs::write(dir.join("known_items.json"), r#"{"grok":[{"id":"5h","ratio":1.0},{"id":"model:grok-3:weekly","ratio":0.5}]}"#).unwrap();
        let mut db = HistoryDb::open(dir.join("history.db")).unwrap();
        let item = |v: f64| [("grok".to_string(), [("5h".to_string(), v), ("model:grok-3:weekly".to_string(), v)].into())].into();
        let now = chrono::Utc::now().timestamp() as f64;
        for t in [now - 2000.0, now - 1000.0] { db.record(t, &[("grok".to_string(), 0.5)].into(), &Default::default(), &item(0.5)).unwrap(); }
        drop(db);
        backup_37(&dir).unwrap();
        // 되돌릴 사본은 처음 것이 남는다.
        std::fs::write(dir.join("settings.json"), "{}").unwrap();
        backup_37(&dir).unwrap();
        let back = dir.join("backup-before-3.7.0");
        assert_eq!(&std::fs::read_to_string(back.join("settings.json")).unwrap(), set);
        std::fs::write(dir.join("settings.json"), set).unwrap();
        let mut st = AppState::new(dir.clone());
        st.read_files();
        st.history = HistoryDb::open(dir.join("history.db")).ok();
        for _ in 0..2 {
            st.rename_items();
            let db = st.history.as_ref().unwrap();
            assert_eq!(db.item_ids("grok", 0.0).unwrap(), ["model:expert:weekly", "model:fast:weekly"]);
            assert_eq!(db.item_series("grok", "model:fast:weekly", 0.0).unwrap().len(), HistoryDb::open(back.join("history.db")).unwrap().item_series("grok", "model:grok-3:weekly", 0.0).unwrap().len());
            assert_eq!(st.providers["grok"].known_items.iter().map(|k| k.id.as_str()).collect::<Vec<_>>(), ["model:expert:weekly", "model:fast:weekly"]);
        }
        assert!(st.main.sub_item_menu_hidden.contains("grok/model:expert:weekly") && st.main.sub_item_menu_hidden.contains("claude/5h"));
        assert!(!st.main.sub_item_tight_models && st.main.sub_item_auto_show);
        drop(st);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn 새_모델을_저절로_보이지_않게_하면_처음_나온_것만_꺼_둔다() {
        let mut st = AppState::new(PathBuf::new());
        st.main.sub_item_auto_show = false;
        let claude = |models: &[&str]| {
            let mut s = UsageSnapshot::failed("claude", UsageStatus::Ok, chrono::Utc::now());
            (s.five_hour_ratio, s.secondary_ratio) = (Some(0.5), Some(0.5));
            s.model_buckets = Some(models.iter().map(|m| um_core::model::UsageModelBucket { key: None, label: m.to_string(), remaining_ratio: 0.5, reset_at: None, is_five_hour: false, window_secs: None }).collect());
            s
        };
        st.apply_snapshot("claude", claude(&["Fable"]));
        assert!(st.main.sub_item_menu_hidden.is_empty(), "처음 연결한 AI의 항목은 새 모델이 아니다");
        st.apply_snapshot("claude", claude(&["Fable", "Saga"]));
        let key = "claude/model:Saga:weekly".to_string();
        assert!(st.main.sub_item_menu_hidden.contains(&key) && st.main.sub_item_bar_hidden.contains(&key) && st.slime.detail_view.limits_off.contains(&key));
        assert!(!st.main.sub_item_analytics_hidden.contains(&key));
        // 사람이 켠 것을 다시 끄지 않는다.
        st.main.sub_item_menu_hidden.clear();
        st.apply_snapshot("claude", claude(&["Fable", "Saga"]));
        assert!(st.main.sub_item_menu_hidden.is_empty());
    }

    #[test]
    fn 첫_조회_실패면_이력_시드를_버린다() {
        for status in [UsageStatus::AuthExpired, UsageStatus::Unavailable("timeout".into()), UsageStatus::Stale] {
            let mut st = AppState::new(PathBuf::new());
            st.seeds.insert("claude".into(), UsageSnapshot::failed("claude", UsageStatus::Ok, chrono::Utc::now()));
            st.rebuild_snapshots();
            assert!(st.snapshots.contains_key("claude"));
            st.apply_snapshot("claude", UsageSnapshot::failed("claude", status, chrono::Utc::now()));
            assert!(!st.seeds.contains_key("claude"));
            assert!(!st.snapshots.contains_key("claude"));
        }
    }
}
