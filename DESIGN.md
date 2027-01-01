---
version: alpha
name: UsageMeter
description: 현재 UsageMeter 설정·분석·선 위치 조정 화면의 코드 기반 디자인 규칙을 기록한다.
colors:
  accentLight: "#007aff" # (src/app.css)
  accentDark: "#0a84ff" # (src/app.css)
  accentForeground: "#fff" # (src/app.css)
  backgroundLight: "#ececec" # (src/app.css)
  backgroundDark: "#26252e" # (src/app.css, macos 스킨)
  surfaceLight: "#fff" # (src/app.css, macos 스킨)
  surfaceDark: "#1e1e1e" # (src/app.css, macos 스킨)
  panelLight: "#e9e9e9" # (src/app.css)
  panelDark: "#2c2b35" # (src/app.css)
  panelStrokeLight: "#c4c4c4" # (src/app.css)
  panelStrokeDark: "#484750" # (src/app.css)
  segmentLight: "#e5e5e5" # (src/app.css)
  segmentDark: "#303039" # (src/app.css)
  segmentSelectedLight: "#fff" # (src/app.css)
  segmentSelectedDark: "#626268" # (src/app.css)
  dangerLight: "#d70015" # (src/app.css)
  dangerDark: "#ff453a" # (src/app.css)
  warningLight: "#c45400" # (src/app.css)
  warningDark: "#ff9f0a" # (src/app.css)
  successMacos: "#28cd41" # (src/app.css)
  seriesCoral: "#ee6c75" # (src/lib/palette.json)
  seriesAmber: "#f4b854" # (src/lib/palette.json)
  seriesGreen: "#409332" # (src/lib/palette.json)
  seriesTeal: "#4ab4b7" # (src/lib/palette.json)
  seriesBlue: "#4a82e8" # (src/lib/palette.json)
  seriesLilac: "#dab2f4" # (src/lib/palette.json)
typography:
  sectionTitle:
    fontFamily: '-apple-system, BlinkMacSystemFont, "SF Pro Text", "Apple SD Gothic Neo", "Hiragino Sans", sans-serif' # (src/app.css, 상속)
    fontSize: "13px" # (src/components/Section.svelte)
    fontWeight: 700 # (src/components/Section.svelte)
    lineHeight: "16px" # (src/components/Section.svelte)
  chartTitle:
    fontFamily: '-apple-system, BlinkMacSystemFont, "SF Pro Text", "Apple SD Gothic Neo", "Hiragino Sans", sans-serif' # (src/app.css, 상속)
    fontSize: "13px" # (src/analytics/Card.svelte)
    fontWeight: 600 # (src/analytics/Card.svelte)
    lineHeight: "16px" # (src/app.css, macos body에서 상속)
  sliderLabel:
    fontFamily: '-apple-system, BlinkMacSystemFont, "SF Pro Text", "Apple SD Gothic Neo", "Hiragino Sans", sans-serif' # (src/app.css, 상속)
    fontSize: "12px" # (src/components/Slider.svelte)
    fontWeight: 500 # (src/components/Slider.svelte)
    lineHeight: "15px" # (src/components/Slider.svelte)
  tooltip:
    fontFamily: '-apple-system, BlinkMacSystemFont, "SF Pro Text", "Apple SD Gothic Neo", "Hiragino Sans", sans-serif' # (src/app.css, 상속)
    fontSize: "12px" # (src/components/InfoTip.svelte)
    fontWeight: 400 # (src/components/InfoTip.svelte)
    lineHeight: 1.5 # (src/components/InfoTip.svelte)
  kpi:
    fontFamily: '-apple-system, BlinkMacSystemFont, "SF Pro Text", "Apple SD Gothic Neo", "Hiragino Sans", sans-serif' # (src/app.css, 상속)
    fontSize: "22px" # (src/analytics/Analytics.svelte, src/tokens/Tokens.svelte)
    fontWeight: 700 # (src/analytics/Analytics.svelte, src/tokens/Tokens.svelte)
    lineHeight: "26px" # (src/analytics/Analytics.svelte, src/tokens/Tokens.svelte)
rounded:
  swatch: "2px" # (src/components/ColorPicker.svelte)
  progress: "3px" # (src/analytics/DetailTable.svelte)
  checkbox: "3.5px" # (src/app.css)
  selectedSegment: "4px" # (src/components/Segmented.svelte)
  controlMacos: "5px" # (src/app.css)
  controlBase: "6px" # (src/app.css)
  card: "8px" # (src/app.css, src/components/Section.svelte)
  analyticsCard: "10px" # (src/analytics/Analytics.svelte)
  dialog: "12px" # (src/components/UpdateCommandDialog.svelte)
  dragPanel: "16px" # (src/settings/LineDrag.svelte)
  pill: "999px" # (src/analytics/Analytics.svelte, src/tokens/Tokens.svelte)
spacing:
  tick: "1px" # (src/app.css, macos 컨트롤 세로 패딩)
  inset: "2px" # (src/settings/Settings.svelte, 탭 내부 패딩)
  tight: "3px" # (src/components/Slider.svelte, 라벨과 컨트롤 간격)
  compact: "4px" # (src/components/BAiLayout.svelte, 캡 묶음 간격)
  checkboxLabel: "5px" # (src/components/Toggle.svelte)
  chartTitle: "6px" # (src/analytics/Card.svelte, 아이콘 간격)
  row: "8px" # (src/app.css, .row 간격)
  base: "10px" # (src/app.css, --gap)
  section: "12px" # (src/components/Section.svelte, 패딩·아래 여백)
  analysis: "14px" # (src/analytics/Analytics.svelte, 화면 내부 간격)
  card: "16px" # (src/analytics/Card.svelte, 패딩)
  page: "18px" # (src/analytics/Analytics.svelte, .inner 패딩)
  dragPanelHorizontal: "28px" # (src/settings/LineDrag.svelte)
  dragButtonHorizontal: "30px" # (src/settings/LineDrag.svelte)
  placeholder: "32px" # (src/app.css)
---

## Overview

이 문서는 UsageMeter의 현재 설정·분석·선 위치 조정 화면을 이어 만들기 위한 구현 기록이다. 새 디자인이나 리디자인 제안이 아니다.
분석 범위는 `rust/crates/um-app/ui-src/`이며, 아래 괄호의 경로는 모두 이 디렉터리를 기준으로 한다. 빌드 결과물 `ui/`와 `spikes/`는 근거로 쓰지 않는다.
YAML의 색은 코드에 있는 hex 리터럴만 싣는다. 투명색·혼합식·그라디언트는 불투명 hex로 환산하지 않고 본문에 원문대로 기록한다.
YAML의 typography는 macOS 글꼴 스택 기준이며, Windows에서는 같은 역할에 플랫폼 스택이 상속된다. 간격·반경의 역할 이름은 문서의 분류이며 새 CSS 토큰을 뜻하지 않는다.

- 두 플랫폼 모두 `data-skin="macos"`를 적용한다. OS는 `data-platform`으로 구분하고, 명시 외관은 `data-theme`에 반영한다. (src/App.svelte)
- 설정 화면은 왼쪽 메뉴와 본문(아래 "설정 창 3.0"), 분석 화면은 필터·KPI·차트·상세 표, 선 위치 조정 화면은 투명 오버레이로 구성된다. (src/settings/Settings.svelte, src/analytics/Analytics.svelte, src/settings/LineDrag.svelte)
- 작은 네이티브 설정 컨트롤, 중성 표면, 파란 선택 표시, 색으로 구분한 데이터 계열을 유지한다. (src/app.css, src/components/Segmented.svelte, src/tokens/Tokens.svelte)
- 카드 안의 줄(행·스위치·슬라이더)은 종류가 달라도 모두 얇은 구분선으로 나눈다. (src/app.css)
- 왼쪽 메뉴는 11개(일반, AI와 계정, 솟는 상자, 상자 모양, 상자 여닫기, 색, 테두리 선, 메뉴바, 바탕화면 위젯, 데이터, 정보)이고, 한 메뉴에 하위 화면은 7개를 넘기지 않으며, 하위 화면은 메뉴 아래에 펼치고 접는다. 메뉴 줄은 `16px` 선 아이콘과 `14/20`, 하위 화면은 아이콘 없이 들여 쓴다. 화면 위에 탭 줄을 따로 두지 않는다. 화면 제목 위에는 메뉴 이름을 `12/16` 흐린 글자로 둔다. (src/settings/pages.ts, src/settings/Settings.svelte)
- 왼쪽 메뉴 맨 아래에 "사용량 분석 열기"와 버전을 둔다. 메뉴가 길어져도 늘 보이게 아래에 붙인다. (src/settings/Settings.svelte)
- 한 화면은 한 주제만 다룬다. 설정마다 제자리는 한 곳이다: 사용량 표시 기준은 일반, 테두리 선 숨기기는 선 모양, 색은 모두 색 메뉴, 마우스를 댔을 때 무엇이 열릴지(상자, 버튼, 선 옆 정보 카드)는 상자 여닫기의 여는 방법, 상자를 열면 먼저 나올 보기와 상자 안 단추는 처음 화면과 단추, 그때 나오는 버튼의 모양과 색은 여는 버튼. 영향을 주는 설정은 다른 화면에도 "함께 정하는 설정"으로 겹쳐 둔다. 묶음이 하나뿐이면 화면 제목과 같은 묶음 제목을 쓰지 않는다. (src/settings/pages.ts, src/slime/pages.ts, src/slime/data.ts)
- 바로 쓰는 모양·방법·색 카드는 그 주제 화면의 맨 위에 `Section fold`로 접어 둔다. 찾기로 들어오면 저절로 펼쳐진다. 카드는 그 화면의 값만 바꾼다(고리 모양 카드는 담을 정보를, 고리에 담을 정보 카드는 모양을 건드리지 않는다). 카드가 여덟을 넘거나 성격이 갈리면 `g`로 작은 제목(`13/20 600` 흐린 글자)을 세워 묶는다. 팝업 모양은 슬라임과 떨어진 상자를 나눠 둔다. (src/slime/presets.ts, src/slime/Presets.svelte, src/slime/PageView.svelte, src/components/Section.svelte)
- 색 테마는 `presets.ts`의 `themes` 한 목록이다. 상자 테마(둘 다), 상자의 AI별 색, 자세히 보기 색이 같은 이름과 차례로 쓴다. 테마를 더할 때는 이 목록에만 더한다.
- 상자의 색은 기본이 AI 대표색이다. 사용자가 고른 색 한 벌은 색 > 내 색에 최대 20개 저장한다. 고리를 한 색으로 쓸 때는 마우스를 댄 AI의 고리와 막대만 제 색으로 바뀐다. (src/slime/MyColors.svelte, crates/um-render/src/slime.rs)
- 상자 배치는 설정 창 안의 검은 그림판에서 끌어 고친다. 고른 항목의 크기, 넣을 정보, 전체 크기를 그 아래에 차례로 둔다. 줄 늘리기·줄이기는 그림판 네 변의 +와 -로 하고, 할 수 없으면 단추를 흐리게 한다. 항목마다 오른쪽 위 X로 바로 뺀다. 솟은 상자에서도 항목을 꾹 누르면 같은 방식으로 고친다. (src/slime/Board.svelte, src/slime/Layout.svelte)
- 상자의 메인 색을 끄면 고리·막대·그래프를 흰색 계열로만 그린다. 한도 경고 색과 마우스 올림 색은 각각의 스위치를 따른다. (um-render `shown`, src/slime/art.ts `shown`)

## 설정 창 3.0

설정 창과 분석 창은 `.st` 아래에서 새 규칙을 쓴다(분석 창은 `.st.an`). 선 위치 조정 화면은 이 문서의 나머지 규칙을 그대로 쓴다. 겹치는 값(버튼·입력·Section·Toggle·Slider·Segmented)은 두 창에서 이 절이 우선한다. (src/app.css)

- 창은 `960 x 780`, 최소 `820 x 520`. 왼쪽 메뉴 `216px`에 설정 찾기와 메뉴, 오른쪽 본문만 스크롤한다. 화면 목록은 `src/settings/pages.ts`와 `src/slime/pages.ts`에 있고, 옛 탭 이름으로 열어도 새 화면으로 이어진다.
- 색은 중성만 쓴다. 라이트: 창 `#F3F4F6`, 카드 `#fff`, 글자 `#16181D`·`#4A4F57`·`#646971`. 다크: 창 `#1B1C20`, 카드 `#26282D`, 글자 `#F1F2F4`·`#C6C9CF`·`#9BA0A9`. 켜짐과 선택은 파란 강조색이 아니라 글자색(`--ink`)으로 나타낸다.
- 화면 제목 `20/28 700`, 묶음 제목 `13/20 600`, 항목 `13/20 500`, 설명 `12/20 400`. 12px보다 작은 글자는 쓰지 않는다.
- 카드는 반경 `12px`, 테두리 `1px solid var(--line)`, 좌우 패딩 `20px`. 항목 줄은 최소 `52px`이고 이름은 왼쪽, 조작은 오른쪽이다. 컨트롤 높이 `32px`·반경 `8px`. 그림자는 쓰지 않는다.
- 켜고 끄기는 스위치(`40 x 24`)다. 여러 개를 고르는 표와 묶음만 체크박스를 쓴다.
- 값을 바꿔도 줄이 사라지거나 밀리지 않는다. 지금 값에서 쓰이지 않는 줄은 자리를 지킨 채 흐리게(`disabled`, 불투명도 .45) 두고, 이 기기에 아예 없는 줄만 숨긴다. 둘 중 하나만 쓰이는 줄은 같은 `slot`으로 한 자리를 나눠 쓴다. (src/slime/data.ts `lay`·`usable`·`absent`)
- 화면의 값이 쓰이지 않는 까닭은 제목 아래 설명 자리(높이 `32px` 고정)에 설명 대신 한 가지만 보이고, 오른쪽에 푸는 단추를 둔다. 본문 위에 안내 상자를 끼워 넣지 않는다. 프리셋의 "되돌리기"도 늘 같은 자리에 두고 쓸 수 없으면 흐리게 한다. (src/settings/related.ts `notices`, src/settings/Settings.svelte)
- "함께 정하는 설정"은 다른 화면의 설정을 본문 맨 아래에서 바로 바꾸게 한다. 이름 아래에 "OO 화면에서 더 정하기" 링크를 두고, 줄 목록은 값에 따라 바꾸지 않는다. 링크로 간 화면 위에는 "돌아가기"가 나오고 누르면 보던 위치로 돌아온다. (src/settings/Related.svelte)
- 여러 개를 고르는 체크 묶음은 `.checks`(네 칸, 줄 높이 `32px`)다. 세부 항목 표는 색·테두리 선·상자와 메뉴·분석 열이 모두 `72px`이고 가운데로 맞추며 줄 높이는 `36px`이다. 새로 나온 모델은 이름 옆에 강조색 `12px` 글자로 "새로 나옴"이라 적고, 이어 붙일지 묻는 줄은 그 AI의 항목들 위에 한 줄로 놓는다. (src/app.css, src/settings/pages/SubItems.svelte)
- 색 칸은 모든 화면이 `ColorPicker`(칸 `44 x 28`) 하나를 쓴다. 누르면 폭 `272px` 창이 뜨고 색상표(8열 5줄)와 직접 만들기(색판과 색상 막대)를 같은 높이로 오간다. 아래에 최근에 쓴 색 8칸, 처음 색으로 되돌리기, HEX가 있고 맥에는 시스템 색상 창 단추가 더 있다. 고르면 바로 적용된다. (src/components/ColorPicker.svelte, src/lib/color.ts)
- 새 항목에는 `data-label`을 달고 `pages.ts`의 `find`에 문구 키를 넣어 설정 찾기에 나오게 한다.
- 분석 창은 설정한 테마를 따른다. 밝고 어두움, 재질, 투명도는 상자와 같고 유리일 때도 카드는 94% 불투명하게 둬 글자를 읽히게 한다. 계열 색은 AI 색을 쓰고, 여러 AI를 합친 그림(요일 x 시간대 등)은 강조색 하나의 진하기로 가른다. (src/App.svelte, src/app.css)
- 분석 창 카드: 목록과 묶음(기본, 한도 위주, 습관 위주, 모두)은 `board.svelte.ts` 한 곳에 둔다. 카드마다 그림 형태를 바꿀 수 있고 순서와 표시는 "화면 편집"에서 정한다. 카드 여백 `16px 20px`, 제목 `600`, 축과 범례는 12px 이상. 차트에 마우스를 대면 값 표(`Tip.svelte`)를 띄운다. AI를 늘어놓는 카드는 한 줄에 4개다. (src/analytics)
- 계정 태그: 설정의 "별명·태그"에서 붙이고(20자, 5개까지) 분석 창 위의 태그 칩으로 거른다. 태그가 하나도 없으면 칩 줄을 보이지 않는다. 토큰 화면은 로컬 기록에 계정 구분이 없어 태그로 거르지 않는다.
- Antigravity는 Gemini와 다른 AI다(색 `#66e3e3`). 웹 로그인이 없으므로 계정 화면에는 로그인·계정 추가 단추 대신 연결 상태와 `연결 끊기`·`연결`·`다시 확인`을 두고, 그 아래에 상태에 맞는 안내를 늘 보인다(연결돼 있으면 Gemini 로그인과 별개라는 것과 계정 바꾸는 법). 연결을 끊었거나 한 번도 읽히지 않았으면 계정 화면 밖에서는 보이지 않는다. 한도가 여러 모델 묶음으로 나뉘는 AI는 5시간·주간 앞에도 묶음 이름을 붙인다("Gemini 5시간 잔여"). (src/settings/pages/Login.svelte)
- 솟는 상자의 머리줄 단추(한눈에, 간단히, 자세히)는 보기를 바꿔도 화면의 같은 자리에 있다. 누른 단추를 기준으로 상자를 놓고, 아래쪽에 붙은 상자는 머리줄을 아래에, 오른쪽에 붙은 상자는 단추를 오른쪽 끝에 맞춘다. 단추 폭은 세 보기 가운데 가장 좁은 머리줄에 맞춘다. 커진 상자가 화면을 넘으면 넘은 만큼만 옮긴다. (um-core `layout.rs` `pinned`·`foot`·`head_min`, um-render `slime.rs` `header`)
- 솟는 상자는 어떤 방법으로도 계속 열려 있지 않는다. 설정에서 바꿀 때 3초 보여 주고, 창이 가려져도 앱이 6초 안에 닫는다(`src/slime/Live.svelte`, `um-app/src/slime.rs`).
- 솟는 자리는 연결된 화면을 실제 배치대로 그린 그림에서 변과 꼭짓점을 눌러 고른다. 켠 곳은 글자색(`--ink`), 끈 곳은 `--off`, 쓰지 않는 화면은 흐리게 하고, 화면끼리 이어져 열리지 않는 자리는 그리지 않는다. 화면이 하나면 글자가 붙은 큰 그림을 쓴다. 상자를 열 화면은 테두리 선의 "이 화면에서 쓰기"와 따로 정한다. (src/slime/Screens.svelte, um-core `SlimeConfig::off_at`)
- 버튼 자리와 상자 자리는 따로 정한다. 버튼은 "켜 둔 자리 어디서나"나 "정한 한 곳에서만"(변이나 꼭짓점 하나와 위치 %) 나오고, 상자는 "버튼과 같게", "같은 변의 정한 위치", "버튼과 다르게"(자리와 위치 %) 열린다. 한 곳을 고를 때도 같은 그림을 쓰고 하나만 켜진다. 버튼과 떨어진 상자는 화면을 가로질러 움직이지 않고 제 자리에서 솟으며, 버튼에 마우스를 둔 동안과 떠난 뒤 4초는 닫지 않는다. (um-core `Ctx::button`, `Ctx::landing`)
- 꼭짓점 상자 모양(ㄱ자, 사각형)의 제자리는 팝업 모양이고, 솟는 자리와 한눈에 배치에서도 바꾼다. 바꾸면 꼭짓점에 띄워 보여 준다. (src/slime/data.ts, src/slime/Live.svelte)
- 꼭짓점이 사각형이면 위·아래 배치를 그대로 쓴다. 배치를 따로 두는 것은 ㄱ자뿐이다(`um-core/src/slime/layout.rs`). 맥에만 보인다(`ui.s.slime`이 null이면 숨김).

## Colors

브랜드·강조:

- 공통 강조 `--accent`는 라이트 `#007aff`, 다크 `#0a84ff`, 강조 위 글자 `--accent-fg`는 `#fff`다. (src/app.css)
- 기본 버튼의 `primary`는 강조색이지만, 실제 스킨은 `linear-gradient(#2583ff, #0063e1)`로 덮어쓴다. 기존 네이티브 버튼 표현이다. (src/app.css)
- 서비스 브랜드색은 `providers[].color`·`brandColors[].hex`로 전달된다. 분석 대상에 서비스별 고정 hex 정의가 없으므로 브랜드색을 임의로 확정하지 않는다. (src/lib/api.svelte.ts, src/settings/pages/Line.svelte)

표면·컨트롤 - 실제 macos 스킨:

| 역할 | 라이트 | 다크 | 출처 |
| :-- | :-- | :-- | :-- |
| 창 `--bg` | `#ececec` | `#26252e` | (src/app.css) |
| 카드 `--surface` | `#fff` | `#1e1e1e` | (src/app.css) |
| 카드선 `--surface-stroke` | `rgba(0,0,0,.12)` | `#393939` | (src/app.css) |
| 세그먼트 배경 `--segment-bg` | `#e5e5e5` | `#303039` | (src/app.css) |
| 선택 면 `--segment-selected` | `#fff` | `#626268` | (src/app.css) |
| 컨트롤 `--control` | `#fff` | `#555` | (src/app.css) |
| 호버 `--control-hover` | `#f5f5f5` | `#666` | (src/app.css) |
| 컨트롤선 `--control-stroke` | `rgba(0,0,0,.2)` | `rgba(255,255,255,.06)` | (src/app.css) |
| 프리셋 입력 `--field-bg` | `#fff` | `#262626` | (src/app.css, src/settings/pages/Presets.svelte) |
| 슬라이더 눈금·선·손잡이 | `#b8b8b8` / `#c8c8c8` / `#888` | `#505050` / `#414141` / `#929292` | (src/app.css) |

글자·의미색:

- `--fg`는 라이트 `rgba(0, 0, 0, 0.88)`, 다크 `rgba(255, 255, 255, 0.92)`다. (src/app.css)
- `--fg2`는 라이트 `rgba(0, 0, 0, 0.55)`, 다크 `rgba(255, 255, 255, 0.55)`다. 설명·표 머리글·축에 사용한다. (src/app.css, src/analytics/DetailTable.svelte, src/analytics/ChartBox.svelte)
- `--fg3`는 라이트 `rgba(0, 0, 0, 0.35)`, 다크 `rgba(255, 255, 255, 0.3)`다. 도움말 아이콘과 토큰 차트의 기타 계열에 사용한다. (src/app.css, src/components/InfoTip.svelte, src/tokens/Tokens.svelte)
- 위험 `--danger`는 `#d70015` / `#ff453a`, 경고 `--warn`은 `#c45400` / `#ff9f0a`다. 순서는 라이트 / 다크다. (src/app.css)
- 성공 `--ok` 기본값은 `#248a3d` / `#30d158`이나 macos 스킨이 두 테마 모두 `#28cd41`로 덮어쓴다. 상세 표의 안전 상태가 이 토큰을 쓴다. (src/app.css, src/analytics/DetailTable.svelte)
- 분석 격자 `--grid`는 `color-mix(in srgb, var(--fg) 12%, transparent)`다. (src/analytics/Analytics.svelte)
- 선택 칩은 계열색 `16%` 배경·`50%` 테두리, 호버 배경 `22%`다. 토큰 칩은 계열색 대신 강조색을 사용한다. (src/analytics/Analytics.svelte, src/tokens/Tokens.svelte)

데이터 팔레트:

- 토큰 모델은 전체 `modelOrder` 순서에 `#ee6c75`, `#f4b854`, `#409332`, `#4ab4b7`, `#4a82e8`, `#dab2f4`를 대응시킨다. 필터마다 색을 다시 배정하지 않는다. (src/lib/palette.json, src/tokens/Tokens.svelte)
- 토큰 히트맵 순차색은 `#dce8fc`, `#b6d0f8`, `#8db4f2`, `#6398ec`, `#4a82e8`, `#3462bb`, `#22458a`다. 빈 셀은 `var(--control)`이다. (src/lib/palette.json, src/tokens/Tokens.svelte)
- 한도 히트맵은 선택한 서비스색 또는 강조색에 데이터 농도를 적용하며, 빈 셀은 `--fg2`의 `0.12` 불투명도다. 토큰 히트맵과 구별한다. (src/analytics/Analytics.svelte, src/analytics/Heatmap.svelte)
- 선 위치 조정 손잡이는 메뉴 `#ff9500`, Dock `#32ade6`을 사용한다. (src/settings/LineDrag.svelte)

## Typography

- macOS 스택은 `-apple-system, BlinkMacSystemFont, "SF Pro Text", "Apple SD Gothic Neo", "Hiragino Sans", sans-serif`다. (src/app.css)
- Windows 스택은 `"Segoe UI Variable Text", "Segoe UI", "Malgun Gothic", "Yu Gothic UI", sans-serif`다. 웹폰트 선언은 없다. (src/app.css)
- 기본 `--fs: 13px`, `--fs-small: 11px`, `--fs-title: 15px`이며 macos 스킨의 `--fs-title`은 `13px`다. (src/app.css)
- body 기본 행간은 `1.4`, 실제 스킨 행간은 `16px`다. 본문 굵기는 별도 숫자 토큰이 없고 `font` shorthand의 기본 굵기를 따른다. (src/app.css)
- 설정 Section 제목은 `13px / 16px`, 굵기 `700`; 차트 제목은 `13px`, 굵기 `600`이다. (src/components/Section.svelte, src/analytics/Card.svelte)
- 분석 화면 제목은 기본 `20px / 700`, 스킨에서 크기·행간이 `17px / 20px`가 된다. (src/analytics/Analytics.svelte)
- KPI는 `22px / 26px`, 굵기 `700`이다. 보조 설명은 한도 보기에서 `10px`도 사용한다. (src/analytics/Analytics.svelte, src/tokens/Tokens.svelte)
- 버튼·select는 스킨에서 `12px / 16px`, 캡션은 `11px / 13px`다. (src/app.css)
- 슬라이더 라벨은 `12px / 15px`, 굵기 `500`; 툴팁은 `12px / 1.5`, 굵기 `400`이다. (src/components/Slider.svelte, src/components/InfoTip.svelte)
- 차트 공통 축과 선 차트 범례는 `10px`다. 숫자 열·입력에는 `font-variant-numeric: tabular-nums`를 쓴다. (src/analytics/ChartBox.svelte, src/analytics/LineChart.svelte, src/analytics/DetailTable.svelte, src/components/NumField.svelte)
- 내보내기 파일명은 `11px / 15px ui-monospace, Menlo, Consolas, monospace`다. (src/settings/pages/Export.svelte)
- 업데이트 명령은 `12px / 1.5 ui-monospace, SFMono-Regular, Menlo, monospace`다. (src/components/UpdateCommandDialog.svelte)

## Layout

- 전역 `box-sizing: border-box`, html·body의 margin `0`, height `100%`를 사용한다. (src/app.css)
- 공통 `.row`는 gap `8px`, 기본 최소 높이 `28px`, 실제 스킨 최소 높이 `20px`다. `.grow`는 `flex: 1; min-width: 0`이다. (src/app.css)
- 분석 페이지는 높이 `100vh`, 스크롤 가능하며 내부 최소 폭 `604px`, 패딩 `18px`, 세로 gap `14px`다. 가운데 최대 폭 컨테이너는 정의하지 않는다. (src/analytics/Analytics.svelte)
- 한도 KPI는 균등 `4열`, gap `12px`; 첫 차트 행은 `330px minmax(0, 1fr)`, 다음 행은 균등 `2열`, gap `14px`다. (src/analytics/Analytics.svelte)
- 토큰 KPI는 기본 `5열`, `.four` 상태는 `4열`; 차트는 균등 `2열`, gap `14px`다. (src/tokens/Tokens.svelte)
- 차트 Card는 패딩 `16px`, 내부 gap `8px`, 기본 높이 `250px`다. 한도 선 차트는 `260px`, 토큰 추이 카드는 `290px`를 전달한다. (src/analytics/Card.svelte, src/analytics/Analytics.svelte, src/tokens/Tokens.svelte)
- 내보내기 폼은 라벨 `88px`와 가변 열, 열 gap `12px`·행 gap `8px`; 파일 목록은 `3열`, gap `6px 16px`다. (src/settings/pages/Export.svelte)
- 메뉴바 설정은 `2열`, 스킨 gap `6px 10px`; 모서리 설정은 `2열`, 열 gap `16px`·행 gap `4px`다. (src/settings/pages/MenuBar.svelte, src/settings/pages/Corner.svelte)

## Elevation & Depth

- 기본 컨트롤은 `1px solid var(--control-stroke)`, 스킨 버튼 그림자는 `0 1px 1px #0002`다. (src/app.css)
- 분석 `--card-border`는 `1px solid transparent`다. 일반 분석 카드에 별도 그림자 선언은 없다. (src/analytics/Analytics.svelte, src/analytics/Card.svelte)
- 포커스는 `2px solid var(--accent)`, outline-offset `1px`다. 슬라이더는 개별 입력 대신 그룹 `:focus-within`에 `2px` 강조 외곽선을 둔다. (src/app.css, src/components/Slider.svelte)
- 툴팁은 그림자 `0 4px 14px rgba(0, 0, 0, 0.18)`, z-index `1000`이다. (src/components/InfoTip.svelte)
- 색 선택 팝업은 그림자 `0 8px 24px rgba(0, 0, 0, 0.22)`, z-index `1000`이다. (src/components/ColorPicker.svelte)
- 업데이트 대화상자는 그림자 `0 12px 32px rgba(0, 0, 0, 0.25)`, 배경막 `rgba(0, 0, 0, 0.28)`, z-index `1000`이다. (src/components/UpdateCommandDialog.svelte)
- 선 위치 조정 중앙 패널은 `rgba(20, 20, 22, 0.78)` 표면과 `0 10px 30px rgba(0, 0, 0, 0.35)` 그림자, 전체 막은 `rgba(0, 0, 0, 0.22)`다. (src/settings/LineDrag.svelte)

## Shapes

- 컨트롤 공통 반경 `--r-control`은 기본 `6px`, 스킨 `5px`; 설정 카드 `--r-card`는 `8px`다. (src/app.css)
- 설정 패널은 `5px`, 탭 띠는 `7px`, 선택 탭은 `5px`; 공통 세그먼트 선택 면은 `4px`다. (src/settings/Settings.svelte, src/components/Segmented.svelte)
- 분석 `--card-r`은 `10px`; 모달은 `12px`; 선 위치 조정 패널은 `16px`다. (src/analytics/Analytics.svelte, src/components/UpdateCommandDialog.svelte, src/settings/LineDrag.svelte)
- 체크박스는 `3.5px`, 진행 막대는 `3px`, 색 견본은 `2px`, 필터 칩은 `999px`, 색 점은 `50%`다. (src/app.css, src/analytics/DetailTable.svelte, src/components/ColorPicker.svelte, src/analytics/Analytics.svelte)
- 토큰 순위 막대는 높이 `8px`·반경 `4px`, 채움 끝은 `0 4px 4px 0`; 히트맵 셀은 높이 `14px`·반경 `2px`다. (src/tokens/Tokens.svelte)

## Components

버튼·입력:

- 스킨 버튼은 최소 높이 `20px`, 패딩 `1px 8px`; 기본 스킨 이전 값은 최소 높이 `26px`, 패딩 `4px 12px`다. 비활성 버튼 opacity는 `0.45`다. (src/app.css)
- 숫자·텍스트 입력은 스킨에서 높이·최소 높이 `20px`, 패딩 `1px 6px`, 배경 `--segment-bg`다. 프리셋 입력만 `--field-bg`로 바뀐다. (src/app.css, src/settings/pages/Presets.svelte)
- select는 높이 `20px`, 패딩 `1px 24px 1px 8px`, 오른쪽 SVG 선택 표시를 사용한다. (src/app.css)
- `NumField`는 가운데 정렬·폭 `56px`이며 두 자리 숫자와 datalist를 제공한다. (src/components/NumField.svelte)
- `Toggle`은 이름과 달리 실제 `mac` 클래스에서 체크박스가 글자 앞에 온다. 체크박스는 `14px` 정사각형, 라벨 gap `5px`, 최소 행 높이 `16px`다. (src/components/Toggle.svelte, src/app.css)
- 체크박스 배경은 라이트 `linear-gradient(#fff, #ededed)`, 다크 `linear-gradient(#606060, #505050)`다. 체크하면 강조색과 SVG 체크를 쓴다. (src/app.css)
- `Slider`는 라벨 위·컨트롤 아래 구조, gap `3px`, 패딩 `4px`; 숫자 폭 `48px`, 손잡이 `8px × 20px`, 스테퍼 폭 `13px`다. (src/components/Slider.svelte)

내비게이션·선택:

- `Segmented`는 `radiogroup`·`radio`·`aria-checked`, 스킨에서 전체 폭과 균등 버튼을 사용한다. 선택 면은 `--segment-selected`, 글자는 `--fg`다. (src/components/Segmented.svelte)
- 분석의 기준 전환은 폭 `210px`, 버튼 최소 높이 `26px`, 글자 `13px / 20px`, 굵기 `600`이다. 기간 선택과 별도 위계를 갖는다. (src/analytics/Analytics.svelte)
- 필터 칩은 패딩 `3px 10px`, gap `5px`, 색 점 `8px`다. 한도 보기의 데이터 없는 칩은 opacity `0.5`로 안내 동작을 유지한다. (src/analytics/Analytics.svelte, src/tokens/Tokens.svelte)

카드·차트·표:

- `Section`은 제목·선택 도움말·본문 슬롯을 묶고, `Card`는 아이콘·제목·설명·차트 슬롯을 묶는다. Card 설명은 최대 `2줄`로 자른다. (src/components/Section.svelte, src/analytics/Card.svelte)
- `ChartBox`는 실측 폭·높이가 양수일 때 SVG를 그린다. 한도 보기에는 도넛·가로 막대·시간대 막대·잔여량 선·기간 막대·요일 히트맵이 있다. (src/analytics/ChartBox.svelte, src/analytics/Analytics.svelte)
- 도넛 안쪽 반지름은 바깥의 `0.62`배, 잔여량 선 두께는 `1.8`, 격자선 두께는 `1`, 세로 점선은 `2 3`이다. (src/analytics/Donut.svelte, src/analytics/LineChart.svelte)
- 토큰 추이는 쌓은 막대, 비교는 순위 가로 막대, 구성·프로젝트는 단색 막대, 활동 시간은 히트맵으로 표시한다. (src/tokens/Tokens.svelte)
- 상세 표는 가로 스크롤 래퍼와 `nowrap`, 숫자 고정 폭을 사용한다. 머리글 패딩 `0 14px 6px 0`, 셀 패딩 `4px 14px 4px 0`, 항목 최소 폭 `170px`다. (src/analytics/DetailTable.svelte)
- 빈 분석 카드는 최소 높이 `220px`와 가운데 정렬 설명을 사용한다. 로컬 기록 동의는 모달이 아니라 Section을 사용한 인라인 영역이다. (src/analytics/Analytics.svelte, src/tokens/Tokens.svelte, src/tokens/Consent.svelte)

도움말·색 선택·대화상자·배치 편집:

- `InfoTip`은 호버·키보드 포커스로 열고 Escape로 닫는다. 아이콘 영역 `16px`, SVG `14px`, 팝업 최대 폭 `min(300px, calc(100vw - 16px))`, 패딩 `7px 10px`다. (src/components/InfoTip.svelte)
- macOS 색 선택은 네이티브 패널을 호출하고 Windows는 `ColorPicker`를 사용한다. Windows 팝업 폭 `252px`, 색 격자는 `10열 × 20px`, gap `3px`, HEX 입력 폭 `64px`다. (src/settings/pages/Line.svelte, src/components/ColorPicker.svelte)
- macOS 색상 칸은 `44px × 24px`, 테두리 `3px solid #777`; Line의 내부선은 `inset 0 0 0 1px #252525`다. (src/settings/pages/Line.svelte, src/settings/pages/SubItems.svelte)
- 업데이트 명령 대화상자는 폭 `min(420px, 100%)`, 패딩 `20px`, 확인 버튼 최소 폭 `72px`다. 확인 버튼만 닫기 동작을 제공한다. (src/components/UpdateCommandDialog.svelte)
- `BAiLayout`은 왼쪽 옵션과 오른쪽 폭 `209px` 미리보기, 프리셋 `2열`을 사용한다. 스킨에서는 줄바꿈 없이 배치한다. 그림 크기는 `209 × 133`이다. (src/components/BAiLayout.svelte, src/components/BSegDiagram.svelte)
- 배치 그림은 클릭 토글·더블클릭 단독 선택·Enter/Space 토글을 제공한다. 선 두께 `7`, 히트 영역 두께 `16`, 불가 opacity `0.12`, 선택 가능 opacity `0.6`이다. (src/components/BSegDiagram.svelte)
- 선 위치 조정은 선 두께 `2px`, 히트 영역 `30px`, 중앙 버튼 최소 높이 `48px`를 사용한다. 일반 설정 버튼 크기로 축소하지 않는다. (src/settings/LineDrag.svelte)
- `Icon`은 macOS 시스템 심볼 마스크를 시도하고, 나머지는 `currentColor` SVG 선 아이콘으로 표시한다. 기본 크기는 `14px`, 대체 SVG 선 두께는 `1.8`이다. (src/analytics/Icon.svelte, src/lib/symbols.ts)

## Do's and Don'ts

다음 공통 규칙은 사용자 작업 지침이다. 코드에서 추출한 현재 값과 구별하며, 이번 문서 작성으로 화면을 변경하지 않는다.

- 기존 브랜드·분위기·팔레트를 유지하고 고칠 부분만 고친다.
- 차트·도식 색은 `/Volumes/WWhaleFe/BKCWorks/LLM/tools/palette.py`가 우선이다. 현재 토큰 화면의 연결은 `palette` 스크립트와 `src/lib/palette.json`에서 확인된다. (package.json, src/tokens/Tokens.svelte)
- 한글이 주인 화면은 본문 `400~500`, 제목·강조 `600~700`, 작은 한글은 굵기를 낮추지 않고 크기를 키운다. 최소 `12px`다. 이 수치는 사용자 지침이며 코드 전체가 충족한 현재 토큰은 아니다.
- 보라 그라디언트·글로우·이모지 라벨 같은 AI 티 나는 장식을 새로 넣지 않는다.
- 테마색은 기존 CSS 변수를 재사용하고, 서비스·항목 색은 전달받은 색을 유지한다. (src/app.css, src/analytics/Analytics.svelte)
- 기존 네이티브 버튼·체크박스 그라디언트를 장식 금지 규칙을 이유로 일괄 제거하지 않는다. (src/app.css)
- 체크박스를 슬라이드 스위치로 바꾸거나 모든 선택을 파란 배경으로 통일하지 않는다. 현재 스킨의 선택 면·체크 표시를 따른다. (src/components/Toggle.svelte, src/components/Segmented.svelte, src/app.css)
- 탭·라디오·그림의 ARIA 상태, 키보드 조작, 포커스 표시, 비활성 동작을 보존한다. (src/settings/Settings.svelte, src/components/Segmented.svelte, src/components/BSegDiagram.svelte, src/app.css)
- 정보 밀도와 스크롤 구조를 유지하고, 존재하지 않는 모바일 메뉴나 별도 브랜드 장식을 추측하여 추가하지 않는다. (src/settings/Settings.svelte, src/analytics/Analytics.svelte)

## Responsive Behavior

- 화면 폭 미디어 쿼리는 `max-width: 860px`다. 한도 보기의 두 차트 그리드를 모두 단일 열로 바꾼다. (src/analytics/Analytics.svelte)
- 토큰 보기도 `max-width: 860px`에서 차트를 단일 열, 기본 KPI를 `3열`로 바꾼다. `.kpis.four`는 더 높은 선택자 우선순위로 `4열`을 유지한다. (src/tokens/Tokens.svelte)
- 한도 KPI는 좁은 폭에서도 `4열`이며, 분석 내부 최소 폭 `604px`를 유지한다. 그보다 작은 창을 위한 별도 재배치 규칙은 없다. (src/analytics/Analytics.svelte)
- 설정 탭 폭은 `clamp(3px, 1vw, 10px)` 패딩으로 조절한다. 별도 모바일 브레이크포인트는 없다. (src/settings/Settings.svelte)
- 토큰 필터·칩과 로그인 계정 행은 flex-wrap을 허용한다. 상단 공통 설정 행과 스킨의 배치 편집 상자는 줄바꿈하지 않는다. (src/tokens/Tokens.svelte, src/settings/pages/Login.svelte, src/settings/TopArea.svelte, src/components/BAiLayout.svelte)
- 툴팁은 창 가장자리 `8px`과 대상 간격 `6px`을 고려한다. 색 팝업은 가장자리 `8px`과 대상 간격 `4px`, 예상 크기 `252 × 330`으로 위·아래 위치를 고른다. (src/components/InfoTip.svelte, src/components/ColorPicker.svelte)
- 다크 모드는 `prefers-color-scheme: dark`를 따르되 `data-theme="light"`는 제외하고, `data-theme="dark"`는 강제 적용한다. 실제 스킨 오버라이드까지 확인한다. (src/app.css, src/App.svelte)
- 선 위치 조정은 resize 시 창 폭·높이를 다시 읽고, 좌우 Dock에서는 손잡이·선 방향을 바꾼다. (src/settings/LineDrag.svelte)

## Iteration Guide

1. 대상 해시 화면과 스킨·플랫폼·테마·언어 조건을 먼저 확인한다. 공통 스킨이 적용된 최종 규칙을 기준으로 한다. (src/App.svelte, src/app.css)
2. 기존 Section·Card·Segmented·Toggle·Slider 등에서 필요한 구조를 찾고, 화면의 기존 컨테이너에 조합한다. (src/components/Section.svelte, src/analytics/Card.svelte, src/components/Segmented.svelte, src/components/Toggle.svelte, src/components/Slider.svelte)
3. 공통 색·글꼴·반경 변수와 해당 화면의 간격·크기를 재사용한다. YAML 분류명을 새 CSS 변수로 오인하지 않는다. (src/app.css, src/settings/Settings.svelte, src/analytics/Analytics.svelte)
4. 데이터 계열색의 출처를 구분한다. 토큰은 공용 팔레트·전체 모델 순서를, 한도는 전달받은 서비스·항목 색을 따른다. (src/tokens/Tokens.svelte, src/analytics/Analytics.svelte)
5. 수정 범위 안에서 한글 가독성 지침을 적용한다. 현재 작은 글자와의 차이는 Known Gaps를 참고하며 전체 화면을 일괄 재설계하지 않는다.
6. 라이트·다크, macOS·Windows 글꼴, 한국어·영어·일본어, 좁은 창, 긴 이름, 비활성·빈 데이터·선택·포커스 상태를 확인한다. (src/app.css, src/settings/Settings.svelte, src/components/InfoTip.svelte, src/analytics/Analytics.svelte)
7. 화면 코드를 바꾸는 작업에서는 `npm run check`와 `node --test tests/layout.test.mjs`로 검증한다. 테스트가 미리보기 파일을 쓰는 점도 확인한다. (package.json, tests/layout.test.mjs)
8. 디자인 규칙 자체가 승인되어 바뀐 경우에만 이 문서의 해당 값과 출처를 함께 갱신한다. 현재 구현과 사용자 지침을 섞어 새 토큰으로 기록하지 않는다.

## Known Gaps

- 기본 CSS와 macos 스킨 값이 공존한다. 예를 들어 컨트롤 반경 `6px / 5px`, 제목 토큰 `15px / 13px`, body 행간 `1.4 / 16px`이므로 기본 선언만 읽으면 실제 화면과 달라진다. (src/app.css)
- 같은 반경 `8px`이 `--r-card`와 Section의 리터럴에, `10px`은 분석 `--card-r`와 배치 그림의 `rx`에 흩어져 있다. 전역 반경 단계로 통합된 상태는 아니다. (src/app.css, src/components/Section.svelte, src/analytics/Analytics.svelte, src/components/BSegDiagram.svelte)
- 간격 `8px`, `12px`, `14px`가 여러 컴포넌트에 반복되지만 공통 간격 토큰은 `--gap: 10px`만 정의된다. YAML spacing은 현황 분류다. (src/app.css, src/components/Section.svelte, src/analytics/Card.svelte, src/analytics/Analytics.svelte)
- 흰색 `#fff`와 `#ffffff`가 표면·선택 면·강조 글자·팔레트 seam/surface 등에 중복된다. 역할과 스킨을 보지 않고 같은 변수로 합치면 안 된다. (src/app.css, src/lib/palette.json)
- `palette.series`의 이름별 값과 `palette.order` 배열이 같은 색을 중복 보관한다. 토큰 순위 막대의 중성 `#94a3b8`도 팔레트 `neutral.border`와 같은 리터럴이다. (src/lib/palette.json, src/tokens/Tokens.svelte)
- 한도 차트는 서버 색, 토큰 차트는 공용 팔레트, 선 위치 조정은 로컬 고정색을 사용한다. 공용 팔레트 우선 지침이 모든 기존 그림에 통일 적용된 상태는 아니다. (src/analytics/Analytics.svelte, src/tokens/Tokens.svelte, src/settings/LineDrag.svelte)
- `11px` 캡션과 `10px` 축·보조 문구는 사용자 지침의 한글 최소 `12px`보다 작다. 문서는 이를 숨기거나 이미 개선된 값으로 기록하지 않는다. (src/app.css, src/analytics/ChartBox.svelte, src/analytics/Analytics.svelte, src/tokens/Tokens.svelte)
- 본문 굵기의 숫자 토큰과 별도 한글 글꼴 토큰은 없다. 플랫폼 스택의 한글 폴백을 사용한다. (src/app.css)
- `Toggle`에 스위치용 기본 CSS가 남아 있지만 실제 마크업은 항상 `mac` 클래스를 사용하고 가상 손잡이를 숨긴다. 스위치 CSS를 현재 컴포넌트 외형으로 오인하지 않는다. (src/components/Toggle.svelte)
- `.kpis.four`의 좁은 폭 동작은 일반 `.kpis`와 다르다. 설정 그리드·상단 행에는 별도 폭 브레이크포인트가 없다. (src/tokens/Tokens.svelte, src/settings/TopArea.svelte, src/settings/pages/Corner.svelte, src/settings/pages/MenuBar.svelte)
- 팝업·툴팁·대화상자에 z-index `1000`이 각각 선언되고, 그림자도 개별 리터럴이다. 전역 elevation 토큰이나 겹침 순서 체계는 없다. (src/components/InfoTip.svelte, src/components/ColorPicker.svelte, src/components/UpdateCommandDialog.svelte)
- 기존 업데이트 상태에는 이모지 문자열이 있고 후원 버튼에는 하트가 있다. 새 장식 금지 지침과 현재 구현을 구별한다. (src/settings/TopArea.svelte, src/settings/pages/Support.svelte)
- 네이티브 심볼·색상 패널·Rust에서 전달되는 브랜드색의 최종 외형은 이 소스 범위만으로 확정할 수 없다. 외부 구현 값을 추측해 추가하지 않는다. (src/analytics/Icon.svelte, src/components/ColorPicker.svelte, src/lib/api.svelte.ts)

## 위젯, 선 옆 정보 창, 바탕화면 위젯 (3.0)

- 상자와 정보 카드(선 옆, 메뉴바·트레이 아이콘)는 모두 `um-render`의 `render_item`으로 그린다. 새 위젯은 여기 한 곳에만 만든다.
- 솟는 상자와 선 옆 정보 카드는 내용이 같아 함께 켜지지 않는다(`mode`가 `line`이면 정보 카드, 아니면 상자). 고르는 곳은 여는 방법 한 곳이다.
- 메뉴바 정보 카드는 상자와 따로 켜고 끈다. 상자를 끄게 만들지 않는다. 보일 내용(한눈에, 간단히, 자세히, 글자로)은 아이콘의 카드가 `cardView`, 선 옆 카드가 `lineView`로 따로 고른다. 글자로 볼 때의 항목도 아이콘 카드는 `menuShow*`, 선 옆 카드는 `lineInfo`로 따로이고, 다른 보기에서는 자리를 지키고 흐려진다. (src/settings/CardView.svelte)
- 글자로 보는 카드는 상자와 같은 바탕, 글꼴, 글자색에 고리와 막대, 차트 없이 글자만 둔다. AI 이름 줄(`14/600`, 색 점 7pt, 요금제와 갱신 시각은 `12` 흐린 글자) 아래에 한도마다 한 줄(`13`, 높이 20pt)을 두고 이름, %, 남은 시간, 리셋 시각의 열을 모든 AI에서 맞춘다. %는 상자의 경고 색을 따르고, 끈 항목은 열까지 없앤다. 선에서 가리킨 AI는 그 줄에 옅은 바탕을 깔아 알리고 크기는 바꾸지 않는다. (um-render `text_card`)
- 위젯 글씨는 가장 작은 크기에서도 12px이다. 자리가 모자라면 글씨를 줄이지 않고 이름 → % → 색 점 차례로 줄여 적거나 눈금을 뺀다.
- 여러 AI를 한 그림에 그릴 때만 AI 색으로 가른다. AI 하나를 보는 위젯은 상자의 색 설정을 따른다.
- 유리 재질: 상자 전체를 독과 같은 맥 유리(`NSGlassEffectView`, 비공개 변형 3번, 같은 배경에서 독과 색이 같음) 한 장으로 채우고, 솟는 윤곽을 비공개 `_setPath:`로 그대로 넘겨 굴절이 순간마다 그 모양을 따라가게 한다. 색은 위에 덮지 않고 유리에 물들인다(`tintColor`). 어두운 유리는 투명도 0%에서 검정 16%, 60%에서 0%(독과 같음), 밝은 유리는 흰색 42%에서 30%까지다. 테두리에는 흰 선(1.5pt)과 안쪽으로 번지는 흰 빛을 두고 화면 끝에 닿은 변에는 넣지 않는다. 빛의 세기(`glow` 0~200%, 기본 40%)와 너비(`glowW` 2~30pt, 기본 9pt)는 설정에서 고른다. 글자와 그림 둘레에는 반경 1.8pt 그림자(어두운 유리는 검정, 밝은 유리는 흰색)를 둘러 읽히게 한다. 비공개 이름이 없는 맥은 흐린 바탕에 색 40%, 50%로 대신하고 그림자와 빛은 없다. 칸은 유리를 겹치지 않고 어두운 유리에서는 검정 16%, 밝은 유리에서는 흰색 30%로 나눈다. 어두운 유리 위 AI 색은 흰색을 15% 섞는다.
- 상자의 모양(모서리에서 솟기, 떨어진 상자)과 재질(색, 유리)은 서로 다른 설정이고 한쪽을 바꿔도 다른 쪽은 그대로다. 재질 이름에 "슬라임"을 쓰지 않는다.
- 눌러서 여는 버튼(`Open::Click`): 자리(화면 끝에 붙이기, 살짝 띄우기)와 모양(길쭉하게, 동그랗게, 길고 얇게, 화살표)을 상자 모양과 따로 고른다. 어떤 조합이든 마우스가 닿은 화면 끝에 두고(띄우면 기본 6pt), 화면 끝 자체를 눌러도 열린다. 보이는 동안은 Dock과 메뉴바 위층에 두어 그 자리의 앱이 함께 눌리지 않게 한다. 색은 하나로 채우고 화살표 안에 다른 색 심을 넣지 않는다. (um-core `Ctx::tap`)
- 색 직접 고르기: 상자 바탕(`bg`)과 버튼(`tapColor`)은 저마다 켜고 끈다. 끄면 재질의 기본색, 버튼은 상자와 같은 색이다. 글자와 그림은 바탕 휘도에 맞춰 흰색이나 검은색으로 저절로 바뀐다(`config::pale`). 유리에는 고른 색을 물들이고 투명도 0%면 그 색 그대로다. 메뉴바와 같은 색 재질에는 쓰지 않는다. 분석 창 바탕은 이 색을 따르지 않는다.
- 설정끼리 얽힌 곳(`settings/related.ts`): 화면 아래 "함께 정하는 설정"에서 다른 화면의 값을 그 자리에서 바꾸거나 그 화면으로 간다. 다른 설정 때문에 이 화면의 값이 쓰이지 않으면 맨 위에 까닭과 푸는 설정을 함께 둔다. 새 설정이 다른 화면에 영향을 주면 이 표에 더한다.
- 프리셋 한 벌(`kit`)은 모양, 재질, 고리, 색, 여는 방법을 모두 채워 앞서 고른 벌이 남지 않게 한다. 솟는 자리와 단축키 글쇠는 건드리지 않는다. 색이 주제가 아닌 벌은 AI마다 다른 색을 쓴다. "내 프리셋"은 같은 화면 위에 두고, 자리와 화면, 단축키, 메뉴바를 뺀 상자 설정 전부를 배치까지 담는다. "내 색"과 같은 줄 모양을 쓰고, 이름은 그 줄에서 바로 고친다(Enter 저장, Esc 취소, 비우면 그대로). (src/slime/MySets.svelte)
- 왼쪽·오른쪽 상자는 세로로 다시 쌓는 것이 기본이고, `vTurn`을 끄면 위·아래의 가로 배치를 그대로 쓴다.
- 보기는 한눈에, 간단히, 자세히 셋이다. 간단히는 AI의 이름, %, 3pt 막대만 두고 어느 자리에서나 같은 모양이다. 누르면 자세히로 간다. 같은 그림을 "간단히 보기" 항목으로 배치에 넣을 수 있다.
- 한눈에, 간단히, 자세히의 배치는 저마다 한 화면이고, 그래프 기준도 따로 한 화면이다. 간단히와 자세히는 칸 배치 대신 보일 AI, 차례, 한 줄에 놓을 수(자세히는 보일 한도까지)를 고른다. 배치판에서 AI를 끌거나 화살표 키로 차례를 바꾸고, X나 "보일 AI"로 숨긴다. 배치판 높이는 AI 수로만 정해 값을 바꿔도 아래 줄이 움직이지 않는다. 뜬 상자에서도 한눈에처럼 꾹 눌러 고치며, 고치는 동안만 AI마다 칸(`ItemKind::Part`)으로 나눠 그린다. 보기마다 따로 저장하고 한눈에 배치나 "세부 항목"의 메뉴 칸과 서로 영향을 주지 않는다. 정보 카드도 같은 값을 쓴다. AI는 하나 이상 남는다. (um-core `ViewSet`, src/slime/ViewBox.svelte)
- 가로와 세로처럼 배치가 다른 변으로 넘어갈 때는 옛 내용을 0.06초에 흐리고, 상자 모양이 거의 맞으면 새 내용을 상자에 붙인 채 0.12초에 나타나게 한다. 항목을 하나씩 날려 보내지 않는다. 네 변은 같은 빠르기로 움직이고, 새 그림은 가려진 동안 여러 틀에 나눠 그린다. Dock 앞뒤 순서는 다 넘어간 뒤에 바꾼다.
- 메뉴바 메뉴는 자주 하는 일(상자, 분석, 새로고침), 바로 바꾸는 설정(상자, 모양과 색, 보이는 정보, 테두리 선, 알림), 계정과 앱 순서다. 묶음 안은 흐린 제목으로 나눠 한 번만 펼치게 하고, 이모지는 쓰지 않는다. 테두리 선 묶음은 선을 켰을 때만 보인다.
- 편집 닫기 단추: 상자를 꾹 눌러 편집하는 동안에만 상자 바깥에 뜬다. 어느 재질에서나 빨간 바탕(`#D92D20`, 마우스를 올리면 `#B42318`)에 흰 글씨다. 상자에서 색 바탕을 쓰는 단추는 이것뿐이다. (um-render `render_done`)
- 위젯의 앞뒤 화살표는 AI 이름 줄에 맞추고 글자를 가리지 않는다. 크기는 칸 크기를 따른다.
- 따라오기는 한 가지다. 가장자리를 따라 움직이면 바로, 다른 가장자리로 가면 멈췄을 때 따라오고 마우스보다 늦지 않는다.
- 윗줄 단추(한눈에, 자세히, 설정, 닫기)는 폭과 상관없이 설정한 한 가지 모양(기본 아이콘, 또는 글자)만 쓴다. 글자가 들어가지 않는 좁은 상자만 아이콘으로 바꾼다. 상자의 둥근 모서리에서 5pt 떨어지게 들인다. "단추 묶음" 항목의 모양은 따로 고른다.
- 이름표: 글자 없는 단추(윗줄, 단추 묶음, 그래프 화살표, 닫기)에 마우스를 0.4초 두면 뜬다. 높이 24pt 알약 모양, 12pt 글씨, 비치지 않는 바탕(어두운 상자 `#2B2D32`, 밝은 상자 흰색)이다. 단추 아래 4pt에 두고, 단추 묶음의 윗줄만 아랫줄을 가리지 않게 위에 둔다. 설정·분석 창의 아이콘 단추는 `title`로 시스템 이름표를 쓴다. (um-render `render_tip`)
- 메뉴바와 만나는 방법(재질과 따로 고르며, 한쪽을 바꿔도 다른 쪽은 그대로다): 글자 뒤로 솟기는 상자 색(검은색, 유리) 그대로 화면 맨 위부터 채우고 메뉴 글자를 그 위에 남긴다. 메뉴 글자가 검은 배경 그림에서는 상자도 밝은 색으로 바꾼다. 메뉴바에서 이어지기는 메뉴바 아래에서 시작한다. "메뉴바와 같은 색" 재질은 뒤의 실제 화면이 비치는 유리에 메뉴바 평균색을 옅게 물들인다(배경 그림을 늘여 깔지 않는다).
- Windows의 솟는 상자: 그림과 배치, 움직임은 맥과 같은 코드로 만든다. 다른 것은 기기에 맞춘 것뿐이다. 모서리는 창 모서리와 같은 12px, 재질은 검은색(기본)과 작업 표시줄 색 두 가지, 유리와 흐림은 없고 투명도만 있다. 작업 표시줄은 맥의 Dock 자리로 다루어 기본이 "뒤로 솟기"다. 위쪽에 둔 작업 표시줄은 메뉴바로 다룬다. 작업 표시줄 색에 아래쪽이면 줄 바로 위에서 이어져 자란다. 트레이 아이콘은 왼쪽 클릭이 상자, 오른쪽 클릭이 메뉴다. Windows에서만 다른 설정 문구는 `win.<키>`로 둔다. (um-platform `win/slime.rs`, `soft.rs`, um-app `slime.rs` `env_of`)
- 상자 윤곽을 재는 간격은 모서리 반지름의 1/4(3~6pt)이다. 이보다 성기면 12px 모서리가 각져 보인다. (um-core `slime/motion.rs`)
- 맥 위젯(13종): 실제 크기는 작게 164, 보통 344×164, 크게 344×344pt이고 안쪽 여백은 16pt다. 글자는 머리줄 13 굵게, 본문 12, 눈금 11, 큰 값 26(또는 22)만 쓴다. AI 하나를 보는 위젯은 머리줄 앞에 그 AI의 색 점을 둔다. 값이 없는 줄도 같은 자리를 비워 두어 옆 칸과 높이가 어긋나지 않게 한다. 큰 크기는 그림을 늘이지 않고 정보를 더한다. 여러 AI의 합(토큰)에는 어느 AI의 색도 쓰지 않는다. (crates/um-app/widgets/Sources/Views.swift)
- 설정 미리보기: 상자 모습에 영향을 주는 설정을 바꾸면 상자가, 버튼 설정을 바꾸면 버튼이 떠서 바로 바뀌고, 마지막으로 바꾼 뒤 5초가 지나면 가라앉는다. 켜 둔 자리 가운데 설정 창을 가장 덜 가리는 곳에 띄운다. 솟는 자리, 메뉴바와 Dock, 배치 화면에서는 고치는 자리에 띄운다.
- 바탕화면 위젯은 앱이 창으로 띄우지 않는다. WidgetKit 확장(`um-app/widgets`)으로 만들어 배치, 크기, 빼기를 macOS에 맡긴다. 글꼴, 바탕, 여백은 시스템 값을 쓰고 AI 색만 앱과 맞춘다.
- 목록 위젯(한도, 초기화 차례, 모델)은 `list`, 하루 막대는 `day_bars`로 함께 그린다. 자리가 모자라면 덧글, 막대 차례로 뺀다.
- 하루 막대는 오늘만 색을 주고 나머지는 흐리게 둔다. 시간대 지도는 색 하나의 진하기로만 가른다.
