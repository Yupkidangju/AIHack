# AIHack 감사 63 · GP-1 입력 초점 재감사 #1

2026-12-14 22:08 KST · Windows x64 · **GP-1 PASS · GP-2 진입 가능**

[감사 62](audit_report_62.md)의 두 Major를 같은 화면 크기와 키 순서에서 다시 검증했다. 검색을 종료하면 지도에 초점이 돌아오고, 지도 숨김을 거친 키는 놓고 새로 누를 때까지 이동이나 대기를 실행하지 않았다. 추가로 비교한 차단 전후의 저장 파일도 동일했다. 신규 차단 사항은 없다.

|원래 ID|심각도·상태|판정 근거|
|---|---|---|
|A62-IMP-01 · Re-audit #1|Major · Verified|1024·1023·640px에서 검색어 보존, Esc 후 지도 초점, 새 l로 정확히 1턴 이동|
|A62-DBG-01 · Re-audit #1|Major · Verified|숨은 탭에서 최초·반복 입력 무효, 축소·재확대 후 이전 키 반복 무효, 새 누름과 정상 반복 유지|

## 1. 대상과 범위

- 기준은 `eec04391f8bb0f8bc621acfed170a744b46eb6be` 위 미커밋 작업본이다. 감사 시작 시 변경·미추적 입력 49개를 고정했다. Desktop release SHA-256은 `B9AE6337D8EFF892BAC810A5AEF4EE9B0B76A06CEFE98AB7E3D0138226D6F951`이다. 코더의 fix62/inputs.json 42개와 시정 보존 ZIP 42개 항목을 현재 파일과 대조했다.
- [프로젝트 규칙](../../AGENTS.md), [감사 표준](../../AI_AUDIT_DOC_STANDARD.md) §3.1·6·16, [GP-1 시정 기록](../gameplay/GP-1.md), [단계 기준](../GAMEPLAY_REWORK_ROADMAP.md#L61), [코더 인계서](../CODER_HANDOFF_GAMEPLAY_REWORK.md), [명세](../../spec.md#L13), [설계](../../designs.md#L72), 구현 요약·README·CHANGELOG를 확인했다. 변경된 [main.tsx](../../apps/aihack-desktop/src/main.tsx), [gp1.mjs](../../apps/aihack-desktop/tests/gp1.mjs)와 관련 CSS·키 입력·빌드 경로를 검토했다.

## 2. 제외 범위

감사 62와 비교해 이번 제품 변경은 Desktop 입력 처리에 한정됐다. GP-1 01~07의 엔진·Classic·저장 규칙과 이전 저장 5쌍은 감사 62의 Verified 판정을 유지한다. 전체 워크스페이스·전체 E2E·P9 교환·원격 CI·배포는 반복하지 않았다. 물리 101/103키와 NumLock 조합은 사용자 지시대로 미실시·비차단이다. 감사 61 시정본의 독립 종결과 GP-2 구현은 이번 범위 밖이다.

## 3. Pass 1 · A62-IMP-01 검색 종료와 복귀

**기존 실패** · 1023px 이하에서 Filter의 Esc가 숨은 canvas를 포커스하려 해 다음 l이 검색어에 붙었다.

**수정 대조** · [visibleMap](../../apps/aihack-desktop/src/main.tsx#L60)이 실제 레이아웃 유무를 확인한다. [returnToMap과 useLayoutEffect](../../apps/aihack-desktop/src/main.tsx#L100)는 지도가 보이면 바로 포커스하고, 숨겨졌으면 Map을 표시한 뒤 포커스한다. [입력란의 Esc](../../apps/aihack-desktop/src/main.tsx#L323)는 생성 폼과 게임 중 검색을 구분한다.

**실제 창 결과** · 각 폭에서 시드 42 기사, 0턴 (8,4), 동쪽 후보가 있는 상태로 시작했다. i → Filter 클릭 → sword 입력 → 실제 INPUT 초점 확인 → Esc → 새 l을 한 번 실행했다.

|CSS 화면|Esc 직후|새 l 직후|
|---|---|---|
|1024×600|Kit과 지도 동시 표시, Dungeon map 초점|sword 유지, (9,4) 1턴|
|1023×600|Map 전환, Dungeon map 초점|sword 유지, (9,4) 1턴|
|640×600|Map 전환, Dungeon map 초점|sword 유지, (9,4) 1턴|

세 폭 모두 Esc와 이전 방향키 반복까지는 리비전 0·다음 요청 1이었다. 새 l 뒤 리비전 1·다음 요청 2였다. 감사 62의 control.mjs는 수정 후 수동 복구가 필요 없는 경우를 구분하고, 성공 조건을 명시한 사본으로 실행했다. 생성·보호 슬롯 대화상자·조사·기록·복원 질문·문 개방 직후의 인접 검사도 통과했다. 근거는 `control.log`, `webview.log`, `result-1023.png`, `result-640.png`다. **추가 시정 없음.**

## 4. Pass 2 · A62-DBG-01 반복 입력 수명

**기존 실패** · Kit·Character에서 방향키가 턴을 소비했고, 창 축소로 지도가 사라져도 기존 누름이 이동으로 이어졌다.

**수정 대조** · [반복 자격 초기화](../../apps/aihack-desktop/src/main.tsx#L277)는 탭 변경과 창 크기 변경에 따른 지도 숨김을 처리한다. [방향·대기 분기](../../apps/aihack-desktop/src/main.tsx#L405)도 제출 전에 지도 표시 상태와 기존 누름을 확인한다. 재전송이나 추가 시간 지연에 의존하지 않는다.

|독립 대조|관측|
|---|---|
|800×600 Kit의 ArrowRight 및 Character의 Numpad2, 양 탭 Numpad5|최초 누름과 키를 놓지 않은 반복 모두 (8,4), 0턴·리비전 0·다음 요청 1 유지|
|숨은 탭에서 시작한 키를 Map으로 돌아와 반복|이전 키가 새 이동·대기 요청을 만들지 않았다. 전체 game_view 응답 동일|
|1100→800→1100, 왼쪽 키 유지|축소 전 (11,4) 5턴·리비전 5·다음 요청 6 유지. 키를 놓고 다시 누르자 (10,4) 6턴·리비전 6·다음 요청 7|
|숨은 동안 추가 키 이벤트 없이 재확대|대기 키의 이전 반복을 거절하고 1턴·다음 요청 2 유지|
|지도에서 정상 이동과 대기를 각각 최초·반복|오른쪽 두 번과 대기 두 번으로 (10,4) 4턴·다음 요청 5|

추가 탐침에서 지도에 실제 초점이 있던 상태로 축소해 BODY로 초점이 옮겨져도 왼쪽 반복은 6턴 그대로였다. 기존 `ownership.mjs`와 `esc.mjs`를 복사해 재현했다. 근거는 `ownership.log`, `esc.log`, `webview.log`, `shrink.png`다. **추가 시정 없음.**

## 5. Pass 3 · 세션·저장 보존

격리된 800×600 실제 창에서 1턴을 먼저 저장했다. Character의 대기, Kit의 이동, 각 키를 누른 채 Map 복귀 후 반복, 검색 중 왼쪽 키를 누르고 Esc 후 반복까지 검사했다. 원래 공개 응답과 다시 조회한 응답이 같았다. 재저장한 파일은 최초 저장과 **전체 바이트 일치**했다.

|시점|턴 / RNG 추출|저장 SHA-256 앞 16자리|
|---|---|---|
|차단 전|1 / 1|e6693ef90b49ac6c|
|차단·복귀 후|1 / 1|e6693ef90b49ac6c|
|새 이동 입력 후|2 / 2|0dd5994ad8a07447|

사용자 저장과 브라우저 프로필을 사용하지 않았다. 엔진의 정보 공개·권한 계약과 저장 형식은 이번 시정에서 변경되지 않았다. 근거는 `saved.mjs`, `saved.log`, `before.json`, `after.json`, `next.json`이다.

## 6~9. 충돌·필수 시정·수용 위험·명세

- 교차 관점 충돌과 GP-1 통과 전 남은 필수 시정은 없다. 신규 Accepted Risk나 명세 확인 요청은 없다.
- 기존 A50-CAT-01 별도 HOLD와 A60-SPEC-01~03의 제품 결정은 유지한다. 감사 61의 시정 4건은 기존 별도 감사 절차로 추적한다. 이번 결과는 게시 승인에 사용하지 않는다.

## 10. 검증 명령과 증거

최종 release의 실제 WebView2 표적 **13건 통과, 실패·건너뜀 0건**이다. TypeScript·Prettier·Git 공백 검사도 통과했다. 기존 LF 변환 예고가 있었다. 아래 별도 재현 스크립트 4개와 문서 재검사는 13건에 합산하지 않았다.

~~~powershell
$env:CARGO_TARGET_DIR = "$pwd/target/v04-desktop"
Push-Location apps/aihack-desktop
npm run typecheck
./node_modules/.bin/prettier.cmd --check tests/gp1.mjs src/main.tsx
node --test --test-concurrency=1 --test-name-pattern="gp1-|^journey$|^full-keyboard$|^full-click$|a60-door-next-frame|^prompt-open$" tests/gp1.mjs tests/webview.mjs tests/audit55.mjs tests/audit60.mjs
Pop-Location
git diff --check
~~~

- 원시 로그는 `target/v04/gameplay/GP-1/audit63/`, 실제 화면은 `target/v04/P8/webview/gp1-audit63` 및 같은 접두어의 replay 폴더다. 재실행할 때는 새 배치명과 별도 빈 출력 폴더를 사용한다. 위의 Desktop 대상 경로를 유지하고 루트에서 audit63 아래 control.mjs, ownership.mjs, esc.mjs를 각각 Node로 실행한다. saved.mjs는 추가 인자로 새 출력 폴더를 받는다.
- 감사 62의 원본 ZIP 해시는 기존 보고서와 일치했다. 새 보존본 `.antigravity/archive/20261214-eec04391f8bb-GP1-Audit63/evidence.zip`의 46개 항목을 원본과 해시 대조했다. ZIP SHA-256은 `95ECCCFA3CA66426D686D7762D798D286AE11349A7343A50BDF2AFEEF9D3F26F`이다.

## 11. 최종 판정

**GP-1 PASS** · 08의 A62-IMP-01과 A62-DBG-01을 종결한다. 01~07을 포함한 GP-1이 통과했으므로 [GP-2 물품 정보](../GAMEPLAY_REWORK_ROADMAP.md#L63)에 진입할 수 있다.

## 12. Coder Handoff

~~~text
docs/audit/audit_report_63.md를 현행 spec.md, designs.md, docs/gameplay/GP-1.md와 실제 코드에 대조하고 GP-1 PASS와 감사 62 두 건의 종결을 로드맵에 반영하세요. 초점·반복 회귀는 유지하세요. docs/CODER_HANDOFF_GAMEPLAY_REWORK.md의 GP-2만 진행하세요. docs/gameplay/GP-2.md에 현행 물품 정의와 획득·합산·감정·장착·소멸·이력 경로를 먼저 정리하고 A61-DBG-01 시정 근거를 연결하세요. 실제 누락은 실패 회귀로 고정하고 계약 변경 시 문서를 먼저 갱신한 뒤 수정·검증 결과를 남겨 독립 감사를 요청하세요.
~~~
