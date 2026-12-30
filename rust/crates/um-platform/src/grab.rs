//! 상자의 버튼 위에서 누른 클릭을 다른 창보다 먼저 받을지 정한다(Windows `win::grab`의 판단 부분).

/// 마우스 단추를 누르거나 뗀 일. `time`은 ms, 자리는 화면 px.
#[derive(Clone, Copy)]
pub struct Button { pub bit: u8, pub down: bool, pub x: f64, pub y: f64, pub time: u32 }

pub struct Grab {
    /// 받을 자리의 가운데와 반지름.
    pub spot: Option<(f64, f64, f64)>,
    /// 앱에 알릴 단추: 누르고 있는 것과, 아직 알리지 않은 새 클릭.
    pub held: u8,
    pub fresh: u8,
    /// 누름을 가져와서 떼는 것도 가져와야 하는 단추.
    taken: u8,
    /// 마지막으로 가져온 누름.
    last: Option<Button>,
}

impl Grab {
    pub const fn new() -> Self { Self { spot: None, held: 0, fresh: 0, taken: 0, last: None } }

    /// 이 일을 다른 창에 넘기지 않을지. `double`은 두 번 누르기로 보는 시간(ms).
    pub fn take(&mut self, b: Button, double: u32) -> bool {
        if !b.down {
            let ours = self.taken & b.bit != 0;
            self.taken &= !b.bit;
            self.held &= !b.bit;
            return ours;
        }
        let on = self.spot.is_some_and(|(x, y, r)| (b.x - x).hypot(b.y - y) <= r);
        // 버튼을 두 번 누르면 두 번째 클릭은 이미 버튼이 사라진 자리에 떨어진다. 앱에 알리지 않고 버린다.
        let again = self.last.is_some_and(|l| b.time.wrapping_sub(l.time) <= double && (b.x - l.x).hypot(b.y - l.y) <= 16.0);
        if on {
            self.held |= b.bit;
            self.fresh |= b.bit;
        }
        if on || again {
            self.taken |= b.bit;
            self.last = Some(b);
        }
        on || again
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(down: bool, x: f64, time: u32) -> Button { Button { bit: 1, down, x, y: 1070.0, time } }

    #[test]
    fn 버튼_위의_클릭만_누름과_뗌을_함께_가져온다() {
        let mut g = Grab { spot: Some((900.0, 1070.0, 16.0)), ..Grab::new() };
        assert!(g.take(at(true, 905.0, 0), 500));
        assert_eq!((g.held, g.fresh), (1, 1));
        // 누른 사이 상자가 열려 버튼이 사라져도 떼는 것은 가져온다.
        g.spot = None;
        assert!(g.take(at(false, 905.0, 80), 500));
        assert_eq!(g.held, 0);
        // 옆의 프로그램 단추는 바로 눌린다.
        g.spot = Some((900.0, 1070.0, 16.0));
        assert!(!g.take(at(true, 960.0, 100), 500) && !g.take(at(false, 960.0, 150), 500));
    }

    #[test]
    fn 두_번_누르기의_두_번째는_버리고_그_뒤는_넘긴다() {
        let mut g = Grab { spot: Some((900.0, 1070.0, 16.0)), ..Grab::new() };
        assert!(g.take(at(true, 900.0, u32::MAX - 50), 500) && g.take(at(false, 900.0, u32::MAX - 10), 500));
        (g.spot, g.fresh) = (None, 0);
        assert!(g.take(at(true, 901.0, 150), 500) && g.take(at(false, 901.0, 200), 500));
        assert_eq!((g.held, g.fresh), (0, 0));
        assert!(!g.take(at(true, 901.0, 900), 500) && !g.take(at(false, 901.0, 950), 500));
    }

    #[test]
    fn 먼저_누르고_있던_단추를_떼는_것은_넘긴다() {
        let mut g = Grab { spot: Some((900.0, 1070.0, 16.0)), ..Grab::new() };
        assert!(!g.take(at(false, 900.0, 0), 500));
    }
}
