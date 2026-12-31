//! 분석 창의 차트 색과 바탕. 상자에서 고른 색과 재질을 그대로 따른다.

use serde_json::{Value, json};
use um_core::slime::config::{DetailColor, Material, RingColor, SlimeConfig};
use um_render::border::provider_color;
use um_render::slime::Look;

use crate::analytics_ui::hex;
use crate::state::AppState;

type Rgba = [f64; 4];

/// 같은 색의 농도 단계. 모델이나 한도가 여섯을 넘으면 마지막 단계를 쓴다.
const STEPS: [f64; 6] = [0.0, 0.25, 0.42, 0.56, 0.67, 0.76];

fn parse(s: &str) -> Option<Rgba> {
    let n = u32::from_str_radix(s.strip_prefix('#')?.get(..6)?, 16).ok()?;
    Some([(n >> 16 & 255) as f64 / 255.0, (n >> 8 & 255) as f64 / 255.0, (n & 255) as f64 / 255.0, 1.0])
}
fn luma(c: Rgba) -> f64 { c[0] * 0.3 + c[1] * 0.59 + c[2] * 0.11 }
fn mix(c: Rgba, to: f64, t: f64) -> Rgba { [c[0] + (to - c[0]) * t, c[1] + (to - c[1]) * t, c[2] + (to - c[2]) * t, 1.0] }

/// 바탕에 묻히는 색(밝은 바탕의 흰색, 어두운 바탕의 검정)은 보일 만큼만 당긴다.
fn visible(c: Rgba, dark: bool) -> Rgba {
    let l = luma(c);
    if dark && l < 0.18 { mix(c, 1.0, 0.4) } else if !dark && l > 0.8 { mix(c, 0.0, ((l - 0.4) / l).min(0.75)) } else { c }
}
/// `n`번째 농도. 바탕과 반대쪽에 여유가 있으면 그쪽으로, 없으면 바탕 쪽으로 옅어진다.
pub fn shade(c: Rgba, n: usize, dark: bool) -> Rgba {
    let up = if dark { luma(c) < 0.6 } else { luma(c) < 0.35 };
    mix(c, if up { 1.0 } else { 0.0 }, STEPS[n.min(STEPS.len() - 1)] * if up { 1.0 } else { 0.8 })
}

/// 분석 창이 어두운가. 검은 상자는 늘 어둡고, 유리는 고른 밝기를 따른다.
pub fn dark(st: &AppState) -> bool { crate::panels::theme_back(st).0 != Look::Light }

pub struct Colors<'a> { st: &'a AppState, cfg: &'a SlimeConfig, dark: bool }

impl<'a> Colors<'a> {
    pub fn new(st: &'a AppState) -> Self { Self { st, cfg: &st.slime, dark: dark(st) } }

    /// AI 하나의 색. 한 가지 색으로 통일했으면 AI마다 그 색의 농도를 달리한다.
    pub fn ai(&self, id: &str) -> Rgba {
        let c = self.cfg;
        if c.main_color && c.ring_color == RingColor::Ai {
            let own = c.ai_colors.get(id).or_else(|| c.ai_colors.get(um_core::accounts::service_of(id)?));
            return visible(own.and_then(|s| parse(s)).unwrap_or_else(|| provider_color(&self.st.main, id)), self.dark);
        }
        let base = if c.main_color { parse(&c.color) } else { None }.unwrap_or([1.0; 4]);
        let n = self.st.main.provider_order.iter().position(|p| p == id).unwrap_or(0);
        shade(visible(base, self.dark), n, self.dark)
    }
    /// 한 AI의 `n`번째 한도 색. `own`은 설정에서 한도마다 따로 고른 색.
    pub fn item(&self, id: &str, n: usize, own: Rgba) -> Rgba {
        let c = self.cfg;
        match c.detail_color {
            DetailColor::Item if !c.item_colors.is_empty() => visible(parse(&c.item_colors[n % c.item_colors.len()]).unwrap_or(own), self.dark),
            DetailColor::Sub => visible(own, self.dark),
            _ => shade(self.ai(id), n, self.dark),
        }
    }
    /// 남은 비율이 적으면 상자와 같은 경고색.
    pub fn warn(&self, left: Option<f64>) -> Option<Rgba> {
        let used = 1.0 - left?;
        if !self.cfg.warn { None } else if used >= 0.9 { parse(&self.cfg.w90) } else if used >= 0.75 { parse(&self.cfg.w75) } else { None }
    }
}

/// `ui_state`에 싣는 값: 창 바탕, AI마다 농도 여섯 단계, 대표 색.
pub fn value(st: &AppState) -> Value {
    let c = Colors::new(st);
    let ais: serde_json::Map<String, Value> = st.main.provider_order.iter()
        .map(|id| (id.clone(), json!((0..STEPS.len()).map(|n| hex(shade(c.ai(id), n, c.dark))).collect::<Vec<_>>())))
        .collect();
    let mat = match st.slime.mat { Material::Solid => "solid", Material::Bar => "bar", Material::Glass => "glass" };
    json!({ "dark": c.dark, "mat": mat, "clear": st.slime.clear, "ai": ais, "accent": hex(c.ai(&crate::slime_data::main_id(st))) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 바탕에_묻히는_색은_없다() {
        for dark in [true, false] {
            for c in [[1.0; 4], [0.0, 0.0, 0.0, 1.0], [0.85, 0.47, 0.34, 1.0], [0.29, 0.51, 0.91, 1.0]] {
                let v = visible(c, dark);
                for n in 0..STEPS.len() {
                    let l = luma(shade(v, n, dark));
                    assert!(if dark { l > 0.17 } else { l < 0.85 }, "{dark} {c:?} {n} {l}");
                }
            }
        }
    }
}
