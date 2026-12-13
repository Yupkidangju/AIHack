# AIHack Audit 55 · V04-P8 Desktop 저장 및 검색 재감사

2026-12-13 18:12 KST · Windows x64 · **P8 HOLD · P9 통합 보류**

감사 54의 세 결함은 해소됐다. 다만 두 슬롯에 모두 저장이 있는 상태에서 앱을 다시 실행하면, 저장할 수 없다는 안내 없이 새 게임을 시작할 수 있다. 이때 앱에서 기존 파일을 먼저 불러오면 새 진행이 교체된다. 기존 파일의 의도치 않은 덮어쓰기는 재현되지 않았다.

|ID|심각도·판정|실제 결과|
|---|---|---|
|A55-IMP-01|Major · Needs Fix|두 슬롯이 모두 보호 중인데도 저장 가능 여부를 알리지 않고 새 게임을 시작한다. 진행 후에는 앱에서 그 진행을 보관할 경로가 없다.|
|A54-DBG-01|Critical · 해소|quick·alternate 모두 충돌 후 재조회·재로딩·반대 슬롯 저장에도 외부 파일 유지|
|A54-DBG-02|Major · 해소|잠금 해제 후 빈 슬롯과 변경 없는 슬롯은 재저장 성공, 외부 변경은 보호|
|A54-IMP-01|Minor · 해소|Pack·Actions·?에서 Cursed와 Uncursed 결과 분리 및 실제 획득 일치|

## 1. 대상과 범위

`main`의 `8a7467b96a23288612d7a552e16cad0561d5e57a` 위 미커밋 작업본이다. 시작 시 변경·미추적 147개 파일의 해시를 고정했다. [감사 54](audit_report_54.md), [시정 기록](audit_report_54_remediation.md), [명세](../../spec.md), [저장 결정](../../DESIGN_DECISIONS.md), [설계](../../designs.md), [공통 세션](../V04_P7_SESSION.md), [P8 화면](../V04_P8_DESKTOP.md), [감사 계획](../../audit_roadmap.md)과 변경된 Rust 슬롯·Host, React 화면·클라이언트·검색, 회귀 검사를 대조했다.

시정으로 기존 파일이 있는 슬롯은 새 호스트에서 처음부터 보호된다. 감사 54의 충돌 검사는 반대 슬롯이 비어 있어 현재 진행을 보관할 수 있었다. 이 전제가 달라지는 두 슬롯 사용 후 재기동을 추가로 검증했다. 이전 감사의 실제 시험 저장 두 개와 새 WebView2 프로필만 사용했다.

## 2. Pass 1 · 구현 준수

### A55-IMP-01 · 두 슬롯이 모두 보호 중일 때 새 진행을 보관할 수 없음

**재현** · 감사 54 ZIP에서 복사한 `local-turn1.json`과 `foreign-turn2.json`을 새 시험 폴더의 quick과 alternate에 각각 두고 release 앱을 시작했다. 두 파일 모두 정상 저장이다.

1. 타이틀과 생성 화면에서 저장할 수 없다는 안내가 없었다. Enter → 1과 별도 프로필의 Begin adventure 클릭 모두 기사로 시작해 3턴까지 진행했다.
2. S와 상단 Save에서 Quick save와 Alternate가 모두 `Protected · Load first`로 비활성화됐다. 화면은 다른 슬롯 사용도 안내하지만 선택 가능한 슬롯은 0개였다. Refresh slots와 WebView 재로딩 후에도 두 버튼이 비활성이었다.
3. Load를 취소하면 3턴과 양쪽 파일이 유지됐다. 명시적으로 승인하면 교체 안내대로 quick은 1턴, alternate는 2턴으로 바뀌었다. 새 3턴 진행을 먼저 보관할 방법은 이 화면에 없었다.
4. 대조군에서 quick을 먼저 불러온 뒤 타이틀로 돌아가 새 게임을 시작하니 quick만 저장 가능했다. 이 순서는 이미 시작한 3턴을 보존해 주지 않는다. 두 원본의 해시는 모든 단계에서 유지됐다.

**원인과 영향** · [호스트 시작](../../crates/aihack-runtime/src/adapter/protocol.rs#L143)과 [슬롯 보호](../../crates/aihack-runtime/src/save/slots.rs#L120)는 계약대로 작동한다. [생성 함수](../../apps/aihack-desktop/src/main.tsx#L124)와 [숫자 직접 시작](../../apps/aihack-desktop/src/main.tsx#L254)은 저장 가능 여부를 안내하지 않는다. [저장 창](../../apps/aihack-desktop/src/main.tsx#L394)은 모든 슬롯이 보호된 경우에도 다른 슬롯 또는 Load를 제시한다. 두 슬롯을 정상 사용한 뒤 다시 실행한 사용자는 장시간 진행한 후에야 저장할 수 없음을 알 수 있다. 기존 파일은 안전하지만 새 진행 전체를 잃을 수 있어 Major로 판정했다.

**시정과 재감사 조건** · 기존 파일 보호와 명시적 Load 원칙을 유지한다. 사용 가능한 슬롯이 없는 경우 새 게임을 확정하기 전에 저장 제약을 알리고 취소하거나 기존 저장을 선택할 수 있게 한다. 저장 없이 계속하는 선택을 제공한다면 그 결과를 명시한다. 저장 창도 실제 가능한 선택을 안내한다. 두 슬롯 보호 상태에서 키보드와 클릭으로 확인하고, 한 슬롯이 비었을 때 정상 저장되는지 대조한다. 조회만으로 보호를 풀거나 자동 덮어쓰기를 허용하지 않는다.

근거는 `cold.mjs`, `control.mjs`, 두 실행 로그와 `both-create.png`, `both-save.png`, `control-new-save.png`다.

### A54-IMP-01 · 상태 검색 해소

[검색 함수](../../apps/aihack-desktop/src/Panels.tsx#L286)와 [전체 명령](../../apps/aihack-desktop/src/main.tsx#L328)이 같은 단어 비교를 사용한다. 동일 자루의 돌 두 개 중 하나를 Uncursed로 둔 통제 표본에서 세 화면과 두 검색어를 조합한 여섯 경우 모두 해당 돌 한 행만 남았다. 전체 명령에서 Cursed를 클릭해 1턴 후 가방에 Cursed, 자루에 Uncursed가 남았다. 기존 A52-IMP-03의 필터 후 키보드·클릭 네 건과 Rust 회귀도 통과했다.

## 3. Pass 2 · 저장과 복구

### A54-DBG-01 · 충돌 후 재로딩 해소

[Slots](../../crates/aihack-runtime/src/save/slots.rs#L138)는 OS 잠금 아래 요청 버전을 디스크와 마지막 승인 버전에 각각 대조한다. [호스트 회귀](../../tests/v04_p7/audit54.rs)에서 새로 조회한 토큰으로 두 차례 저장을 요청해도 Conflict가 반환됐다.

[실제 창 검사](../../apps/aihack-desktop/tests/audit54.mjs)에서 quick과 alternate를 바꿔가며 A의 1턴 파일을 B의 2턴 바이트로 교체했다. 충돌 → Refresh session → WebView 재로딩 → 반대 슬롯 보관 → Refresh slots를 거쳐도 B의 해시는 같았다. 명시적 Load 이후에만 B가 새 세션·리비전 0으로 열렸다. 한 턴 진행하고 다시 저장한 결과는 양쪽에서 같았다.

|파일|턴·RNG 추출|SHA-256 앞 16자리|
|---|---|---|
|반대 슬롯에 보관한 A|1·1|`44394052fd1706ad`|
|보호된 B|2·2|`6cf123a8ad9aaed7`|
|명시적 Load 후 진행한 B|3·3|`a13cd2cbe1a8316b`|

### A54-DBG-02 · Busy 후 재시도 해소

별도 프로세스의 실제 잠금 중에는 파일이 바뀌지 않았다. 해제 후 재조회하고 S를 누르면 빈 슬롯은 1턴, 기존 승인 버전은 2턴으로 저장됐다. 잠금 중 B로 교체했을 때는 덮어쓰기가 차단됐다. 응답 전달을 11.5초 늦춘 경우 재조회 후에도 첫 저장 호출은 한 번이었고, 다음 턴의 명시적 S로만 두 번째 저장이 발생했다. 근거는 `webview.log`와 `saved.csv`다.

## 4. Pass 3 · 권한과 공개 정보

두 슬롯이 모두 보호된 상태에서 alternate만 명시적으로 불러온 뒤 WebView를 다시 열었다. quick의 최신 읽기 토큰을 정상 헤더에 실어 실제 Tauri 저장 명령으로 직접 제출해도 Conflict였다. 현재 화면과 두 파일이 유지됐다. Desktop의 발신 창·출처 및 명령 검사는 MockRuntime과 URL 검사로 확인했다. 실제 창에서 감정 전 ruby ring, 감정 후 ring of protection·LeftRing, 111턴의 이전 선택 ID 거절을 확인했다. 검토 범위에 신규 권한·공개 정보 결함은 없다.

## 5. 독립 실행과 증거

- 기존 검사 중 루트 62건(문서 14건 포함), runtime·Classic 70건, Desktop 5건, 실제 WebView2 13건으로 **150건 통과, 실패·무시 0건**이다. 잠금 자식 프로세스와 추가 감사 탐침 두 개는 합산하지 않았다. 통과한 기존 검사에는 두 슬롯 보호 상태에서 시작 전 안내를 검증하는 항목이 없었다.
- TypeScript, 두 작업공간 fmt, 의존성 그래프와 Git 공백 검사를 통과했다. 기존 LF 변환 예고가 있었다. P6 승천 2,135턴·15,470점·`8eb83194ee9e2b69`, 사망 692턴·214점·`b5f96ddfe3d3e8e8`을 유지했다.
- 실행한 release EXE의 SHA-256은 `EADE1510D29B0EB4148D3C037E83E451C8F2F35F02318F8E9957793AFF1BEEFF`다. 시정 보존 ZIP의 110개 항목을 해시 목록 및 현재 파일과 대조했다. 수정 전 실패, Clippy와 빌드는 시정 기록을 재사용했다. 전체 워크스페이스와 WebView2 전체 23건, Linux·원격 CI·배포 및 P9 전 구간 교환은 재실행하지 않았다. 실물 키보드·NumLock은 미실시·비차단이다.

~~~powershell
$env:CARGO_PROFILE_TEST_DEBUG = "0"
$env:CARGO_PROFILE_TEST_INCREMENTAL = "false"
$env:CARGO_TARGET_DIR = "$pwd/target/v04-p1"
cargo test --locked --config profile.test.package.aihack-runtime.opt-level=1 --config profile.test.package.aihack-core.opt-level=1 -p aihack --test v04_p7 --test v04_p8 --test save_validation --test save_load --test ui_runtime_smoke --test v04_p6 --test r8_documentation --no-fail-fast -- --nocapture
cargo test --locked -p aihack-tui -p aihack-runtime
cargo fmt --all -- --check
./scripts/check-p7.ps1
git diff --check
$env:CARGO_TARGET_DIR = "$pwd/target/v04-desktop"
Push-Location apps/aihack-desktop
npm run typecheck
node --test --test-concurrency=1 --test-name-pattern="conflict-reload|busy-recovery|status-filter|save-reply-delayed|journey|loot-filtered|discovery|prompt-empty|prompt-open" tests/audit54.mjs tests/webview.mjs
cargo test --locked --manifest-path src-tauri/Cargo.toml
cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check
Pop-Location
~~~

원시 자료는 `target/v04/P8/audit55/`, 화면은 `target/v04/P8/webview/` 아래 audit55, audit55-extra, audit55-control에 있다. 보존본 `.antigravity/archive/20261213-8a7467b96a23-V04-Audit55/evidence.zip`의 46개 항목을 원본과 대조했다. ZIP SHA-256은 `9A02556F91E0CE9250F148502184B9920C81AC939CCC83D63567D95230456124`다.

추가 탐침은 ZIP을 `target/v04/P8/` 아래 새 하위 폴더에 풀고 프로젝트 루트에서 위 Desktop 대상 경로를 유지한 채 해당 폴더의 cold.mjs와 control.mjs를 각각 Node로 실행한다. cold-host.mjs는 시험 저장 두 개를 앱 실행 전에 복사한다. 탐침은 결함 당시 버튼 비활성 상태를 확인하므로 수정 검증에서는 시작 전 안내와 취소 경로를 새 기대값으로 둔다.

## 6. 판정 및 Coder Handoff

**P8 HOLD** · A54 세 건은 종결한다. 신규 A55-IMP-01만 차단한다. 파일 보호 정책과 시작 전 안내는 함께 충족할 수 있다. 신규 수용 위험이나 명세 결정 요청은 없다. A50-CAT-01은 별도 HOLD, A44-DBG-01은 P9, A41-DBG-01은 P0 유지보수에 남는다.

~~~text
docs/audit/audit_report_55.md의 A55-IMP-01을 확인하세요. 기존 저장 두 개로 앱을 새로 실행했을 때 저장할 수 없는 새 게임이 안내 없이 시작되는 경로를 실제 창에서 회귀로 고정하세요. 현행 Load 승인 규칙을 유지하고 시작 전 안내·취소와 저장 창의 안내를 문서화한 뒤 수정하세요. 숫자 직접 시작과 버튼, 한 슬롯이 빈 대조군 및 감사 54의 보호 회귀를 확인하세요. P9 통합은 재감사 통과 후 진행하세요.
~~~
