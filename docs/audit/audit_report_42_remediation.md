# Audit 42 시정 기록 · V04-P2

2026-12-12 23:55 KST · [감사 원문](audit_report_42.md) · [지도 계약](../../designs.md) · [로드맵](../../IMPLEMENTATION_ROADMAP.md)

main 8a7467b 위 미커밋 작업본에서 감사 inputs.csv 38개와 원본 증거 ZIP, registry-old.json, Windows 실행파일 해시가 모두 감사 기록과 일치했다. 원본은 보존하고 target/v04/P2/a42-fix의 독립 복사본에서 재현한다.

구현 결정 · 런타임이 현재 층의 실제 크기를 내부 관측 메타데이터로 채운다. 기존 관측 JSON과 저장·리플레이는 변경하지 않는다. 직렬화된 과거 관측만 재생할 때는 크기 정보가 없으므로 기존 표준 크기를 사용한다. 실제 V1/V4 로드는 현재 층에서 다시 관측한다. 지형은 관측 칸만 저장해 지도 면적의 i16 곱셈과 큰 빈 영역 할당을 피한다.

1. A42-IMP-01은 구 빌드가 사용자 정의 콘텐츠로 생성한 42×20 V1을 그대로 사용한다. 타이틀 L, 플레이어 표시와 좌표 왕복, 인접 클릭, 여백, 축소·복귀, 저장·재로드를 검사한다. 수용 범위 축소 없이 현재 층 크기를 사용한다. 일반 V1/V4와 더 작은 구형 지도도 대조한다.
2. A42-IMP-02는 직업 순환 뒤 Release·Repeat·보호 구간 Press와 정상 단축키를 대조한다. 승인 전에는 선택을 쓰지 않고 키보드와 마우스가 같은 후보 계산을 사용한다. Selected 행과 Enter·클릭 결과, 직업·종족·성향을 확인한다.
3. 실패 회귀 → 제품 수정 → 감사 재현 도구 및 관련 회귀·정적 검사 → 결과 기록 순서다. 실물 키보드는 미실시·후속 비차단이다. A41 이관과 P3 통합 보류는 유지한다.

## 시정 결과 · 2026-12-13 00:01 KST

두 건 모두 코더 검증을 마쳤으며 독립 재감사 전까지 P2 HOLD다. 감사 원본과 감사 ZIP을 변경하지 않았다. 아래 파일명은 별도 실행 폴더 target/v04/P2/a42-fix 기준이다.

### A42-IMP-01 · Major

[보존 표본](../../tests/fixtures/a42_registry_old_v1.json)은 감사의 registry-old.json과 동일한 66,617바이트다. .gitattributes로 체크아웃 줄바꿈 변환을 막았다. SHA-256은 133227F64B9345E7290F4EE0C32C8A1C84EC7B1B10F146B165BE2F90A293AAD9다. 실제 사용자 데이터가 아닌 감사 42의 구 빌드 사용자 정의 콘텐츠 표본이다.

- 수정 전 L은 정상적으로 Playing으로 전환했다. (40,5) 타일은 관측됐지만 고정 40×20 범위로 잘려 좌표가 None이고 ConPTY에서 @가 0개였다. 기본 V1은 1개였다. 37×18 입력도 40×20으로 처리됐다. registry-red.log, loadpty-red.log, red-both.log, red-small.log에서 확인한다.
- [런타임 관측](../../crates/aihack-runtime/src/observation.rs)은 매번 current_map의 실제 너비와 높이를 [Observation](../../crates/aihack-ai-contract/src/observation.rs)의 로컬 map_dimensions에 담는다. [TerrainView](../../crates/aihack-runtime/src/terrain.rs)와 [Viewport](../../apps/aihack-tui/src/tui/viewport.rs)가 같은 크기를 읽는다. 렌더링·역변환은 같은 유효 사각형을 사용한다. 관측의 최댓값을 사용하지 않는다. 직렬화 제외 필드이므로 관측 JSON 단독 복원은 표준 크기로 돌아가며, 실행 중 세션과 저장 로드는 실제 크기를 재생성한다. 저장 검증과 버전, AI 전송 형식은 유지했다.
- 수정 후 80×24에서 (40,5) ↔ (45,5), 0턴 월드 해시 8f8feeb7b83d94c4 유지. ConPTY는 일반 V1과 너비 42 V1 모두 @ 1개다. [TUI 회귀](../../apps/aihack-tui/tests/ma2_play.rs)는 80×24 → 60×24 → 50×18 크기 안내 → 160×48 → 80×24, 바닥·좌표·여백·인접 클릭을 확인했다. 실제 서쪽 클릭으로 (39,5), 1턴이 됐고 S → 새 앱 → L에서 revision과 너비가 일치했다. 원본과 별도 복사본 해시 불변. [작은 지도 회귀](../../tests/ma2_ui_selection.rs)는 37×18 실제 여백과 계단 강제 배치 후 37×18 → 40×20 → 37×18 크기 전환을 확인했다. registry-green.log, loadpty-green.log, tui.log, root.log 참조.

### A42-IMP-02 · Minor

[생성 화면](../../apps/aihack-tui/src/tui/mod.rs)에서 단축키 후보를 계산할 때 필터보다 먼저 선택을 대입했다. 키보드와 마우스의 직업 후보 계산을 읽기 전용으로 합치고 현재 선택을 확정하는 Enter·클릭 경로를 유지했다.

|경계|수정 전|수정 후|
|---|---|---|
|Tab 후 3 Release·Repeat 각 650ms, Press 100ms|None인데 Selected와 확인 결과가 Mage|None, Neutral Human Scout 유지. Enter와 확인 클릭 모두 Scout|
|ConPTY Tab → 100ms 뒤 3 → 750ms 뒤 Enter|저장 복구 Mage 7dc376661859db67|Tab 단독과 같은 Scout c4be9cc55d65a5f7|
|ConPTY Tab → 700ms 뒤 정상 3|즉시 Mage|동일하게 Enter 없이 Mage 7dc376661859db67|
|종족·성향 자동 보정 경계|Scout에서 Knight 선택 시 보정 가능한 조합|Neutral Elf Scout에서 거부된 1은 Selected 불변, 이후 정상 3 허용|

ui-red.log·creation-red.log와 ui-green.log·creation-green.log를 대조했다. Release·Repeat 판정은 합성 KeyEvent이며 실제 ConPTY 결과는 Press 간격과 저장 복구에 한정한다.

## 검증과 재현

제품 수정 전 [TUI 회귀](../../apps/aihack-tui/tests/ma2_play.rs) 2건과 [작은 지도 회귀](../../tests/ma2_ui_selection.rs) 1건이 의도한 상태 차이로 실패했다. 최초 테스트 배치에서 루트에 tempfile이 없어 TUI 패키지로 저장 회귀를 옮겼고 최초 수정 중 잘못된 필드 위치도 바로잡았다. 컴파일 실패는 결함 재현 수에 포함하지 않았다.

~~~powershell
cargo build --locked -p aihack-tui --bin aihack
$env:CARGO_TARGET_DIR = "$pwd/target/v04-p1"
cargo test --locked -p aihack-tui
cargo test --locked -p aihack --test ma2_ui_selection --test ai_api_schema --test ui_input_mapping --test ui_runtime_smoke --test ui_screens --test r8_documentation --test save_load --test save_validation --test audit35_remediation --test audit37_remediation --test stage4_p10 --test stage7_p13 --test campaign_p4 --test vision --no-fail-fast
cargo clippy --locked -p aihack-ai-contract -p aihack-runtime -p aihack-tui --all-targets -- -D warnings
cargo fmt --all -- --check
git diff --check
~~~

독립 재현 시 감사 원본의 run.ps1, registry.rs, loadpty.rs, ui.rs, creation.rs를 새 폴더로 복사한다. registry-old와 v1 하위에 해당 JSON을 quick-save.json으로 복사하고 루트에서 새 폴더의 run.ps1에 registry, loadpty, ui, creation을 차례로 첫 인자에 넣고 두 번째 인자로 green을 준다. 과거 로그를 덮어쓰지 않는다. ConPTY 대상 target/v04-p1/debug/aihack.exe의 수정 후 SHA-256은 9475511D87C7F68B09996E5B9F24F8C1DA9296F37049357925C6B086E8B94493이다.

Windows TUI 52건과 루트 111건 총 163건 성공, 실패·무시 0건이다. 개발 빌드, Clippy, fmt, diff 검사 성공. 감사 42의 기존 176건과 검사 범위가 다르다. 지도 생성·장기 승천, 전체 workspace, Linux tmux, 실물 키보드, 배포는 재실행하지 않았다. A40-HW-01은 사용자 결정에 따라 후속 비차단이다.
