//! 솟는 상자(3.0): 화면 가장자리에서 솟는 정보 상자의 순수 계산. OS·그리기 코드는 없다.
//! 확정 시안 `docs/design-mockups/v3/app.js`를 옮긴 것이라 이름과 순서를 되도록 맞췄다.
//!
//! - `config` 상자 설정과 기본 배치(파일 `slime.json`)
//! - `edit` 배치 편집: 추가·삭제·이동·크기와 미리보기
//! - `layout` 자리 계산: 메뉴바·Dock·노치를 피한 상자 자리와 항목 자리
//! - `motion` 용수철과 점액 윤곽
//! - `track`  마우스·단축키로 열고 닫는 상태
//!
//! 좌표는 모두 화면 안 pt(왼쪽 위 원점, y는 아래로).

pub mod config;
pub mod edit;
pub mod layout;
pub mod motion;
pub mod track;

/// [왼쪽, 위, 오른쪽, 아래]
pub type Rect = [f64; 4];
