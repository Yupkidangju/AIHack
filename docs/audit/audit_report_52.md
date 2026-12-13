# AIHack Audit 52 · V04-P7 공통 세션과 Desktop 명령

2026-12-13 15:29 KST · Windows x64 · Rust/Cargo 1.94.1 · **P7 HOLD**

정상 세션에서 Classic과 Desktop 호스트가 같은 저장을 교환하고 충돌을 거절하는 동작은 확인했다. 그러나 선택 대기 상태를 복원하면 명령을 거절한 뒤 같은 actionId가 다른 행동으로 실행될 수 있다. Classic은 시작 또는 불러오기 중의 일시적인 잠금 오류가 해제된 뒤에도 저장이 막힌다.

|ID|심각도·상태|영향|
|---|---|---|
|A52-IMP-01|Major · Needs Fix|방향 선택 거절 후 같은 세션·리비전·선택 ID가 동쪽에서 서쪽으로 재배정됨|
|A52-IMP-02|Major · Needs Fix|복원된 질문의 행동 정보와 취소 경로 누락. 대상이 없으면 진행 불가|
|A52-DBG-01|Major · Needs Fix|시작·로드 중 Busy가 Classic에 남아 잠금 해제 후에도 저장 재시도 실패|
|A52-IMP-03|Minor · Known Issue|같은 용기 안의 동명 물건을 구별할 공개 연결 정보 부족. P8 선택 UI 담당에게 이관|

## 1. 대상과 범위

`main`의 `8a7467b96a23288612d7a552e16cad0561d5e57a` 위 미커밋 작업본이다. 시작 시 변경·미추적 120개 파일의 SHA-256을 고정했다. [제품 계약](../../spec.md) 9·298~299행, [ADR-0044](../../DESIGN_DECISIONS.md), [P7 명령·슬롯 계약](../V04_P7_SESSION.md), [감사 계획](../../audit_roadmap.md), [빌드 안내](../../BUILD_GUIDE.md), [감사 표준](../../AI_AUDIT_DOC_STANDARD.md)을 대조했다.

검토한 경로는 runtime의 adapter·protocol·view·session·observation·save·slots, Classic의 TuiClient·입력·표시, 독립 Desktop의 Tauri 명령·State·권한·CSP·테스트, 두 Cargo 그래프와 CI 정의다. 복원 대기 및 동명 물건은 F 표본으로, 엔진이 수용하는 상태를 만들어 저장한 뒤 Host의 Load로 진입했다. 일반 새 게임에서 이 상태가 자연 발생한다고 가정하지 않았다. 물리 키보드와 선행 이관 항목은 기존 판정을 유지한다.

## 2. Pass 1 · 구현 준수

### A52-IMP-01 · 거절된 방향 선택의 ID가 새 동작으로 바뀐다

**기대** · 명령이 거절되면 요청 번호만 소비하고 동일 리비전 안에서 기존 선택의 의미를 보존해야 한다. 선택 집합이 바뀌면 이전 ID는 거절돼야 한다.

**재현** · seed 42 기사 (8,4)에서 AwaitingDirection(Open)을 저장하고 Desktop Rust Host로 불러왔다. 실제 반환된 ID만 사용했다.

1. revision 0의 네 번째 선택 `Move East`를 requestId 1로 제출했다. 동쪽에 문이 없어 ActionRejected였다.
2. game_view를 다시 읽자 sessionId와 revision 0은 같고 nextRequestId는 2였다. 상태는 AwaitingDirection에서 Playing으로 바뀌었다. 같은 ID가 이제 `Move West`를 가리켰다.
3. 직전 선택 ID와 새 요청 번호 2로 제출하자 ok, 1턴, (7,4)가 됐다. 같은 요청 번호를 반복한 실험과 구분해야 한다. 대조군에서 정상 Inventory 승인 후 이전 Wait ID는 InvalidChoice로 거절됐다.

**원인** · [session.rs](../../crates/aihack-runtime/src/session.rs) 148~164행은 호환 질문을 거절할 때도 Playing으로 돌아갈 수 있다. [adapter.rs](../../crates/aihack-runtime/src/adapter.rs) 69~92행은 승인된 경우에만 revision을 증가시킨다. [view.rs](../../crates/aihack-runtime/src/adapter/view.rs) 427~452행은 세션·리비전·공개 순번으로 ID를 만들기 때문에 같은 순번의 다른 후보가 기존 ID를 받는다. [protocol.rs](../../crates/aihack-runtime/src/adapter/protocol.rs) 237~249행은 이 변화 없이 거절 코드만 반환한다고 전제한다.

**시정·재감사** · 세션 담당은 거절 시 상태와 선택 목록을 보존하거나, 호환 전이를 유지해야 한다면 변경된 상태에 새 리비전을 부여하고 응답 계약과 동기화한다. 이전 ID로 새 행동을 실행할 수 없어야 한다. Open·Kick 및 인벤토리 선택 거절 뒤 세션·리비전·요청 번호·후보·좌표·턴·RNG를 대조한다. `revision.log`, `control.log` 참조.

### A52-IMP-02 · 복원된 질문을 올바르게 해석하거나 취소할 수 없다

**관측** · AwaitingDirection(Open)과 AwaitingDirection(Kick)이 모두 방향별 Move 8개만 제공했다. 실제 동쪽 문이 있는 (13,5)에서 `Move East`를 실행하면 위치는 그대로이고 문이 열렸다. 읽을 물건이 없는 기사의 AwaitingInventorySelection(Read) 저장은 Load 성공 후 actions가 0개였다. 같은 저장에서 Classic Esc는 AcknowledgeMore를 통해 무턴으로 Playing에 복귀했다. MorePrompt에는 Desktop도 Continue를 제공했다.

**원인** · [관측 후보](../../crates/aihack-runtime/src/observation.rs) 654~760행은 호환 질문에서 취소 후보를 생성하지 않는다. [공개 모델](../../crates/aihack-runtime/src/adapter/view.rs) 153~165·339~355행은 대기 중인 원래 행동을 싣지 않고 Move로 표기하며 Quit를 제외한다. UI가 임의 명령을 보낼 수 없는 v1에서는 창을 닫거나 새 게임으로 교체해도 기존 세션의 질문 취소를 대신할 수 없다.

**시정·재감사** · 질문 종류와 실제 동작이 일치하는 공개 문구를 제공하고 두 대기 상태에 세션을 유지하는 취소 선택을 둔다. 유효한 대상 0개·1개 이상, 취소 후 정상 명령, 재로드 및 Classic 대조를 확인한다. 엔진 원본 ID는 공개하지 않는다. `slots.log`, `revision.log` 참조.

### A52-IMP-03 · 용기 안 동명 물건과 명령의 대응

F 표본에서 가방 f의 sack에 감정된 저주 돌과 축복 돌을 넣었다. contents에는 두 상태가 구별되지만 actions에는 `Take rock from f sack`이 두 번 나타났다. 서로 다른 ID를 각각 제출한 결과 첫 번째는 저주 돌, 두 번째는 축복 돌이었다. 실행 자체는 정확했다. [target과 Content](../../crates/aihack-runtime/src/adapter/view.rs) 291~316행에는 공개 행과 actionId를 직접 연결하는 값이 없다. P8에서 정렬·필터 전후에도 물건의 공개 상태와 선택이 연결되도록 공개 참조 또는 구별되는 문구를 정하고 키·클릭을 대조한다. `choices.log` 참조.

## 3. Pass 2 · 저장 신뢰성과 빌드

### A52-DBG-01 · 일시적인 슬롯 잠금이 저장 불가 상태로 남는다

**실제 Classic 릴리스** · 빈 폴더에서 부모가 quick-save.lock을 보유한 상태로 자식 Classic을 시작했다. 타이틀이 보이면 잠금을 해제하고 Enter → 1 → 점 대기 → S → Space → S로 진행했다. STORAGE ERROR가 발생했고 파일이 생성되지 않았다. 잠금 없이 시작한 대조군은 같은 입력으로 저장됐다. 부모는 제목 화면 이후 잠금을 보유하지 않았다.

|경쟁 시점|해제 후 같은 앱에서 S|원본|
|---|---|---|
|시작할 때 이미 잠김|반복 Busy. 같은 폴더에서 새 앱은 성공|새 파일 없음|
|기존 정상 세션에서 저장 중 잠김|재시도 성공|경쟁 중 바이트 불변|
|기존 정상 세션에서 L 중 잠김|재시도도 Busy|기존 저장은 그대로, 진행한 1턴은 미저장|

**원인** · [slots.rs](../../crates/aihack-runtime/src/save/slots.rs) 55·102~117행에서 refresh 결과인 Busy를 known에 저장한다. [Classic](../../apps/aihack-tui/src/tui/mod.rs) 231~243행은 L에서 refresh하지만 S에서는 known의 오류를 즉시 반환해 잠금을 다시 시도하지 않는다. [오류 화면](../../apps/aihack-tui/src/tui/render_panels.rs)도 재조회 방법을 구분하지 않는다.

**시정·재감사** · 저장 담당은 마지막 확인 버전과 일시적 오류를 분리한다. 기존 버전이 없으면 안전한 재조회 경로를 제공하고, 실패 뒤 타 앱이 저장한 파일을 최신 버전으로 자동 승인해 덮어쓰지 않도록 한다. 잠금만 해제된 경우와 그 사이 다른 앱이 기록한 경우를 나눠 Busy 해소·Conflict·원본 보존·현재 진행 보존을 확인한다. `lockpty.log`, `startup-*.ansi`, `slots.log`, `control.log` 참조.

### 정상 경로와 대조군

- 60×24 실제 Classic release에서 기사 42로 대기·저장 → 새 Desktop Host로 Load·동쪽 이동·Save → 새 Classic 프로세스에서 L·대기·S를 실행했다. 각 저장을 직접 실행한 엔진과 비교했다. 1~3턴의 관측·RNG와 해시 `db0706a9b0932747`, `41c05466d30ebb49`, `3c1c1427fbe5ffca`가 일치했다. 이후 Host의 과거 토큰으로 쓴 요청은 Conflict였고 파일은 바뀌지 않았다.
- 같은 빈 alternate 슬롯에 두 Host가 동시에 저장했다. 하나는 성공하고 하나는 Busy였다. 복귀한 턴은 성공한 세션과 일치했다. alternate 토큰을 quick에 제시하면 Conflict였고 quick 파일은 생기지 않았다. 정상 alternate 복귀 시 sessionId 교체와 revision 0도 확인했다.
- 기존 [P7 회귀](../../tests/v04_p7.rs)의 순서 역전, 중복, 무턴 승인, 손상 파일 보존, 별도 프로세스 잠금과 가시성 대조 6건이 통과했다. 이 중 잠금 검사는 해제 후 **먼저 슬롯을 열었던 부모**의 저장을 확인한다. Busy를 받은 클라이언트의 재시도는 별도 검사해야 한다.

## 4. Pass 3 · 공개 정보와 권한

- [Tauri 공식 권한 문서](https://v2.tauri.app/security/capabilities/)의 앱 명령 명세와 명시적 capability 적용 기준을 대조했다. [build.rs](../../apps/aihack-desktop/src-tauri/build.rs), [로컬 main 권한](../../apps/aihack-desktop/src-tauri/capabilities/main.json), 생성된 capabilities.json, [호스트 등록](../../apps/aihack-desktop/src-tauri/src/lib.rs)에서 앱 명령 여섯 개가 일치했다. 원격 탐색 제한·CSP와 전역 API 비활성 설정을 확인했다.
- [Desktop 검사](../../apps/aihack-desktop/src-tauri/src/tests.rs)의 MockRuntime invoke, 발신 창·출처 거절, 요청 형식·크기 검사, 동시 동일 요청 처리와 큐 포화가 통과했다. 별도 임시 저장과 WebView2 프로필로 Windows 네이티브 호스트를 실행했다. AIHack 창과 WebView2 자식, 잠금 파일 2개가 생성됐다. 창 닫기 후 종료 코드 0, 자동 저장 0개였다. 실제 WebView에서 게임 명령을 호출하는 검증은 P8에 남는다.
- 미감정 화염 완드 잔량 0·1의 공개 JSON은 같은 세션 식별자 조건에서 동일했다. 감정 후 수치와 명령이 달라졌다. 문·생물 위치 비공개 대조, 109턴 반지 식별 및 사망 화면 검사도 통과했다. 이번 발견은 세션 일관성·복구 문제다. 외부 접근이나 원시 비밀 노출을 확인했다는 의미는 없다.
- [그래프 검사](../../scripts/check-p7.ps1)에서 세 제품의 공통 Rust 크레이트 4개 경로와 버전이 일치했다. Classic·Headless에 검사 대상 Desktop 의존성이 없었고 세 제품의 검사 그래프에 testing 기능 혼입이 없었다.

## 5. 판정과 재실행

**P7 HOLD** · A52-IMP-01·02와 A52-DBG-01을 시정하고 재감사한 뒤 P8 통합에 진입한다. A52-IMP-03은 P8에서 선택 목록을 연결할 때 함께 검증한다. 신규 수용 위험이나 관점 간 충돌은 없다. A50-CAT-01은 별도 HOLD, A44-DBG-01은 P9, A41-DBG-01은 P0 유지보수, 실물 키보드는 비차단 후속이다. 원격 CI·Linux·WebView2 부재 환경·배포 및 P9 전체 교환 검증은 이번 범위 밖이다.

**기존 자동 검사 680건 성공, 실패·무시 0건**. 루트 112개 실행 단위에서 676건, Desktop 4건이다. 프로세스 잠금 검사의 자식 결과는 중복 집계하지 않았다. 두 빌드의 Clippy·fmt 및 git diff --check가 성공했다. Git의 LF 변환 예고는 있었다. 위 별도 결함 재현은 자동 검사 건수에 포함하지 않았다.

~~~powershell
$env:CARGO_PROFILE_TEST_DEBUG = "0"
$env:CARGO_PROFILE_TEST_INCREMENTAL = "false"
$env:CARGO_TARGET_DIR = "$pwd/target/v04-p1"
cargo test --workspace --all-targets --locked --no-fail-fast -j 4 --config profile.test.package.aihack-runtime.opt-level=1 --config profile.test.package.aihack-core.opt-level=1
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --all -- --check
git diff --check
$env:CARGO_TARGET_DIR = "$pwd/target/v04-desktop"
./scripts/check-p7.ps1
$m = 'apps/aihack-desktop/src-tauri/Cargo.toml'
cargo test --locked --manifest-path $m
cargo clippy --locked --manifest-path $m --all-targets -- -D warnings
cargo fmt --manifest-path $m --all -- --check
~~~

### 증거

- 원시 자료는 `target/v04/P7/audit52/`에 있다. 실제 실행한 Classic release SHA-256은 `E844E80F25E8337D61E9CE9311156E05ECCCAAACB0128A3D6158DCB0AF6A81C7`, Desktop debug는 `D68DC940838111E670FDA9B4A7EF44B7A86DBECE07B971C1F11AC8A04FEA1627`이다. 두 파일 모두 구현 기록의 해시와 일치했다.
- 로컬 보존본 `.antigravity/archive/20261213-8a7467b96a23-V04-Audit52/evidence.zip`의 41개 항목을 원본과 해시 대조했다. ZIP SHA-256은 `E2134BEAF303518D42FA62591E0F9E0C80860628B9D1CFCAD9CCABF6DAAB6EE5`이다. workspace-portable.log는 홈 경로를 치환한 사본이다. WebView2 프로필은 제외했다.
- 별도 폴더에 풀어 프로젝트 루트에서 복사본 check.ps1에 revision·slots·control·choices를 각각 전달한다. pty.ps1은 시작 시 잠금 대조, exchange.ps1은 실제 Classic과 호스트 간 저장 교환이다. 고정 rlib 이름은 현재 빌드와 대조한다. 저장 복사본 stale.json은 거절 후 선택 ID 재사용, open.json은 실제 문 열기, empty.json은 읽을 대상 없음, loot0.json은 동명 물건 대조에 사용한다. 각각 새 임시 저장 폴더에 quick-save.json으로 복사한 후 View의 현재 토큰으로 Load한다.

## 6. Coder Handoff

~~~text
docs/audit/audit_report_52.md를 현행 계약·코드와 대조하세요. A52-IMP-01의 거절 후 선택 ID 재사용, A52-IMP-02의 복원 질문 설명·취소 누락, A52-DBG-01의 일시적 잠금 해제 후 저장 실패를 먼저 회귀로 고정하세요. 계약 변경이 필요하면 문서를 먼저 갱신하세요. 재시도 시 다른 앱의 저장과 현재 진행을 모두 보존하고 원본 표본과 수정 전후 결과를 남기세요. A52-IMP-03은 P8에 이관하세요.
~~~
