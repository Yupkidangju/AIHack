# V04-P8 Desktop 화면과 선택 검증

[게임플레이 후속](audit/audit_report_60_remediation.md)은 공개 응답에 blockedMoves, overload, prayer, underfoot을 추가한다. 아이템 선택과 방향 선택을 분리하고 TakeOff의 letter를 해당 슬롯의 물건과 연결한다. 행동은 현재 actionId로만 실행한다.

2026-12-13 KST · Windows x64 · [재감사 53](audit/audit_report_53.md) · [공통 세션](V04_P7_SESSION.md) · [빌드](../BUILD_GUIDE.md) · [행동표](V04_BEHAVIOR.md)

P7 차단 항목 A52-IMP-01·02와 A52-DBG-01은 감사 53에서 해소됐다. A52-IMP-03은 이 단계에서 시정했다. A50-CAT-01의 [미확인 아이템 23종과 DemiLich](V04_P6_CATALOG.md)는 별도 HOLD다. 실물 키보드는 비차단 후속, A44-DBG-01은 P9, A41-DBG-01은 P0 유지보수로 유지한다.

## 감사 56

[재감사 56](audit/audit_report_56.md)이 A55-IMP-01 해소와 P8 통과를 확인했다. A54·55 회귀를 보존한다. A56-DBG-01은 [P9 실행기](V04_P9_EXCHANGE.md)에서 비차단으로 시정했다.

## 감사 55 시정 기준

[감사 55](audit/audit_report_55.md)에서 감사 54의 세 건은 해소됐다. A55-IMP-01은 보호된 두 저장을 둔 새 호스트의 실제 WebView2에서 재현한다. 모든 생성 경로는 game_new 전에 game_view의 최신 writeProtected와 error를 확인한다. 취소 시 생성 설정·세션·요청 번호·파일 보존, Load는 선택한 슬롯에만 승인, 저장 없이 계속할 때는 진행 손실 경고와 원본 보호, 빈 슬롯이 있을 때는 정상 저장이 기준이다.

재로딩 직후의 키 입력 검사는 턴 표시와 지도의 키보드 초점 복귀를 모두 기다린 뒤 S를 한 번만 보낸다. 충돌 이후 버튼 상태와 바이트 보존 판정은 그대로 유지한다.

## 감사 54 시정 기준

[감사 원본](audit/audit_report_54.md)에서 A52-IMP-03은 해소됐다. A54-DBG-01은 quick과 alternate 각각에서 외부 저장 교체 → 충돌 → 재조회·WebView 재로딩 → 재저장 거절 → 다른 슬롯 보관 → 명시적 Load 복구를 비교한다. A54-DBG-02는 잠금 뒤 빈 슬롯·같은 버전·변경된 버전을 나눠 확인한다. 재조회와 불러오기를 구분하고 자동 재전송하지 않는다. A54-IMP-01은 Pack, Actions, ? 전체 명령의 상태 단어 검색을 일치시킨다. 화면의 턴, 세션·리비전, 디스크 바이트와 실제 선택을 검사한다.

[감사 54 시정 기록](audit/audit_report_54_remediation.md)에 현재 판정과 저장 재현 절차를 기록한다. 아래 집계는 감사 전 최초 P8 기록이다.

[감사 55 시정 기록](audit/audit_report_55_remediation.md)에서 시작 전 안내와 두 파일의 보존 결과를 확인한다.

## 화면과 조작

- [데스크톱 앱](../apps/aihack-desktop/src/main.tsx)은 로컬 WebView2 main 창에 영문 Classic 용어를 사용한다. 타이틀에서 Enter, 다음 화면에서 Enter 또는 1은 기본 기사, 0은 Legacy다. Class에서 13직업을 선택한다. 종족·성향의 허용 조합과 기본값은 엔진이 제공한다. 기본 시드는 42이고 주사위 버튼 또는 직접 입력으로 바꿀 수 있다. u64 정밀도를 유지하도록 문자열로 전송한다.
- [지도](../apps/aihack-desktop/src/Dungeon.tsx)는 CSS 픽셀과 장치 배율을 구분한다. 현재 칸을 기준으로 관측 지형과 마지막 기억, 바닥 물건, 행위자, 플레이어 순으로 그린다. 미관측 지형은 그리지 않는다. 방향키·숫자패드·yuhjklbn이나 인접 칸 클릭으로 이동한다. 5·점·현재 칸 클릭은 대기다. I와 방향키로 조사하고 Esc로 돌아온다. 먼 칸은 클릭해 조사할 수 있다. 휠과 +/−로 50~200% 확대하고 배율 버튼으로 초기화한다.
- [패널](../apps/aihack-desktop/src/Panels.tsx)에서 상태·장비·숙련, 가방 검색·정렬, 용기 내용물, 명령과 주문을 확인한다. ?는 명령 목록, i는 가방, C는 내용물이 포함된 가방, Z는 주문, M은 기록이다. w → a는 첫 장비를 선택한다. 방향과 대상은 Rust가 허용한 현재 actionId만 사용한다. AI는 비활성이고 모델 연결이나 제안 수락 기능은 제공하지 않는다.

- [GP-3](gameplay/GP-3.md)에서 Z는 주문을 고르는 모달을 연다. [단계 구성](../apps/aihack-desktop/src/selection.ts)은 대상·방향별 공개 후보에만 의존한다. 가방 행은 현재 물건을 고정한다. 전체 목록과 Actions의 일반 Read·Zap도 지정 감정·소원 후보가 있으면 해당 선택을 먼저 연다. 키와 클릭은 같은 행을 선택하며 검색 중 문자 입력은 검색창이 처리한다.
- 1,024 CSS px 미만은 Map·Character·Kit 탭으로 전환한다. 현재 조사 칸과 로그는 DOM으로 제공한다. 키보드 포커스 표시, 기본 대화상자 Tab 순환과 닫은 뒤 포커스 복귀, 동작 감소 설정을 적용한다. 전체 스크린 리더 인증은 수행하지 않았다.
- 새 게임 확정 직전에 두 슬롯을 다시 조회한다. 모두 보호된 경우 No writable save slot에서 Cancel 또는 Esc를 누르면 설정을 그대로 유지한다. Load existing game은 불러올 파일을 직접 선택한다. Play without saving은 새 게임을 시작하지만 보호를 해제하지 않는다. 저장하지 못한 진행은 종료·타이틀 복귀·불러오기 때 사라진다. 재조회만으로 보호가 해제되지 않는다. 한 슬롯이 비어 있으면 정상 시작 후 Save에서 빈 슬롯에 저장할 수 있다.
- S는 빠른 저장, L은 불러오기, Q는 타이틀 복귀 확인이다. 상단 Save에서 quick 또는 alternate를 선택한다. Desktop에서 기존 파일을 먼저 불러오지 않았거나 마지막으로 승인한 버전과 파일이 다르면 저장을 막는다. 새로고침만으로 보호를 풀지 않는다. 잠금만 있었다면 해제 후 Refresh session 또는 Refresh slots로 조회하고 다시 저장할 수 있다. 충돌 시 자동 재시도하지 않는다. Refresh session으로 조회하고 다른 슬롯에 보관하거나 기존 저장을 명시적으로 불러온다. 불러오기는 현재 진행을 교체한다. 창 종료와 타이틀 복귀는 자동 저장하지 않는다.

## Rust와 WebView 경계

[어댑터](../crates/aihack-runtime/src/adapter/view.rs)는 명령별 kind·direction·letter 및 가방의 공개 glyph를 추가한다. [프로토콜](../crates/aihack-runtime/src/adapter/protocol.rs)의 game_view는 생성 가능한 직업 정보를 함께 보낸다. 여섯 명령의 입력 계약과 권한, 저장 형식은 유지한다. [클라이언트](../apps/aihack-desktop/src/client.ts)는 새로고침 때 game_view로 세션을 복원하고 지도에 초점을 둔다. 입력 중에는 다른 제출을 차단한다. 10초 지연 또는 불명확한 응답에서는 조작을 잠그고 재조회만 허용한다. 질문이 닫힌 거절 응답의 새 리비전·화면도 반영한다.

[Windows 호스트](../apps/aihack-desktop/src-tauri/src/lib.rs)는 WebView2 버전을 확인하고 초기화 실패 시 네이티브 안내를 표시한다. 빌드에는 [Vite 출력](../apps/aihack-desktop/vite.config.ts)과 [직접 그린 타이틀](../apps/aihack-desktop/src/Art.tsx), 로컬 글꼴·아이콘을 사용한다. 원격 페이지·범용 파일 API를 추가하지 않았다. P7의 bootstrap 폴더는 이전 개발 자료이며 현재 임베딩 입력은 dist다.

## A52-IMP-03

수정 전 [Rust 회귀](../tests/v04_p8.rs)는 동일 자루에서 rock 두 개가 같은 문구로 표시되고 공개 행에 선택 ID가 없어 실패했다. 이제 Rust가 현재 관측의 용기와 개체를 내부에서 대조해 각 행의 takeActionId를 정한다. 공개 명령이 없으면 null이고 화면에서는 선택할 수 없다. 정렬·필터는 행과 선택을 함께 옮긴다. Enter와 클릭은 같은 행 버튼의 실행 경로를 쓴다. 따로 표시하는 전체 명령 목록도 해당 ID로 공개 상태를 찾는다. 상태명이 Cursed일 때 Uncursed 다섯 행이 포함되던 추가 오류는 단어 단위 대조로 수정했다.

감사 52의 loot0.json과 같은 바이트의 압축 복사본을 별도 폴더로 풀어 사용한다. 각 실행은 새 호스트·프로필·저장 폴더로 격리한다. f 자루의 저주 돌과 축복 돌을 대상으로 다음 조건을 비교한다.

|조건|확인 사항|
|---|---|
|원래 순서|Cursed, Blessed 순서와 두 행의 각각 클릭·키보드 실행|
|State ↑ 정렬|Blessed, Cursed 순서로 역전된 뒤 두 입력 방식 대조|
|상태 필터|정렬 상태에서 대상만 남기고 Tab → Enter 또는 클릭|
|실제 결과|1턴·RNG 1회, 가방 g에 선택한 물건, 자루에 상대 물건. 저장 전 원본 불변과 저장 후 재조회 대조|

테스트만 저장 JSON에서 가방 g의 실제 ID 229 또는 230과 나머지 개체의 위치·BUC를 확인한다. 제품은 개체 번호를 받지 않는다. 압축 표본과 복원 질문은 F이며 자연 발생 빈도를 의미하지 않는다.

## 문서 검사 경계

npm 설치 후 기존 상대 링크 검사가 apps/aihack-desktop/node_modules의 외부 패키지 README 예제를 프로젝트 링크로 해석했다. docs.log의 실패가 모두 이 경로에 한정됐다. [검사](../tests/r8_documentation.rs)는 이 의존성 폴더 하나만 추가로 건너뛰고 Desktop 소스와 프로젝트 문서의 기존 링크 검사는 유지한다.

## 재현과 범위

[Playwright WebView2 방식](https://playwright.dev/docs/webview2)에 따라 [시험 실행기](../apps/aihack-desktop/tests/host.mjs)는 빌드한 EXE 자식에만 분리된 프로필과 로컬 임시 디버깅 포트를 지정한다. 기존 브라우저와 사용자 저장은 사용하지 않는다. [검사](../apps/aihack-desktop/tests/webview.mjs)에서 지연은 한 번의 실제 Rust 응답을 테스트 페이지에서 11.3초 늦게 전달한다. 제품에는 진단 명령을 추가하지 않았다.

[빌드 가이드](../BUILD_GUIDE.md)의 순서로 실행한다. 자료는 target/v04/P8, 보존본은 .antigravity/archive/20261213-8a7467b96a23-V04-P8/evidence.zip이다. 로컬 프로필·node_modules·빌드 캐시는 보존 ZIP에서 제외한다. WebView2 부재는 별도 프로세스의 런타임 경로에 빈 폴더를 지정해 모의했다. 실제 미설치 PC와 Linux, 원격 CI, 배포 패키지 및 P9 전체 교환 검증은 범위 밖이다.

## 판정 근거

- A52-IMP-03의 수정 전 실패는 red.log, Cursed 검색의 추가 실패는 filter-red.log에 있다. 3가지 표시 순서 × 2개 대상 × 2개 입력 방식의 12건에서 선택한 물건이 모두 일치했다. choices.csv에서 축복 돌 여섯 저장은 같은 SHA-256 6f16acd8…eb596, 저주 돌 여섯 저장은 cdefe6c0…f17a2로 일치했다. 같은 상태의 결과가 정렬·필터·입력 방식에 영향받지 않았다.
- G01~06 관련 실제 창에서 기본 기사·Legacy, 화살표·숫자패드·문자 이동, 방과 복도, 플레이어와 펫 표시, 장검의 알려진 +0과 장비 위치 및 메시지 기록을 확인했다. 1360×860과 800×600 화면, 50%·100%·200%, 지도 클릭·조사와 도움말 초점 복귀를 대조했다. 실제 물리 장비 입력을 뜻하지 않는다.
- 새 시드 42 기사로 기존 [본선 키 입력](../tests/fixtures/v04_p6/win.keys)의 앞부분을 재생했다. Main 2 진입 때 보이지 않던 칸에서 109턴 ruby ring을 발견하고 110턴에 주웠다. 착용 전 공개 응답에 실제 종류와 내부 번호가 없었다. 111턴 왼손 착용 후 이름이 ring of protection으로 바뀌었다. 이전 Wait ID에 현재 요청 번호를 붙여도 InvalidChoice였고 턴은 증가하지 않았다.
- 초기 디버그 검사는 키캡을 포함한 버튼의 접근성 이름과 Playwright의 소문자 Shift 조합, 좁은 화면의 접힌 Character 탭을 잘못 가정한 부분이 있었다. 이름을 명시하고 대문자·탭 선택을 보완했으며 800px에서 넘치던 헤더도 수정했다. 최종 실행 로그만 합산했다.
- npm ci는 같은 package.json과 잠금 파일을 사용한 빈 별도 폴더에서 수행했다. 같은 프런트 소스를 복사해 타입 검사와 Vite 빌드를 실행하고 dist 전체 파일이 앱 빌드와 같음을 확인했다. Tauri CLI 2.13.0의 --no-bundle -- --locked 빌드 결과는 target/v04-desktop/release/aihack-desktop.exe다. SHA-256은 0bfa021158eee669b2e4c626ecb6a3a70ccc475ad6ac85586993874556849a18이다.
- 비어 있는 런타임 경로로 실행한 대조군은 AIHack Desktop 네이티브 안내창을 열고 WebView2 자식과 슬롯을 만들지 않았다. 닫은 뒤 코드 1로 종료했다. WebView2 설치·복구와 Classic 대안 문구는 no-engine-final/stderr.log에 남겼다.

## 검사 집계와 다음 단계

Windows 로컬에서 루트 표적 70건, runtime 및 Classic 70건, 문서 14건, Desktop 명령 5건, 실제 WebView2 18건으로 총 177건이 통과했다. 실패·무시 0건이다. 잠금 자식 프로세스와 중간 재실행을 중복 합산하지 않았다. root.log, clients.log, docs-final.log, desktop-final.log, e2e-final.log가 최종 근거다. WebView2에서 복원된 빈 질문 취소와 문 열기, 외부 변경 충돌 보호, 지연 중 추가 입력 차단, 새로고침 복귀까지 확인했다.

루트와 Desktop Clippy·서식·그래프 및 diff 공백 검사를 통과했다. Git의 기존 LF 변환 예고는 유지됐다. 루트 전체 워크스페이스 재실행은 제외했다. P8은 코더 검증 후 독립 감사 대기이며 P9 통합은 시작하지 않았다.
