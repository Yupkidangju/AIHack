# AIHack 감사 70 · GP-5 기도와 상태 이상 재감사 #1

2026-12-15 15:41 KST · Windows x64 · **GP-5 PASS · GP-6 설계 진입 가능**

[감사 69](audit_report_69.md)의 두 지적을 종결한다. 상태 목록을 탐색할 때 턴과 HP가 유지됐고, 일곱 상태가 동시에 만료돼도 Desktop 기본 화면에서 운 변화와 신벌 피해를 함께 읽을 수 있었다. 긴 상태 목록이 기도 후에도 남는 별도 조건에서 피해 문구 하단이 일부 잘린다. 비차단 Known Issue로 분리했다.

|ID|심각도·상태|재감사 결론|
|---|---|---|
|A69-DBG-01 · Re-audit #1|Major · Verified|Tab·클릭으로 각각 진입한 뒤 탐색·반복·크기 변경 구간에서 게임 응답 불변. 지도 복귀 후 새 입력만 1회 실행|
|A69-IMP-01 · Re-audit #1|Minor · Verified|원래 burst와 low에서 기본 피드와 M에 운 −1, 7 피해가 남았다. 정상 기도와 상한도 확인|
|A70-IMP-01|Minor · Needs Fix · Known Issue|640×480에서 약효가 일부만 만료되고 상태 행의 가로 스크롤바가 남으면 피해 문장 하단 약 5.5px 잘림|

## 1. 범위와 기준

- [프로젝트 규칙](../../AGENTS.md), [감사 표준](../../AI_AUDIT_DOC_STANDARD.md) §3.1·6~9·16, [명세](../../spec.md#L20), [설계](../../designs.md#L11), [ADR-0048](../../DESIGN_DECISIONS.md), [로드맵](../GAMEPLAY_REWORK_ROADMAP.md#L93), [인계서](../CODER_HANDOFF_GAMEPLAY_REWORK.md), [GP-5 시정 기록](../gameplay/GP-5.md#L136)을 실제 구현과 대조했다.
- HEAD `eec04391f8bb0f8bc621acfed170a744b46eb6be` 위 변경·미추적 89개로 시작했다. fix69 입력 74개, 시정 ZIP 75개 항목, 감사 69 ZIP 156개 항목과 현 파일의 해시가 일치했다. 최종 실행 파일 SHA-256 앞 16자리는 Desktop `18164f072c1c8727`, Classic `e1a39930bab67ad3`, Headless `2165a927affc806d`다.
- 감사 69의 원래 탐침과 저장을 새 폴더에 복사해 다시 실행했다. 시정 작업과 별도로 새 표본을 구성해 화면 경계와 공개 이력을 검증했다. 제품 소스·테스트·설정·구현 문서와 이전 감사 원문은 변경하지 않았다.

## 2. 제외 범위

GP-6의 제품 결정과 구현, 전체 워크스페이스·전체 E2E·전체 P9 프로세스 교환, 원격 CI·배포·설치 검사는 제외했다. 실물 키보드와 NumLock은 사용자 결정에 따라 미실시·비차단이다. N은 정상 진행 또는 그 저장의 재개, F는 검증을 통과한 통제 저장이다.

## 3. Pass 1 · 구현 적합성

### A69-IMP-01 · 기도 결과의 기본 피드 누락 종결

[공통 표시 정보](../../crates/aihack-runtime/src/adapter/view.rs#L881)가 현재 턴 표지 바로 뒤 플레이어의 기도 사건에 한해 공개 log 상대 위치를 제공한다. [Desktop 응답 타입](../../apps/aihack-desktop/src/client.ts#L116)과 [피드](../../apps/aihack-desktop/src/main.tsx#L989)가 이를 사용한다. [스크롤 위치](../../apps/aihack-desktop/src/main.tsx#L148)는 별도 안내가 없으면 해당 행을 우선한다. 이전의 마지막 5행 제한은 제거됐다.

|실창 조건|기대와 관찰 결과|
|---|---|
|F burst, 동시 만료 7개|HP 28→21. 이전판 기본 피드에는 만료 5행만 있었다. 시정본 640×480에서 luck -1과 7 damage가 모두 피드 안에 있었다. M도 일치했다.|
|F low, 같은 상태와 낮은 HP|HP 12→5. Low HP가 남아도 기도와 피해의 문자 영역 전체가 보였다.|
|F cap, 운 13·신앙 대기 0|HP 28 유지, luck unchanged. 기본 피드와 M 일치.|
|N 시드 42 기사 첫 기도|? → pray → 클릭. 기본 피드와 M에서 luck +1, 첫 저장이 감사 69와 바이트 일치했다.|

[시정 회귀](../../apps/aihack-desktop/tests/gp5.mjs)와 별도 overlap.mjs에서 같은 기준으로 DOM 문자 영역을 측정했다. burst의 피드 세로 범위는 386~446px, 운 변화는 386~403px, 피해 행은 404.19~421.19px였다. 다음 Wait 뒤 공개 위치 필드와 화면 강조 대상이 모두 사라졌다. 최초 결함의 원인이었던 행 누락은 재현되지 않았다.

### A70-IMP-01 · 긴 상태 행이 남는 경우의 부분 잘림

**Minor · Needs Fix · Known Issue · Coder · IMP-001**

- **근거** · [표시 기준](../../designs.md#L11), [피드와 가로 스크롤 스타일](../../apps/aihack-desktop/src/style.css#L1054), overlap.mjs, overlap/overlap-640.txt, overlap-return.txt, overlap-640.png와 overlap-M.png.
- **재현** · 감사 69의 long.json 사본에서 HP만 8→28, 투명 잔량만 19→1로 바꾼 F다. 시드 42 기사로 640×480 Map에서 p를 누른다. 투명은 종료되고 다른 시간제 효과와 중독·쇠약은 남는다. 신벌 7과 독 피해 1로 HP가 28→20이 된다.
- **기대** · 기도 직후 운과 신벌 피해를 스크롤 없이 동시에 읽을 수 있어야 한다.
- **실제** · 상태 행의 가로 초과분 127px에 스크롤바가 생기면서 기본 피드 높이가 약 29.2px로 줄었다. 운 변화는 보이지만 피해 행 하단은 451.55px로 피드 끝 446px를 약 5.55px 넘었다. 1200×800에서는 두 행 모두 보이고 640×480 복귀 시 다시 잘렸다.
- **영향과 판정** · 피해 문구 일부가 가려진다. 원래 지적과 달리 행 자체는 기본 피드에 있으며 스크롤과 M으로 전문을 확인할 수 있다. 입력·턴·저장·공개 이력 차이는 없어 단독 차단 사유로 분류하지 않았다.
- **수정 방향과 재검증** · 다음 Desktop 화면 정비에서 긴 상태 행의 스크롤바까지 고려해 기도 결과 두 행이 들어갈 높이를 확보한다. 640×480 → 1200×800 → 640×480에서 기도·피해의 문자 상하단을 재고, 상태 탐색·발밑·과적·다른 공개 사건 접근을 함께 확인한다. 이력 개수나 상태 내용을 잘라 해결하지 않는다.

## 4. Pass 2 · 입력 안정성과 회귀

### A69-DBG-01 · 상태 탐색 시 턴 소모 종결

[상태 행 키 처리](../../apps/aihack-desktop/src/main.tsx#L308)는 탐색 입력의 전파와 기본 동작을 차단하고 기존 이동 반복 자격을 지운다. [상태 행](../../apps/aihack-desktop/src/main.tsx#L946)이 직접 초점을 받는다. [방향 매핑](../../apps/aihack-desktop/src/client.ts#L269)과 전역 이동 분기를 대조했다.

- **원본 재현** · 감사 69의 ui.mjs·tab.mjs와 long.json을 변경 없이 재사용했다. 같은 640×480에서 618px 영역에 내용 918px가 있다. 이전에는 Tab과 클릭 양쪽에서 오른쪽 화살표가 위치 (8,4)→(9,3), HP 8→7, 턴 0→1을 만들었다. 이번에는 초점이 Current conditions에 유지되고 두 방식 모두 0→64px만 스크롤됐다.
- **연속 조작** · 오른쪽 반복 128px, End 300px, 왼쪽 236px, Home 0px. PageUp·PageDown, 상하·문자·숫자패드 방향, 점 및 5, 축소·확대, Esc·Shift+Tab 복귀 후 기존 키 반복까지 전체 game_view가 최초 응답과 일치했다. 추가 표본에서는 각 키마다 전체 응답을 따로 비교했다.
- **새 입력 대조** · 지도에서 새 오른쪽 누름만 요청 번호 1→2, 턴 0→1로 진행했다. 혼란으로 (9,3)에 이동하고 중독으로 HP가 7이 됐다. 상태 조회와 실제 지도 입력이 구분된다. 근거는 tab.log, ui.log, web.log, overlap.log다.

### 기존 통과 조건과 저장 재개

- 감사 60의 37턴 원본을 별도 Classic 슬롯에서 열고 p → p 재시도 → 점 19회 → S → p → S → M → Esc를 재실행했다. Classic 57턴 → Desktop 불러오기·재저장·기도 후 58턴 → Classic M·재저장까지 연속 실행과 일치했다.
- 57턴 HP 27·신앙 대기 80·RNG 57, 58턴 HP 20·분노 1·RNG 60과 luck -1을 유지했다. 첫 기도 `2c46c3f9ea60dafc`, 57턴 `afd7448e14b090c3`, 58턴 `c9f991b7fea8c185`, 복합 위험 1턴 `6ab788f3be8893d7`은 전체 저장 SHA-256 앞 16자다.
- GP-3 입력·결과 10개와 GP-4 저장 9개, GP-5 대조 저장 5개가 감사 69 표본과 바이트 일치했다. GP-1~4 PASS, A61-IMP-02·03 종결을 유지한다. A68-IMP-01은 기존 비차단 후속이다.

## 5. Pass 3 · 공개 정보와 실행 경계

[공개 위치 계산](../../crates/aihack-runtime/src/adapter/view.rs#L881), [Rust 검사](../../tests/gp5.rs#L173), [세션 검증](../../crates/aihack-runtime/src/adapter/protocol.rs#L177)을 확인했다. prayerLogIndex는 현재 공개 응답의 상대 위치다. 원시 사건 인덱스나 새 저장 필드를 추가하지 않았다. 이전 선택 거절, 숨은 상태와 구형 저장 회귀가 통과했고 이 범위에 신규 노출은 발견되지 않았다.

## 6. 교차 판단

기본 피드의 행 보존, 문자 영역의 실제 가시성, 키 입력이 소비되는 위치를 따로 판정했다. 원래 두 결함은 해소됐고 남은 차이는 긴 상태 목록이 동시에 남는 화면 배치에 국한된다.

## 7. PASS 이전 조치

미결 Critical·Major 0건이다. A70-IMP-01은 §3의 Known Issue로 추적한다.

## 8. 수용 위험 및 한계

새 Accepted Risk 없음. 이번 판정은 GP-5 통과에 한정한다. 실물 입력 유보와 릴리즈 판정은 별도다.

## 9. 명세 확인

GP-5의 신규 명세 확인 사항은 없다. GP-6의 기본 장비·자동 장착·무게 한도·이름과 저장 정책은 미승인 상태를 유지한다.

## 10. 검증 명령과 보존 자료

- 신규 자료는 `target/v04/gameplay/GP-5/audit70/`에 격리했다. 루트 Rust 166건(focus 24, integration 142), WebView2 11개 고유 사례가 통과했다. 자식 프로세스 중복·추가 탐침·교환은 합산하지 않았다. git diff --check 통과. 기존 Git 줄바꿈 예고는 유지된다.
- 감사자가 첫 실창 실행에서 AIHACK_GP5_COMPARE에 상대 경로를 지정해 작업 폴더 변경 뒤 gp5-danger·gp5-heavy에서 ENOENT가 발생했다. web.log의 9건 통과와 이 두 건을 구분했다. 새로 생성한 control 절대 경로로 두 건을 다시 실행해 web-control.log에서 모두 통과했다. 최초 실행의 실패를 제품 결함이나 통과로 집계하지 않았다.
- commands.txt의 목적별 명령은 각각 루트에서 별도 출력 폴더와 배치명을 사용한다. 원본 탐침, first.mjs, cross.log, verify.log 및 `target/v04/P8/webview/gp5-audit70*`를 참조한다. overlap.mjs는 독립 조합 검사다. verify.py는 원래 두 지적의 검증을 통과한 뒤 신규 잘림 두 시점에서 코드 1을 반환했다.
- 로컬 보존본 `.antigravity/archive/20261215-eec04391f8bb-GP5-Audit70/evidence.zip`의 110개 항목을 원본과 대조했다. SHA-256은 `5debd1424517c5dd5eb27e3da67ef67aa8516baed245f29cf01964d7845d3a6d`다.

## 11. 최종 판정

**GP-5 PASS.** A69-DBG-01과 A69-IMP-01을 종결한다. [GP-6 설계](../GAMEPLAY_REWORK_ROADMAP.md#L103)에 진입할 수 있다. 이번 감사에서는 GP-6 구현·제품 변경·배포를 승인하지 않았다.

## 12. Coder Handoff

~~~text
docs/audit/audit_report_70.md를 현행 계약과 실제 코드에 대조하고 GP-5 PASS와 감사 69 두 건 종결을 로드맵에 반영하세요. A70-IMP-01은 다음 Desktop 화면 정비에서 검증할 비차단 Known Issue로 추적하세요.
docs/GAMEPLAY_REWORK_ROADMAP.md와 docs/CODER_HANDOFF_GAMEPLAY_REWORK.md에 따라 GP-6 설계만 먼저 진행하세요. docs/gameplay/GP-6.md에 현재 13직업의 지급·착용·첫 행동, 종족별 무게와 여유, 자동 장착 충돌, 영웅 이름·이전 저장 호환을 대조하세요.
A60-SPEC-01·02의 권고안과 결정할 사항을 한 묶음으로 제출하고 사용자 결정 전에는 기본값이나 저장·장착 정책을 변경하지 마세요.
~~~
