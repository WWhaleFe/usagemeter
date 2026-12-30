//! 배치 편집의 순수 계산. 거절된 연산은 원래 배치를 바꾸지 않는다.

use serde::Deserialize;

use super::config::{Cell, Grid, Kind, Layouts, Widget};

/// [최소 w, 최소 h, 최대 w, 최대 h]
pub fn limits(t: Widget) -> [i32; 4] {
    match t {
        Widget::Ring => [1, 1, 2, 2],
        Widget::Tools => [1, 1, 1, 1],
        Widget::Reset | Widget::Pace | Widget::Tokens | Widget::Simple => [1, 1, 3, 2],
        _ => [1, 1, 6, 3],
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
pub enum Op {
    Toggle {
        t: Widget,
        #[serde(default)]
        ai: String,
    },
    Remove {
        i: usize,
    },
    /// 항목이 보일 AI를 정한다(빈 값 = 자동). 같은 항목이 이미 그 AI를 보이면 서로 바꾼다.
    Ai {
        i: usize,
        ai: String,
    },
    Nudge {
        i: usize,
        dx: i32,
        dy: i32,
    },
    Resize {
        i: usize,
        dw: i32,
        dh: i32,
    },
    Cycle {
        i: usize,
    },
    Place {
        i: usize,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
    },
    Order {
        i: usize,
        to: usize,
    },
    /// 열·행 수를 바꾼다. `start`면 왼쪽·위에서, 아니면 오른쪽·아래에서.
    Cols {
        d: i32,
        #[serde(default)]
        start: bool,
    },
    Rows {
        d: i32,
        #[serde(default)]
        start: bool,
    },
    Base,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Deny {
    Last,
    Occupied,
    Limit,
    Bad,
}

fn grid_mut(l: &mut Layouts, k: Kind) -> &mut Grid {
    match k {
        Kind::H => &mut l.h,
        Kind::V => &mut l.v,
        Kind::C => &mut l.c,
    }
}

fn fits(g: &Grid, p: Plan) -> bool {
    p.x >= 0
        && p.y >= 0
        && p.w > 0
        && p.h > 0
        && i64::from(p.x) + i64::from(p.w) <= i64::from(g.c)
        && i64::from(p.y) + i64::from(p.h) <= i64::from(g.r)
}

fn overlaps(a: Plan, b: Plan) -> bool {
    i64::from(a.x) < i64::from(b.x) + i64::from(b.w)
        && i64::from(a.x) + i64::from(a.w) > i64::from(b.x)
        && i64::from(a.y) < i64::from(b.y) + i64::from(b.h)
        && i64::from(a.y) + i64::from(a.h) > i64::from(b.y)
}

fn at(c: &Cell) -> Plan {
    Plan {
        x: c.x,
        y: c.y,
        w: c.w,
        h: c.h,
        ok: false,
    }
}

fn hits(g: &Grid, i: usize, p: Plan) -> Vec<usize> {
    g.w.iter()
        .enumerate()
        .filter_map(|(j, c)| (j != i && overlaps(p, at(c))).then_some(j))
        .collect()
}

fn valid(g: &Grid, k: Kind) -> bool {
    if k == Kind::C {
        return g
            .w
            .iter()
            .all(|c| (1..=limits(c.t)[2].min(3)).contains(&c.w));
    }
    (1..=12).contains(&g.c)
        && (1..=8).contains(&g.r)
        && g.w.iter().enumerate().all(|(i, c)| {
            let m = limits(c.t);
            (m[0]..=m[2]).contains(&c.w)
                && (m[1]..=m[3]).contains(&c.h)
                && fits(g, at(c))
                && hits(g, i, at(c)).is_empty()
        })
}

/// 손으로 늘릴 수 있는 칸 수(가로, 세로). 계정이 많아 이미 넘었으면 더 늘지 않을 뿐이다.
fn most(k: Kind) -> (i32, i32) {
    if k == Kind::V { (4, 8) } else { (8, 4) }
}

/// 크기를 바꾼다. 걸리는 항목만 오른쪽·아래·왼쪽·위로 비켜나게 하고, 자리가 모자라면 한도 안에서
/// 열이나 행을 늘린다. 되는 방법 가운데 움직이는 항목이 가장 적고 가장 덜 움직이는 것을 고른다.
fn resize(g: &mut Grid, k: Kind, i: usize, w: i32, h: i32) -> Result<Option<usize>, Deny> {
    let old = at(g.w.get(i).ok_or(Deny::Bad)?);
    let max = (g.c.max(most(k).0), g.r.max(most(k).1));
    let mut start = g.clone();
    // 끝에 닿아 더 늘릴 수 없으면 그 항목이 안쪽으로 당겨진다.
    let c = &mut start.w[i];
    (c.w, c.h) = (w, h);
    (c.x, c.y) = (old.x.min(max.0 - w), old.y.min(max.1 - h));
    if c.x < 0 || c.y < 0 {
        return Err(Deny::Limit);
    }
    let me = at(c);
    let cost = |n: &Grid| {
        let far = |j: usize| (n.w[j].x - g.w[j].x).abs() + (n.w[j].y - g.w[j].y).abs();
        let moved = (0..g.w.len()).filter(|&j| j != i && far(j) > 0);
        (moved.clone().count(), moved.map(far).sum::<i32>(), n.c * n.r)
    };
    // 걸린 항목마다 따로 가장 나은 쪽을 고르는 방법과, 모두 한쪽으로 미는 네 방법.
    let mut found: Option<Grid> = None;
    for only in [None, Some(0), Some(1), Some(2), Some(3)] {
        let mut n = start.clone();
        while let Some(&j) = hits(&n, i, me).first() {
            let next = (0..4)
                .filter(|d| only.is_none_or(|o| o == *d))
                .filter_map(|d| push(&n, i, j, d, max))
                .min_by_key(cost);
            let Some(next) = next else { break };
            n = next;
        }
        n.c = n.c.max(me.x + w);
        n.r = n.r.max(me.y + h);
        if valid(&n, k) && found.as_ref().is_none_or(|f| cost(&n) < cost(f)) {
            found = Some(n);
        }
    }
    *g = found.ok_or(Deny::Limit)?;
    Ok(Some(i))
}

/// `j`를 `by` 바깥으로 민다. 민 자리에 걸리는 항목도 같은 쪽으로 이어서 민다. 방향: 0 오른쪽, 1 아래, 2 왼쪽, 3 위.
fn push(g: &Grid, by: usize, j: usize, dir: usize, max: (i32, i32)) -> Option<Grid> {
    let mut g = g.clone();
    let mut queue = vec![(by, j)];
    while let Some((a, j)) = queue.pop() {
        let (p, q) = (at(&g.w[a]), at(&g.w[j]));
        if !overlaps(p, q) {
            continue;
        }
        let c = &mut g.w[j];
        match dir {
            0 => c.x = p.x + p.w,
            1 => c.y = p.y + p.h,
            2 => c.x = p.x - q.w,
            _ => c.y = p.y - q.h,
        }
        let q = at(c);
        if q.x < 0 || q.y < 0 || q.x + q.w > max.0 || q.y + q.h > max.1 {
            return None;
        }
        (g.c, g.r) = (g.c.max(q.x + q.w), g.r.max(q.y + q.h));
        queue.extend(hits(&g, j, q).into_iter().filter(|&n| n != by).map(|n| (j, n)));
    }
    Some(g)
}

fn trim(g: &mut Grid) {
    for x in (0..g.c).rev() {
        if g.c > 1 && !g.w.iter().any(|c| c.x <= x && x < c.x + c.w) {
            for c in &mut g.w {
                if c.x > x {
                    c.x -= 1;
                }
            }
            g.c -= 1;
        }
    }
    for y in (0..g.r).rev() {
        if g.r > 1 && !g.w.iter().any(|c| c.y <= y && y < c.y + c.h) {
            for c in &mut g.w {
                if c.y > y {
                    c.y -= 1;
                }
            }
            g.r -= 1;
        }
    }
}

fn remove(g: &mut Grid, k: Kind, i: usize) -> Result<Option<usize>, Deny> {
    if i >= g.w.len() {
        return Err(Deny::Bad);
    }
    if g.w.len() == 1 {
        return Err(Deny::Last);
    }
    g.w.remove(i);
    if k != Kind::C {
        trim(g);
    }
    Ok(Some(i.min(g.w.len() - 1)))
}

/// 새로 넣을 때의 칸 수.
fn first_size(t: Widget, k: Kind) -> (i32, i32) {
    match (t, k) {
        (Widget::Trend | Widget::Trends | Widget::Heat | Widget::Detail, Kind::H) => (3, 2),
        (Widget::Trend | Widget::Trends | Widget::Bars | Widget::Heat | Widget::Detail, Kind::V) => (2, 2),
        (Widget::Chart | Widget::Simple, Kind::V) => (1, 1),
        _ if t.graph() => (2, 1),
        _ => (1, 1),
    }
}

fn add(g: &mut Grid, k: Kind, t: Widget, ai: &str) -> Result<Option<usize>, Deny> {
    let (w, h) = first_size(t, k);
    let mut c = Cell {
        t,
        ai: ai.into(),
        x: 0,
        y: 0,
        w,
        h,
    };
    if k != Kind::C {
        (g.c, g.r) = (g.c.max(w), g.r.max(h));
        loop {
            let spot = (0..g.r).find_map(|y| {
                (0..g.c).find_map(|x| {
                    let p = Plan {
                        x,
                        y,
                        w,
                        h,
                        ok: false,
                    };
                    (fits(g, p) && hits(g, usize::MAX, p).is_empty()).then_some((x, y))
                })
            });
            if let Some((x, y)) = spot {
                c.x = x;
                c.y = y;
                break;
            }
            // 옆으로 너무 길어지기 전에 아래로 늘린다.
            if k == Kind::H && g.c >= most(k).0 && g.r < most(k).1 {
                g.r += 1;
            } else if if k == Kind::H {
                g.c < 12
            } else {
                g.r >= 7 && g.c < 4
            } {
                g.c += 1;
            } else if g.r < 8 {
                g.r += 1;
            } else {
                return Err(Deny::Limit);
            }
        }
    }
    g.w.push(c);
    Ok(Some(g.w.len() - 1))
}

fn put(g: &mut Grid, i: usize, p: Plan, swap: bool) -> Result<Option<usize>, Deny> {
    let old = at(g.w.get(i).ok_or(Deny::Bad)?);
    let m = limits(g.w[i].t);
    if !(m[0]..=m[2]).contains(&p.w) || !(m[1]..=m[3]).contains(&p.h) || !fits(g, p) {
        return Err(Deny::Limit);
    }
    let hs = hits(g, i, p);
    if !hs.is_empty() {
        if !swap
            || hs.len() != 1
            || p.w != old.w
            || p.h != old.h
            || g.w[hs[0]].w != old.w
            || g.w[hs[0]].h != old.h
        {
            return Err(Deny::Occupied);
        }
        let j = hs[0];
        // 맞바꾼 자리도 다른 항목이나 새 자리와 겹치지 않아야 한다.
        if overlaps(old, p) || hits(g, j, old).into_iter().any(|n| n != i) {
            return Err(Deny::Occupied);
        }
        g.w[j].x = old.x;
        g.w[j].y = old.y;
    }
    let c = &mut g.w[i];
    c.x = p.x;
    c.y = p.y;
    c.w = p.w;
    c.h = p.h;
    Ok(Some(i))
}

/// 바꾼 뒤 골라 둘 항목 번호(없으면 None)를 돌려준다. Err면 l은 그대로다.
pub fn apply(l: &mut Layouts, kind: Kind, op: &Op, base: &Layouts) -> Result<Option<usize>, Deny> {
    let mut g = l.get(kind).clone();
    if matches!(op, Op::Base) {
        g = base.get(kind).clone();
        if g.w.is_empty() || !valid(&g, kind) {
            return Err(Deny::Bad);
        }
        *grid_mut(l, kind) = g;
        return Ok(None);
    }
    if !valid(&g, kind) {
        return Err(Deny::Bad);
    }
    let selected = match op {
        Op::Ai { i, ai } => {
            let c = g.w.get(*i).filter(|c| c.t.turns()).ok_or(Deny::Bad)?.clone();
            if let Some(o) = g.w.iter_mut().find(|o| o.t == c.t && o.ai == *ai) {
                o.ai = c.ai;
            }
            g.w[*i].ai = ai.clone();
            Some(*i)
        }
        Op::Toggle { t, ai } => {
            if let Some(i) = g.w.iter().position(|c| c.t == *t && c.ai == *ai) {
                remove(&mut g, kind, i)?
            } else {
                add(&mut g, kind, *t, ai)?
            }
        }
        Op::Remove { i } => remove(&mut g, kind, *i)?,
        Op::Cols { d, start } | Op::Rows { d, start } => {
            if kind == Kind::C {
                return Err(Deny::Bad);
            }
            let cols = matches!(op, Op::Cols { .. });
            let n = if cols { g.c } else { g.r }.saturating_add(*d);
            let (c, r) = most(kind);
            let used = g.w.iter().any(|w| match (cols, *start) {
                (true, true) => w.x == 0,
                (true, false) => w.x + w.w == g.c,
                (false, true) => w.y == 0,
                (false, false) => w.y + w.h == g.r,
            });
            // 이미 빈 줄이 있는 쪽은 더 늘리지 않는다.
            if n < 1 || *d > 0 && (!used || n > if cols { c } else { r }) {
                return Err(Deny::Limit);
            }
            // 앞쪽에서 바꾸면 항목이 그만큼 밀린다. 없앨 줄에 하나라도 걸리면 거절한다.
            if *start {
                for c in &mut g.w {
                    *if cols { &mut c.x } else { &mut c.y } += *d;
                }
            }
            if g.w
                .iter()
                .any(|c| c.x < 0 || c.y < 0 || if cols { c.x + c.w > n } else { c.y + c.h > n })
            {
                return Err(Deny::Occupied);
            }
            if cols {
                g.c = n;
            } else {
                g.r = n;
            }
            None
        }
        Op::Nudge { i, dx, dy } => {
            let old = at(g.w.get(*i).ok_or(Deny::Bad)?);
            if kind == Kind::C {
                let d = if *dx != 0 {
                    i64::from(*dx)
                } else {
                    -i64::from(*dy)
                };
                let to = (*i as i128) + i128::from(d);
                if to < 0 || to >= g.w.len() as i128 {
                    return Err(Deny::Limit);
                }
                g.w.swap(*i, to as usize);
                Some(to as usize)
            } else {
                put(
                    &mut g,
                    *i,
                    Plan {
                        x: old.x.saturating_add(*dx),
                        y: old.y.saturating_add(*dy),
                        ..old
                    },
                    false,
                )?
            }
        }
        Op::Resize { i, dw, dh } => {
            let c = g.w.get_mut(*i).ok_or(Deny::Bad)?;
            let m = limits(c.t);
            if kind == Kind::C {
                c.w = c.w.saturating_add(*dw).clamp(1, m[2].min(3));
                Some(*i)
            } else {
                let w = c.w.saturating_add(*dw).clamp(m[0], m[2]);
                let h = c.h.saturating_add(*dh).clamp(m[1], m[3]);
                resize(&mut g, kind, *i, w, h)?
            }
        }
        Op::Cycle { i } => {
            if kind != Kind::C {
                return Err(Deny::Bad);
            }
            let c = g.w.get_mut(*i).ok_or(Deny::Bad)?;
            c.w = c.w % limits(c.t)[2].min(3) + 1;
            Some(*i)
        }
        Op::Place { i, x, y, w, h } => {
            if kind == Kind::C {
                return Err(Deny::Bad);
            }
            put(
                &mut g,
                *i,
                Plan {
                    x: *x,
                    y: *y,
                    w: *w,
                    h: *h,
                    ok: false,
                },
                true,
            )?
        }
        Op::Order { i, to } => {
            if kind != Kind::C || *i >= g.w.len() || *to >= g.w.len() {
                return Err(Deny::Bad);
            }
            let c = g.w.remove(*i);
            g.w.insert(*to, c);
            Some(*to)
        }
        Op::Base => unreachable!(),
    };
    *grid_mut(l, kind) = g;
    Ok(selected)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plan {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub ok: bool,
}

/// 끄는 중 미리보기(가로·세로 배치만). 이동량은 반올림한 칸 수다.
pub fn plan(k: Kind, g: &Grid, i: usize, gx: i32, gy: i32, resize: bool) -> Plan {
    let Some(c) = g.w.get(i) else {
        return Plan {
            x: 0,
            y: 0,
            w: 1,
            h: 1,
            ok: false,
        };
    };
    let m = limits(c.t);
    let mut p = if resize {
        Plan {
            w: c.w.saturating_add(gx).clamp(m[0], m[2]),
            h: c.h.saturating_add(gy).clamp(m[1], m[3]),
            ..at(c)
        }
    } else {
        Plan {
            x: c.x
                .saturating_add(gx)
                .clamp(0, g.c.saturating_sub(c.w).max(0)),
            y: c.y
                .saturating_add(gy)
                .clamp(0, g.r.saturating_sub(c.h).max(0)),
            ..at(c)
        }
    };
    if valid(g, Kind::H) {
        let mut g = g.clone();
        p.ok = if resize {
            self::resize(&mut g, k, i, p.w, p.h).is_ok()
        } else {
            put(&mut g, i, p, true).is_ok()
        };
        if p.ok {
            (p.x, p.y) = (g.w[i].x, g.w[i].y);
        }
    }
    p
}

/// 로그아웃한 AI의 고리를 뺀다. 뺀 종류만 빈 줄을 접고, 빈 종류는 기본 배치로 돌린다.
pub fn only(l: &Layouts, ais: &[String], base: &Layouts) -> Layouts {
    let mut out = l.clone();
    for k in [Kind::H, Kind::V, Kind::C] {
        let g = grid_mut(&mut out, k);
        let before = g.w.len();
        g.w.retain(|c| c.t != Widget::Ring || ais.contains(&c.ai));
        if g.w.is_empty() {
            *g = base.get(k).clone();
        } else if g.w.len() != before && k != Kind::C && valid(g, k) {
            trim(g);
        }
    }
    out
}

/// 상자는 늘 최소 크기다. 가로든 세로든 통째로 빈 줄은 모두 접는다.
pub fn snug(mut l: Layouts) -> Layouts {
    for k in [Kind::H, Kind::V] {
        let g = grid_mut(&mut l, k);
        if valid(g, k) {
            trim(g);
        }
    }
    l
}

/// 가로 배치의 항목을 빠짐없이 담은 세로 배치. 고리를 먼저 놓고 나머지는 가로에서 읽는 순서를 따른다.
pub fn tall(h: &Grid) -> Grid {
    let mut w = h.w.clone();
    w.sort_by_key(|c| (c.t != Widget::Ring, c.y, c.x));
    let (max_c, max_r) = most(Kind::V);
    let mut c = 2.min(w.len() as i32).max(1);
    let mut g = stack(&w, c);
    while g.r > max_r && c < max_c {
        c += 1;
        g = stack(&w, c);
    }
    // 빈칸이 남으면 늘려도 되는 항목을 넓혀 메운다.
    let blank = |g: &Grid| g.c * g.r - g.w.iter().map(|c| c.w * c.h).sum::<i32>();
    let mut i = w.len();
    while blank(&g) > 0 && i > 0 {
        i -= 1;
        if w[i].t == Widget::Ring || w[i].w >= limits(w[i].t)[2].min(c) {
            continue;
        }
        w[i].w += 1;
        let wide = stack(&w, c);
        if wide.r <= g.r && blank(&wide) < blank(&g) {
            g = wide;
        } else {
            w[i].w -= 1;
        }
    }
    g
}

/// 차례대로 위에서부터 첫 빈자리에 놓는다. `c`칸보다 넓은 항목은 줄인다.
fn stack(w: &[Cell], c: i32) -> Grid {
    let mut g = Grid { c, r: 0, w: vec![] };
    for cell in w {
        let mut cell = Cell { w: cell.w.min(c), ..cell.clone() };
        (cell.x, cell.y) = (0, 0);
        while !hits(&g, usize::MAX, at(&cell)).is_empty() {
            cell.x += 1;
            if cell.x + cell.w > c {
                (cell.x, cell.y) = (0, cell.y + 1);
            }
        }
        g.r = g.r.max(cell.y + cell.h);
        g.w.push(cell);
    }
    g
}

/// 상자 위에서 끌 때 쓰는 배치: 상자 바깥으로도 놓을 수 있게 네 변에 빈 줄을 하나씩 두른다.
pub fn roomy(mut l: Layouts) -> Layouts {
    for k in [Kind::H, Kind::V] {
        let (c, r) = most(k);
        let g = grid_mut(&mut l, k);
        for start in [true, false] {
            let n = i32::from(start);
            if g.c < c {
                g.c += 1;
                g.w.iter_mut().for_each(|w| w.x += n);
            }
            if g.r < r {
                g.r += 1;
                g.w.iter_mut().for_each(|w| w.y += n);
            }
        }
    }
    l
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> Layouts {
        Layouts::base(&["a".into(), "b".into()])
    }
    fn cell(t: Widget, x: i32, y: i32) -> Cell {
        Cell {
            t,
            ai: String::new(),
            x,
            y,
            w: 1,
            h: 1,
        }
    }

    #[test]
    fn 세로는_가로의_항목을_모두_담는다() {
        let c = |t, ai: &str, x, y, w, h| Cell { t, ai: ai.into(), x, y, w, h };
        let h = Grid { c: 8, r: 2, w: vec![
            c(Widget::Ring, "g", 1, 0, 1, 1), c(Widget::Ring, "x", 0, 1, 1, 1), c(Widget::Ring, "k", 1, 1, 1, 1),
            c(Widget::Tokens, "", 2, 1, 1, 1), c(Widget::Pace, "", 3, 1, 1, 1), c(Widget::Tools, "", 4, 1, 1, 1),
            c(Widget::Chart, "", 2, 0, 3, 1), c(Widget::Trends, "", 5, 0, 3, 2), c(Widget::Ring, "c", 0, 0, 1, 1),
        ] };
        let v = tall(&h);
        assert_eq!((v.c, v.r), (2, 7));
        assert_eq!((v.w[0].ai.as_str(), v.w[1].ai.as_str()), ("c", "g"));
        assert_eq!(v.w.iter().map(|c| c.w * c.h).sum::<i32>(), 14, "빈칸이 없다");
        for n in 1..=20 {
            let ais: Vec<String> = (0..n).map(|i| i.to_string()).collect();
            for h in [Layouts::base(&ais).h, h.clone()] {
                let v = tall(&h);
                let names = |g: &Grid| { let mut n: Vec<_> = g.w.iter().map(|c| format!("{:?}{}", c.t, c.ai)).collect(); n.sort(); n };
                assert_eq!(names(&v), names(&h));
                assert!(valid(&v, Kind::V), "{v:?}");
            }
        }
    }

    #[test]
    fn 추가는_시안의_폭과_확장_순서를_따른다() {
        let b = base();
        let mut l = b.clone();
        l.h = Grid {
            c: 1,
            r: 1,
            w: vec![cell(Widget::Tools, 0, 0)],
        };
        apply(
            &mut l,
            Kind::H,
            &Op::Toggle {
                t: Widget::Chart,
                ai: String::new(),
            },
            &b,
        )
        .unwrap();
        assert_eq!((l.h.c, l.h.r, l.h.w[1].x, l.h.w[1].w), (3, 1, 1, 2));
        for i in 0..10 {
            apply(
                &mut l,
                Kind::H,
                &Op::Toggle {
                    t: Widget::Ring,
                    ai: format!("{i}"),
                },
                &b,
            )
            .unwrap();
        }
        assert_eq!((l.h.c, l.h.r), (8, 2));
        l.v = Grid {
            c: 1,
            r: 1,
            w: vec![cell(Widget::Tools, 0, 0)],
        };
        for i in 0..6 {
            apply(
                &mut l,
                Kind::V,
                &Op::Toggle {
                    t: Widget::Ring,
                    ai: format!("{i}"),
                },
                &b,
            )
            .unwrap();
        }
        assert_eq!((l.v.c, l.v.r), (1, 7));
        for i in 6..27 {
            apply(
                &mut l,
                Kind::V,
                &Op::Toggle {
                    t: Widget::Ring,
                    ai: format!("{i}"),
                },
                &b,
            )
            .unwrap();
        }
        assert_eq!((l.v.c, l.v.r), (4, 7));
        apply(
            &mut l,
            Kind::V,
            &Op::Toggle {
                t: Widget::Chart,
                ai: String::new(),
            },
            &b,
        )
        .unwrap();
        assert_eq!((l.v.c, l.v.r, l.v.w.last().unwrap().w), (4, 8, 1));
    }

    #[test]
    fn 꽉_찬_격자와_범위를_넘는_칸_수는_원본을_유지한다() {
        let b = base();
        for (k, cols) in [(Kind::H, 12), (Kind::V, 4)] {
            let mut l = b.clone();
            let g = grid_mut(&mut l, k);
            g.c = cols;
            g.r = 8;
            g.w = (0..8)
                .flat_map(|y| (0..cols).map(move |x| cell(Widget::Tools, x, y)))
                .collect();
            let old = l.clone();
            assert_eq!(
                apply(
                    &mut l,
                    k,
                    &Op::Toggle {
                        t: Widget::Ring,
                        ai: "new".into()
                    },
                    &b
                ),
                Err(Deny::Limit)
            );
            assert_eq!(l, old);
            for op in [
                Op::Cols { d: i32::MAX, start: false },
                Op::Rows { d: i32::MAX, start: false },
                Op::Cols { d: i32::MIN, start: false },
                Op::Rows { d: i32::MIN, start: false },
            ] {
                assert_eq!(apply(&mut l, k, &op, &b), Err(Deny::Limit));
                assert_eq!(l, old);
            }
        }
    }

    #[test]
    fn 삭제와_로그아웃은_통째로_빈_줄만_접는다() {
        let b = base();
        let mut l = b.clone();
        l.h = Grid {
            c: 5,
            r: 3,
            w: vec![
                cell(Widget::Tools, 0, 0),
                cell(Widget::Reset, 2, 2),
                cell(Widget::Chart, 4, 0),
            ],
        };
        assert_eq!(
            apply(&mut l, Kind::H, &Op::Remove { i: 1 }, &b),
            Ok(Some(1))
        );
        assert_eq!((l.h.c, l.h.r, l.h.w[1].x), (2, 1, 1));
        apply(&mut l, Kind::H, &Op::Remove { i: 0 }, &b).unwrap();
        let old = l.clone();
        assert_eq!(
            apply(&mut l, Kind::H, &Op::Remove { i: 0 }, &b),
            Err(Deny::Last)
        );
        assert_eq!(l, old);
        assert_eq!(
            apply(
                &mut l,
                Kind::H,
                &Op::Toggle {
                    t: Widget::Chart,
                    ai: String::new()
                },
                &b
            ),
            Err(Deny::Last)
        );
        // 뺄 고리가 없으면 일부러 늘린 빈 칸을 그대로 둔다.
        let mut wide = b.clone();
        wide.h.c += 1;
        assert_eq!(only(&wide, &["a".into(), "b".into()], &b), wide);
        let filtered = only(&b, &["b".into()], &b);
        assert_eq!(filtered.h.w[0].ai, "b");
        assert_eq!((filtered.h.c, filtered.h.r), (3, 1));
        let mut all_ring = b.clone();
        all_ring.h.w.retain(|c| c.t == Widget::Ring);
        assert_eq!(only(&all_ring, &[], &b).h, b.h);
    }

    #[test]
    fn 끌기는_맞바꾸고_키보드는_빈_칸으로만_간다() {
        let b = base();
        let mut l = b.clone();
        l.h = Grid {
            c: 3,
            r: 2,
            w: vec![cell(Widget::Ring, 0, 0), cell(Widget::Reset, 1, 0)],
        };
        assert!(plan(Kind::H, &l.h, 0, 1, 0, true).ok);
        assert_eq!(
            apply(&mut l, Kind::H, &Op::Nudge { i: 0, dx: 1, dy: 0 }, &b),
            Err(Deny::Occupied)
        );
        assert!(plan(Kind::H, &l.h, 0, 1, 0, false).ok);
        apply(
            &mut l,
            Kind::H,
            &Op::Place {
                i: 0,
                x: 1,
                y: 0,
                w: 1,
                h: 1,
            },
            &b,
        )
        .unwrap();
        assert_eq!((l.h.w[0].x, l.h.w[1].x), (1, 0));
        let p = plan(Kind::H, &l.h, 0, i32::MAX, i32::MIN, false);
        assert_eq!((p.x, p.y, p.ok), (2, 0, true));
        assert_eq!(
            apply(&mut l, Kind::H, &Op::Rows { d: -2, start: false }, &b),
            Err(Deny::Limit)
        );
        assert_eq!(
            apply(&mut l, Kind::H, &Op::Cols { d: -2, start: false }, &b),
            Err(Deny::Occupied)
        );
        apply(&mut l, Kind::H, &Op::Base, &b).unwrap();
        assert_eq!(l.h, b.h);
        assert_eq!(l.v, b.v);
    }

    #[test]
    fn 네_변에서_칸을_늘리고_걸린_것이_없을_때만_줄인다() {
        let b = base();
        let mut l = b.clone();
        l.h = Grid { c: 2, r: 1, w: vec![cell(Widget::Tools, 0, 0), cell(Widget::Reset, 1, 0)] };
        let old = l.clone();
        for start in [true, false] {
            let s = i32::from(start);
            for (op, cut) in [
                (Op::Cols { d: 1, start }, Op::Cols { d: -1, start }),
                (Op::Rows { d: 1, start }, Op::Rows { d: -1, start }),
            ] {
                assert!(apply(&mut l, Kind::H, &cut, &b).is_err());
                assert_eq!(l, old);
                apply(&mut l, Kind::H, &op, &b).unwrap();
                let at = (l.h.c, l.h.r, l.h.w[0].x, l.h.w[0].y);
                assert_eq!(at, if matches!(op, Op::Cols { .. }) { (3, 1, s, 0) } else { (2, 2, 0, s) });
                // 반대쪽 줄에는 항목이 있다.
                let other = match cut {
                    Op::Cols { d, start } => Op::Cols { d, start: !start },
                    _ => Op::Rows { d: -1, start: !start },
                };
                assert_eq!(apply(&mut l, Kind::H, &other, &b), Err(Deny::Occupied));
                apply(&mut l, Kind::H, &cut, &b).unwrap();
                assert_eq!(l, old);
            }
        }
        let op: Op = serde_json::from_str(r#"{"op":"cols","d":1}"#).unwrap();
        assert_eq!(op, Op::Cols { d: 1, start: false });
    }

    #[test]
    fn 빈_줄은_모두_접혀_최소_크기가_된다() {
        let b = base();
        assert_eq!(snug(b.clone()), b);
        let mut l = b.clone();
        l.h = Grid { c: 8, r: 5, w: vec![cell(Widget::Tools, 2, 1), cell(Widget::Reset, 4, 3)] };
        l.h.w[1].w = 2;
        l.v = Grid { c: 3, r: 1, w: vec![cell(Widget::Tools, 1, 0)] };
        let s = snug(l);
        assert_eq!((s.h.c, s.h.r), (3, 2));
        assert_eq!([(s.h.w[0].x, s.h.w[0].y), (s.h.w[1].x, s.h.w[1].y)], [(0, 0), (1, 1)]);
        assert_eq!((s.v.c, s.v.r, s.v.w[0].x), (1, 1, 0));
        assert_eq!(s.c, b.c);
    }

    #[test]
    fn 칸은_빈_줄_하나와_한도까지만_늘어난다() {
        let b = base();
        let mut l = b.clone();
        l.h = Grid { c: 1, r: 1, w: vec![cell(Widget::Chart, 0, 0)] };
        for start in [true, false] {
            for op in [Op::Cols { d: 1, start }, Op::Rows { d: 1, start }] {
                apply(&mut l, Kind::H, &op, &b).unwrap();
                assert_eq!(apply(&mut l, Kind::H, &op, &b), Err(Deny::Limit));
            }
        }
        assert_eq!((l.h.c, l.h.r), (3, 3));
    }

    #[test]
    fn 키우면_걸리는_항목만_비켜나고_모자라면_줄이_는다() {
        let b = base();
        let grow = |g: &Grid, i, dw, dh| {
            let mut l = Layouts { h: g.clone(), ..b.clone() };
            let r = apply(&mut l, Kind::H, &Op::Resize { i, dw, dh }, &b);
            assert!(valid(&l.h, Kind::H));
            r.map(|_| l.h)
        };
        let xy = |g: &Grid| g.w.iter().map(|c| (c.x, c.y)).collect::<Vec<_>>();
        let four = |r| Grid { c: 4, r, w: (0..4).map(|x| cell(Widget::Reset, x, 0)).collect() };
        // 한 줄이 꽉 찼으면 줄을 하나 늘려 걸린 하나만 내린다. 나머지는 그대로다.
        let g = grow(&four(1), 0, 1, 0).unwrap();
        assert_eq!((g.c, g.r, xy(&g)), (4, 2, vec![(0, 0), (1, 1), (2, 0), (3, 0)]));
        // 아래에 다른 항목이 있어도 그 항목은 건드리지 않는 쪽을 고른다.
        let mut two = four(2);
        two.w.push(cell(Widget::Pace, 1, 1));
        let g = grow(&two, 0, 1, 0).unwrap();
        let moved = xy(&g).iter().zip(xy(&two)).filter(|(a, b)| **a != *b).count();
        assert_eq!(moved, 2);
        // 세로로만 키우면 아래 항목이 비켜난다.
        two.w[4].x = 0;
        let g = grow(&two, 0, 0, 1).unwrap();
        assert_eq!(xy(&g)[..4], xy(&two)[..4]);
        assert_eq!((g.w[4].x, g.w[4].y), (1, 1));
        // 오른쪽 끝에서는 열이 는다. 한도에 닿으면 안쪽으로 당겨진다.
        let g = grow(&four(1), 3, 1, 0).unwrap();
        assert_eq!((g.c, xy(&g)), (5, xy(&four(1))));
        let mut full = Grid { c: 8, ..four(1) };
        full.w[3].x = 7;
        let g = grow(&full, 3, 1, 0).unwrap();
        assert_eq!((g.c, g.r, g.w[3].x, g.w[3].w), (8, 1, 6, 2));
        // 8x4칸이 꽉 차면 거절한다.
        let all = Grid { c: 8, r: 4, w: (0..32).map(|n| cell(Widget::Reset, n % 8, n / 8)).collect() };
        assert_eq!(grow(&all, 9, 1, 0), Err(Deny::Limit));
    }

    #[test]
    fn 상자_바깥으로_끌면_줄이_생기고_떠난_줄은_접힌다() {
        let b = base();
        let mut l = roomy(b.clone());
        let c = l.h.w[0].clone();
        let p = plan(Kind::H, &l.h, 0, 0, 1, false);
        assert!(p.ok);
        apply(&mut l, Kind::H, &Op::Place { i: 0, x: c.x, y: c.y + 1, w: 1, h: 1 }, &b).unwrap();
        let s = snug(l);
        assert_eq!((s.h.c, s.h.r, s.h.w[0].y, s.h.w[1].y), (4, 2, 1, 0));
        assert_eq!(snug(roomy(b.clone())), b);
    }

    #[test]
    fn 부분_겹침_맞바꾸기는_거절한다() {
        let b = base();
        let mut l = b.clone();
        l.h = Grid {
            c: 6,
            r: 1,
            w: vec![cell(Widget::Chart, 0, 0), cell(Widget::Chart, 2, 0)],
        };
        for c in &mut l.h.w {
            c.w = 2;
        }
        assert!(!plan(Kind::H, &l.h, 0, 1, 0, false).ok);
        let old = l.clone();
        assert_eq!(
            apply(
                &mut l,
                Kind::H,
                &Op::Place {
                    i: 0,
                    x: 1,
                    y: 0,
                    w: 2,
                    h: 1
                },
                &b
            ),
            Err(Deny::Occupied)
        );
        assert_eq!(l, old);
    }

    #[test]
    fn 꼭짓점의_순서와_길이는_시안을_따른다() {
        let b = base();
        let mut l = b.clone();
        assert_eq!(
            apply(
                &mut l,
                Kind::C,
                &Op::Nudge {
                    i: 1,
                    dx: 0,
                    dy: -1
                },
                &b
            ),
            Ok(Some(2))
        );
        assert_eq!(l.c.w[2].ai, "b");
        assert_eq!(
            apply(&mut l, Kind::C, &Op::Order { i: 2, to: 0 }, &b),
            Ok(Some(0))
        );
        assert_eq!(l.c.w[0].ai, "b");
        let i = l.c.w.iter().position(|c| c.t == Widget::Chart).unwrap();
        for expected in [3, 1, 2] {
            apply(&mut l, Kind::C, &Op::Cycle { i }, &b).unwrap();
            assert_eq!(l.c.w[i].w, expected);
        }
        apply(
            &mut l,
            Kind::C,
            &Op::Resize {
                i,
                dw: i32::MAX,
                dh: i32::MIN,
            },
            &b,
        )
        .unwrap();
        assert_eq!(l.c.w[i].w, 3);
        apply(
            &mut l,
            Kind::C,
            &Op::Resize {
                i: 0,
                dw: i32::MAX,
                dh: 0,
            },
            &b,
        )
        .unwrap();
        assert_eq!(l.c.w[0].w, 2);
        let op: Op = serde_json::from_str(r#"{"op":"toggle","t":"chart"}"#).unwrap();
        assert_eq!(
            op,
            Op::Toggle {
                t: Widget::Chart,
                ai: String::new()
            }
        );
    }

    #[test]
    fn 잘못된_번호와_빈_배치와_큰_정수도_안전하다() {
        let b = base();
        let mut l = b.clone();
        for k in [Kind::H, Kind::V, Kind::C] {
            for op in [
                Op::Remove { i: usize::MAX },
                Op::Nudge {
                    i: usize::MAX,
                    dx: i32::MAX,
                    dy: i32::MIN,
                },
                Op::Resize {
                    i: usize::MAX,
                    dw: 1,
                    dh: 1,
                },
                Op::Place {
                    i: 0,
                    x: i32::MIN,
                    y: i32::MAX,
                    w: i32::MAX,
                    h: -1,
                },
                Op::Order {
                    i: 0,
                    to: usize::MAX,
                },
            ] {
                let old = l.clone();
                assert!(apply(&mut l, k, &op, &b).is_err());
                assert_eq!(l, old);
            }
        }
        l.h = Grid {
            c: 0,
            r: i32::MAX,
            w: vec![],
        };
        assert!(!plan(Kind::H, &l.h, usize::MAX, i32::MAX, i32::MIN, true).ok);
        assert_eq!(
            apply(&mut l, Kind::H, &Op::Remove { i: 0 }, &b),
            Err(Deny::Bad)
        );
        l.h = Grid {
            c: 1,
            r: 1,
            w: vec![],
        };
        assert_eq!(
            apply(&mut l, Kind::H, &Op::Remove { i: 0 }, &b),
            Err(Deny::Bad)
        );
        apply(
            &mut l,
            Kind::H,
            &Op::Toggle {
                t: Widget::Tools,
                ai: String::new(),
            },
            &b,
        )
        .unwrap();
        l.h.w[0].x = i32::MAX;
        l.h.w[0].w = i32::MAX;
        assert!(!plan(Kind::H, &l.h, 0, i32::MAX, i32::MIN, false).ok);
        assert_eq!(
            apply(&mut l, Kind::H, &Op::Cols { d: 1, start: false }, &b),
            Err(Deny::Bad)
        );
    }

    #[test]
    fn 위젯마다_보일_ai를_정하고_겹치면_서로_바꾼다() {
        let b = base();
        let mut l = b.clone();
        let add = |l: &mut Layouts, t, ai: &str| apply(l, Kind::H, &Op::Toggle { t, ai: ai.into() }, &b).unwrap().unwrap();
        let auto = l.h.w.iter().position(|c| c.t == Widget::Chart).unwrap();
        let one = add(&mut l, Widget::Chart, "codex");
        let big = add(&mut l, Widget::Trend, "");
        assert_eq!((l.h.w[big].w, l.h.w[big].h), (3, 2));
        apply(&mut l, Kind::H, &Op::Ai { i: auto, ai: "codex".into() }, &b).unwrap();
        assert_eq!((l.h.w[auto].ai.as_str(), l.h.w[one].ai.as_str()), ("codex", ""));
        let ring = l.h.w.iter().position(|c| c.t == Widget::Ring).unwrap();
        assert_eq!(apply(&mut l, Kind::H, &Op::Ai { i: ring, ai: "codex".into() }, &b), Err(Deny::Bad));
    }

    #[test]
    fn 무작위_연산_후에도_항목은_겹치거나_칸을_벗어나지_않는다() {
        let b = base();
        let mut l = b.clone();
        let mut seed = 17u32;
        let mut next = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed
        };
        for k in [Kind::H, Kind::V] {
            for _ in 0..12000 {
                let i = next() as usize % (l.get(k).w.len() + 2);
                let dx = (next() % 7) as i32 - 3;
                let dy = (next() % 7) as i32 - 3;
                let op = match next() % 9 {
                    0 => Op::Toggle {
                        t: [
                            Widget::Ring,
                            Widget::Chart,
                            Widget::Reset,
                            Widget::Pace,
                            Widget::Tokens,
                            Widget::Tools,
                            Widget::Trend,
                            Widget::Trends,
                            Widget::Bars,
                            Widget::Limits,
                            Widget::Heat,
                            Widget::Models,
                        ][next() as usize % 12],
                        ai: format!("{}", next() % 10),
                    },
                    1 => Op::Remove { i },
                    2 => Op::Nudge { i, dx, dy },
                    3 => Op::Resize { i, dw: dx, dh: dy },
                    4 => Op::Cols { d: dx, start: false },
                    5 => Op::Rows { d: dy, start: false },
                    6 => Op::Place {
                        i,
                        x: dx,
                        y: dy,
                        w: (next() % 7) as i32,
                        h: (next() % 4) as i32,
                    },
                    7 => {
                        let p = plan(k, l.get(k), i, dx, dy, next() % 2 == 0);
                        if p.ok && p.w == l.get(k).w[i].w && p.h == l.get(k).w[i].h {
                            assert!(fits(l.get(k), p));
                        }
                        Op::Place {
                            i,
                            x: p.x,
                            y: p.y,
                            w: p.w,
                            h: p.h,
                        }
                    }
                    _ => Op::Base,
                };
                let old = l.clone();
                match apply(&mut l, k, &op, &b) {
                    Ok(selected) => {
                        let g = l.get(k);
                        assert!(!g.w.is_empty());
                        assert!(selected.is_none_or(|i| i < g.w.len()));
                        assert!((1..=12).contains(&g.c) && (1..=8).contains(&g.r));
                        for (i, a) in g.w.iter().enumerate() {
                            assert!(a.x >= 0 && a.y >= 0 && a.x + a.w <= g.c && a.y + a.h <= g.r);
                            for c in &g.w[i + 1..] {
                                assert!(
                                    a.x + a.w <= c.x
                                        || c.x + c.w <= a.x
                                        || a.y + a.h <= c.y
                                        || c.y + c.h <= a.y
                                );
                            }
                        }
                    }
                    Err(_) => assert_eq!(l, old),
                }
            }
        }
    }
}
