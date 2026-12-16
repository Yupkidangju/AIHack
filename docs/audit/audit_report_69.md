# AIHack 감사 69 · GP-5 기도와 상태 이상

2026-12-15 15:04 KST · Windows x64 · **GP-5 HOLD · GP-6 진입 보류**

Desktop의 긴 상태 목록에 초점을 둔 채 오른쪽 화살표를 누르면 목록이 스크롤되지 않고 이동 명령이 실행됐다. 640×480 실창에서 한 턴이 지나고 중독으로 HP가 8에서 7로 줄었다. Tab과 클릭으로 각각 재현했다. 이 문제가 단계 통과를 차단한다.

|ID|심각도·상태|판정 근거|
|---|---|---|
|A69-DBG-01|Major · Needs Fix|상태 목록의 가로 탐색 키가 지도 입력으로 전달된다.|
|A69-IMP-01|Minor · Needs Fix|상태 7개 동시 만료 시 Desktop 기본 메시지에 기도 결과 대신 만료 문구만 남는다. M 이력과 저장에는 결과가 남아 있다.|
|A61-IMP-02 · Re-audit #1|Major · Verified|57턴 Classic 기본 화면에서 과적과 신벌 위험 80을 동시에 확인했다.|
|A61-IMP-03 · Re-audit #1|Minor · Verified|일반 첫 기도에서 두 UI 모두 실제 운 +1을 표시하고 동일하게 저장했다. 상한·신벌·이전 이력도 대조했다.|

## 1. 감사 범위와 기준

- [프로젝트 규칙](../../AGENTS.md), [감사 표준](../../AI_AUDIT_DOC_STANDARD.md) §3.1·6~9·16, [명세](../../spec.md#L20), [화면 설계](../../designs.md#L11), [ADR-0048](../../DESIGN_DECISIONS.md#L9), [로드맵](../GAMEPLAY_REWORK_ROADMAP.md#L93), [인계서](../CODER_HANDOFF_GAMEPLAY_REWORK.md), [GP-5 상태표와 결과](../gameplay/GP-5.md), [감사 61](audit_report_61.md#L35) 및 [시정 기록](audit_report_61_remediation.md)을 기준으로 삼았다.
- HEAD `eec04391f8bb0f8bc621acfed170a744b46eb6be` 위 미커밋 작업본 84개로 시작했다. GP-5 run1/inputs.json 141개와 GP5 ZIP 142개 항목, [감사 68](audit_report_68.md) ZIP 110개 항목을 현 파일과 비교해 불일치 0건을 확인했다. 최종 실행 파일은 run1/exe-final.csv가 기준이다. SHA-256 앞 16자리는 Classic `d87ea643ea7b520a`, Desktop `fdb953175a8f9f10`, Headless `d324714388b0fd52`다.
- 새 감사 폴더에서 실제 실행 파일, 테스트, UI 입력, 저장과 공개 응답을 대조했다. 원래 구현·테스트·설정·로드맵과 과거 감사는 수정하지 않았다. N은 실제 진행 또는 그 저장의 재개, F는 저장 검증을 통과한 통제 조건이다.

## 2. 제외 범위

GP-6 직업·이름 설계와 GP-7 범위, 모든 상태·직업·장비의 전수 조합, 배포·설치 및 전체 보안 감사는 제외했다. 실물 101/103키와 NumLock 전환은 사용자 결정대로 미실시·비차단이다. 아래 화살표 결함은 실제 WebView2의 자동 입력에서 확인했다.

## 3. Pass 1 · 구현 적합성

### A61-IMP-02 · 과적 중 위험 경고 종결

감사 60의 시드 42 기사 37턴 원본 loot-save.json을 격리 슬롯에 복사했다. 80×24 ConPTY에서 p, 즉시 p 재시도, 점 19회, S, p, S, M, Esc를 실행했다. 60×24·80×24·136×42 프레임, Desktop 640×480과 세션 대조군도 확인했다.

|N 경계|관찰한 결과|
|---|---|
|37→38턴|160/140에서 기도 후 운 0→1, 명령 대기 19·신앙 대기 99. 재시도는 추가 턴·요청 없음|
|57턴|HP 27, 운 1, 명령 대기 0·신앙 대기 80, 분노 0, RNG 추출 57. 세 크기의 Classic 화면과 Desktop에 과적과 ready·wrath risk 80이 공존|
|58턴|신벌 7 피해, HP 20, 운 0, 분노 1, 대기 19·179, RNG 추출 60. 이력에 luck -1 및 7 damage 보존|

[기도 안내](../../crates/aihack-runtime/src/adapter/advice.rs#L74), [Classic 배치](../../apps/aihack-tui/src/tui/mod.rs#L1742), [기존 재현](../../tests/audit60_remediation.rs#L324)과 일치했다. 실제 저장은 감사 61의 57·58턴 월드·원시 사건·턴·RNG와 일치했다. 근거는 focus.log, t57-*.txt, t58-*.txt, final-heavy/heavy.ansi, ready.png와 cross.log다.

### A61-IMP-03 · 첫 기도의 효과 종결

새 기사로 Classic ? → p와 Desktop ? → pray 검색 → 클릭을 별도로 실행했다. 양쪽 기본 메시지와 이력에서 luck +1을 확인했다. 첫 저장 전체 해시가 같았다(`2c46c3f9ea60dafc`). [운 변화 기록](../../crates/aihack-runtime/src/session.rs#L1096)은 몬스터 행동 전의 차이를 사용한다. 상한에서는 unchanged, V1 운 8은 3이 되고, 주석이 없는 과거 저장에는 변화량을 지어내지 않았다. p 기도와 Shift+P 장신구 착용은 실제 a60-pray 및 discovery에서 분리됐다. 근거는 first-pty/first.ansi, first.log, first-prayer.png, focus.log와 web.log다.

### A69-IMP-01 · 동시 만료 시 기본 메시지에서 신벌과 운 변화 누락

**Minor · Needs Fix · Coder · IMP-001**

- **기준** · [GP-5](../gameplay/GP-5.md)는 기도 직후의 실제 효과를 다중 만료보다 우선 보존한다. 사용자가 p 직후 행동 결과를 확인할 수 있어야 한다.
- **재현** · F burst.json, 기사 시드 42, HP 28, 신앙 대기 80. 실명·혼란·기절·환각·가속·부양·투명 잔량 각 1에서 p를 누른다. Desktop 기본 메시지와 M을 차례로 확인한다.
- **실제** · HP 28→21, 운 −1. [공통 기록](../../crates/aihack-runtime/src/session.rs#L569)은 상한 8개 안에 기도와 신벌을 보존했고 Classic 60열에도 7 피해가 보였다. Desktop의 [메시지 출력](../../apps/aihack-desktop/src/main.tsx#L956)은 턴 표지를 제거한 뒤 마지막 5개만 남겨 만료 문구 5개로 채웠다. 스크롤해도 해당 피드에는 결과가 없었다. M에서는 확인됐다.
- **영향과 등급** · 좁은 Map에서는 캐릭터 패널도 숨겨져 피해 원인을 바로 확인하기 어렵다. 공개 기록·저장과 M에는 결과가 보존돼 단독 차단 항목으로 분류하지 않았다. 일반 첫 기도 결함과 구분한다.
- **수정 방향** · 기도 직후 결과의 우선순위를 기본 표시까지 유지한다. 전체 공개 이력을 그대로 제공하고 중요한 행을 보이게 하거나 구조화된 사건 우선순위를 이용한다. 문구를 해석해 결과를 다시 계산하지 않는다. 원시 사건·저장·턴은 유지한다.
- **재감사** · burst.json과 정상 기도, 운 상한, 저체력 대조에서 실제 보이는 기본 피드와 M의 피해·운 변화를 비교한다. 같은 턴의 다른 중요 사건도 유지한다. 근거는 adjacent/burst-pray.txt, burst-after-60.txt, burst-pray.png, burst-history.png다.

## 4. Pass 2 · 디버그와 엔지니어링 품질

### A69-DBG-01 · 상태 목록을 가로 탐색할 때 이동 명령 실행

**Major · Needs Fix · Coder · DBG-002 / TEST-001**

- **기준** · [설계](../../designs.md#L11)의 긴 상태 목록 가로 탐색, [GP-1·3의 입력 구분](../../designs.md#L64), [GP-5 상태 표시](../gameplay/GP-5.md). 상태를 조회하는 동안 턴과 캐릭터 위치가 바뀌지 않아야 한다.
- **재현** · 640×480 실창에서 감사 표본 long.json을 불러온다. Map에서 Tab으로 Current conditions에 초점을 옮기고 오른쪽 화살표를 한 번 누른다. 같은 저장으로 상태 행을 클릭해 초점을 준 뒤 반복한다. 자동 입력은 실제 키 이벤트로 전달했다.
- **기대** · 목록의 가려진 오른쪽 내용을 키보드로 읽을 수 있고 게임 요청·리비전·턴·위치·HP가 유지된다.
- **실제** · 두 방식 모두 초점이 Current conditions에 머문 채 폭 618px, 내용 918px, scrollLeft 0→0이었다. 요청 번호 1→2, 리비전 0→1, 턴 0→1, 위치 (8,4)→(9,3), HP 8→7, 독 12→11이었다. 이동 방향은 혼란에 의해 바뀌었고 HP는 독으로 줄었다. 별도 가로 휠 대조는 scrollLeft 0→48, 0턴이었다. 지도에 초점을 주고 방향을 입력하면 정상적으로 한 턴 이동했다.
- **원인** · [상태 행](../../apps/aihack-desktop/src/main.tsx#L946)은 tabIndex=0이고 [스타일](../../apps/aihack-desktop/src/style.css#L1054)은 가로 스크롤을 제공한다. [전역 키 처리](../../apps/aihack-desktop/src/main.tsx#L306)는 입력창과 선택 상자 등을 구분하지만 이 행의 방향키를 제외하지 않는다. [이동 분기](../../apps/aihack-desktop/src/main.tsx#L396)가 기본 스크롤을 취소하고 현재 이동 명령을 제출한다.
- **영향** · 상태 확인 중 실제로 한 턴을 잃고 적 반응이나 독 피해를 받을 수 있다. Ctrl·외부 도구나 물리 키보드 특성에 의존하지 않는다.
- **수정 방향** · 상태 행이 초점을 가진 동안 탐색 키를 해당 행에서 처리하고 지도 이동 분기로 전달하지 않는다. Esc·Tab 복귀와 누르고 있던 키의 반복 차단도 보존한다. 초점 가능성을 제거해 키보드 사용자의 접근을 막지 않는다.
- **재감사** · Tab·클릭 두 진입, 좌우 이동과 반복, Home·End 등 방향 별칭, 축소·확대와 Esc 복귀를 대조한다. 탐색 중 game_view 전체가 같고 좌우 끝 상태가 실제로 보여야 한다. 지도에서 새로 누른 방향만 한 번 실행돼야 한다. 근거는 ui.mjs, tab.mjs, ind-web.log, tab.log, adjacent/focused.txt·arrow.txt, tab-start.png·tab-after.png다.

### 기타 상태와 통합 결과

- F 분노 단독은 0턴 대기 안내 대신 분노를 표시했다. Main 3 동정렬 제단에서 HP 20·MP 1은 정상 기도 시 26·4, 운 +1이었다. 분노 1에서는 13·1, 운 −1이었다. 비정렬·미확인 제단은 기존 회귀로 대조했다.
- 마비 2·독 3·영양 50·혼란 4·과적·장검이 겹친 F에서 마비 중 p는 미제출이었다. 대기 3회 후 HP 28→25, 독 3→0, 마비 2→0, 혼란 4→1, 영양 50→47. 첫 대기에서 Classic 독 피해와 Desktop 저장이 대조군과 일치했다.
- 시간제 부양 2→1→0 동안 반지가 남으면 실제 부양과 equipped 표시가 유지됐다. 재로드 후에도 잘못된 착지 문구가 없었다. 가속·투명·안대·치료·짧은 효과 재발동과 허기 경계는 [GP-5 회귀](../../tests/gp5.rs)를 재실행했다.
- P6 승천 2,135턴·`8eb83194ee9e2b69`, 사망 692턴·`b5f96ddfe3d3e8e8` 유지. GP-3 표본·결과 10개와 GP-4 저장 9개가 직전 감사 대조군과 바이트 일치했다. [감사 68](audit_report_68.md)의 A68-IMP-01은 별도 비차단 Known Issue로 유지한다.

## 5. Pass 3 · 공개 정보와 저장 경계

[관측 계약](../../crates/aihack-ai-contract/src/observation.rs#L98), [관측 생성](../../crates/aihack-runtime/src/observation.rs#L281), [공통 HUD](../../crates/aihack-runtime/src/adapter/view.rs#L330), [사건 선별](../../crates/aihack-runtime/src/session.rs#L546), [저장 검증](../../crates/aihack-runtime/src/save.rs#L620)을 확인했다. 환각 잔량은 기본값 0이며 0일 때 직렬화에서 생략한다. 숨은 문·개체 및 잘못된 기도 주석 거절 회귀가 통과했다. 장비가 유지되는 만료 사건은 원시 로그와 공개 이력에서 구별했다. 확인 범위에 신규 보안 차단 항목은 없다.

## 6. 교차 판단

공통 기록의 보존과 기본 화면의 표시, 상태 목록의 초점과 실제 키 처리 결과가 각각 갈렸다. 게임 수치·RNG·저장 스키마를 바꾸지 않고 두 UI 경계를 시정할 수 있다.

## 7. PASS 이전 조치

A69-DBG-01을 시정하고 실제 키보드 탐색 경로에서 미제출을 증명한다. A69-IMP-01은 함께 시정하거나 근거·담당·재검토 조건을 명시해 Known Issue로 관리한다.

## 8. 수용 위험과 기존 판정

새 Accepted Risk는 없다. [감사 63](audit_report_63.md)·[65](audit_report_65.md)·[67](audit_report_67.md)·[68](audit_report_68.md)의 GP-1~4 통과를 유지한다. 기존 A61-IMP-01·A61-DBG-01과 이번 A61-IMP-02·03의 원래 재현 조건은 모두 해소됐다. A60-IMP-04의 기도 안내 연결 조건도 확인했다. 새로 추가된 상태 행은 별도로 추적한다.

## 9. 명세 확인

Needs Spec Clarification 없음. 키 배치의 구체적 선택은 코더가 정하되 탐색 자체의 무턴, 실제 효과의 접근성 및 기존 지도 입력은 유지한다.

## 10. 검증 자료와 재감사 방법

- 신규 자료는 `target/v04/gameplay/GP-5/audit69/`에 격리했다. 루트 Rust 211건(focus 24, integration 182, P6 5), TUI 45건, WebView2 8건이 통과했다. 잠금 자식 검사·탐침·교환은 중복 합산하지 않았다. 기존 회귀와 별도로 verify.py가 A69-IMP-01 한 경로, A69-DBG-01 두 진입점에서 코드 1을 반환했다. Git 공백 검사 통과, 줄바꿈 변경 예고가 있었다.
- commands.txt는 [GP-5 실행 환경](../gameplay/GP-5.md)을 적용한 루트 실행 기록이다. 새 빈 출력 폴더와 배치명을 사용한다. ind.ps1의 경로를 새 폴더에 맞추고 ind.rs를 현 라이브러리에 연결하면 통제 저장과 Classic 프레임이 생긴다. Desktop 대상 경로에서 ui.mjs, tab.mjs, first.mjs를 각각 실행한다. 수정 후에는 verify.py의 이전 실패 검출에 더해 §3·4의 긍정 조건을 확인한다.
- 실제 Classic 57턴 저장 → Desktop 불러오기·저장 → p·58턴 저장 → Classic M·재저장 결과가 연속 실행과 일치했다. SHA-256 앞 16자리는 57턴 `afd7448e14b090c3`, 58턴 `c9f991b7fea8c185`, 복합 위험 1턴 `6ab788f3be8893d7`이다. cross.log, verify.log와 final-heavy·final-danger 참조. P9 제어는 재실행했고 전체 P9 실창 교환과 전체 E2E는 코더의 동일 빌드 근거를 참고했다.
- 화면은 `target/v04/P8/webview/gp5-audit69*`에 있다. 로컬 보존본 `.antigravity/archive/20261215-eec04391f8bb-GP5-Audit69/evidence.zip` 156개 항목을 원본과 대조했다. SHA-256은 `d715cd8e7f36b78614933f08a352f9fb21adac71ffc606243669316c27d0b327`이다.

## 11. 최종 판정

**GP-5 HOLD.** 사용자 조회 중 의도하지 않은 이동과 턴 소모가 발생한다. 재감사 통과 전 GP-6은 보류한다. 릴리즈 판정은 이번 범위에 포함하지 않았다.

## 12. Coder Handoff

~~~text
docs/audit/audit_report_69.md를 spec.md, designs.md, ADR-0048, docs/gameplay/GP-5.md와 실제 코드에 대조하세요.
A69-DBG-01은 640×480에서 long.json을 열고 Tab·클릭으로 상태 행에 초점을 준 뒤 방향키가 턴을 소비하는 실패부터 고정하세요. 탐색·반복은 무턴, 지도 복귀 후 새 입력은 1회인지 검증하세요.
A69-IMP-01은 burst.json에서 기도 후 동시 만료 7개가 기본 메시지의 신벌 7 피해·운 −1을 밀어내는지 확인하고 기본 화면과 M을 함께 대조하세요.
A61-IMP-02·03 종결과 GP-1~4 통과 조건을 유지하세요. GP-5만 시정하고 회귀·교환·검증 증거를 남겨 재감사를 요청하세요. GP-6은 보류합니다.
~~~
