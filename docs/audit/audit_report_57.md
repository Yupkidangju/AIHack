# AIHack Audit 57 · V04-P9 양방향 저장 교환 및 이력 재감사

2026-12-13 20:53 KST · Windows x64 · **P9 PASS · P10 진입 가능**

Classic → Desktop → Classic과 Desktop → Classic → Desktop 양쪽에서 저장 18개가 단일 실행 대조군과 바이트 단위로 일치했다. Headless의 후속 9턴 결과도 같았다. 신규 차단 결함은 없다. 시험 실행기에서 불완전한 포트 번호를 즉시 채택하는 경우를 비차단으로 남긴다.

|ID|판정|근거|
|---|---|---|
|A44-DBG-01|신뢰 범위 명문화 및 해당 회귀 해소|원래의 비공개 이동·원거리 착지 참조 변이를 양 제품이 거절했다. 외부 편집 이력의 진위까지 보장하지 않는다.|
|A56-DBG-01|Minor · 해소|프로필 전체 재귀 탐색을 제거했다. 실제 WebView2 교환과 포트 파일 부재·종료·오류 검사를 통과했다.|
|A57-DBG-01|Minor · Known Issue|시험 실행기가 숫자 일부만 읽었을 때 첫 줄이 완성되기 전에 번호를 확정한다. 합성 입력으로 재현했다.|

## 1. 감사 범위

[감사 56](audit_report_56.md) 이후 [로드맵](../../IMPLEMENTATION_ROADMAP.md#L16)에 기록된 P9 구현을 대상으로 했다. [명세](../../spec.md#L9), [감사 계획](../../audit_roadmap.md#L20), [저장 결정](../../DESIGN_DECISIONS.md#L21), [교환 절차](../V04_P9_EXCHANGE.md), [감사 44](audit_report_44.md#L52), [빌드 안내](../../BUILD_GUIDE.md)를 대조했다.

`main`의 `8a7467b96a23288612d7a552e16cad0561d5e57a` 위 미커밋 작업본이다. 변경·미추적 159개 파일을 고정하고 구현 측 inputs.json의 44개 입력과 보존 ZIP의 169개 항목을 현재 파일과 대조했다. 모두 일치했다. 실제 실행한 release EXE의 SHA-256 앞 16자리는 Classic `1ab54f0262f36835`, Desktop `25cca9c0624dda80`, Headless `0ca6f2d42d590d00`이다. 전체 값은 `live.csv`에 있다. 시험용 저장·프로필을 분리하고 감사 44의 입력은 읽기 전용으로 사용했다.

## 2. Pass 1 · 동일 행동과 저장 교환

[대조군](../../tests/v04_p9.rs), [ConPTY 입력기](../../apps/aihack-tui/examples/p9_classic.rs), [교환 실행기](../../apps/aihack-desktop/tests/exchange.mjs)를 검토하고 [check-p9.ps1](../../scripts/check-p9.ps1)을 실행했다. 시드 42 기본 기사로 진행했다. Classic은 80×24 ConPTY와 release 앱의 ANSI 출력, Desktop은 실제 WebView2 조작과 공개 응답을 확인했다. 구간 경계마다 프로세스를 교체하고 같은 폴더의 quick을 명시적으로 불러왔다.

|검사 지점|관측|
|---|---|
|장비 선택 취소 후 장검 장착|1턴·RNG 1회. 두 방향 모두 대조군 일치|
|동쪽 5회·남쪽 1회|각 이동 직후 저장 일치. 도착점 (13,5), 7턴·RNG 7회|
|북동쪽 Kick 거절|양쪽 거절 안내 확인. 거절 전후 7턴·RNG 7회와 저장 전체가 동일했다. Desktop은 재로딩 후 공개 화면도 일치했다.|
|회복 물약 사용|8턴·RNG 9회. 두 방향 모두 저장 해시 `f6a10e8eda193f81…`|
|다음 Wait|9턴·RNG 10회. 규칙 해시 `c4b9af6fcde988df`|

별도 `replay.mjs`로 두 폴더의 저장을 다시 읽어 9쌍의 순서·턴·난수 추출 수·파일 해시를 `checkpoints.csv`에 남겼다. 단일 진행, 전체 리플레이, 양방향의 8턴 저장에서 이어간 결과는 모두 SHA-256 `0b68680108732d10e7b09353f8e89160f14731313cfc36f1081f150dd8c52f33`이다. 지도·장비·지식·탐험 기억·이벤트는 저장 전체 비교에 포함된다. Desktop 공개 응답은 세션마다 달라지는 선택 ID를 대응 순번으로 바꿔 비교했다. 두 UI의 화면 픽셀 일치는 검사하지 않았다.

### 검출력 대조

동일한 Headless release와 전체 입력을 사용했다. 정상 입력은 종료 코드 0과 일치하는 결과 파일을 남겼다. 복사본에서 거절된 명령의 accepted 한 값만 바꾸면 8행 Accepted, 마지막 결과 해시만 바꾸면 10행 SnapshotHashAfter에서 종료 코드 1로 실패했다. 두 경우 모두 결과 저장이 생성되지 않았다. 근거는 `replay.log`와 good·accepted·post-hash의 입력 사본이다.

## 3. Pass 2 · 호환성과 오류 복구

- V1은 두 층과 원본 바이트가 유지됐다. 합성 P12 V3는 8층에서 24층 V4로 변환됐고 명시적으로 저장한 뒤 양 제품이 대조군과 일치했다. 감사 44의 정상 이동 표본과 seen_landings가 없는 과거 착지 표본도 복원·재저장에 성공했다.
- 비공개 이동 참조 삽입, 원거리 착지 목격 참조 삽입, 인덱스 중복·범위 초과, V2, 절단 JSON의 여섯 입력을 두 제품 모두 거절했다. 원본 바이트는 보존됐다. 근거는 `exchange.log`, `compat.csv`, 구간별 ANSI·화면이다.
- 기존 손상 검사는 타이틀에서 수행하므로 별도 `live.mjs`로 진행 중인 세션의 교체 실패를 확인했다. 역방향 교환의 Classic 7턴 저장에서 Desktop을 시작하고 이동·착지 변이를 차례로 명시적 Load했다. 두 번 모두 세션 ID·리비전·턴·공개 응답과 손상 표본이 유지됐다. 이후 q → e로 진행하고 alternate에 저장한 8턴 파일이 단일 실행 대조군과 일치했다. 근거는 `active.log`와 `live-failure.png`다.
- Windows의 두 runtime 의존성 그래프는 패키지·버전 64행과 주요 규칙·난수 관련 기능이 일치했다. 상위 앱에 따라 부가 기능이 다른 9개 패키지는 구현 기록과 같았다. P6 승천 2,135턴·15,470점, 사망 692턴·214점의 규칙 해시도 각각 `8eb83194ee9e2b69`, `b5f96ddfe3d3e8e8`을 유지했다.

### A56-DBG-01 해소 및 A57-DBG-01 후속

[host.mjs](../../apps/aihack-desktop/tests/host.mjs#L27)는 이제 EBWebView 아래 지정 파일만 조회한다. [경계 검사](../../apps/aihack-desktop/tests/endpoint.mjs) 두 건과 실제 창 구동에서 종전의 임시 하위 폴더 탐색 실패가 없었다.

[구현 기록](../V04_P9_EXCHANGE.md)은 불완전한 기록을 다시 읽는다고 설명한다. 추가 탐침에서 첫 읽기가 빈 문자열일 때는 두 번째의 완성된 41022를 받았다. 첫 읽기가 숫자 한 자리 4 또는 세 자리 410이면 첫 읽기에서 바로 반환했다. 완성된 두 번째 입력은 읽지 않았다. 실제 연결을 만들지 않은 주입 입력 검사다. 실제 실행에서 이 경로의 실패는 관측되지 않았다.

시험 실행기 후속으로 첫 줄 종결까지 기다리고 기존 기한·종료·접근 오류 동작을 유지하도록 권고한다. `partial.mjs`의 두 숫자 접두 입력이 모두 두 번째 읽기에서 41022로 확정되는지 점검하면 된다. 제품 저장과 분리된 비차단 항목이다.

## 4. Pass 3 · 공개 이력과 보존

[공통 로더](../../crates/aihack-runtime/src/save.rs#L705)는 비플레이어 이동의 양 끝을 함께 탐험한 층이 없거나 목격 처리된 착지가 시야 최대 거리 8을 벗어나면 거절한다. 감사 44의 원본 복사본에 각각 이동 4번과 착지 29번을 삽입한 회귀가 통과했다. 정상 복원 시 숨은 이동 (64,5)와 미관측 착지 (30,5)가 기록에 노출되지 않았다. Desktop의 과거 착지 기록에는 투척 사실만 남았다. [기존 회귀](../../tests/audit44_remediation.rs)는 재로드·기록·F9·AI 요청 투영에서 직접 관측한 착지와 보지 못한 착지를 구분했다.

공개 이력의 신뢰 범위는 엔진이 작성한 미변경 로컬 저장이다. 과거의 층·시야 전체를 복원하지 않으므로 정합성만으로 편집된 기록을 인증할 수 없다. 외부 저장에 근거한 자동 AI 전송은 이 감사에서 승인하지 않는다. 새 차단 사항이나 관점 간 충돌은 없다.

## 5. 실행과 증거

독립 검사 66건이 통과했다. 루트 표적 55건, P9 4건, Desktop Rust 5건, 실행기 경계 2건이다. 잠금 자식 프로세스 중복을 제외했다. 실제 교환·호환성 실행, 추가 탐침과 문서 재실행은 합계에 넣지 않았다. Git 공백 검사는 기존 LF 변환 예고와 함께 통과했다. 전체 workspace 687건 및 Desktop 일괄 30건은 구현 측 보존 로그를 대조했다. 이 전체 묶음과 release 빌드, Clippy는 별도로 반복하지 않았다. Linux·원격 CI·배포·설치 환경은 제외했다. 실물 키보드·NumLock은 사용자 지시대로 미실시·비차단이다.

~~~powershell
$env:CARGO_PROFILE_TEST_DEBUG = "0"
$env:CARGO_PROFILE_TEST_INCREMENTAL = "false"
$env:AIHACK_A44_DIR = "$pwd/target/v04/P3/audit44-20261213"
./scripts/check-p9.ps1
$env:CARGO_TARGET_DIR = "$pwd/target/v04-p1"
cargo test --locked --config profile.test.package.aihack-runtime.opt-level=1 --config profile.test.package.aihack-core.opt-level=1 -p aihack --test audit44_remediation --test save_load --test save_validation --test v04_p7 --test r8_documentation --test v04_p6 --no-fail-fast -- --nocapture
$env:CARGO_TARGET_DIR = "$pwd/target/v04-desktop"
cargo test --locked --manifest-path apps/aihack-desktop/src-tauri/Cargo.toml
node --test apps/aihack-desktop/tests/endpoint.mjs
git diff --check
~~~

- 독립 로그는 `target/v04/P9/audit57/`, 교환 폴더는 `target/v04/P9/exchange-08a1722b036043a885ba9e40d1acdd77/`이다. 보존본 `.antigravity/archive/20261213-8a7467b96a23-V04-Audit57/evidence.zip`의 134개 항목을 원본과 대조했다. ZIP SHA-256은 `01830BAB39835A2117D52B32D055292D23CFF0E13DD423EFBC128C417FD2CAE3`다. 앱 프로필과 EXE는 제외했다.
- 추가 재현은 프로젝트 루트에서 위의 Desktop 대상 경로를 유지한다. 새 교환 폴더와 새 빈 출력 폴더를 순서대로 `node target/v04/P9/audit57/replay.mjs` 및 `node target/v04/P9/audit57/live.mjs`에 전달한다. `node target/v04/P9/audit57/partial.mjs`는 별도 인자가 없다.

## 6. 판정 및 Coder Handoff

**P9 PASS** · P10에 진입할 수 있다. 배포 승인은 별도다. A50-CAT-01의 아이템 23종과 DemiLich 자연 공급은 별도 HOLD, A41-DBG-01은 P0 유지보수로 남는다. 신규 수용 위험이나 명세 결정 요청은 없다.

~~~text
docs/audit/audit_report_57.md를 현행 계약과 대조하고 로드맵과 구현 요약에 P9 PASS를 반영한 뒤 P10에 진입하세요. A44-DBG-01의 저장 이력 신뢰 범위와 교환·거절 회귀를 유지하세요. A57-DBG-01의 불완전한 포트 번호 판정은 시험 실행기 비차단 후속으로 추적하세요. A50-CAT-01 별도 HOLD와 실물 키보드 비차단 후속은 유지하세요.
~~~
