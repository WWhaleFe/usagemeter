# UsageMeter

**English** → [README.en.md](README.en.md)

화면 **테두리에 색 띠**로 Claude · Gemini · Antigravity · Codex(ChatGPT 플랜) · Grok · Muse · Kimi의 남은 사용량을 보여주는 macOS 메뉴바 오버레이 위젯.
사용량을 쓸수록 띠가 짧아져서, 창을 열지 않고도 곁눈질로 잔여량을 파악할 수 있다.

> A macOS menu-bar overlay that shows your remaining Claude / Gemini / Antigravity / Codex / Grok / Muse / Kimi usage as colored bands along the screen edges.

> **v3.0.0에서 크게 바뀌었습니다.** 화면 가장자리에서 솟는 상자, 새 설정 창과 분석 창, 맥 위젯이 생겼습니다. 2.x에서 업데이트하면 설정·로그인·기록이 이어지고, 쓰던 테두리 선도 그대로 나옵니다.

> 🦀 **v2.0.0부터 Rust로 새로 만들었습니다.** 기능과 화면은 1.5.0과 같게 옮겼고, 평상시 메모리가 약 100 MB에서 13~36 MB로 줄었습니다. 1.5.0에서 그대로 업데이트하면 설정·로그인·이력이 이어집니다.

## ⬇️ 다운로드 (macOS)

**🍺 Homebrew (권장)**

```sh
brew install --cask wwhalefe/tap/usagemeter
```

업데이트:

```sh
brew update && brew upgrade --cask usagemeter
```

실행 중인 앱을 종료해 새 버전으로 교체한 뒤 다시 켭니다(설정·로그인은 유지). `brew update`를 함께 실행해야 새 버전이 바로 보입니다 — Homebrew는 탭을 하루 한 번만 자동 갱신합니다.
삭제: `brew uninstall --cask usagemeter`(앱만). 설정·사용 기록·로그인 정보·로그인 시 자동 실행 항목까지 모두 지우려면 `brew uninstall --zap --cask usagemeter`.
탭([WWhaleFe/homebrew-tap](https://github.com/WWhaleFe/homebrew-tap))은 30분마다 새 릴리스를 확인해 자동으로 따라갑니다.

> 💡 zip으로 이미 설치해 `already an App` 오류가 나면 `brew install --cask --force wwhalefe/tap/usagemeter`로 덮어쓰세요(설정·로그인은 유지).

> 💡 설치나 업데이트 중에 `Error: Refusing to load cask wwhalefe/tap/usagemeter from untrusted tap wwhalefe/tap.` 오류가 나면, 최신 Homebrew가 공식 저장소가 아닌 탭을 한 번 신뢰로 등록하라는 뜻입니다. 아래를 한 번만 실행하면 이후에는 다시 묻지 않습니다(UsageMeter만 허용하려면 `brew trust --cask wwhalefe/tap/usagemeter`).
> ```sh
> brew trust wwhalefe/tap
> brew update && brew upgrade --cask usagemeter
> ```

> 🗑 zip으로 직접 설치했다면 메뉴바 아이콘에서 종료한 뒤 `응용 프로그램`의 `UsageMeter.app`을 휴지통으로 옮기세요. 설정·기록까지 지우려면 `~/Library/Application Support/UsageMeter` 폴더와, `~/Library/WebKit`·`~/Library/HTTPStorages`·`~/Library/Caches` 안에서 이름이 `com.usagemeter.app` 또는 `UsageMeter`로 시작하는 항목(로그인 정보·캐시)도 지웁니다. 설정에서 "Mac 로그인 시 자동 실행"을 켰었다면 `~/Library/LaunchAgents/UsageMeter.plist`도 지우세요.

**직접 받기**

**[최신 릴리스 받기 (Releases)](https://github.com/WWhaleFe/usagemeter/releases/latest)** — `UsageMeter-vX.X.X.zip` 다운로드 → 압축 해제 → 앱을 **응용 프로그램**으로 드래그.
유니버설 바이너리(애플실리콘 + 인텔), macOS 14+.

> ⚠️ 아직 애플 공증(notarize) 전이라 zip으로 설치하면 첫 실행 시 **우클릭 → 열기**가 필요합니다(Homebrew 설치는 필요 없음). 안 열리면 시스템 설정 → 개인정보 보호 및 보안에서 "그래도 열기".

> 🪟 **Windows 버전**은 [usagemeter-windows](https://github.com/WWhaleFe/usagemeter-windows) 저장소에서 Microsoft Store 출시를 준비하고 있습니다. 시험판 설치 파일도 그 저장소의 Releases에 있습니다.

<br>

## ✨ 주요 기능

- **솟는 상자(v3.0.0)** - 마우스를 화면 가장자리나 꼭짓점에 대면 사용량 상자가 솟고, 가장자리를 따라 마우스를 따라온다. 바로 열기, 눌러서 열기, 키를 누른 채 열기, 단축키 중에 고른다. 보기는 **한눈에 · 간단히 · 자세히** 셋이고, 상자를 꾹 누르면 그 자리에서 항목의 자리와 크기를 바꾼다. 모양(슬라임, 떨어진 상자)과 재질(검정, 메뉴바 색, 유리), 고리, 색을 따로 고르거나 프리셋으로 한 번에 바꾼다.
- **Muse와 Kimi(v3.7.0)** - Muse 앱(muse.ai)의 주간 한도와 Kimi 글로벌판(kimi.ai)의 월간 한도를 보여 준다. 무료 계정으로 확인했다. Muse Code와 Kimi 중국판(kimi.com)은 지원하지 않는다.
- **실제 기간대로 보이는 한도(v3.7.0)** - 24시간, 7일처럼 한도의 기간을 실제 길이대로 적는다. Grok은 지금 쓸 수 있는 모드와 Grok Build의 한도를 나눠 보여 준다. **세부 항목**에서 모델별 한도를 모두 볼지 빠듯한 것만 볼지 고르고, 모델 이름이 바뀌면 옛 색과 기록을 새 이름에 이어 붙인다.
- **나눠서 정리한 설정과 상자 테마(v3.6.0)** - 배치, 메뉴바, 정보 카드 설정을 주제마다 따로 고른다. 프리셋을 상자 모양과 쓰임별로 묶고, **상자 테마**에서 상자의 AI별 색과 자세히 보기 색을 한 번에 맞춘다. 저장한 프리셋과 색의 이름을 바꿀 수 있고, **AI와 계정**에서 Antigravity 연결을 끊거나 다시 잇는다.
- **간단히·자세히 배치 고치기와 내 프리셋(v3.5.0)** - 간단히와 자세히도 상자에서 AI를 꾹 눌러 끌면 차례가 바뀌고, X를 누르면 숨는다. **간단히 배치**와 **자세히 배치** 화면에서는 한 줄에 놓을 수와 보일 AI, 보일 한도까지 고른다. 지금 상자 설정은 **프리셋**에 이름을 붙여 저장해 두고 언제든 다시 쓴다. 메뉴바 정보 카드에는 글자만 있는 새 모양을 넣었다.
- **흔들리지 않는 설정 화면(v3.3.0)** - 값을 바꿔도 설정 줄이 사라지거나 밀리지 않는다. 지금 쓰이지 않는 항목은 그 자리에서 흐려지고, 까닭은 제목 아래에 나온다. 서로 이어진 설정은 다른 화면으로 가지 않고 바로 바꾸며, 이름 아래 글자를 누르면 더 자세히 정하는 화면으로 간다. **세부 항목** 표를 한눈에 들어오게 줄였고, 색 고르기 창에 색상표, 직접 만들기, 최근에 쓴 색, 되돌리기를 넣었다.
- **색과 자리 직접 정하기(v3.2.0)** - 상자 바탕색과 여는 버튼 색을 따로 고른다(**재질**, **여는 버튼**). 글자는 고른 색에서 잘 읽히는 쪽으로 저절로 바뀐다. 버튼 안에 화살표나 점을 넣을 수도 있다(**여는 버튼 > 버튼 안 화살표**). **솟는 자리**에서 버튼이 정한 한 곳에서만 나오게 하고, 상자는 버튼과 같은 곳이나 다른 곳에서 열리게 할 수 있다. 설정을 바꾸면 상자나 버튼이 떠서 바로 보여 준다. 설정 창 왼쪽 아래에서 사용량 분석을 바로 연다.
- **모니터마다 여는 자리 고르기(v3.1.0)** - 모니터가 여럿이면 설정의 **솟는 상자 > 솟는 자리**에 실제 배치 그대로 그림이 나온다. 모든 화면, 주 화면만, 고른 화면만 가운데 고르고, 모니터마다 변과 꼭짓점을 눌러 켜고 끈다. 모니터끼리 이어진 곳에서는 열리지 않는다. **식별하기**를 누르면 화면마다 번호가 뜬다.
- **맥 위젯(v3.0.0)** - 바탕화면과 알림 센터에 사용량 위젯을 둔다.
- **화면 테두리 오버레이** — 잔여율만큼 색 띠가 채워지고, 쓸수록 앵커에서부터 깎인다.
- **멀티 AI** — Claude(코랄) · Gemini(블루) · Antigravity(하늘) · Codex(틸) · Grok(회색) · Muse(남보라) · Kimi(분홍). 기본은 같은 레일에 **겹쳐서** 표시(급한 띠가 위), 옵션을 켜면 AI별로 선을 나눠 표시.
- **AI별 여러 계정(v2.3.0)** - 설정의 **로그인** 탭에서 서비스마다 계정을 최대 5개까지 추가한다(예: 개인·회사 Claude). 계정마다 로그인 정보가 따로 저장되고, 테두리 선·색·배치·이름도 따로 정한다.
- **화면 분할** — 메뉴바선/Dock선으로 화면을 나누고 원하는 영역(메뉴바만, Dock만 등)의 둘레를 감싼다. 경계선은 화면 위에서 직접 드래그로 조정.
- **세그먼트 배치** — 가로 4개(상단/메뉴바선/Dock선/하단) + 세로 좌우 각 3구간을 인터랙티브 다이어그램에서 클릭해 선택. 한 줄로 이어진 조합만 허용, 모양 프리셋 원클릭.
- **모서리 표현** — 영역별 모서리 곡률(경계 연결 토글), 가로선 끝 위/아래 둥글게, 스쿱(오목 감싸기) 모서리, 노치 감싸기(자동 감지).
- **해상도·기기 자동 대응** — 해상도·배율이나 모니터 구성이 바뀌면 테두리가 새 화면에 맞게 자동으로 다시 그려진다. 노치 있는 MacBook은 첫 실행 시 노치 감싸기·상단 곡률이 기기에 맞게 자동 설정되고, 해상도가 바뀌면 노치는 실기기 감지값으로·곡률은 해상도 비율로 자동 조정된다(메뉴 "이 기기에 맞춤"으로 언제든 재적용).
- **겹침 렌더링** — **기본은 모든 선이 겹친다**: 공유 구간을 급한(잔여 최소) 띠가 맨 위로 쌓아 그려, 부분적으로 모양이 달라도 겹쳐 보인다. **"겹침 구간 굵기 분할" 옵션을 켜야만** 겹치는 구간을 공유자 수만큼 나눠 나란히 표시하며, 이때도 네 모서리에서 각 선이 같은 깊이로 이어진다. 선 굵기는 최대 15까지, 굵기 전환은 수백 pt에 걸쳐 평활되어 눈치챌 수 없다.
- **메뉴바** — 잔여율 링 아이콘(기준 AI 선택) + 아이콘 옆 %(AI별) + 드롭다운 정보 카드(고대비, 라이트/다크 자동)에 5시간·주간·모델별 주간 잔여·리셋 카운트다운·소진 예측.
- **구독 플랜·모델별 사용량** — AI 이름 옆에 구독 플랜 뱃지(예: Claude `Max (5x)`), 그리고 5시간(현재 세션)·주간(모든 모델)·모델별 주간(예: `Fable`) 잔여를 함께 표시. 서버가 주는 항목만 자동 표시된다.
- **분석 대시보드(v1.5.0 개편)** - 메뉴/설정의 "분석 보기"로 열림. 기간(1일·3일·주간·한달)별로 요약(누적·일평균·가장 활발한 시간·한도 도달), **AI별 소비 비중**, **시간대별 사용 패턴**, **잔여량 추이**(리셋이 보이는 선 그래프), **기간별 소비 추이**, **요일 × 시간대 히트맵**, **세부 항목 상세 표**(현재 잔여·기간 소비·리셋 횟수·리셋 전 평균 사용률·한도 도달·소진 속도·소진 예상)를 본다. 상단 칩으로 **전체 AI 비교** 또는 **AI 하나**를 고르면, 모든 차트가 그 AI의 세부 항목(5시간·주간·모델별 한도) 기준으로 바뀌고 항목 칩으로 일부만 볼 수 있다. 세부 항목 기록은 1.5.0부터 쌓이며, 그 전 이력은 5시간 항목만 되살려 보여준다.
- **외형(라이트/다크/시스템)** — 기기 설정을 따르거나 라이트·다크를 직접 선택. 메뉴·설정·호버 색이 테마에 맞게 바뀐다.
- **AI 표시 순서** — 드롭다운·호버·메뉴바 % 표시 순서를 통일해서 조절.
- **알림** — 사용률 75/90/95% 도달 시 macOS 알림.
- **버전 표시·업데이트** — 메뉴바 팝업 하단과 설정 창 상단에 현재 버전이 보이고, **"업데이트 확인"** · **"최신 버전 내려받기"**(다운로드 폴더로 바로 받아 Finder에서 표시) · **"릴리스 페이지 열기"** 버튼을 제공한다. 앱 시작 시와 24시간마다 GitHub 릴리스를 자동 확인해 새 버전이 있으면 알림을 보낸다(같은 버전은 1회만, 자동 확인은 끌 수 있음). 설치(압축 해제 후 응용 프로그램으로 이동)는 직접 해야 한다.
- **가벼운 메모리 사용(v1.2.6)** — 메뉴바에 상주하며 사용량만 갱신하는 평상시에는 **약 100MB**를 쓴다(이전 버전은 1.5GB 이상). 설정·분석 창을 열어 쓰고 나면 **150~200MB대**가 된다(SwiftUI 창 메모리가 바로 반환되지 않는다). 유휴 CPU는 사실상 0%. 자세한 내용은 [MEMORY-REPORT.md](MEMORY-REPORT.md) 참고.
- **테두리 임시 숨기기** — 메뉴바에서 "테두리 숨기기" 토글로 오버레이(사용량 표시)를 잠시 껐다 켤 수 있다(저장 안 됨). 설정의 **"앱 시작 시 테두리 숨기기"**를 켜면 실행할 때마다 숨긴 상태로 시작한다(v1.2.7).
- **호버 정보(v1.2.7)** — 테두리 색 띠나 메뉴바 아이콘·% 근처에 커서를 올리면 사용량 패널을 띄운다. 둘 다 설정에서 각각 끌 수 있다. 테두리 호버는 반응할 영역을 **변(상·하·좌·우) 전체** 또는 **꼭짓점 구간만**(길이 조절)으로 고를 수 있고, 메뉴바 호버 영역은 아이콘이 있는 디스플레이의 실제 메뉴바 높이·화면 폭에 맞춰 잡는다.
- **세부 항목별 색상·차감 표시(v1.4.1)** — 설정의 **세부 항목** 탭에서 AI별 5시간·주간·모델별 한도(예: Antigravity `Claude and GPT`, Claude `Fable`)의 잔여·차감 %를 항목별로 본다. 색상 겹침을 켜면 테두리 바 한 줄에 항목별 색이 겹쳐 그려져 **색마다 자기 한도만큼 따로 차감**되고(잔여량이 적은 색이 위), 항목별 색과 바·메뉴 표시 여부를 고를 수 있다. 드롭다운·호버에도 같은 색 점이 붙는다. Codex(ChatGPT)는 5시간·주간에 더해 서버가 주는 경우 코드 리뷰·모델별 추가 한도도 세부 항목이 된다. 로그아웃·조회 실패 중에도 마지막으로 읽은 항목으로 설정을 고칠 수 있다(v1.5.0).
- **멀티 모니터 — 디스플레이별 테두리(v1.2.8)** — 연결된 모든 화면에 테두리가 그려지고, 화면마다 선·화면 분할·배치·모서리·노치를 따로 설정한다. 설정 창 상단에서 편집할 화면을 고르고, 화면별로 테두리를 끄거나 한 화면의 설정을 다른 화면에 복사할 수 있다. 새로 연결한 화면은 주 화면 설정을 복사해 그 화면에 맞게(노치·곡률) 조정한 값으로 시작하고, 이후 설정은 모니터별로 기억된다. 언어·메뉴바·AI 색 등은 모든 화면 공통.
- **편의** — 로그인 탭(AI별 로그인/로그아웃), 자동 갱신 주기(1분~2시간+직접 입력), 프리셋 10개 + 기본 상태 저장, Mac 로그인 시 자동 실행(설정의 **계정** 맨 위), 한국어/English/日本語. 설정·분석 창이 열려 있는 동안엔 Dock 아이콘으로 다시 불러올 수 있다.
- 모든 설정은 저장되어 재시작해도 유지된다.

## 🧩 동작 원리

- 로그인 세션이 살아있는 **WKWebView 안에서 in-page `fetch`** 로 사용량을 읽어 Cloudflare를 통과한다(curl/URLSession은 403).
- Claude: `GET /api/organizations/{uuid}/usage` (5시간·주간 + `limits`의 모델별 `weekly_scoped` 버킷) + `rate_limit_tier`로 플랜 판별. Gemini: 웹·앱에서 쓴 양을 `gemini.google.com/usage` DOM(사용률 % + 리셋 시각)에서 읽는다. Antigravity(3.4.0부터 Gemini와 분리): Antigravity CLI(`agy`)가 설치·로그인돼 있으면 `agy -p /usage --output-format json`으로 한도 묶음(Gemini 모델, Claude·GPT 모델)을 읽고 `~/.gemini/antigravity-cli`의 변화를 감지하면 바로 갱신한다. 한쪽을 못 읽어도 다른 쪽 값으로 대신하지 않는다. 모델과 묶음의 이름은 자주 바뀌므로 색·이력은 서버가 준 번호로 저장하고 이름은 보이는 데만 쓴다. Codex: chatgpt.com 세션으로 공식 대시보드가 쓰는 내부 API(`backend-api/wham/usage`) 호출.
- **웹뷰는 최소한만 띄운다(v1.2.6)** — Claude·Codex는 `fetch`만 쓰므로 서비스 페이지를 로드하지 않고 **해당 오리진에 속한 빈 문서**만 띄운다(쿠키·Cloudflare 통과는 그대로). DOM을 읽어야 하는 Gemini는 **조회할 때만 웹뷰를 만들었다가 곧바로 파기**한다(5분 주기에서 4~6초만 존재). 그 결과 웹뷰가 쓰던 약 1.1GB가 **약 26MB**로 줄었고, 아래 오버레이 개선과 합쳐 상주 시 앱 전체가 **약 1.5GB → 약 100MB**가 됐다.
- 오버레이는 borderless 투명 창(클릭 통과, 메뉴바·일반 앱 위 레벨)에 SwiftUI **Canvas** 로 그린다. **화면 중앙을 덮지 않도록 가장자리·선만 감싸는 얇은 스트립 창들(오목 프레임)로 구성**되어, App Store·Music·TV·Books·System Settings·웹 Apple Pay 등 화면 중앙에 뜨는 결제·설치·인증 버튼(Touch ID 포함)을 가리지 않는다(v1.2.2 — macOS의 오버레이 방지 동작 회피). 각 스트립은 **자기 크기만큼의 Canvas**에 그리기 원점만 옮겨 화면 전체 좌표로 그린다(v1.2.6 — 화면 한 장짜리 레이어 백스토어를 스트립마다 잡던 문제 해결). 테두리는 세그먼트 그래프로 모델링되고, 겹침 구간은 경로 트림 스팬으로 계산해 가우시안 평활로 굵기를 섞는다.
- 쿠키는 `WKWebsiteDataStore.default()`(로컬)에만 저장되고 **외부로 전송하지 않는다**.

## 🚀 실행 (개발)

전체 Xcode 없이 Command Line Tools의 Swift만으로 실행된다. **macOS 14+**.

```sh
swift run UsageMeter
```

메뉴바 아이콘 → **AI 로그인 / 로그아웃**(또는 설정창 로그인 탭)에서 로그인하면 사용량이 표시된다.

## 📦 앱으로 패키징

```sh
./build-app.sh          # 유니버설 UsageMeter.app 생성 (아이콘 = icon.png)
open UsageMeter.app
```

- 메뉴바 전용 앱(Dock 아이콘 없음, LSUIElement).
- 유니버설 바이너리: arm64 + x86_64를 `lipo`로 결합(Xcode 불필요).
- ad-hoc 서명이라 첫 실행 시 **우클릭 → 열기** 가 필요할 수 있다.
- `.app` 은 `swift run` 과 쿠키·설정 저장소가 분리되므로 앱에서 새로 로그인해야 한다.

## 🗂 프로젝트 구조

```
usagemeter/
  Package.swift
  build-app.sh                  .app 패키징 (유니버설, icon.png → .icns)
  icon.png                      앱 아이콘 원본
  Sources/UsageMeter/
    main.swift / AppDelegate.swift
    OverlayFrameController.swift  가장자리를 감싸는 얇은 스트립 창들(투명·클릭통과) 구성
    BorderView.swift            Canvas 렌더 + SegmentChainShape(세그먼트 그래프)
    OverlaySettings.swift       공유 설정(영속화)
    Localization.swift          한/영/일 문자열
    Providers.swift / WebSession.swift / ProviderManager.swift
    AgyIntegration.swift        Antigravity CLI(agy) 쿼터 조회 + FSEvents 실시간 감지(v1.3.0)
    StatusBarController.swift   메뉴바
    MenuInfoCardView.swift      드롭다운 정보 카드(고대비·플랜/모델 표시)
    SettingsView.swift / SettingsWindowController.swift
    SupportView.swift           후원 탭(GitHub Sponsors + 카카오페이 QR)
    AnalyticsView.swift / AnalyticsWindowController.swift   분석 대시보드
    AnalyticsModel.swift   분석 계산(소비·리셋·창 사용률·소진 속도)
    DockPresence.swift          창 열림 시 Dock 아이콘 표시
    LineDragOverlay.swift       경계선 화면 드래그 조정
    HistoryStore.swift / MiniChartView.swift / NotificationManager.swift
    RefreshScheduler.swift
    UpdateChecker.swift         버전 확인·최신 릴리스 내려받기
    LoginWindowController.swift / PopupWebView.swift / HoverInfoController.swift
  .github/FUNDING.yml           저장소 스폰서 버튼
  MEMORY-REPORT.md              메모리 점유 조사·최적화 기록 (v1.2.6)
  PROGRESS.md                   개발 진행 기록
```

## ⚠️ 참고

- claude.ai / gemini / chatgpt.com 의 비공식 엔드포인트·DOM에 의존하므로, 상대가 구조를 바꾸면 조회가 깨질 수 있다.
- ChatGPT의 **일반 대화** 한도는 어디에도 노출되지 않아 모니터링할 수 없다 — 대신 같은 플랜의 **Codex(에이전트) 사용량**을 지원한다.
- Gemini 조회는 아직 실험적이다.

## 📄 라이선스

[MIT](LICENSE)
