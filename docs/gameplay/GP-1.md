# GP-1 이동 판정과 입력 초점

2026-12-14 KST · [로드맵](../GAMEPLAY_REWORK_ROADMAP.md) §3~4 · [인계서](../CODER_HANDOFF_GAMEPLAY_REWORK.md) §2~5 · spec.md, designs.md, ADR-0048, 구현 문서 표준 §14와 코딩 표준 §5~6 적용.

## 인수 범위

HEAD eec04391f8bb0f8bc621acfed170a744b46eb6be와 미커밋 작업본. [감사 60](../audit/audit_report_60.md)의 01·02는 [61](../audit/audit_report_61.md)에서 종결했다. [61 시정 4건](../audit/audit_report_61_remediation.md)의 독립 재감사는 별도 대기다. fix61/inputs.json 42개 모두 일치, 기존 보존 ZIP 무결성 확인. 새 증거 루트는 target/v04/gameplay/GP-1/run1이다. status.txt·diff.txt와 변경·미추적 파일 및 기존 EXE를 보존한 before.zip(SHA-256 1530b83565a72c177c6ee566d2067b7da4d2cdd4c1a201c16318f73c8efc41c3)의 각 항목을 원본과 대조했다.

## 현황과 이동 판정표 · 구현 전

Classic input.rs → mod.rs의 키 후보·인접 클릭, Desktop client.ts → main.tsx·Dungeon.tsx → 현재 actionId가 공통 observation.rs의 playing_actions와 adapter/advice.rs를 사용한다. 실행은 session.rs의 트랜잭션 → submit_move → systems/movement.rs와 core/movement.rs → 턴·몬스터 → 공개 이벤트 → 저장 순이다. 아래는 시드 42 기사 기본값의 기대 기준이다. N은 정상 진행, F는 통제 상태다.

|ID|사전 상태·입력|후보와 실제 판정|확인할 경계|
|---|---|---|---|
|01 N|8방향 및 대기, 7→3|일반 보행과 Wait는 한 턴씩, (8,4) 복귀|키·숫자·클릭과 연속 입력|
|02 N|747→3→2|동쪽 펫 때문에 남동 후보 없음, 3턴 유지 후 남쪽 4턴|대각선 옆 칸과 목적지 구분|
|03 F|벽·문·미관측 장애물, 실명|보이는 벽과 닫힌 문 차단, 모르는 지형은 시도 후 실제 판정|은문·숨은 생물 비공개, 거절 시 턴·RNG 불변|
|04 N|P6 첫 행 후 ll,l, 및 q e 또는 d a 후 h|140/140 이동 가능, 160/140 일반 이동 차단, 140 또는 120으로 낮추고 39턴 이동|두 UI 저장·재개, 기존 모서리·과적 회귀 유지|
|05 F|적·펫·바위, 정상과 과적|허용된 공격은 무게 무관, 교환·밀기는 과적 시 차단|막힌 대각선 공격에는 실제 모서리 이유, 보이지 않은 교환 상대 이름 점검|
|06 F|소코반 열린 구덩이·바위 뒤 장애물|통과·밀기 구분, 이미 공개된 차단 이유만 안내|기본 passable과 특수 지형 분기 불일치|
|07 F|마비·혼란·기절|마비 시 대기 가능, 혼란 재지정 시 실행 결과와 시간 소모는 엔진에서 판단|거절과 승인된 충돌 구분|
|08 N|Filter·조사·모달·문 개방 후 방향|입력 소유자가 바뀌면 종전 반복을 이동으로 쓰지 않고 다음 새 입력 허용|Esc 뒤 키 반복과 정상 연속 이동 비교|

## 수정 계획과 통과 기준

1. 후보와 조언이 별도로 지형을 판정해 과적 우선 문구가 모서리를 가리고 소코반 구덩이를 설명하지 못할 수 있다. 공개 타일·생물·무게만 사용하는 공통 판정으로 묶고 실제 엔진의 미관측 장애물 처리와 무게·대각선 규칙은 유지한다.
2. 교환 메시지가 상대 이름을 직접 쓰고 Desktop 반복 입력은 현재 초점만 확인한다. 미관측 교환 기록과 검색·조사 종료 후 반복을 실패 회귀로 먼저 확인한다. 재현된 경우에만 공개 투영과 입력 수명을 수정한다.
3. 동일 입력으로 재검사하고 표시·미제출·실행 거절·턴 소모, 저장 복원과 다음 행동을 비교한다. 기존 P4·P6·P7과 감사 44·60·61 증거를 연결한다. 화면 공통 처리 변경 시 Desktop 전체 실제 창과 Rust 검사를 실행한다. GP-2 이후, 규칙·저장 형식·배포 변경은 제외한다.
## 수정 전 재현과 결정

- red.log에서 임의 벽·바위 변경 표본은 맵 검증에 거절됐다. 해당 실패는 결함 근거에서 제외했다. 생성 지형으로 바꾼 red2.log는 Main1 (41,6) 북동 적·동쪽 벽에서 Overloaded만 출력, Sokoban1 (41,9) 동쪽 구덩이에서 일반 안내, 실명 3턴의 북서 교환에서 pony 노출을 확인했다. Sokoban2 (37,9) 북쪽 바위 뒤 벽은 보이지 않아 후보가 남고 실행 거절 후 저장이 동일했다. 이 경계는 유지한다.
- ui-red.log의 실제 WebView2에서 Filter에 오른쪽 키를 누른 채 Esc로 빠져나오면 같은 키 반복이 1턴을 소비했다. 지도에서 시작된 키에만 연속 이동·대기를 허용한다.
- 공개 이동 판정과 정보 보호, 입력 소유권을 명세에 보완한다. 원시 교환 사건과 게임 규칙은 유지하며 상대 이동이 비공개인 교환은 공개 설명에서 종류를 생략한다. 과적 경고는 별도 유지한다.
## 구현 결과

- [public_move.rs](../../crates/aihack-runtime/src/public_move.rs)와 모듈 등록 lib.rs, [observation.rs](../../crates/aihack-runtime/src/observation.rs), [advice.rs](../../crates/aihack-runtime/src/adapter/advice.rs)에서 같은 MoveFacts를 사용한다. 실제 크기, 이번 관측의 보이는 타일, 공개 개체, 과적과 층 정보만 넣는다. 마비는 이동 전 차단하고, 일반 상태에서는 대각선 옆 칸과 목적지 장애물을 먼저 확인한다. 적 공격은 과적 검사 전에 허용한다. 타일 기억으로 현재 장애물을 단정하지 않는다. 추가 과적 안내는 유지한다.
- [session.rs](../../crates/aihack-runtime/src/session.rs)에서 실명이 끝나기 전 교환 당시의 시야를 확인한다. 상대의 이동이 비공개이면 두 이동의 역방향 관계를 확인해 공개 메시지에서만 이름을 뺀다. 원시 이벤트·규칙 해시·저장 형식은 유지한다. 같은 턴 몬스터 단계의 별도 이동은 기존 관측 판정을 유지한다. 구형 저장의 과거 관측 근거는 ADR-0046의 신뢰 범위를 따른다.
- [main.tsx](../../apps/aihack-desktop/src/main.tsx)에서 지도 이동을 시작한 키를 추적한다. 키를 놓거나 초점·모달·조사·질문·세션이 바뀌면 반복 자격을 지운다. 정상 이동 턴 갱신은 이를 지우지 않는다. Classic은 기존 입력 보호와 공통 판정을 사용하므로 별도 규칙을 추가하지 않았다.
- [Rust 회귀](../../tests/gp1.rs)와 [실제 창 회귀](../../apps/aihack-desktop/tests/gp1.mjs)를 추가하고 package.json의 test:e2e에 연결했다. spec.md, designs.md, ADR-0048, 구현 요약, README와 변경 이력을 동기화했다.

## 결과 판정표

Rust 대조는 매 행에서 같은 저장으로 Classic 80×24 키·인접 클릭과 Desktop용 SessionAdapter actionId를 독립 시작한다. 엔진 직접 제출 결과와 리비전·공개 관측을 비교하고 재로드 후 Wait의 저장 바이트를 연속 실행 대조군과 비교한다. 실제 창 검사는 별도로 명시한다.

|ID|실제 실행과 결과|근거|
|---|---|---|
|01|8방향 모두 0→1턴, 각 목적지 도착. 북서는 펫 교환. Desktop 실제 Numpad7 → n으로 (8,4)에 복귀, 오른쪽 누름·반복 두 턴 후 왼쪽 인접 클릭으로 (9,4) 5턴|matrix4.log, ui-first.log, gp1-focus.png|
|02|7473에서 3턴 유지, 동쪽 생물 안내, 2로 4턴 진입. Desktop 숫자패드·PageDown·n과 Classic 키. F의 막힌 북동 공격은 동쪽 벽 안내와 초과량을 같이 표시|regressions.log, e2e.log, matrix4.log|
|03|Main1 (13,5) 동쪽 닫힌 문은 후보 없음. 실명 후에는 후보가 있고 엔진이 거절해 0턴·RNG 0 유지. 숨은 적 유무에 따라 공개 응답이 달라지지 않음. 벽·은문 대조와 이전 투척 기록 은닉 유지|audit44_remediation, v04_p7, gp1|
|04|P6 첫 행을 이용한 실제 진행과 37턴 저장 별도 사용. 140/140 허용, 초과량 20과 회복 안내, 물약 또는 장검 내려놓기 후 39턴 이동. Classic h → S 결과가 원본과 바이트 일치|a60-overload, overload_and_recovery, pty-load|
|05|Main1 (8,4) 동쪽 적은 정상·과적 모두 공격해 제자리 1턴·RNG 0→3. 북서 교환은 정상 1턴·RNG 0→1, 과적은 0턴. 실명 3턴과 만료 직전 1턴의 교환 이력에 pony 없음. 보이는 교환에는 이름 유지|attack_swap_push_and_load, unseen_swap_never_identifies_the_pet|
|06|Sokoban1 (36,9) 동쪽 밀기 성공 시 (37,9) 1턴·RNG 0, 과적 시 거절. (41,9)에서는 동쪽 열린 구덩이 안내. 바위 뒤 미관측 벽은 시도 후 거절|matrix4.log, hidden_wall_behind_boulder_is_checked_only_at_execution|
|07|마비 중 이동 0턴·RNG 0, Wait 뒤 후보 복구. 혼란·기절에서 h가 북동으로 바뀌어 (9,3), 혼란 상태 (41,6)의 h는 충돌해 제자리. 두 경우 모두 1턴·RNG 0→3|status_and_public_boundaries, closed_door_blind_rejection_and_confused_collision|
|08|Desktop에서 Filter·Inspect·History 각각 오른쪽 키를 누른 채 Esc 후 반복해도 0턴·공개 응답 동일. 새 입력·정상 반복·문 개방 직후 이동 성공|ui-red.log → ui-first.log, a60-door-next-frame|

검사 작성 중 matrix.log의 방향 타입 오류를 바로잡았다. matrix2.log에서 직렬화 제외 필드인 AttackProfile.name의 메모리 비교가 달랐다. [정의](../../crates/aihack-core/src/domain/combat.rs)의 serde(skip)을 확인해 저장 비교는 실제 JSON 바이트, 리비전, 공개 관측 세 가지를 사용했다. 테스트용 맵 검증이나 제품 저장 검증을 완화하지 않았다.
## 재현 방법

Windows PowerShell, 저장소 루트. 기존 감사 입력 경로는 인계서의 파일·해시 확인 후 설정한다. 아래 검사들은 서로 다른 실행에서 나온 결과이며 동일한 항목을 재실행한 횟수는 합산하지 않는다.

~~~powershell
$env:CARGO_TARGET_DIR="$pwd/target/v04-p1"
$env:CARGO_PROFILE_TEST_DEBUG="0"
$env:CARGO_PROFILE_TEST_INCREMENTAL="false"
$env:CARGO_BUILD_JOBS="4"
$env:AIHACK_A60_DIR="$pwd/target/v04/audit60"
$env:AIHACK_A61_DIR="$pwd/target/v04/fix61"
$env:AIHACK_A44_DIR="$pwd/target/v04/P3/audit44-20261213"
$opt=@("--config","profile.test.package.aihack-runtime.opt-level=1","--config","profile.test.package.aihack-core.opt-level=1")
cargo test --locked @opt -p aihack --test gp1 --test audit44_remediation --test audit60_remediation --test v04_p4 --test v04_p6 --test v04_p7 --test v04_p9 --test save_load --test save_validation --test ai_api_schema --test ui_screens --test r8_documentation --no-fail-fast -- --nocapture
cargo test --locked @opt -p aihack-tui --test ma2_play
cargo build --release --locked -p aihack-tui -p aihack-headless
cargo clippy --locked -p aihack-runtime --lib --no-deps -- -D warnings
cargo clippy --locked -p aihack --test gp1 --no-deps -- -D warnings
cargo fmt --all -- --check
git diff --check
$env:CARGO_TARGET_DIR="$pwd/target/v04-desktop"
Push-Location apps/aihack-desktop
npm run typecheck
npm run tauri build -- --no-bundle -- --locked
node --test tests/gp1.mjs
npm run test:e2e
cargo test --locked --manifest-path src-tauri/Cargo.toml
Pop-Location
~~~

### 실제 저장 대조 절차

보존 자료를 새 폴더에 복사해 사용한다. GP-1/run1 아래 load.json은 감사 60 loot-save.json과 동일하다. blind.json은 감사 61 pair.json 사본에서 world.status_timers.blind만 1로 설정한 F다. 실제 사용자 슬롯은 사용하지 않는다.

1. 별도 빈 작업 경로에 pty-load, pty-blind, web-load, web-blind를 만든다. 각 폴더에 같은 이름의 해당 입력 사본을 quick-save.json으로 넣고 p9-sandbox 빈 파일을 둔다.
2. apps/aihack-tui/examples/p9_classic.rs의 기존 80×24 ConPTY 실행기에 Classic EXE 절대 경로, 해당 pty 폴더 절대 경로, load, 키열, 이름을 차례대로 전달한다. load는 hSqehS, blind는 7S다. 각각 다시 load로 열고 .S를 next라는 이름으로 실행한다. next-0.json을 각각 load-2.json, blind-1.json으로 복사한다.
3. 저장소에서 같은 깊이의 새 실행 폴더에 compare.mjs를 복사하고 Desktop 대상 경로에서 새 AIHACK_TEST_BATCH를 지정한 뒤 node <실행폴더>/compare.mjs <실행폴더>를 실행한다. 실제 창에서 같은 동작을 한 뒤 저장 바이트, 재로드 다음 대기까지 비교한다.
## 검증 기록과 범위

- 2026-12-14 Windows x64. regressions.log의 루트 12개 대상 117건 통과(슬롯 잠금 자식 중복 제외), ma2.log의 Classic 24건 통과. verified.log에서 8건의 GP-1 회귀와 문서 14건을 다시 확인했다. 차단 시 Classic 키와 인접 클릭의 실제 렌더링 문구를 추가 대조했다. P6 2,135턴 승천 8eb83194ee9e2b69, 692턴 사망 b5f96ddfe3d3e8e8 유지. P9의 기존 저장·리플레이 회귀를 포함했다.
- e2e.log의 Desktop 전체 41건 통과(실제 창 38건과 실행기 3건). 입력과 공개 판정 변경을 포함한 Desktop 6849d4c5f840c2ad에서 실행했다. 화면은 target/v04/P8/webview/gp1-full에 있다. 이후 교환 상대의 후속 독립 이동까지 가리지 않도록 필터 범위를 교환 이동 한 건으로 좁혔다. 이 최종 Rust 기준으로 Tauri 5건, 루트·Classic 회귀, 런타임과 gp1 대상 Clippy, fmt, TypeScript 및 release 빌드를 확인했다. 두 Desktop 빌드 사이의 프론트엔드 변경은 없다. Classic 7faccfe135cb1a0d, Headless b0d2f7deb1e57452. 식별자는 SHA-256 앞 16자리다.
- 기존 감사 60·61 보고서와 시정 기록은 before.zip의 사본과 일치한다. 이전 입력 42개 기준으로 변경되는 코드와 빌드 산출물은 보존본에서 구분할 수 있다. 전 워크스페이스·원격 CI·전체 P9 교환·실물 키보드 조합은 이번에 실행하지 않았다. 키보드 실물 후속은 비차단이다. A50-CAT-01 별도 HOLD, 시작 물품·이름·원작 명령 결정 유보를 유지한다.
- exchange.log에서 최종 Desktop 23888994d8610bc9와 Classic의 저장 **5쌍 모두 바이트 일치**를 확인했다. 실명 만료 직전 7 → S는 1턴·RNG 1, 재로드 후 대기는 2턴·RNG 2였다. 교환 설명은 creature였으며 직후 시야가 복구됐다. 37턴 과적 표본의 차단 후 37/37, 물약 사용과 왼쪽 이동 후 39/40, 재로드·대기 후 40/41이었다(턴/RNG draws). 여기서 39턴 이동은 실제로 보이는 조랑말과의 교환이었다. 차단 후 첫 저장은 입력 원본과 동일했다. Git 공백 검사는 기존 LF 변환 예고와 함께 통과했다.
- 증거 사본은 .antigravity/archive/20261214-eec04391f8bb-GP1/evidence.zip에 있다. before.zip, 수정 전후 로그, 입력·저장·ANSI·화면, 재현 도구와 최종 변경분을 포함한다. 원본과 항목별로 대조했다.

## 독립 감사 요청 · 코더 검증 완료

[로드맵](../GAMEPLAY_REWORK_ROADMAP.md)과 [인계서](../CODER_HANDOFF_GAMEPLAY_REWORK.md)에 따라 GP-1의 판정표와 구현을 독립 대조해 주세요. 과적 중 가능한 공격과 모서리에 막힌 공격, 실명 종료 시 교환 이름, 소코반의 보이는 구덩이와 바위 뒤 미관측 장애물, 초점 복귀와 정상 반복을 우선 재현해 주세요. 저장 5쌍과 다음 턴의 공개 이력·RNG를 확인하고 제품 코드 수정 없이 AI_AUDIT_DOC_STANDARD.md에 따른 다음 번호 보고서와 인계문을 남겨 주세요. 감사 61 시정 재감사는 별개입니다. GP-1 HOLD 시 해당 결함만 시정하며 통과 전 GP-2를 시작하지 않습니다.
## 감사 62 시정 계획 · 2026-12-14

[감사 62](../audit/audit_report_62.md)에서 01~07과 실제 저장 5쌍은 Verified, 08은 HOLD다. 기존 GP-1 기록은 당시 결과다. 이번에는 Desktop 입력만 다룬다. 증거는 target/v04/gameplay/GP-1/fix62로 분리한다. 감사 ZIP의 SHA-256이 보고서와 일치하고 기존 Desktop 23888994d8610bc9 및 시정 전 파일은 before.zip에 원본 대조 후 보존했다.

1. A62-IMP-01. main.tsx 입력란의 Esc가 style.css의 1023px 이하 Kit에서 숨긴 canvas를 곧바로 포커스한다. 1024·1023·640×600에서 Filter 입력과 실제 초점을 확인하고 Esc로 지도 복구 후 종전 키 반복은 무턴, 새 l은 한 번만 이동하는지 먼저 재현한다. 지도 탭 반영 후 초점을 옮기고 생성·모달 Esc는 유지한다.
2. A62-DBG-01. heldMove가 숨은 지도에서 시작되거나 화면 축소 뒤 남는다. 800px Kit·Character, 1100→800 축소와 재확대를 실제 창에서 먼저 고정한다. 표시 여부를 기준으로 최초 입력과 반복을 함께 제어한다. 탭과 표시 전환에서 반복 자격을 해제한다. 정상 지도 이동·대기의 누름과 반복은 각각 한 턴씩 허용한다.
3. 키 자동 재전송이나 대기시간 연장 없이 초점·검색어·위치·턴·리비전·요청 번호를 비교한다. 기존 08, 모달·조사·생성 경로와 빌드를 확인하고 독립 재감사를 요청한다. Classic·엔진·저장 형식과 GP-2는 변경하지 않는다.
### 수정 전 결과

기존 Desktop과 새 gp1.mjs를 사용한 red.log는 1024 대조군 1건 통과·5건 실패다. 1023과 640에서 swordl, 0턴과 요청 1 유지. 800 Kit 오른쪽은 (8,4)→(10,4), Character Numpad2는 (8,4)→(8,6)으로 각 2턴과 요청 3. 1100에서 (11,4) 5턴에 왼쪽 키를 유지하면 800에서 6턴, 재확대 후에도 7턴으로 진행했다.
### 수정 범위와 검증 명령

- [main.tsx](../../apps/aihack-desktop/src/main.tsx)의 visibleMap은 렌더링된 canvas의 레이아웃 유무를 검사한다. Filter의 Esc는 지도가 보이면 즉시 초점을 옮기고, 숨겨졌으면 Map 전환 후 useLayoutEffect에서 초점을 복구한다. 1023px CSS 분기값을 코드에 복제하지 않는다.
- 지도가 숨겨진 탭의 최초 방향·대기 입력은 화면을 바꾸거나 게임을 진행하지 않는다. 지도 키 처리 직전에 표시 여부를 확인하고, 창 축소로 지도가 가려지거나 탭이 바뀌면 heldMove를 해제한다. 생성·질문·모달·검색 입력 처리는 지도 이동 분기보다 앞에 둔다. 시간 지연이나 키 재전송을 추가하지 않았다.
- [gp1.mjs](../../apps/aihack-desktop/tests/gp1.mjs)에 실제 창 회귀를 추가했다. spec.md·designs.md에 숨김 중 첫 입력 기준을 명시하고 README, CHANGELOG, IMPLEMENTATION_SUMMARY 및 GP 로드맵을 동기화했다.

~~~powershell
$env:CARGO_TARGET_DIR="$pwd/target/v04-desktop"
$env:CARGO_BUILD_JOBS=4
Push-Location apps/aihack-desktop
# 수정 전 EXE에 최초 6개 사례를 먼저 실행한 명령
node --test --test-name-pattern="gp1-a62" tests/gp1.mjs
# 수정 후에는 생성 폼 Esc와 숨김 중 키 이벤트가 없는 재확대 사례도 검사한다.
npm run typecheck
./node_modules/.bin/prettier.cmd --check tests/gp1.mjs src/main.tsx
npm run tauri build -- --no-bundle -- --locked
node --test --test-concurrency=1 --test-name-pattern="gp1-|^journey$|^full-keyboard$|^full-click$|a60-door-next-frame|^prompt-open$" tests/gp1.mjs tests/webview.mjs tests/audit55.mjs tests/audit60.mjs
Pop-Location
git diff --check
~~~

수정 전후 로그는 fix62/red.log와 green.log, 실제 화면은 target/v04/P8/webview/a62-red 및 a62-green이다. 반복은 WebView2에 keyup 없이 같은 키의 down을 두 번 보내 발생시켰다. 별도 임시 슬롯으로 시드 42 기사를 사용했다. 현재 테스트에서 최초 6개만 고르려면 이름 패턴 `gp1-a62-(filter|hidden|shrink)`를 사용한다.
### 감사 62 시정 결과 · 독립 재감사 대기

Windows x64 release Desktop SHA-256 B9AE6337D8EFF892BAC810A5AEF4EE9B0B76A06CEFE98AB7E3D0138226D6F951. 위 표적 WebView2 13건 통과, 실패·건너뜀 0건. TypeScript, Prettier, Tauri release 빌드와 Git 공백 검사 통과. 기존 LF 변환 예고가 있다.

|경로|수정 후 실제 결과|
|---|---|
|A62-IMP-01 · 1024/1023/640×600|Filter의 sword 유지. 1024는 Kit와 지도 동시 표시, 좁은 두 폭은 Map 표시. 모두 Esc 뒤 Dungeon map 초점, 이전 키 반복 0턴·리비전 0·요청 1. 새 l 한 번에 (8,4)→(9,4), 1턴·리비전 1·요청 2|
|A62-DBG-01 · 800×600|Kit ArrowRight·Character Numpad2 및 양쪽 Numpad5 첫 입력과 반복 모두 (8,4) 0턴·요청 1. Map 복귀 후 오른쪽 누름과 반복, 대기 누름과 반복으로 (10,4) 4턴·요청 5|
|1100→800→1100|왼쪽 누른 채 (11,4) 5턴·리비전 5·요청 6 유지. 놓고 새로 누르면 (10,4) 6턴·요청 7. 별도 대기 키 검사에서도 숨은 동안 키 이벤트 없이 재확대해도 1턴·요청 2 유지|
|인접 대조|생성 입력란·보호 슬롯 모달 Esc, 조사와 기록 복귀, 문 개방 직후, 복원 질문과 journey 통과|

실제 창에서는 턴·위치·리비전·다음 요청 번호로 미제출을 확인했다. RNG 내부값은 새로 읽지 않았다. 01~07, 저장 5쌍, Classic과 엔진 판정은 감사 62의 검증을 인용한다. 전체 E2E·워크스페이스·배포는 재실행하지 않았다. 보존 사본은 .antigravity/archive/20261214-eec04391f8bb-GP1-fix62/evidence.zip이다.

### 독립 재감사 요청

감사 62의 A62-IMP-01과 A62-DBG-01을 GP-1 08에 한정해 독립 재감사해 주세요. Filter 실초점과 검색어, 숨은 탭의 첫 입력·반복, 축소 후 키를 놓지 않은 재확대 및 정상 이동·대기의 요청 번호와 턴을 비교해 주세요. 01~07은 관련 반례가 없으면 기존 판정을 유지하고, 제품 코드 변경 없이 다음 번호 보고서와 인계문을 남겨 주세요. GP-2는 통과 전까지 보류합니다.
