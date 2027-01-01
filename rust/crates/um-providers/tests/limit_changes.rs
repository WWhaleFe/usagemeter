//! 서비스가 한도의 기간, 모델, 답의 형식을 바꿨을 때. 틀린 숫자를 보이지 않고 쓰던 항목이 이어져야 한다.

use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use um_core::item_names::ItemNames;
use um_core::model::{UsageSnapshot, UsageStatus};
use um_providers::{direct, parse::snapshot_from_probe};

fn now() -> DateTime<Utc> { "2026-12-31T12:00:00Z".parse().unwrap() }

/// "id 이름표 남은%" 목록.
fn rows(s: &UsageSnapshot) -> Vec<String> {
    if s.status != UsageStatus::Ok { return vec![format!("{:?}", s.status)]; }
    s.sub_items().iter().map(|i| format!("{} {:.0}", i.id, i.remaining_ratio * 100.0)).collect()
}
fn claude(n: &mut ItemNames, body: Value) -> UsageSnapshot {
    let org = direct::ClaudeOrg { uuid: "u".into(), plan: None };
    let mut s = snapshot_from_probe("claude", &direct::claude_probe_from_usage(&org, 200, Some(&body)), now());
    n.adopt("claude", &mut s);
    s
}
fn codex(n: &mut ItemNames, body: Value) -> UsageSnapshot {
    let mut s = snapshot_from_probe("codex", &direct::codex_probe_from_usage(None, 200, Some(&body), now()), now());
    n.adopt("codex", &mut s);
    s
}
fn no_data() -> Vec<String> { vec![r#"Unavailable("no_data")"#.into()] }

#[test]
fn 클로드_답의_형식이_바뀌면_100으로_꾸미지_않는다() {
    let n = &mut ItemNames::default();
    assert_eq!(rows(&claude(n, json!({"usage_v2": {"session": 80}}))), no_data());
    // 무료 계정은 둘 다 비워 보낸다.
    assert_eq!(rows(&claude(n, json!({"five_hour": null, "seven_day": null}))), no_data());
    // 5시간 칸 자체가 없어졌으면 그 줄이 없고 주간이 대표가 된다.
    let s = claude(n, json!({"seven_day": {"utilization": 55, "resets_at": "2027-01-03T00:00:00Z"}}));
    assert_eq!(rows(&s), ["weekly 45"]);
    assert!((s.remaining_ratio - 0.45).abs() < 1e-9 && s.reset_at == s.secondary_reset_at);
}

#[test]
fn 클로드_5시간이_비면_쉬는_중이다가_주간이_줄면_뺀다() {
    let n = &mut ItemNames::default();
    let read = |n: &mut ItemNames, used: f64| rows(&claude(n, json!({"five_hour": null, "seven_day": {"utilization": used}})));
    assert_eq!(read(n, 40.0), ["5h 100", "weekly 60"]);
    assert_eq!(read(n, 41.0), ["5h 100", "weekly 59"], "반올림으로 1%p는 움직일 수 있다");
    assert_eq!(read(n, 42.0), ["weekly 58"]);
    assert_eq!(rows(&claude(n, json!({"five_hour": {"utilization": 10}, "seven_day": {"utilization": 42}}))), ["5h 90", "weekly 58"]);
    assert_eq!(read(n, 42.0), ["5h 100", "weekly 58"]);
}

#[test]
fn 클로드_모르는_종류의_한도도_보인다() {
    let n = &mut ItemNames::default();
    let s = claude(n, json!({"five_hour": {"utilization": 38, "resets_at": "a"}, "seven_day": {"utilization": 55, "resets_at": "b"}, "limits": [
        {"kind": "session", "percent": 38, "resets_at": "a"},
        {"kind": "weekly_all", "percent": 55, "resets_at": "b"},
        {"kind": "week_total", "percent": 55, "resets_at": "b"},
        {"kind": "weekly_scoped", "percent": 50, "scope": {"model": {"display_name": "Fable"}}},
        {"kind": "daily_scoped", "percent": 90, "scope": {"model": {"display_name": "Fable"}}},
        {"kind": "burst_cap", "percent": 20},
    ]}));
    assert_eq!(rows(&s), ["5h 62", "weekly 45", "model:Fable:weekly 50", "model:daily_scoped:weekly 10", "model:burst_cap:weekly 80"]);
    let i = s.sub_items();
    assert_eq!((i[3].model_label.as_deref(), i[3].window_secs), (Some("Fable"), Some(86400)));
    assert_eq!((i[4].model_label.as_deref(), i[4].window_secs), (Some("Burst Cap"), Some(0)));
}

fn w(used: f64, secs: i64) -> Value { json!({"used_percent": used, "limit_window_seconds": secs}) }

#[test]
fn 코덱스_기본_한도는_길이로_자리를_정한다() {
    let n = &mut ItemNames::default();
    let rl = |a: Value, b: Value| json!({"rate_limit": {"primary_window": a, "secondary_window": b}});
    assert_eq!(rows(&codex(n, rl(w(78.0, 18000), w(46.0, 604800)))), ["5h 22", "weekly 54"]);
    assert_eq!(rows(&codex(n, rl(w(46.0, 604800), w(78.0, 18000)))), ["5h 22", "weekly 54"], "순서가 바뀜");
    assert_eq!(rows(&codex(n, rl(w(46.0, 604800), Value::Null))), ["weekly 54"], "5시간 한도가 없어짐");
    assert_eq!(rows(&codex(n, rl(Value::Null, w(46.0, 604800)))), ["weekly 54"], "첫 칸만 빔");
    let s = codex(n, rl(w(78.0, 18000), w(46.0, 2_592_000)));
    assert_eq!(rows(&s), ["5h 22", "weekly 54"]);
    assert_eq!(s.sub_items()[1].window_secs, Some(2_592_000), "한 달");
    assert_eq!(rows(&codex(n, rl(w(10.0, 2_592_000), w(46.0, 604800)))), ["weekly 54", "model:codex:weekly 90"]);
}

#[test]
fn 코덱스_추가_모델은_번호로_기억한다() {
    let n = &mut ItemNames::default();
    n.seed("codex", ["model:GPT Spark:weekly".to_string()]);
    let read = |n: &mut ItemNames, name: &str| {
        let s = codex(n, json!({"rate_limit": {"primary_window": w(1.0, 18000)}, "additional_rate_limits": [
            {"limit_id": "codex_x", "limit_name": name, "rate_limit": {"primary_window": w(10.0, 604800)}}]}));
        s.sub_items().into_iter().skip(1).map(|i| (i.id, i.model_label.unwrap())).collect::<Vec<_>>()
    };
    assert_eq!(read(n, "GPT Spark"), [("model:GPT Spark:weekly".into(), "GPT Spark".into())], "이름으로 저장한 기록을 잇는다");
    assert_eq!(read(n, "GPT Spark 2"), [("model:GPT Spark:weekly".into(), "GPT Spark 2".into())]);
}

/// Grok 읽기가 돌려주는 모양.
fn grok(n: &mut ItemNames, list: &[(&str, &str, f64, i64)]) -> UsageSnapshot {
    let b: Vec<Value> = list.iter().map(|(id, l, u, secs)| json!({"id": id, "label": l, "utilization": u, "resets_at": null, "five_hour": *secs <= 6 * 3600, "secs": secs})).collect();
    let mut s = snapshot_from_probe("grok", &json!({"ok": true, "five_hour": null, "seven_day": null, "model_buckets": b}), now());
    n.adopt("grok", &mut s);
    s
}

#[test]
fn 그록은_쓰던_줄을_이어받고_기간이_바뀌어도_같은_줄이다() {
    let n = &mut ItemNames::default();
    n.seed("grok", [um_core::item_names::current_id("grok", "5h"), um_core::item_names::current_id("grok", "model:grok-3:weekly")]);
    let day = 86400;
    let s = grok(n, &[("fast", "Fast", 60.0, day), ("build", "Build", 5.0, 604800)]);
    assert_eq!(rows(&s), ["model:fast:weekly 40", "model:build:weekly 95"]);
    assert!((s.remaining_ratio - 0.4).abs() < 1e-9, "기본 한도가 없으면 가장 급한 것이 대표");
    assert_eq!(rows(&grok(n, &[("fast", "Swift", 60.0, 7200)])), ["model:fast:weekly 40"]);
    assert_eq!(grok(n, &[("fast", "Swift", 60.0, 7200)]).sub_items()[0].window_secs, Some(7200));
    assert_eq!(rows(&grok(n, &[("expert", "Expert", 0.0, day)])), ["model:expert:weekly 100"]);
    assert_eq!(rows(&grok(n, &[])), no_data());
}

#[test]
fn 두_기간을_모두_쓰던_키는_받은_길이를_따른다() {
    let n = &mut ItemNames::default();
    grok(n, &[("a", "A", 1.0, 604800)]);
    grok(n, &[("a", "A", 1.0, 604800), ("a", "A", 2.0, 18000)]);
    assert_eq!(rows(&grok(n, &[("a", "A", 2.0, 18000)])), ["model:a:5h 98"]);
}

/// 웹 창의 JS로 읽은 결과와 직접 읽은 결과가 같다. 자료는 `spec.rs`의 JS를 가짜 응답으로 돌려 만든 것.
#[test]
fn 두_길로_읽은_결과가_같다() {
    let all: serde_json::Value = serde_json::from_str(include_str!("fixtures/limit_changes_js.json")).unwrap();
    for (name, v) in all.as_object().unwrap() {
        let got = if name.starts_with("claude") {
            direct::claude_probe_from_usage(&direct::ClaudeOrg { uuid: "u".into(), plan: Some("Pro".into()) }, 200, Some(&v["in"]))
        } else {
            direct::codex_probe_from_usage(None, 200, Some(&v["in"]), now())
        };
        let id = name.split('/').next().unwrap();
        assert_eq!(snapshot_from_probe(id, &got, now()), snapshot_from_probe(id, &v["out"], now()), "{name}");
    }
}

#[test]
fn 읽지_못한_칸은_쉬는_중이_아니고_짧은_창의_길이도_남는다() {
    let mut n = ItemNames::default();
    assert_eq!(rows(&claude(&mut n, json!({"five_hour": {"utilization": "unknown"}, "seven_day": {"utilization": 40}}))), ["weekly 60"]);
    let s = snapshot_from_probe("codex", &direct::codex_probe_from_usage(None, 200, Some(&json!({"rate_limit": {"primary_window": {"used_percent": 20, "limit_window_seconds": 10800}}})), now()), now());
    assert_eq!(s.sub_items()[0].window_secs, Some(10800));
}

/// Muse와 Kimi는 5시간 한도 없이 한 기간만 준다. 그 한도가 대표가 되고, 받은 길이대로 이름이 붙는다.
#[test]
fn 뮤즈와_키미는_받은_기간이_대표가_된다() {
    use um_core::{i18n::window, types::AppLanguage::Korean};
    let read = |id: &str, body: Value| snapshot_from_probe(id, &body, now());
    let name = |s: &UsageSnapshot, i: usize| window(&s.sub_items()[i], "menu.line5h", "menu.lineWeekly", Korean);
    let muse = read("muse", json!({"ok": true, "plan": "Free", "five_hour": null,
        "seven_day": {"utilization": 30, "secs": 604800, "resets_at": "2027-01-08T08:32:06.000Z"}}));
    assert_eq!(rows(&muse), ["weekly 70"]);
    assert!((muse.remaining_ratio - 0.7).abs() < 1e-9 && muse.reset_at.is_some());
    let kimi = read("kimi", json!({"ok": true, "plan": "Plus", "five_hour": null,
        "seven_day": {"utilization": 50, "secs": 2592000, "resets_at": "2027-02-01T11:11:31.273901Z"},
        "model_buckets": [{"id": "code", "label": "Kimi Code", "utilization": 20, "secs": 604800, "resets_at": null}]}));
    assert_eq!(rows(&kimi), ["weekly 50", "model:code:weekly 80"]);
    assert!(name(&kimi, 0).contains("월간") && name(&muse, 0).contains("주간"), "{} {}", name(&kimi, 0), name(&muse, 0));
}
