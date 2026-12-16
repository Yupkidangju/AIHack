# AIHack 감사 79 · GP-9 구현 독립 감사

2026-12-16 02:03 KST · Windows x64 · HEAD `eec04391f8bb0f8bc621acfed170a744b46eb6be` 및 감사 시작 작업본

**GP-9 HOLD · GP-10 착수 보류.** 두 UI에서 횟수 입력을 확정하기 전 숫자 하나가 이동으로 실행됐다. Desktop에서는 같은 사전 명령을 실행해도 사전을 여는 방법에 따라 자동 획득이 취소된다. 둘 다 실제 실행파일의 저장으로 확인했다.

|ID|판정|영향|
|---|---|---|
|A79-IMP-01 · NH121|Major · Needs Fix|Classic·Desktop에서 `&1006`을 입력하면 Enter 전에 동쪽으로 이동하며 1턴을 쓴다.|
|A79-IMP-02 · NH007|Major · Needs Fix|Desktop 버튼 사전에서 정상 보행 뒤 원치 않는 중단이 발생한다. 가방·위치별 소유·턴·RNG가 달라진다.|
|NH120 재실행|Verified · 시험 범위|문자 재배정 후 원래 개체만 한 번 사용했다. 두 번째 재실행은 무턴으로 거절했다.|

## 1. 대상과 범위

[감사 78 PASS](audit_report_78.md), [GP-9 계약과 구현 보고](../gameplay/GP-9.md), [기능표](../gameplay/GP-8_14_scope.csv), [로드맵](../GAMEPLAY_EXPANSION_ROADMAP.md#L37), [spec](../../spec.md#L1018), [화면 기준](../../designs.md#L505), [ADR-0053](../../DESIGN_DECISIONS.md#L1192)과 두 UI·세션·저장·재생을 대조했다. AGENTS.md §4·16과 AI_AUDIT_DOC_STANDARD.md §3.1·7~9·13~14에 따라 계획 채택과 실제 동작을 따로 판정했다.

감사 78 당시 기존 파일 중 바뀐 24개를 착수 전 ZIP과 대조했다. 코더 inputs.sha256 39개 및 evidence.zip 114개가 현재 파일과 일치했다. 해당 해시의 Windows release 실행파일을 사용했다. 감사 자료와 보고서만 추가했다.

## 2. Pass 1 · 입력과 실행 일치

### A79-IMP-01 · 횟수 초과 뒤 남은 숫자가 지도 입력으로 전달됨

**Major · Needs Fix · 담당 Classic·Desktop 입력 처리 · A75-DBG-01 관련**

- **기대** · [GP-9 §계약과 순서](../gameplay/GP-9.md#L7)의 1~99 범위를 벗어난 횟수는 무턴 거절한다. 숫자 입력이 끝나기 전 일반 이동이 발생하면 안 된다.
- **재현** · 감사 74 mix를 각 UI의 격리된 빠른 저장으로 불러온다. 지도에서 `&` → `1` → `0` → `0` → `6`을 누른다. Enter·Esc·방향 명령은 입력하지 않는다. Desktop은 각 키 후 공개 상태를 읽고 Classic 80×24 ConPTY에서는 입력 전후 S로 저장한다.
- **실제** · 세 번째 숫자까지 Desktop은 `Count must be 1–99`를 표시하고 턴 0·리비전 0·다음 요청 1이다. 네 번째 숫자만으로 (8,4) → (9,4), 턴 1·리비전 1·다음 요청 2가 됐다. 두 UI 모두 시드 42·추출 0→1이다. 최종 저장 SHA-256이 `63e5adb9e84a85645dae55e25aa3a0c36e9e3bb71900afd9f0abd895012b87e1`로 일치했다.
- **원인** · [Classic](../../apps/aihack-tui/src/tui/mod.rs#L2436)은 count_input을 꺼낸 뒤 길이 초과 분기에서 복구하지 않는다. [Desktop](../../apps/aihack-desktop/src/main.tsx#L546)은 즉시 null로 바꾼다. 다음 숫자는 양쪽 모두 지도 키가 된다. [Rust의 완성 문자열 검사](../../crates/aihack-runtime/src/adapter/flow.rs#L316)는 이 경로에서 호출되지 않는다. [기존 제한 검사](../../tests/gp9.rs#L55)만으로 잡히지 않는 이유다.
- **권고** · 초과 상태에서도 숫자 입력의 소유권을 유지한다. Enter로 잘못된 전체 값을 거절하거나 Esc로 취소하도록 정하고, Backspace로 수정할 수 있는지 명시한다. 초과한 숫자를 잘라 앞 두 자리로 실행하지 않는다.
- **종결 시험** · 두 UI에서 `&1006`, `&9999`, 빈 값·0·상한을 확인한다. 확정 전과 잘못된 값의 거절·취소까지 위치·턴·RNG·게임 요청 수가 유지돼야 한다. 취소 후 별도 6은 정상 동쪽 한 걸음이어야 한다. 유효한 1·99회, 수량·메뉴 숫자와의 분리도 유지한다.

증거는 digits-web.log, digits-check.log, digits-check/digits-{0,1}.json과 gp9-audit79-digits의 third.png·fourth.png다. 최초 Classic 보조 스크립트가 저장 좌표의 필드 위치를 잘못 읽었다. 실제 Actor.location.OnMap.pos로 수정한 recheck.py에서 별도 폴더로 재실행했고 마지막 무턴 단언이 실패했다. 두 실행의 최종 저장도 일치했다.

### A79-IMP-02 · 사전 버튼의 초점 복귀가 자동 획득을 취소함

**Major · Needs Fix · 담당 Desktop 실행 및 초점 처리 · A75-IMP-01·DBG-01 관련**

**정상 플레이 재현** · 640×480의 새 기본 기사로 시작한다. # 사전 Drop으로 장검 a를 내려놓고 @로 자동 획득을 켠다. 오른쪽 방향키로 동쪽에 간 뒤 서쪽 복귀만 다음 세 방법으로 바꾼다. 사전 경로는 모두 Move 검색 → Move West 클릭 → Confirm selection이다. 이후 추가 입력 없이 기다린 뒤 저장한다. 플레이어는 모두 (8,4)로 돌아오며 같은 펫과 교환한다.

|서쪽 복귀 경로|턴 / RNG 추출|장검 211|결과|
|---|---|---|---|
|직접 왼쪽 방향키|4 / 4|가방에 1개|통과|
|Shift+Digit3으로 연 # 사전|4 / 4|가방에 1개|통과|
|상단 Command directory 버튼으로 연 사전|3 / 3|발밑에 1개|실패 · Auto ON, 1/1 stopped|

**원인과 대조** · 두 사전 경로 모두 Rust가 3턴에 `next-4`를 발급했다. [사전 확정](../../apps/aihack-desktop/src/main.tsx#L665) 뒤 [모달 정리](../../apps/aihack-desktop/src/Panels.tsx#L56)가 호출 요소에 초점을 돌려준다. #에서는 캔버스, 버튼에서는 Command directory로 돌아간다. [focusin 처리](../../apps/aihack-desktop/src/main.tsx#L333)가 지도 이외의 복귀를 중단으로 간주한다. [응답 처리](../../apps/aihack-desktop/src/client.ts#L289)에서 취소 전 요청의 후속 단계가 폐기되고 [stop 동기화](../../apps/aihack-desktop/src/client.ts#L325)가 예약을 지운다. 사용자의 취소·창 초점 상실·새 명령은 없었다.

초점과 응답을 기록한 routes.mjs 및 관측용 fetch 래퍼를 제거한 plain.mjs에서 버튼 결과가 동일했다. 버튼 저장 SHA-256은 `b26a57a1b03cf5e03e37a14fcd3b50acca492009fb0595c36e9ab64d9fb5ecf9`, 직접·# 저장은 `00e24dcfed8919e03ceb84d2e42052435f49fd4efd68304b9c559d6fc4baf581`이다. 증거는 button.log, keys.log, plain.log와 gp9-audit79-routes의 button.png·keys.png다.

**권고와 종결 시험** · 사전이 정상 확정되어 자동으로 복귀하는 초점과 사용자의 새 입력을 구분한다. 실제 blur·지도 숨김·사용자 초점 전환·Esc·저장의 중단 기능은 유지한다. 동일한 새 게임에서 세 경로의 4턴·추출 4·장검 1개·발밑 0개·예약 없음·동일 저장을 자동 검증한다. 별도로 의도적 중단을 넣으면 3턴에서 장검이 바닥에 한 개 남아야 한다. 취소·중복 방지를 약화해 통과시키지 않는다.

## 3. Pass 2 · 검증 범위와 재현성

|독립 실행|결과와 한계|
|---|---|
|Rust 통합 시험|gp5 10, gp7 19, gp8 3, gp9 9, r8_documentation 14, v04_p9 4, v04_p6 5로 64/64 통과. P6 승천·사망 포함|
|기존 [WebView2 시험](../../apps/aihack-desktop/tests/gp9.mjs)|3/3 통과. 정상 세 칸·취소·blur·자동 획득, 세 번째 응답 지연 후 Esc·저장·시간 초과 복구 시 각각 3·6·9턴에서 멈췄다.|
|실제 저장 교환|Desktop 4턴 → Classic 재저장 동일. Classic에서 2회 대기 후 6턴 → Desktop 재저장 동일. @로 끈 사본은 auto_pickup 필드만 빠지고 다른 상태는 동일했다.|
|NH120 추가 WebView2 시험|mix 사본의 회복 물약만 2개로 설정했다. 한 번 음용 후 e→Z, 식량 d→e로 바꿨다. ^는 물약 215만 소비하고 식량 214를 보존했다. 두 번째 ^는 턴 2에서 거절됐다.|
|빌드 관련|Desktop 타입 검사와 git diff --check 종료 0. 기존 줄바꿈 경고가 있다. 별도 전체 패키지 빌드는 수행하지 않았다.|

기존 자동 시험은 통과했다. 위 추가 반례는 실제 입력 단계를 포함한다. 저장 교환의 직접 비교와 기존 P9 전체 교환은 범위가 다르다. 코더의 이전 키 빌드 교환 기록을 최종 키 빌드의 전체 재실행으로 합산하지 않았다.

## 4. Pass 3 · 공개 정보와 상태 보존

[공개 판정](../../crates/aihack-runtime/src/adapter/flow.rs#L78), [위험 중단](../../crates/aihack-runtime/src/adapter/flow.rs#L156), [세션 요청](../../crates/aihack-runtime/src/adapter/protocol.rs#L275)과 [회귀](../../tests/gp9.rs)에서 감사 75의 qty1·qty17, 3회차 위험·중복 next 거절, 켬↔끔 반대 설정의 확정 명령 재생을 확인했다. 두 자루의 자동 판단은 동일하게 건너뛰고 직접 획득 시 무게 차이가 유지됐다. 51·52칸 합산은 관측을 조립한 시험이며 실제 자연 수집은 검증하지 않았다. 추가 비공개 정보 노출은 확인되지 않았다.

**교차 판정** · A75-DBG-02의 설정·재생 경계는 실행한 범위에서 일치한다. A75-IMP-01의 무게 판단과 A75-DBG-01의 실제 취소 시험이 통과해도, A79-IMP-01의 미확정 행동과 A79-IMP-02의 비의도적 중단이 남아 있다. 신규 Accepted Risk는 없다. 실물 101/103키·NumLock·IME는 미실시·비차단이며 이번 두 결함은 소프트웨어 입력으로 재현됐다.

## 5. 재현 자료 및 재감사 조건

[GP-9 실행 기록](../gameplay/GP-9.md)의 Windows 환경과 [로드맵 §3](../GAMEPLAY_EXPANSION_ROADMAP.md)의 Cargo 시험 프로필을 사용했다. 추가 시험은 루트에서 실행한다. Classic 보조 스크립트는 새 디렉터리를 만들므로 최초 증거를 보존하고 별도 실행 폴더에 스크립트를 복사한다.

~~~powershell
$src = 'target/v04/gameplay/GP-9/audit79'
$id = "audit79-$([guid]::NewGuid())"
$out = "target/v04/gameplay/GP-9/$id"
New-Item -ItemType Directory -Path $out | Out-Null
Copy-Item "$src/recheck.py" "$out/recheck.py"
python -X utf8 "$out/recheck.py"
$env:CARGO_TARGET_DIR = "$PWD/target/v04-desktop"
$env:AIHACK_TEST_BATCH = "gp9-$id"
node "$src/digits.mjs"
node "$src/routes.mjs" keys
node "$src/routes.mjs" button
node "$src/plain.mjs" button
node "$src/redo.mjs" "$pwd/$out"
~~~

감사 시점에 recheck.py·digits.mjs는 무턴 단언, 두 버튼 시험은 4턴 단언에서 실패한다. keys와 redo는 통과한다. `target/v04/gameplay/GP-9/audit79/verify.py`는 해당 시점의 원본 해시와 실패 저장 비교용이다. 실창 증거는 `target/v04/P8/webview/gp9-audit79*`에 있다. 보존본 `.antigravity/archive/20261216-eec04391f8bb-GP9-Audit79/evidence.zip` 56파일, SHA-256 `64c55517f60028d1136aaae769099147417a733f31e0692e7690dc4067cd582a`의 압축 검사와 원본 바이트 대조를 마쳤다.

## 6. 최종 판정 및 Coder Handoff

**GP-9 HOLD.** 두 Major의 원래 실패와 위 인접 대조를 통과한 뒤 독립 재감사를 요청한다. 기존 GP-1~8 PASS와 A50-CAT-01 별도 HOLD는 유지한다. GP-10 착수와 릴리즈 승인은 보류한다.

~~~text
docs/audit/audit_report_79.md를 현행 spec·GP-9 계약 및 실제 코드와 대조하세요.
A79-IMP-01은 양 UI에서 &1006의 마지막 숫자가 Enter 전에 실행되는 실패부터 고정하세요.
A79-IMP-02는 직접 이동·# 사전·버튼 사전의 동일한 Move West와 장검 자동 획득을 비교하세요.
입력 초과와 초점 복귀 경계를 문서에 먼저 확정하고, 실제 중단·단회 재실행·저장과 재생 호환성을 유지하세요.
두 건의 수정 전후 실창·ConPTY 결과와 저장 증거를 남겨 GP-9 재감사를 요청하세요. GP-10은 보류합니다.
~~~
