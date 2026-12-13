# AIHack Audit 42 · V04-P2 시작·지도·저장 호환

2026-12-12 23:40 KST · Windows x64 · Rust/Cargo 1.94.1 · **HOLD**

기본 기사·구형 선택, 기본 크기 V1/V4 저장, 6개 분기의 지형과 카메라는 검사 범위에서 정상이다. 변경 전 엔진이 생성한 너비 42의 V1을 정상 로드한 뒤 플레이어가 사라지는 회귀가 있다. 별도로 생성 화면에서 거부된 키가 선택값을 바꾼다.

|ID|심각도·상태|영향|
|---|---|---|
|A42-IMP-01|Major · Needs Fix|허용된 비표준 크기 구형 저장에서 플레이어와 일부 지도 칸이 표시·클릭 범위를 벗어난다. P2 차단|
|A42-IMP-02|Minor · Needs Fix|직업을 순환한 뒤 무시된 입력이 다음 확인 대상에 반영된다. 기존 결함이며 P2 시작 화면 담당에게 이관|

## 1. 기준과 범위

대상은 `main`의 `8a7467b96a23288612d7a552e16cad0561d5e57a` 위 미커밋 작업본이다. 시작 시 변경·미추적 파일 38개를 해시로 고정했다. [제품 계약](../../spec.md) 19행, [설계](../../designs.md) 18~28행, [실행 계획](../../IMPLEMENTATION_ROADMAP.md) 9·25~30행, [감사 계획](../../audit_roadmap.md) 12~13행, [작업 기록](../V04_BASELINE.md) 5~35행, [감사 41](audit_report_41.md)과 [감사 표준](../../AI_AUDIT_DOC_STANDARD.md)을 기준으로 삼았다.

TUI의 mod·input·render_map·render_panels·viewport·layout, runtime의 campaign_map·terrain·bootstrap·observation·save·session, 구형 콘텐츠 정의와 변경된 테스트·셸 스크립트를 검토했다. 감사 41의 복사본과 차이를 대조했다. 아래 구 빌드 대조는 감사 40 당시의 P2 이전 로컬 빌드로 수행했다. 공개 릴리스 EXE와 동일하다고 가정하지 않았다.

실물 키보드 검증은 사용자 지시대로 후속 비차단이다. A41-IMP-01과 A41-DBG-01은 기존 이관을 유지한다. P3 기억·라벨·로그, P6 전체 자연 진행, Desktop, Linux tmux 실실행, 전체 workspace와 배포는 판정에서 제외했다.

## 2. Pass 1 · 구현 준수

### A42-IMP-01 · 로드에 성공한 V1의 실제 지도 크기와 카메라가 다르다

**기대** 구형 저장을 수용하면 플레이어가 화면 안에 있고 유효 칸과 여백을 실제 맵 크기로 구분해야 한다.

**재현** · `registry.rs`에서 기존 콘텐츠 TOML을 메모리로 읽어 Main 1의 너비만 40에서 42로, 시작 좌표만 (5,5)에서 (40,5)로 바꿨다. `ContentRegistry::from_toml_sources → GameSession::try_new_with_registry → Wait → Wait → TuiApp::quick_save`로 구 빌드의 V1을 생성했다. 이 표본은 기본 배포 맵과 구분되는 사용자 정의 콘텐츠이며 저장 JSON을 편집하지 않았다. 두 빌드 모두 기본 레지스트리의 타이틀에서 L로 같은 파일을 읽었다.

|80×24, seed 42|P2 이전|P2 작업본|
|---|---|---|
|로드 결과|Playing · (40,5) · 0턴|Playing · (40,5) · 0턴|
|월드 해시|8f8feeb7b83d94c4|8f8feeb7b83d94c4|
|공개 관측의 플레이어 위치 타일|있음|있음|
|world_to_terminal 및 실제 지도|좌표 (26,10), @ 표시|None, @ 없음|

별도 Windows ConPTY에서 현행 debug EXE에 같은 V1 복사본을 로드했다. COMMANDS 진입 후 일반 V1은 @ 1개, 위 V1은 0개였다. 추가 합성 V1에서도 60×24·80×24·160×48 모두 같은 차이가 났다. 일반 V1 40×20과 캠페인 V4 80×21은 정상이다. 저장 바이트 손상은 관측되지 않았다.

**원인** · [terrain.rs](../../crates/aihack-runtime/src/terrain.rs) 6~12행이 캠페인 유무로 80×21 또는 40×20을 고정한다. 이 값이 TerrainView의 셀 범위와 [viewport.rs](../../apps/aihack-tui/src/tui/viewport.rs) 26~65행의 양방향 변환을 동시에 제한한다. [save.rs](../../crates/aihack-runtime/src/save.rs) 702~782행에서 구형 맵의 양수 크기·타일 수·레벨 ID가 유효하면 이 표본은 수용된다. 화면을 넓혀도 x=40을 표현할 수 없다.

**수정과 재감사** · P2 코더는 실제 로드된 층의 가로·세로를 표시와 입력이 공유하도록 한다. 관측된 타일의 최댓값은 탐험에 따라 바뀌므로 크기 근거로 쓰지 않는다. 저장 수용 범위 축소나 공개 계약 변경이 필요하면 먼저 호환 정책을 확인한다. 보존한 V1으로 L → @ 1개 → 현재 칸 좌표 왕복 → 인접 클릭 → 축소·복구 → 저장·재로드를 확인한다. 일반 V1/V4와 작은 구형 맵의 여백 무시도 유지한다.

### A42-IMP-02 · 처리되지 않은 직업 키가 선택값을 바꾼다

**기대** 생성 화면에서 Tab으로 Scout를 선택한 뒤 Release·Repeat·전환 보호로 거부된 Press는 선택과 다음 Enter의 대상 모두 유지한다.

**관측** · 80×24, seed 42, 타이틀 Enter 후 650ms 뒤 Tab. 각각 새 세션에서 650ms 뒤 3 Release, 650ms 뒤 3 Repeat, 100ms 뒤 3 Press를 전달했다. 세 경우 모두 dispatcher는 None을 반환했다. 화면은 Scout에서 Mage로 바뀌었고 다음 독립 Enter로 Mage가 시작됐다. 구 빌드에서도 Tab 직후의 직업만 Knight였으며 같은 부작용이 있었다.

Windows ConPTY에서도 Tab만 보내고 확인하면 Scout였다. Tab 100ms 뒤 3을 보내면 생성 화면에 남아 있다가 750ms 뒤 Enter를 눌렀을 때 Mage로 시작했다. 700ms 뒤의 정상 3은 Enter 전에 Mage로 바로 시작했다. 세 결과를 저장·재로드했다. Release와 Repeat의 구분은 합성 KeyEvent로 검증했다. 화면에 바뀐 선택이 표시되고 사용자가 다시 확인해야 하므로 Minor로 분류했다.

**원인과 수정** · [mod.rs](../../apps/aihack-tui/src/tui/mod.rs) 2215~2257행이 필터 호출 전에 role·race·alignment를 대입한다. 후보 계산을 조회로 한정하고 필요한 변경은 승인 후 처리한다. P2 담당은 위 세 경우와 정상 3, Enter, 확인 클릭을 대조한다. 후보 반환값과 화면의 Selected, 최종 직업을 모두 검사한다.

## 3. Pass 2 · 독립 대조 및 회귀

|범위|결과|
|---|---|
|생성·크기 변경|60×24, 80×24, 160×48에서 Enter와 확인 클릭은 기사 `f2f7005998fdb0bd`, 0과 Legacy 클릭은 구형 `c8849218d6fad8fd`. 지도 영역 전 칸의 좌표 변환과 대표 여백 클릭 확인. 50×18 왕복 후 직업·던지기 메뉴 유지|
|지도 생성·연결|seed 42·7·1234·0·271828·99999, 각 24층. 구·신 빌드의 최초 V4 저장 SHA-256이 시드별로 일치. 144층에서 계단·포털 258개, 문·숨은 문 168개 중 기하상 미연결 0개|
|도달성 한계|상행 계단에서 4방향으로 탐색하고 벽·바위·물·용암은 제외했다. 문·숨은 문 통과를 허용한 구조 검사다. 실전 문 개방은 기존 seed 42 기사 9턴 복도 진입 회귀, 캠페인 진행은 네 직업 엔진 명령 승천 검사로 별도 확인했다|
|카메라와 계단|강제 배치한 Main 1 하행 계단 (66,14)에서 80×24 → 160×48 → 50×18 → 60×24 → 80×24. @와 역변환 일치, 왼쪽 클릭은 서쪽 후보, 복구 후 원점 (28,1). >로 Main 2 진입|
|기본 저장 호환|P2 이전 V1/V4 1턴 표본 복사본을 타이틀 L로 로드했다. 다음 대기 후 각각 `baeb7bb339a190d6`, `eddd0607ec0b81f4`로 신규 세션 대조와 일치. 원본 바이트 불변. V3는 기존 합성 검사 범위|

기존 Cargo 검사 **176건 성공, 실패·무시 0건**이다. TUI 50건과 루트 126건이며 위 추가 결함 재현은 이 수에 포함되지 않는다. debug 빌드, Clippy, fmt, diff, Git Bash의 세 스크립트 문법 검사 성공. 최초 ConPTY 보조 코드 조립에서 줄바꿈 처리 오류로 다른 입력을 보낸 `startpty` 실행은 폐기 판정했다. 입력 순서를 확인한 `creation.rs`와 그 로그만 직업 판정에 사용했다.

~~~powershell
$env:CARGO_TARGET_DIR = "$pwd/target/v04-p1"
cargo build --locked -p aihack-tui --bin aihack
cargo test --locked -p aihack-tui
cargo test --locked --no-fail-fast -p aihack --test stage7_p13 --test save_load --test save_validation --test campaign --test campaign_p4 --test audit37_remediation --test audit35_remediation --test stage4_p10 --test ma2_ui_selection --test ui_input_mapping --test ui_screens --test ui_runtime_smoke --test r8_documentation --test build_contract
cargo clippy --locked -p aihack-tui -p aihack-runtime --all-targets -- -D warnings
cargo fmt --all -- --check
git diff --check
~~~

## 4. Pass 3 · 입력·저장 및 판정

새 지형 표시는 공개 관측과 생성기의 방 경계를 사용한다. 확인한 숨은 문·미탐험 표본에서 새 노출을 발견하지 않았다. 미가시 기억 갱신 문제는 P3에 남는다. 저장 원본을 바꾸거나 새 권한을 요구한 경로는 없었다. A42-IMP-01은 수용된 상태를 UI가 표시하지 못하는 결함으로 집계했다. 관점 간 충돌과 신규 수용 위험은 없다.

**P2 HOLD** · A42-IMP-01의 구 저장 재현을 해소하고 재감사하기 전 P3 통합은 보류한다. A42-IMP-02는 같은 시정 단위에서 확인을 권한다. 실물 키보드 미실시는 차단 사유에 포함하지 않았다.

## 5. 증거와 코더 인계

- 원시 자료는 `target/v04/P2/audit42-20261212/`에 있다. 입력 목록 `inputs.csv` SHA-256은 `33F4023AC6D7A148D83500725E1B9C404919960C91DAE782A78F3E4D15ED728E`, ConPTY debug EXE는 `D6B9F0744ED1E0CF67DBDB3A5632C9485CB10A25A8C25B066BA18A77BF5B41FD`다.
- 로컬 보존본 `.antigravity/archive/20261212-8a7467b96a23-V04-Audit42/evidence.zip` SHA-256은 `A5BA769222EAF1B2E13D290DE3454A968B111EB4618BD509B607FE665809E719`이다. 35개 항목을 해시 대조했다. 구 빌드 생성 `registry-old.json`의 SHA-256은 `133227F64B9345E7290F4EE0C32C8A1C84EC7B1B10F146B165BE2F90A293AAD9`이다.
- 가장 짧은 재현은 새 임시 저장 폴더에 `registry-old.json`을 `quick-save.json`으로 복사하고 현행 aihack에 `--seed 42 --save-dir`로 그 폴더를 지정한 뒤 L을 누르는 것이다. 같은 방식으로 `v1.json`을 대조한다. 원본은 보존한다.
- 자동 재현은 새 폴더에 압축을 풀어 프로젝트 루트에서 그 폴더의 `run.ps1`에 `ui now`, `creation now`를 각각 전달한다. `registry-old`와 `v1` 하위 폴더에 동명 JSON을 각각 `quick-save.json`으로 복사하면 `loadpty now`를 실행할 수 있다. 도구는 위 Cargo 캐시의 해당 rlib 이름을 사용한다. `old`는 감사 40의 별도 빌드 캐시에 의존한다.

~~~text
docs/audit/audit_report_42.md와 현행 계약·코드를 대조하세요. A42-IMP-01은 제공된 V1을 실제로 로드하고 표시·클릭·복구를 확인하세요. A42-IMP-02는 거부된 키가 직업과 종족·성향을 바꾸지 않도록 회귀를 추가하세요. 계약 변경이 필요하면 문서부터 정리하고 수정 전후 결과를 별도 기록하세요. 실물 키보드는 후속 비차단입니다.
~~~
