//! 메뉴바나 작업 표시줄의 색을 가로로 나눠 담은 띠. 상자를 "메뉴바와 같은 색"으로 물들일 때 쓴다.

/// 띠를 줄여 담는 칸 수(가로).
pub const CELLS: usize = 48;

/// 왼쪽부터 `CELLS`칸의 RGBA.
#[derive(Debug, Clone, PartialEq)]
pub struct Strip { pub rgba: Vec<u8> }

impl Strip {
    /// 띠의 평균색(0~1).
    pub fn mean(&self) -> [f64; 3] {
        let cells = self.rgba.as_chunks::<4>().0;
        std::array::from_fn(|i| cells.iter().map(|p| p[i] as f64).sum::<f64>() / cells.len() as f64 / 255.0)
    }

    /// 검은 글자가 어울리는 밝은 띠인지.
    pub fn light(&self) -> bool {
        let sum: f64 = self.rgba.as_chunks::<4>().0.iter().map(|p| 0.2126 * p[0] as f64 + 0.7152 * p[1] as f64 + 0.0722 * p[2] as f64).sum();
        sum / (self.rgba.len() as f64 / 4.0) > 150.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 밝기로_글자색을_고른다() {
        assert!(Strip { rgba: vec![240; 8] }.light());
        assert_eq!(Strip { rgba: vec![0, 255, 0, 255, 255, 255, 0, 255] }.mean(), [0.5, 1.0, 0.0]);
        assert!(!Strip { rgba: vec![21, 14, 93, 255] }.light());
    }
}
