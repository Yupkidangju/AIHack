# AIHack 감사 62 · GP-1 이동 판정과 입력 초점

2026-12-14 21:28 KST · Windows x64 · **GP-1 HOLD · GP-2 진입 보류**

[GP-1 완료 보고서](../gameplay/GP-1.md)의 이동 판정 01~07과 저장 5쌍을 재현했다. 08의 기본 창 검사는 통과했지만 좁은 창에서 검색을 끝내도 지도에 입력이 돌아오지 않는다. 반대로 지도에서 시작한 반복이 창을 줄여 지도가 사라진 뒤에도 턴을 소비한다. [GP-1 통과 기준](../GAMEPLAY_REWORK_ROADMAP.md#L61)인 조작 복귀와 불필요한 턴 방지에 각각 어긋난다.

|ID|영역|심각도·상태|재현 결과|
|---|---|---|---|
|A62-IMP-01|Desktop 검색 종료|Major · Needs Fix|1023px에서 Esc 후 새 l이 이동 대신 검색어에 입력됨|
|A62-DBG-01|Desktop 반복 입력|Major · Needs Fix|지도 숨김 전후에 반복 자격이 남고 숨겨진 화면에서도 반복 이동이 실행됨|

## 1. 감사 범위와 대상 고정

- [프로젝트 규칙](../../AGENTS.md), [감사 표준](../../AI_AUDIT_DOC_STANDARD.md), [실행 로드맵](../GAMEPLAY_REWORK_ROADMAP.md), [인계서](../CODER_HANDOFF_GAMEPLAY_REWORK.md), [명세](../../spec.md#L13), [설계](../../designs.md#L72), [ADR-0048](../../DESIGN_DECISIONS.md), [구현 요약](../../IMPLEMENTATION_SUMMARY.md), [감사 계획](../../audit_roadmap.md), [빌드 안내](../../BUILD_GUIDE.md), README와 CHANGELOG의 GP-1 변경을 대조했다.
- 기준은 main의 `eec04391f8bb0f8bc621acfed170a744b46eb6be` 위 미커밋 작업본이다. 시작 시 변경·미추적 입력 48개를 고정했다. 코더의 run1/inputs.json 68개와 보존 ZIP 69개 항목이 현재 파일과 일치했다.
- 독립 실행한 최종 release SHA-256 앞 16자리는 Classic `7faccfe135cb1a0d`, Desktop `23888994d8610bc9`다. 코더의 Desktop 전체 41건은 앞선 `6849d4c5f840c2ad`에서 실행됐다. 이번에는 최종 EXE에서 관련 실창 7건, 별도 초점 탐침과 두 저장 경로를 실행했다.
- [공개 이동](../../crates/aihack-runtime/src/public_move.rs), [후보 생성](../../crates/aihack-runtime/src/observation.rs#L766), [공개 안내](../../crates/aihack-runtime/src/adapter/advice.rs#L41), [실제 이동](../../crates/aihack-runtime/src/systems/movement.rs), [세션](../../crates/aihack-runtime/src/session.rs), Classic 입력·렌더링, Desktop main·Dungeon·스타일·검사 실행기를 검토했다.

## 2. 제외 범위와 판단 한계

감사 61 시정의 독립 종결 판정, GP-2 이후 작업, 전체 워크스페이스와 P9 전체 프로세스 교환, 원격 CI·신규 배포는 제외했다. 감사 61에 연결된 회귀의 통과는 GP-1의 영향 확인에만 사용했다. 실물 101/103키·NumLock 검사는 사용자 지시대로 비차단 후속이다. 아래 키 입력은 실제 WebView2 창에 Playwright로 전달했다. 터미널은 실제 ConPTY와 Rust 프레임 검사를 구분했다. 별도 칸반·환경 예제는 판단에 사용하지 않았다.

## 3. Pass 1 · 구현 준수

### A62-IMP-01 · 좁은 화면에서 Filter의 Esc가 지도 조작을 복구하지 못함

**패턴·담당** · 반응형 화면의 초점 복구 누락 · Desktop 코더 · Major · Needs Fix

**재현** · 실제 창에서 매번 시드 42의 새 기사로 시작했다. 0턴 (8,4), 동쪽 Move 후보가 있고 요청 번호 1이다. i → Filter 클릭 → sword 입력 → Filter 초점 확인 → Esc → 새 소문자 l을 한 번 누른다.

|CSS 화면|Esc 직후|새 l 이후|요청 번호|
|---|---|---|---|
|1024×600|지도 표시, canvas 초점|검색어 sword 유지, 1턴 (9,4)|1→2|
|1023×600|Kit 유지, 지도 숨김, Filter 초점|검색어 swordl, 0턴 (8,4)|1→1|

640×600에서도 같은 증상이 나타났다. 1023px에서 Map을 직접 선택하고 지도를 포커스한 후 l을 누르면 1턴 (9,4)이 됐다. 현재 우회 방법은 **Map 탭을 직접 선택한 뒤 이동**하는 것이다.

**기대·원인·영향** · Esc 자체는 무턴으로 검색을 끝내고 다음 새 입력부터 지도 명령을 받아야 한다. [입력란 분기](../../apps/aihack-desktop/src/main.tsx#L299)는 [mapFocus](../../apps/aihack-desktop/src/main.tsx#L94)만 호출하고 반환한다. [1023px 이하의 CSS](../../apps/aihack-desktop/src/style.css#L888)가 Kit에서 지도를 숨겨 초점 이동이 실패한다. 이후 일반 Esc 분기의 Map 전환까지 도달하지 않는다. 실제 이동 후보가 있어도 조작이 멈춘 것처럼 보인다.

**수정·재감사** · 검색 종료 시 Map을 먼저 활성화하고 표시가 반영된 뒤 지도로 초점을 넘긴다. 1024·1023·640px에서 Filter 초점을 명시적으로 확인하고 Esc 이후 이전 반복은 0턴, 새 l은 정확히 1턴이며 검색어가 변하지 않는지 확인한다. 생성 폼·모달의 Esc 동작은 유지한다.

**증거** · `control.mjs`, `control.log`, `result-1023.png`, `result-1024.png`. 탐색용 esc.log의 1024px 최초 초점은 버튼이었으므로 위 대조표에는 양쪽 모두 INPUT Filter 초점을 확인한 control.log를 사용했다.

## 4. Pass 2 · 실행·입력 수명

### A62-DBG-01 · 지도가 숨겨진 뒤에도 방향키 반복이 턴을 소비함

**패턴·담당** · 입력 소유권 전환 시 반복 자격 무효화 누락 · Desktop 코더 · Major · Needs Fix

**재현 A** · 1100×600에서 i로 Kit를 선택하고 Filter에서 Esc로 지도에 초점을 둔다. 넓은 화면에서는 지도도 보인다. 왼쪽 방향키를 누른 채 800×600으로 축소한다. Kit만 보이고 초점은 BODY로 바뀐다. 키를 놓지 않은 상태에서 같은 키의 반복을 전달했다.

|시점|지도|플레이어|턴|다음 요청 번호|
|---|---|---|---:|---:|
|축소 직전|표시|(11,4)|5|6|
|축소 직후|숨김|(11,4)|5|6|
|왼쪽 반복 1회|숨김|(10,4)|6|7|

**재현 B** · 별도 800×600 창에서 Kit 버튼에 초점이 있는 채 ArrowRight 최초 누름·반복으로 0→1→2턴, Character 버튼에서 Numpad2 최초 누름·반복으로 2→3→4턴이 됐다. 두 반복 모두 브라우저의 repeat=true와 canvas 비표시를 기록했다. 반대로 지도가 보일 때 Numpad5 최초·반복은 4→5→6턴으로 정상이다. 지도에서 방향키를 누른 뒤 Kit 버튼을 직접 클릭한 대조군은 반복을 차단했다.

**기대·원인·영향** · 지도 이동·대기로 시작한 키만 동일 조작 상태에서 반복해야 한다. [반복 자격 관리](../../apps/aihack-desktop/src/main.tsx#L262)는 keyup·창 blur·focusin 등에서 초기화하지만 화면 축소로 canvas가 숨겨질 때의 변화를 놓친다. [방향 분기](../../apps/aihack-desktop/src/main.tsx#L385)는 지도 표시·입력 소유 여부를 확인하지 않고 방향키 코드를 저장한다. 따라서 새 누름과 반복 모두 지도가 보이지 않는 동안 이동을 실행할 수 있다. 화면 크기 전환만으로는 턴이 변하지 않았고 그 뒤 반복으로 실제 위치와 요청 번호가 바뀌었다.

**수정·재감사** · 현재 지도 조작 가능 여부를 한 곳에서 판정하고, 지도 숨김·탭 전환 시 기존 반복 자격을 해제한다. 지도가 숨겨진 상태에서는 반복을 새로 획득하지 않게 한다. 축소 후 키를 계속 누른 경우와 Kit·Character에서 처음 누른 경우를 각각 확인한다. 지도 복귀 뒤 키를 놓고 새로 누르면 정상 연속 이동·대기가 가능해야 한다. 1024px 이상에서 area가 Kit여도 지도가 보일 수 있으므로 탭 문자열만으로 판단하지 않는다.

**증거** · `ownership.mjs`, `ownership.log`, `esc.mjs`, `esc.log`, `kit-before.png`, `kit-after.png`, `char-after.png`. [기존 GP-1 실창 검사](../../apps/aihack-desktop/tests/gp1.mjs)는 기본 창에서 검색·조사·기록을 닫는 사례를 검증하지만 위 화면 전환은 포함하지 않는다.

### 판정표 01~08 독립 대조

|GP-1|결과|관측 근거|
|---|---|---|
|01 방향과 대기|Verified|8방향·대기, 숫자패드 7 → n 복귀, 정상 방향 반복·대기 반복·인접 클릭 성공|
|02 모서리|Verified|7473의 동쪽 펫 차단은 3턴 유지, 2로 4턴 진입. 과적 중 북동 적이 동쪽 벽에 막히면 모서리 이유와 160/140이 함께 표시됨|
|03 공개·미관측|Verified|보이는 닫힌 문은 후보 없음, 실명 상태에서는 후보가 있고 실행 거절 후 0턴·RNG 0. 숨은 적 유무 간 공개 응답 일치|
|04 무게 경계|Verified|140/140 이동, 160/140 차단, 소비 또는 내려놓기로 이동 복구. 37턴 무턴 저장은 원본과 일치|
|05 공격·교환·밀기|Verified|인접 적 공격은 정상·과적 모두 제자리 1턴·RNG 3. 과적 중 펫 교환과 밀기는 거절. 정상 북서 교환과 동쪽 밀기는 성공|
|06 소코반|Verified|열린 구덩이 안내 확인. 바위 뒤 미관측 벽은 시도 가능하고 엔진 거절 후 저장 불변|
|07 상태 이상|Verified|마비 시 이동 차단과 대기 후 복구. 혼란·기절의 방향 변경 및 혼란 충돌 제자리 1턴·RNG 3 확인|
|08 입력 소유권|Needs Fix|기본 창의 Filter·Inspect·History 복귀, 문 개방 직후 이동, 긴 정상 진행은 성공. 좁은 화면의 두 경로가 실패|

판정표의 강제 상태는 [gp1.rs](../../tests/gp1.rs)의 엔진·Classic 키와 클릭·Desktop 어댑터 대조다. 모든 표본을 두 실제 창에서 실행한 것으로 확장하지 않는다.

## 5. Pass 3 · 공개 정보 및 저장

[교환 처리](../../crates/aihack-runtime/src/session.rs#L714)에서 실명 해제 전 관측 여부를 확인하고 [공개 이력](../../crates/aihack-runtime/src/session.rs#L583)에서 비공개 교환명을 가리는 경로를 대조했다. 실명 1턴 표본에서 원시 이벤트에는 pony가 남고 상대 이동 인덱스 4가 공개 참조에서 빠졌다. 실제 Desktop 이력에는 creature만 표시됐고 이후 시야가 회복됐다. 보이는 교환에서는 pony를 유지했다. 검토 범위에서 추가 정보 노출이나 저장 손상은 발견하지 못했다.

|새로 생성한 저장|턴 / RNG 추출|양 UI와 코더 원본의 동일 SHA-256 앞 16자리|
|---|---|---|
|실명 종료 직전 교환|1 / 1|`338e174fc1b68999`|
|재개 후 대기|2 / 2|`05237c6b8d227746`|
|과적 차단|37 / 37|`2cf63c049e209963`|
|회복 물약과 왼쪽 이동|39 / 40|`435a4968e5e76341`|
|재개 후 대기|40 / 41|`98a23ebd57fa62e2`|

5쌍 모두 실제 파일 전체를 비교했다. P6 시드 42 승천 2,135턴·사망 692턴의 규칙 해시도 각각 `8eb83194ee9e2b69`, `b5f96ddfe3d3e8e8`을 유지했다.

## 6. 교차 관점 충돌

두 결함은 화면 표시 상태와 키 입력 수명을 따로 관리하는 경로에서 발생했다. 검색 종료 시 초점을 복구하고, 지도 조작 상태를 잃을 때 기존 반복을 해제하면 두 요구를 함께 충족할 수 있다. 엔진의 이동·무게·RNG 규칙 변경은 필요하지 않다.

## 7. 통과 전 필수 수정

A62-IMP-01과 A62-DBG-01의 화면 폭 대조를 각각 실패 회귀로 고정한다. 표시 전환이 끝났을 때의 초점·검색어·위치·턴·요청 번호를 검증한다. 키 자동 재전송이나 단순 대기시간 연장으로 통과시키지 않는다.

## 8. 수용 위험

신규 Accepted Risk는 없다. A50-CAT-01은 별도 HOLD다. GP-1의 판정으로 감사 61의 상태나 기존 배포본을 변경하지 않는다.

## 9. 명세 확인 사항

현재 두 차단 항목은 기존 GP-1 기준으로 판정 가능하다. 좁은 탭에서 방향키 최초 누름을 탭 이동이나 지도 전환에 쓸지는 코더가 화면 계약과 대조한다. 숨은 지도에서 반복 이동으로 턴을 소비하는 동작은 허용하지 않는다. A60-SPEC-01~03은 원래 단계에서 별도로 다룬다.

## 10. 재감사 방법과 증거

루트 117건, Classic ma2_play 24건, Desktop Rust 5건, 최종 release WebView2 7건으로 기존 표적 **153건 통과**. 잠금 자식 프로세스, 별도 저장 대조 및 탐침은 제외했다. TypeScript와 Git 공백 검사도 통과했다. 기존 LF 변환 예고가 있었다. 추가 탐침은 관측값을 기록하므로 종료 코드가 0이어도 표의 실패를 통과로 해석하지 않는다.

~~~powershell
$env:CARGO_TARGET_DIR = "$pwd/target/v04-p1"
$env:CARGO_PROFILE_TEST_DEBUG = "0"
$env:CARGO_PROFILE_TEST_INCREMENTAL = "false"
$env:AIHACK_A60_DIR = "$pwd/target/v04/audit60"
$env:AIHACK_A61_DIR = "$pwd/target/v04/fix61"
$env:AIHACK_A44_DIR = "$pwd/target/v04/P3/audit44-20261213"
$opt = @("--config","profile.test.package.aihack-runtime.opt-level=1","--config","profile.test.package.aihack-core.opt-level=1")
cargo test --locked @opt -p aihack --test gp1 --test audit44_remediation --test audit60_remediation --test v04_p4 --test v04_p6 --test v04_p7 --test v04_p9 --test save_load --test save_validation --test ai_api_schema --test ui_screens --test r8_documentation --no-fail-fast -- --nocapture
cargo test --locked @opt -p aihack-tui --test ma2_play
$env:CARGO_TARGET_DIR = "$pwd/target/v04-desktop"
cargo test --locked --manifest-path apps/aihack-desktop/src-tauri/Cargo.toml
Push-Location apps/aihack-desktop
npm run typecheck
node --test --test-concurrency=1 --test-name-pattern="gp1-|a60-corner|a60-overload|a60-door-next-frame|journey|discovery|^delay$" tests/gp1.mjs tests/audit60.mjs tests/webview.mjs
Pop-Location
~~~

- 독립 증거는 `target/v04/gameplay/GP-1/audit62/`에 있다. [보고서의 실제 저장 절차](../gameplay/GP-1.md)를 새 경로에서 실행했다. 화면은 `target/v04/P8/webview/gp1-audit62`와 같은 접두어의 transfer·control·esc·extra 폴더에 있다. 사용자 저장과 기존 프로필은 사용하지 않았다.
- 추가 재현은 위 Desktop 대상 경로를 유지하고 루트에서 `node target/v04/gameplay/GP-1/audit62/control.mjs`, 같은 폴더의 `ownership.mjs`, `esc.mjs`를 새 시험 배치로 실행한다. 수정 후에는 control의 수동 Map 복구 분기를 실패 시에만 사용하고 성공 기대를 ‘Esc → 지도 초점 → 새 l로 1턴’으로 고정한다.
- 보존본 `.antigravity/archive/20261214-eec04391f8bb-GP1-Audit62/evidence.zip`의 64개 항목을 원본과 해시 대조했다. SHA-256은 `EA2FD2955BE54691E3F50D3ED63B400A7B9BD4B6598B5BDBB1C4D75234851438`이다.

## 11. 최종 판정

**GP-1 HOLD**. 08의 두 결함과 수정 영향에 연결된 경로를 재감사한다. 01~07은 관련 변경이나 새 반례가 없으면 기존 근거를 사용한다. 재감사 통과 전 GP-2에 착수하지 않는다.

## 12. Coder Handoff

~~~text
docs/audit/audit_report_62.md를 docs/gameplay/GP-1.md, spec.md, designs.md 및 실제 코드와 대조하세요. GP-1의 A62-IMP-01과 A62-DBG-01만 먼저 실패 회귀로 고정하고 필요한 수정을 하세요. 1024/1023px의 Filter → Esc → 새 l, Kit·Character에서 시작한 반복, 방향키를 누른 채 1100→800px 축소를 검증하세요. 지도에서의 정상 이동·대기 반복과 모달·조사 복귀는 유지하세요. 계약이 바뀌면 문서를 먼저 갱신하고 전후 증거와 재감사 요청을 남기세요. GP-2는 GP-1 통과 후 진행하세요.
~~~
