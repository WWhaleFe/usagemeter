//! 메뉴바 아이콘 옆의 %와 정보 카드의 시각 글.

use chrono::{DateTime, Datelike, TimeZone, Timelike, Utc};

use crate::model::UsageSnapshot;
use crate::settings::Settings;

/// 활성 AI 한 개: (id, 표시 이름, 스냅샷).
pub type ActiveAi<'a> = (&'a str, &'a str, &'a UsageSnapshot);

/// 시각의 로컬 표기. 오늘이면 "HH:mm", 다른 날이면 "M/d HH:mm".
pub fn clock<Tz: TimeZone>(t: DateTime<Utc>, now: DateTime<Utc>, tz: &Tz) -> String {
    let l = t.with_timezone(tz);
    let time = format!("{:02}:{:02}", l.hour(), l.minute());
    if l.date_naive() == now.with_timezone(tz).date_naive() { time } else { format!("{}/{} {time}", l.month(), l.day()) }
}

/// 반올림한 정수 퍼센트. (Swift `Int((ratio * 100).rounded())`)
fn pct(ratio: f64) -> i64 {
    (ratio * 100.0).round() as i64
}

/// 메뉴바 % 표시: 선택된 활성 AI를 provider_order 순으로 (id, "NN%"). (Swift `updateStatusIcon` :861)
/// 링 아이콘 기준 AI 선택(:850)은 포함하지 않는다.
pub fn status_percents(s: &Settings, active: &[ActiveAi]) -> Vec<(String, String)> {
    let mut v: Vec<&ActiveAi> = active.iter().filter(|a| s.menu_bar_percent_ids.contains(a.0)).collect();
    v.sort_by_key(|a| s.order_index(a.0));
    v.into_iter().map(|a| (a.0.to_string(), format!("{}%", pct(s.bar_fill_mode.display_ratio(a.2.remaining_ratio))))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::UsageStatus;
    use crate::types::AppLanguage;
    use chrono::FixedOffset;

    fn now() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 1, 5, 3, 0, 0).unwrap()
    }
    fn tz() -> FixedOffset {
        FixedOffset::east_opt(9 * 3600).unwrap()
    }
    fn snap(id: &str, r: f64) -> UsageSnapshot {
        let mut s = UsageSnapshot::failed(id, UsageStatus::Ok, now());
        s.remaining_ratio = r;
        s
    }
    fn st(lang: AppLanguage) -> Settings {
        let mut s = Settings { language: lang, ..Settings::default() };
        s.menu_show_5h = true;
        s.menu_show_weekly = true;
        s.menu_show_opus = true;
        s.menu_show_reset = true;
        s.menu_show_countdown = true;
        s.menu_show_pace = false;
        s.menu_show_updated = false;
        s.sub_item_menu_hidden.clear();
        s.sub_item_split_ids.clear();
        s
    }
    #[test]
    fn 오늘은_시각만_다른_날은_날짜도_적는다() {
        let at = |m| clock(now() + chrono::Duration::minutes(m), now(), &tz());
        assert_eq!((at(34), at(12 * 60 - 1), at(12 * 60)), ("12:34".into(), "23:59".into(), "1/6 00:00".into()));
    }

    #[test]
    fn status_percent_order_and_selection() {
        let a = snap("claude", 0.505);
        let b = snap("codex", 0.25);
        let c = snap("gemini", 0.9);
        let mut s = st(AppLanguage::English);
        s.provider_order = vec!["codex".into(), "gemini".into(), "claude".into()];
        s.menu_bar_percent_ids = ["claude".to_string(), "codex".to_string()].into();
        let act = [("claude", "Claude", &a), ("codex", "Codex", &b), ("gemini", "G", &c)];
        assert_eq!(
            status_percents(&s, &act),
            vec![("codex".into(), "25%".into()), ("claude".into(), "51%".into())]
        );
        s.menu_bar_percent_ids.clear();
        assert!(status_percents(&s, &act).is_empty());
    }
}
