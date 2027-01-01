//! 사용량 공통 모델. (Swift Provider.swift)

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// 조회 상태. (Swift `UsageStatus`)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum UsageStatus {
    Ok,
    /// 정의만 있고 Swift에서도 쓰이지 않는다(계획서 부록 C).
    Stale,
    AuthExpired,
    Unavailable(String),
}

/// 모델별 한도 버킷. (Swift `UsageModelBucket`)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UsageModelBucket {
    /// 서버가 준 한도 번호(창 구분을 뗀 것). 없으면 이름을 키로 쓴다. 저장은 이 키로 한다(`item_names`).
    #[serde(default)]
    pub key: Option<String>,
    pub label: String,
    pub remaining_ratio: f64,
    pub reset_at: Option<DateTime<Utc>>,
    pub is_five_hour: bool,
    /// 서버가 알려 준 창 길이(초). None이면 `is_five_hour`대로 5시간이나 일주일, 0이면 길이를 모른다.
    #[serde(default)]
    pub window_secs: Option<i64>,
}

/// 한 AI의 사용량 스냅샷. (Swift `UsageSnapshot`)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UsageSnapshot {
    pub id: String,
    pub remaining_ratio: f64,
    pub secondary_ratio: Option<f64>,
    pub opus_ratio: Option<f64>,
    pub reset_at: Option<DateTime<Utc>>,
    pub secondary_reset_at: Option<DateTime<Utc>>,
    pub opus_reset_at: Option<DateTime<Utc>>,
    pub status: UsageStatus,
    pub last_updated: DateTime<Utc>,
    pub plan: Option<String>,
    /// 5시간·주간 한도가 어느 모델 묶음의 것인지(Antigravity "Gemini"). 묶음이 없는 AI는 None.
    #[serde(default)]
    pub main_label: Option<String>,
    pub model_buckets: Option<Vec<UsageModelBucket>>,
    pub five_hour_ratio: Option<f64>,
    pub five_hour_reset_at: Option<DateTime<Utc>>,
    /// 5시간 칸이 비어서 왔다. 쉬는 중인지 한도가 없어진 것인지는 `item_names`가 가린다.
    #[serde(default)]
    pub five_idle: bool,
    /// 주간 자리에 온 한도의 실제 길이(초). None이면 일주일.
    #[serde(default)]
    pub secondary_secs: Option<i64>,
    /// 5시간 자리 창의 실제 길이(초).
    pub five_secs: Option<i64>,
    pub raw_buckets: Option<std::collections::BTreeMap<String, f64>>,
}

impl UsageSnapshot {
    /// 실패 상태 스냅샷(값 없음). (Swift `WebSession.snapshot(_:_:)`)
    pub fn failed(id: &str, status: UsageStatus, now: DateTime<Utc>) -> Self {
        Self {
            id: id.to_string(),
            remaining_ratio: 0.0,
            secondary_ratio: None,
            opus_ratio: None,
            reset_at: None,
            secondary_reset_at: None,
            opus_reset_at: None,
            status,
            last_updated: now,
            plan: None,
            main_label: None,
            model_buckets: None,
            five_hour_ratio: None,
            five_hour_reset_at: None,
            five_idle: false,
            secondary_secs: None,
            five_secs: None,
            raw_buckets: None,
        }
    }

    /// 대표값(`remaining_ratio`)이 5시간 한도의 것이 아니면 그 항목의 id.
    pub fn main_item(&self) -> Option<String> {
        if self.five_hour_ratio.is_some() { return None; }
        let items = self.sub_items();
        items.iter().find(|i| i.id == "weekly").or_else(|| items.iter().min_by(|a, b| a.remaining_ratio.total_cmp(&b.remaining_ratio)))
            .map(|i| i.id.clone()).filter(|i| i != "5h")
    }

    /// 표시 순서: 대표 5시간 → 대표 주간 → 모델 버킷(서버 순서). (Swift `subItems`)
    pub fn sub_items(&self) -> Vec<UsageSubItem> {
        let mut out = vec![];
        // 다른 한도만 있으면 5시간 한도가 없는 것이다. 대표값을 5시간으로 꾸미지 않는다.
        let only_main = self.main_label.is_none() && self.secondary_ratio.is_none() && self.model_buckets.is_none();
        if only_main || self.five_hour_ratio.is_some() {
            out.push(UsageSubItem {
                id: "5h".into(),
                model_label: None,
                group_label: self.main_label.clone(),
                is_five_hour: true,
                window_secs: self.five_secs,
                remaining_ratio: self.five_hour_ratio.unwrap_or(self.remaining_ratio),
                reset_at: if self.main_label.is_some() { self.five_hour_reset_at } else { self.five_hour_reset_at.or(self.reset_at) },
            });
        }
        if let Some(w) = self.secondary_ratio {
            out.push(UsageSubItem {
                id: "weekly".into(),
                model_label: None,
                group_label: self.main_label.clone(),
                is_five_hour: false,
                window_secs: self.secondary_secs,
                remaining_ratio: w,
                reset_at: self.secondary_reset_at,
            });
        }
        for b in self.model_buckets.iter().flatten() {
            out.push(UsageSubItem {
                id: format!("model:{}:{}", b.key.as_ref().unwrap_or(&b.label), if b.is_five_hour { "5h" } else { "weekly" }),
                model_label: Some(b.label.clone()),
                group_label: None,
                is_five_hour: b.is_five_hour,
                window_secs: b.window_secs,
                remaining_ratio: b.remaining_ratio,
                reset_at: b.reset_at,
            });
        }
        out
    }
}

/// 한 AI의 세부 항목(5시간·주간·모델별). (Swift `UsageSubItem`)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UsageSubItem {
    /// "5h" · "weekly" · "model:<키>:5h" · "model:<키>:weekly"
    pub id: String,
    pub model_label: Option<String>,
    /// 5시간·주간 항목이 속한 묶음 이름. 이름 앞에만 붙고 모델 항목으로 치지 않는다.
    #[serde(default)]
    pub group_label: Option<String>,
    /// 저장하는 자리(5h·weekly). 서버가 기간을 바꿔도 그대로라 화면의 기간은 `window_secs`를 먼저 본다.
    pub is_five_hour: bool,
    #[serde(default)]
    pub window_secs: Option<i64>,
    pub remaining_ratio: f64,
    pub reset_at: Option<DateTime<Utc>>,
}

impl UsageSubItem {
    /// 창 길이(시간). 길이를 모르면 0.
    pub fn window_hours(&self) -> f64 {
        self.window_secs.map_or(if self.is_five_hour { 5.0 } else { 168.0 }, |s| s as f64 / 3600.0)
    }

    /// 화면에 적을 이름. `kind` = `i18n::window`가 준 기간 문구.
    pub fn name(&self, kind: String) -> String {
        if kind.is_empty() && let Some(l) = self.model_label.as_ref().or(self.group_label.as_ref()) { return l.clone(); }
        match self.model_label.as_ref().or(self.group_label.as_ref()) { Some(l) => format!("{l} {kind}"), None => kind }
    }

    /// 저장된 id만으로 항목을 되살린다. 형식이 틀리면 None. (Swift `init?(id:remainingRatio:resetAt:)`)
    pub fn from_id(id: &str, remaining_ratio: f64, reset_at: Option<DateTime<Utc>>) -> Option<Self> {
        if id == "5h" || id == "weekly" {
            return Some(Self { id: id.into(), model_label: None, group_label: None, is_five_hour: id == "5h", window_secs: None, remaining_ratio, reset_at });
        }
        let rest = id.strip_prefix("model:")?;
        let colon = rest.rfind(':')?;
        let label = &rest[..colon];
        if label.is_empty() {
            return None;
        }
        Some(Self {
            id: id.into(),
            model_label: Some(label.into()),
            group_label: None,
            is_five_hour: &rest[colon + 1..] == "5h",
            window_secs: None,
            remaining_ratio,
            reset_at,
        })
    }

    /// 설정 키 "provider/itemId". (Swift `OverlaySettings.subItemKey`)
    pub fn settings_key(provider_id: &str, item_id: &str) -> String {
        format!("{provider_id}/{item_id}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_item_from_id() {
        let a = UsageSubItem::from_id("model:Claude·GPT (agy):5h", 0.5, None).unwrap();
        assert_eq!(a.model_label.as_deref(), Some("Claude·GPT (agy)"));
        assert!(a.is_five_hour);
        let b = UsageSubItem::from_id("model:Fable:weekly", 0.5, None).unwrap();
        assert!(!b.is_five_hour);
        assert!(UsageSubItem::from_id("weekly", 1.0, None).is_some());
        assert!(UsageSubItem::from_id("model::5h", 1.0, None).is_none());
        assert!(UsageSubItem::from_id("bogus", 1.0, None).is_none());
    }
}
