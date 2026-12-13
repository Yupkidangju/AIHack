# AIHack Audit 44 · V04-P3 시야·기억·진영

2026-12-13 00:48 KST · Windows x64 · Rust/Cargo 1.94.1 · **HOLD**

지도 기억과 기존 G04·G05 재현은 개선됐다. 하지만 명령을 고르기 전에는 선택지가 숨은 지형을 드러내고, 실행 후에는 보지 못한 물건의 정확한 착지 좌표가 기록된다. 두 경로 모두 상태 주입 없이 재현했다. P4 통합 전에 두 Major를 시정하고 재감사한다.

|ID|심각도·상태|담당과 범위|
|---|---|---|
|A44-IMP-01|Major · Needs Fix|P3 런타임·TUI·AI 담당. 관측할 수 없는 문 상태가 선택지로 노출됨|
|A44-IMP-02|Major · Needs Fix|P3 이벤트 공개 담당. 미관측 착지 좌표가 로그·M·F9·AI에 노출됨|
|A44-DBG-01|Minor · Needs Spec Clarification|저장 검증 담당. 형식상 올바른 공개 참조의 신뢰 범위를 P9 저장 호환 점검에 이관|

## 1. 범위와 판정 기준

대상은 `main`의 `8a7467b96a23288612d7a552e16cad0561d5e57a` 위 미커밋 작업본이다. 시작 시 변경·미추적 파일 58개의 해시를 기록했다. [제품 계약](../../spec.md) 21행, [설계](../../designs.md) 26~36행, [ADR-0046](../../DESIGN_DECISIONS.md), [행동표](../V04_BEHAVIOR.md) G04·G05, [실행 계획](../../IMPLEMENTATION_ROADMAP.md) 10행, [감사 계획](../../audit_roadmap.md) 14행, [작업 기록](../V04_BASELINE.md), [감사 표준](../../AI_AUDIT_DOC_STANDARD.md)을 대조했다.

검토 범위는 core의 level·save, runtime의 observation·session·save·vision·monster_ai·spells·projectiles·doors, TUI의 mod·labels·render_map·render_panels·play_menu, LLM service와 관련 회귀다. N은 실제 게임 입력으로 진행한 표본, F는 저장 상태나 관측을 통제한 표본이다. AI는 요청 구성 객체와 직렬화 경로까지 검사했다. 외부 모델은 호출하지 않았다.

## 2. Pass 1 · 구현 준수

### A44-IMP-01 · 숨은 문과 시야 밖 문 상태를 명령 선택지로 판별할 수 있다

**예상** 발견 전 숨은 문과 같은 모양의 일반 벽, 마지막 관측이 같은 두 비가시 문은 행동 전 공개 정보가 같아야 한다. 실제 행동의 성공·실패는 엔진이 판단한다.

**N · 구형 모드** · seed 42, 80×24. 타이틀 Enter → 0 → 소문자 l 9회 → o → l 3회 → 대문자 K. 입력 사이 540ms와 idle 2회를 둔 실제 dispatcher·처리기·렌더러 경로다. 12턴 (11,5)에서 동쪽 (12,5)의 관측 타일은 Wall이고 화면도 벽이다. K 메뉴에 유일한 방향 `[l] East`가 표시되며 AI 행동 목록에도 Kick(East)가 있다. 이때 발차기는 아직 실행하지 않았다. `natural-now.log`, `natural-K.txt` 참조.

**F · 원인 대조** · 같은 위치에서 동쪽 칸만 Wall과 HiddenDoor로 바꿨다. 관측값은 둘 다 Wall이나 일반 벽에는 동쪽 후보가 없었다. 캠페인은 seed 42 기사로 동쪽 5회와 남쪽 1회 이동한 뒤 실명 4턴을 부여하고 (14,5)의 실제 문 상태만 분기했다.

|실제 문|기억과 현재 시야|메뉴 동쪽 후보|AI 요청의 동쪽 명령|
|---|---|---|---|
|Closed|Closed, visible=false|o·K 있음, c 없음|Open·Kick|
|Open|Closed, visible=false|o·K 없음, c 있음|Move·Close|

두 표본의 전체 visible_tiles와 LlmObservationView는 같았다. F9와 LlmRequestInput.action_space는 달랐다. 4회 대기 후 시야가 돌아오면 그때부터 지도에 각 상태가 정상 반영됐다. `boundary-now.log`, `menu-*.txt` 참조.

**원인** · [observation.rs](../../crates/aihack-runtime/src/observation.rs) 715~730·818~832행이 실제 맵에서 이동·개폐·발차기 가능 여부를 구하고 HiddenDoor도 발차기 대상에 넣는다. [play_menu.rs](../../apps/aihack-tui/src/tui/play_menu.rs) 165~232행과 [F9](../../apps/aihack-tui/src/tui/render_panels.rs) 789~836행이 이를 사용한다. [service.rs](../../crates/aihack-llm/src/service.rs) 454~464·724~749행은 관측 요약과 별도로 action_space를 요청에 넣는다.

**수정·재감사** · 실제 명령 판정과 사용자에게 제시할 시도 가능 방향을 구분한다. 표시·키 입력·F9·AI에서 같은 공개 기준을 적용한다. K만 감추면 이동과 o/c 차이가 남는다. 위 두 쌍의 행동 전 공개 출력과 후보 순서가 일치하고, 발견·재관측 후에는 정상적으로 차이가 나며, 실제 이동·개폐·발차기 및 거절 시 턴·RNG 규칙이 보존되는지 확인한다.

### A44-IMP-02 · 시야 밖 착지 좌표가 그대로 공개된다

**N · 실제 Windows ConPTY** · seed 42, 80×24. Enter → 1 → l 5회 → j → o → l → t → a → l → M. 8턴에 플레이어는 (13,5)이고 물건은 17칸 떨어진 (30,5)에 착지했다. 이 칸은 공개 관측에 없는데 한 줄 로그와 M에 `/ threw (30,5)`가 표시됐다. Esc → S → Q → y 이후 새 앱에서 L로 읽어도 동일하다. 160×48 F9와 AI 요청의 last_events에도 해당 좌표가 있었다. 월드 해시는 `f0d676d18592735b`다. `landing.ansi`, `landing-save.json`, `landing-M.txt`, `history-now.log` 참조.

**F · 실명 대조** · A44-IMP-01의 캠페인 표본에서 같은 방향으로 같은 물건을 던졌다. 볼 수 있는 칸은 본인 위치 하나다. 닫힌 문에서는 (13,5), 열린 문에서는 (30,5)가 LOG·M·AI에 기록됐다. 본인이 던졌다는 사실과 정확한 착지 위치의 공개 조건이 구분되지 않는다. `impact-now.log`, `throw-*.txt` 참조.

**원인** · [projectiles.rs](../../crates/aihack-runtime/src/systems/projectiles.rs) 322행은 재생에 필요한 실제 좌표를 기록한다. [session.rs](../../crates/aihack-runtime/src/session.rs) 482~505행은 몬스터 행동 전 이벤트의 목격값을 true로 두고, [event_is_public](../../crates/aihack-runtime/src/observation.rs) 36~76행은 ItemThrown을 기본 분기로 통과시킨다. 공개 이력은 원본 이벤트 전체를 다시 읽는다. [표시](../../apps/aihack-tui/src/tui/render_panels.rs) 510행과 AI 요약 양쪽에 실제 좌표가 전달된다.

**수정·재감사** · 원본 이벤트와 착지 규칙을 유지한다. 행동 당시 인지 가능했던 정보만 공개 이력에 남기고, 미관측 시에는 투척 사실만 알려야 한다. 화면 문자열만 고치면 AI에 좌표가 남는다. 가시·비가시 착지, 실명, 이후 재관측과 저장 복귀에서 LOG·M·F9·AI를 대조한다. 재생 원본에는 실제 좌표가 유지돼야 한다.

## 3. Pass 2 · 저장과 검사 품질

### A44-DBG-01 · 공개 이벤트 인덱스의 형식 검증과 신뢰 범위

**F · 저장 복사본 한정** · 정상 ConPTY의 `terminal-save.json`에서 원래 공개 목록은 0,1,2,3,5,6,8이었다. 공개 목록에 4만 순서대로 삽입한 복사본을 타이틀 L로 읽으면 이전에 숨었던 (64,5) 이동이 M·F9·AI에 나타났다. 정상본과 변경본 모두 Playing이며 게임 규칙 해시는 `dd068f4f2a03c6f8`로 같다. 중복 4,4와 범위 밖 9는 거절됐다. 빈 목록은 정상 수용됐다.

[save.rs](../../crates/aihack-runtime/src/save.rs) 594~606행은 길이·순서·범위를 검사하고 [session.rs](../../crates/aihack-runtime/src/session.rs) 471~480행은 참조된 이벤트를 신뢰한다. ADR-0046에서 해시가 표시용 이력을 제외하는 것은 의도된 설계다. 자연 저장에서 잘못된 인덱스가 생성됐다는 증거는 없다. 신뢰할 수 없는 저장도 과거 공개 여부를 보증할지 명시하고, 필요하면 발생 시점의 공개 결과를 검증할 수 있는 방식으로 보완한다. 현재 시야로 과거 사건을 다시 판정해 소급 공개하지 않는다.

### 검증된 경로

- N · Enter → 1 → w → a → j → M의 실제 ConPTY에서 equip, pet, Recent messages를 확인했다. 원본 (64,5)·(65,4) 이동은 화면에 없었다. 재로드 후 본인 (8,5)과 관측된 개체 (8,4) 이동은 남았다.
- F · 문·각인·제단 기억과 재관측, 안대·광원·텔레파시·적외선, 같은 Pony의 진영 변경, 맵에 라벨을 덮어쓰지 않는 회귀가 통과했다. 실명 중 드래곤 공격 대조에서 HP 28→25와 피격 표시는 유지되고 공격자 이름은 숨었다.
- 감사 43의 V1·V4·wide를 새 경로에 복사해 복구했다. 일반 V1·V4의 다음 대기 해시는 각각 `baeb7bb339a190d6`, `eddd0607ec0b81f4`로 유지됐다.

## 4. Pass 3 · 공개 경계와 최종 판정

위 두 Major는 게임 정보의 공개 범위 위반이다. 외부 전송이 실제 발생했거나 개인정보가 노출됐다는 판정은 없다. 저장 복사본 변이는 신뢰 모델을 구분해 별도 기록했다. 관점 간 충돌과 신규 수용 위험은 없다. 실물 키보드는 사용자 지시에 따른 비차단 후속이다. 전체 workspace·장기 승천·Linux·Desktop·배포는 이번 판정에서 제외했다.

**P3 HOLD** · A44-IMP-01·02를 시정한 뒤 두 자연 경로와 대조군만 우선 재감사한다. 이전 A41 이관은 유지한다.

## 5. 재현과 증거

기존 자동 검사 **279건 성공, 실패·무시 0건**이다. TUI 54건, 루트 221건, runtime 4건이다. Clippy·fmt·diff도 성공했다. 별도 관측 실험은 이 수에 합산하지 않았다.

~~~powershell
$env:CARGO_TARGET_DIR = "$pwd/target/v04-p1"
cargo test --locked -p aihack-tui
cargo test --locked --no-fail-fast -p aihack --test vision --test stage1_fixes --test stage2_p8 --test stage3_p9 --test stage4_p10 --test stage5_p11 --test stage6_p12 --test stage7_p13 --test save_load --test save_validation --test replay --test ui_debug --test ui_effect_projection --test ui_labels --test ui_layout --test ma2_ui_selection --test llm_tui_integration --test llm_transport --test ai_api_schema --test audit35_remediation --test audit37_remediation --test r8_documentation --test ma2_headless_regression --test combat --test campaign_p4 --test audit36_remediation --test transaction --test ui_input_mapping
cargo test --locked -p aihack-runtime --test game_client_contract --test projection_contract --test game_session_contract --test vision_contract
cargo clippy --locked -p aihack-tui -p aihack-runtime -p aihack-core -p aihack-llm --all-targets -- -D warnings
cargo fmt --all -- --check
git diff --check
~~~

- 원시 자료는 `target/v04/P3/audit44-20261213/`에 있다. ConPTY debug EXE SHA-256은 `AA8A346D302D4142E823C144797E89C7CE1FFFB277EF20C11CC4BC3BBB419C76`이다.
- 로컬 보존본 `.antigravity/archive/20261213-8a7467b96a23-V04-Audit44/evidence.zip`은 40개 항목을 해시 대조했다. ZIP SHA-256은 `D9347C9909C4997E1E3BE5CAFA22D3580C3D2439E0E249FBAB3E5C004BEA5E13`이다.
- 보존본은 새 실행 폴더에 풀고 루트에서 실행한다. 복사한 terminal.rs·landing.rs의 고정 출력 경로를 새 폴더로 바꾼 뒤 해당 폴더의 check.ps1에 terminal, landing, natural, boundary, impact, history를 각각 첫 인자로 전달한다. check.ps1은 당시 로컬 Cargo 캐시의 rlib 이름을 참조한다. 새 빌드에서는 일치 여부를 확인한다. 원본 로그와 저장은 보존한다.

## 6. Coder Handoff

~~~text
docs/audit/audit_report_44.md의 두 Major를 현재 문서와 코드에 대조하고 실패 회귀부터 확보하세요. 행동 전 메뉴·F9·AI 선택지와 행동 후 미관측 착지 좌표의 공개 조건을 분리해 시정하세요. 원시 이벤트와 게임 판정은 보존하고 저장 복구까지 대조하세요. A44-DBG-01은 저장 신뢰 범위를 문서에 명시하고 후속 검증으로 추적하세요.
~~~
