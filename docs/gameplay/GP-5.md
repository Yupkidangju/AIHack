# GP-5 기도와 상태 이상

2026-12-15 KST · [로드맵](../GAMEPLAY_REWORK_ROADMAP.md) §3~4 · [인계서](../CODER_HANDOFF_GAMEPLAY_REWORK.md) §4~6 · AGENTS.md §4·16, 구현 문서 표준 §14, 코딩 표준 §5~6 적용. 기준 eec04391f8bb0f8bc621acfed170a744b46eb6be 위 미커밋 작업본. target/v04/gameplay/GP-5/run1/before.zip에 원본과 실행 파일을 대조 보존했다.

[감사 68](../audit/audit_report_68.md)의 GP-4 PASS와 A61-IMP-01 종결을 확인했다. adapter/view.rs가 알려진 +0과 +3만 표시하며, floor_target과 ContainerTake는 공개 순번과 실행 ID를 분리한다. observation.rs의 마법 가방 후보도 자체 무게를 더하지만 systems/containers.rs는 중첩 효과를 먼저 처리한다. A68-IMP-01은 다음 용기 정비에서 다룬다.

## 구현 전 상태 판정표

공통 기준은 [턴 처리](../../crates/aihack-runtime/src/session.rs), [기도](../../crates/aihack-runtime/src/systems/altar.rs), [물약](../../crates/aihack-runtime/src/systems/items.rs), [장비 효과](../../crates/aihack-runtime/src/world.rs), [관측](../../crates/aihack-runtime/src/observation.rs)이다. 아래 숫자는 규칙상 기본값이다. 턴을 쓰는 행동은 처리 후 영양·기도 대기와 타이머 감소, 마비·허기·독 처리, 몬스터 반응을 거친다. 발동 시점에 따라 최초 표시 잔량은 다를 수 있다. 거절·취소는 시간을 소모하지 않는다.

|상태|발동·지속|위험·실제 효과와 해제|표시 우선순위|
|---|---|---|---|
|기도|p, 명령 대기는 20에서 지혜의 12 초과분을 빼되 최소 10. 기사 표본 20, 보통 신앙 대기 100. Shift+P는 장신구|정상 운 +1(상한 13). 동정렬 제단은 저주 해제·물 축복·MP 회복과 HP 치유. 구형은 운 최대 3|명령 가능 여부와 위험 병기, 실제 운 변화는 이력|
|신벌|비정렬 제단 또는 분노·신앙 대기 양수|비정렬 우선 3d8·운 −2·분노 +2·대기 200. 성급한 기도 2d6·운 −1·분노 +1·대기 +100. 분노는 시간만으로 풀리지 않으며 동정렬 헌납으로 완화|직접 실행 전 경고, 피해와 운 변화 보존|
|허기|매 턴 영양 −1, 아뮬렛 귀환 Main 1~5의 15턴마다 추가 −1|1001 이상 포만, 151~1000 보통, 51~150 허기, 1~50 쇠약, 0 이하 실신 진입·10턴마다 마비(쇠약·실신 중 명중 −2), −150 이하 아사. 식사로 회복|임박한 실신·아사와 HP 우선|
|중독|부패·독성 시체, 함정·몬스터 등|잔량 감소, 저항 없으면 HP −1, 자연 회복 제한. 치료 물약·정상 뿔·만료|피해·잔량 우선|
|마비|덫·수면·접촉·실신|행동 제한, 대기와 종료 가능. 남은 턴 경과|최우선 조작 안내|
|실명·안대|실명 물약 기본 12, 안대는 착용 중|시야 제한. 만료·치료와 안대 해제를 구분|잔량과 장비 병기|
|혼란·기절|혼란 물약 12, 저주 뿔은 혼란 최소 5와 기절 최소 3|이동 방향 무작위 변경과 충돌, 각인 왜곡. 치료·만료|입력 전 잔량|
|환각|물약 기본 15|표현 교란. 치료·만료|위험 상태와 구별|
|부양|물약 기본 20 또는 반지|구덩이·곰덫·구멍 및 물·용암 효과 회피. 만료·장비 해제 후 지형 위험|활성 원인과 남은 시간|
|가속·투명|각 물약 기본 20, 속도 장화·투명 반지|몬스터 에너지 획득 감소, 투명 감지 없는 원거리 적의 시야 제한. 만료·장비 해제|유지 효과와 시간제 구분|
|과적|무게가 한도 초과|이동·교환·밀기 제한, 가능한 공격 유지. 버리기·먹기·마시기로 해소|기도와 동시에 표시|
|기타|저항·감각·갈등은 world.rs·vision.rs·monster_ai.rs, 램프는 tools.rs, 아티팩트 대기는 artifacts.rs와 session.rs|장비·내재 효과 및 도구 잔량·발동 대기별 판정|현재 공개 정보만 사용|

물약 타이머는 기존 잔량과 새 지속의 최댓값을 취한다. 가속·부양·투명은 축복 +10, 저주 절반(최소 1). 실명·혼란·환각은 축복 절반(최소 1), 저주 +8이다. 지속 효과에 사용한 관측값 1을 무조건 한 턴으로 해석하지 않는다.

## 수정 계획과 완료 기준

1. A61-IMP-02·03의 37턴 160/140 → p → 점 19회 → 57턴 0/80 → p → 58턴 신벌·운을 원본과 대조한다. 첫 기도·즉시 재시도·운 상한·분노·제단, V1 운 8→3·이력 부재도 유지한다.
2. Classic의 짧은 상태 줄·발밑·기도·피해와 Desktop의 좁은 화면, 마비·허기·중독 등 복합 상태와 장비가 남은 만료 안내를 확인한다. 확인한 실패만 먼저 고정한다. 상태 변화나 RNG 규칙을 바꾸지 않고 공개 정보 전달과 표시를 보완한다.
3. GP-1~5 통합 회귀, 자연 진행 N과 통제 F, 구형 저장·리플레이·양방향 저장 교환 및 실제 기록을 확인한다. 완료 후 독립 감사 요청. GP-6는 보류한다.
### 검사 전 확인한 누락 후보

Classic의 마비 표시가 없고 중독은 HP 행 끝에서 잘릴 수 있다. 과적 시 발밑 목록도 기도 제목 뒤에서 잘릴 수 있다. Desktop은 좁은 Map에서 상태를 담은 Hero가 숨겨진다. 장비가 유지되는 만료 메시지, 분노만 남은 0턴 경고 및 동시 만료가 8개 공개 이력을 넘을 때의 기도 피해 보존도 확인한다.
## 수정 전 재현과 결정

- red2.log에서 5건 실패. 60열 과적·기도 중 발밑 문구가 Und에서 잘렸다. 첫 검사는 가방 장검을 발밑 물건으로 오인해 발밑 표시 자체를 검사하도록 보완했다. 마비 2·독 3·혼란 4가 겹치면 CONF만 보였다. 분노만 있는 위험은 0 turns였고, 부양 반지가 남아도 착지 문구가 나왔다. 7개 동시 만료에서 신벌 피해가 8개 공개 이력 밖으로 밀려났다.
- ui-red.log는 640×480에서 Map에 마비·중독·쇠약이 보이지 않아 실패했다. 기존 37→57→58 경로는 대조군으로 통과했다.
- 공통 Rust HUD가 남은 시간과 지속 상태를 순서대로 제공한다. 장비가 유지되면 실제 효과가 사라졌다는 메시지는 공개하지 않는다. 기존 원시 사건과 8개 공개 한도, 저장 구조와 수치 판정은 유지한다. Classic은 짧은 화면에서도 우선 상태·발밑과 기도 경고를 구분하고, Desktop은 지도 탭에서도 상태에 접근할 수 있게 한다.
### 행동 복구 표시 보완

ui-red.log의 마비·과적 조합에서 reduce load만 안내하지만 마비 동안은 대기만 가능하다. 마비 잔량과 대기 키를 같이 표시하고 과적 해소 안내도 현재 후보에 맞춘다. 지속 효과와 상태 타이머를 합친 기존 공개 수치 필드는 유지하고 HUD가 표시용 정보만 추가한다.
### 좁은 화면 보강

second.log의 60열 복합 표시는 PAR:2 POIS:3 WEAK 뒤에 혼란 표기가 CO로 잘렸다. 남는 턴 행과 상태 행으로 단어 단위로 나누고, 넘칠 경우 M으로 안내한다. 마비 중 무턴과 대기 후 회복, 중독 실제 HP, 장비·약효 동시 만료와 해제, 허기 경계·치료·제단을 대표 표본으로 검증한다.
### 추가 인접 대조

지속 시간이 긴 상태에서 같은 종류의 약효를 다시 받는 경우와 분노가 있는 동정렬 제단의 위험 우선순위를 확인한다. 원시 사건 순서와 실제 효과로 성공·피해를 구분한다. 입력 p와 Shift+P는 P4 및 Desktop discovery의 장신구 경로와 직접 기도 경로를 대조한다.
### Classic 한 줄 로그

ConPTY에서 마비 중 대기한 직후 HP가 감소했지만 한 줄 로그는 대기만 보였다. 대기와 겹친 경고를 먼저 표시하도록 회귀를 고정한다. 신벌과 발밑 물건이 겹치는 60열에서도 피해·경고·물건을 함께 확인한다.
## 구현 결과와 근거

- [core 상태 경계](../../crates/aihack-core/src/domain/status.rs)에서 영양 단계를 한 번 정의하고 [공통 HUD](../../crates/aihack-runtime/src/adapter/view.rs)에서 마비·위급 HP·독·허기·시각·혼란·기절·환각·부양·가속·투명 순으로 표시한다. 숫자는 행동이 끝난 뒤의 남은 턴이다. 알려진 장비가 효과를 유지하면 equipped가 우선이다. [관측 계약](../../crates/aihack-ai-contract/src/observation.rs)과 runtime/observation.rs는 시간제 환각의 잔량을 추가하고 0일 때 직렬화를 생략한다. 세션 저장 구조는 바꾸지 않았다.
- [기도·과적 안내](../../crates/aihack-runtime/src/adapter/advice.rs)는 신앙 대기가 0이라도 분노가 남으면 위험 원인을 분노로 명시한다. 마비 중 과적은 기다리는 키를 안내한다. [세션](../../crates/aihack-runtime/src/session.rs)은 타이머가 끝나도 안대·반지·장화가 효과를 유지하는지 확인한다. 관측 가능한 해제만 최근 공개 기록에 넣는다. 원시 사건 순서는 그대로다. 한 턴에 공개 사건 8개를 넘기면 기도 직후의 실제 결과를 우선 보존한다. 이전 저장의 기존 누락을 소급 생성하지 않는다.
- [Classic](../../apps/aihack-tui/src/tui/mod.rs)·[상태 줄](../../apps/aihack-tui/src/tui/render_panels.rs)·[M](../../apps/aihack-tui/src/tui/play_menu.rs)은 60·80열에서 짧은 상태를 단어 단위로 배치하고, 공간이 더 필요하면 M에서 현재 상태를 확인하게 한다. 과적과 발밑은 각기 마지막 안내와 상태 패널 머리에 둔다. 대기와 동시에 발생한 경고는 단순 대기보다 먼저 표시한다.
- [Desktop](../../apps/aihack-desktop/src/main.tsx)과 Panels.tsx, client.ts, style.css는 동일한 hud.conditions를 받아 Map과 캐릭터 화면에 표시한다. 640×480 실창에서 위험 안내·과적·발밑과 마비·독·쇠약·혼란을 동시에 확인했다. 화면은 target/v04/P8/webview/gp5-green의 danger.png, ready.png, wrath.png다.
- [GP-5 Rust](../../tests/gp5.rs), [이전 기도 회귀](../../tests/audit60_remediation.rs), [Desktop 실창](../../apps/aihack-desktop/tests/gp5.mjs) 및 package.json을 연결했다. gp5-heavy.json.gz는 감사 60의 loot-save.json과 해제 바이트 일치(2cf63c049e209963…). gp5-danger.json.gz는 Rust가 만든 F의 동일 입력이다.

### 기도 결과 대조

N은 시드 42 기사 정상 진행과 그 37턴 저장의 재개다. F는 제단·영양·장비·타이머 조건을 구성한 통제 표본이다. 아래의 대기는 명령/신앙 순이다.

|경계|실제 결과|증거|
|---|---|---|
|N 37턴 160/140 → p|38턴, 운 0→1, 대기 19/99. 다시 p를 눌러도 턴·요청 증가 없음|prayer_clock, a60-pray, gp5-heavy|
|N 점 19회 → 57턴|HP 27, 운 1, 대기 0/80, 분노 0, 과적과 신벌 위험 동시 표시. RNG draws 57|A61-IMP-02, ready.png|
|N 불러오기 후 p → 58턴|HP 20(피해 7), 운 0(−1), 대기 19/179, 분노 1, RNG draws 60. 저장 복원 후 M에서 실제 변화 확인|A61-IMP-03, wrath.png, heavy.ansi|
|F 동정렬 제단 Main 3|분노 0은 HP 20→26·MP 1→4·운 +1·물 축복. 분노 1이면 20→13·MP 1 유지·운 −1, 물 축복 없음|verified.log|
|F 비정렬·미관측·상한|비정렬 운 −2와 분노 상승. 미관측 제단 성향 숨김. 상한 13은 luck unchanged, 기존 V1 8→3은 −5. prayer_luck이 없는 과거 기록은 일반 문구|audit60_remediation|
|F 7개 타이머 동시 만료|공개 이력 8개를 유지하며 기도 운 −1과 신벌 7 피해가 모두 보존됨|red2.log → verified.log|

### 상태 전이 대조

- F 마비 2·독 3·혼란 4·영양 50·과적·바닥 장검. p 거절은 저장 불변. 세 번 대기하면 HP 28→27→26→25, 독 3→2→1→0, 마비 2→1→0→0, 혼란 4→3→2→1, 영양 50→49→48→47이었다. 2턴부터 다시 기도 후보가 생겼다. 60열에서 대기 직후 독 피해·남은 마비·발밑을 대조했다.
- F 실명 12는 사용 직후 11. 안대를 쓴 채 실명만 만료해도 시야 복구 문구가 없었다. 치료 물약으로 중독·혼란·기절·환각을 해제했다. 이미 혼란 16인 상태에서 더 짧은 효과를 받으면 행동 후 15다. 가속·부양·투명은 사용 후 19, 유지 장비 없이 만료하면 해제 메시지가 나온다. 장비가 남으면 원시 문구만 남고 공개 메시지에는 없으며, 장비 해제 후 실제 효과도 사라졌다.
- stage1_fixes의 허기·실신·아사와 stage2_p8의 저항·일곱 타이머·가속, campaign_p5의 중독·치료, campaign_p7의 제단·헌납, GP-1의 이동과 GP-2의 물품·장비 회귀를 연결했다. 전체 시드·모든 상태의 곱을 자연 진행으로 검증한 것으로 간주하지 않는다.
### 나머지 공개 상태의 담당 경로

- 내재·종족·액터·장비 저항은 world.rs의 effective_player_resistances에서 합친다. 화염·냉기·전격·독·수면·분해·마법·반사는 domain/status.rs와 전투·함정·지형·발사체 처리부의 해당 판정에 따른다. 감지·투명 감지·갈등·순간이동 제어·탐색은 vision.rs, observation.rs, monster_ai.rs, spells.rs 및 session.rs의 후속 처리가 담당한다. 비트의 존재를 모든 상호작용의 검증으로 보지 않는다.
- 상태 변화의 대표 원인은 items.rs, traps.rs, tools.rs, monster_ai.rs, artifacts.rs, death.rs다. 속도 효과는 몬스터의 양수 에너지 증가량을 절반(최소 1)으로 낮춘다. 중독·영양 50 이하에서는 자연 HP 회복이 제한된다. 동정렬 음식·시체 헌납은 분노가 있을 때 분노를 2, 신앙 대기를 25, 명령 대기를 10까지 줄이고 이후 턴 감소를 적용한다. 발동·제거 규칙은 기존 값을 유지했다.

## 통합 재현 절차

Windows PowerShell, 저장소 루트. 이전 감사 디렉터리는 보존 표본과 일치하는 환경에서만 사용한다. 비교 파일 생성은 새 빈 경로를 지정한다. 같은 capture 폴더에 다시 쓰지 않는다.

~~~powershell
$dir=(New-Item -ItemType Directory "target/v04/gameplay/GP-5/$([guid]::NewGuid())").FullName
$env:CARGO_TARGET_DIR="$pwd/target/v04-p1"
$env:CARGO_PROFILE_TEST_DEBUG="0"
$env:CARGO_PROFILE_TEST_INCREMENTAL="false"
$env:CARGO_BUILD_JOBS=4
$env:AIHACK_A60_DIR="$pwd/target/v04/audit60"
$env:AIHACK_A61_DIR="$pwd/target/v04/fix61"
$env:AIHACK_A44_DIR="$pwd/target/v04/P3/audit44-20261213"
$env:AIHACK_A64_DIR="$pwd/target/v04/gameplay/GP-2/audit64"
$env:AIHACK_GP5_CAPTURE=(New-Item -ItemType Directory "$dir/control").FullName
$opt=@("--config","profile.test.package.aihack-runtime.opt-level=1","--config","profile.test.package.aihack-core.opt-level=1")
cargo test --locked @opt -p aihack --test gp5 --test audit60_remediation -- --nocapture --test-threads=1
Remove-Item Env:AIHACK_GP5_CAPTURE
$env:AIHACK_GP3_CAPTURE="$dir/gp3"
$env:AIHACK_GP4_CAPTURE=(New-Item -ItemType Directory "$dir/gp4").FullName
cargo test --locked @opt -p aihack --test gp5 --test gp1 --test gp2 --test audit44_remediation --test audit60_remediation --test v04_p4 --test v04_p5 --test v04_p6 --test v04_p7 --test v04_p8 --test v04_p9 --test save_load --test save_validation --test ai_api_schema --test ui_screens --test ui_layout --test stage1_fixes --test stage2_p8 --test campaign_p5 --test campaign_p7 --no-fail-fast -- --nocapture
cargo test --locked @opt -p aihack-tui --test ma2_play --test tui_contract
cargo build --release --locked -p aihack-tui -p aihack-headless
cargo build --locked @opt -p aihack-tui --example p9_classic --profile test
$env:CARGO_TARGET_DIR="$pwd/target/v04-desktop"
$env:AIHACK_TEST_BATCH="gp5-"+[guid]::NewGuid().ToString("N")
Push-Location apps/aihack-desktop
npm run typecheck
npm run tauri build -- --no-bundle -- --locked
npm run test:e2e
cargo test --locked --manifest-path src-tauri/Cargo.toml
Pop-Location
./scripts/check-p9.ps1
~~~

Classic의 실제 80×24 ConPTY 입력은 p9_classic의 load로 수행했다. 각각 별도 p9-sandbox에 37턴 원본 또는 control/danger.json을 quick-save.json으로 복사한다. heavy는 pp → 점 19개 → SpSM^, danger는 p.SM^다. ^는 Esc다. 새 실행 시 final-heavy와 final-danger 폴더에 heavy·danger 이름으로 생성한다. run1/prayer-cross.mjs 사본을 같은 깊이의 새 실행 폴더에 두고 새 AIHACK_TEST_BATCH와 Desktop 대상 경로에서 실행하면 Classic 57턴 저장을 Desktop으로 열어 S → p → S 후 Classic에서 M → Esc → S로 확인한다.
## 시정 확인 기록

- 감사 68 보존 ZIP SHA-256 1f0c5ad8968d76176e2e78286b178616dba265668614fc3dcd2d19aa7a0f93aa 및 GP-4 run1 입력 119개가 일치했다. 변경 전후 로그 경로는 target/v04/gameplay/GP-5/run1이다.
- red2.log·ui-red.log → green.log·ui-green.log. 초기 Classic에서 직접 core에 의존하려던 빌드 오류는 UI의 중복 허기 분기를 없애고 Rust HUD를 사용해 해결했다. narrow-red.log에서 60열 혼란 잔량 잘림을 확인해 상태 행을 나눴다. priority-red.log에서 독 피해보다 대기가 표시된 실패를 확인하고 priority.log에서 60열에 실제 피해가 나옴을 확인했다.
- reg.log의 루트 20개 대상 195건(잠금 자식 제외), Classic ma2_play 및 tui_contract 45건 통과. P6 승천 2,135턴 8eb83194ee9e2b69와 사망 692턴 b5f96ddfe3d3e8e8 유지. 제단·재발동 추가 후 GP-5 최종 10건을 포함한 priority.log의 직접 영향 8개 대상 123건 및 tui-final.log 45건을 재확인했다. 반복 수는 합산하지 않는다.
- 최종 release Classic d87ea643ea7b520a, Desktop fdb953175a8f9f10, Headless d324714388b0fd52. 기존 감사 61 파일과 57·58턴 저장을 대조해 prayer_luck을 제외한 월드·원시 사건·턴·RNG 일치(comparison.json). 57턴에는 이전 주석이 공개 한도에서 만료됐고 58턴에는 −1이 남았다. GP-3의 입력 및 행동 저장 10개와 GP-4 저장 9개가 기존과 바이트 일치했다. matched.json의 다른 비교 대상은 Classic과 Desktop의 손상 없는 상태 복원이다.
- 첫 Classic 마비 표본에서 저장과 M 표시 완료 후 드라이버 종료 대기가 한 차례 초과됐다. 원인은 확정하지 않았다. 동일 입력을 새 폴더에서 다시 실행해 정상 종료와 동일 저장 확인 후, 로그 우선순위까지 적용한 최종 Classic으로 두 시나리오를 다시 실행했다. final-heavy와 final-danger의 ANSI·저장 및 실제 Desktop의 58턴·복합 상태 1턴 저장이 해당 엔진 대조군과 일치한다.
- 기존 명령 의미를 유지해 p는 기도, Shift+P는 장신구 착용이다. Desktop 전체 WebView2 관련 Node 집계 70건(부모 검사·포트 검사 포함)과 Tauri Rust 5건 통과. 실제 640×480 화면과 M 이력은 web.log, target/v04/P8/webview/gp5-final에 있다. 별도 cross.log에서 Classic 57턴 저장을 Desktop으로 불러 S로 대조한 뒤 p → S로 만든 58턴 결과를 Classic에 다시 불러 M → Esc → S로 대조했다. 각 시점의 저장 전체가 연속 실행과 같았다. SHA-256 앞 16자리는 57턴 afd7448e14b090c3, 58턴 c9f991b7fea8c185, 복합 위험 1턴 6ab788f3be8893d7이다.
- fmt, Rust 공통·UI 라이브러리와 신규 검사 대상 Clippy, TypeScript, Prettier와 Git 공백 검사 통과. 기존 Git 줄바꿈 예고는 유지된다. 전체 원격 CI·정식 배포·전 워크스페이스·실물 키보드 검사는 이번 범위 밖이다.
- 최종 P9 실제 교환은 p9.log와 target/v04/P9/exchange-78223a21679d4d1cb8ff8b6a4f4064c3에서 확인했다. Classic 시작·Desktop 시작 모두 9개 체크포인트와 재개 후 Wait, 전체·후속 리플레이 일치. landing·terminal·V1·합성 V3는 양쪽에서 복원했고 손상·변이 6종은 원본과 타이틀 상태를 유지하며 거절했다.
- 보존본 .antigravity/archive/20261215-eec04391f8bb-GP5/evidence.zip에는 시점별 입력, 주요 코드와 화면, 실패·성공 로그, 대조 저장과 실행 파일 해시를 모았다. 원본 파일과 ZIP 항목을 각각 바이트 대조했다.

## GP-5 독립 감사 요청

[감사 68](../audit/audit_report_68.md)의 GP-4 PASS, A61-IMP-01 종결과 비차단 A68-IMP-01을 분리해 주세요. GP-5의 상태 표와 실제 변경분을 대조하고 A61-IMP-02·03의 독립 종결 여부를 판정해 주세요. 37→57→58턴 과적·기도, 분노 단독 및 제단, 동시 만료의 신벌 피해, 장비 지속과 약효 만료, 마비 중독과 발밑이 겹친 좁은 화면, 양 UI의 이력·저장·재개를 우선 확인해 주세요. GP-1~5 통합 근거와 새 반례를 구분하고 제품 수정 없이 다음 번호 보고서와 코더 인계문을 남겨 주세요. GP-6는 감사 통과 전 보류합니다.
## 감사 69 시정 · 2026-12-15

[감사 69](../audit/audit_report_69.md)에서 A61-IMP-02·03은 Verified로 종결됐다. GP-1~4 판정을 유지하며 A68-IMP-01은 비차단 후속이다. GP-5는 HOLD이며 GP-6는 보류한다. 기존 실행 파일과 시정 전 관련 파일은 target/v04/gameplay/GP-5/fix69/before.zip에 보존했다.

1. A69-DBG-01. designs.md의 가로 탐색과 달리 main.tsx의 전역 키 처리가 상태 행의 방향 입력까지 이동으로 보낸다. 640×480 long 표본의 Tab·클릭 두 진입에서 오른쪽 키 실패를 먼저 고정한다. 키보드 접근성을 유지하고 반복, 좌우 끝, 별칭, 창 크기 변경, Esc와 Tab 복귀, 지도 새 입력 1회를 검증한다. 탐색 중에는 game_view 전체와 저장이 동일해야 한다.
2. A69-IMP-01. spec.md와 ADR-0048의 기도 우선 보존은 공통 기록에서 지켜졌지만 Desktop 피드의 마지막 5행 제한과 하단 스크롤을 대조해야 한다. burst·low, 정상 기도와 상한에서 글자가 실제 피드 영역에 있는지와 M 원문을 비교한다. 기본 메시지에서 다른 공개 사건을 유실하지 않고 문구로 피해·운을 계산하지 않는다.
3. 실패 증거 → 표시·입력 계약 구체화 → 관련 코드 수정 → 동일 WebView2 입력·GP-1~5 인접 회귀·저장 교환 대조 순으로 진행한다. 기존 기도 판정·RNG·저장 규격·원시 사건은 유지한다.
### 수정 전 재현과 변경 기준

실제 WebView2에서 Tab·클릭 모두 오른쪽 첫 누름에 가로 위치 0 유지, 턴 0→1, 요청 1→2, HP 8→7이었다. burst의 기본 피드는 만료 5행만 렌더링했고 M에는 피해·운이 남았다. 기본 피드의 문자 영역을 실제 스크롤 영역과 대조한다.

공개 DTO에는 최근 턴의 기도 행 위치만 선택적으로 추가한다. 저장에는 넣지 않는다. 기도 직후 피드는 이 행에서 시작하고 다른 공개 사건은 스크롤로 읽게 한다. 다음 행동에서는 이전 기도로 되돌아가지 않는다. 키보드 탐색은 상태 목록이 소유한다.
### 구현과 재현 절차

- [main.tsx](../../apps/aihack-desktop/src/main.tsx)의 navigateConditions는 상태 행의 키 이벤트가 전역 이동기로 전파되는 것을 막고 기존 이동 키 대응을 사용한다. 좌우 및 방향 별칭은 64px씩, PageUp·PageDown은 화면 폭만큼, Home·End는 양 끝으로 이동한다. 대기 입력은 행에서 소비한다. Esc는 지도 복귀, Tab·Shift+Tab은 기본 초점 순서를 유지한다. heldMove를 해제해 지도 복귀 시 새 누름만 허용한다. [style.css](../../apps/aihack-desktop/src/style.css)는 키보드 초점 표시를 제공한다.
- [공개 응답](../../crates/aihack-runtime/src/adapter/view.rs)은 현재 턴 표지와 플레이어 PrayerOffered가 연속한 경우에만 공개 log의 상대 위치를 제공한다. 다음 턴에는 사라진다. [client.ts](../../apps/aihack-desktop/src/client.ts)에서 선택 필드로 받는다. 기본 피드는 턴 구분자 외의 전체 공개 행을 순서대로 유지한다. 기도 직후와 화면 크기 변경 시 기도 행부터 보여주며, 별도 입력 안내가 있을 때는 안내가 있는 끝으로 스크롤한다. M과 원시 로그는 유지한다.
- [gp5.mjs](../../apps/aihack-desktop/tests/gp5.mjs)와 [Rust 회귀](../../tests/gp5.rs)에 실패 경계를 추가했다. long·burst·low는 감사 69 표본을 gzip 압축해 해제 바이트를 대조했다. cap은 burst 사본의 운 13, 신앙 대기 0인 추가 F다. 실제 창에서 기도 이전 HP 28과 12가 각각 21과 5로 감소하고, 기본 피드의 문자 영역을 측정해 7 damage와 luck -1을 동시에 확인했다. cap은 HP 28 유지, luck unchanged를 확인했다. M 및 기본 피드의 나머지 공개 사건도 비교했다.
- Tab과 클릭으로 각각 진입한 long에서 오른쪽 한 번 0→64, 반복 128, End 300, 왼쪽 236, Home 0px였다. 640→1200→640과 복귀 후 종전 반복까지 game_view 불변(0턴, 리비전 0, 요청 1, HP 8, 독 12, (8,4)). Tab 진입은 Shift+Tab, 클릭 진입은 Esc로 복귀했다. 지도에서 새 오른쪽 키는 혼란 중 (9,3) 1턴, HP 7, 요청 2로 한 번만 진행했다.
- red.log의 기존 Desktop fdb953175a8f9f10에서 5건 실패, rust-position-red.log에서 상대 위치 부재를 고정했다. 감사 69의 이전 141개 입력 해시를 확인했고 해당 감사 ZIP의 해시도 일치했다. 표시용 위치 구현 후 reg.log의 Rust 11개 대상 137건(자식 중복 제외), green.log의 실제 창 7건이 통과했다. 문서 검사 14건, Rust fmt, runtime·gp5 Clippy, TypeScript와 Prettier, Git 공백 검사를 통과했다. 기존 LF 예고가 남았다. 첫 타입 검사에서 React 이벤트 조합 여부를 nativeEvent에서 읽도록 바로잡았다.

~~~powershell
$env:CARGO_TARGET_DIR="$pwd/target/v04-p1"
$env:CARGO_PROFILE_TEST_DEBUG="0"
$env:CARGO_PROFILE_TEST_INCREMENTAL="false"
$env:CARGO_BUILD_JOBS=4
$env:AIHACK_A60_DIR="$pwd/target/v04/audit60"
$env:AIHACK_A61_DIR="$pwd/target/v04/fix61"
$env:AIHACK_A64_DIR="$pwd/target/v04/gameplay/GP-2/audit64"
$opt=@("--config","profile.test.package.aihack-runtime.opt-level=1","--config","profile.test.package.aihack-core.opt-level=1")
cargo test --locked @opt -p aihack --test gp5 --test audit60_remediation --test gp1 --test gp2 --test v04_p4 --test v04_p7 --test v04_p8 --test v04_p9 --test save_validation --test save_load --test ai_api_schema --no-fail-fast -- --nocapture
cargo build --locked --release -p aihack-tui -p aihack-headless
$env:CARGO_TARGET_DIR="$pwd/target/v04-desktop"
$env:AIHACK_GP5_COMPARE="$pwd/target/v04/gameplay/GP-5/run1/control"
$env:AIHACK_TEST_BATCH="gp5-69-"+[guid]::NewGuid().ToString("N")
Push-Location apps/aihack-desktop
npm run typecheck
npm run tauri build -- --no-bundle -- --locked
node --test tests/gp5.mjs
node --test --test-concurrency=1 --test-name-pattern="a60-pray|a60-overload|^discovery$|gp1-input-ownership|gp3-a66|gp4-shop-recovery|^journey$" tests/audit60.mjs tests/gp1.mjs tests/gp3-boundaries.mjs tests/gp4.mjs tests/webview.mjs
cargo test --locked --manifest-path src-tauri/Cargo.toml
Pop-Location
~~~
### 감사 69 최종 검증과 독립 재감사 요청

- Windows release SHA-256 앞 16자리는 Desktop 18164f072c1c8727, Classic e1a39930bab67ad3, Headless 2165a927affc806d다. adjacent.log에서 GP-1 입력·과적, 장신구 착용과 기도 구분, GP-3 취소·초점, GP-4 거래와 이동 등 실창 7건, tauri.log에서 백엔드 5건을 확인했다. GP-1~4 PASS와 A68-IMP-01 비차단 후속을 유지한다.
- first.mjs는 감사 표본의 첫 기도 실행기 사본에 기본 피드 문자 영역 확인을 추가했다. 시드 42 기사 ? → pray → 클릭 결과 기본 피드와 M에서 luck +1을 확인했다. 첫 저장은 감사 69 대조 파일과 바이트 일치(2c46c3f9ea60dafc). cross.log의 Classic 57턴 저장 → Desktop 재저장·기도 후 58턴 저장 → Classic M·재저장은 기존 연속 실행 대조군과 일치했다. 구체적 절차는 위 GP-5 prayer-cross.mjs 인계를 사용한다.
- 자료는 target/v04/gameplay/GP-5/fix69, 화면은 target/v04/P8/webview/gp5-69-{red,green,reg,cross,first}, 보존본은 .antigravity/archive/20261215-eec04391f8bb-GP5-fix69/evidence.zip에 있다. 이전 작업 run1의 141개 입력과 감사 자료는 시정 착수 시점에 확인했다. 전체 워크스페이스·전체 E2E·P9 전체 프로세스 교환·물리 키보드·원격 CI와 배포는 재실행하지 않았다.

**재감사 요청** · 감사 69의 A69-DBG-01과 A69-IMP-01을 독립 대조해 주세요. Tab·클릭으로 진입한 상태 탐색의 가로 위치·전체 응답 불변과 지도 새 입력, burst·low·상한·첫 기도의 실제 가시 영역과 M, 저장 교환을 확인해 주세요. A61-IMP-02·03 종결은 유지하고 새 반례와 구분해 주세요. 제품 변경 없이 다음 감사 보고서와 인계문을 남겨 주세요. GP-6는 통과 전까지 보류합니다.
