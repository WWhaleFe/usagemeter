//! 세부 항목 색 시험.

#[test]
fn 세부_항목_색_규칙() {
    use crate::border::{provider_color, sub_item_color};
    use um_core::model::UsageSubItem;
    use um_core::settings::Settings;
    let it = |id: &str| UsageSubItem {
        id: id.into(),
        model_label: None, group_label: None,
        is_five_hour: true,
        window_secs: None,
        remaining_ratio: 0.5,
        reset_at: None,
    };
    let items = vec![it("5h"), it("weekly"), it("model:x:5h")];
    let mut s = Settings::default();
    assert_eq!(sub_item_color(&s, "claude", "5h", &items), provider_color(&s, "claude"));
    let c1 = sub_item_color(&s, "claude", "weekly", &items);
    let c2 = sub_item_color(&s, "claude", "model:x:5h", &items);
    assert_ne!(c1, c2);
    s.sub_item_colors.insert(UsageSubItem::settings_key("claude", "weekly"), [1.0, 0.0, 0.0, 1.0]);
    assert_eq!(sub_item_color(&s, "claude", "weekly", &items), [1.0, 0.0, 0.0, 1.0]);
}

#[test]
fn 세부_항목_기본_색은_서로_겹치지_않는다() {
    use crate::border::sub_item_color;
    use um_core::model::UsageSubItem;
    use um_core::settings::Settings;
    let items: Vec<UsageSubItem> = (0..5)
        .map(|k| UsageSubItem { id: format!("i{k}"), model_label: None, group_label: None, is_five_hour: false, window_secs: None, remaining_ratio: 0.5, reset_at: None })
        .collect();
    let s = Settings::default();
    let mut all = vec![];
    for id in ["claude", "gemini", "codex"] {
        for it in &items {
            all.push(sub_item_color(&s, id, &it.id, &items).map(|v| (v * 1000.0).round() as i32));
        }
    }
    let n = all.len();
    all.sort();
    all.dedup();
    assert_eq!(all.len(), n, "AI 색과 세부 항목 기본 색 15개가 모두 달라야 한다");
}
