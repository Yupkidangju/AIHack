# AIHack 감사 64 · GP-2 물품 정보와 사건 이력

2026-12-15 01:54 KST · Windows x64 · **GP-2 HOLD · GP-3 진입 보류**

[GP-2 완료 보고서](../gameplay/GP-2.md)의 130종 정의와 감정 전후 공개 이름·문자별 후보를 재현했다. [감사 61](audit_report_61.md)의 A61-DBG-01 구매 이력도 이번 범위에서 통과했다. 그러나 묶음 부식의 실제 영향 수량과 도구 사용 기록이 [단계 통과 기준](../GAMEPLAY_REWORK_ROADMAP.md#L71)에 미달했다.

|ID|판정|관측|
|---|---|---|
|A64-IMP-01|Major · Needs Fix|창 3개가 모두 부식됐지만 기록은 창 1개로 남는다.|
|A64-DBG-01|Major · Needs Fix|지형·문 변경이 먼저 발생한 Apply에서 도구 문자·이름·수량이 기록되지 않는다.|
|A61-DBG-01 · GP-2 연결 확인|Verified|식량을 한 개씩 두 번 매입하고 처음 산 미감정 물약까지 결과 문자·증가량·무게가 맞았다.|

## 1. 감사 범위와 입력

- 기준은 main `eec04391f8bb0f8bc621acfed170a744b46eb6be` 위의 미커밋 작업본이다. 시작 당시 변경·미추적 입력 58개를 고정했다. 코더의 run1/inputs.json 83개와 보존 ZIP 84개 항목은 현재 파일과 모두 일치했다.
- [프로젝트 규칙](../../AGENTS.md), [감사 표준](../../AI_AUDIT_DOC_STANDARD.md), [명세](../../spec.md#L15), [설계](../../designs.md), [ADR-0048](../../DESIGN_DECISIONS.md), [로드맵](../GAMEPLAY_REWORK_ROADMAP.md#L63), [인계서](../CODER_HANDOFF_GAMEPLAY_REWORK.md), 구현 요약·변경 이력, [P5 원장](../V04_P5_ITEMS.md), [구매 시정 기록](audit_report_61_remediation.md)을 대조했다.
- 확인한 경로는 콘텐츠 정의와 ItemKind, 공개 외형·관측·어댑터, 세션의 사건 기록, 줍기·매입·판매·용기·장착·감정·침지·투척·도구 처리, 저장 검증, Classic M과 Desktop 기록 및 두 UI의 실행기다. 제품 코드·검사·설정·기존 증거를 변경하지 않았다.
- 최종 release EXE의 SHA-256 앞 16자리는 Classic `cf745e23f3e1a8dc`, Desktop `999fc1df54449349`, Headless `fb0a8b79cc8d1576`이다. 코더의 전체 Desktop 49건은 앞선 빌드 기록이다. 독립 실창 검사는 최종 Desktop으로 실행했다.

## 2. 제외 범위

130종의 정의·공개 투영은 전수 대조했고 각 효과의 실행은 처리 경로별 표본을 사용했다. N은 새 게임에서 진행한 사례, F는 엔진의 저장 검증을 통과한 통제 상태다. F로 자연 공급을 판정하지 않는다. 전체 워크스페이스·P9 양방향 전체 프로세스·원격 CI·배포·외부 모델은 재실행하지 않았다. P9는 Rust 회귀와 보존 로그를 확인했다. 실물 101/103키와 NumLock은 사용자 지시대로 미실시·비차단이다.

## 3. Pass 1 · 구현 준수

### A64-IMP-01 · 물에 담근 창 묶음의 부식 수량과 기록 불일치

**패턴·담당** · 작업량과 결과 개체의 수량 혼동 · 공통 runtime 코더 · Major · Needs Fix

**재현 F** · 시드 42 기사 Main 1에 부식 0인 f 창(spear) 3개 묶음과 g 평범한 물(potion of water) 1개를 준비했다. `spear-3.json`에서 Desktop 명령 목록의 `Dip f spear in g potion of water`를 실행하고 S → Load → M을 확인했다. Classic 80×24에서는 같은 입력 저장의 복사본을 열어 `vfgSM^tflS`를 실행했다. 여기서 ^는 시험 입력기의 Esc다.

|시점|실제 상태|표시·저장 이력|
|---|---|---|
|수량 1 대조군|창 1개, 부식 0→1|창 x1, 물 x1|
|수량 3, 침지 직후|창 3개가 같은 묶음으로 남고 부식 0→1, 물 1개 소모|창 x1, 물 x1|
|침지 저장을 다시 읽은 뒤|Desktop 가방에 Spear ×3, Eroded 1|이력에 계속 `f spear x1 + g potion of water x1`|
|Classic에서 한 개 투척 후|가방 2개와 바닥 1개에 모두 부식 1|부식이 한 개에만 적용됐다는 해석이 성립하지 않음|

**기대와 원인** · [명세](../../spec.md#L15)는 실제 처리량을 요구한다. [dip_inputs](../../crates/aihack-runtime/src/session/item_history.rs#L20)가 대상과 재료를 항상 한 개씩 기록한다. [일반 물 부식](../../crates/aihack-runtime/src/systems/dip.rs#L562)은 묶음 개체의 부식을 변경하고 [투척 분리](../../crates/aihack-runtime/src/systems/projectiles.rs#L305)는 그 부식을 새 개체에 복사한다. Rust·Classic·Desktop의 1턴 저장 해시가 모두 `0a44df6312debd96…`로 같았다. 양 UI에서 같은 오류가 복원된다.

**수정 방향** · 기존 부식 규칙을 유지하고 처리 함수가 실제 영향을 받은 수량을 기록 경로에 전달하도록 한다. 이 표본의 목표는 창 3개 영향과 물 1개 소모를 구별하는 것이다. 희석·축복·연금술에서 실제로 한 개만 변환하는 경로까지 원본 보유량으로 바꾸지 않는다. 부식을 한 개에만 적용하려면 게임 규칙 및 분리 정책의 별도 결정이 필요하다.

**재감사** · 창 1개·3개, 일반 물·한 개 분리 변환을 나눠 전후 개체별 수량과 부식, 이력, 재로드 후 한 개 투척 결과를 대조한다. 관련 증거는 `extra.log`, `boundaries.log`, `split.log`, `rusted.png`, `spear-3-history.png`, `pty-spear-3/trial-0.json`과 `trial-1.json`이다.

### 통과한 경로

|구분|독립 검증 결과|
|---|---|
|130종 원장|[정의](../../crates/aihack-content/src/data/items.toml)·[내부 종류](../../crates/aihack-core/src/domain/item.rs)·P5·[CSV](../gameplay/GP-2_items.csv)·실행 로그 일치. 외형 84종, 고정 이름 46종, 초기 문자 후보가 Drop뿐인 10종. 중복·누락 0건|
|장비·교체·해제|장검→단검 교체, 반지의 착용 전 외형과 식별 후 해제 이름, 갑옷 장착·해제 확인. Classic 신규 저장·재로드 후 저장·Desktop 저장 모두 2턴, RNG 2회, SHA-256 `c2c7dfc1baad642d…`|
|합산·분리·소멸|돌 보유 3→5→4→0에서 획득 x2·투척 x1·드롭 x4. 식량 보관·꺼내기, 중첩 가방 폭발, 마지막 마법서 사용, 소원·각인 회귀 통과|
|A61-DBG-01|실제 Desktop 매입 저장에서 d 식량 x1 두 번, f murky potion x1, 매회 +20 wt, 최종 3턴·금화 820·무게 180. 별도 매각은 보유 3→2에서 x1|
|변환·지식|희석 교체·분리·기존 묶음 합산, 미감정 연금술 결과 외형, 헌납 x1 후 잔량 x2 감정, 문자 f 재사용 후 과거 소비 이름 보존을 확인했다.|

## 4. Pass 2 · 기록 생성과 복구

### A64-DBG-01 · 첫 사건이 Message가 아닌 도구 사용의 이력 누락

**패턴·담당** · 사건 순서에 의존하는 이력 연결 · 공통 runtime 및 저장 검증 코더 · Major · Needs Fix

|재현|실제 명령과 결과|저장·재개|
|---|---|---|
|N 고고학자|새 게임 시드 42, k → k로 (8,2). 공개 명령 Apply a pick-axe North 실행. (8,1)이 바닥으로 바뀌고 3턴 진행|TileRevealed 뒤 행동 Message가 있지만 a·pick-axe·x1 주석이 없다. 저장 해시 `a2cf166defefd70c…`|
|F 열쇠|Main 1 (13,5), f skeleton key로 동쪽 문 잠금·해제. 2턴에 다시 닫힌 문|두 턴 모두 DoorChanged 뒤 행동 Message가 있고 f·skeleton key·x1 주석이 없다. 저장 해시 `181de8cd76401ce0…`|

**기대·실제** · 물품을 사용한 시점의 문자·공개 이름·수량이 기록에서 식별돼야 한다. 위 두 경로는 실제 후보가 있었고 엔진이 승인했지만 결과 설명만 남았다. Desktop에서 저장 후 다시 불러와 M으로 확인했다. Classic은 같은 2턴 고고학자 저장에서 `aakSM^`, 열쇠 저장에서 `aflaflSM^`로 대조했다. 각 경로마다 엔진·Classic·Desktop 파일 전체가 같았다. 입력 실패나 화면 잘림으로 설명할 수 없다.

**원인** · [action_description](../../crates/aihack-runtime/src/session/item_history.rs#L49)에 Apply가 있지만 [capture_item_notes](../../crates/aihack-runtime/src/session/item_history.rs#L82)는 TurnStarted 다음 첫 사건이 Message일 때만 그 설명을 사용한다. [도구 처리](../../crates/aihack-runtime/src/systems/tools.rs#L167)는 문 변경을, [굴착](../../crates/aihack-runtime/src/systems/tools.rs#L299)은 지형 공개를 메시지보다 먼저 만든다. [저장 검증](../../crates/aihack-runtime/src/save.rs#L649)도 이 순서에 결합돼 있다.

**수정 방향** · 공개된 행동 결과와 도구를 연결할 수 있는 근거를 정의하고 [ADR-0048](../../DESIGN_DECISIONS.md)과 저장 검증을 함께 맞춘다. 행동에 속한 사건을 제한적으로 식별하고 임의의 다음 Message 또는 몬스터 사건에 연결하지 않는다. 이전 저장의 누락 문구를 현재 가방으로 재구성하지 않는다.

**재감사** · 굴착·잠금·해제, Message가 먼저 오는 도구, 실행 거절, 같은 턴의 후속 몬스터 사건, 도구를 내려놓거나 문자를 재사용한 뒤 저장 복원을 비교한다. 잘못된 참조는 계속 거절해야 한다. 근거는 `dig.json`, `key.json`, `extra.log`, `boundaries.log`, `pty-extra.log`, `dig-history.png`, `key-history.png`다.

## 5. Pass 3 · 공개 정보 및 저장 신뢰

- 화염 완드 두 개의 종류를 발견해도 개별 감정된 f만 잔량 0이고 g는 미확인이었다. 전후 저장·공개 응답 네 파일은 시정 측 표본과 동일했다. 미감정 혼합 결과·착지 은닉과 과거 이력 없는 저장 복원도 통과했다.
- 독립 변이에서 빈 주석·257바이트·사건 범위 밖·TurnStarted 참조·제어문자는 거절했고 256바이트 정상 주석은 수용했다. 기존 회귀는 비공개 참조 거절과 오래된 주석 제거도 확인했다. 편집된 외부 기록의 진위를 인증하지 않는 ADR-0046의 제한은 유지된다.
- 이번 검사에서 신규 보안 차단 사유는 없었다. A64-DBG-01 시정 시 현재 참조 검증을 포괄적으로 완화하지 않는 것이 중요하다.

## 6. 교차 관점 충돌

A64-DBG-01은 표시 범위를 늘리는 과정에서 저장 이력 검증과 연결된다. 명시적인 행동 근거를 보존하면 동시 충족할 수 있다. A64-IMP-01은 처리량을 올바르게 전달하는 범위에서 시정할 수 있다. 두 건 모두 원시 사건·규칙 해시 변경이 필수라는 근거는 없다.

## 7. 통과 전 필수 시정

두 Major를 각각 실패 회귀로 먼저 고정한다. 물품별 정상 사례 외에 ‘한 단위 변환과 묶음 속성 변경’, ‘첫 사건이 메시지인 경우와 지형 사건인 경우’를 구분한다. 기록의 정답은 실제 결과 상태에서 확인한다. 같은 저장 해시만으로 통과시키지 않는다.

## 8. 수용 위험과 후속

신규 Accepted Risk는 없다. [감사 63](audit_report_63.md)의 GP-1 PASS를 유지한다. A61-DBG-01의 연결 확인은 감사 61 전체의 독립 종결 판정과 분리한다. A50-CAT-01 자연 공급은 별도 HOLD다.

## 9. 명세 확인 사항

기록을 실제 처리량에 맞추는 데 추가 제품 결정은 필요하지 않다. 게임 규칙을 바꾸는 선택은 별도 설계 대상으로 둔다. GP-6·7의 기존 미결정 범위는 이번 GP-2 판정에 포함하지 않는다.

## 10. 실행과 재감사 자료

기존 표적 검사 **196건 통과**. GP-2 18건, 나머지 루트 15개 대상 139건, Classic 24건, Desktop Rust 5건, 실제 WebView2 10건이다. 자식 프로세스와 독립 탐침을 제외했다. 별도 `expect.py`는 세 경로의 엔진·양 UI 저장 일치를 확인한 뒤 수량과 도구 이름 불일치로 종료 코드 1을 반환했다. 타입 검사와 Git 공백 검사도 통과했다. 기존 LF 변환 예고가 있었다.

~~~powershell
$env:CARGO_TARGET_DIR = "$pwd/target/v04-p1"
$env:CARGO_PROFILE_TEST_DEBUG = "0"
$env:CARGO_PROFILE_TEST_INCREMENTAL = "false"
$env:AIHACK_A60_DIR = "$pwd/target/v04/audit60"
$env:AIHACK_A61_DIR = "$pwd/target/v04/fix61"
$env:AIHACK_A44_DIR = "$pwd/target/v04/P3/audit44-20261213"
$opt = @("--config","profile.test.package.aihack-runtime.opt-level=1","--config","profile.test.package.aihack-core.opt-level=1")
cargo test --locked @opt -p aihack --test gp2 -- --nocapture
cargo test --locked @opt -p aihack --test gp1 --test audit44_remediation --test audit60_remediation --test audit37_remediation --test v04_p4 --test v04_p5 --test v04_p6 --test v04_p7 --test v04_p8 --test v04_p9 --test save_validation --test save_load --test ai_api_schema --test ui_screens --test r8_documentation --no-fail-fast -- --nocapture
cargo test --locked @opt -p aihack-tui --test ma2_play
$env:CARGO_TARGET_DIR = "$pwd/target/v04-desktop"
cargo test --locked --manifest-path apps/aihack-desktop/src-tauri/Cargo.toml
Push-Location apps/aihack-desktop
npm run typecheck
node --test --test-concurrency=1 --test-name-pattern="gp2-|a61-shop|a61-swords|a60-equipped|a60-pile|a60-wand|a60-overload|^discovery$|loot-filtered-(Blessed-key|Cursed-click)" tests/gp2.mjs tests/audit60.mjs tests/webview.mjs
Pop-Location
~~~

- 원시 자료는 `target/v04/gameplay/GP-2/audit64/`다. `gp2.log`를 [원장 검사기](../../scripts/gp2_catalog.py)에 쓰기 옵션 없이 전달하고 별도 `cross.py`로 대조했다. 감정 전후 파일은 AIHACK_GP2_CAPTURE를 새 빈 폴더로 설정해 수집했다.
- 재현할 때는 같은 깊이의 새 작업 폴더에 시험용 spear-3.json, dig.json, key.json을 복사한다. Desktop은 boundaries.mjs 사본에 새 작업 폴더를 인자로 전달한다. Classic은 각 입력을 별도 폴더의 quick-save.json에 복사하고 빈 p9-sandbox를 둔 뒤 p9_classic 실행기의 load와 위 키열을 사용한다. 저장을 다시 비교할 때는 새 엔진으로 생성한 결과를 사용한다. 원본 증거 폴더에서 생성 스크립트를 다시 실행하지 않는다.
- 로컬 보존본 `.antigravity/archive/20261215-eec04391f8bb-GP2-Audit64/evidence.zip`의 68개 항목을 원본과 대조했다. ZIP SHA-256은 `1ECF26B20015D01452A97278AF51E74BFAEC6A75BE1E4B3449EDE5835AAD7161`이다.

## 11. 최종 판정

**GP-2 HOLD** · A64-IMP-01, A64-DBG-01 및 직접 영향 경로를 시정하고 재감사한 뒤 GP-3로 진행한다. 이미 통과한 원장과 관련 없는 단계의 전면 재작업은 요구하지 않는다.

## 12. Coder Handoff

~~~text
docs/audit/audit_report_64.md를 docs/gameplay/GP-2.md, spec.md, ADR-0048 및 실제 코드와 대조하세요. A64-IMP-01의 창 1개·3개 일반 물 침지 후 분리와 A64-DBG-01의 곡괭이 굴착·열쇠 잠금 및 해제를 먼저 실패 회귀로 고정하세요. 계약 변경은 문서에 먼저 반영하세요. 실제 영향 수량과 당시 공개 도구를 기록하고 미감정 은닉·참조 검증·기존 저장을 보존하세요. 양 UI의 S·재로드·M 및 인접 대조 결과를 남겨 재감사를 요청하세요. GP-3는 통과 후 진행하세요.
~~~
