//! AI 서비스 명세. (Swift Providers.swift `ProviderSpec`)
//!
//! `usage_js`는 Swift 멀티라인 리터럴이 WebKit에 넘기는 JS 본문과 바이트 단위로 같다
//! (들여쓰기 8칸 제거, `\\` -> `\`, `\"` -> `"` 적용 결과). 웹뷰 경로에서 그대로 재사용한다.

/// 하나의 AI 서비스 명세. (Swift `ProviderSpec`)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProviderSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub home_url: &'static str,
    /// 이 서비스 페이지인지 식별할 호스트 조각.
    pub match_host: &'static str,
    /// 로그아웃 시 지울 쿠키 도메인 조각들.
    pub cookie_domains: &'static [&'static str],
    /// 로그인 창이 열 주소. None이면 `home_url`. (Gemini는 로그아웃 홈이 빈 화면이라 따로 지정)
    pub login_url: Option<&'static str>,
    /// 로그인 완료 판정용 인증 쿠키 이름들(하나라도 있으면 로그인). 비면 usage_js 결과(ok)로 판정.
    pub auth_cookie_names: &'static [&'static str],
    /// 조회 전 홈을 다시 로드해야 하는지.
    pub reload_before_fetch: bool,
    /// 렌더된 DOM이 필요한지(Gemini). false면 빈 오리진 문서로 충분.
    pub needs_rendered_dom: bool,
    /// 사용량을 읽는 async JS 본문(웹뷰 `callAsyncJavaScript`용).
    pub direct_fetch: bool,
    pub usage_js: &'static str,
    /// 기본 색(브랜드 색) RGB, 0.0~1.0.
    pub default_color: (f64, f64, f64),
}

impl ProviderSpec {
    /// 실제로 로그인 창이 열 주소. (Swift `effectiveLoginURL`)
    pub fn effective_login_url(&self) -> &'static str {
        self.login_url.unwrap_or(self.home_url)
    }
}

/// 표시 순서(스펙 순서). (Swift `ProviderSpec.all`)
pub static ALL: [&ProviderSpec; 6] = [&CLAUDE, &GEMINI, &CODEX, &GROK, &MUSE, &KIMI];

/// id로 명세를 찾는다. (Swift `ProviderSpec.spec(_:)`)
pub fn spec(id: &str) -> Option<&'static ProviderSpec> {
    ALL.iter().copied().find(|s| s.id == id)
}

/// 계정이 속한 서비스 명세.
pub fn for_account(id: &str) -> Option<&'static ProviderSpec> {
    let service = um_core::accounts::service_of(id)?;
    if um_core::accounts::is_local(service) { Some(&ANTIGRAVITY) } else { spec(service) }
}

/// 웹 로그인 없이 `agy`로 읽는다(`agy.rs`). 웹 조회에 쓰는 값은 비어 있고 `ALL`에도 넣지 않는다.
pub static ANTIGRAVITY: ProviderSpec = ProviderSpec {
    id: um_core::accounts::ANTIGRAVITY, name: "Antigravity", home_url: "", match_host: "",
    cookie_domains: &[], login_url: None, auth_cookie_names: &[],
    reload_before_fetch: false, needs_rendered_dom: false, direct_fetch: false,
    default_color: (0.40, 0.89, 0.89), usage_js: "",
};

pub static GROK: ProviderSpec = ProviderSpec {
    id: "grok", name: "Grok", home_url: "https://grok.com/", match_host: "grok.com",
    cookie_domains: &["grok.com", "x.ai"], login_url: None, auth_cookie_names: &[],
    reload_before_fetch: false, needs_rendered_dom: false, direct_fetch: false,
    default_color: (0.62, 0.64, 0.70), usage_js: GROK_USAGE_JS,
};

/// Muse 앱(muse.ai). Muse Code(dev.meta.ai)와는 한도가 다르다.
pub static MUSE: ProviderSpec = ProviderSpec {
    id: "muse", name: "Muse", home_url: "https://muse.ai/", match_host: "muse.ai",
    cookie_domains: &["muse.ai"], login_url: None, auth_cookie_names: &[],
    reload_before_fetch: false, needs_rendered_dom: false, direct_fetch: false,
    default_color: (0.50, 0.43, 0.95), usage_js: MUSE_USAGE_JS,
};

/// Kimi 글로벌판(kimi.ai). 중국판(kimi.com)은 계정이 따로라 지원하지 않는다.
/// 접근 토큰이 15분짜리라, 실제 화면을 열어 사이트가 새 토큰을 받게 한 뒤 읽는다.
pub static KIMI: ProviderSpec = ProviderSpec {
    id: "kimi", name: "Kimi", home_url: "https://www.kimi.ai/settings/subscription", match_host: "kimi.ai",
    cookie_domains: &["kimi.ai"], login_url: Some("https://www.kimi.ai/"), auth_cookie_names: &[],
    reload_before_fetch: false, needs_rendered_dom: true, direct_fetch: false,
    default_color: (0.94, 0.46, 0.69), usage_js: KIMI_USAGE_JS,
};

/// Anthropic 코랄.
pub static CLAUDE: ProviderSpec = ProviderSpec {
    id: "claude",
    name: "Claude",
    home_url: "https://claude.ai/",
    match_host: "claude.ai",
    cookie_domains: &["claude", "anthropic"],
    login_url: None,
    auth_cookie_names: &[],
    reload_before_fetch: false,
    needs_rendered_dom: false,
    direct_fetch: true,
    usage_js: CLAUDE_USAGE_JS,
    default_color: (0.85, 0.47, 0.34),
};

/// Google 블루. 로그인은 gemini.google.com이 아니라 구글 계정 페이지에서 한다(Providers.swift:96-101).
pub static GEMINI: ProviderSpec = ProviderSpec {
    id: "gemini",
    name: "Gemini",
    home_url: "https://gemini.google.com/usage",
    match_host: "gemini.google.com",
    cookie_domains: &["google.com", "gemini"],
    login_url: Some(
        "https://accounts.google.com/ServiceLogin?continue=https%3A%2F%2Fgemini.google.com%2Fusage&followup=https%3A%2F%2Fgemini.google.com%2Fusage",
    ),
    auth_cookie_names: &["__Secure-1PSID", "__Secure-3PSID", "SID"],
    reload_before_fetch: true,
    needs_rendered_dom: true,
    direct_fetch: false,
    usage_js: GEMINI_USAGE_JS,
    default_color: (0.26, 0.52, 0.96),
};

/// OpenAI 틸.
pub static CODEX: ProviderSpec = ProviderSpec {
    id: "codex",
    name: "Codex",
    home_url: "https://chatgpt.com/",
    match_host: "chatgpt.com",
    cookie_domains: &["chatgpt", "openai"],
    login_url: None,
    auth_cookie_names: &[],
    reload_before_fetch: false,
    needs_rendered_dom: false,
    direct_fetch: true,
    usage_js: CODEX_USAGE_JS,
    default_color: (0.06, 0.64, 0.50),
};

const CLAUDE_USAGE_JS: &str = r####"try {
  const orgsRes = await fetch('https://claude.ai/api/organizations', {headers:{'Accept':'application/json'}, credentials:'include'});
  if (orgsRes.status !== 200) return {ok:false, reason:'not_logged_in', status: orgsRes.status};
  const orgs = await orgsRes.json();
  if (!Array.isArray(orgs) || orgs.length === 0) return {ok:false, reason:'no_org'};
  const org = orgs[0];
  // 구독 플랜(rate_limit_tier) → 사람이 읽는 라벨.
  const planLabel = ((t) => {
    if (!t) return null;
    if (t.includes('max_20x')) return 'Max (20x)';
    if (t.includes('max_5x')) return 'Max (5x)';
    if (t.includes('max')) return 'Max';
    if (t.includes('team')) return 'Team';
    if (t.includes('enterprise')) return 'Enterprise';
    if (t.includes('pro')) return 'Pro';
    if (t.includes('free')) return 'Free';
    return t.replace(/^default_claude_/,'').replace(/_/g,' ');
  })(org.rate_limit_tier || '');
  const usageRes = await fetch('https://claude.ai/api/organizations/'+org.uuid+'/usage', {headers:{'Accept':'application/json'}, credentials:'include'});
  if (usageRes.status !== 200) return {ok:false, reason:'usage_failed', status: usageRes.status};
  const u = await usageRes.json();
  const pick = (x) => (x && typeof x.utilization === 'number') ? {utilization: x.utilization, resets_at: x.resets_at || null} : null;
  const five = pick(u.five_hour), week = pick(u.seven_day);
  const pretty = (x) => String(x).replace(/[_-]+/g, ' ').replace(/\b\w/g, c => c.toUpperCase());
  // 모델별 한도(weekly_scoped): 서버가 주는 display_name(예: "Fable") + percent(사용률).
  // 5시간·주간 전체 한도와 같은 것은 빼고, 모르는 종류는 버리지 않고 종류 이름을 번호로 쓴다.
  const limit = (l) => {
    if (!l || typeof l.kind !== 'string' || !l.kind || typeof l.percent !== 'number') return null;
    const sm = l.scope && l.scope.model, model = (sm && typeof sm.display_name === 'string' && sm.display_name) || null, resets = l.resets_at || null;
    if (l.kind === 'weekly_scoped') return model ? {...(sm.id ? {id: String(sm.id)} : {}), label: model, utilization: l.percent, resets_at: resets} : null;
    const same = (m) => m && m.resets_at === resets && Math.abs(m.utilization - l.percent) < 1;
    if (l.kind === 'session' || l.kind === 'weekly_all' || (!model && (same(five) || same(week))) || (l.percent === 0 && !resets)) return null;
    const secs = /day|daily/.test(l.kind) ? 86400 : /week/.test(l.kind) ? 604800 : /month/.test(l.kind) ? 2592000 : 0;
    return {id: l.kind, label: model || pretty(l.kind), utilization: l.percent, resets_at: resets, secs: secs};
  };
  const buckets = Array.isArray(u.limits) ? u.limits.map(limit).filter(x => x) : [];
  // 칸은 있는데 값이 비었다. 칸 자체가 없어진 것과 다르다.
  const idle = u.five_hour === null && !!week;
  return {ok:true, plan: planLabel, five_hour: five, five_idle: idle, seven_day: week, seven_day_opus: pick(u.seven_day_opus), seven_day_sonnet: pick(u.seven_day_sonnet), model_buckets: buckets};
} catch (e) { return {ok:false, reason:'exception', message: String(e)}; }"####;

const GEMINI_USAGE_JS: &str = r####"try {
  // 0) 실제 로그인 상태 확인: 구글 로그인 화면으로 튕겼으면 미로그인(재로그인 유도가 맞음).
  const host = location.host || '';
  const path = location.pathname || '';
  if (/accounts\.google\.com/.test(host) || /(^|\/)(signin|ServiceLogin|InteractiveLogin)/i.test(path)) {
    return {ok:false, reason:'not_logged_in', host: host};
  }
  const sleep = (ms) => new Promise(r => setTimeout(r, ms));
  const pctFrom = (el) => {
    if (!el) return null;
    const m = (el.textContent || '').match(/(\d+(?:\.\d+)?)\s*%/);
    return m ? parseFloat(m[1]) : null;
  };
  // 2026-11 개편: <li data-testid="current-usage"> / <li data-testid="weekly-usage">
  // (속성명이 data-test-id → data-testid로 바뀜). 옛 셀렉터는 호환용으로 뒤에 둔다.
  const curSels = ['[data-testid="current-usage"]', '[data-test-id=\"gxu-currently\"]', '.gxu-currently', '[data-test-id*=\"current\"]'];
  const wkSels  = ['[data-testid="weekly-usage"]', '[data-test-id=\"gxu-weekly\"]', '.gxu-weekly', '[data-test-id*=\"weekly\"]'];
  const firstMatch = (sels) => { for (const s of sels) { const el = document.querySelector(s); const v = pctFrom(el); if (v != null) return {v: v, el: el}; } return null; };
  // 리셋 문구 → ISO 시각. 화면은 절대 시각만 준다(로컬 시간대):
  //   ko "오후 11:18에 초기화" / "11월 3일 오후 5:18에 초기화"
  //   en "Resets at 11:18 PM" / "Resets Nov 3 at 5:18 PM"
  // 날짜가 없으면 오늘(이미 지났으면 내일), 날짜가 있으면 올해(이미 지났으면 내년).
  const RESET_KW = /(초기화|재설정|reset|リセット|重置|重設)/i;
  const MONTHS = {jan:1,feb:2,mar:3,apr:4,may:5,jun:6,jul:7,aug:8,sep:9,oct:10,nov:11,dec:12};
  const parseReset = (txt) => {
    const t = txt.match(/(\d{1,2})[:：](\d{2})/);
    if (!t) return null;
    let h = parseInt(t[1], 10); const mi = parseInt(t[2], 10);
    if (/(오후|PM|p\.m\.|午後|下午)/i.test(txt) && h < 12) h += 12;
    else if (/(오전|AM|a\.m\.|午前|上午)/i.test(txt) && h === 12) h = 0;
    let mo = null, d = null, m;
    if ((m = txt.match(/(\d{1,2})\s*[월月]\s*(\d{1,2})\s*[일日]/))) { mo = +m[1]; d = +m[2]; }
    else if ((m = txt.match(/\b(jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec)[a-z]*\.?\s+(\d{1,2})\b/i))) { mo = MONTHS[m[1].toLowerCase()]; d = +m[2]; }
    else if ((m = txt.match(/\b(\d{1,2})\s+(jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec)[a-z]*/i))) { mo = MONTHS[m[2].toLowerCase()]; d = +m[1]; }
    const now = new Date();
    let at;
    if (mo != null) {
      at = new Date(now.getFullYear(), mo - 1, d, h, mi);
      if (at.getTime() < now.getTime() - 86400000) at.setFullYear(at.getFullYear() + 1);
    } else {
      at = new Date(now.getFullYear(), now.getMonth(), now.getDate(), h, mi);
      if (/(내일|tomorrow|明日)/i.test(txt) || at.getTime() < now.getTime() - 60000) at.setDate(at.getDate() + 1);
    }
    return isNaN(at.getTime()) ? null : at.toISOString();
  };
  const resetIn = (el) => {
    if (!el) return null;
    for (const n of el.querySelectorAll('*')) {
      if (n.children.length > 0) continue;
      const txt = (n.textContent || '').trim();
      if (RESET_KW.test(txt)) { const iso = parseReset(txt); if (iso) return iso; }
    }
    return null;
  };
  // 1) 클라이언트 렌더 대기: 셀렉터가 나타날 때까지 최대 ~6초 폴링.
  let cur = null, wk = null, curReset = null, wkReset = null;
  for (let i = 0; i < 12; i++) {
    if (cur == null) { const r = firstMatch(curSels); if (r) { cur = r.v; curReset = resetIn(r.el); } }
    if (wk == null)  { const r = firstMatch(wkSels);  if (r) { wk = r.v;  wkReset = resetIn(r.el); } }
    if (cur != null && wk != null) break;
    await sleep(500);
  }
  // 2) 셀렉터 실패 시: 무엇의 %인지 분명한 것만 받는다(저장용량 같은 다른 %, "남음", 뒤바뀐 순서를 틀리게 읽지 않게).
  if (cur == null && wk == null) {
    // % 하나만 든 가장 큰 덩어리의 글을 보고 어느 기간인지, 사용인지 남음인지 분명할 때만 받는다.
    const PCT = /(\d+(?:\.\d+)?)\s*%/g, CUR = /(current|5[- ]?hour|현재|5시간)/i, WK = /(weekly|주간|7일)/i, LEFT = /(remaining|left|남은|남음|残)/i, USED = /(used|사용)/i;
    const c = [], w = [];
    for (const n of document.querySelectorAll('body *')) {
      if (n.children.length || !(n.textContent || '').match(PCT)) continue;
      let e = n; while (e.parentElement && e.parentElement !== document.body && (e.parentElement.textContent.match(PCT) || []).length === 1) e = e.parentElement;
      const t = e.textContent, isC = CUR.test(t), isW = WK.test(t), left = LEFT.test(t), used = USED.test(t);
      if (isC === isW || left === used) continue;
      const v = parseFloat(t.match(/(\d+(?:\.\d+)?)\s*%/)[1]);
      (isC ? c : w).push([left ? 100 - v : v, e]);
    }
    if (c.length === 1) { cur = c[0][0]; curReset = resetIn(c[0][1]); }
    if (w.length === 1) { wk = w[0][0]; wkReset = resetIn(w[0][1]); }
  }
  // 3) 그래도 못 찾으면 두 경우를 갈라야 한다.
  //    (a) 로그아웃: /usage가 서버 리다이렉트 없이 빈 셸을 주므로 호스트로는 못 가린다.
  //        대신 구글바의 'Sign in'(ServiceLogin) 링크가 로그아웃 상태에서만 나온다.
  //        %를 읽는 데 성공했으면 여기까지 오지 않으므로 오탐 위험이 없다.
  //    (b) 로그인은 됐는데 화면을 못 읽음 → '읽기 실패'(재로그인 요구 아님).
  if (cur == null && wk == null) {
    if (document.querySelector('a[href*="ServiceLogin"], a[href*="accounts.google.com/signin"]')) {
      return {ok:false, reason:'not_logged_in', host: host};
    }
    const snippet = (document.body ? (document.body.innerText || '') : '').slice(0, 200).replace(/\s+/g, ' ').trim();
    return {ok:false, reason:'parse_failed', host: host, snippet: snippet};
  }
  const pick = (p, r) => (p == null) ? null : {utilization: p, resets_at: r};
  return {ok:true, five_hour: pick(cur, curReset), seven_day: pick(wk, wkReset)};
} catch (e) { return {ok:false, reason:'exception', message: String(e)}; }"####;

const CODEX_USAGE_JS: &str = r####"try {
  // 1) 액세스 토큰: 로그인된 세션에서 발급받는다 (미로그인 시 accessToken 없음).
  let token = null;
  try {
    const sessRes = await fetch('https://chatgpt.com/api/auth/session', {headers:{'Accept':'application/json'}, credentials:'include'});
    if (sessRes.status === 401 || sessRes.status === 403) return {ok:false, reason:'not_logged_in', status: sessRes.status};
    if (sessRes.status === 200) { const s = await sessRes.json(); token = (s && s.accessToken) || null; }
  } catch (e) {}
  // 2) 계정 ID (팀 워크스페이스 구분용 헤더, 실패해도 진행) + 구독 플랜(best-effort).
  let accountId = null;
  let plan = null;
  if (token) {
    try {
      const accRes = await fetch('https://chatgpt.com/backend-api/accounts/check/v4-2023-04-27', {headers:{'Authorization':'Bearer '+token,'Accept':'application/json'}, credentials:'include'});
      if (accRes.status === 200) {
        const acc = await accRes.json();
        const entries = (acc && acc.accounts) ? Object.values(acc.accounts) : [];
        const pick = entries.find(a => a && a.account && a.account.is_default) || entries[0];
        accountId = (pick && pick.account && (pick.account.account_id || pick.account.id)) || null;
        const pt = pick && pick.account && (pick.account.plan_type || pick.account.plan || (pick.account.entitlement && pick.account.entitlement.subscription_plan));
        if (typeof pt === 'string' && pt) {
          const m = {plus:'Plus', pro:'Pro', team:'Team', free:'Free', enterprise:'Enterprise', business:'Business'};
          const key = pt.replace(/^chatgpt[-_]?/,'').replace(/[-_].*$/,'').toLowerCase();
          plan = m[key] || pt;
        }
      }
    } catch (e) {}
  }
  // 3) 사용량 조회 (Codex 대시보드와 동일한 내부 엔드포인트). 토큰 없으면 쿠키만으로 시도.
  const headers = {'Accept':'application/json'};
  if (token) headers['Authorization'] = 'Bearer ' + token;
  if (accountId) headers['ChatGPT-Account-ID'] = accountId;
  const uRes = await fetch('https://chatgpt.com/backend-api/wham/usage', {headers, credentials:'include'});
  if (uRes.status === 401 || uRes.status === 403) return {ok:false, reason:'not_logged_in', status: uRes.status};
  if (uRes.status !== 200) return {ok:false, reason:'usage_failed', status: uRes.status};
  const u = await uRes.json();
  const rl = (u && (u.rate_limit || u.rate_limits)) || null;
  if (!rl) return {ok:false, reason:'no_data'};
  // 필드명 변형을 흡수하는 헬퍼들.
  const num = (v) => (typeof v === 'number' && isFinite(v)) ? v : null;
  const iso = (w) => {
    const after = num(w.reset_after_seconds) ?? num(w.resets_in_seconds);
    if (after != null) return new Date(Date.now() + after*1000).toISOString();
    const at = (w.reset_at != null) ? w.reset_at : w.resets_at;
    if (typeof at === 'number' && isFinite(at)) return new Date(at > 1e12 ? at : at*1000).toISOString();
    if (typeof at === 'string' && at) return at;
    return null;
  };
  const win = (w) => {
    if (!w) return null;
    const used = num(w.used_percent) ?? num(w.usage_percent) ?? num(w.utilization);
    if (used == null) return null;
    return {utilization: used, resets_at: iso(w), secs: winSecs(w)};
  };
  // 창 길이(limit_window_seconds/window_minutes)로 5시간/주간을 가른다. 없으면 primary=5시간, secondary=주간으로 본다.
  const winSecs = (w) => num(w.limit_window_seconds) ?? (num(w.window_minutes) != null ? w.window_minutes * 60 : null);
  const isFive = (v, dflt5h) => v.secs != null ? v.secs <= 6 * 3600 : dflt5h;
  const bucket = (v, id, label, dflt5h) => ({...v, five_hour: isFive(v, dflt5h), label: label, ...(id ? {id: id} : {})});
  const main = [[win(rl.primary_window || rl.primary), true], [win(rl.secondary_window || rl.secondary), false]].filter(x => x[0]);
  if (!main.length) return {ok:false, reason:'no_data'};
  // 기본 한도의 자리는 차례가 아니라 창 길이로 정한다. 긴 것이 둘이면 짧은 쪽이 주간 자리, 나머지는 따로 한 줄.
  if (main.length === 2 && main[0][0].secs != null && main[1][0].secs != null && main[0][0].secs > main[1][0].secs) main.reverse();
  let five = null, week = null;
  const buckets = [];
  main.forEach(([v, d]) => {
    if (isFive(v, d)) { if (!five) five = v; else buckets.push(bucket(v, 'codex', 'Codex', d)); }
    else { if (!week) week = v; else buckets.push(bucket(v, 'codex', 'Codex', d)); }
  });
  // 세부 한도(코드 리뷰·모델별 추가 한도).
  const addLimit = (id, label, r) => {
    if (!label || !r) return;
    [[r.primary_window || r.primary, true], [r.secondary_window || r.secondary, false]].forEach(([w, dflt5h]) => {
      const v = win(w);
      if (v) buckets.push(bucket(v, id, label, dflt5h));
    });
  };
  addLimit(null, 'Code Review', u.code_review_rate_limit || u.code_review_rate_limits);
  const pretty = (x) => String(x).replace(/[_-]+/g, ' ').replace(/\b\w/g, c => c.toUpperCase());
  const extra = u.additional_rate_limits || u.additional_rate_limit || [];
  (Array.isArray(extra) ? extra : []).forEach(a => {
    if (!a) return;
    const name = a.limit_name || (a.metered_feature ? pretty(a.metered_feature) : null) || a.limit_id;
    addLimit(a.limit_id || a.metered_feature || null, name, a.rate_limit || a.rate_limits || a);
  });
  return {ok:true, plan: plan, five_hour: five, seven_day: week, model_buckets: buckets,
          keys: Object.keys(u)};
} catch (e) { return {ok:false, reason:'exception', message: String(e)}; }"####;


const MUSE_USAGE_JS: &str = r####"try {
  // 설정 창이 쓰는 서버 동작(fetchSubscriptionAction)을 부른다. 동작 번호는 배포 때마다 바뀌어 화면 스크립트에서 찾고, 통한 번호를 기억한다.
  const SAVED = 'um.action', out = (t) => /"kind":"loggedOut"/.test(t.replace(/\\+"/g, '"'));
  const gone = {ok:false, reason:'not_logged_in'};
  if (location.host !== 'muse.ai') return gone;
  // 로그인 창에서는 그려진 화면만 보고 로그인 전임을 안다.
  if (document.scripts.length && out(document.documentElement.innerHTML)) return gone;
  const ask = (id) => fetch('https://muse.ai/', {method:'POST', credentials:'include', redirect:'manual',
    headers:{'Accept':'text/x-component', 'Next-Action': id, 'Content-Type':'text/plain;charset=UTF-8'}, body: JSON.stringify([{includeAgreement: true}])});
  const signedOut = (r) => r.type === 'opaqueredirect' || r.status === 401 || r.status === 403;
  let id = null, r = null;
  try { id = localStorage.getItem(SAVED); } catch (e) {}
  if (id) { r = await ask(id); if (signedOut(r)) return gone; }
  if (!r || [400, 404, 409].includes(r.status)) {
    const page = await fetch('https://muse.ai/', {credentials:'include', redirect:'manual', headers:{'Accept':'text/html'}});
    if (signedOut(page)) return gone;
    if (page.status !== 200) return {ok:false, reason:'usage_failed', status: page.status};
    const html = await page.text();
    if (out(html)) return gone;
    const files = [...new Set(html.match(/static\/(?:immutable\/)?chunks\/[\w~.-]+\.js/g) || [])];
    id = null;
    for (let i = 0; i < files.length && !id; i += 16) {
      const texts = await Promise.all(files.slice(i, i + 16).map(f => fetch('https://muse.ai/_next/' + f).then(x => x.ok ? x.text() : '').catch(() => '')));
      for (const t of texts) { const m = /"([0-9a-f]{40,})",[^"]{0,200}"fetchSubscriptionAction"/.exec(t); if (m) { id = m[1]; break; } }
    }
    if (!id) return {ok:false, reason:'no_action'};
    r = await ask(id);
    if (signedOut(r)) return gone;
  }
  if (r.status !== 200) return {ok:false, reason:'usage_failed', status: r.status};
  // 답은 `1:{...}` 줄들이고, success가 있는 줄이 구독이다.
  let sub = null;
  for (const line of (await r.text()).split('\n')) {
    const m = /^[0-9a-f]+:(\{.*\})\s*$/.exec(line);
    if (m) { try { const o = JSON.parse(m[1]); if (o.success === true) sub = o.subscription; } catch (e) {} }
  }
  const u = sub && sub.usage;
  if (!u || typeof u.percentUsed !== 'number') return {ok:false, reason:'no_data'};
  try { localStorage.setItem(SAVED, id); } catch (e) {}
  const plan = sub.tier && typeof sub.tier.name === 'string' ? sub.tier.name.replace(/^Muse\s+/, '') : null;
  return {ok:true, plan: plan, five_hour: null, keys: Object.keys(sub),
    seven_day: {utilization: u.percentUsed, secs: 604800, resets_at: typeof u.resetsAt === 'number' ? new Date(u.resetsAt * 1000).toISOString() : null}};
} catch (e) { return {ok:false, reason:'exception', message: String(e)}; }"####;

const KIMI_USAGE_JS: &str = r####"try {
  const gone = {ok:false, reason:'not_logged_in'};
  const sleep = (ms) => new Promise(r => setTimeout(r, ms));
  // 만료된 토큰이면 사이트가 새로 받을 때까지 잠깐 기다린다. 끝까지 안 바뀌면 parse_failed로 두어 다음 회차에 다시 읽는다.
  let token = null;
  for (let i = 0; i < 12; i++) {
    const t = localStorage.getItem('access_token');
    if (!t) return gone;
    let exp = 0;
    try { exp = JSON.parse(atob(t.split('.')[1].replace(/-/g, '+').replace(/_/g, '/'))).exp; } catch (e) {}
    if (exp * 1000 > Date.now() + 5000) { token = t; break; }
    await sleep(500);
  }
  if (!token) return {ok:false, reason:'parse_failed'};
  const ask = (name) => fetch('https://www.kimi.ai/apiv2/kimi.gateway.membership.v2.MembershipService/' + name, {method:'POST', credentials:'include',
    headers:{'Content-Type':'application/json', 'connect-protocol-version':'1', 'Authorization':'Bearer ' + token}, body:'{}'});
  const [res, subRes] = await Promise.all([ask('GetSubscriptionStats'), ask('GetSubscription').catch(() => null)]);
  if (res.status === 401 || res.status === 403) return {...gone, status: res.status};
  if (res.status !== 200) return {ok:false, reason:'usage_failed', status: res.status};
  const d = await res.json(), b = d.subscriptionBalance;
  let sub = null;
  try { sub = subRes && subRes.status === 200 ? (await subRes.json()).subscription : null; } catch (e) {}
  const num = (v) => (typeof v === 'number' && isFinite(v) && v >= 0) ? v : null;
  const pct = (v) => Math.min(100, v * 100);
  // 총사용량은 달마다 초기화된다.
  const total = b && num(b.amountUsedRatio) != null ? {utilization: pct(b.amountUsedRatio), secs: 2592000, resets_at: b.expireTime || null} : null;
  // Kimi Code의 7일 한도는 유료 플랜에만 온다.
  const c = d.ratelimitCode7d, buckets = c && c.enabled !== false && num(c.ratio) != null
    ? [{id:'code', label:'Kimi Code', utilization: pct(c.ratio), secs: 604800, resets_at: c.resetTime || null}] : [];
  if (!total && !buckets.length) return {ok:false, reason:'no_data'};
  return {ok:true, plan: (sub && sub.goods && sub.goods.title) || null, five_hour: null, seven_day: total, model_buckets: buckets, keys: Object.keys(d)};
} catch (e) { return {ok:false, reason:'exception', message: String(e)}; }"####;

const GROK_USAGE_JS: &str = r####"try {
  // Grok 소비자 웹(grok.com)의 질의 한도. 공식 문서가 없어 커뮤니티에서 확인된 엔드포인트만 쓴다.
  // 응답 예: {windowSizeSeconds:7200, remainingQueries:24, totalQueries:25, waitTimeSeconds?:..., remainingTokens?, totalTokens?}
  const num = (v) => (typeof v === 'number' && isFinite(v)) ? v : null;
  const rid = () => (self.crypto && crypto.randomUUID) ? crypto.randomUUID() : (Date.now() + '-' + Math.random());
  const ask = async (model) => {
    const r = await fetch('https://grok.com/rest/rate-limits', {method:'POST', credentials:'include',
      headers:{'Content-Type':'application/json', 'Accept':'application/json', 'x-xai-request-id': rid()},
      body: JSON.stringify({requestKind:'DEFAULT', modelName: model})});
    let body = null;
    try { body = await r.json(); } catch (e) {}
    return {status: r.status, body: body};
  };
  // 남은/전체 쌍을 사용률(%)로. 질의·토큰이 다 있으면 더 많이 쓴 쪽.
  const util = (o) => {
    if (!o || typeof o !== 'object') return null;
    let best = null;
    for (const [rem, tot] of [['remainingQueries', 'totalQueries'], ['remainingTokens', 'totalTokens']]) {
      const a = num(o[rem]), b = num(o[tot]);
      if (a != null && b != null && b > 0) {
        const u = Math.min(100, Math.max(0, (1 - a / b) * 100));
        if (best == null || u > best) best = u;
      }
    }
    return best;
  };
  // 쓸 수 있는 방식의 목록. 로그인하지 않아도 오므로 로그인 여부는 한도 조회로 가린다. 못 받으면 마지막 목록을 쓴다.
  const SAVED = 'um.modes';
  let modes = null;
  try {
    const r = await fetch('https://grok.com/rest/modes', {method:'POST', credentials:'include',
      headers:{'Content-Type':'application/json', 'Accept':'application/json'}, body: JSON.stringify({locale: 'en'})});
    const d = r.status === 200 ? await r.json() : null;
    if (d && Array.isArray(d.modes)) {
      modes = d.modes.filter(m => m && typeof m.id === 'string' && m.id && m.availability && 'available' in m.availability)
        .map(m => ({id: m.id, title: (typeof m.title === 'string' && m.title) || m.id}));
    }
  } catch (e) {}
  if (modes && modes.length) { try { localStorage.setItem(SAVED, JSON.stringify(modes)); } catch (e) {} }
  else {
    try { const old = JSON.parse(localStorage.getItem(SAVED)); if (Array.isArray(old) && old.length) modes = old; } catch (e) {}
    if (!modes || !modes.length) modes = [{id: 'fast', title: 'Fast'}];
  }
  let keys = null, lastStatus = 0, auth = 0;
  const read = async (m) => {
    let res;
    try { res = await ask(m.id); } catch (e) { return null; }
    lastStatus = res.status;
    if (res.status === 401 || res.status === 403) { auth = res.status; return null; }
    if (res.status !== 200 || !res.body || typeof res.body !== 'object') return null;
    const b = res.body;
    if (!keys) keys = Object.keys(b);
    let u = util(b);
    // 하위 객체(노력 단계별 한도 등)가 있으면 가장 많이 쓴 값을 쓴다.
    for (const v of Object.values(b)) { const x = util(v); if (x != null && (u == null || x > u)) u = x; }
    if (u == null) return null;
    const wait = num(b.waitTimeSeconds), secs = num(b.windowSizeSeconds);
    return {id: m.id, label: m.title, utilization: u, secs: secs, five_hour: !(secs != null && secs > 6 * 3600),
            resets_at: (wait != null && wait > 0) ? new Date(Date.now() + wait * 1000).toISOString() : null};
  };
  // Grok Build의 7일 한도(gRPC-web). 설정(1) 안에서 사용률=1, 기간=8{종류=1(2가 주간), 시작=2, 끝=3}.
  // 쓰지 않은 동안에는 사용률 칸을 빼고 보내므로, 지금이 그 기간 안일 때만 0%로 본다.
  const build = async (m) => {
    try {
      const r = await fetch('https://grok.com/grok_api_v2.GrokBuildBilling/GetGrokCreditsConfig', {method:'POST', credentials:'include',
        headers:{'Content-Type':'application/grpc-web+proto', 'x-grpc-web':'1'}, body: new Uint8Array([0, 0, 0, 0, 2, 8, 0])});
      if (r.status !== 200) return null;
      const b = new Uint8Array(await r.arrayBuffer());
      if (b.length < 5 || b[0] !== 0) return null;
      const fields = (d) => {
        const out = []; let i = 0;
        const int = () => { let n = 0, s = 1; for (;;) { if (i >= d.length) throw 0; const c = d[i++]; n += (c & 127) * s; s *= 128; if (c < 128) return n; } };
        while (i < d.length) {
          const k = int(), w = k % 8, n = (k - w) / 8;
          if (w === 0) { out.push([n, w, int()]); continue; }
          const len = w === 2 ? int() : w === 5 ? 4 : w === 1 ? 8 : -1;
          if (len < 0 || i + len > d.length) throw 0;
          out.push([n, w, d.slice(i, i + len)]); i += len;
        }
        return out;
      };
      const sub = (f, n) => { const x = f.find(x => x[0] === n && x[1] === 2); return x ? fields(x[2]) : []; };
      const val = (f, n) => { const x = f.find(x => x[0] === n && x[1] === 0); return x ? x[2] : null; };
      const conf = sub(fields(b.slice(5, 5 + new DataView(b.buffer).getUint32(1))), 1);
      const period = sub(conf, 8), start = val(sub(period, 2), 1), end = val(sub(period, 3), 1), now = Date.now() / 1000;
      if (start == null || end == null || !(start <= now && now < end)) return null;
      const reals = conf.filter(x => x[1] === 5 || x[1] === 1);
      if (reals.some(x => x[0] !== 1)) return null;
      const d = reals.length ? new DataView(reals[0][2].buffer) : null;
      const used = d ? (reals[0][1] === 5 ? d.getFloat32(0, true) : d.getFloat64(0, true)) : 0;
      if (!(used >= 0)) return null;
      return {id: m.id, label: m.title, utilization: Math.min(100, used), secs: end - start, five_hour: false, resets_at: new Date(end * 1000).toISOString()};
    } catch (e) { return null; }
  };
  const buckets = (await Promise.all(modes.map(m => m.id === 'build' ? build(m) : read(m)))).filter(x => x);
  if (!buckets.length) return auth ? {ok:false, reason:'not_logged_in', status: auth} : {ok:false, reason: lastStatus === 200 ? 'no_data' : 'usage_failed', status: lastStatus};
  return {ok:true, five_hour: null, seven_day: null, model_buckets: buckets, keys: keys};
} catch (e) { return {ok:false, reason:'exception', message: String(e)}; }"####;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 계정_조회와_grok_스크립트() {
        assert_eq!(for_account("grok-2"), Some(&GROK));
        assert_eq!(for_account("claude-3"), Some(&CLAUDE));
        assert!(spec("claude-2").is_none());
        assert!(for_account("grok-1").is_none());
        assert!(GROK.usage_js.contains("rest/rate-limits"));
        assert!(GROK.usage_js.contains("requestKind"));
        assert!(!GROK.usage_js.contains(r"\\"));
        assert!(CLAUDE.direct_fetch && CODEX.direct_fetch);
        assert!(!GEMINI.direct_fetch && !GROK.direct_fetch);
    }

    #[test]
    fn order_and_lookup() {
        let ids: Vec<_> = ALL.iter().map(|s| s.id).collect();
        assert_eq!(ids, ["claude", "gemini", "codex", "grok", "muse", "kimi"]);
        assert_eq!(spec("codex").unwrap().name, "Codex");
        assert!(spec("nope").is_none());
    }

    #[test]
    fn login_url_fallback() {
        assert_eq!(CLAUDE.effective_login_url(), "https://claude.ai/");
        assert!(GEMINI.effective_login_url().starts_with("https://accounts.google.com/ServiceLogin"));
        assert!(GEMINI.needs_rendered_dom && GEMINI.reload_before_fetch);
        assert!(!CLAUDE.needs_rendered_dom && !CODEX.needs_rendered_dom);
    }

    #[test]
    fn claude_js_markers() {
        let js = CLAUDE.usage_js;
        assert!(js.starts_with("try {\n  const orgsRes"));
        assert!(js.contains("'https://claude.ai/api/organizations'"));
        assert!(js.contains("max_20x") && js.contains("weekly_scoped"));
        assert!(js.contains("replace(/^default_claude_/,'')"));
        assert!(js.ends_with("catch (e) { return {ok:false, reason:'exception', message: String(e)}; }"));
    }

    #[test]
    fn gemini_js_markers_and_unescaping() {
        let js = GEMINI.usage_js;
        // Swift `\\` 는 JS에서 역슬래시 하나다.
        assert!(js.contains(r"/accounts\.google\.com/.test(host)"));
        assert!(js.contains(r"/(\d+(?:\.\d+)?)\s*%/"));
        assert!(!js.contains(r"\\"));
        // Swift `\"` 는 `"` 가 되므로 JS 문자열 안에 이스케이프 없는 따옴표가 온다.
        assert!(js.contains("'[data-test-id=\\\"gxu-currently\\\"]'"));
        assert!(js.contains(r#"[data-testid="current-usage"]"#));
        assert!(js.contains("reason:'parse_failed'"));
    }

    #[test]
    fn codex_js_markers() {
        let js = CODEX.usage_js;
        assert!(js.contains("backend-api/wham/usage"));
        assert!(js.contains("accounts/check/v4-2023-04-27"));
        assert!(js.contains("'ChatGPT-Account-ID'"));
        assert!(js.contains("secs <= 6 * 3600"));
        assert!(js.contains(r"replace(/\b\w/g, c => c.toUpperCase())"));
        assert!(!js.contains(r"\\"));
    }
}
