# AIHack Audit 56 · V04-P8 저장 가능 여부 안내 재감사

2026-12-13 19:33 KST · Windows x64 · **P8 PASS · P9 통합 진입 가능**

[감사 55](audit_report_55.md)의 A55-IMP-01을 해소했다. 두 슬롯이 모두 보호된 상태에서 새 게임을 시작하려면 진행 손실 안내를 거쳐 저장 없이 시작하는 동작을 명시적으로 선택해야 한다. 원본 저장 보호와 감사 54의 세 시정 동작이 유지됐다. 신규 차단 항목은 없다.

|ID|판정|확인 결과|
|---|---|---|
|A55-IMP-01|Major · 해소|숫자키·Enter·폼·버튼·Legacy에서 시작 전에 확인한다. 기본 초점은 취소이며 두 저장이 그대로 유지됐다.|
|A54-DBG-01·02, A54-IMP-01|종결 유지|충돌 뒤 두 슬롯 보호, 잠금 해제 후 재시도, 상태 검색과 실제 선택이 정상이다.|
|A56-DBG-01|Minor · Known Issue|WebView2 시험 실행기의 프로필 검색이 한 번 중단됐다. 같은 검사 단독 재실행은 성공했다.|

## 1. 대상과 범위

`main`의 `8a7467b96a23288612d7a552e16cad0561d5e57a` 위 미커밋 작업본이다. 시작 시 변경·미추적 파일 151개를 해시로 고정했다. [시정 기록](audit_report_55_remediation.md), [명세](../../spec.md#L9), [설계](../../designs.md#L64), [P8 기준](../V04_P8_DESKTOP.md#L9), [슬롯 승인 계약](../V04_P7_SESSION.md#L63), [감사 계획](../../audit_roadmap.md)과 Desktop main·client·스타일·실행기·회귀 검사를 대조했다. 감사 55와 비교해 Rust 제품 코드 변경은 없었다.

격리된 WebView2 프로필과 시험용 저장만 사용했다. 감사 55 ZIP에서 읽은 두 정상 저장과 압축 해제한 현재 검사 입력이 각각 일치했다. quick 1턴은 `44394052fd1706ad`, alternate 2턴은 `6cf123a8ad9aaed7`로 시작하는 SHA-256이다. 실제 실행한 release EXE의 SHA-256은 `E67A981DFEDE645A5C1A7D0E574FA6C1C1CFAC038430D298A6F4036DF35DD021`이다.

## 2. Pass 1 · A55-IMP-01 구현 준수

[공통 시작 함수](../../apps/aihack-desktop/src/main.tsx#L139)가 [최신 조회](../../apps/aihack-desktop/src/client.ts#L154)를 수행한다. 보호 또는 오류 상태인 슬롯만 있으면 [경고 창](../../apps/aihack-desktop/src/main.tsx#L369)에 생성 설정을 보류한다. [저장 창](../../apps/aihack-desktop/src/main.tsx#L479)은 사용할 수 있는 슬롯이 없을 때 현재 진행을 잃는 조건과 잠금·보호의 차이를 안내한다.

|실제 창 대조|관측|
|---|---|
|기존 파일 두 개, 새 호스트|Enter → 1, Enter, 0과 생성 버튼 모두 게임 화면보다 경고가 먼저 떴다. Esc, 기본 Cancel에서 Enter, 취소 클릭 후 생성 화면과 타이틀 응답이 유지됐다.|
|기존 저장 선택|alternate만 불러오면 새 세션 2턴으로 진입했다. 타이틀 복귀 후 새 게임에서도 alternate만 저장 가능했다.|
|저장 없이 진행|Scout·시드 1234 선택 후 취소해도 설정이 남았다. 명시적으로 시작해 3턴 진행한 뒤 S에서 두 슬롯이 비활성이고 사용할 수 없는 다른 슬롯을 권하지 않았다. 재로딩·재조회·Load 취소 후 3턴과 원본 두 개가 유지됐다.|
|한쪽만 비어 있음|quick과 alternate를 각각 비워 확인했다. 경고 없이 진행한 뒤 빈 슬롯에만 1턴·RNG 1회가 저장됐고 기존 파일은 유지됐다.|
|생성 도중 마지막 빈 슬롯에 파일 생성|Legacy 버튼에서 변경을 다시 감지했다. 취소 후 두 파일 모두 유지됐다.|

[회귀 5건](../../apps/aihack-desktop/tests/audit55.mjs)과 별도로 아래 두 가지를 실제 창에서 확인했다. 근거는 `webview.log`, `saved.csv`, `no-slot.png`, `no-slot-save.png` 및 아래 탐침의 로그다.

- **마지막 빈 슬롯에 일시 잠금** · `mixed.mjs`에서 alternate를 보호하고 빈 quick에 실제 OS 잠금을 잡았다. 640×480에서 시드 입력란의 Enter로 시작하면 잠금 안내와 기본 Cancel이 보였다. Esc 후 Scout·Human·Neutral·시드 9007199254740993 및 타이틀 세션·요청 번호가 유지됐다. 잠금 해제 뒤 같은 폼을 제출해 quick에 1턴을 저장했다. 원시 JSON의 시드가 정확하고 alternate의 해시는 변하지 않았다.
- **시작 직전 조회 실패** · `preflight.mjs`에서 시험 페이지가 한 번의 실제 조회 응답을 오류로 바꿔 전달했다. 조회 1회에 새 게임 호출은 0회였다. 재조회 후 타이틀 응답이 같았고 0 → Play without saving에서만 Legacy 시작이 1회 발생했다. 1턴에서 Save → Load existing game → quick → Cancel을 거쳐 현재 응답과 두 파일을 보존했다. 이 대조는 클라이언트의 오류 처리에 한정한다.

## 3. Pass 2 · 저장 회귀와 실행 신뢰성

[감사 54 회귀](../../apps/aihack-desktop/tests/audit54.mjs)에서 quick·alternate 충돌 후 재로딩과 다른 슬롯 저장, 명시적 Load 복구를 확인했다. Busy 후 빈 슬롯·같은 버전은 저장 가능했고 변경된 파일은 보호됐다. Cursed와 Uncursed는 세 화면에서 구분됐다. 11.5초 지연된 첫 저장은 재전송되지 않았고 후속 명시적 저장 결과는 2턴·RNG 2회였다.

### A56-DBG-01 · WebView2 프로필 탐색 중 간헐적인 시작 실패

- **관측** · 첫 일괄 실행은 9건 성공, 1건 실패였다. `save-reply-delayed`가 [host.mjs 75행](../../apps/aihack-desktop/tests/host.mjs#L75)에서 `ENOENT / scandir / EBWebView/ProvenanceData`로 중단됐다. start가 반환되기 전이므로 해당 시도에서는 저장 동작을 검사하지 못했다. 같은 EXE·검사·대기시간으로 새 프로필에서 단독 재실행해 통과했다. 원본 로그는 `webview.log`, 재실행은 `retry.log`다.
- **원인 범위** · 실행기가 포트 파일 하나를 찾기 위해 변경 중인 프로필 전체를 재귀 순회한다. 무관한 하위 경로가 사라지면 대기 루프도 종료된다. 종료 후 확인한 첫 실행 프로필 10개 모두 `EBWebView/DevToolsActivePort`가 있었다. 해당 임시 경로가 언제 사라졌는지는 확인하지 못했다.
- **후속** · P9의 WebView2 실행기에서 이 환경의 포트 파일을 우선 조회하고, 탐색 중 경로가 사라지는 경우 기존 기한 내에서만 다시 확인한다. 관련 없는 하위 폴더가 사라져도 시작하고, 포트 부재나 앱 종료 시에는 정상적으로 실패하는지 대조한다. 제품 저장 회귀와 구분해 비차단으로 추적한다.

## 4. Pass 3 · 권한과 파일 보존

다른 창·출처 거절, 명령 중복 방지와 복원 선택 검사는 Desktop Rust 검사로 확인했다. 실제 창에서 조회·취소·저장 없이 진행만으로는 보호가 풀리지 않았다. 두 기존 파일을 둔 키보드·클릭 검사와 오류 모의 모두 종료 후 두 원본 해시가 같았다. 시작 시점 조회는 슬롯 예약이 아니므로 이후 외부 변경은 실제 저장 시점의 버전 검사로 보호한다. 이번 범위에서 신규 권한 결함이나 관점 간 충돌은 없었다.

## 5. 실행 및 보존

기존 검사 **44건이 최종 통과**했다. 루트 29건(문서 14, P7 14, P8 1), Desktop Rust 5건, 실제 WebView2 10건이다. 잠금 자식 프로세스와 재실행은 중복 합산하지 않았다. 독립 창 탐침 2건은 별도다. TypeScript와 Git 공백 검사도 통과했다. 기존 LF 변환 예고가 있었다.

~~~powershell
$env:CARGO_PROFILE_TEST_DEBUG = "0"
$env:CARGO_PROFILE_TEST_INCREMENTAL = "false"
$env:CARGO_TARGET_DIR = "$pwd/target/v04-p1"
cargo test --locked --config profile.test.package.aihack-runtime.opt-level=1 --config profile.test.package.aihack-core.opt-level=1 -p aihack --test v04_p7 --test v04_p8 --test r8_documentation --no-fail-fast -- --nocapture
git diff --check
$env:CARGO_TARGET_DIR = "$pwd/target/v04-desktop"
cargo test --locked --manifest-path apps/aihack-desktop/src-tauri/Cargo.toml
Push-Location apps/aihack-desktop
npm run typecheck
node --test --test-concurrency=1 tests/audit55.mjs tests/audit54.mjs
node --test --test-concurrency=1 --test-name-pattern="^save-reply-delayed$" tests/audit54.mjs
Pop-Location
~~~

- 시정 ZIP의 126개 항목을 해시 목록 및 현재 파일과 대조했다. 수정 전 실패와 Vite·Tauri 빌드, Desktop Clippy는 시정 기록을 사용했다. 전체 워크스페이스, 나머지 WebView2 검사, Linux·원격 CI·배포 및 P9 전체 교환은 재실행하지 않았다. 실물 키보드·NumLock은 사용자 지시대로 미실시·비차단이다.
- 로그는 `target/v04/P8/audit56/`, 화면은 `target/v04/P8/webview/` 아래 audit56, audit56-mixed, audit56-preflight, audit56-retry에 분리했다. 보존본 `.antigravity/archive/20261213-8a7467b96a23-V04-Audit56/evidence.zip`의 28개 항목을 원본과 대조했다. ZIP SHA-256은 `F51EDD3BE7D73E35648D59852776C2C61F51837709353D66DC89B6C58782D926`이다.
- 별도 재현 시 ZIP을 `target/v04/P8/`의 새 하위 폴더에 풀고 위 Desktop 대상 경로를 유지한 채 프로젝트 루트에서 그 폴더의 mixed.mjs와 preflight.mjs를 각각 Node로 실행한다. 프로젝트의 시험 실행기와 압축 표본을 사용한다.

## 6. 판정과 Coder Handoff

**P8 PASS** · A55-IMP-01을 종결하고 P9 통합에 진입할 수 있다. A56-DBG-01은 P9 시험 실행기 후속이다. 신규 수용 위험이나 명세 결정 요청은 없다. A50-CAT-01은 별도 HOLD, A44-DBG-01은 P9, A41-DBG-01은 P0 유지보수로 유지한다.

~~~text
docs/audit/audit_report_56.md와 현행 계약을 대조하고 로드맵과 구현 요약에 P8 PASS를 반영한 뒤 P9에 진입하세요. A54·A55 저장 보호와 시작 전 안내 회귀를 보존하세요. A56-DBG-01의 시험 실행기 프로필 탐색 오류는 P9에서 비차단으로 추적하세요. A50-CAT-01 별도 HOLD와 실물 키보드 비차단 후속은 유지하세요.
~~~
