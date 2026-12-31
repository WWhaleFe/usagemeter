//! 모니터 식별 표시와 패널 바탕 그리기(투명 배경 RGBA 픽스맵).
//! 흐린 배경(NSVisualEffectView/Acrylic)은 OS가 그리므로 여기서는 글자·도형만 얹는다.
//! 좌표·크기는 pt, 픽스맵은 `scale`배 픽셀. 크기 반환값(pt)으로 플랫폼 창 크기를 정한다.

use tiny_skia::{FillRule, Paint, Path, PathBuilder, Pixmap, Transform};
use um_core::types::Rgba;

use crate::text::{self, Span};

/// 글자 굵기(CSS 값). 시스템 글꼴 semibold/bold.
const W_SEMIBOLD: u16 = 600;
const W_BOLD: u16 = 700;

/// 라이트/다크에 따른 글자색(macOS `.primary`/`.secondary`에 가깝게).
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub dark: bool,
}

impl Theme {
    pub fn primary(self) -> Rgba {
        if self.dark { [1.0, 1.0, 1.0, 0.92] } else { [0.0, 0.0, 0.0, 0.88] }
    }
    pub fn secondary(self) -> Rgba {
        if self.dark { [1.0, 1.0, 1.0, 0.55] } else { [0.0, 0.0, 0.0, 0.5] }
    }
}

/// 그려진 결과: 픽스맵(premultiplied RGBA, 배경 투명) + pt 크기.
pub struct Rendered {
    pub pixmap: Pixmap,
    pub width: f32,
    pub height: f32,
}

fn paint(c: Rgba) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(tiny_skia::Color::from_rgba(c[0] as f32, c[1] as f32, c[2] as f32, c[3] as f32).unwrap_or(tiny_skia::Color::BLACK));
    p.anti_alias = true;
    p
}

/// pt 크기에 맞는 투명 픽스맵(최소 1x1).
fn canvas(w: f32, h: f32, scale: f32) -> Pixmap {
    let pw = ((w * scale).ceil() as u32).max(1);
    let ph = ((h * scale).ceil() as u32).max(1);
    Pixmap::new(pw, ph).expect("픽스맵 크기")
}

fn rrect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    let r = r.min(w / 2.0).min(h / 2.0);
    let k = r * 0.552_284_7;
    let mut b = PathBuilder::new();
    b.move_to(x + r, y);
    b.line_to(x + w - r, y);
    b.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
    b.line_to(x + w, y + h - r);
    b.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
    b.line_to(x + r, y + h);
    b.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
    b.line_to(x, y + r);
    b.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    b.close();
    b.finish()
}

#[allow(clippy::too_many_arguments)]
pub fn fill_rrect(pm: &mut Pixmap, s: f32, x: f32, y: f32, w: f32, h: f32, r: f32, c: Rgba) {
    if let Some(p) = rrect(x, y, w, h, r) {
        pm.fill_path(&p, &paint(c), FillRule::Winding, Transform::from_scale(s, s), None);
    }
}

// ---- 모니터 식별 표시(설정 창 "식별하기") ----

/// 모니터 가운데에 잠깐 띄우는 큰 번호와 이름. 좌우 32·상하 20 여백.
pub fn render_identify(number: &str, name: &str, theme: Theme, scale: f32) -> Rendered {
    const PAD_X: f32 = 32.0;
    const PAD_Y: f32 = 20.0;
    const NUM: f32 = 72.0;
    const NAME: f32 = 18.0;
    let num = [Span { text: number, color: theme.primary() }];
    let nm = [Span { text: name, color: theme.secondary() }];
    let a = text::measure(&num, NUM, W_BOLD, None);
    let b = if name.is_empty() { text::TextSize { width: 0.0, height: 0.0 } } else { text::measure(&nm, NAME, W_SEMIBOLD, Some(560.0)) };
    let gap = if name.is_empty() { 0.0 } else { 4.0 };
    let w = a.width.max(b.width).max(96.0).ceil() + 2.0 * PAD_X;
    let h = (a.height + gap + b.height).ceil() + 2.0 * PAD_Y;
    let mut pm = canvas(w, h, scale);
    text::draw(&mut pm, (w - a.width) / 2.0, PAD_Y, &num, NUM, W_BOLD, scale, None);
    if !name.is_empty() {
        text::draw(&mut pm, (w - b.width) / 2.0, PAD_Y + a.height + gap, &nm, NAME, W_SEMIBOLD, scale, Some(560.0));
    }
    Rendered { pixmap: pm, width: w, height: h }
}

#[cfg(test)]
mod tests;

/// Windows의 레이어드 패널 배경. 가장자리의 얕은 음영과 둥근 반투명 바탕 위에 내용을 얹는다.
#[cfg(windows)]
pub fn with_background(mut r: Rendered, theme: Theme, scale: f32, corner: f32) -> Rendered {
    let mut pm = canvas(r.width, r.height, scale);
    fill_rrect(&mut pm, scale, 0.0, 0.0, r.width, r.height, corner, [0.0, 0.0, 0.0, 0.18]);
    let bg = if theme.dark { [0.12, 0.12, 0.14, 0.96] } else { [0.97, 0.97, 0.98, 0.96] };
    fill_rrect(&mut pm, scale, 1.0, 1.0, r.width - 2.0, r.height - 3.0, corner, bg);
    pm.draw_pixmap(0, 0, r.pixmap.as_ref(), &tiny_skia::PixmapPaint::default(), Transform::identity(), None);
    r.pixmap = pm;
    r
}
