//! 3.4: `agy`로 읽은 값을 Gemini와 나눠 Antigravity로 옮긴다(저장 파일의 JSON을 직접 고친다).
//!
//! 예전에는 `agy`가 있으면 그 한도를 "gemini" 칸에 보였다. 그 칸의 자리·순서·세부 항목 설정은 Antigravity가 이어받고,
//! Gemini는 자리와 색을 그대로 둔 채 웹 사용량만 보인다.

use serde_json::{Map, Value};

use crate::accounts::ANTIGRAVITY as TO;
use crate::item_names::current_id;

const FROM: &str = "gemini";

/// "gemini/model:Claude and GPT:5h" -> "antigravity/model:3p:5h". 다른 계정의 키면 None.
fn moved(key: &str) -> Option<String> {
    key.strip_prefix("gemini/").map(|i| format!("{TO}/{}", current_id(TO, i)))
}

/// 목록에서 "gemini" 바로 앞에 새 id를 넣는다.
fn insert_before(list: &mut Vec<Value>) {
    if list.iter().any(|v| v == TO) { return; }
    if let Some(i) = list.iter().position(|v| v == FROM) { list.insert(i, TO.into()); }
}

/// 설정 한 벌(settings.json, 화면별 설정, 프리셋의 snapshot).
pub fn settings(v: &mut Value) {
    let Some(o) = v.as_object_mut() else { return };
    for k in ["providerOrder", "borderHiddenIDs", "menuBarPercentIDs", "subItemSplitIDs"] {
        if let Some(l) = o.get_mut(k).and_then(Value::as_array_mut) { insert_before(l); }
    }
    for k in ["menuBarIconID", "menuBarPercentFirstID"] {
        if let Some(x) = o.get_mut(k).filter(|x| *x == FROM) { *x = TO.into(); }
    }
    for k in ["providerLayouts", "accountTags"] {
        if let Some(m) = o.get_mut(k).and_then(Value::as_object_mut)
            && !m.contains_key(TO) && let Some(x) = m.get(FROM).cloned() { m.insert(TO.into(), x); }
    }
    for k in ["subItemBarHidden", "subItemMenuHidden", "subItemChartShown", "subItemAnalyticsHidden"] {
        if let Some(l) = o.get_mut(k).and_then(Value::as_array_mut) {
            for x in l.iter_mut() { if let Some(n) = x.as_str().and_then(moved) { *x = n.into(); } }
            let mut seen = std::collections::BTreeSet::new();
            l.retain(|x| x.as_str().is_none_or(|s| seen.insert(s.to_string())));
        }
    }
    if let Some(m) = o.get_mut("subItemColors").and_then(Value::as_object_mut) { rekey(m); }
}

fn rekey(m: &mut Map<String, Value>) {
    for k in m.keys().filter(|k| k.starts_with("gemini/")).cloned().collect::<Vec<_>>() {
        if let (Some(x), Some(n)) = (m.remove(&k), moved(&k)) { m.insert(n, x); }
    }
}

/// 상자 설정(slime.json): 배치의 고리와 추이 기준 AI. 그 자리에 보이던 값이 Antigravity의 것이었다.
pub fn slime(v: &mut Value) {
    if let Some(x) = v.get_mut("chartAi").filter(|x| *x == FROM) { *x = TO.into(); }
    if let Some(l) = v.get_mut("layouts").and_then(Value::as_object_mut) {
        for w in l.values_mut().filter_map(|g| g.get_mut("w")?.as_array_mut()).flatten() {
            if let Some(x) = w.get_mut("ai").filter(|x| *x == FROM) { *x = TO.into(); }
        }
    }
}

/// 기억한 세부 항목(known_items.json).
pub fn known_items(v: &mut Value) {
    let Some(o) = v.as_object_mut() else { return };
    if o.contains_key(TO) { return; }
    let Some(mut items) = o.remove(FROM) else { return };
    for i in items.as_array_mut().into_iter().flatten() {
        let id = if i.is_array() { i.get_mut(0) } else { i.get_mut("id") };
        if let Some(x) = id && let Some(s) = x.as_str() { *x = current_id(TO, s).into(); }
    }
    o.insert(TO.into(), items);
}

/// 이미 보낸 알림(notifications.json, "gemini|75|…"). 옮긴 뒤 같은 알림이 다시 오지 않게 한다.
pub fn notifications(v: &mut Value) {
    let Some(l) = v.as_array_mut() else { return };
    let add: Vec<Value> = l.iter().filter_map(|k| k.as_str()?.strip_prefix("gemini|").map(|r| format!("{TO}|{r}").into())).collect();
    for a in add { if !l.contains(&a) { l.push(a); } }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn 쓰던_자리와_항목_설정은_새_서비스로() {
        let mut v = json!({
            "providerOrder": ["claude", "gemini", "codex"], "menuBarIconID": "gemini", "menuBarPercentIDs": ["codex"],
            "subItemSplitIDs": ["gemini"], "providerColors": {"gemini": [0.1, 0.2, 0.3, 1.0]},
            "providerLayouts": {"gemini": {"segments": ["hTop"]}, "claude": {}},
            "subItemColors": {"gemini/model:Claude and GPT:5h": [1, 1, 1, 1], "claude/weekly": [0, 0, 0, 1]},
            "subItemBarHidden": ["gemini/weekly", "gemini/model:Claude·GPT (agy):5h", "gemini/model:Claude and GPT:5h"],
        });
        settings(&mut v);
        assert_eq!(v["providerOrder"], json!(["claude", "antigravity", "gemini", "codex"]));
        assert_eq!((&v["menuBarIconID"], &v["menuBarPercentIDs"]), (&json!("antigravity"), &json!(["codex"])));
        assert_eq!(v["providerLayouts"]["antigravity"], v["providerLayouts"]["gemini"]);
        assert_eq!(v["providerColors"], json!({"gemini": [0.1, 0.2, 0.3, 1.0]}));
        assert_eq!(v["subItemColors"], json!({"antigravity/model:3p:5h": [1, 1, 1, 1], "claude/weekly": [0, 0, 0, 1]}));
        assert_eq!(v["subItemBarHidden"], json!(["antigravity/weekly", "antigravity/model:3p:5h"]));
        // 두 번 해도 같다.
        let once = v.clone();
        settings(&mut v);
        assert_eq!(v, once);
    }

    #[test]
    fn 상자와_기억한_항목과_알림도_옮긴다() {
        let mut s = json!({"chartAi": "gemini", "layouts": {"h": {"w": [{"t": "ring", "ai": "gemini"}, {"t": "chart"}]}}});
        slime(&mut s);
        assert_eq!(s, json!({"chartAi": "antigravity", "layouts": {"h": {"w": [{"t": "ring", "ai": "antigravity"}, {"t": "chart"}]}}}));
        let mut k = json!({"claude": [], "gemini": [{"id": "5h", "ratio": 1.0}, {"id": "model:Claude and GPT:weekly", "ratio": 0.7}]});
        known_items(&mut k);
        assert_eq!(k, json!({"claude": [], "antigravity": [{"id": "5h", "ratio": 1.0}, {"id": "model:3p:weekly", "ratio": 0.7}]}));
        let mut n = json!(["gemini|75|1", "claude|75|1"]);
        notifications(&mut n);
        assert_eq!(n, json!(["gemini|75|1", "claude|75|1", "antigravity|75|1"]));
    }
}
