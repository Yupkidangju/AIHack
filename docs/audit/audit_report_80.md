# AIHack 감사 80 · GP-9 독립 재감사 #1

2026-12-16 02:54 KST · Windows x64 · HEAD `eec04391f8bb0f8bc621acfed170a744b46eb6be` 위 감사 시작 작업본

**GP-9 PASS · [감사 79](audit_report_79.md) HOLD 해제.** A79-IMP-01과 A79-IMP-02를 종결한다. 신규 제품 차단 항목은 없다. 초점 상실 시험의 간헐적 실패는 A80-DBG-01로 남긴다. GP-10은 별도 착수 지시 후 진행할 수 있다. GP-1~8 통과 및 A50-CAT-01 별도 HOLD를 유지한다.

|ID|심각도·상태|독립 근거|
|---|---|---|
|A79-IMP-01 · 재감사 #1|Major · Verified|실제 Classic·Desktop 양쪽에서 `&1006` 입력 후 (8,4), 턴 0, 추출 0, 최초 저장과 바이트 일치|
|A79-IMP-02 · 재감사 #1|Major · Verified|직접·#·버튼 이동이 모두 장검 1개를 획득해 4턴 저장 일치. 실제 사용자 초점 전환은 장검을 바닥에 남기고 3턴 정지|
|A80-DBG-01|Minor · Needs Fix · Known Issue|gp9-count가 초점 신호를 보내기 전에 여러 비동기 호출을 거친다. 정규 묶음과 첫 단독 실행 실패, 이후 동일 원본 단독 통과. 신호 시점을 고정한 독립 대조는 통과|

## 1. 대상과 범위

[GP-9 시정 보고](../gameplay/GP-9.md), [spec](../../spec.md#L1020), [화면 계약](../../designs.md#L509), [로드맵](../GAMEPLAY_EXPANSION_ROADMAP.md#L37)과 감사 79의 원래 스크립트·저장·실패 조건을 대조했다. AGENTS.md §4·16, AI_AUDIT_DOC_STANDARD.md §3.1·7~9·16에 따라 변경된 입력 처리, 저장·재생, 인접한 중단·공개 경계를 확인했다.

기존 14파일의 변경 전 해시와 코더 입력 23개·시정 증거 93개, 감사 79 보존본 56개 모두 일치했다. 변경은 Classic·Desktop 입력 코드 각 1개, 시험 2개와 문서 10개다. 공통 실행기·IPC·저장 형식은 직전 기준과 같다. 코더 입력 목록과 해시가 일치하는 Windows release 실행파일을 사용했다. 감사 자료와 보고서만 추가했다.

## 2. Pass 1 · 원래 두 실패 재검증

### A79-IMP-01 · 횟수 초과 및 취소

[Classic](../../apps/aihack-tui/src/tui/mod.rs#L2436)과 [Desktop](../../apps/aihack-desktop/src/main.tsx#L524) 모두 초과해도 편집 상태를 유지한다. Enter에서 잘못된 전체 값을 거절한다. S는 입력을 버리고 저장한다. 32자리까지는 Backspace로 편집하고 33자리부터는 잘라낸 숫자를 횟수로 승인하지 않는다.

- 감사 74 mix 사본에 감사 79의 recheck.py와 digits.mjs를 실행했다. 기존에는 네 번째 숫자 6이 동쪽 이동을 발생시켰다. 이번에는 Enter 전 모든 키에서 Desktop 리비전 0, 다음 요청 1, 위치 (8,4)가 그대로였다. 양 UI의 저장 SHA-256은 최초 기준 `ba57f80deb4fb43c38cf13bbd8001bd3b9528daf74d050413c46e54fb320b9b3`과 같다.
- 추가 Classic 80×24 ConPTY에서 `&9999 Enter`, `&01 Enter`, `&10 Enter Esc` 직후 각각 원본과 같은 저장을 얻었다. `&1006 Esc` 뒤 별도로 누른 6은 (9,4)·1턴, 이어서 `&1006`의 세 자리를 지우고 1회 동쪽을 확정하니 (10,4)·2턴이었다.
- Desktop 실창에서 33자리 입력 후 32번 지워도 초과 상태를 유지하고 Enter에 전체 거절했다. 32자리에서 31번 지우면 1로 복구되어 대기 한 번만 실행했다. 빈 값·0·01과 99회 시작 후 Esc는 [정규 회귀](../../apps/aihack-desktop/tests/gp9.mjs#L50)와 [Classic 이벤트 시험](../../tests/gp9.rs#L239)으로 확인했다. 99회 전부 소진은 미실시다.

### A79-IMP-02 · 정상적인 초점 복귀와 사용자 중단

[사전 확정](../../apps/aihack-desktop/src/main.tsx#L688)에서 모달을 닫고 [호출 요소로 복귀](../../apps/aihack-desktop/src/Panels.tsx#L56)한 뒤 실행을 제출한다. 이후 [사용자 초점 전환과 창 이탈](../../apps/aihack-desktop/src/main.tsx#L333)은 계속 중단 신호로 처리한다.

시드 42 새 기사로 장검 a를 내려놓고 @를 켰다. 동쪽으로 한 걸음 이동한 뒤 서쪽 복귀 경로만 바꿨다.

|복귀와 후속 입력|턴 / RNG 추출|장검 211 가방 / 발밑|최종 예약|
|---|---:|---:|---|
|직접 왼쪽 방향키|4 / 4|1 / 0|없음|
|# 사전 Move West|4 / 4|1 / 0|없음|
|버튼 사전 Move West|4 / 4|1 / 0|없음|
|버튼 사전 도착 직후 Tab|3 / 3|0 / 1|없음|

감사 79의 routes.mjs에서 버튼 복귀 → 3턴 next-4 → 4턴 picked 1 순서를 확인했다. 요청 관측을 제거한 plain.mjs도 같은 결과였다. 감사 79의 정상 기준과 이번 정상 저장 6개는 모두 `00e24dcfed8919e03ceb84d2e42052435f49fd4efd68304b9c559d6fc4baf581`이다. 의도적 중단은 기존 3턴 기준 `b26a57a1b03cf5e03e37a14fcd3b50acca492009fb0595c36e9ab64d9fb5ecf9`과 일치한다.

## 3. Pass 2 · A80-DBG-01 초점 시험의 신호 시점

**Minor · Needs Fix · 담당 Desktop 시험 코더 · GP-10에서 공통 중단 시험 재사용 시 보완.** [gp9-count](../../apps/aihack-desktop/tests/gp9.mjs#L158)는 9턴 표시를 기다린 뒤 [상태 조회와 로그 기록](../../apps/aihack-desktop/tests/gp9.mjs#L30)을 거쳐 별도 호출로 blur를 보낸다. 이후 9턴을 다시 기다리므로 그 사이 10턴이 확정되면 시간 초과가 난다. [자동 진행 간격](../../apps/aihack-desktop/src/main.tsx#L380)은 180ms다.

|측정|결과|
|---|---|
|원본 묶음 reg.log, 원본 단독 retry.log|9턴에 next-9가 있었고 마지막 화면은 10턴·2/9 stopped였다. 두 번 모두 9턴 재대기에서 7초 초과|
|원본 단독 console.log|9턴·1/9 stopped, 다음 예약 없음. 종료 0|
|trace.mjs · 원래 호출 순서에 시각 기록 추가|9턴 표시 8906ms → 조회 8919 → blur 8934 → stop 8936. 9턴 유지|
|late.mjs · 다음 제출 확인 뒤 신호를 주는 대조|9턴 표시 8279ms → next-9 제출 8470 → 10턴 표시 8477 → blur 8483 → stop 8484. 10턴 유지|
|order.mjs · 실제 프레임 초점 전환|첫 결과에서 이탈하면 1회, 한 번 더 확정한 뒤 이탈하면 2회. 두 경우 모두 신뢰된 blur 뒤 stop 외 행동 제출 0건|

**판정 근거** · 최초 두 실패에는 blur가 도착한 시각이 없다. 늦은 신호가 동일한 화면을 만들 수 있음을 대조했고, 최초 실패의 원인까지 확정할 자료는 없다. 실제 초점 이탈과 지도 숨김, 3회차 지연, 의도적 Tab에서 중단 계약을 독립 확인했으므로 제품 차단으로 집계하지 않는다. 이 시험의 원본 묶음 결과는 6/7로 유지한다.

**권고와 종결 기준** · 다음 결과가 렌더링된 시점에 WebView 내부에서 중단을 발생시키고, 요청 시각과 정지 시각을 함께 남긴다. 이미 보낸 행동 한 건의 확정과 신호 후 새 행동 발행을 구분한다. 목표 턴 도달과 신호가 같은 실행에서 연결되어야 한다. 단순히 시간 제한을 늘리거나 9·10턴을 모두 허용하면 실제 중단 회귀를 놓칠 수 있다.

## 4. Pass 3 · 인접 경계 및 교차 판정

- 지도 숨김과 별도 프레임의 실제 초점 이동에서 추가 행동이 중단됐다. 지연된 세 번째 응답에 Esc·저장·시간 초과 복구를 각각 적용하니 턴과 리비전은 3·6·9, 다음 요청은 5·9·13이며 잔여 예약은 없었다.
- 감사 79의 NH120 실창 시험에서 회복 물약 e→Z, 식량 d→e 이후 원 물약만 한 번 소비했다. 식량 214는 e로 남고 두 번째 ^는 무턴이었다. 같은 모달의 GP-8 버튼 기도 회귀도 정상 저장 기준을 유지했다.
- GP-9 공개 자루·유료 물건·반대 옵션 단일 행동 재생과 저장 복원·검증, P9 호환 시험이 통과했다. 새 비공개 정보 노출, 저장 손상, 권한 확대는 확인되지 않았다. 신규 Accepted Risk는 없다.

## 5. 검증 기록 및 한계

- Rust 92/92 통과. gp5 10, gp7 19, gp8 3, gp9 9, r8_documentation 14, save_load 6, save_validation 13, v04_p7 14, v04_p9 4다. 자식 프로세스 시험 1건은 중복 집계하지 않았다. Desktop 타입 검사와 git diff --check 종료 0이다.
- WebView2 gp9 최초 6/7, gp9-count 단독 실패 1회 후 원본 단독 통과 1회, gp8-button 1/1이다. 감사 79의 원본 실창·ConPTY 재현과 별도 대조는 위에 구분했다.
- 원본 재현은 [감사 79 §5](audit_report_79.md)와 [GP-9 재현 절차](../gameplay/GP-9.md)를 따른다. `target/v04/gameplay/GP-9/audit80/`에 추가 시험과 로그를 두었다. classic-bounds.py는 같은 깊이의 새 폴더로 복사해 실행한다. Desktop은 루트에서 CARGO_TARGET_DIR을 target/v04-desktop 절대경로로, AIHACK_TEST_BATCH를 실행별 새 이름으로 설정한다.

~~~powershell
$a = 'target/v04/gameplay/GP-9/audit80'
node --test --test-concurrency=1 --test-name-pattern="gp9-count" apps/aihack-desktop/tests/gp9.mjs
node "$a/order.mjs"
node --test --test-concurrency=1 --test-name-pattern="gp9-count" "$a/trace.mjs"
node --test --test-concurrency=1 --test-name-pattern="gp9-count" "$a/late.mjs"
~~~

실창 화면·저장은 `target/v04/P8/webview/gp9-audit80*`이다. 독립 보존본 `.antigravity/archive/20261216-eec04391f8bb-GP9-Audit80/evidence.zip` 85파일, SHA-256 `84ed0a29791ce7bbd8639548de95f808e0371511c7b36df063a62e21212e8a32`의 압축 검사와 원본 바이트 대조를 마쳤다.

이번에는 별도 release 재빌드와 P6 전체·P9 전체 양방향 교환을 반복하지 않았다. 공통 실행·저장 코드가 동일해 감사 79의 해당 증거를 유지한다. 실물 101/103키·NumLock·IME·앱 간 Alt+Tab은 미실시·비차단이다.

## 6. 최종 판정과 Coder Handoff

**GP-9 PASS.** 감사 79의 Major 2건은 종결한다. 시험 안정성 1건은 후속 추적한다. 이번 판정은 단계별 구현 감사이며 릴리즈 승인은 별도다.

~~~text
docs/audit/audit_report_80.md를 현행 spec·GP-9 계약·실제 코드와 대조하고 GP-9 PASS 및 A79-IMP-01·02 종결을 로드맵과 인계서에 반영하세요.
A80-DBG-01은 GP-10에서 공통 중단 시험을 재사용할 때 초점 신호·요청 순서를 기록하도록 보완하세요. 실패 로그와 기존 통과 조건을 보존하세요.
GP-10은 별도 착수 지시 후 docs/gameplay/GP-10.md에 이동 의도별 진행·중단·공개 지도 기준을 먼저 확정하세요. A50-CAT-01은 별도 HOLD입니다.
~~~
