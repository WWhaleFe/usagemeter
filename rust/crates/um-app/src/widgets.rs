//! 맥 위젯(WidgetKit)에 보일 자료를 `widget.json`으로 내보낸다. 위젯은 `widgets/`의 Swift 확장이 그린다.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use chrono::Utc;
use serde_json::{Value, json};
use tauri::AppHandle;
use um_core::settings::BarFillMode;
use um_render::slime::ai_color;

use crate::state::AppState;

/// 자료를 살피는 간격과, 위젯에 새로 그리라고 알리는 가장 짧은 간격. macOS가 하루에 받아 주는 횟수가 정해져 있다.
const EVERY: Duration = Duration::from_secs(60);
const RELOAD_GAP: Duration = Duration::from_secs(600);

/// 위젯을 다시 그리게 하는 도우미. 위젯을 함께 묶은 앱에만 있다.
fn helper() -> Option<PathBuf> {
    let p = std::env::current_exe().ok()?.with_file_name("usagemeter-widgets");
    p.exists().then_some(p)
}

pub fn init(app: &AppHandle) {
    let helper = helper();
    if helper.is_none() && std::env::var_os("UM_WIDGET_JSON").is_none() { return; }
    let app = app.clone();
    std::thread::spawn(move || {
        let (mut shown, mut at) = (Value::Null, None::<Instant>);
        std::thread::sleep(Duration::from_secs(4));
        loop {
            let (path, data) = {
                let st = crate::shared(&app);
                let st = st.lock().unwrap();
                (st.dir.join("widget.json"), export(&app, &st))
            };
            // 위젯이 반쯤 쓴 파일을 읽지 않게 다른 이름으로 쓰고 바꾼다.
            let tmp = path.with_extension("json.tmp");
            if let Err(e) = std::fs::write(&tmp, data.to_string()).and_then(|_| std::fs::rename(&tmp, &path)) {
                tracing::warn!("위젯 자료 저장 실패: {e}");
            }
            let look = seen(&data);
            if look != shown && at.is_none_or(|t| t.elapsed() >= RELOAD_GAP) && let Some(h) = &helper {
                match std::process::Command::new(h).status() {
                    Ok(s) if s.success() => (shown, at) = (look, Some(Instant::now())),
                    r => tracing::warn!("위젯 새로 그리기 실패: {r:?}"),
                }
            }
            std::thread::sleep(EVERY);
        }
    });
}

/// 바뀌면 위젯을 다시 그려야 하는 값. 시각과 추이처럼 늘 조금씩 바뀌는 것은 뺀다.
fn seen(data: &Value) -> Value {
    let mut v = data.clone();
    v["at"] = Value::Null;
    if let Some(ais) = v["ais"].as_array_mut() {
        for a in ais { a["trend"] = Value::Null; a["pace"] = Value::Null; }
    }
    v
}

fn export(app: &AppHandle, st: &AppState) -> Value {
    let d = crate::slime_data::everything(app, st);
    let now = Utc::now().timestamp();
    let since = now - st.slime.chart_h as i64 * 3600;
    let bars = |b: &um_render::slime::DayBars| b.days.iter().map(|(d, v, t)| json!({ "day": d, "value": round(*v, 1), "text": t })).collect::<Vec<_>>();
    let ais: Vec<Value> = d.ais.iter().map(|a| {
        let limit = |l: &um_render::slime::Limit, kind: &str| json!({ "kind": kind, "label": l.label, "used": l.used.round(), "resetAt": l.reset_at, "window": l.window });
        let limits: Vec<Value> = a.five.iter().map(|l| limit(l, "five")).chain(a.weekly.iter().map(|l| limit(l, "weekly"))).chain(a.extra.iter().map(|l| limit(l, "extra"))).collect();
        let c = ai_color(a, &st.slime).map(|v| (v * 255.0).round() as u8);
        json!({
            "id": a.id, "name": a.name, "color": format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]), "failed": a.failed, "limits": limits,
            "trend": d.trends.iter().find(|t| t.ai == a.id).map(|t| t.points.iter().map(|(x, y)| [since as f64 + (x * (now - since) as f64).round(), round(*y, 1)]).collect::<Vec<_>>()).unwrap_or_default(),
            "days": d.days.iter().find(|x| x.0 == a.id).map(|x| bars(&x.1)).unwrap_or_default(),
            "heat": d.heat.iter().find(|x| x.0 == a.id).map(|x| x.1.rows.iter().map(|r| r.1.map(|v| round(v, 2)).to_vec()).collect::<Vec<_>>()).unwrap_or_default(),
            "pace": d.pace.iter().find(|x| x.0 == a.id).map(|x| x.1.value.0.clone()),
        })
    }).collect();
    json!({
        "at": now, "lang": st.main.language, "remaining": st.main.bar_fill_mode == BarFillMode::Remaining, "main": d.main, "hours": st.slime.chart_h, "since": since,
        "warn": st.slime.warn, "w75": st.slime.w75, "w90": st.slime.w90, "ais": ais,
        "tokens": d.token_days.as_ref().map(bars), "models": d.models.as_ref().map(|m| m.iter().map(|m| json!({ "name": m.name, "share": round(m.share, 3), "text": m.text })).collect::<Vec<_>>()),
    })
}

fn round(v: f64, digits: i32) -> f64 {
    let k = 10f64.powi(digits);
    (v * k).round() / k
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 시각과_추이만_바뀌면_다시_그리지_않는다() {
        let v = |at: i64, used: i64| json!({ "at": at, "ais": [{ "trend": [[at, 1]], "pace": at.to_string(), "limits": [{ "used": used }] }] });
        assert_eq!(seen(&v(1, 40)), seen(&v(2, 40)));
        assert_ne!(seen(&v(1, 40)), seen(&v(1, 41)));
    }
}
