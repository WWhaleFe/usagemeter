//! 솟는 상자에 보일 자료: 사용량 스냅샷·이력·로컬 기록 → `um_render::slime::SlimeData`.

use std::collections::HashMap;

use chrono::{DateTime, Local, Utc};
use tauri::AppHandle;
use um_core::i18n::{tf, tr};
use um_core::model::{UsageSnapshot, UsageStatus, UsageSubItem};
use um_core::types::AppLanguage;
use um_render::border::{provider_color, sub_item_color};
use um_core::analytics::{self, Series};
use um_core::slime::config::Widget;
use um_render::slime::{AiData, ChartData, DayBars, HeatRows, Limit, ModelShare, SlimeData, TextTile, Words};

use crate::state::AppState;

/// 상자에 나오는 AI(표시 순서, 값이 있는 것만).
pub fn active_ids(st: &AppState) -> Vec<String> {
    #[cfg(debug_assertions)]
    if sample::on() { return sample::snapshots(Utc::now()).into_iter().map(|s| s.id).collect(); }
    st.main.provider_order.iter().filter(|id| st.snapshots.contains_key(*id)).cloned().collect()
}

fn hours_left(at: Option<DateTime<Utc>>, now: DateTime<Utc>) -> Option<f64> {
    at.map(|t| ((t - now).num_seconds() as f64 / 3600.0).max(0.0))
}

fn ai(st: &AppState, id: &str, s: &UsageSnapshot, now: DateTime<Utc>) -> AiData {
    ai_without(st, id, s, now, |k| st.main.sub_item_menu_hidden.contains(k))
}

/// `hidden` = `items`에서 뺄 한도("claude/weekly").
fn ai_without(st: &AppState, id: &str, s: &UsageSnapshot, now: DateTime<Utc>, hidden: impl Fn(&String) -> bool) -> AiData {
    let lang = st.main.language;
    let (account, subs) = (id, s.sub_items());
    let limit = |i: &UsageSubItem, slot| Limit {
        slot, id: i.id.clone(), color: sub_item_color(&st.main, account, &i.id, &subs), label: i.name(um_core::i18n::window(i, "slime.fiveHour", "slime.weekly", lang)),
        used: ((1.0 - i.remaining_ratio) * 100.0).clamp(0.0, 100.0), hours_left: hours_left(i.reset_at, now), reset_at: i.reset_at.map(|t| t.timestamp()), window: i.window_hours(),
    };
    let (mut five, mut weekly, mut extra, mut items) = (None, None, vec![], vec![]);
    for i in &subs {
        let slot = match i.id.as_str() { "5h" => 0, "weekly" => 1, _ => 2 + extra.len() };
        match slot {
            0 => five = Some(limit(i, slot)),
            1 => weekly = Some(limit(i, slot)),
            _ => extra.push(limit(i, slot)),
        }
        if !hidden(&UsageSubItem::settings_key(id, &i.id)) { items.push(limit(i, slot)); }
    }
    if st.main.sub_item_tight_models { keep_tight(&mut items); }
    // 기본 한도 없이 모델별 한도만 있으면(Grok) 가장 급한 것이 대표 자리에 온다. 테두리 선과 알림의 대표값과 같은 한도다.
    if five.is_none() && weekly.is_none() && let Some(k) = (0..extra.len()).max_by(|a, b| extra[*a].used.total_cmp(&extra[*b].used).then(b.cmp(a))) {
        five = Some(Limit { slot: 0, ..extra.remove(k) });
        for (k, l) in extra.iter_mut().enumerate() { l.slot = 2 + k; }
    }
    let failed = s.status != UsageStatus::Ok;
    AiData { id: id.into(), name: st.main.account_name(id), plan: s.plan.clone().filter(|p| !p.is_empty()), color: provider_color(&st.main, id),
        failed, five, weekly, extra, items }
}

/// 모델별 한도는 보이는 것 가운데 가장 적게 남았을 때만 남긴다. 기본 한도가 없는 AI는 하나도 쓰지 않았어도 남긴다.
fn keep_tight(items: &mut Vec<Limit>) {
    let most = items.iter().map(|l| l.used).fold(0.0, f64::max);
    let base = items.iter().any(|l| l.slot < 2);
    items.retain(|l| l.slot < 2 || l.used >= most && (most > 0.0 || !base));
}

/// 가장 급한 AI(메인 한도를 가장 많이 쓴 곳).
fn urgent(ais: &[AiData]) -> Option<&AiData> {
    let used = |a: &AiData| a.five.as_ref().or(a.weekly.as_ref()).map_or(0.0, |l| l.used);
    ais.iter().filter(|a| !a.failed).max_by(|a, b| used(a).total_cmp(&used(b)))
}

/// AI를 정하지 않은 항목이 보일 AI: 설정에서 고른 AI, 없으면 가장 급한 AI.
fn main_ai<'a>(st: &AppState, ais: &'a [AiData]) -> Option<&'a AiData> {
    ais.iter().find(|a| a.id == st.slime.chart_ai).or_else(|| urgent(ais)).or(ais.first())
}

/// 설정 창에 알릴 `main_ai`.
pub fn main_id(st: &AppState) -> String {
    let now = Utc::now();
    let ais: Vec<AiData> = active_ids(st).iter().filter_map(|id| Some(ai(st, id, st.snapshots.get(id)?, now))).collect();
    main_ai(st, &ais).map(|a| a.id.clone()).unwrap_or_default()
}

/// 남은 시간: (넓은 표기 "2시간 14분", 좁은 표기 "2시간").
fn span(h: f64, lang: AppLanguage) -> (String, String) {
    let m = (h * 60.0).floor() as i64;
    let (d, hh, mm) = (m / 1440, m / 60 % 24, m % 60);
    let (day, hour, min) = (tr("slime.day", lang), tr("cd.hour", lang), tr("cd.min", lang));
    if d > 0 { (format!("{d}{day} {hh}{hour}"), format!("{d}{day}")) }
    else if hh > 0 { (format!("{hh}{hour} {mm}{min}"), format!("{hh}{hour}")) }
    else { (format!("{mm}{min}"), format!("{mm}{min}")) }
}

/// 1234567 → "1.2M".
fn short(n: i64) -> String {
    let v = n as f64;
    match n {
        0..1_000 => n.to_string(),
        1_000..1_000_000 => format!("{:.0}K", (v / 1e3).min(999.0)),
        1_000_000..1_000_000_000 => format!("{:.1}M", v / 1e6),
        _ => format!("{:.1}B", v / 1e9),
    }
}

fn same(a: String) -> (String, String) { (a.clone(), a) }

/// 이력과 기록을 훑어야 하는 자료.
#[derive(Clone, Default)]
struct Stats {
    days: Vec<(String, DayBars)>,
    heat: Vec<(String, HeatRows)>,
    token_days: Option<DayBars>,
    models: Option<Vec<ModelShare>>,
}

/// 하루마다의 합을 오늘까지 7일로 채운다. `starts` = 날마다의 시작 시각.
fn week_bars(starts: &[f64], week: &[char], of: impl Fn(f64) -> f64, text: impl Fn(f64) -> String) -> DayBars {
    DayBars { days: starts.iter().map(|&t| {
        // 쓴 것이 없으면 빈 합이 -0.0이라 "-0%"로 적힌다.
        let v = of(t) + 0.0;
        let name = week.get(analytics::local_weekday(&Local, t) as usize).map(|c| c.to_string()).unwrap_or_default();
        (name, v, text(v))
    }).collect() }
}

/// 배치에 넣은 위젯에 필요한 것만(`all`이면 모두) 구하고 1분 동안 다시 쓴다.
fn stats(app: &AppHandle, st: &AppState, ais: &[AiData], now: f64, all: bool) -> Stats {
    type Kept = Option<(f64, Vec<Widget>, Vec<String>, AppLanguage, Stats)>;
    // 상자용과 맥 위젯용(모두 필요)을 따로 둔다.
    static BOTH: [std::sync::Mutex<Kept>; 2] = [std::sync::Mutex::new(None), std::sync::Mutex::new(None)];
    let l = crate::slime_edit::current(st);
    let placed: Vec<Widget> = [&l.h, &l.v, &l.c].iter().flat_map(|g| g.w.iter().map(|c| c.t)).collect();
    let need: Vec<Widget> = [Widget::Days, Widget::Heat, Widget::TokenDays, Widget::Models].into_iter().filter(|t| all || placed.contains(t)).collect();
    if need.is_empty() { return Stats::default(); }
    let (lang, ids) = (st.main.language, ais.iter().map(|a| a.id.clone()).collect::<Vec<_>>());
    let mut kept = BOTH[all as usize].lock().unwrap();
    if let Some((at, n, i, l, s)) = &*kept && now - at < 60.0 && *n == need && *i == ids && *l == lang { return s.clone(); }

    let week: Vec<char> = tr("slime.weekdays", lang).chars().collect();
    // 서머타임이 있는 곳에서도 날이 밀리지 않게 정오에서 하루씩 거슬러 간다.
    let noon = analytics::start_of_day(&Local, now) + 43200.0;
    let starts: Vec<f64> = (0..7).rev().map(|d| analytics::start_of_day(&Local, noon - d as f64 * 86400.0)).collect();
    let mut out = Stats::default();
    let db = st.history.as_ref();
    if need.contains(&Widget::Days) {
        out.days = ids.iter().map(|id| {
            #[cfg(debug_assertions)]
            let sample = sample::on().then(|| sample::series(id, starts[0], now));
            #[cfg(not(debug_assertions))]
            let sample = None;
            // 하루치는 주간 한도에서 줄어든 만큼. 주간 한도가 없는 AI는 대표 한도로 본다.
            let pts = sample.or_else(|| {
                let weekly = db?.item_series(id, "weekly", starts[0]).ok().filter(|p| !p.is_empty());
                weekly.or_else(|| db?.series(id, starts[0]).ok())
            }).unwrap_or_default();
            let drops = analytics::drops(&pts);
            let of = |t: f64| drops.iter().filter(|e| analytics::start_of_day(&Local, e.t) == t).map(|e| e.amount * 100.0).sum();
            (id.clone(), week_bars(&starts, &week, of, |v| format!("{v:.0}%")))
        }).collect();
    }
    if need.contains(&Widget::Heat) {
        let since = now - 28.0 * 86400.0;
        out.heat = ids.iter().map(|id| {
            #[cfg(debug_assertions)]
            let sample = sample::on().then(|| sample::busy(id, now));
            #[cfg(not(debug_assertions))]
            let sample = None;
            let pts = sample.or_else(|| db?.series(id, since).ok()).unwrap_or_default();
            let map = analytics::heat_cells(&Local, 0, [&Series { events: analytics::drops(&pts), points: vec![] }]);
            let mut rows: Vec<(String, [f64; 24])> = map.weekdays.iter().map(|d| (week.get(*d as usize).map(|c| c.to_string()).unwrap_or_default(), [0.0; 24])).collect();
            for c in &map.cells { rows[c.row as usize].1[c.hour as usize] = c.amount; }
            (id.clone(), HeatRows { rows })
        }).collect();
    }
    if need.contains(&Widget::TokenDays) || need.contains(&Widget::Models) {
        #[cfg(debug_assertions)]
        let sample = sample::on().then(|| sample::tokens(&starts));
        #[cfg(not(debug_assertions))]
        let sample: Option<(HashMap<String, i64>, Vec<(String, i64)>)> = None;
        let tokens = sample.or_else(|| {
            let (days, models) = crate::locallogs::week_tokens(app, starts[0])?;
            Some((days.into_iter().map(|g| (g.key, g.totals.total())).collect(), models.into_iter().map(|g| (g.key, g.totals.total())).collect()))
        });
        match tokens {
            Some((days, models)) => {
                let of = |t: f64| DateTime::from_timestamp(t as i64, 0).and_then(|d| days.get(&d.with_timezone(&Local).format("%Y-%m-%d").to_string())).map_or(0.0, |v| *v as f64);
                out.token_days = Some(week_bars(&starts, &week, of, |v| short(v as i64)));
                let sum = models.iter().map(|m| m.1).sum::<i64>().max(1) as f64;
                out.models = Some(models.into_iter().map(|(name, n)| ModelShare { name, share: n as f64 / sum, text: short(n) }).collect());
            }
            // 기록을 훑는 중이라 잠깐 못 읽었으면 앞서 읽은 값을 둔다.
            None => if let Some((_, _, _, _, s)) = &*kept { (out.token_days, out.models) = (s.token_days.clone(), s.models.clone()); },
        }
    }
    *kept = Some((now, need, ids, lang, out.clone()));
    out
}

/// `views` = 화살표로 잠깐 넘겨 보는 AI(항목 열쇠 → AI).
pub fn build(app: &AppHandle, st: &AppState, views: &HashMap<String, String>) -> SlimeData { gather(app, st, views, false) }

/// 맥 위젯에 내보낼 자료. 배치와 상관없이 모두 담는다.
#[cfg(target_os = "macos")]
pub fn everything(app: &AppHandle, st: &AppState) -> SlimeData { gather(app, st, &HashMap::new(), true) }

fn gather(app: &AppHandle, st: &AppState, views: &HashMap<String, String>, all: bool) -> SlimeData {
    let (lang, now) = (st.main.language, Utc::now());
    let t = |k: &str| tr(k, lang);
    #[cfg(debug_assertions)]
    let snaps: Vec<UsageSnapshot> = if sample::on() { sample::snapshots(now) } else { vec![] };
    #[cfg(not(debug_assertions))]
    let snaps: Vec<UsageSnapshot> = vec![];
    let snap = |id: &String| snaps.iter().find(|s| s.id == *id).unwrap_or_else(|| &st.snapshots[id]);
    let ids = active_ids(st);
    let ais: Vec<AiData> = ids.iter().map(|id| ai(st, id, snap(id), now)).collect();
    let (dv, sv) = (&st.slime.detail_view, &st.slime.simple_view);
    let detail = dv.pick(&ids).iter().map(|id| ai_without(st, id, snap(id), now, |k| dv.limits_off.contains(k))).collect();
    let simple = sv.pick(&ids).iter().filter_map(|id| ais.iter().find(|a| a.id == *id).cloned()).collect();
    let now_s = now.timestamp_millis() as f64 / 1000.0;
    let none = |label: (String, String)| TextTile { label, value: same("-".into()), note: same(t("slime.noData")) };
    let five_name = |a: &AiData| (format!("{} {}", a.name, a.five.as_ref().or(a.weekly.as_ref()).filter(|l| l.window != 5.0).map_or_else(|| t("slime.fiveHour"), |l| l.label.clone())), a.name.clone());

    let reset_label = (t("slime.reset"), t("slime.resetShort"));
    let reset = ais.iter().map(|a| {
        // 가장 먼저 풀리는 한도.
        let soon = a.five.iter().chain(&a.weekly).filter_map(|l| Some((l, l.hours_left?))).min_by(|a, b| a.1.total_cmp(&b.1));
        let tile = match soon.filter(|_| !a.failed) {
            Some((l, h)) => TextTile { label: reset_label.clone(), value: span(h, lang), note: (format!("{} {}", a.name, l.label), a.name.clone()) },
            None => TextTile { note: (a.name.clone(), a.name.clone()), ..none(reset_label.clone()) },
        };
        (a.id.clone(), tile)
    }).collect();

    let pace_label = (t("slime.paceLabel"), t("slime.pace"));
    let pace = ais.iter().map(|a| {
        let label = pace_label.clone();
        let tile = match st.history.as_ref().and_then(|db| db.pace(&a.id, now_s).ok()) {
            // 초기화 전에 다 쓸 것 같을 때만 시각을 알린다.
            Some(Some(p)) if a.five.as_ref().and_then(|l| l.hours_left).is_none_or(|h| p.depletion < now_s + h * 3600.0) => {
                let at = DateTime::from_timestamp(p.depletion as i64, 0).unwrap_or(now).with_timezone(&Local).format("%H:%M").to_string();
                TextTile { label, value: (tf("slime.paceFmt", lang, &at), at), note: five_name(a) }
            }
            Some(_) => TextTile { label, value: same(t("slime.paceOk")), note: five_name(a) },
            None => TextTile { note: five_name(a), ..none(label) },
        };
        (a.id.clone(), tile)
    }).collect();

    let tokens_label = same(t("slime.tokens"));
    let tokens = match crate::locallogs::today_tokens(app) {
        Some((today, yesterday)) => TextTile { label: tokens_label, value: same(short(today)), note: same(tf("slime.tokensYesterdayFmt", lang, &short(yesterday))) },
        None => TextTile { label: tokens_label, value: same("-".into()), note: same(t("slime.tokensOff")) },
    };

    let hours = st.slime.chart_h as f64;
    let since = now_s - hours * 3600.0;
    let range = match st.slime.chart_h {
        h if h % 24 == 0 && h > 24 => tf("slime.chartDaysFmt", lang, &(h / 24).to_string()),
        h => tf("slime.chartFmt", lang, &h.to_string()),
    };
    let trends = ais.iter().map(|a| {
        #[cfg(debug_assertions)]
        let pts = if sample::on() { sample::series(&a.id, since, now_s) } else { st.history.as_ref().and_then(|db| db.series(&a.id, since).ok()).unwrap_or_default() };
        #[cfg(not(debug_assertions))]
        let pts = st.history.as_ref().and_then(|db| db.series(&a.id, since).ok()).unwrap_or_default();
        // 상자 폭에 견줘 충분한 점만 남긴다.
        let points = um_core::analytics::downsample(&pts, since, now_s, 96).iter()
            .map(|p| (((p.t - since) / (now_s - since)).clamp(0.0, 1.0), ((1.0 - p.r) * 100.0).clamp(0.0, 100.0))).collect();
        ChartData { ai: a.id.clone(), name: a.name.clone(), title_wide: format!("{} {range}", a.name), points }
    }).collect();
    let main = main_ai(st, &ais).map(|a| a.id.clone()).unwrap_or_default();

    let Stats { days, heat, token_days, models } = stats(app, st, &ais, now_s, all);
    SlimeData { days, heat, token_days, models, trends, main, views: views.clone(), reset, pace, tokens, toast: None, ais, detail: Some(detail), simple: Some(simple), words: Words {
        glance: t("slime.glance"), detail: t("slime.detail"), simple: t("slime.simple"), settings: t("slime.btnSettings"), close: t("sl.036"), done: t("slime.editDone"), refresh: t("slime.btnRefresh"), analytics: t("slime.btnAnalytics"), lines: t("slime.btnLines"), prev: t("slime.btnPrev"), next: t("slime.btnNext"),
        retrying: t("slime.retrying"), five: t("slime.fiveHour"), weekly: t("slime.weekly"),
        day: t("slime.day"), hour: t("cd.hour"), minute: t("cd.min"),
        all: t("slime.allAis"), all_wide: format!("{} {range}", t("slime.allAis")), ago: tf("slime.agoFmt", lang, &range), now: t("slime.now"),
        week_pace: t("slime.weekPace"), spare: t("slime.spareFmt"), ahead: t("slime.aheadFmt"), even: t("slime.even"), days: t("slime.days"), today: t("slime.today"),
        heat: t("slime.heat"), resets: t("slime.resets"), token_days: t("slime.tokenDays"), models: t("slime.models"), no_data: t("slime.noData"), logs_off: t("slime.tokensOff"),
    } }
}

/// 개발용: `UM_SLIME_SAMPLE=1`이면 로그인 없이 시안과 같은 값을 보인다.
#[cfg(debug_assertions)]
pub mod sample {
    use super::*;
    use chrono::Duration;
    use um_core::model::UsageModelBucket;

    pub fn on() -> bool { std::env::var_os("UM_SLIME_SAMPLE").is_some() }

    pub fn series(id: &str, since: f64, now: f64) -> Vec<um_core::analytics::Point> {
        let k = id.bytes().map(u32::from).sum::<u32>() as f64;
        (0..=96).map(|i| {
            let t = i as f64 / 96.0;
            let phase = (t * (3.0 + k % 3.0) + k / 7.0).fract();
            um_core::analytics::Point { t: since + (now - since) * t, r: 1.0 - phase * (0.3 + k % 5.0 * 0.15) }
        }).collect()
    }

    /// 낮에 주로 쓴 4주.
    pub fn busy(id: &str, now: f64) -> Vec<um_core::analytics::Point> {
        let k = id.bytes().map(u64::from).sum::<u64>();
        let mut r = 1.0;
        (0..28 * 24).map(|h: u64| {
            let t = now - (28 * 24 - h) as f64 * 3600.0;
            let hour = um_core::analytics::local_hour(&Local, t) as u64;
            let use_ = if (9..24).contains(&hour) { ((h / 24 * 3 + hour * 5 + k) % 9) as f64 / 40.0 } else { 0.0 };
            r = if r - use_ < 0.0 { 1.0 } else { r - use_ };
            um_core::analytics::Point { t, r }
        }).collect()
    }

    pub fn tokens(starts: &[f64]) -> (HashMap<String, i64>, Vec<(String, i64)>) {
        let days = starts.iter().zip([3_100_000, 2_400_000, 6_000_000, 420_000, 5_200_000, 1_000_000, 4_200_000])
            .map(|(t, n)| (DateTime::from_timestamp(*t as i64, 0).unwrap().with_timezone(&Local).format("%Y-%m-%d").to_string(), n)).collect();
        (days, [("Opus 5.6", 12_400_000), ("GPT-6.1 Sol", 6_600_000), ("GPT-6.3 Astra", 2_400_000), ("Haiku 5.5", 920_000)].map(|(m, n)| (m.to_string(), n)).to_vec())
    }

    pub fn snapshots(now: DateTime<Utc>) -> Vec<UsageSnapshot> {
        [("claude", 0.62, 134, 0.45, 78, Some(("Fable", 0.5))), ("gemini", 0.96, 280, 0.93, 122, None), ("codex", 0.22, 48, 0.54, 57, None), ("grok", 0.0, 0, 0.0, 0, None)]
            .into_iter().map(|(id, five, m, week, h, model)| {
                let mut s = UsageSnapshot::failed(id, UsageStatus::Ok, now);
                (s.remaining_ratio, s.five_hour_ratio) = (five, Some(five));
                s.reset_at = Some(now + Duration::minutes(m) + Duration::seconds(30));
                s.secondary_ratio = Some(week);
                s.secondary_reset_at = Some(now + Duration::hours(h) + Duration::seconds(30));
                s.plan = Some("Pro".into());
                s.model_buckets = model.map(|(l, r)| vec![UsageModelBucket { key: None, label: l.to_string(), remaining_ratio: r, reset_at: s.secondary_reset_at, is_five_hour: false, window_secs: None }]);
                if id == "grok" {
                    (s.remaining_ratio, s.five_hour_ratio, s.reset_at, s.secondary_ratio, s.secondary_reset_at) = (0.69, None, Some(now + Duration::hours(97)), None, None);
                    s.model_buckets = Some([("fast", "Fast", 0.78, 86400, None), ("build", "Build", 0.69, 604_800, s.reset_at)].map(|(k, l, r, secs, at)| UsageModelBucket {
                        key: Some(k.into()), label: l.into(), remaining_ratio: r, reset_at: at, is_five_hour: false, window_secs: Some(secs),
                    }).into());
                }
                s
            }).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use um_core::model::UsageModelBucket;

    fn model(key: &str, left: f64, secs: Option<i64>) -> UsageModelBucket {
        UsageModelBucket { key: Some(key.into()), label: key.into(), remaining_ratio: left, reset_at: None, is_five_hour: false, window_secs: secs }
    }
    fn shown(st: &AppState, s: &UsageSnapshot) -> (Vec<String>, Option<String>) {
        let a = ai(st, &s.id, s, Utc::now());
        (a.items.into_iter().map(|l| l.label).collect(), a.five.map(|l| l.id))
    }

    #[test]
    fn 빠듯한_것만_고르면_가장_적게_남은_모델만_보인다() {
        let mut st = AppState::unloaded();
        st.main.language = AppLanguage::Korean;
        let mut s = UsageSnapshot::failed("claude", UsageStatus::Ok, Utc::now());
        (s.remaining_ratio, s.five_hour_ratio, s.secondary_ratio) = (0.6, Some(0.6), Some(0.5));
        s.model_buckets = Some(vec![model("A", 0.4, None), model("B", 0.9, None)]);
        assert_eq!(shown(&st, &s).0.len(), 4);
        st.main.sub_item_tight_models = true;
        assert_eq!(shown(&st, &s).0, ["5시간", "주간", "A 주간"]);
        s.secondary_ratio = Some(0.1);
        assert_eq!(shown(&st, &s).0, ["5시간", "주간"], "주간이 더 급하면 모델 줄은 숨는다");
    }

    #[test]
    fn 모델별_한도만_있으면_가장_급한_것이_대표_자리에_온다() {
        let mut st = AppState::unloaded();
        st.main.language = AppLanguage::Korean;
        let mut s = UsageSnapshot::failed("grok", UsageStatus::Ok, Utc::now());
        s.model_buckets = Some(vec![model("fast", 0.8, Some(86400)), model("build", 0.3, Some(604_800))]);
        s.remaining_ratio = 0.3;
        assert_eq!(shown(&st, &s), (vec!["fast 24시간".into(), "build 주간".into()], Some("model:build:weekly".into())));
        st.main.sub_item_tight_models = true;
        assert_eq!(shown(&st, &s).0, ["build 주간"]);
        assert_eq!(s.main_item().as_deref(), Some("model:build:weekly"));
    }

    #[test]
    fn 남은_시간과_토큰_표기() {
        let ko = AppLanguage::Korean;
        assert_eq!(span(2.0 + 14.5 / 60.0, ko), ("2시간 14분".into(), "2시간".into()));
        assert_eq!(span(78.0, ko), ("3일 6시간".into(), "3일".into()));
        assert_eq!(span(0.8, ko).0, "48분");
        assert_eq!([short(950), short(12_300), short(999_999), short(4_200_000)], ["950", "12K", "999K", "4.2M"]);
    }
}
