//! 세부 항목의 이름표. 저장(색·숨김·이력)은 바뀌지 않는 키로 하고, 화면에는 서버가 마지막으로 준 이름을 보인다.
//!
//! 모델과 한도 묶음의 이름은 자주 바뀐다. 이름을 키로 쓰면 바뀔 때마다 색과 이력이 끊기므로 따로 둔다.
//! - 이름만 바뀜: 키가 같으니 새 이름만 기억한다.
//! - 키만 바뀜: 지금 안 쓰는 키 가운데 이름이 같은 것이 하나면 그 키를 이어 쓴다.
//! - 둘 다 바뀜: 짐작하지 않고 새 항목으로 둔다. 예전 키의 설정과 이력은 그대로 남는다.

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
];

/// 저장된 항목 id를 지금 키로 바꾼다. "model:Claude and GPT:5h" -> "model:3p:5h". 바꿀 것이 없으면 그대로.
pub fn current_id(service: &str, id: &str) -> String {
    let Some((key, window)) = id.strip_prefix("model:").and_then(|r| r.rsplit_once(':')) else { return id.into() };
    match RENAMED.iter().find(|(s, old, _)| *s == service && *old == key) {
        Some((_, _, now)) => format!("model:{now}:{window}"),
        None => id.into(),
    }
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
}

impl ItemNames {
    /// 이름표가 없던 때의 항목. 그때는 이름이 곧 키였다.
    pub fn seed(&mut self, account: &str, ids: impl IntoIterator<Item = String>) {
        let service = crate::accounts::service_of(account).unwrap_or(account);
        for id in ids {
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
        let names = self.names.entry(account.into()).or_default();
        let same = self.same.entry(account.into()).or_default();
        if let Some(l) = &snap.main_label { names.insert(String::new(), l.clone()); }
        let raw = |b: &crate::model::UsageModelBucket| {
            let k = b.key.clone().unwrap_or_else(|| b.label.clone());
            RENAMED.iter().find(|(s, old, _)| *s == service && *old == k).map_or(k, |r| r.2.to_string())
        };
        let buckets = snap.model_buckets.iter_mut().flatten().collect::<Vec<_>>();
        let live: BTreeSet<String> = buckets.iter().map(|b| raw(b)).map(|k| same.get(&k).cloned().unwrap_or(k)).collect();
        // 처음 보는 키가 같은 이름으로 둘 이상 오면 어느 쪽이 예전 것인지 알 수 없다.
        let mut fresh: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for b in &buckets {
            let k = raw(b);
            if !same.contains_key(&k) && !names.contains_key(&k) { fresh.entry(b.label.clone()).or_default().insert(k); }
        }
        let mut seen = BTreeSet::new();
        for b in buckets {
            let k = raw(b);
            let mut key = same.get(&k).cloned().unwrap_or_else(|| k.clone());
            if !names.contains_key(&key) && fresh.get(&b.label).is_some_and(|f| f.len() == 1) {
                let mut old = names.iter().filter(|(o, l)| !o.is_empty() && **l == b.label && !live.contains(*o)).map(|(o, _)| o.clone());
                if let (Some(o), None) = (old.next(), old.next()) {
                    same.insert(k, o.clone());
                    key = o;
                }
            }
            // 서버가 한 키를 두 한도에 쓰면 두 값이 한 항목으로 겹친다. 이름으로 가른다.
            while !seen.insert((key.clone(), b.is_five_hour)) { key = format!("{key} {}", b.label); }
            names.insert(key.clone(), b.label.clone());
            b.key = Some(key);
        }
    }

    /// 저장된 id로 되살린 항목에 기억한 이름을 붙인다.
    pub fn item(&self, account: &str, id: &str, ratio: f64, reset_at: Option<DateTime<Utc>>) -> Option<UsageSubItem> {
        let mut it = UsageSubItem::from_id(id, ratio, reset_at)?;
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{UsageModelBucket, UsageStatus};

    fn read(n: &mut ItemNames, account: &str, list: &[(Option<&str>, &str)]) -> Vec<(String, String)> {
        let mut s = UsageSnapshot::failed(account, UsageStatus::Ok, Utc::now());
        s.model_buckets = Some(list.iter().map(|(k, l)| UsageModelBucket {
            key: k.map(String::from), label: l.to_string(), remaining_ratio: 0.5, reset_at: None, is_five_hour: false,
        }).collect());
        n.adopt(account, &mut s);
        s.sub_items().into_iter().skip(1).map(|i| (i.id, i.model_label.unwrap())).collect()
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
    }
}
