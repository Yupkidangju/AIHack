# AIHack 감사 82 · GP-10 독립 재감사 #1

2026-12-16 04:54 KST · Windows x64 · HEAD `eec04391f8bb0f8bc621acfed170a744b46eb6be` 위 감사 시작 작업본

**GP-10 PASS. [감사 81](audit_report_81.md)의 HOLD를 해제한다.** 방향 대기 중 클릭이 선택한 이동 의도를 유지했다. Classic과 Desktop 모두 펫과 자리를 바꾸지 않았고 자동 획득도 실행하지 않았다. 취소 후 새로 클릭한 경우에만 일반 이동과 획득이 실행됐다. GP-11은 별도 착수 지시 후 진행 가능하다.

|ID|심각도·판정|독립 확인|
|---|---|---|
|A81-IMP-01 · 재감사 #1|Major · Verified · 종결|펫·빈칸·장검 원래 반례 3종 해소. 정상 이동·중단·재개 대조 통과|
|A80-DBG-01|Minor · 종결 유지|신뢰된 초점 이탈 6개 기록 모두 신호 뒤 stop 외 제출 0건|

## 1. 대상과 범위

[감사 81 §6](audit_report_81.md), [시정 계약과 결과](../gameplay/GP-10.md#L88), [spec](../../spec.md#L1024), [화면 계약](../../designs.md#L511), [로드맵](../GAMEPLAY_EXPANSION_ROADMAP.md#L42)을 기준으로 AGENTS.md §4·16과 AI_AUDIT_DOC_STANDARD.md §3.1·7~9·16을 적용했다.

감사 81 기준 기존 변경 17파일의 변경 전 해시와 코더 입력 28개, 시정 증거 ZIP 113개, 원래 감사 ZIP 64개를 대조했다. 신규 회귀는 [Classic pointer.rs](../../tests/gp10/pointer.rs)에 있다. 코더 입력 목록과 해시가 일치하는 Windows release 실행파일을 사용했다. 감사 자료와 이 보고서만 추가했다.

## 2. Pass 1 · A81-IMP-01 종결 근거

[Classic 접두 처리](../../apps/aihack-tui/src/tui/motion.rs#L22)에서 인접 칸의 차이를 키보드와 같은 방향으로 변환하고 해당 누름을 소비한다. [실행 중 처리](../../apps/aihack-tui/src/tui/mod.rs#L2390)는 버튼을 놓는 동작을 중단에서 제외하고 다음 지도 누름을 중단으로 소비한다. [Desktop](../../apps/aihack-desktop/src/main.tsx#L333)은 누름이 접두 입력인지 실행 중단인지 구분한다. [지도 선택](../../apps/aihack-desktop/src/Dungeon.tsx#L200)은 해당 클릭을 먼저 처리하고 일반 이동으로 다시 넘기지 않는다.

### 원래 반례와 대조군

감사 81의 pointer.mjs·pickup.mjs와 probe.rs를 원본 그대로 재실행했다. 추가로 Classic release에 ConPTY를 통해 터미널 마우스 누름과 해제 신호를 전달했다. Desktop은 640×480 WebView2, Classic은 80×24다.

|입력|감사 81|이번 결과|
|---|---|---|
|`;n` 뒤 북서 펫 클릭|1턴 교환|(8,4) 유지, 0턴, 점유 차단|
|`;f` 뒤 북서 펫 클릭|1턴 교환|(8,4) 유지, 0턴, 우호 대상 보호|
|`;f` 뒤 동쪽 빈칸 클릭|(9,4)로 이동|(8,4)에서 1턴, 빈칸 행동. 방향키와 일치|
|`;t` 뒤 동쪽 클릭|무턴 미리보기|무턴 유지. 확정 전 이동 없음|
|접두 없는 동쪽 클릭|일반 이동|정상 한 걸음 유지|

Desktop은 세 실패 입력에 각각 `flow:move/nopickup/NorthWest`, `flow:move/fight/NorthWest`, `flow:move/fight/East`를 한 번씩 제출했다. 일반 Move·Wait 추가 요청은 없었다. Classic 실행파일의 최초 저장과 두 펫 클릭 후 저장은 바이트가 같다. 이후 제자리 행동과 일반 이동을 순차 실행해 각 1턴씩 증가하는 것도 확인했다.

### 장검 211 · 실제 소유권과 자동 획득

새 기본 기사로 장검 a를 내려놓고 @를 켠 뒤 동쪽으로 한 걸음 이동했다. 서쪽의 펫과 장검에 대해 키보드와 지도 클릭을 대조했다. Desktop의 pickup.mjs는 요청 추적 래퍼 없이 수행했다.

|시점|영웅 위치|턴 / 추출|장검·예약|
|---|---|---|---|
|방향 선택 전|(9,4)|2 / 2|장검은 (8,4), 가방 b~e|
|`;n` 후 서쪽 클릭|(9,4)|2 / 2|장검은 (8,4), 가방 b~e, 잔여 예약 없음|
|다시 `;n` → Esc → 별도 서쪽 클릭|(8,4)|4 / 4|펫 교환 후 장검 1개 정상 복귀|

- Desktop 원본 감사·정규 회귀, Classic 이벤트 회귀, Classic 실행파일의 차단 전후까지 저장 5개의 SHA-256이 모두 `bf2dbc728c07562655424e3047184ed3118479896257eac55394e16b457b636d`였다. 자동 획득 설정은 켜져 있었다.
- Classic 실행파일에서 Esc 뒤 일반 클릭 결과는 감사 79의 정상 4턴 기준 `00e24dcfed8919e03ceb84d2e42052435f49fd4efd68304b9c559d6fc4baf581`과 일치했다. Desktop 정규 시험도 4턴·가방 5개를 확인했다. 꺼진 옵션이나 클릭 무시로 통과할 가능성을 배제했다.

## 3. Pass 2 · 입력 전환·중단·복원

- [양 UI 회귀](../../apps/aihack-desktop/tests/gp10.mjs)에서 모드 미선택과 자기 칸·먼 칸의 무턴 취소, Esc 후 일반 클릭·대기, rush 갈림길 중단, run·runquiet·go의 클릭 시작과 중단을 확인했다. Classic은 누름·해제 뒤 예약을 한 단계 진행하고 새 지도 누름으로 추가 동작 없이 중단했다.
- 별도 Desktop stop.mjs에서 `flow:move/run/East` → 1턴 표시 후 새 지도 누름 → `flow:stop` 순서를 기록했다. 같은 누름에서 일반 이동·대기는 제출되지 않았다. [초점 시험](../../apps/aihack-desktop/tests/motion-stop.mjs)의 GP-10 5개·GP-9 1개 추적에서도 trusted blur 이후 stop만 제출됐다.
- Classic 좌표 여행과 Desktop 지도 여행·분할 진행의 3턴 저장은 `6cff51e0afb07756538ac7ecfffa9f53a9e09d15c622aa860a3ff9aae20471d0`으로 같았다. 복원 후 자동 재개되지 않았다. GP-9의 의도적인 Tab 중단과 지연 중 Esc·저장·시간 초과 복구도 통과했다.

## 4. Pass 3 · 공개 정보와 교차 영향

지도의 기존 좌표와 현재 입력 모드만 사용한다. 공통 경로 탐색·Step·Fight·Move의 실행 규칙과 저장·재생 코드 변경은 없었다. 같은 기억에서 실제 문 상태를 달리한 미리보기, 보이지 않는 상대, 이동 도중 점유 변경·순간이동 이탈, 단일 행동 재생 및 기존 Move 대조가 통과했다. 이번 범위에서 신규 정보 노출·권한 변경·저장 손상이나 차단 사유는 발견하지 못했다. 신규 Accepted Risk는 없다.

## 5. 실행 기록·한계

|검증|독립 실행 결과|
|---|---|
|Rust 통합|102/102. gp1 8, gp10 12, gp7 19, gp8 3, gp9 9, 문서 14, save_load 6, save_validation 13, v04_p7 14, v04_p9 4. 하위 프로세스 1건은 중복 제외|
|WebView2|GP-10 6/6, GP-9 중단 관련 count·user-focus·delay 3/3. 별도 감사 81 원본 2개와 지도 중단 시험 통과|
|Classic|원본 TuiApp 이벤트 대조, ConPTY 좌표·저장·취소·제자리 행동, 추가 마우스 입력과 장검 소유권 대조 통과|
|기타|타입 검사와 git diff --check 종료 0. 기존 줄바꿈 경고가 있다.|

[GP-10 재현 절차](../gameplay/GP-10.md)와 [감사 81 §5](audit_report_81.md)의 새 폴더·배치 기준을 사용했다. Classic 장검 표본은 AIHACK_GP10_CAPTURE에 새 폴더를 지정해 확보했다. 추가 ConPTY 시험은 [p9_classic](../../apps/aihack-tui/examples/p9_classic.rs) 사본에서 P·E를 마우스 누름·해제 바이트로 바꿔 입력했다. 원본 실행파일은 그대로 사용했다.

- `target/v04/gameplay/GP-10/audit82/`에 원본 대조 pointer.log·pickup.log·extra.log, 정규 reg.log·gp9.log·rust.log, stop.log와 verify.py·verify.log가 있다.
- 재현 시 별도 폴더에 p9-sandbox와 quick-save.json 사본을 둔다. 80×24 좌표를 coords.rs로 확인했다. click.rs는 mix에서 P=(8,4), E=(10,5)의 1부터 시작하는 터미널 좌표를 쓴다. 입력열은 `S;nPS;fPS;fESES`다. west.rs는 2턴 장검 저장에서 P=(9,5)를 쓰며 `S;nPS;n^PS`로 확인한다. 여기서 ^는 드라이버의 Esc 표기다. pty·pty-west에 각 입력열의 저장과 ANSI 출력을 보존했다.
- 실창 캡처와 저장은 `target/v04/P8/webview/gp10-audit82*`에 있다. 보존본 `.antigravity/archive/20261216-eec04391f8bb-GP10-Audit82/evidence.zip` 86파일, SHA-256 `011801de7f2e7aa143fd925cc460160a93b7d6ba2b37adf11af9cfcca5c24347`의 압축 검사와 바이트 대조를 마쳤다.

물리 키보드·마우스·NumLock·IME는 미실시·비차단이다. 별도 release 재빌드, P6 전 구간과 P9 전체 양방향 릴레이는 반복하지 않았다. 기존 감사 81과 코더의 결과는 독립 실행 수에 더하지 않았다.

## 6. 최종 판정 및 Coder Handoff

**GP-10 PASS.** GP-1~10의 통과 상태를 유지한다. GP-11은 별도 지시 후 진행할 수 있다. A50-CAT-01의 자연 공급 HOLD와 릴리즈 판정은 별도다.

~~~text
docs/audit/audit_report_82.md를 현행 spec·GP-10 계약·실제 코드와 대조하고 GP-10 PASS 및 A81-IMP-01 종결을 로드맵과 인계서에 반영하세요.
A80-DBG-01 종결과 키·클릭·중단 회귀를 유지하세요.
GP-11은 별도 착수 지시 후 docs/gameplay/GP-11.md에서 E 11행, NH021·053·086 선행 결정, 슬롯·소유권·저장·재생 기준부터 정리하세요.
CAT-17~20의 통제 효과와 GP-12의 자연 공급·연동 판정은 분리하세요.
~~~
