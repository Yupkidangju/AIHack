# AIHack 감사 67 · GP-3 명령 선택 재감사 #1

2026-12-15 13:33 KST · Windows x64 · **GP-3 PASS · GP-4 진입 가능**

[감사 66](audit_report_66.md)의 두 결함을 이전 실행 파일에서 재현하고 같은 입력을 시정본에 보냈다. Classic은 열쇠를 클릭한 뒤 대상을 기다렸고, Desktop은 창 축소로 호출 행이 숨겨졌을 때 보이는 조작 위치에 초점을 복원했다. 새 차단 항목은 발견하지 못했다.

|원래 ID|심각도·상태|종결 근거|
|---|---|---|
|A66-IMP-01 · Re-audit #1|Major · Verified|옆 패널을 거친 점·동쪽 결과가 감사 66의 직접 키 대조 저장과 일치했다. Esc와 5 후 Esc는 무입력 저장과 같았다.|
|A66-DBG-01 · Re-audit #1|Minor · Verified|같은 폭에서 n 행, 축소 시 지도, 지도까지 가려지면 활성 Character 탭으로 돌아왔다. 취소와 반복은 미제출이었다.|

## 1. 범위와 독립성

이번 세션은 최초 GP-3 구현에 참여했다. 감사 66 이후의 시정본은 이 감사에서 작성하거나 변경하지 않았다. 별도 인적 검토와 구별해, 새 출력 폴더에서 이전·현재 바이너리 비교, 원래 감사 탐침 재실행, 저장·초점 독립 판정을 수행했다. 변경한 프로젝트 문서는 이 보고서 하나다.

- [AGENTS.md](../../AGENTS.md), [감사 표준](../../AI_AUDIT_DOC_STANDARD.md) §3.1·9·16, [명세](../../spec.md#L17), [설계](../../designs.md#L15), [ADR-0048](../../DESIGN_DECISIONS.md), [로드맵](../GAMEPLAY_REWORK_ROADMAP.md#L73), [코더 인계서](../CODER_HANDOFF_GAMEPLAY_REWORK.md), [시정 기록](../gameplay/GP-3.md#L223)과 구현 요약·변경 이력 및 실제 변경분을 대조했다.
- HEAD `eec04391f8bb0f8bc621acfed170a744b46eb6be` 위 미커밋 작업본 70개. fix66/inputs.json 80개, 시정 ZIP 81개 항목, 감사 66 ZIP 50개 항목의 해시가 현 파일과 일치했다. 최초 GP-3 보존 ZIP의 SHA-256과 옛 실행 파일의 감사 66 해시도 확인했다.
- 비교한 릴리즈 실행 파일의 SHA-256 앞 16자리는 Classic `1170dbb59bedbb47` → `ef5791708fd46b24`, Desktop `7687947e6683dd24` → `1301b0bed738bc0b`다. 감사 66 기준에서 실행 관련 제품 변경은 두 UI의 다섯 파일에 한정됐다.

## 2. 제외 범위

44개 명령의 모든 조합·직업·해상도를 다시 실행하지 않았다. 이번 범위는 두 원래 실패와 인접 입력, GP-1·2 회귀 및 저장 경계다. GP-4 이후 기능, 전체 워크스페이스, 전체 E2E, 설치·게시와 전 제품 보안 감사는 제외했다. 사용자 결정대로 실물 101/103키와 NumLock은 미실시·비차단이다.

## 3. Pass 1 · A66-IMP-01 재검증

[공통 선택 함수](../../apps/aihack-tui/src/tui/play_menu.rs#L200)는 선택한 개체와 일치하는 공개 Apply 후보만 확인한다. 방향이 하나라도 있으면 선택 상태로 들어가며 현재 위치 단독일 때만 즉시 실행한다. [옆 패널](../../apps/aihack-tui/src/tui/input.rs#L166), 직접 a와 i의 개별 행, [문자 처리](../../apps/aihack-tui/src/tui/mod.rs#L850)가 이 판단을 사용한다. 복원된 가방 질문은 원래 질문의 명령 분기를 먼저 사용한다.

감사 66의 통제 저장 F를 복사했다. 시드 42 Mage, Main 1 (13,5), 동쪽 닫힌 문, 가방에 n 열쇠와 o 상자가 있는 상태다. 실제 Classic 실행 파일과 140×60 ConPTY에서 지도 호버 없이 1기준 99열 31행을 눌렀다. 아래 @는 좌클릭과 해제, ^는 Esc, S는 빠른 저장이다.

|입력|기대와 실측|턴 / RNG 추출 수|저장 SHA-256 앞 16자|
|---|---|---|---|
|이전 @lS|동쪽을 의도해도 클릭 시 상자부터 잠김. 실패 재현|1 / 1|7df56e370ed83e2f|
|시정 @lS|방향 선택 후 동쪽 문 잠금|1 / 1|6dc2404bf15d4b5d|
|시정 @.S|현재 위치 선택 후 상자 잠금|1 / 1|7df56e370ed83e2f|
|시정 @^S 및 @5^S|취소. 5로 확정되지 않고 원본 상태 유지|0 / 0|8719869fe8ef57d5|
|시정 S|무입력 저장 대조군|0 / 0|8719869fe8ef57d5|

- 시정본의 클릭 4건 모두 ANSI에 Choose direction, Here (chest / lock), East가 함께 있었다. 이전 @lS에는 이 단계가 없었다. 두 명시 선택은 각각 원래 직접 키 저장 전체와 일치했고 취소는 S와 바이트 일치, 입력 JSON과 내용 일치했다.
- 감사 66의 check.rs를 현 라이브러리에 다시 연결해 클릭 직후 ChooseItem, 턴 0을 확인했다. (8,4)에서 현재 위치만 가능한 경우 키·클릭 모두 1회 실행했다. [추가 회귀](../../tests/v04_p4/gp3.rs#L191)는 별도 기사의 방향 전용 열쇠가 한 방향이어도 선택을 기다리고, 후보가 없으면 Inspect에 초점만 주며, 감정 두루마리는 대상 선택을 유지함을 확인했다.
- **판정** · 원래 잘못된 실행과 비용 차이가 해소됐다. 엔진의 None 의미 및 저장 규칙을 변경할 필요가 없다.

## 4. Pass 2 · A66-DBG-01 재검증

[Modal 종료](../../apps/aihack-desktop/src/Panels.tsx#L31)는 호출 요소에 초점을 실제로 줄 수 있는지 확인한 다음 보이는 지도와 활성 화면 탭 순으로 복귀한다. [입력 처리](../../apps/aihack-desktop/src/main.tsx)도 같은 지도 가시성 검사를 사용한다. [좁은 화면 규칙](../../apps/aihack-desktop/src/style.css#L913)상 숨은 버튼도 연결된 상태일 수 있다.

감사 66의 WebView2 탐침으로 n 행 → a → 방향 모달 → 축소 → Esc를 비교했다. 같은 1200→800에서 이전 실행 파일은 BODY였고 시정본은 Dungeon map이었다. 두 프레임 뒤 관찰했으며 취소 전후 전체 game_view는 같았다.

|시정본 [실창 회귀](../../apps/aihack-desktop/tests/gp3-boundaries.mjs#L147)|실제 결과|
|---|---|
|1200px 유지, Esc·Dismiss|원래 n 버튼|
|1024→1023, 1200→800, 각각 Esc·Dismiss|보이는 CANVAS|
|활성 Character 상태로 축소해 호출 행·지도 모두 숨김, Esc|Character 버튼|
|선택 중 시작한 Numpad5 반복, 숨김 중 대기, Map 복귀 후 새 누름|반복·숨김 미제출, 새 누름만 1턴·요청 1회 증가|

일반 창 축소로 지도가 숨겨진 동안 BODY가 찍히는 GP-1 로그는 모달 취소 직후의 복귀 검사와 상태가 다르다. 이 경우도 기존 반복으로 턴을 소비하지 않았다. **원래 결함은 종결한다.**

## 5. Pass 3 · 공개 정보와 세션 경계

- [관측 후보](../../crates/aihack-runtime/src/observation.rs), [공개 투영](../../crates/aihack-runtime/src/adapter/view.rs), [세션 검증](../../crates/aihack-runtime/src/adapter/protocol.rs)과 [Desktop 선택](../../apps/aihack-desktop/src/selection.ts)을 대조했다. 시정에서 숨은 상태 조회나 클라이언트 발행 명령을 추가하지 않았다.
- 두루마리·소원 완드의 종류 지식만 제거했을 때 지정 감정과 소원은 각각 7→0, 8→0개였다. 미확인 i는 DURAL FEN으로 읽고 p는 bone wand의 8방향만 보였다. 원래 표본에서 명시 선택이 복원됐다.
- 이전 세션·이전 리비전의 선택 ID와 중복 요청, 복원 질문 취소 및 숨은 문·미관측 생물 회귀가 통과했다. 시정 범위에서 새 공개 정보 누출이나 중복 실행은 발견하지 못했다.

## 6. 교차 판정

단독 후보 즉시 실행과 방향 후보의 명시 선택이 구분됐다. Desktop의 보이는 호출 위치 우선 복귀와 숨겨진 지도에서의 입력 억제도 함께 유지됐다. 판정 충돌이 없다.

## 7. PASS 이전 조치

두 지적 외에 교정이 필요한 신규 사항은 발견하지 못했다. 이번 재감사 범위의 미결 차단 항목은 0건이다.

## 8. 수용 위험과 한계

새 Accepted Risk 없음. 실제 키보드 유보는 계속 별도 추적한다. GP-1 [감사 63](audit_report_63.md)과 GP-2 [감사 65](audit_report_65.md)의 종결 판정을 유지한다.

## 9. 명세 확인

Needs Spec Clarification 없음. 적용한 기준은 필수 대상 확정 전 미제출, 취소 시 실제 초점 복귀와 상태 보존이다.

## 10. 검증 기록과 재감사 조건

|수행|결과|근거|
|---|---|---|
|Rust 루트 12개 대상|142건 통과. GP-1 8, GP-2 25, P4 28 포함|rust.log|
|Classic ma2_play 및 tui_contract|24 + 21건 통과|tui.log|
|Desktop WebView2|Node 집계 21건 통과. 부모 검사 포함|web.log|
|대표 행동별 저장|감정·침지·소원·시전·각인·도구·투척·완드·갑옷 해제 9개 일치|pairs, verified.log|
|P9 실제 저장 교환|Classic → Desktop → Classic, 역순 각각 9개 체크포인트 및 재개 후 Wait까지 전체 바이트 일치|control.log, exchange.log, exchange/|
|증거·문서 점검|입력 불변, git diff --check 성공. Git 줄바꿈 예고와 감사 66 탐침의 미사용 import 경고가 있었다.|baseline.json, diff.log, compile.log|

- 감사 자료는 `target/v04/gameplay/GP-3/audit67/`에 있다. commands.txt는 루트에서 각각 실행한 명령 기록이다. 재현 시 새 출력 경로와 별도 배치명을 쓰고, 이미 실행된 증거를 덮어쓰지 않는다. 잠금 검사의 자식 출력과 P9 표본 생성을 위한 재실행은 중복 합산하지 않았다.
- 감사 66의 pty2.exe와 동일한 pairs/gp3.json을 사용했다. pty-old는 최초 GP-3 ZIP에서 해시를 확인한 이전 바이너리의 @lS 실행이다. 나머지 다섯 폴더는 시정본이다. [기존 절차](audit_report_66.md#L88)에 따라 check.ps1의 출력 폴더만 바꾸고 check.rs를 다시 컴파일했다. probe.mjs 및 probe-old.mjs는 동일 입력을 격리된 WebView2 프로필에서 비교했다. old.log와 independent.log를 참조한다.
- `python target/v04/gameplay/GP-3/audit67/verify.py`가 코드 0으로 종료했다. 원래 결함이 재현되는 이전 대조군, 선택 전 메뉴 표시와 취소 후 불변성, 명시 선택별 저장, 실제 활성 요소, P9와 입력 해시를 검사한다. P9는 journey만 실창 재실행했다. 손상·구형 저장 전체 실창 교환은 반복하지 않았고 기존 save_load·save_validation·P9 제어 검사를 실행했다.
- 로컬 보존본 `.antigravity/archive/20261215-eec04391f8bb-GP3-Audit67/evidence.zip`의 139개 항목을 원본과 대조했다. SHA-256은 `f24c17672fe999a6c6b76a5b20238906c1b62495811754ae019f5ccb649d3685`다.
- GP-4에서 현재 후보 구성·목록 정렬·모달 복귀를 바꾸면 이 두 입력을 연관 회귀로 유지한다. 실제 대상·턴·초점 차이가 새로 확인되면 해당 ID와 관련된 경로를 재점검한다.

## 11. 최종 판정

**GP-3 PASS.** A66-IMP-01과 A66-DBG-01을 종결한다. [GP-4 발밑 선택과 루팅](../GAMEPLAY_REWORK_ROADMAP.md#L83)에 진입할 수 있다. 이번 감사에서는 GP-4를 구현하거나 릴리즈를 승인하지 않았다.

## 12. Coder Handoff

~~~text
docs/audit/audit_report_67.md를 현행 명세와 실제 코드에 대조하고 GP-3 PASS 및 A66-IMP-01·A66-DBG-01 종결을 docs/GAMEPLAY_REWORK_ROADMAP.md에 반영하세요.
docs/CODER_HANDOFF_GAMEPLAY_REWORK.md에 따라 GP-4만 진행하세요. 먼저 docs/gameplay/GP-4.md에 발밑·용기·상점의 선택 경로와 소유·수량·무게·채무 검증 기준을 기록하세요.
A61-IMP-01과 연결해 동명 물건, 긴 목록, 합산, 과적 해소 및 저장 재개를 확인하세요. 누락은 실패 회귀를 먼저 확보하고 시정한 후 GP-1~3 통과 근거와 검증 결과를 남겨 독립 감사를 요청하세요.
~~~
