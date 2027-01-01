//! 트레이 전체 메뉴(Swift StatusBarController.swift:87-207 `populateMenu`, 계획서 부록 A-3).
//! 상태(언어·로그인·프리셋·업데이트)가 바뀌면 메뉴를 통째로 다시 만든다(`rebuild`).
//! 클릭 설정에 따라 열며, 함께 표시하면 카드·차트를 macOS는 메뉴 위에, Windows는 메뉴 옆에 놓는다.

use tauri::menu::{CheckMenuItem, IsMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Wry};
use um_core::i18n::{tf, tn, tr};
use um_core::settings::{MAX_PRESETS, REFRESH_PRESETS, ScreenInfo, Settings, device_fit};
use um_core::types::AppLanguage;
use um_providers::spec;

use crate::ipc::os_key;
use crate::state::AppState;
use crate::update::{DownloadState, UpdateState};

/// 개발자 메일(Swift SupportView.swift).
pub const REPORT_EMAIL: &str = "feedback.wwhale@gmail.com";

/// 표시 정보 체크 8개: (메뉴 id, 문자열 키). 순서는 Swift와 같다.
const INFO_ITEMS: [(&str, &str); 7] = [
    ("info:5h", "slime.fiveHour"),
    ("info:weekly", "slime.weekly"),
    ("info:opus", "info.opus"),
    ("info:countdown", "info.countdown"),
    ("info:reset", "info.reset"),
    ("info:pace", "info.pace"),
    ("info:updated", "info.updated"),
];

fn info_flag<'a>(s: &'a mut Settings, id: &str) -> Option<&'a mut bool> {
    Some(match id {
        "info:5h" => &mut s.menu_show_5h,
        "info:weekly" => &mut s.menu_show_weekly,
        "info:opus" => &mut s.menu_show_opus,
        "info:reset" => &mut s.menu_show_reset,
        "info:countdown" => &mut s.menu_show_countdown,
        "info:pace" => &mut s.menu_show_pace,
        "info:updated" => &mut s.menu_show_updated,
        _ => return None,
    })
}

type R<T> = tauri::Result<T>;

fn item(app: &AppHandle, id: &str, text: impl AsRef<str>, enabled: bool, accel: Option<&str>) -> R<MenuItem<Wry>> {
    MenuItem::with_id(app, id, text, enabled, accel)
}

fn check(app: &AppHandle, id: &str, text: impl AsRef<str>, on: bool) -> R<CheckMenuItem<Wry>> {
    CheckMenuItem::with_id(app, id, text, true, on, None::<&str>)
}

fn sep(app: &AppHandle) -> R<PredefinedMenuItem<Wry>> {
    PredefinedMenuItem::separator(app)
}

/// 표시 정보(체크해도 메뉴가 닫히는 것은 네이티브 메뉴의 한계, Swift는 열린 채 유지).
fn info_menu(app: &AppHandle, s: &Settings) -> R<Submenu<Wry>> {
    let info = Submenu::with_id(app, "info", tr("menu.infoItems", s.language), true)?;
    for (id, key) in INFO_ITEMS {
        let mut tmp = s.clone();
        let on = info_flag(&mut tmp, id).map(|b| *b).unwrap_or(false);
        info.append(&check(app, id, tr(key, s.language), on)?)?;
    }
    Ok(info)
}

/// 자동 갱신 주기: 프리셋(사용자 설정이 꺼져 있을 때 체크) + 사용자 설정.
fn interval_menu(app: &AppHandle, s: &Settings) -> R<Submenu<Wry>> {
    let interval = Submenu::with_id(app, "interval", tr("menu.interval", s.language), true)?;
    for m in REFRESH_PRESETS {
        let on = !s.refresh_use_custom && s.refresh_preset_minutes == m;
        interval.append(&check(app, &format!("interval:{m}"), tn("interval.minutesFmt", s.language, m as i64), on)?)?;
    }
    interval.append(&sep(app)?)?;
    interval.append(&check(app, "interval:custom", tr("menu.intervalCustom", s.language), s.refresh_use_custom)?)?;
    Ok(interval)
}

fn lang_menu(app: &AppHandle, lang: AppLanguage) -> R<Submenu<Wry>> {
    let langs = Submenu::with_id(app, "lang", tr("lang.title", lang), true)?;
    for l in [AppLanguage::Korean, AppLanguage::English, AppLanguage::Japanese] {
        langs.append(&check(app, &format!("lang:{}", l.code()), l.display_name(), l == lang)?)?;
    }
    Ok(langs)
}

/// 계정마다 한 줄: "이름: 로그아웃" 또는 "이름: 로그인…".
fn account_menu(app: &AppHandle, st: &AppState) -> R<Submenu<Wry>> {
    let (s, lang) = (&st.main, st.main.language);
    let acct = Submenu::with_id(app, "acct", tr("set.page.accounts", lang), true)?;
    for id in s.provider_order.iter().filter(|id| !um_core::accounts::is_local(id)) {
        let act = tr(if st.is_logged_in(id) { "menu.logout" } else { "menu.login" }, lang);
        acct.append(&item(app, &format!("acct:{id}"), format!("{}: {}", s.account_name(id), act.trim()), true, None)?)?;
    }
    acct.append(&sep(app)?)?;
    acct.append(&item(app, "open:accounts", tr("menu.accountSet", lang), true, None)?)?;
    Ok(acct)
}

/// 프리셋: 불러오기·삭제·현재 저장. (Swift :753-808)
fn preset_menu(app: &AppHandle, st: &AppState) -> R<Submenu<Wry>> {
    let lang = st.main.language;
    let presets = Submenu::with_id(app, "presets", tr("menu.presets", lang), true)?;
    if st.presets.is_empty() {
        presets.append(&item(app, "preset-none", tr("menu.noPreset", lang), false, None)?)?;
    } else {
        for p in &st.presets {
            presets.append(&item(app, &format!("preset:load:{}", p.id), &p.name, true, None)?)?;
        }
        let del = Submenu::with_id(app, "preset-del", tr("menu.presetDelete", lang), true)?;
        for p in &st.presets { del.append(&item(app, &format!("preset:del:{}", p.id), &p.name, true, None)?)?; }
        presets.append(&sep(app)?)?;
        presets.append(&del)?;
    }
    presets.append(&sep(app)?)?;
    presets.append(&item(app, "preset:save", tr("menu.saveCurrent", lang), st.presets.len() < MAX_PRESETS, None)?)?;
    Ok(presets)
}

/// 테두리 선에만 쓰는 것: 보일 AI, 잠시 숨기기, 화면에 맞추기, 프리셋.
fn border_menu(app: &AppHandle, st: &AppState) -> R<Submenu<Wry>> {
    let (s, lang) = (&st.main, st.main.language);
    let borders = Submenu::with_id(app, "borders", tr("menu.borderLines", lang), true)?;
    for id in st.shown_ids() {
        if spec::for_account(id).is_some() {
            borders.append(&check(app, &format!("border:{id}"), s.account_name(id), !s.border_hidden_ids.contains(id))?)?;
        }
    }
    borders.append(&sep(app)?)?;
    borders.append(&check(app, "hide", tr("line.hide", lang), st.lines_hidden())?)?;
    borders.append(&item(app, "fit", tr("menu.deviceFit", lang), true, None)?)?;
    borders.append(&preset_menu(app, st)?)?;
    Ok(borders)
}

fn report_menu(app: &AppHandle, lang: AppLanguage) -> R<Submenu<Wry>> {
    let report = Submenu::with_id(app, "report", tr("menu.reportSubmenu", lang), true)?;
    report.append(&item(app, "report-h", format!("{}  {REPORT_EMAIL}", tr("menu.reportTitle", lang)), false, None)?)?;
    report.append(&sep(app)?)?;
    report.append(&item(app, "report:mail", tr("menu.reportMail", lang), true, None)?)?;
    report.append(&item(app, "report:copy", tr("menu.reportCopy", lang), true, None)?)?;
    Ok(report)
}

fn version_item(app: &AppHandle, lang: AppLanguage) -> R<MenuItem<Wry>> {
    item(app, "version", format!("UsageMeter {}", tf("update.version", lang, crate::update::current_version())), false, None)
}

/// 메뉴 전체를 만든다. 자주 하는 일, 바로 바꾸는 설정, 계정과 앱 순서다. 이모지는 쓰지 않는다.
pub fn build(app: &AppHandle, st: &AppState) -> R<Menu<Wry>> {
    let s = &st.main;
    let lang = s.language;
    let menu = Menu::new(app)?;
    #[cfg(target_os = "macos")]
    if crate::panels::menu_with_card(st) {
        menu.append(&item(app, "card", crate::panels::MENU_CARD_TITLE, false, None)?)?;
        menu.append(&sep(app)?)?;
    }
    if st.slime.box_on() { menu.append(&item(app, "slime:toggle", tr("slime.toggle", lang), true, None)?)?; }
    menu.append(&item(app, "analytics", tr("menu.analytics", lang), true, None)?)?;
    menu.append(&item(app, "refresh", tr("menu.refresh", lang), true, Some("CmdOrCtrl+R"))?)?;
    menu.append(&sep(app)?)?;

    for sub in quick_menus(app, st)? { menu.append(&sub)?; }
    menu.append(&border_menu(app, st)?)?;
    menu.append(&check(app, "notify", tr("menu.notify", lang), s.notify_enabled)?)?;
    menu.append(&sep(app)?)?;

    menu.append(&account_menu(app, st)?)?;
    let more = Submenu::with_id(app, "more", tr("menu.more", lang), true)?;
    more.append(&interval_menu(app, s)?)?;
    more.append(&lang_menu(app, lang)?)?;
    more.append(&sep(app)?)?;
    if !cfg!(feature = "store") {
        more.append(&report_menu(app, lang)?)?;
        more.append(&item(app, "support", tr("menu.support", lang), true, None)?)?;
        more.append(&sep(app)?)?;
    }
    more.append(&version_item(app, lang)?)?;
    // 새 버전이 있으면 바로 보이는 곳에 둔다.
    let new = matches!(st.update, UpdateState::Available { .. });
    if !cfg!(feature = "store") && !new {
        for it in update_items(app, st, lang)? { more.append(it.as_ref())?; }
    }
    menu.append(&more)?;
    menu.append(&item(app, "settings", tr("menu.settings", lang), true, Some("CmdOrCtrl+,"))?)?;
    if !cfg!(feature = "store") && new {
        menu.append(&sep(app)?)?;
        for it in update_items(app, st, lang)? { menu.append(it.as_ref())?; }
    }
    menu.append(&sep(app)?)?;
    menu.append(&item(app, "quit", tr("menu.quit", lang), true, Some("CmdOrCtrl+Q"))?)?;
    Ok(menu)
}

/// 바로 바꾸는 설정 묶음. 한 번만 펼치면 되도록 묶음 안은 제목으로 나눈다. 상자를 끈 동안에는 상자에만 쓰는 것을 뺀다.
fn quick_menus(app: &AppHandle, st: &AppState) -> R<Vec<Submenu<Wry>>> {
    use um_core::settings::BarFillMode;
    use um_core::slime::config::*;
    let (c, lang) = (&st.slime, st.main.language);
    let (on, line) = (c.box_on(), !c.box_on());
    type Choice<'a> = (&'a str, &'a str, bool);
    type Group<'a> = (&'a str, &'a str, bool, Vec<Choice<'a>>);
    let menus: Vec<(&str, &str, Vec<Group>)> = vec![
        ("box", "sl.317", vec![
            ("open", "slime.open", true, vec![
                ("hover", "slime.openHover", on && c.open == Open::Hover), ("click", "slime.openClick", on && c.open == Open::Click),
                ("mod", "slime.openMod", on && c.open == Open::Mod),
                ("card", "hover.way.card", line && st.main.hover_info_enabled), ("off", "slime.openOff", on && c.open == Open::Off)]),
            ("view", "sl.openView", on, vec![
                ("glance", "slime.glance", c.open_view == CardView::Glance), ("simple", "slime.simple", c.open_view == CardView::Simple), ("detail", "slime.detail", c.open_view == CardView::Detail)]),
            ("close", "set.page.close", on, vec![
                ("1000", "menu.close1", c.close_delay == 1000), ("2000", "menu.close2", c.close_delay == 2000), ("5000", "menu.close5", c.close_delay == 5000)]),
        ]),
        ("look", "menu.look", vec![
            ("form", "sl.shapePage", on, vec![("slime", "sl.formSlime", !c.floats()), ("float", "sl.formFloat", c.floats())]),
            ("mat", "slime.mat", true, vec![
                ("solid", "slime.matSolid", c.mat == Material::Solid), ("bar", "slime.matBar", c.mat == Material::Bar), ("glass", "slime.matGlass", c.mat == Material::Glass)]),
            ("color", "menu.color", true, vec![
                ("ai", "menu.colorAi", c.main_color && c.ring_color == RingColor::Ai), ("one", "menu.colorOne", c.main_color && c.ring_color == RingColor::One),
                ("white", "menu.colorWhite", !c.main_color)]),
            ("size", "slime.size", on, vec![
                ("m", "slime.sizeM", c.ring_size == RingSize::M), ("s", "slime.sizeS", c.ring_size == RingSize::S), ("xs", "slime.sizeXs", c.ring_size == RingSize::Xs)]),
        ]),
        ("show", "menu.show", vec![
            ("card", "hover.view", true, vec![
                ("glance", "slime.glance", c.card_view == CardView::Glance), ("simple", "slime.simple", c.card_view == CardView::Simple), ("detail", "slime.detail", c.card_view == CardView::Detail), ("text", "card.text", c.card_view == CardView::Text)]),
            ("line", "hover.way.card", c.mode == Mode::Line, vec![
                ("glance", "slime.glance", c.line_view == CardView::Glance), ("simple", "slime.simple", c.line_view == CardView::Simple), ("detail", "slime.detail", c.line_view == CardView::Detail), ("text", "card.text", c.line_view == CardView::Text)]),
            ("fill", "set.fill", true, vec![
                ("remaining", "sl.106", st.main.bar_fill_mode == BarFillMode::Remaining), ("used", "sl.107", st.main.bar_fill_mode == BarFillMode::Used)]),
            ("hours", "menu.hours", true, vec![
                ("6", "sl.chart6", c.chart_h == 6), ("12", "sl.chart12", c.chart_h == 12), ("24", "sl.chart24", c.chart_h == 24), ("168", "sl.chart168", c.chart_h == 168)]),
            ("tray", "tray.clickMode", true, vec![
                ("menuLeft", "tray.menuLeft", c.tray_left == TrayDo::Menu && c.tray_right != TrayDo::Menu), ("popLeft", "tray.popLeft", c.tray_left != TrayDo::Menu)]),
        ]),
    ];
    let mut out = vec![];
    for (id, title, groups) in menus {
        let groups: Vec<_> = groups.into_iter().filter(|g| g.2).collect();
        if groups.is_empty() { continue; }
        let sub = Submenu::with_id(app, id, tr(title, lang), true)?;
        for (i, (g, title, _, choices)) in groups.into_iter().enumerate() {
            if i > 0 { sub.append(&sep(app)?)?; }
            sub.append(&item(app, &format!("h:{g}"), tr(&os_key(title), lang), false, None)?)?;
            for (v, key, on) in choices.into_iter().filter(|c| c.0 != "glass" || cfg!(target_os = "macos")) { sub.append(&check(app, &format!("slime:{g}:{v}"), tr(&os_key(key), lang), on)?)?; }
        }
        let page = match id { "box" => Some(("open:glance", "menu.layoutSet")), "look" => Some(("open:kit", "menu.presetPick")), _ => None };
        if id == "show" && c.card_view == CardView::Text {
            sub.append(&sep(app)?)?;
            sub.append(&info_menu(app, &st.main)?)?;
        }
        if let Some((id, key)) = page.filter(|_| on) {
            sub.append(&sep(app)?)?;
            sub.append(&item(app, id, tr(key, lang), true, None)?)?;
        }
        out.push(sub);
    }
    Ok(out)
}

/// 상자의 "테두리 선" 단추: 상자만 ↔ 상자와 선.
pub fn toggle_lines(app: &AppHandle) {
    use um_core::slime::config::Mode;
    change(app, |st| st.slime.mode = if st.slime.mode == Mode::Both { Mode::Box } else { Mode::Both });
}

/// "slime:<묶음>:<값>" 메뉴를 설정에 반영한다. 값 이름은 저장 형식과 같다.
fn set_slime(c: &mut um_core::slime::config::SlimeConfig, group: &str, value: &str) {
    let key = match group { "tray" => "trayLeft", "open" => "open", "size" => "ringSize", "mat" => "mat", "card" => "cardView", "line" => "lineView", "view" => "openView", "form" => "boxForm", "close" => "closeDelay", "color" => "ringColor", "hours" => "chartH", _ => return };
    if group == "tray" {
        use um_core::slime::config::TrayDo;
        // 메뉴가 아닌 쪽에서 고른 것(상자나 정보 카드)은 자리를 옮겨도 지킨다.
        let pop = [c.tray_left, c.tray_right].into_iter().find(|d| *d != TrayDo::Menu).unwrap_or(TrayDo::Box);
        (c.tray_left, c.tray_right) = if value == "popLeft" { (pop, TrayDo::Menu) } else { (TrayDo::Menu, pop) };
        return;
    }
    // 선 옆 정보 창은 상자를 끄고, 상자를 여는 방법을 고르면 상자를 다시 켠다.
    if group == "open" {
        use um_core::slime::config::Mode;
        if value == "card" { c.mode = Mode::Line; return; }
        if c.mode == Mode::Line { c.mode = Mode::Both; }
    }
    if group == "color" {
        c.main_color = value != "white";
        if !c.main_color { return; }
    }
    let Ok(mut v) = serde_json::to_value(&*c) else { return };
    v[key] = value.parse::<u32>().map_or_else(|_| value.into(), Into::into);
    if let Ok(n) = serde_json::from_value(v) { *c = n; }
}

/// 업데이트 상태 줄 + 확인 + 내려받기 + 릴리스 페이지. (Swift :180-206)
fn update_items(app: &AppHandle, st: &AppState, lang: AppLanguage) -> R<Vec<Box<dyn IsMenuItem<Wry>>>> {
    let mut v: Vec<Box<dyn IsMenuItem<Wry>>> = vec![];
    match &st.update {
        UpdateState::Idle => {}
        UpdateState::Checking => v.push(Box::new(item(app, "upd-s", tr("update.checking", lang), false, None)?)),
        UpdateState::UpToDate => v.push(Box::new(item(app, "upd-s", tr("update.upToDate", lang), false, None)?)),
        UpdateState::Available { version, .. } => {
            v.push(Box::new(item(app, "upd-s", tf("update.available", lang, &format!("v{version}")), false, None)?))
        }
        UpdateState::Failed => v.push(Box::new(item(app, "update:check", tr("update.failed", lang), true, None)?)),
    }
    v.push(Box::new(item(app, "update:check", tr("update.check", lang), st.update != UpdateState::Checking, None)?));
    if crate::update::has_brew() {
        let busy = st.download == DownloadState::Downloading;
        v.push(Box::new(item(app, "update:install", tr(if busy { "update.installing" } else { "update.install" }, lang), !busy, None)?));
        v.push(Box::new(item(app, "update:page", tr("update.openPage", lang), true, None)?));
        return Ok(v);
    }
    let dl = match &st.download {
        DownloadState::Idle => tr("update.download", lang),
        DownloadState::Downloading => tr("update.downloading", lang),
        DownloadState::Done(_) => tr("update.downloaded", lang),
        DownloadState::Failed => tr("update.downloadFail", lang),
    };
    v.push(Box::new(item(app, "update:download", dl, st.download != DownloadState::Downloading, None)?));
    v.push(Box::new(item(app, "update:page", tr("update.openPage", lang), true, None)?));
    Ok(v)
}

/// 메뉴를 다시 만들어 트레이에 단다(메인 스레드 밖에서 불러도 된다).
pub fn rebuild(app: &AppHandle) {
    let h = app.clone();
    let _ = app.run_on_main_thread(move || {
        #[cfg(windows)]
        if crate::panels::menu_tracking() { return; }
        let st = crate::shared(&h);
        let Ok(st) = st.lock() else { return };
        if let (Some(tray), Ok(menu)) = (h.tray_by_id(crate::TRAY_ID), build(&h, &st)) {
            let _ = tray.set_menu(Some(menu));
        }
    });
}

/// 설정을 바꾸고 저장한 뒤 메뉴·테두리를 갱신한다.
fn change(app: &AppHandle, f: impl FnOnce(&mut AppState)) {
    let auto_update_enabled;
    {
        let st = crate::shared(app);
        let mut st = st.lock().unwrap();
        let prev_auto = crate::update::wants_check(&st.main);
        f(&mut st);
        auto_update_enabled = !prev_auto && crate::update::wants_check(&st.main);
        st.rebuild_snapshots();
        st.save();
    }
    crate::ipc::changed(app);
    if auto_update_enabled { check_update(app); }
}

/// 메뉴 클릭 처리.
pub fn on_event(app: &AppHandle, id: &str) {
    // Store판: 신고·후원은 없다. 업데이트는 Windows Store판만 확인·설치(Store에서 받음)를 쓴다.
    let store_update_ok = crate::update::STORE_WIN && matches!(id, "update:check" | "update:install");
    if cfg!(feature = "store") && ((id.starts_with("update:") && !store_update_ok) || id.starts_with("report:") || id == "support") { return; }
    tracing::info!("메뉴 선택: {id}");
    if let Some(rest) = id.strip_prefix("slime:") {
        match rest.split_once(':') {
            Some(("fill", v)) => change(app, |st| st.main.bar_fill_mode = if v == "used" { um_core::settings::BarFillMode::Used } else { um_core::settings::BarFillMode::Remaining }),
            Some((g, v)) => change(app, |st| {
                if (g, v) == ("open", "card") { st.main.hover_info_enabled = true; }
                set_slime(&mut st.slime, g, v);
            }),
            None => crate::slime::toggle(app),
        }
        return;
    }
    match id {
        "refresh" => {
            let app = app.clone();
            std::thread::spawn(move || {
                crate::refresh_all(&app);
                // Windows: 메뉴에서 새로 고치면 화면에 달라지는 게 없어 눌렸는지 알 수 없었다. 끝나면 정보 카드로 결과를 보여 준다.
                #[cfg(windows)]
                {
                    let h = app.clone();
                    let _ = app.run_on_main_thread(move || crate::panels::open_card(&h));
                }
            });
        }
        "notify" => change(app, |st| st.main.notify_enabled = !st.main.notify_enabled),
        "hide" => change(app, |st| st.hide_lines(!st.lines_hidden())),
        "quit" => app.exit(0),
        "analytics" => crate::windows::open(app, "analytics"),
        "settings" => crate::windows::open(app, "settings"),
        "support" => crate::windows::open(app, "settings#support"),
        "fit" => fit_all(app),
        "report:mail" => {
            let lang = crate::shared(app).lock().unwrap().main.language;
            let subject = tr("report.mailSubject", lang).replace(' ', "%20");
            let _ = open::that(format!("mailto:{REPORT_EMAIL}?subject={subject}"));
        }
        "report:copy" => {
            if let Ok(mut c) = arboard::Clipboard::new() {
                let _ = c.set_text(REPORT_EMAIL);
            }
        }
        "update:check" => check_update(app),
        #[cfg(any(all(windows, feature = "store"), all(target_os = "macos", not(feature = "store"))))]
        "update:install" => check_update_with(app, true),
        "update:page" => {
            let page = match &crate::shared(app).lock().unwrap().update {
                UpdateState::Available { page, .. } => page.clone(),
                _ => crate::update::PAGE.to_string(),
            };
            let _ = open::that(page);
        }
        "update:download" => download(app),
        "interval:custom" => {
            change(app, |st| st.main.refresh_use_custom = true);
            crate::windows::open(app, "settings#interval");
        }
        "preset:save" => crate::windows::open(app, "settings#presets"),
        _ => {
            if let Some(pid) = id.strip_prefix("border:").filter(|id| spec::for_account(id).is_some()) {
                change(app, |st| {
                    if !st.main.border_hidden_ids.remove(pid) { st.main.border_hidden_ids.insert(pid.to_string()); }
                });
            } else if let Some(page) = id.strip_prefix("open:") {
                crate::windows::open(app, &format!("settings#{page}"));
            } else if let Some(rest) = id.strip_prefix("acct:") {
                crate::toggle_account(app, rest.to_string(), true);
            } else if let Some(m) = id.strip_prefix("interval:").and_then(|m| m.parse::<u32>().ok()) {
                change(app, |st| {
                    st.main.refresh_use_custom = false;
                    st.main.refresh_preset_minutes = m;
                });
            } else if let Some(code) = id.strip_prefix("lang:") {
                let l = match code {
                    "ko" => AppLanguage::Korean,
                    "ja" => AppLanguage::Japanese,
                    _ => AppLanguage::English,
                };
                crate::apply_text_locale(l);
                change(app, |st| st.main.language = l);
            } else if id.starts_with("info:") {
                change(app, |st| {
                    if let Some(b) = info_flag(&mut st.main, id) {
                        *b = !*b;
                    }
                });
            } else if let Some(pid) = id.strip_prefix("preset:load:") {
                change(app, |st| {
                    if let Some(p) = st.presets.iter().find(|p| p.id == pid).cloned() {
                        st.main.apply_preset(&p.snapshot);
                        st.main.apply_platform_rules(cfg!(windows));
                    }
                });
            } else if let Some(pid) = id.strip_prefix("preset:del:") {
                change(app, |st| st.presets.retain(|p| p.id != pid));
            }
        }
    }
}

/// 프리셋 id(UUID 형태 문자열, 의존성 없이 시각+난수로).
pub fn new_id() -> String {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    // 같은 순간에 두 번 불러도 겹치지 않게 부른 차례를 섞는다.
    static CALLS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed) & 0xFFF;
    let h = t ^ (std::process::id() as u128) << 64 ^ (n as u128) << 56;
    format!("{:08X}-{:04X}-4{:03X}-8{:03X}-{:012X}", (h >> 96) as u32, (h >> 80) as u16, (h >> 68) as u16 & 0xFFF, (h >> 56) as u16 & 0xFFF, h as u64 & 0xFFFF_FFFF_FFFF)
}

/// 이 기기에 맞춤: 화면마다 노치·폭에 맞게 곡률·노치를 다시 맞춘다. (Swift applyDeviceFitAll)
fn fit_all(app: &AppHandle) {
    let h = app.clone();
    let _ = app.run_on_main_thread(move || {
        let ds = um_platform::display::displays();
        change(&h, |st| {
            for d in &ds {
                let info = ScreenInfo { width_pt: d.width_pt, notch: d.notch.map(|n| um_core::settings::NotchInfo { width: n.width, height: n.height }) };
                if st.main_display_id.as_deref() == Some(d.id.as_str()) || st.main_display_id.is_none() {
                    device_fit(&mut st.main, &info);
                } else {
                    let s = st.displays.entry(d.id.clone()).or_insert_with(|| st.main.clone());
                    device_fit(s, &info);
                }
            }
            st.main.apply_platform_rules(cfg!(windows));
        });
    });
}

/// 업데이트 확인(별도 스레드). 끝나면 메뉴를 다시 만든다.
pub fn check_update(app: &AppHandle) {
    check_update_with(app, false);
}

/// `install_now`: Windows Store판과 macOS Homebrew의 '지금 업데이트'. 자동 업데이트와 같은 확인·설치를 지금 실행한다.
fn check_update_with(app: &AppHandle, install_now: bool) {
    if !crate::update::ENABLED { return; }
    #[cfg(not(any(all(windows, feature = "store"), all(target_os = "macos", not(feature = "store")))))]
    let _ = install_now;
    crate::shared(app).lock().unwrap().update = UpdateState::Checking;
    rebuild(app);
    crate::ipc::changed(app);
    let app = app.clone();
    #[cfg(all(windows, feature = "store"))]
    std::thread::spawn(move || {
        let (r, latest) = crate::store_update::check(&app);
        {
            let st = crate::shared(&app);
            let mut st = st.lock().unwrap();
            st.update = r.clone();
            if latest.is_some() { st.latest_version = latest; }
        }
        crate::ipc::changed(&app);
        crate::store_update::after_check(&app, &r, install_now);
    });
    #[cfg(not(all(windows, feature = "store")))]
    std::thread::spawn(move || {
        let r = crate::update::check();
        #[cfg(all(target_os = "macos", not(feature = "store")))]
        if let Some(exe) = crate::brew_update::path() {
            {
                let st = crate::shared(&app);
                let mut st = st.lock().unwrap();
                match &r {
                    UpdateState::Available { version, .. } => st.latest_version = Some(version.clone()),
                    UpdateState::UpToDate => st.latest_version = Some(crate::update::current_version().into()),
                    _ => {}
                }
                st.update = r.clone();
            }
            crate::ipc::changed(&app);
            crate::brew_update::after_check(&app, exe, &r, install_now);
            return;
        }
        if let UpdateState::Available { version, .. } = &r { crate::notifications::update(&app, version); }
        crate::shared(&app).lock().unwrap().update = r;
        crate::ipc::changed(&app);
    });
}

fn download(app: &AppHandle) {
    if cfg!(feature = "store") { return; }
    let (dl, upd) = {
        let st = crate::shared(app);
        let st = st.lock().unwrap();
        (st.download.clone(), st.update.clone())
    };
    match (dl, upd) {
        (DownloadState::Done(p), _) => crate::update::reveal(&p),
        (DownloadState::Failed, _) => {
            let _ = open::that(crate::update::PAGE);
        }
        (_, UpdateState::Available { asset: Some(url), .. }) => {
            crate::shared(app).lock().unwrap().download = DownloadState::Downloading;
            rebuild(app);
            let app = app.clone();
            std::thread::spawn(move || {
                let r = crate::update::download(&url);
                if let DownloadState::Done(p) = &r {
                    crate::update::reveal(p);
                }
                crate::shared(&app).lock().unwrap().download = r;
                rebuild(&app);
            });
        }
        // 새 버전 정보가 없으면 릴리스 페이지로.
        _ => {
            let _ = open::that(crate::update::PAGE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::set_slime;
    use um_core::slime::config::*;

    #[test]
    fn 메뉴에서_고른_값이_상자_설정에_들어간다() {
        let mut c = SlimeConfig::default();
        for (g, v) in [("view", "simple"), ("form", "float"), ("close", "5000"), ("open", "click"), ("hours", "168"), ("mat", "bar"), ("size", "xs"), ("card", "detail"), ("line", "text")] { set_slime(&mut c, g, v); }
        assert_eq!((c.open_view, c.box_form, c.close_delay), (CardView::Simple, BoxForm::Float, 5000));
        assert_eq!((c.open, c.chart_h, c.mat, c.ring_size), (Open::Click, 168, Material::Bar, RingSize::Xs));
        assert_eq!((c.card_view, c.line_view), (CardView::Detail, CardView::Text));
    }

    #[test]
    fn 여는_방법_하나로_정보_창과_상자를_오간다() {
        let mut c = SlimeConfig { mode: Mode::Box, ..Default::default() };
        set_slime(&mut c, "open", "card");
        assert_eq!(c.mode, Mode::Line);
        set_slime(&mut c, "open", "click");
        assert_eq!((c.mode, c.open), (Mode::Both, Open::Click));
        c.mode = Mode::Box;
        set_slime(&mut c, "open", "hover");
        assert_eq!((c.mode, c.open), (Mode::Box, Open::Hover));
    }
}
