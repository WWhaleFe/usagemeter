//! 상자 한 틀을 픽셀로 합치기. Windows 레이어드 창은 완성된 그림만 받으므로, 맥에서 레이어가 하는 일
//! (윤곽 채우기, 내용 자르기, 투명도)을 여기서 한다. 화면 전체가 아니라 윤곽이 놓인 자리만 만든다.
//! 화면 주기마다 부르므로 윤곽은 한 번만 칠해 덮은 정도(0~255)를 얻고, 색과 항목은 그 값으로 바로 섞는다.

use tiny_skia::{FillRule, Mask, Path, PathBuilder, Transform};

/// 자리와 크기를 맞추는 눈금(px). 틀마다 창 크기가 달라지면 창과 그림을 새로 만들어야 해서 움직임이 끊긴다.
const GRID: f64 = 64.0;

/// 창에 바로 옮길 수 있는 그림(미리곱한 BGRA).
pub struct Image { px: Vec<[u8; 4]>, w: usize }

impl Image {
    pub fn from_rgba(rgba: &[u8], w: u32, h: u32) -> Option<Self> {
        if w == 0 || rgba.len() != w as usize * h as usize * 4 { return None; }
        Some(Self { px: rgba.as_chunks::<4>().0.iter().map(|p| [p[2], p[1], p[0], p[3]]).collect(), w: w as usize })
    }
}

/// 칠할 자리(화면 안 px)와 그 안의 윤곽.
pub struct Frame { pub x: i32, pub y: i32, pub w: u32, pub h: u32, path: Path }

/// 보일 내용. `items`는 (그림, x pt, y pt)를 아래부터. `catch`는 눈에 보이지 않을 만큼만 칠해 클릭을 받을 자리(pt).
pub struct Content<'a> { pub fill: [f64; 4], pub alpha: f64, pub items: &'a [(&'a Image, f64, f64)], pub catch: Option<[f64; 4]> }

/// `outline`은 화면 안 pt(왼쪽 위 원점), `view`는 화면 크기(px). 보일 것이 없으면 None.
pub fn frame(outline: &[Vec<(f64, f64)>], scale: f64, view: (f64, f64), catch: Option<[f64; 4]>) -> Option<Frame> {
    let lines = || outline.iter().filter(|l| l.len() > 2);
    let b = lines().flatten().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, p| [b[0].min(p.0), b[1].min(p.1), b[2].max(p.0), b[3].max(p.1)]);
    if b[0] > b[2] { return None; }
    let b = catch.map_or(b, |c| [b[0].min(c[0]), b[1].min(c[1]), b[2].max(c[2]), b[3].max(c[3])]).map(|v| v * scale);
    let (x, w) = span(b[0], b[2], view.0)?;
    let (y, h) = span(b[1], b[3], view.1)?;
    let mut path = PathBuilder::new();
    for line in lines() {
        for (i, (px, py)) in line.iter().enumerate() {
            let (px, py) = ((px * scale - x) as f32, (py * scale - y) as f32);
            if i == 0 { path.move_to(px, py) } else { path.line_to(px, py) }
        }
        path.close();
    }
    Some(Frame { x: x as i32, y: y as i32, w: w as u32, h: h as u32, path: path.finish()? })
}

/// 화면 안으로 자르고 눈금에 맞춘 (시작, 길이). 길이는 윤곽의 길이만 따르고 자리에는 흔들리지 않는다.
fn span(a: f64, b: f64, view: f64) -> Option<(f64, f64)> {
    let (a, b) = (a.floor().max(0.0), b.ceil().min(view));
    if b - a < 1.0 { return None; }
    let len = (((b - a) / GRID).ceil() * GRID + GRID).min(view.floor());
    Some((((a / GRID).floor() * GRID).min(view.floor() - len), len))
}

/// a * b / 255 반올림.
fn mul(a: u8, b: u8) -> u8 {
    let v = a as u32 * b as u32 + 128;
    ((v + (v >> 8)) >> 8) as u8
}

impl Frame {
    /// `out`(폭 x 높이, 미리곱한 BGRA)을 모두 새로 칠한다. `mask`는 틀마다 다시 쓰는 자리다.
    pub fn paint(&self, out: &mut [[u8; 4]], mask: &mut Option<Mask>, scale: f64, c: &Content<'_>) {
        if mask.as_ref().is_none_or(|m| (m.width(), m.height()) != (self.w, self.h)) { *mask = Mask::new(self.w, self.h); } else if let Some(m) = mask { m.data_mut().fill(0); }
        let Some(mask) = mask else { return };
        mask.fill_path(&self.path, FillRule::Winding, true, Transform::identity());
        let cover = mask.data();
        let (w, h) = (self.w as i32, self.h as i32);

        let [r, g, b, a] = c.fill.map(|v| v.clamp(0.0, 1.0));
        let base = [b * a, g * a, r * a, a].map(|v| (v * 255.0).round() as u8);
        let shades: [[u8; 4]; 256] = std::array::from_fn(|m| base.map(|v| mul(v, m as u8)));
        for (o, m) in out.iter_mut().zip(cover) { *o = shades[*m as usize]; }

        let alpha = (c.alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
        let at = |v: f64, o: i32| (v * scale).round() as i32 - o;
        for (img, x, y) in c.items.iter().filter(|_| alpha > 0) {
            // 픽셀 격자에 맞춰 글자가 번지지 않게 한다.
            let (x, y) = (at(*x, self.x), at(*y, self.y));
            let (from, to) = (x.max(0), (x + img.w as i32).min(w));
            if from >= to { continue; }
            for (row, line) in img.px.chunks_exact(img.w).enumerate() {
                let oy = y + row as i32;
                if !(0..h).contains(&oy) { continue; }
                let range = (oy * w + from) as usize..(oy * w + to) as usize;
                for ((o, m), s) in out[range.clone()].iter_mut().zip(&cover[range]).zip(&line[(from - x) as usize..]) {
                    let m = mul(*m, alpha);
                    let keep = 255 - mul(s[3], m);
                    for i in 0..4 { o[i] = mul(s[i], m).saturating_add(mul(o[i], keep)); }
                }
            }
        }

        if let Some(r) = c.catch {
            let edge = |v: f64, o: i32, end: i32| at(v, o).clamp(0, end);
            let (x0, x1) = (edge(r[0], self.x, w), edge(r[2], self.x, w));
            for y in edge(r[1], self.y, h)..edge(r[3], self.y, h) {
                for o in &mut out[(y * w + x0) as usize..(y * w + x1) as usize] { o[3] = o[3].max(1); }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(x: f64, y: f64, w: f64, h: f64) -> Vec<(f64, f64)> { vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h)] }
    fn flat(rgba: [u8; 4], n: u32) -> Image { Image::from_rgba(&rgba.repeat((n * n) as usize), n, n).unwrap() }

    /// 화면 안 px 자리의 색(BGRA)을 읽는 함수.
    fn draw(outline: &[Vec<(f64, f64)>], scale: f64, view: (f64, f64), c: Content<'_>) -> (Frame, impl Fn(i32, i32) -> [u8; 4] + use<>) {
        let f = frame(outline, scale, view, c.catch).unwrap();
        // 앞 틀의 그림이 남아 있어도 모두 새로 칠한다.
        let mut out = vec![[9; 4]; (f.w * f.h) as usize];
        let mut mask = None;
        for _ in 0..2 { f.paint(&mut out, &mut mask, scale, &c); }
        let (x, y, w) = (f.x, f.y, f.w as i32);
        (f, move |px, py| out[((py - y) * w + px - x) as usize])
    }
    const BLACK: [f64; 4] = [0.0, 0.0, 0.0, 1.0];

    #[test]
    fn 내용을_윤곽으로_자른다() {
        let red = flat([255, 0, 0, 255], 20);
        // 배율 2, 화면 400x300px. 상자는 (10,20)pt에서 30x10pt, 항목은 오른쪽 아래로 삐져나간다.
        let (_, at) = draw(&[square(10.0, 20.0, 30.0, 10.0)], 2.0, (400.0, 300.0), Content { fill: BLACK, alpha: 1.0, items: &[(&red, 35.0, 25.0)], catch: None });
        assert_eq!([(25, 45), (69, 55), (75, 55), (81, 55), (75, 61), (19, 45)].map(|(x, y)| at(x, y)),
            [[0, 0, 0, 255], [0, 0, 0, 255], [0, 0, 255, 255], [0; 4], [0; 4], [0; 4]]);
    }

    #[test]
    fn 화면_밖은_만들지_않고_투명도는_내용에만_건다() {
        let white = flat([255; 4], 10);
        let (f, at) = draw(&[square(-5.0, 95.0, 20.0, 20.0)], 1.0, (100.0, 100.0), Content { fill: BLACK, alpha: 0.5, items: &[(&white, 0.0, 95.0)], catch: None });
        assert!(f.x >= 0 && f.y >= 0 && f.x + f.w as i32 <= 100 && f.y + f.h as i32 <= 100);
        assert_eq!((at(2, 97), at(12, 97)), ([128, 128, 128, 255], [0, 0, 0, 255]));
        for none in [vec![], vec![square(200.0, 0.0, 10.0, 10.0)], vec![vec![(0.0, 0.0); 4]]] {
            assert!(frame(&none, 1.0, (100.0, 100.0), None).is_none());
        }
    }

    #[test]
    fn 클릭을_받을_자리는_보이지_않게_칠한다() {
        let (_, at) = draw(&[square(20.0, 20.0, 10.0, 10.0)], 1.0, (100.0, 100.0), Content { fill: BLACK, alpha: 1.0, items: &[], catch: Some([40.0, 0.0, 50.0, 10.0]) });
        assert_eq!([(45, 5), (25, 25), (45, 25)].map(|(x, y)| at(x, y)), [[0, 0, 0, 1], [0, 0, 0, 255], [0; 4]]);
    }

    #[test]
    fn 반투명한_색과_그림을_바르게_섞는다() {
        let half = flat([100, 0, 0, 128], 10);
        let (_, at) = draw(&[square(0.0, 0.0, 30.0, 10.0)], 1.0, (100.0, 100.0), Content { fill: [1.0, 1.0, 1.0, 0.5], alpha: 1.0, items: &[(&half, 0.0, 0.0)], catch: None });
        let near = |a: [u8; 4], b: [u8; 4]| a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 1);
        assert!(near(at(20, 5), [128; 4]) && near(at(5, 5), [64, 64, 164, 192]), "{:?}", at(5, 5));
    }

    #[test]
    fn 옮겨_다녀도_창_크기가_그대로다() {
        for scale in [1.0, 1.25, 1.5, 2.0] {
            let view = (1920.0 * scale, 1080.0 * scale);
            for x in 0..1500 {
                let x = x as f64;
                let f = frame(&[square(x, 880.0, 400.0, 200.0)], scale, view, None).unwrap();
                let first = frame(&[square(0.0, 880.0, 400.0, 200.0)], scale, view, None).unwrap();
                assert!(f.w.abs_diff(first.w) <= GRID as u32 && f.h == first.h);
                assert!(f.x as f64 <= x * scale && f.x as f64 + f.w as f64 >= (x + 400.0) * scale && f.x as f64 + f.w as f64 <= view.0, "{scale} {x}");
            }
        }
    }
}
