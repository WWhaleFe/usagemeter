//! 상자 한 틀을 픽셀로 합치기. Windows 레이어드 창은 완성된 그림만 받으므로, 맥에서 레이어가 하는 일
//! (윤곽 채우기, 내용 자르기, 투명도)을 여기서 한다. 화면 전체가 아니라 윤곽이 놓인 자리만 만든다.

use tiny_skia::{Color, FillRule, FilterQuality, Mask, Paint, PathBuilder, Pixmap, PixmapPaint, PixmapRef, Transform};

/// 합친 그림과 화면 안 자리(px).
pub struct Frame { pub x: i32, pub y: i32, pub pixmap: Pixmap }

/// `outline`은 화면 안 pt(왼쪽 위 원점), `view`는 화면 크기(px), `items`는 (그림, x pt, y pt)를 아래부터.
/// `catch`는 눈에 보이지 않을 만큼만 칠해 클릭을 받을 자리(pt). 보일 것이 없으면 None.
pub fn compose(outline: &[Vec<(f64, f64)>], scale: f64, view: (f64, f64), fill: [f64; 4], alpha: f64, items: &[(PixmapRef<'_>, f64, f64)], catch: Option<[f64; 4]>) -> Option<Frame> {
    let b = outline.iter().filter(|l| l.len() > 2).flatten()
        .fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, p| [b[0].min(p.0), b[1].min(p.1), b[2].max(p.0), b[3].max(p.1)]);
    if b[0] > b[2] { return None; }
    let b = catch.map_or(b, |c| [b[0].min(c[0]), b[1].min(c[1]), b[2].max(c[2]), b[3].max(c[3])]).map(|v| v * scale);
    let (x0, y0) = (b[0].floor().max(0.0), b[1].floor().max(0.0));
    let (x1, y1) = (b[2].ceil().min(view.0), b[3].ceil().min(view.1));
    if !(x1 - x0 >= 1.0 && y1 - y0 >= 1.0) { return None; }
    let (w, h) = ((x1 - x0) as u32, (y1 - y0) as u32);

    let mut path = PathBuilder::new();
    for line in outline.iter().filter(|l| l.len() > 2) {
        for (i, (x, y)) in line.iter().enumerate() {
            let (x, y) = ((x * scale - x0) as f32, (y * scale - y0) as f32);
            if i == 0 { path.move_to(x, y) } else { path.line_to(x, y) }
        }
        path.close();
    }
    let path = path.finish()?;
    let mut pixmap = Pixmap::new(w, h)?;
    let mut paint = Paint { anti_alias: true, ..Paint::default() };
    if let Some(r) = catch.and_then(|c| tiny_skia::Rect::from_ltrb((c[0] * scale - x0) as f32, (c[1] * scale - y0) as f32, (c[2] * scale - x0) as f32, (c[3] * scale - y0) as f32)) {
        paint.set_color(Color::from_rgba8(0, 0, 0, 1));
        pixmap.fill_rect(r, &paint, Transform::identity(), None);
    }
    let c = fill.map(|v| v.clamp(0.0, 1.0) as f32);
    paint.set_color(Color::from_rgba(c[0], c[1], c[2], c[3])?);
    pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);

    if alpha > 0.0 && !items.is_empty() {
        let mut mask = Mask::new(w, h)?;
        mask.fill_path(&path, FillRule::Winding, true, Transform::identity());
        let paint = PixmapPaint { opacity: alpha.min(1.0) as f32, quality: FilterQuality::Nearest, ..PixmapPaint::default() };
        for (img, x, y) in items {
            // 픽셀 격자에 맞춰 글자가 번지지 않게 한다.
            let (x, y) = ((x * scale - x0).round() as i32, (y * scale - y0).round() as i32);
            pixmap.draw_pixmap(x, y, *img, &paint, Transform::identity(), Some(&mask));
        }
    }
    Some(Frame { x: x0 as i32, y: y0 as i32, pixmap })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(x: f64, y: f64, w: f64, h: f64) -> Vec<(f64, f64)> { vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h)] }

    #[test]
    fn 윤곽_자리만_만들고_내용을_윤곽으로_자른다() {
        let mut red = Pixmap::new(20, 20).unwrap();
        red.fill(Color::from_rgba8(255, 0, 0, 255));
        // 배율 2, 화면 400x300px. 상자는 (10,20)pt에서 30x10pt, 항목은 오른쪽 아래로 삐져나간다.
        let f = compose(&[square(10.0, 20.0, 30.0, 10.0)], 2.0, (400.0, 300.0), [0.0, 0.0, 0.0, 1.0], 1.0, &[(red.as_ref(), 35.0, 25.0)], None).unwrap();
        assert_eq!((f.x, f.y, f.pixmap.width(), f.pixmap.height()), (20, 40, 60, 20));
        let at = |x, y| { let p = f.pixmap.pixel(x, y).unwrap(); (p.red(), p.alpha()) };
        assert_eq!(at(5, 5), (0, 255));
        assert_eq!(at(55, 15), (255, 255));
        assert_eq!(at(49, 15), (0, 255));
    }

    #[test]
    fn 화면_밖은_만들지_않고_투명도는_내용에만_건다() {
        let mut white = Pixmap::new(10, 10).unwrap();
        white.fill(Color::WHITE);
        let f = compose(&[square(-5.0, 95.0, 20.0, 20.0)], 1.0, (100.0, 100.0), [0.0, 0.0, 0.0, 1.0], 0.5, &[(white.as_ref(), 0.0, 95.0)], None).unwrap();
        assert_eq!((f.x, f.y, f.pixmap.width(), f.pixmap.height()), (0, 95, 15, 5));
        let p = f.pixmap.pixel(2, 2).unwrap();
        assert!((126..=129).contains(&p.red()) && p.alpha() == 255, "{p:?}");
        assert_eq!(f.pixmap.pixel(12, 2).unwrap().red(), 0);
        for none in [vec![], vec![square(200.0, 0.0, 10.0, 10.0)], vec![vec![(0.0, 0.0); 4]]] {
            assert!(compose(&none, 1.0, (100.0, 100.0), [0.0; 4], 1.0, &[], None).is_none());
        }
    }

    #[test]
    fn 클릭을_받을_자리는_보이지_않게_칠한다() {
        let f = compose(&[square(20.0, 20.0, 10.0, 10.0)], 1.0, (100.0, 100.0), [0.0, 0.0, 0.0, 1.0], 1.0, &[], Some([40.0, 0.0, 50.0, 10.0])).unwrap();
        assert_eq!((f.x, f.y, f.pixmap.width(), f.pixmap.height()), (20, 0, 30, 30));
        assert_eq!([(25, 5), (5, 25), (25, 25)].map(|(x, y)| f.pixmap.pixel(x, y).unwrap().alpha()), [1, 255, 0]);
    }
}
