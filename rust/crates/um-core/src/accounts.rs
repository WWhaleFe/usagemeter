//! 서비스와 계정 ID 규칙.

pub const SERVICE_IDS: [&str; 6] = ["claude", "gemini", "codex", "grok", "muse", "kimi"];
/// 웹 로그인 없이 이 컴퓨터의 프로그램에서 읽는 서비스. 처음 읽혔을 때 계정 목록에 들어오고, 계정을 더할 수 없다.
pub const ANTIGRAVITY: &str = "antigravity";
pub const MAX_ACCOUNTS_PER_SERVICE: usize = 5;

pub fn is_local(id: &str) -> bool { id == ANTIGRAVITY }

pub fn service_of(id: &str) -> Option<&'static str> {
    if is_local(id) { return Some(ANTIGRAVITY); }
    SERVICE_IDS.into_iter().find(|s| {
        id == *s || id.strip_prefix(s).and_then(|v| v.strip_prefix('-')).is_some_and(|n| {
            !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) && n.parse::<u32>().is_ok_and(|n| n >= 2)
        })
    })
}

pub fn slot_of(id: &str) -> u32 {
    service_of(id).map_or(0, |s| {
        if id == s { 1 } else { id[s.len() + 1..].parse().unwrap_or(0) }
    })
}

pub fn is_extra(id: &str) -> bool { slot_of(id) >= 2 }

pub fn next_extra_id(service: &str, existing: &[String]) -> Option<String> {
    if !SERVICE_IDS.contains(&service) { return None; }
    // 첫 계정은 항상 존재한다.
    let count = 1 + existing.iter().filter(|id| is_extra(id) && service_of(id) == Some(service)).collect::<std::collections::BTreeSet<_>>().len();
    if count >= MAX_ACCOUNTS_PER_SERVICE { return None; }
    (2..).map(|n| format!("{service}-{n}")).find(|id| !existing.contains(id))
}

pub fn service_name(service: &str) -> &'static str {
    match service { "claude" => "Claude", "gemini" => "Gemini", "codex" => "Codex", "grok" => "Grok", "muse" => "Muse", "kimi" => "Kimi", ANTIGRAVITY => "Antigravity", _ => "AI" }
}

pub fn default_account_name(id: &str) -> String {
    let name = service_name(service_of(id).unwrap_or(id));
    if is_extra(id) { format!("{name} {}", slot_of(id)) } else { name.into() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn 계정_규칙() {
        for s in SERVICE_IDS { assert_eq!(service_of(s), Some(s)); assert_eq!(slot_of(s), 1); }
        assert_eq!((service_of(ANTIGRAVITY), slot_of(ANTIGRAVITY), is_extra(ANTIGRAVITY)), (Some(ANTIGRAVITY), 1, false));
        assert_eq!(service_of("antigravity-2"), None);
        assert!(next_extra_id(ANTIGRAVITY, &[]).is_none());
        assert_eq!(service_of("claude-2"), Some("claude"));
        assert_eq!(default_account_name("claude-2"), "Claude 2");
        for id in ["claude-1", "claude-0", "claude-", "claude-+2", "claude-2x", "other-2"] { assert_eq!(service_of(id), None); }
        let ids = ["claude-2", "claude-4"].map(String::from);
        assert_eq!(next_extra_id("claude", &ids).as_deref(), Some("claude-3"));
        assert!(next_extra_id("other", &ids).is_none());
        assert!(next_extra_id("claude", &["claude-2", "claude-3", "claude-4", "claude-5"].map(String::from)).is_none());
    }
}
