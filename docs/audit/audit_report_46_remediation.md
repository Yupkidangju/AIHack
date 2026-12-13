# Audit 46 시정 기록 · V04-P4

2026-12-13 09:07 KST · [감사 46](audit_report_46.md) · [입력 계약](../../designs.md) · [명령 대장](../V04_P4_COMMANDS.md)

main 8a7467b의 미커밋 작업본. 감사 입력 66개, 감사 ZIP, 실행파일, 원본 저장의 SHA-256을 대조했다. 기존 자료는 그대로 두고 target/v04/P4/a46-fix에 별도 증거를 남긴다. A41-IMP-01은 감사 46에서 Verified로 종결했다.

1. A46-IMP-01 · 분수와 싱크대, g 물약 유무에 대해 표시와 키·클릭을 실패 회귀로 고정한다. q의 중복 안내를 제거하고 시작·행동 직후·재로드의 소비 이벤트, 가방, 턴, RNG, 다음 행동을 대조한다.
2. A46-IMP-02 · 사용 불가 직접 명령, 가능한 명령과 무시할 입력을 대조한다. 안내는 화면에만 남기고 저장 상태·RNG를 유지한다.
3. 변경 후 실제 Windows ConPTY와 관련 회귀·정적 검사를 확인한다. A44-DBG-01은 P9, A41-DBG-01은 P0 유지보수, 실물 키보드는 비차단 후속이다.

## 수정 전 실패

[신규 회귀](../../tests/v04_p4.rs) 4건을 먼저 추가했다. cases-red.log에서 분수·싱크대의 중복 [g]와 쉼표 무응답 3건이 실패했다. 미지원 키·Release·Repeat·모달·전환 보호의 음성 대조는 통과했다.

감사의 보존 표본 quick-save.json SHA-256은 5CD3BD644FA342911302665D50204F1908AA9630CC34CBA9DFB6DD8470C02628이다. 원본을 별도 경로에 복사해 red/check.ps1로 재현했다. red/pty-red.log에서 q 후 g는 ItemConsumed(229)와 50골드·6개, 기존 물 행의 끝 [g] 클릭은 100골드·7개였다. red/quaff-red.log에서 g 물약이 없는 경우에도 물 행에 [g]가 있었고, g 키는 무응답인 반면 같은 기호를 클릭하면 Drink였다. 기사 시작 위치의 쉼표·B·>·g·D·T는 입력 전후 버퍼가 모두 같았다.

## A46-IMP-01 · 시정 후 검증

[목록 생성](../../apps/aihack-tui/src/tui/play_menu.rs)에서 잘못된 [g]를 제거했다. 일반 Playing의 g는 직접 Drink, q의 물 행은 0, 물약 행은 현재 페이지에 표시된 가방 문자다. 가방에 g가 없으면 메뉴 안 g와 입력 없는 대조군의 화면·저장·RNG가 같다.

아래는 g 물약이 있는 F 표본이다. Windows ConPTY의 별도 프로세스 8개가 L → q → 대상 키 또는 표시 문자 클릭 → S → Q → y를 실행했다. 분수는 감사 표본, 싱크대는 그 복사본의 플레이어를 Main 2의 싱크대로 옮기고 엔진 검증을 거친 표본이다. 80×24, seed 42, q 이후 700ms, 클릭은 1부터 센 6열 11행(0)·13행(g)이다. 각 쌍의 저장 파일은 바이트 단위로 동일했다.

|지형|목록 키와 클릭|제출 명령|턴|RNG draws|골드|가방|물약 229|월드 해시|
|---|---|---|---:|---:|---:|---:|---|---|
|분수|0|Drink|1|3|100|7|유지|3ea736ef86005e64|
|분수|g|Quaff|1|2|50|6|소비|c47c95381d573c38|
|싱크대|0|Drink|1|3|50|7|유지|9e575c8a862b13d6|
|싱크대|g|Quaff|1|2|50|6|소비|7bda9d11859da381|

green/pty-green.log, ANSI 캡처, 네 쌍의 저장과 checks.json에 결과를 남겼다. ItemConsumed는 두 지형 모두 g 물약을 선택할 때만 발생했다. 수치와 보상은 이 시드와 초기 상태에 한정한다. 가방에 g가 없는 경우까지 포함한 TUI 회귀에서도 직접 g·q → 0·물 행 클릭을 엔진 Drink와 비교했다. 동일한 저장 JSON 값과 RNG를 확인하고 새 앱에서 L로 복구한 관측·revision과 다음 대기 해시까지 대조했다.

## A46-IMP-02 · 시정 후 검증

[직접 키 정의](../../apps/aihack-tui/src/tui/input.rs)에 명령과 비활성 문구를 함께 두었다. [실제 dispatcher](../../apps/aihack-tui/src/tui/mod.rs)는 일반 Playing에서 후보가 없는 독립 Press에만 input_notice를 표시한다. 명령을 제출하거나 게임 이벤트를 추가하지 않는다. 내부 지형·아이템·좌표를 포함하지 않는 안내다.

- N · seed 42 기사 시작의 쉼표, B, >, <, g, D, T는 각 명령의 unavailable 안내가 표시됐다. 관측·턴·저장 JSON 값·RNG가 입력 없는 대조군과 일치했고 새 앱 로드 후 다음 대기 결과도 같았다.
- 미지원 문자, Release, Repeat, 목록에서 할당되지 않은 g, 메뉴 취소 직후 보호 중인 g에는 새 안내가 없다. 빈 목록과 실제 제출 후 거절 안내는 별도 회귀를 유지했다.
- 기존 43종의 P4 출력 행을 이전 matrix.log와 이름으로 대조해 대상·턴·자원·반응·표시·복원 해시가 모두 일치했다. 가능한 칸에서의 이동·계단·분기·픽업·결제·장비 해제와 입력 보호가 유지됐다.
- A41-IMP-01은 감사 46의 Verified로 종결한다. P4의 focus_preserves_movement_but_never_rearms_creation도 다시 확인했다.

## 재현

~~~powershell
cargo build --locked -p aihack-tui --bin aihack
$env:CARGO_TARGET_DIR = "$pwd/target/v04-p1"
cargo test --locked -p aihack --test v04_p4 -- --nocapture --test-threads=1
cargo test --locked -p aihack-tui
cargo test --locked --no-fail-fast -p aihack --test ui_input_mapping --test ma2_ui_selection --test ui_screens --test ui_runtime_smoke --test stage3_p9 --test audit44_remediation --test r8_documentation --test build_contract
cargo clippy --locked -p aihack-tui --all-targets -- -D warnings
cargo clippy --locked -p aihack --test v04_p4 -- -D warnings
cargo fmt --all -- --check
git diff --check
~~~

보조 검사는 보존본의 green 디렉터리를 새 임시 경로로 복사하고 루트에서 복사본의 check.ps1에 pty와 별도 실행 이름을 전달한다. 해당 스크립트의 로컬 rlib 경로 및 빌드 이름을 확인한다. red는 수정 전 좌표와 바이너리의 역사 기록이다. 감사 원본에서 재실행하지 않는다.

## 마감 · 2026-12-13 09:17 KST

v04_p4 18건, TUI 54건, 루트 관련 검사 66건 총 138건 성공, 실패·무시 0건. 두 Clippy 검사, fmt, diff 및 Windows 개발 빌드도 성공했다. 8개 ConPTY 실험은 별도다. 이전 380건 전체, Linux, 실물 키보드, 외부 모델, Desktop·배포는 재검증하지 않았다.

수정 후 ConPTY 대상 EXE SHA-256은 A82A3A211278A76E229DF5D49AD1EF0CDD8CCAC75D8E14A1B8328F417C732E49, 기본 개발판 target/debug/aihack.exe는 61EED226C2A87DF686F5D78185E51CCF6B9AA31F3FE698E1BC03256A831E5FE1이다. 기존 감사 ZIP·시작 표본·보고서 원문은 해시 불변이다. 별도 .antigravity/archive/20261213-8a7467b96a23-V04-Audit46-fix/evidence.zip 및 sha256.json에 전후 자료를 보존했다. A46-IMP-01·02는 코더 시정 완료, P4 독립 재감사 대기다. P5에는 착수하지 않았다.
