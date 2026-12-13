# 감사 52 시정 기록 · V04-P7

2026-12-13 KST · Windows x64 · main 8a7467b 위 미커밋 작업본 · [감사 원본](audit_report_52.md) · [세션 계약](../V04_P7_SESSION.md) · [설계 결정](../../DESIGN_DECISIONS.md)

P7은 독립 재감사까지 HOLD다. A52-IMP-03은 P8에서 동명 용기 내용물의 공개 상태와 선택을 정렬·필터 전후 키·클릭으로 연결한다. A50-CAT-01은 별도 HOLD, A44-DBG-01은 P9, A41-DBG-01은 P0 유지보수, 실물 키보드는 비차단 후속으로 유지한다.

## 수정 전 실패

[회귀](../../tests/v04_p7/audit52.rs)는 감사 52의 stale.json·open.json·empty.json 복사본을 읽어 별도 디렉터리에 저장하고 Host의 game_view → game_load로 시작했다. 환경 변수 없이 실행하면 같은 seed 42 기사의 검증 가능한 F 상태를 생성한다. 자연 발생 빈도는 판정하지 않았다. 제품 변경 전 red.log에서 7건 모두 실패했다.

- A52-IMP-01은 Move East 거절 후 revision 0, 요청 2로 이전 ID를 다시 제출했을 때 0 → 1턴이 됐다. 저주 장착품 Drop 거절 뒤에도 이전 ID가 승인돼 1 → 2턴이 됐다.
- A52-IMP-02는 대기 중인 행동이 공개되지 않았다. 읽을 대상이 없는 Read의 actions는 0개였고 취소할 방법도 없었다.
- A52-DBG-01은 시작 및 L 시점의 잠금을 해제해도 이후 S가 Busy로 남았다. 타 앱이 먼저 저장한 경우에도 변경을 다시 확인하지 못했다. 수정 전 Classic release ConPTY에서도 시작 시 잠금 대조군만 저장 파일을 생성하지 못했다.

## 시정과 검증

### A52-IMP-01 · 질문을 닫는 거절

[기존 명세](../../spec.md)의 호환 상태 전이와 [기존 Classic 검사](../../tests/ui_screens.rs)를 유지한다. 거절 시 Playing으로 복귀하는 경우 [SessionAdapter](../../crates/aihack-runtime/src/adapter.rs)가 리비전을 올리고 [응답](../../crates/aihack-runtime/src/adapter/protocol.rs)에 새 view를 싣는다. 선택 ID는 세션·리비전·공개 순번·공개 문구에 묶인다. 상태가 그대로인 일반 거절은 리비전을 유지한다.

|거절 입력|턴|리비전|같은 ID를 요청 2로 제출|요청 2 다시 전송|
|---|---|---|---|---|
|Open East|0 → 0|0 → 1|InvalidChoice|Duplicate|
|Kick East|0 → 0|0 → 1|InvalidChoice|Duplicate|
|저주 장착품 Drop|1 → 1|0 → 1|InvalidChoice|Duplicate|

세션 ID는 유지되고 nextRequestId는 1 → 2 → 3으로 진행하며 중복은 3을 유지한다. 거절 응답의 view와 재조회 결과를 비교했다. 원래 quick 파일은 바이트 불변이고 alternate로 저장한 결과는 질문이 닫힌 run_state만 변경한 대조군과 전체 JSON이 일치했다. 위치·월드·장비·이벤트·턴·RNG를 포함한다.

### A52-IMP-02 · 질문 설명 및 취소

[후보](../../crates/aihack-runtime/src/observation.rs)와 [공개 표시](../../crates/aihack-runtime/src/adapter/view.rs)에 방향·가방 질문과 Cancel을 연결했다. 실제 동쪽 문이 있는 (13,5)에서 Open East는 이동 없이 (14,5)의 문을 열어 1턴을 썼다. 직접 엔진에 같은 방향 응답을 제출한 대조군과 저장 내용이 같았다.

Read는 대상 없이 Cancel 한 개, Drop은 5개 대상과 Cancel, Kick·Close는 방향 8개와 Cancel을 제공했다. MorePrompt는 기존 Continue만 제공했다. Classic Esc 또는 MorePrompt의 Enter와 Desktop 결과를 비교했다. 취소 시 같은 세션, revision 1, 턴·RNG 유지, Playing 복귀, 저장 왕복 및 다음 Wait가 성공했다. [Desktop MockRuntime](../../apps/aihack-desktop/src-tauri/src/tests.rs)에서도 실제 invoke handler로 Load·거절·이전 ID·빈 질문 취소·후속 진행을 대조했다.

### A52-DBG-01 · 잠금 재시도

[슬롯](../../crates/aihack-runtime/src/save/slots.rs)은 성공한 조회 버전만 기억한다. [Classic](../../apps/aihack-tui/src/tui/mod.rs)의 L은 한 번의 잠금 안에서 읽고 검증한 뒤에만 확인 버전과 현재 세션을 바꾼다. 확인된 버전이 없는 S는 파일이 존재하지 않는 슬롯에만 신규 생성할 수 있다. 기존 파일이 있으면 L로 진행 교체를 명시하기 전까지 덮어쓰지 않는다.

시작 중 잠금과 기존 저장의 L 중 잠금에서 각각 해제 후 같은 앱의 S가 성공했다. 실제 진행은 1턴·db0706a9b0932747이고 저장의 RNG와 전체 JSON은 직접 한 번 대기한 결과와 같았다. 두 시점 모두 다른 앱이 2턴을 먼저 저장한 대조에서는 두 번의 S가 모두 Conflict였다. 현재 1턴 관측과 revision 및 2턴 원본 바이트를 보존했고, 명시적 L로만 2턴을 불러왔다. Classic release에서 타이틀까지 잠금을 보유하고 해제한 후 Enter → 1 → 점 → S → Space → S를 실행했다. 잠금 유무 양쪽 모두 오류 화면 없이 파일을 만들고 정상 종료했다.

## 실행 결과

기존·신규 루트 9개 대상 89건, runtime과 Classic 70건, Desktop 5건, 문서 14건으로 고유 검사 178건 통과, 실패·무시 0건이다. 잠금 자식 프로세스 출력과 같은 검사 재실행은 제외했다. 보존 표본 경로 없이 생성한 F 대조군에서도 v04_p7 13건이 통과했다. 시드 42의 승천 2,135턴·15,470점·8eb83194ee9e2b69와 사망 692턴·214점·b5f96ddfe3d3e8e8을 유지했다.

루트와 Desktop Clippy·fmt 및 diff 공백 검사를 통과했다. Git의 기존 LF 변환 예고가 있었다. 전체 워크스페이스 테스트와 Linux, 실제 WebView 게임 조작, 배포는 제외했다. 아래는 재현 명령이며 루트 표적 실행에서는 런타임과 코어의 테스트 최적화 수준을 1로 설정했다.

## 재현과 증거

작업 시작 시 감사 입력 120개와 보관 ZIP의 41개 항목을 대조했다. 원본은 target/v04/P7/audit52와 .antigravity/archive/20261213-8a7467b96a23-V04-Audit52에 유지한다. 시정 증거는 target/v04/P7/fix52와 .antigravity/archive/20261213-8a7467b96a23-V04-Audit52-fix/evidence.zip이다. red.log와 post.log, 보강한 root.log, clients.log, desktop.log 및 before·after의 lockpty.log와 ANSI 출력을 구분한다.

~~~powershell
$env:CARGO_TARGET_DIR = "$pwd/target/v04-p1"
$env:CARGO_PROFILE_TEST_DEBUG = "0"
$env:CARGO_PROFILE_TEST_INCREMENTAL = "false"
$env:AIHACK_A52_SAMPLES = "$pwd/target/v04/P7/fix52/samples"
cargo test --locked -p aihack --test v04_p7 audit52 -- --nocapture --test-threads=1
cargo test --locked -p aihack-tui -p aihack-runtime
cargo test --locked --config profile.test.package.aihack-runtime.opt-level=1 --config profile.test.package.aihack-core.opt-level=1 -p aihack --test v04_p7 --test ui_screens --test ui_runtime_smoke --test ui_debug --test audit35_remediation --test save_load --test save_validation --test v04_p4 --test v04_p6 --test r8_documentation
cargo test --locked --manifest-path apps/aihack-desktop/src-tauri/Cargo.toml
~~~

