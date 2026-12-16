# AIHack 감사 68 · GP-4 발밑 선택과 루팅

2026-12-15 14:06 KST · Windows x64 · **GP-4 PASS · GP-5 진입 가능**

바닥 순번이 바뀌어도 선택한 용기와 묶음만 이동했다. 가방이 가득 찼을 때의 합산·거절, 미결제 반환·재획득·결제, 과적 해소와 양방향 저장 재개를 확인했다. [감사 61](audit_report_61.md)의 A61-IMP-01은 종결한다. 마법 가방의 한도 직전 선택 누락 한 건을 비차단 Known Issue로 남긴다.

|ID|상태|근거|
|---|---|---|
|A61-IMP-01 · Re-audit #1|Major · Verified|감정된 +0·+3 장검은 획득 전 구분되고 순서를 교체해도 대상이 맞았다. 미감정 대조군은 동일하게 표시됐다.|
|A68-IMP-01|Minor · Needs Fix · Known Issue|마법 가방의 남은 용량이 넣을 가방 자체 무게보다 작으면 두 화면에서 후보가 사라진다. 엔진에 직접 제출하면 중첩 효과가 발생한다.|

## 1. 대상과 기준

- [프로젝트 규칙](../../AGENTS.md), [감사 표준](../../AI_AUDIT_DOC_STANDARD.md) §3.1·6~9·16, [명세](../../spec.md#L17), [설계](../../designs.md#L13), [ADR-0048](../../DESIGN_DECISIONS.md), [캠페인 용기 규칙](../campaign_spec.md#L237), [로드맵](../GAMEPLAY_REWORK_ROADMAP.md#L83), [인계서](../CODER_HANDOFF_GAMEPLAY_REWORK.md), [GP-4 기록](../gameplay/GP-4.md), [61호 시정](audit_report_61_remediation.md) 및 [감사 67](audit_report_67.md)을 대조했다.
- HEAD `eec04391f8bb0f8bc621acfed170a744b46eb6be` 위 변경·미추적 77개로 시작했다. GP-4 run1 입력 119개, GP4 ZIP 120개 항목, 감사 67 ZIP 139개 항목을 현재 파일과 비교했다. 불일치 0건. 실제 실행 파일도 run1/exe.csv와 전체 SHA-256이 일치했다. 앞 16자리는 Classic `3abfb0f0f1df262c`, Desktop `809b3b3ea56e1058`, Headless `8e4ee0baf5d6d348`이다.
- GP-4 구현과 분리된 감사다. 기존 제품 소스·테스트·설정·로드맵·구현 문서·과거 감사는 변경하지 않았다. 새 감사 표본과 탐침은 target 하위에 격리했다.

## 2. 제외 범위

일괄 획득·수량 분할 정책, GP-5 이후 기능, 전 직업·시드 전수 실행, 외부 AI, 전 제품 보안·배포·설치 검사는 제외했다. 실물 키보드 및 NumLock은 사용자 지시대로 미실시·비차단이다. F는 저장 검증을 거친 통제 표본이며 자연 진행 N과 구분한다.

## 3. Pass 1 · 구현 적합성

[공개 후보](../../crates/aihack-runtime/src/observation.rs#L770) → [바닥·용기 표시](../../crates/aihack-runtime/src/adapter/view.rs#L55) → [Classic 메뉴](../../apps/aihack-tui/src/tui/play_menu.rs#L423)·[짧은 화면](../../apps/aihack-tui/src/tui/mod.rs#L2405)·[Desktop 패널](../../apps/aihack-desktop/src/Panels.tsx)·[선택](../../apps/aihack-desktop/src/selection.ts) → [획득](../../crates/aihack-runtime/src/systems/items.rs)·[수납](../../crates/aihack-runtime/src/systems/containers.rs)·[거래](../../crates/aihack-runtime/src/systems/shop.rs)·[채무](../../crates/aihack-runtime/src/systems/npc.rs) → [이력](../../crates/aihack-runtime/src/session/item_history.rs)을 확인했다.

|GP-4|기대와 실제|판정·증거|
|---|---|---|
|01 빈 칸·단일·복수|빈 칸은 미제출, 단일은 Pickup, 복수는 확정까지 무턴이다. 단일과 추가 PickupItem은 각각 직렬화·재생 후 2턴의 관측과 저장이 연속 실행과 일치했다.|Verified · rust.log, a60-pile|
|02 동명·감정|Classic 80×24에 +0·+3을 표시하고 2번으로 +3을 획득했다. 어댑터에서 순서를 교체하고 양쪽 ID를 확인했다. Desktop에서 취소 후 +3 클릭 시 +0만 남았다. 미감정 보너스는 숨기고 확인한 uses 0과 부식 1은 표시했다.|Verified · audit61_floor_facts, a61-swords, v04_p5|
|03 긴 목록|돌 36개 뒤의 단검을 Classic 4페이지 7번 및 클릭으로 선택했다. Desktop은 지도 호버 후 발밑 목록을 열어 취소하고 검색·Enter로 단검만 획득했다. 돌 36개가 남았다.|Verified · pile-after.json, web.log|
|04 용기·묶음|같은 이름의 용기와 묶음 수량을 구별했다. 바닥 자루에서 돌 2개를 꺼내자 120→140, 나머지 두 묶음은 각각 1개였다. 소지 자루에서 기존 d에 식량 2개를 합칠 때는 175→175, 이력은 x2와 +0 wt였다.|Verified · bags-after.json, limits.log|
|05 52칸|바닥·용기 식량 2개를 기존 1개에 합치면 52칸, 총 3개, 167→207, 1턴이다. 숨은 저주로 합칠 수 없으면 0턴·RNG 0·저장 불변이었다. 별도 유료 두루마리 4개와 같은 종류의 미결제 묶음도 합산되지 않았다.|Verified · rust.log, limits.log|
|06 외상과 일반 구매|미결제 두루마리 2개 × 80g. 채무 0→160→반환 0→재획득 160→결제 0, 금화 500→340. 기존 식량 구매 2회와 물약 구매의 획득량 기록도 통과했다.|Verified · gp4-shop-recovery, audit61_buy, a61-shop|
|07 복구·재개|N 과적·해소·재이동과 F 상점 시나리오를 구분했다. 이동 차단 중 추가 진행이 없고 짐 감소 뒤 이동, 다음 Wait까지 양 방향 저장 일치.|Verified · overload_and_recovery, a60-overload, transfer.log|

### A61-IMP-01 재감사와 GP-4 독립 대조

[발밑 회귀](../../tests/audit60_remediation.rs#L474)와 [실창 회귀](../../apps/aihack-desktop/tests/audit60.mjs#L299)가 공개 수치와 실제 선택을 함께 검증했다. A60-IMP-03에 연결된 이 지적을 종결한다. 감사 61 전체의 일괄 종결은 GP-5 통합 판정에 남긴다.

- **이전판 대조** · GP-3 감사 시점의 Desktop 1301b0bed738bc0b를 보존본에서 해시 확인 후 실행했다. 동일 bags.json에서 이전판 명령 세 행은 전부 `Take rock from sack · BUC?`였다. 현재판은 Cursed #1, Blessed #2, Blessed #2의 x2를 구별했다. BUC?는 돌의 미확인 상태다. previous.log와 current.log 참조.
- **순번 재배정** · 별도 F에서 돌 → 외형이 같은 자루 두 개를 놓았다. Classic 60×24와 80×24의 C 목록은 [1]과 [2]에 floor #2와 #3을 표시했다. 앞의 돌을 집자 두 자루가 #1·#2로 바뀌었다. 이전 ID는 거절됐다. 새 #2를 Desktop에서 상태 역정렬·검색 후 Enter로 선택하자 g에 Blessed 돌 3개가 들어오고 #1의 Cursed 돌 3개는 그대로였다. extra.log, short.txt, ui.log 참조.

### A68-IMP-01 · 마법 가방의 한도 직전 후보와 엔진 결과 차이

**Pass 1 · IMP-001 · Minor · Needs Fix · Known Issue · 담당 Coder**

- **조건** · F 시드 42 기사, Main 1 (8,4). 바닥 마법 가방의 용량은 400, 넣을 f 마법 가방 자체는 15, 돌 한 개는 10이다. 돌 38개와 39개만 바꾼다. Classic C → 2와 실제 Desktop의 ? 검색·f 행, GameSession 직접 제출을 대조했다.
- **기대** · 용량보다 먼저 처리하는 중첩 효과를 공개 후보에서도 일관되게 취급하거나, 자체 무게가 초과할 때 적용할 명시적 UI 제한을 정의한다.
- **실제** · 380+15에서는 양 UI에 후보가 있고 선택하면 1턴·9 피해의 중첩 효과가 발생했다. 390+15에서는 두 UI 모두 후보가 없었다. 같은 조건의 엔진 직접 제출은 승인되고 동일 효과를 냈다. 39개 상태에서 일반 빈 자루는 엔진도 용량 초과로 거절했다. 이전 Desktop도 39개에서는 후보가 없었다.
- **원인** · [후보 계산](../../crates/aihack-runtime/src/observation.rs#L1264)은 마법 가방에 넣을 때 원본의 내용물 무게를 생략하지만 자체 무게로 최종 한도 검사를 한다. [실행부](../../crates/aihack-runtime/src/systems/containers.rs#L254)는 중첩 효과를 먼저 처리하며 일반 용량 검사는 그 뒤에 있다.
- **영향과 등급** · 특정 중첩 시도를 화면에서 선택하지 못한다. 이 조건에서 두 UI가 다른 대상을 고르거나 임의로 턴을 쓰지 않았다. 정상 수납의 유실·복제, 숨은 값 노출, 손상 저장도 관측되지 않았다. 기존 동작의 제한된 후보 차이로 판정하여 GP-4 차단 사유로 올리지 않았다.
- **시정 방향** · 다음 용기 후보 정비 시 원본 자체 또는 그 안에 마법 가방이 있을 가능성을 공개 정보만으로 판단하고, 용량 검사보다 먼저 발생할 수 있는 효과를 처리하는 기준을 문서화한다. 실제 내부를 재귀 탐색해 노출 여부를 정하지 않는다. 기존 캠페인 규칙과 저장은 유지한다.
- **재검증** · 38/39 각각에서 직접 마법 가방, 빈 일반 자루, 안쪽이 공개되지 않은 자루의 쌍을 확인한다. 공개 응답 동등성, 선택 유무와 실행 결과, 취소·저장 복원까지 대조한다. 근거는 check.rs, limits.rs, C2-38.txt, C2-39.txt, extra.log, limits.log, ui.log, capacity-38.png와 capacity-39.png다.

## 4. Pass 2 · 엔지니어링 품질과 저장 교환

[GP-4 Rust 회귀](../../tests/v04_p4/gp4.rs), [실창 회귀](../../apps/aihack-desktop/tests/gp4.mjs) 및 별도 표본을 대조했다. 새로 생성한 GP-4 저장 9개가 run1과 바이트 일치했고 입력 세 개는 저장소 gzip 해제 결과와 같았다. 기존 GP-3 대표 행동 저장 9개도 감사 67 기준과 일치했다.

실제 Classic ConPTY와 Desktop WebView2를 번갈아 실행해 같은 슬롯을 인계했다. CDC와 DCD에서 아래 세 저장 각각이 엔진 대조군과 일치했다. F 시드 42 기사, Mines 1 (35,3)이다.

|저장 시점|턴 / RNG|무게 / 한도|금화 / 채무|SHA-256 앞 16자|
|---|---|---|---|---|
|외상 획득과 서쪽 이동 차단|1 / 2|150 / 140|500 / 160|9f91020892b19922|
|반환·재습득·결제·물약 소비 후 서쪽 이동|6 / 13|130 / 140|340 / 0|0088a57e34579719|
|재개 후 다음 Wait|7 / 15|130 / 140|340 / 0|f9141a6572c8210a|

호환 검사에서 일반 Pickup과 추가 PickupItem의 재생은 헤드리스 라이브러리로 실행했다. 이번 감사에서 헤드리스 EXE의 해당 두 명령을 별도 CLI로 재생하지는 않았다. 감사용 check.rs 초안에 GameClient 가져오기가 빠져 첫 컴파일이 실패했다. 감사 폴더의 탐침만 수정해 재실행했다. 60×18은 최소 크기 미달 안내를 확인하고 실제 짧은 화면 판정에는 60×24를 사용했다.

## 5. Pass 3 · 공개 정보·저장 경계

**Verified · 이 범위의 신규 노출 없음.** [후보 투영](../../crates/aihack-runtime/src/adapter/view.rs#L754)에서 꺼내기 ID는 용기와 자식의 쌍에 연결된다. floor #N은 현재 보이는 순번이다. [세션 경계](../../crates/aihack-runtime/src/adapter/protocol.rs#L177)의 이전 선택·중복 거절 회귀를 유지했다.

- 바닥 자루의 안쪽 자루에 숨은 돌 1개와 17개를 넣은 경우 공개 응답이 같았다. 실제 넣기는 각각 성공과 무변화 거절이었다. 공개된 직접 무게만으로 205가 되는 일반 자루는 한도 200에서 후보가 없었다.
- 추가 표본으로 같은 무게의 안쪽 일반 자루와 마법 가방을 바꿨다. 38개와 39개 조건 각각에서 직렬화된 전체 공개 응답이 쌍별로 일치했다. 실행 전에는 두 종류를 구분할 수 없었다. 직접 제출 시 일반 자루는 거절·0턴·RNG 0, 숨은 마법 가방은 승인·1턴·RNG 3이었다. A68-IMP-01을 수정할 때 이 대조를 유지한다.

## 6. 교차 판단

숨은 내용으로 선택지를 바꾸면 실행 가능 여부 자체가 정보가 된다. A68-IMP-01의 후보 보완과 비공개 내용 보호를 함께 검증해야 한다. 현재 두 화면의 명시 선택 결과나 저장 계약 사이에 차단 충돌은 없다.

## 7. PASS 이전 조치

Critical·Major 미결 0건이다. A68-IMP-01은 이 보고서의 Known Issue로 분리한다. 코더는 다음 용기 관련 변경 시 §3의 조건으로 재검증한다.

## 8. 수용 위험과 한계

별도로 승인된 Accepted Risk는 없다. 기존 GP-1~3 판정은 유지한다. GP-5 통합 시 감사 61의 기도·복합 상태 지적을 별도로 대조한다.

## 9. 명세 확인

이번 단계 판정을 보류할 명세 공백은 없다. A68-IMP-01의 UI 제한을 유지하려면 그 근거와 사용자에게 보이는 범위를 명시한다. 중첩 효과의 순서 변경은 이번 권고에 포함하지 않는다.

## 10. 검증 명령과 보존 자료

- `target/v04/gameplay/GP-4/audit68/`에 신규 결과를 분리했다. [GP-4 실행 환경](../gameplay/GP-4.md#L67)과 동일한 Cargo 옵션으로 루트 15개 대상 170건, Classic ma2_play·tui_contract 45건, WebView2 11건이 통과했다. 자식 검사 중복, 별도 감사 탐침 및 양방향 교환은 이 수치에서 제외했다. git diff --check 통과. Git의 줄바꿈 예고와 감사 탐침의 미사용 import 경고가 있었다.
- commands.txt는 루트에서 각각 수행한 명령 기록이다. 새 출력 폴더와 배치명으로 재현한다. rust.log, tui.log, web.log, transfer.log, verify.log에 판정 자료를 남겼다. 검증한 run1/transfer.mjs를 같은 깊이로 복사해 새 final-pairs로 실행했다.
- check.ps1 및 limits.ps1은 현 테스트 라이브러리에 감사 전용 Rust 탐침을 연결한다. ui.mjs, compare.mjs는 동일 표본으로 실제 Desktop을 제어한다. 이전판은 run1/before.zip에서 감사 67 해시를 대조했다. 화면은 `target/v04/P8/webview/gp4-audit68*`에 있다. verify.py로 이전·현재 입력과 결과를 다시 비교했다.
- 로컬 보존본 `.antigravity/archive/20261215-eec04391f8bb-GP4-Audit68/evidence.zip` 110개 항목을 파일과 대조했다. SHA-256은 `1f0c5ad8968d76176e2e78286b178616dba265668614fc3dcd2d19aa7a0f93aa`다.

## 11. 최종 판정

**GP-4 PASS.** A61-IMP-01을 종결하고 [GP-5 기도와 상태 이상](../GAMEPLAY_REWORK_ROADMAP.md#L93)에 진입할 수 있다. A68-IMP-01은 비차단으로 추적한다. 릴리즈 승인은 별도다.

## 12. Coder Handoff

~~~text
docs/audit/audit_report_68.md를 현행 명세와 실제 코드에 대조하세요. GP-4 PASS와 A61-IMP-01 종결을 로드맵에 반영하고 A68-IMP-01은 다음 용기 정비 시 검증할 비차단 Known Issue로 남기세요.
docs/CODER_HANDOFF_GAMEPLAY_REWORK.md에 따라 GP-5만 진행하세요. 먼저 docs/gameplay/GP-5.md에 기도·상태 효과의 조건, 지속·해제, 위험, 실제 결과와 표시 우선순위를 기록하세요.
A61-IMP-02·03 및 37→57→58턴 과적·기도 경로를 대조하고 누락은 실패 회귀로 먼저 고정하세요. GP-1~5 통합 검증과 저장 호환 결과를 남기고 독립 감사를 요청하세요. GP-6는 보류합니다.
~~~
