//! 세부 항목의 이름표. 저장(색·숨김·이력)은 바뀌지 않는 키로 하고, 화면에는 서버가 마지막으로 준 이름을 보인다.
//!
//! 모델과 한도 묶음의 이름은 자주 바뀐다. 이름을 키로 쓰면 바뀔 때마다 색과 이력이 끊기므로 따로 둔다.
//! - 이름만 바뀜: 키가 같으니 새 이름만 기억한다.
//! - 키만 바뀜: 지금 안 쓰는 키 가운데 이름이 같은 것이 하나면 그 키를 이어 쓴다.
//! - 둘 다 바뀜: 짐작하지 않고 새 항목으로 둔다. 예전 키의 설정과 이력은 그대로 남는다.
//!   사라진 것과 초기화 시각이 같으면 이어 붙일지 사람에게 묻는다(`offers`).
//! - 기간만 바뀜: id의 꼬리표(5h·weekly)는 저장하는 자리일 뿐이라 쓰던 것을 지키고, 실제 길이는 따로 둔다.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::model::{UsageSnapshot, UsageSubItem};

/// 이전 버전이 이름을 키로 저장한 항목: (서비스, 저장된 이름, 지금 키).
/// 서버가 번호를 주지 않는 서비스에서 이름이 바뀌면 여기에 한 줄을 더해 잇는다.
pub const RENAMED: &[(&str, &str, &str)] = &[
    ("antigravity", "Claude·GPT (agy)", "3p"),
    ("antigravity", "Claude and GPT", "3p"),
    ("antigravity", "Gemini 4 Argon", "gemini-argon-wtu"),
    ("grok", "grok-3", "fast"),
    ("grok", "grok-4", "expert"),
];

/// 3.6까지 Grok의 5시간 줄은 모델 목록의 첫째인 grok-4의 것이었다.
const GROK_FIRST: &str = "model:expert:weekly";

/// 저장된 항목 id를 지금 키로 바꾼다. "model:Claude and GPT:5h" -> "model:3p:5h". 바꿀 것이 없으면 그대로.
pub fn current_id(service: &str, id: &str) -> String {
    if service == "grok" && id == "5h" { return GROK_FIRST.into(); }
    let Some((key, window)) = id.strip_prefix("model:").and_then(|r| r.rsplit_once(':')) else { return id.into() };
    match RENAMED.iter().find(|(s, old, _)| *s == service && *old == key) {
        Some((_, _, now)) => format!("model:{now}:{window}"),
        None => id.into(),
    }
}

/// 설정 키 "계정/항목"을 지금 키로 바꾼다. 예전 설정과 프리셋을 읽을 때 쓴다.
pub fn current_key(key: &str) -> String {
    let Some((account, id)) = key.split_once('/') else { return key.into() };
    format!("{account}/{}", current_id(crate::accounts::service_of(account).unwrap_or(account), id))
}

/// 아직 서버에서 이름을 듣지 못한 키의 이름. 이전 버전이 저장한 이름이 있으면 그 마지막 것, 없으면 키 그대로.
fn first_label(service: &str, key: &str) -> String {
    RENAMED.iter().rfind(|(s, _, now)| *s == service && *now == key).map_or(key, |r| r.1).to_string()
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ItemNames {
    /// 계정 -> 키 -> 마지막 이름. 빈 키는 5시간·주간 항목의 묶음 이름.
    names: BTreeMap<String, BTreeMap<String, String>>,
    /// 계정 -> 서버가 새로 준 키 -> 이어 쓰는 키.
    same: BTreeMap<String, BTreeMap<String, String>>,
    /// 계정 -> 지금까지 나온 항목 id -> 마지막 창 길이(초). 길이를 못 들었으면 None.
    windows: BTreeMap<String, BTreeMap<String, Option<i64>>>,
    /// 계정 -> 마지막으로 읽은 모델 키 -> 초기화 시각(Unix 초).
    last: BTreeMap<String, BTreeMap<String, Option<i64>>>,
    /// 계정 -> 새 키 -> 이어 붙일지 물을 사라진 키.
    offers: BTreeMap<String, BTreeMap<String, String>>,
    /// 계정 -> 새 키 -> 사람이 이어 붙인 (키, 그때의 이름). 그 전에 새 키로 쌓인 이력은 읽을 때 합친다.
    joined: BTreeMap<String, BTreeMap<String, (String, String)>>,
    /// 계정 -> 쓰던 계정에 새로 나온 모델 키 -> 처음 본 시각(Unix 초).
    born: BTreeMap<String, BTreeMap<String, i64>>,
    /// 계정 -> 5시간 칸이 비어서 오기 시작했을 때의 주간 잔여율.
    idle: BTreeMap<String, f64>,
}

/// 쉬는 동안에도 반올림으로 주간 값이 1%p 움직일 수 있다. 이만큼 줄면 쉬는 것이 아니다.
const IDLE_DROP: f64 = 0.02;
/// 같은 한도로 볼 초기화 시각의 차이(초).
const SAME_RESET: i64 = 120;

fn slot(five: bool) -> &'static str { if five { "5h" } else { "weekly" } }

impl ItemNames {
    /// 이름표가 없던 때의 항목. 그때는 이름이 곧 키였다.
    pub fn seed(&mut self, account: &str, ids: impl IntoIterator<Item = String>) {
        let service = crate::accounts::service_of(account).unwrap_or(account);
        for id in ids {
            self.windows.entry(account.into()).or_default().entry(id.clone()).or_insert(if service == "grok" { Some(86400) } else { None });
            // 예전에 저장한 Antigravity의 5시간·주간은 늘 Gemini 묶음이었다.
            if crate::accounts::is_local(account) && (id == "5h" || id == "weekly") {
                self.names.entry(account.into()).or_default().entry(String::new()).or_insert_with(|| "Gemini".into());
            }
            if let Some(key) = id.strip_prefix("model:").and_then(|r| r.rsplit_once(':')).map(|(k, _)| k) {
                self.names.entry(account.into()).or_default().entry(key.into()).or_insert_with(|| first_label(service, key));
            }
        }
    }

    /// 새로 읽은 값의 키를 저장해 온 키로 맞추고 이름을 기억한다.
    pub fn adopt(&mut self, account: &str, snap: &mut UsageSnapshot) {
        let service = crate::accounts::service_of(account).unwrap_or(account);
        self.check_idle(account, snap);
        let names = self.names.entry(account.into()).or_default();
        let same = self.same.entry(account.into()).or_default();
        let joined = self.joined.entry(account.into()).or_default();
        let windows = self.windows.entry(account.into()).or_default();
        let offers = self.offers.entry(account.into()).or_default();
        let (born, had, now) = (self.born.entry(account.into()).or_default(), !windows.is_empty(), snap.last_updated.timestamp());
        if let Some(l) = &snap.main_label { names.insert(String::new(), l.clone()); }
        let raw = |b: &crate::model::UsageModelBucket| {
            let k = b.key.clone().unwrap_or_else(|| b.label.clone());
            RENAMED.iter().find(|(s, old, _)| *s == service && *old == k).map_or(k, |r| r.2.to_string())
        };
        let buckets = snap.model_buckets.iter_mut().flatten().collect::<Vec<_>>();
        // 사라졌던 것이 돌아오면 서로 다른 한도였으니 이어 붙인 것을 푼다.
        let sent: BTreeSet<String> = buckets.iter().map(|b| raw(b)).collect();
        joined.retain(|new, (old, label)| {
            let apart = sent.contains(new) && sent.contains(old);
            if apart { names.insert(old.clone(), label.clone()); }
            !apart
        });
        let live: BTreeSet<String> = buckets.iter().map(|b| raw(b)).map(|k| joined.get(&k).map(|j| &j.0).or_else(|| same.get(&k)).cloned().unwrap_or(k)).collect();
        // 처음 보는 키가 같은 이름으로 둘 이상 오면 어느 쪽이 예전 것인지 알 수 없다.
        let mut fresh: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for b in &buckets {
            let k = raw(b);
            if !same.contains_key(&k) && !names.contains_key(&k) { fresh.entry(b.label.clone()).or_default().insert(k); }
        }
        let mut count: BTreeMap<String, usize> = BTreeMap::new();
        for b in &buckets { *count.entry(raw(b)).or_default() += 1; }
        let before = self.last.get(account).cloned().unwrap_or_default();
        let mut last = BTreeMap::new();
        let mut seen = BTreeSet::new();
        for b in buckets {
            let k = raw(b);
            let mut key = joined.get(&k).map(|j| &j.0).or_else(|| same.get(&k)).cloned().unwrap_or_else(|| k.clone());
            if !names.contains_key(&key) && fresh.get(&b.label).is_some_and(|f| f.len() == 1) {
                let mut old = names.iter().filter(|(o, l)| !o.is_empty() && **l == b.label && !live.contains(*o)).map(|(o, _)| o.clone());
                if let (Some(o), None) = (old.next(), old.next()) {
                    same.insert(k.clone(), o.clone());
                    key = o;
                }
            }
            let reset = b.reset_at.map(|t| t.timestamp());
            if !names.contains_key(&key) && let Some(r) = reset {
                let mut gone = before.iter().filter(|(o, t)| !live.contains(*o) && t.is_some_and(|t| (t - r).abs() <= SAME_RESET)).map(|(o, _)| o.clone());
                if let (Some(o), None) = (gone.next(), gone.next()) { offers.insert(key.clone(), o); }
            }
            // 한 창만 쓰던 한도의 기간이 바뀌면 쓰던 자리를 지킨다.
            let used = |five: bool| windows.contains_key(&format!("model:{key}:{}", slot(five)));
            if count[&k] == 1 && !used(b.is_five_hour) && used(!b.is_five_hour) { b.is_five_hour = !b.is_five_hour; }
            // 서버가 한 키를 두 한도에 쓰면 두 값이 한 항목으로 겹친다. 이름으로 가른다.
            while !seen.insert((key.clone(), b.is_five_hour)) { key = format!("{key} {}", b.label); }
            if had && !names.contains_key(&key) { born.insert(key.clone(), now); }
            names.insert(key.clone(), b.label.clone());
            windows.insert(format!("model:{key}:{}", slot(b.is_five_hour)), b.window_secs);
            last.insert(key.clone(), reset);
            b.key = Some(key);
        }
        // 사라졌던 것이 돌아오면 서로 다른 한도였고, 새것이 없어졌으면 물을 것이 없다.
        // 사라진 하나를 새것 둘이 대신할 수 있으면 짐작하지 않는다.
        let asked = offers.clone();
        offers.retain(|new, old| last.contains_key(new) && !last.contains_key(old) && asked.values().filter(|o| *o == old).count() == 1);
        if snap.five_hour_ratio.is_some() { windows.insert("5h".into(), snap.five_secs); }
        if snap.secondary_ratio.is_some() { windows.insert("weekly".into(), snap.secondary_secs); }
        self.last.insert(account.into(), last);
    }

    /// 5시간 칸이 비어서 오면 쉬는 중으로 보되, 그동안 주간 값이 줄면 5시간 한도가 없어진 것으로 본다.
    fn check_idle(&mut self, account: &str, snap: &mut UsageSnapshot) {
        let Some(week) = snap.secondary_ratio.filter(|_| snap.five_idle) else {
            self.idle.remove(account);
            return;
        };
        let start = self.idle.entry(account.into()).or_insert(week);
        *start = start.max(week);
        if *start - week > IDLE_DROP - 1e-6 {
            snap.five_hour_ratio = None;
            snap.remaining_ratio = week;
            snap.reset_at = snap.secondary_reset_at;
        }
    }

    /// 이어 붙일지 물을 것: (새 키, 사라진 키).
    pub fn offers(&self, account: &str) -> Vec<(String, String)> {
        self.offers.get(account).into_iter().flatten().map(|(a, b)| (a.clone(), b.clone())).collect()
    }

    /// 이어 붙인 것: (새 키, 이어 쓰는 키).
    pub fn joined(&self, account: &str) -> Vec<(String, String)> {
        self.joined.get(account).into_iter().flatten().map(|(a, b)| (a.clone(), b.0.clone())).collect()
    }

    /// 이어 붙이기 전 옛 항목의 이름.
    pub fn joined_label(&self, account: &str, new: &str) -> Option<String> {
        self.joined.get(account)?.get(new).map(|j| j.1.clone())
    }

    /// 새 키를 사라진 키에 이어 붙인다. 물어본 적이 없는 짝이면 아무 일도 하지 않는다.
    pub fn join(&mut self, account: &str, new: &str) {
        if let Some(old) = self.offers.get_mut(account).and_then(|o| o.remove(new)) {
            let label = self.label(account, &old).unwrap_or_else(|| old.clone());
            self.joined.entry(account.into()).or_default().insert(new.into(), (old, label));
        }
    }

    /// 따로 둔다(다시 묻지 않는다).
    pub fn keep_apart(&mut self, account: &str, new: &str) {
        if let Some(o) = self.offers.get_mut(account) { o.remove(new); }
    }

    /// 이어 붙이기를 되돌리고 다시 물을 수 있게 둔다.
    pub fn unjoin(&mut self, account: &str, new: &str) {
        if let Some((old, label)) = self.joined.get_mut(account).and_then(|j| j.remove(new)) {
            self.names.entry(account.into()).or_default().insert(old.clone(), label);
            self.offers.entry(account.into()).or_default().insert(new.into(), old);
        }
    }

    /// 이 항목의 이력이 들어 있는 id들. 이어 붙였으면 새 키로 쌓인 것까지.
    pub fn sources(&self, account: &str, id: &str) -> Vec<String> {
        let new = self.joined.get(account).into_iter().flatten().flat_map(|(new, _)| [true, false].map(|five| format!("model:{new}:{}", slot(five))));
        std::iter::once(id.to_string()).chain(new.filter(|n| self.known(account, n) && self.joined_id(account, n) == id)).collect()
    }

    /// 이어 붙인 항목의 이력 id면 이어 쓰는 id로. 두 한도가 저장된 자리가 달랐으면 옛 자리로.
    pub fn joined_id(&self, account: &str, id: &str) -> String {
        let part = id.strip_prefix("model:").and_then(|r| r.rsplit_once(':'));
        let Some((old, w)) = part.and_then(|(k, w)| Some((&self.joined.get(account)?.get(k)?.0, w))) else { return id.into() };
        let (same, other) = (format!("model:{old}:{w}"), format!("model:{old}:{}", slot(w != "5h")));
        if !self.known(account, &same) && self.known(account, &other) { other } else { same }
    }

    /// 쓰던 계정에 나온 지 일주일이 안 된 모델별 항목인가.
    pub fn is_new(&self, account: &str, id: &str, now: DateTime<Utc>) -> bool {
        id.strip_prefix("model:").and_then(|r| r.rsplit_once(':')).and_then(|(k, _)| self.born.get(account)?.get(k))
            .is_some_and(|t| now.timestamp() - t < 7 * 86400)
    }

    /// 지금까지 나온 적이 있는 항목인가.
    pub fn known(&self, account: &str, id: &str) -> bool {
        self.windows.get(account).is_some_and(|w| w.contains_key(id))
    }

    /// 저장된 id로 되살린 항목에 기억한 이름을 붙인다.
    pub fn item(&self, account: &str, id: &str, ratio: f64, reset_at: Option<DateTime<Utc>>) -> Option<UsageSubItem> {
        let mut it = UsageSubItem::from_id(id, ratio, reset_at)?;
        it.window_secs = self.windows.get(account).and_then(|w| w.get(id)).copied().flatten();
        let names = self.names.get(account);
        let service = crate::accounts::service_of(account).unwrap_or(account);
        match it.model_label.as_mut() {
            Some(l) => *l = names.and_then(|m| m.get(l.as_str())).cloned().unwrap_or_else(|| first_label(service, l)),
            None => it.group_label = names.and_then(|m| m.get("")).cloned(),
        }
        Some(it)
    }

    pub fn main_label(&self, account: &str) -> Option<String> {
        self.names.get(account)?.get("").cloned()
    }

    /// 이 키로 저장된 항목의 이름.
    pub fn label(&self, account: &str, key: &str) -> Option<String> {
        self.names.get(account)?.get(key).cloned()
    }

    pub fn forget(&mut self, account: &str) {
        self.names.remove(account);
        self.same.remove(account);
        self.offers.remove(account);
        self.joined.remove(account);
        for m in [&mut self.windows, &mut self.last] { m.remove(account); }
        self.born.remove(account);
        self.idle.remove(account);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{UsageModelBucket, UsageStatus};

    fn read(n: &mut ItemNames, account: &str, list: &[(Option<&str>, &str)]) -> Vec<(String, String)> {
        let mut s = UsageSnapshot::failed(account, UsageStatus::Ok, Utc::now());
        s.model_buckets = Some(list.iter().map(|(k, l)| UsageModelBucket {
            key: k.map(String::from), label: l.to_string(), remaining_ratio: 0.5, reset_at: None, is_five_hour: false, window_secs: None,
        }).collect());
        n.adopt(account, &mut s);
        s.sub_items().into_iter().map(|i| (i.id, i.model_label.unwrap())).collect()
    }
    fn p(id: &str, l: &str) -> (String, String) { (format!("model:{id}:weekly"), l.into()) }

    #[test]
    fn 이름만_바뀌면_같은_항목에_새_이름() {
        let mut n = ItemNames::default();
        assert_eq!(read(&mut n, "antigravity", &[(Some("3p"), "Claude and GPT")]), [p("3p", "Claude and GPT")]);
        assert_eq!(read(&mut n, "antigravity", &[(Some("3p"), "Partner")]), [p("3p", "Partner")]);
        assert_eq!(n.item("antigravity", "model:3p:weekly", 0.1, None).unwrap().model_label.as_deref(), Some("Partner"));
    }

    #[test]
    fn 키만_바뀌면_이름으로_이어_주고_다음에도_기억한다() {
        let mut n = ItemNames::default();
        read(&mut n, "antigravity", &[(Some("3p"), "Claude and GPT"), (Some("x"), "X")]);
        assert_eq!(read(&mut n, "antigravity", &[(Some("ext"), "Claude and GPT"), (Some("x"), "X")]), [p("3p", "Claude and GPT"), p("x", "X")]);
        // 이어 준 뒤 이름까지 바뀌어도 같은 항목이다.
        assert_eq!(read(&mut n, "antigravity", &[(Some("ext"), "Others")]), [p("3p", "Others")]);
    }

    #[test]
    fn 둘_다_바뀌면_새_항목이고_예전_이름은_남는다() {
        let mut n = ItemNames::default();
        read(&mut n, "antigravity", &[(Some("a"), "A")]);
        assert_eq!(read(&mut n, "antigravity", &[(Some("b"), "B")]), [p("b", "B")]);
        assert_eq!(n.label("antigravity", "a").as_deref(), Some("A"));
    }

    #[test]
    fn 이름이_같은_항목이_둘이면_짐작하지_않는다() {
        let mut n = ItemNames::default();
        read(&mut n, "antigravity", &[(Some("a"), "Same"), (Some("b"), "Same")]);
        assert_eq!(read(&mut n, "antigravity", &[(Some("c"), "Same")]), [p("c", "Same")]);
        // 새 키 둘이 같은 이름이어도 하나의 예전 항목에 잇지 않는다.
        let mut n = ItemNames::default();
        read(&mut n, "antigravity", &[(Some("a"), "Same")]);
        assert_eq!(read(&mut n, "antigravity", &[(Some("b"), "Same"), (Some("c"), "Same")]), [p("b", "Same"), p("c", "Same")]);
        // 지금 쓰는 키의 이름을 새 키가 가져가지도 않는다.
        let mut n = ItemNames::default();
        read(&mut n, "antigravity", &[(Some("a"), "Same")]);
        assert_eq!(read(&mut n, "antigravity", &[(Some("a"), "Same"), (Some("c"), "Same")]), [p("a", "Same"), p("c", "Same")]);
    }

    #[test]
    fn 사라졌다_돌아온_항목은_같은_키다() {
        let mut n = ItemNames::default();
        read(&mut n, "antigravity", &[(Some("a"), "A"), (Some("b"), "B")]);
        read(&mut n, "antigravity", &[(Some("a"), "A")]);
        assert_eq!(read(&mut n, "antigravity", &[(Some("a"), "A"), (Some("b"), "B2")]), [p("a", "A"), p("b", "B2")]);
    }

    #[test]
    fn 번호가_없던_서비스가_번호를_주기_시작해도_이어진다() {
        let mut n = ItemNames::default();
        n.seed("claude", ["5h".into(), "model:Fable:weekly".into()]);
        assert_eq!(read(&mut n, "claude", &[(None, "Fable")]), [p("Fable", "Fable")]);
        assert_eq!(read(&mut n, "claude", &[(Some("m_1"), "Fable")]), [p("Fable", "Fable")]);
        assert_eq!(read(&mut n, "claude", &[(Some("m_1"), "Fable 6")]), [p("Fable", "Fable 6")]);
        // 계정끼리는 섞이지 않는다.
        assert_eq!(read(&mut n, "claude-2", &[(Some("m_1"), "Fable")]), [p("m_1", "Fable")]);
    }

    fn model(k: &str, reset: i64) -> UsageModelBucket {
        UsageModelBucket { key: Some(k.into()), label: k.to_uppercase(), remaining_ratio: 0.5, reset_at: DateTime::from_timestamp(reset, 0), is_five_hour: false, window_secs: None }
    }
    fn read_at(n: &mut ItemNames, list: &[(&str, i64)]) -> Vec<String> {
        let mut s = UsageSnapshot::failed("claude", UsageStatus::Ok, Utc::now());
        s.model_buckets = Some(list.iter().map(|(k, t)| model(k, *t)).collect());
        n.adopt("claude", &mut s);
        s.sub_items().into_iter().map(|i| i.id).collect()
    }
    fn pair(a: &str, b: &str) -> Vec<(String, String)> { vec![(a.into(), b.into())] }

    #[test]
    fn 사라진_것과_초기화_시각이_같으면_묻고_이어_붙이고_되돌린다() {
        let mut n = ItemNames::default();
        read_at(&mut n, &[("a", 1000), ("b", 90_000)]);
        assert_eq!(read_at(&mut n, &[("b", 90_000), ("c", 1030)]), ["model:b:weekly", "model:c:weekly"], "저절로 잇지 않는다");
        assert_eq!(n.offers("claude"), pair("c", "a"));
        let now = Utc::now();
        assert!(n.is_new("claude", "model:c:weekly", now) && !n.is_new("claude", "model:a:weekly", now));
        assert!(!n.is_new("claude", "model:c:weekly", now + chrono::TimeDelta::days(8)));
        // 묻는 동안 여러 번 읽어도 남는다.
        read_at(&mut n, &[("b", 90_000), ("c", 1030)]);
        n.join("claude", "c");
        assert!(n.offers("claude").is_empty());
        assert_eq!(read_at(&mut n, &[("b", 90_000), ("c", 1030)]), ["model:b:weekly", "model:a:weekly"]);
        assert_eq!(n.label("claude", "a").as_deref(), Some("C"));
        assert_eq!(n.sources("claude", "model:a:weekly"), ["model:a:weekly", "model:c:weekly"]);
        assert_eq!(n.joined_id("claude", "model:c:weekly"), "model:a:weekly");
        // 저장했다 읽어도 같다.
        let mut n: ItemNames = serde_json::from_str(&serde_json::to_string(&n).unwrap()).unwrap();
        n.unjoin("claude", "c");
        assert_eq!(n.label("claude", "a").as_deref(), Some("A"));
        assert_eq!(read_at(&mut n, &[("b", 90_000), ("c", 1030)]), ["model:b:weekly", "model:c:weekly"]);
        assert_eq!(n.offers("claude"), pair("c", "a"));
        n.keep_apart("claude", "c");
        read_at(&mut n, &[("b", 90_000), ("c", 1030)]);
        assert!(n.offers("claude").is_empty());
    }

    #[test]
    fn 저장된_자리가_다른_둘을_이어도_이력이_빠지지_않는다() {
        let mut n = ItemNames::default();
        let mut s = UsageSnapshot::failed("claude", UsageStatus::Ok, Utc::now());
        s.model_buckets = Some(vec![UsageModelBucket { is_five_hour: true, ..model("a", 1000) }]);
        n.adopt("claude", &mut s);
        read_at(&mut n, &[("c", 1000)]);
        n.join("claude", "c");
        assert_eq!(read_at(&mut n, &[("c", 1000)]), ["model:a:5h"]);
        assert_eq!(n.sources("claude", "model:a:5h"), ["model:a:5h", "model:c:weekly"]);
        assert_eq!(n.joined_id("claude", "model:c:weekly"), "model:a:5h");
    }

    #[test]
    fn 어느_것인지_모르거나_돌아오면_잇지_않는다() {
        let mut n = ItemNames::default();
        read_at(&mut n, &[("a", 1000), ("b", 1000)]);
        read_at(&mut n, &[("c", 1000)]);
        assert!(n.offers("claude").is_empty(), "사라진 것이 둘");
        let mut n = ItemNames::default();
        read_at(&mut n, &[("a", 1000)]);
        read_at(&mut n, &[("b", 1000), ("c", 1000)]);
        assert!(n.offers("claude").is_empty(), "새것이 둘");
        let mut n = ItemNames::default();
        read_at(&mut n, &[("a", 1000)]);
        read_at(&mut n, &[("c", 50_000)]);
        assert!(n.offers("claude").is_empty(), "초기화 시각이 다름");
        let mut n = ItemNames::default();
        read_at(&mut n, &[("a", 1000)]);
        read_at(&mut n, &[("c", 1000)]);
        n.join("claude", "c");
        assert_eq!(read_at(&mut n, &[("a", 1000), ("c", 1000)]), ["model:a:weekly", "model:c:weekly"]);
        assert!(n.joined("claude").is_empty() && n.label("claude", "a").as_deref() == Some("A"));
    }

    #[test]
    fn 한_키를_두_한도에_쓰면_가른다() {
        let mut n = ItemNames::default();
        assert_eq!(read(&mut n, "claude", &[(Some("k"), "A"), (Some("k"), "B")]), [p("k", "A"), p("k B", "B")]);
    }

    #[test]
    fn 서버를_다시_읽기_전에도_번호_대신_예전_이름을_보인다() {
        let mut n = ItemNames::default();
        assert_eq!(n.item("antigravity", "model:3p:5h", 1.0, None).unwrap().model_label.as_deref(), Some("Claude and GPT"));
        n.seed("antigravity", ["5h".into(), "model:3p:weekly".into()]);
        assert_eq!(n.label("antigravity", "3p").as_deref(), Some("Claude and GPT"));
        assert_eq!(n.item("antigravity", "5h", 1.0, None).unwrap().name("5시간".into()), "Gemini 5시간");
    }

    #[test]
    fn 이전_이름은_지금_키로() {
        assert_eq!(current_id("antigravity", "model:Claude·GPT (agy):5h"), "model:3p:5h");
        assert_eq!(current_id("antigravity", "weekly"), "weekly");
        assert_eq!(current_id("claude", "model:Fable:weekly"), "model:Fable:weekly");
        assert_eq!(current_key("grok/5h"), "grok/model:expert:weekly");
        assert_eq!(current_key("grok-2/model:grok-3:weekly"), "grok-2/model:fast:weekly");
        assert_eq!(current_key("claude/5h"), "claude/5h");
    }
}
