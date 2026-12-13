# AIHack Audit 43 · V04-P2 재감사

2026-12-13 00:09 KST · Windows x64 · Rust/Cargo 1.94.1 · **P2 PASS · P3 통합 진입 가능**

[감사 42](audit_report_42.md)의 두 건을 원래 재현 조건에서 종결한다. 신규 차단 결함은 발견하지 않았다. 이번 판정은 P2에 한정한다. v0.4.0 전체와 게시 판정에는 변경이 없다.

|기존 ID · Re-audit #1|판정|독립 검증 결과|
|---|---|---|
|A42-IMP-01 · Major|Verified · 종결|보존 V1의 플레이어가 다시 표시된다. 지도 좌표 왕복, 실제 클릭 이동, 다른 크기의 층 전환, 저장·재로드 성공|
|A42-IMP-02 · Minor|Verified · 종결|거부된 직업 키는 선택값과 확인 결과를 바꾸지 않는다. 정상 단축키는 즉시 해당 직업으로 시작한다|

## 1. 범위와 판정 기준

`main`의 `8a7467b96a23288612d7a552e16cad0561d5e57a` 위 미커밋 작업본으로, 감사 시작 시 변경·미추적 파일 45개의 SHA-256을 고정했다. [감사 표준](../../AI_AUDIT_DOC_STANDARD.md) §16, [제품 계약](../../spec.md) 19~21행, [입력·지도 설계](../../designs.md) 18~24행, [감사 계획](../../audit_roadmap.md) 12~13행, [실행 계획](../../IMPLEMENTATION_ROADMAP.md), [시정 기록](audit_report_42_remediation.md)과 실제 변경을 대조했다.

감사 42의 6개 시드·144층 생성과 엔진 명령 승천 결과는 생성기·명령 구현이 그대로여서 재사용했다. 이번에는 관측 생성, 클라이언트 경계, 표시와 역변환, 생성 화면에 집중했다. 전체 workspace·Linux tmux·배포·P3 이후 기능은 재검증하지 않았다. 실물 키보드 4조합은 사용자 결정에 따라 후속 비차단이다. [감사 41](audit_report_41.md)의 두 Minor도 기존 이관을 유지한다.

## 2. Pass 1 · 구현과 재현

### A42-IMP-01

[런타임 관측](../../crates/aihack-runtime/src/observation.rs) 166행에서 현재 층 크기를 채운다. [지형 표시](../../crates/aihack-runtime/src/terrain.rs)와 [카메라](../../apps/aihack-tui/src/tui/viewport.rs)가 같은 크기를 읽는다. 관측한 칸만 보관하며 탐험 범위로 지도 크기를 추정하지 않는다.

- 감사 42의 보존 ZIP 해시를 확인하고 새 경로에 추출했다. [회귀 표본](../../tests/fixtures/a42_registry_old_v1.json)과 원본 `registry-old.json`의 SHA-256은 모두 `133227F64B9345E7290F4EE0C32C8A1C84EC7B1B10F146B165BE2F90A293AAD9`다. `.gitattributes`의 text 속성은 unset이다.
- seed 42의 타이틀 L로 42×20 V1을 읽었다. 80×24에서 (40,5)가 화면 (45,5)에 표시되고 해시는 `8f8feeb7b83d94c4`로 유지됐다. Windows ConPTY의 COMMANDS 진입 후 일반 V1과 보존 V1 모두 @가 한 개였다. 이전 보존 V1은 0개였다.
- [TUI 회귀](../../apps/aihack-tui/tests/ma2_play.rs) 705행부터 서쪽 클릭 후 (39,5) 1턴, S → 새 앱 → L과 너비 42를 확인했다. [작은 지도 회귀](../../tests/ma2_ui_selection.rs) 425행부터 미탐험 여백 무시 및 계단에 강제 배치한 37×18 → 40×20 → 37×18 전환도 성공했다.
- 추가 독립 검사 `rect.rs`는 사용자 정의 콘텐츠의 42×20·39×29·257×137 지도 오른쪽 아래에서 시작했다. 60×24·160×48·80×24 각각에서 전체 지도 패널 칸을 독립 계산한 좌표와 대조했다. 유효 영역과 여백이 모두 일치했고 북쪽 클릭 후 1턴에 재저장·새 앱 로드한 관측과 revision이 같았다. 마지막 지도는 면적 35,209칸으로 i16 양수 범위를 넘는다.
- 일반 V1/V4의 다음 대기 결과는 각각 `baeb7bb339a190d6`, `eddd0607ec0b81f4`로 이전 대조군과 일치했다. 캠페인 Main 1 계단 (66,14) 강제 배치에서 축소·복구, 서쪽 클릭 후보, Main 2 진입도 성공했다.

### A42-IMP-02

[mod.rs](../../apps/aihack-tui/src/tui/mod.rs) 730~751, 1985~2013, 2205~2234행에서 키보드와 마우스가 읽기 전용 직업 후보 계산을 공유한다. [회귀 검사](../../apps/aihack-tui/tests/ma2_play.rs) 646행부터 선택 행, Enter·확인 클릭, 종족·성향 보정 경계를 확인했다.

|seed 42 · 생성 화면에서 Tab 이후|수정 전|재감사|
|---|---|---|
|3 Release 또는 Repeat, 각 650ms 뒤|후보 None인데 Mage로 변경|None, Neutral Human Scout 유지|
|3 Press 100ms 뒤 → 750ms 뒤 Enter|Mage로 시작|Scout, Tab 단독과 같은 `c4be9cc55d65a5f7`|
|3 Press 700ms 뒤|즉시 Mage|즉시 Mage, `7dc376661859db67`|

Release와 Repeat는 합성 KeyEvent로, 두 Press 간격과 실제 저장 결과는 Windows ConPTY에서 확인했다. 기본 기사·0 구형의 키/클릭 대조와 50×18 축소 후 직업·던지기 메뉴 복원도 통과했다.

## 3. Pass 2·3 · 호환성과 잔여 범위

**관측 JSON과 Rust 타입의 차이** · [Observation](../../crates/aihack-ai-contract/src/observation.rs) 177~188행의 공개 필드 `map_dimensions`는 직렬화에서 제외된다. 감사 40의 구 빌드와 이번 빌드로 일반 V1, V4, 보존 V1을 읽고 관측 JSON을 비교했다. 각각 18,826·13,491·13,938바이트로 SHA-256이 쌍별로 일치했다. 세 저장 복사본도 바뀌지 않았다. 새 외부 전송 필드나 저장 수용 범위 축소는 발견하지 않았다.

**Info · 후속 호환성 주의** · JSON만 역직렬화하면 크기는 None이며 표준 크기로 돌아간다. `rect.rs`에서 원 관측과의 차이는 이 필드 하나였다. 실제 저장 로드는 현재 층에서 다시 생성하므로 이 제한을 받지 않는다. [GameClient](../../crates/aihack-runtime/src/client.rs) 메서드 서명은 유지됐다. Rust에서 Observation을 전체 필드로 직접 생성·분해하는 외부 코드는 새 필드 대응이 필요할 수 있다. 별도 외부 소비자 빌드는 확인하지 않았다. P7 공개 모델 설계에서 비표준 지도를 JSON만으로 복원한다고 가정하지 않는다.

관점 간 판정 충돌, 신규 수용 위험, P2 통과 전 필수 수정은 없다.

## 4. 검증과 증거

**167건 성공, 실패·무시 0건**. TUI 52건과 루트 111건에 런타임 계약 4건을 추가했다. 감사 42의 176건과 검사 구성이 다르다. Clippy·fmt·diff 검사도 성공했다.

~~~powershell
$env:CARGO_TARGET_DIR = "$pwd/target/v04-p1"
cargo test --locked -p aihack-tui
cargo test --locked -p aihack --test ma2_ui_selection --test ai_api_schema --test ui_input_mapping --test ui_runtime_smoke --test ui_screens --test r8_documentation --test save_load --test save_validation --test audit35_remediation --test audit37_remediation --test stage4_p10 --test stage7_p13 --test campaign_p4 --test vision --no-fail-fast
cargo test --locked -p aihack-runtime --test game_client_contract --test projection_contract --test game_session_contract --test vision_contract
cargo clippy --locked -p aihack-ai-contract -p aihack-tui -p aihack-runtime --all-targets -- -D warnings
cargo fmt --all -- --check
git diff --check
~~~

- 원시 자료는 `target/v04/P2/audit43-20261213/`에 있다. ConPTY debug EXE SHA-256은 `9475511D87C7F68B09996E5B9F24F8C1DA9296F37049357925C6B086E8B94493`이다.
- 로컬 보존본 `.antigravity/archive/20261213-8a7467b96a23-V04-Audit43/evidence.zip`의 36개 항목을 원본과 해시 대조했다. ZIP SHA-256은 `32A8023F7B8C98CC579F8553DECAC71DECDF975289DC564C816681D6080A2A0C`이다.
- 재현 시 새 폴더에 감사 43 보존본을 풀고 감사 42의 `registry-old.json`, `v1.json`, `v4.json`을 각각 같은 이름의 하위 폴더에 `quick-save.json`으로 복사한다. 프로젝트 루트에서 새 폴더의 `wide.ps1` 실행 후 `run.ps1`에 registry·loadpty·ui·creation·restore·stairs를 각각 첫 인자로, audit을 두 번째 인자로 준다. `check.ps1 rect now`와 `check.ps1 wire old`, `check.ps1 wire now`는 추가 대조다. 스크립트는 해당 로컬 Cargo 캐시와 rlib 이름에 의존한다.

## 5. Coder Handoff

~~~text
docs/audit/audit_report_43.md를 현행 문서와 코드에 대조해 A42-IMP-01·02 종결 및 P2 PASS를 구현 로드맵과 현황에 반영하세요. 감사 42의 원 기록과 회귀 표본은 보존하세요. P3 진입 가능하며 실물 키보드는 후속 비차단입니다.
~~~
