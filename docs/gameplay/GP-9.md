# GP-9 · 횟수 입력·재실행·자동 획득

2026-12-16 KST · [감사 78](../audit/audit_report_78.md) GP-8 PASS. A77-IMP-01·A70-IMP-01 종결, A74-IMP-01·A75-IMP-02 종결 유지. 동일 턴 저장·오류는 새 안내로 교체하고 새 기도 완료만 결과를 우선하는 경계를 보존한다. 사용자 GP-9 착수 지시와 [F 세 행](GP-8_14_scope.csv)에 한정한다. 아래 키·상한·정책은 이번 구현 결정이다. GP-10 이동 접두·여행과 A50-CAT-01 공급은 보류한다.

## 계약과 순서

1. [A75-DBG-01](GP-8_14_design.md) 채택. 지금은 숫자가 이동·목록이고 사전 복수 작업은 한 요청에서 끝난다. 횟수는 지도에서 & → 1~99 십진수 → Enter → 방향·대기(.)·탐색(s)으로 분리한다(NH121). 빈 값·0·100 이상·초과 입력은 무턴 거절한다. Esc로 취소한다. ^는 마지막 수동 성공 이동·대기·탐색 또는 명시적 소지품 음용·도구 사용·완드·투척을 현재 후보로 한 번만 재검증한다(NH120). 원 개체·위치·잔량·방향이 맞아야 한다. 합산·소멸·다른 물건·재선택 필요는 거절한다. 반복·자동 행동·재실행을 다시 기록하지 않는다. 명령 사전의 단일 실행도 같은 경계를 적용한다.
2. Rust SessionAdapter가 한 행동만 확정하고 다음 단계 식별자를 발급한다. UI는 매 결과를 그린 뒤 입력을 먼저 처리하고 다음 한 건만 요청한다. 정상 이동은 기대한 인접 칸, 정지 작업은 원위치여야 한다. 피해·위험·상태 악화·새 적·공격·함정·발견·이탈·질문·거절·무턴·종료는 후속 제출을 차단한다. 부수 획득은 부모 횟수에서 빼지 않는다. Esc·초점 상실·지도 숨김·수동 전환·저장·재조회는 미발행분 폐기, 이미 전달한 건은 재전송·취소하지 않는다. Desktop은 지연 중에도 취소를 기억하고 시간 초과 시 재조회 전까지 정지한다. 키 해제는 기존 OS 반복만 중단한다.
3. A75-IMP-01 채택. @로 게임별 자동 획득을 켜거나 끈다(NH007). 캠페인의 의도한 보행 도착 후 공개 발밑 순서를 고정하고 원 대상·수량·무게·결제·위험을 매번 재검사한다. 유료·초과·위험은 제외, 외형만 알려진 물품·용기·합산 불확실은 판단 불가로 건너뛴다. 정의 중량×전량이 여유 이하이고 빈칸 또는 공개 사실로 보장되는 합산만 허용한다. 숨은 속성을 읽어 후보를 바꾸지 않는다. 제외·미상은 직접 줍기 유지, 추가 요청·턴·난수 0. 자동 획득도 기존 한 행 PickupItem의 1턴이다. 다음 대상이 부적격해지면 부모까지 중단한다.
4. A75-DBG-02 채택. 자동 획득 토글만 게임별 선택 bool로 보존한다. 새 판·필드 없는 구판은 꺼짐, 저장 우선, 꺼짐은 직렬화 생략. 자동 진행·redo·횟수는 메모리에만 둔다. 진행 도중 저장은 마지막 확정 상태만 보존한다. 옵션은 규칙 해시에서 제외한다. 재생은 기존 ReplayLineV1에 실제 단일 제출과 결과를 순서대로 담고 GameSession에 직접 적용한다. 재생기는 옵션을 평가하지 않는다. 표시 설정 복제는 재생 목적에서 제외한다. 기존 V1·V3→V4·V2 거절, 헤더 없음·equipped-v2·resume 유지.

## 반례와 합격 기준

- 동일 공개 자루 qty1·17(80/140)은 같은 판단·안내·비용이어야 한다. 수동 획득 후 120/140·280/140은 유지한다. 빈칸 51/52·미상 BUC·여유 일치/1초과·외상 혼합과 진입 뒤 첫 획득으로 바뀐 여유를 대조한다.
- 42 기사 동쪽 세 걸음은 11,4까지 진행한다. 안전한 대기 10회는 수동 각 단계와 같다. 세 번째 위험·취소·초점 상실·지연·중복에서 네 번째 제출 0. 만료된 선택으로 다른 물건을 사용하지 않는다.
- 켬/끔 반대 재생과 도중 저장·재개에서 자동 획득 중복 0, 행동·턴·RNG·소유·채무·해시 일치. 기존 P6·P9와 양 UI 공개 입력을 검사하고 통제 표본과 정상 시작을 구별한다. 독립 감사 통과 전 GP-10을 시작하지 않는다.

**키 확정 근거** · 첫 구현에서 지도 ~가 감사 46의 무시 키 회귀와 충돌했다. 양쪽 모두 &로 확정하고 ~는 기존 지도 무시·사전 역순 동작을 유지한다. 기존 회귀는 바꾸지 않는다.

**사전 안내** · 기존 Unavailable에 남아 있던 세 이름은 별도 지도 키 도움말 주제로 바꾼다. 기존 일반 명령은 사전 단일 행 확정도 같은 실행 경계에 연결한다. 횟수·redo·자동 획득 설정은 지도에서만 입력한다. 필터 예외 편집은 후속 옵션 범위로 남긴다.

## 구현 경계

|소유자|처리와 실패 경계|
|---|---|
|[Rust 실행기](../../crates/aihack-runtime/src/adapter/flow.rs)·[사전](../../crates/aihack-runtime/src/adapter/field.rs)|기대 위치와 공개 위험, 원 개체·수량, 새 후보, 진입 시의 고정 목록으로 다음 한 단계만 정한다. 사전도 실제로 확정한 단일 명령을 넘긴다. 일반 복수 물품 작업은 기존 중단 규칙을 유지한다.|
|[세션 요청](../../crates/aihack-runtime/src/adapter/protocol.rs)|v1의 submit을 사용한다. flow:count/N/Wait·Search·방향, flow:auto·redo·stop은 UI 제어다. 다음 발행은 현재 세션·요청 순번·기대 리비전과 예약된 next 값이 모두 맞을 때만 가능하다. 취소 동기화는 턴·RNG·행동 기록을 추가하지 않는다.|
|[Classic](../../apps/aihack-tui/src/tui/mod.rs)|명령 메뉴·편집기·질문과 분리한다. 화면을 그리고 50ms 폴링에서 입력을 우선하며 180ms 이상 지난 유휴 시점에 한 건만 실행한다. 초점 보고를 켜고 잃으면 예약을 버린다.|
|[Desktop](../../apps/aihack-desktop/src/main.tsx)·[응답 관리](../../apps/aihack-desktop/src/client.ts)|화면 반영 후 180ms 간격으로 한 번만 발행한다. Esc·blur·지도 숨김·입력 전환은 타이머와 진행 권한을 폐기한다. 이미 보낸 요청은 중복 제출하지 않고 저장 요청은 결과 수신 후 처리한다. 시간 초과 시 복구 응답으로 동기화한다.|
|[저장](../../crates/aihack-runtime/src/save.rs)·[재생](../../apps/aihack-headless/src/lib.rs)|auto_pickup은 캠페인 설정이다. 판정에 들어가는 게임 상태와 분리했다. last_step은 직전 실제 단일 제출의 ReplayLineV1을 제공한다. 전용 매크로 파일이나 UI 녹화기를 추가하지 않았다. 기존 Headless 실행기로 확정 명령열을 검증한다.|

**보수적 경계** · 공통 Rust의 공개 발밑 후보 중 외형·용기·표시명만으로 단위 중량이 확정되지 않으면 건너뛴다. 52칸이면 중첩 가능한 같은 종류와 공개 BUC·강화·부식·총수량 상한까지 확인해야 한다. 빈칸이 있고 중량이 확실하면 미상 BUC 자체는 차단하지 않는다. 배고픔 150 이하·인접 적·과적·중독·마비·실명·혼란·기절·환각 상태에서는 자동 진행을 시작하지 않는다. 직접 한 번의 플레이는 기존 규칙을 따른다.

**공수 재평가** · F 기존 7~12인일 내 고유 작업 추정이다. NH121 공통 실행과 NH120 재검증은 설계 0.5~1, Rust 1~1.5, Classic 0.5~1, Desktop 1~1.5, 저장·재생 변경 0, 시험 1~1.5인일이다. NH007은 설계 0.5, Rust 0.5~1, 양 UI 각각 0.25~0.5, 저장·재생 0.5~1, 시험 1~2인일이다. 합계 7~12인일로 유지한다. GP-10 이후 같은 실행·취소 경계를 재사용하고 신규 위험 조건만 별도 산정한다. 독립 감사와 배포는 제외한다.

## 구현 검증 · 2026-12-16 KST

기준은 eec04391f8bb0f8bc621acfed170a744b46eb6be 위 감사 78 이후 작업본이다. 감사 78의 48개 파일 ZIP은 CRC와 SHA-256 `0d145e8cdbdb1a8cbc0a098df45456537e9a87993c0cffcf86f0deda5c1e63f8`을 대조했다. 이하 로그는 `target/v04/gameplay/GP-9/run1/` 기준이다.

|대상|검증 결과와 재현 근거|
|---|---|
|NH121 정상 진행|[Rust 회귀](../../tests/gp9.rs)에서 시드 42 장착 기사 동쪽 3회 (8,4)→(11,4), 안전 대기 10회와 탐색 2회 각각 수동 결과·스냅샷·관측 일치. 대기 10번째 해시 d7ba965c24bd1df8. 횟수 0·100·초과·비정규 표기 거절, 99회는 도중 중단했다.|
|NH121 중단|통제 표본의 영양 153→150에서 3/10 정지. Classic 이벤트 경로에서 3회 후 Esc 및 초점 상실 후 후속 진행 없음. [실창](../../apps/aihack-desktop/tests/gp9.mjs)에서 응답 세 번째만 지연하고 Esc·저장·시간 초과 후 복구를 순차 대조했다. 각각 턴과 리비전 3·6·9, 다음 요청 번호 5·9·13, 미발행분 0. 제어 또는 저장 요청이 1건씩 있으며 네 번째 게임 행동은 없다. 중복 next 토큰은 거절했다.|
|NH120 재실행|대기 재실행 후 다시 ^는 무턴이다. 통제 물약 2개 중 1개를 마시고 기존 e를 Z로 변경, 다른 물건에 e를 부여했다. ^는 Z의 원 개체만 소모했다. 소멸한 개체도 재사용하지 않는다. 양 UI 입력은 대기로 확인했다.|
|NH007 미확인 자루|감사 75 원본 qty1·qty17을 재구성한 뒤 바이트 비교했다. 그 사본에서 자루만 동쪽으로 옮기고 실제 이동을 제출했다. 둘 다 판단 불가, 같은 공개 화면과 안내, 후속 요청 없음. 원위치 직접 획득은 80/140→120/140·280/140, 동쪽 이동 후 각각 3턴·추출 3 및 2턴·추출 2다.|
|NH007 용량·비용|공개 관측 조립 시험은 무게 경계 10/9, 미결제 제외, 51칸 허용, 52칸 공개 합산 허용과 미상 거절을 대조했다. 실제 52칸 자연 수집은 하지 않았다. 통제 바닥에서 첫 10 획득 뒤 20의 여유가 사라지면 두 번째와 부모 이동이 멈춘다. 반복 동쪽 3회 중 돌 1개를 집으면 4턴이다. 사전 Move도 한 걸음과 획득이 서로 다른 제출이다.|
|설정·재생|통제 표본의 켬→끔과 끔→켬은 기존 Headless run_replay_to_turn에서 단일 명령열을 재생해 관측·결과 해시를 대조했다. Classic은 이동과 획득 사이 저장 후 재개해도 자동 제출 0이다. 오직 재진입할 때 다시 판단한다.|
|일반 플레이|최종 Desktop 640×480에서 새 기사로 장검을 내려놓고 @로 켰다. 동쪽 이동 후 서쪽으로 돌아와 펫과 교환하며 의도한 칸에 도착했다. 정상 교환은 보행으로 처리한다. 장검 1개가 복귀해 120/140, 4턴·추출 4. 설정을 켜도 현재 발밑 즉시 획득은 없다. web-final.log, gp9-final/auto.png 참고.|
|실제 EXE 저장 교환|Desktop 4턴 저장 → Classic 80×24 재저장 일치(00e24dcf…), &2 Enter . 후 6턴·추출 6 → Desktop 재저장 일치(9d14c504…). Classic에서 @로 끈 사본은 6턴·추출 6 유지. native-final.log·classic-final/·reverse-*/ 참고.|

**진행 중 바로잡은 항목** · gp9.log에서 이전 토큰 거절 시 직전 행동 증거를 비우던 문제를 수정해 유효성 검사 후에만 갱신한다. reg.log의 감사 46 키 충돌과 단계 판정 문구 충돌은 기존 검사를 보존하고 진입 키와 문서 표현을 고쳤다. web1.log는 180ms 사이의 6턴을 늦은 폴링이 놓쳤다. web3.log는 제품의 10초 시간 초과 전 시험이 7.5초에 종료됐다. 16ms 화면 관측과 지연 사례에 한정한 15초 대기로 수정했다. 제품 타임아웃은 변경하지 않았다.

**호환성과 범위** · scripts/check-p9.ps1의 교환 결과는 exchange.log와 `target/v04/P9/exchange-5046c2793b13421ca0ef4db9e153b352/`에 있다. 키 확정 전 빌드로 양방향 각 9지점, full·tail 재생, 비정상 6종 원본 보존 및 landing·terminal·V1·V3 복구를 검증했다. 최종 키·사전 안내 반영 후에는 위 신규 양방향 실창 교환과 v04_p9를 실행했다. P6의 2,135턴 8eb83194ee9e2b69, 692턴 b5f96ddfe3d3e8e8 회귀를 유지했다.

### 실행 기록 및 독립 감사 요청

- reg.log에서 last-reg.log의 동일 타깃을 최신 결과로 교체해 집계했다. 17개 타깃 194건 통과. 두 번째 실행은 gp7·gp8·gp9·v04_p4·v04_p6·v04_p9·r8_documentation을 포함한다. 최초 TUI 묶음 55건은 tui9.log에 있다. 최종 WebView2 gp9 3건, gp7·gp8 7건은 web-final.log·web-prior.log와 `target/v04/P8/webview/gp9-{final,prior,reverse}/`에 있다. 전수 신규 플랫폼 시험과 실물 키보드 검사는 범위 밖이다.
- Classic·Headless release와 Tauri 무번들 release, typecheck, Clippy(runtime·TUI all-targets), rustfmt·Prettier·git diff --check 통과. 저장소 루트에서 다음 명령으로 핵심 회귀를 재현한다. 산출물의 대상 디렉터리는 [로드맵](../GAMEPLAY_EXPANSION_ROADMAP.md)과 동일하다.

~~~powershell
$env:AIHACK_GP9_AUDIT = "$PWD/target/v04/gameplay/GP-8-14/audit75"
$env:CARGO_TARGET_DIR = "$PWD/target/v04-p1"
cargo test --locked -p aihack --test gp9 --test gp8 --test gp7 --test r8_documentation
cargo build --release --locked -p aihack-tui -p aihack-headless
$env:CARGO_TARGET_DIR = "$PWD/target/v04-desktop"
$env:AIHACK_TEST_BATCH = "gp9-check-$([guid]::NewGuid())"
npm --prefix apps/aihack-desktop run tauri build -- --no-bundle -- --locked
node --test --test-concurrency=1 apps/aihack-desktop/tests/gp9.mjs
node --test --test-concurrency=1 apps/aihack-desktop/tests/gp7.mjs apps/aihack-desktop/tests/gp8.mjs
& ./scripts/check-p9.ps1
python -X utf8 target/v04/gameplay/GP-9/run1/native.py $env:AIHACK_TEST_BATCH "classic-$([guid]::NewGuid())"
~~~

**보존과 판정** · `.antigravity/archive/20261216-eec04391f8bb-GP9/`의 before.zip, initial-key.zip, inputs.sha256, evidence.zip으로 기존 작업본·초기 키·검증 입력·결과를 구분했다. [감사 75](../audit/audit_report_75.md) 및 78 원본은 유지한다. GP-9 자체 검증 완료. 독립 감사에서 세 Major의 실행 경계, 입력 중단·실제 소유권·저장 교환 및 반대 설정에서 단일 행동 재생을 확인해 주십시오. GP-10은 GP-9 감사 통과 전까지 보류한다. A50-CAT-01의 24행은 계속 HOLD다.

## 감사 79 HOLD · 2026-12-16 KST

[감사 79](../audit/audit_report_79.md)의 두 Major를 시정한다. ADR-0053의 단일 실행·재생 경계, NH120 단회 재실행, 기존 GP-1~8 판정은 유지한다. GP-10은 보류한다.

1. **A79-IMP-01** · 기존 Rust 완성 문자열 검사는 키 입력 누출을 잡지 못한다. 두 UI가 세 번째 숫자에서 편집 상태를 버리는지 mix에서 &1006을 먼저 재현한다. Enter 전 모든 숫자를 편집기가 소유한다. 1~99의 선행 0 없는 정수만 확정하며 빈 값·0·초과는 Enter로 전체 거절하고 지도로 돌아간다. Backspace는 한 자리씩 삭제한다. 32자까지 수정하며 그 이상은 잘라서 승인하지 않고 Enter 거절 또는 Esc 취소로 초기화한다. Esc는 동작 대기 중에도 무턴 취소한다. S는 입력을 취소하고 저장만 한다. &9999, 수정 후 1·99, 취소 후 별도 6과 수량·메뉴 회귀까지 확인한다.
2. **A79-IMP-02** · Desktop 사전 확정에서 모달의 자동 초점 복귀가 발행 후 취소 신호로 처리되는지 검증한다. 새 기사로 장검을 놓고 @ → 동쪽 → 서쪽을 직접·#·버튼으로 비교한다. 자동 복귀를 제출 전에 끝내고 이후 실제 사용자 입력과 blur·지도 숨김·Esc·저장·지연 중단은 유지한다. 정상은 4턴·추출 4·장검 211 가방 1개와 발밑 0개, 동일 저장이다. 의도적 중단은 3턴·추출 3·발밑 1개다. 양쪽 모두 잔여 예약은 없다.
3. 원본 검사를 별도 경로로 재현하고 프로젝트 회귀로 고정한 다음 제품을 수정한다. 같은 입력으로 다시 검사하고 저장·재생·중복 거절을 확인한 뒤 재감사를 요청한다.

### 시정 결과 및 재감사 요청

기준은 eec04391f8bb0f8bc621acfed170a744b46eb6be 위 감사 79 작업본이다. 착수 시 이전 입력 39개의 해시와 감사 79 ZIP 56개의 CRC·SHA-256을 대조했다. 아래 로그와 비교 스크립트는 `target/v04/gameplay/GP-9/fix79/`, 실창 캡처와 격리 저장은 `target/v04/P8/webview/gp9-fix79-*/`에 있다.

**A79-IMP-01** · [Classic](../../apps/aihack-tui/src/tui/mod.rs)과 [Desktop](../../apps/aihack-desktop/src/main.tsx)의 숫자 편집 상태를 Enter·Esc까지 유지한다. 초과한 자리를 포함해 Backspace로 지운다. 33번째 자리는 초과 표시로만 남겨 긴 입력을 일부 잘라 실행하지 않는다. S는 미확정 입력을 버리고 저장한다.

|mix 사본|위치|턴 / 추출|Desktop 리비전 / 다음 요청|저장 SHA-256 앞 12자|
|---|---|---|---|---|
|수정 전 &1006|9,4|1 / 1|1 / 2|63e5adb9e84a|
|수정 후 &1006|8,4|0 / 0|0 / 1|ba57f80deb4f|
|수정 후 &9999 Enter|8,4|0 / 0|0 / 1|Classic 최초 저장 일치|
|수정 후 초과 입력 → Esc → 별도 6|9,4|1 / 1|1 / 2|Classic 동쪽 한 걸음 일치|

- classic-red·digits-red·rust-red·reg-red에서 실제 누출 실패를 먼저 확보했다. classic-green·prior·web-keys·compare에서 수정 전후 양쪽 실행파일 저장을 바이트 대조했다. 저장 호출 자체는 별도 요청이다. 표의 요청 번호는 숫자 입력 직후 기준이다.
- [키 회귀](../../tests/gp9.rs) 및 [WebView2](../../apps/aihack-desktop/tests/gp9.mjs)에서 빈 값·0·01·33자리 거절과 &1006에서 세 자리 삭제 후 1회 실행, 99회 확정 후 중단을 확인했다. 99회 전부 소진은 시험하지 않았다.

**A79-IMP-02** · 기존 호출 요소 복원은 [Modal](../../apps/aihack-desktop/src/Panels.tsx)이 담당한다. 사전 확정에서만 flushSync로 모달 닫기와 복귀를 마친 뒤 submit한다. 자동 초점 복귀 이벤트를 억제하거나 일정 시간 사용자 중단을 무시하지 않는다. Rust 실행기·취소 처리·저장·재생은 수정하지 않았다.

|시드 42 새 기사 서쪽 복귀|턴 / 추출|장검 211 가방 / 바닥|저장 SHA-256 앞 12자|
|---|---|---|---|
|수정 전 직접·#|4 / 4|1 / 0|00e24dcfed89|
|수정 전 버튼|3 / 3|0 / 1|b26a57a1b03c|
|수정 후 직접·#·버튼|4 / 4|1 / 0|00e24dcfed89|
|수정 후 버튼 → 3턴에 Tab으로 실제 초점 전환|3 / 3|0 / 1|b26a57a1b03c|

- direct-red·keys-red·plain-red·reg-red가 수정 전 대조다. prior.log의 실제 이벤트 순서는 호출 버튼 복귀 → 3턴 next-4 → 4턴 자동 획득이다. web.log에서 도착 뒤 완료 및 사용자 중단 모두 예약 없음과 소유권을 확인했다. compare.py에서 새 저장 세 개와 기존 정상 경로의 바이트 일치, 의도적 중단과 기존 3턴 저장의 일치를 확인했다.
- focus.mjs는 1100→800 축소로 지도 숨김, 별도 프레임에 실제 초점을 옮겨 발생한 WebView2 최상위 blur(isTrusted=true)를 확인했다. 각각 대기 1회 후 중단했다. 데스크톱 앱 간 Alt+Tab 실물 시험은 하지 않았다. web-keys.log에서 Esc·세 번째 응답 지연 중 저장·시간 초과 복구 시 3·6·9턴 정지와 중복 미실행을 확인했다. prior.log의 NH120은 문자 재배정 후 원 물약만 소비하고 두 번째 ^는 무턴이다.

**검증** · Windows Classic 및 Tauri 무번들 release 빌드, 타입 검사, Clippy(TUI all-targets), rustfmt, Prettier, git diff --check 통과. reg.log의 gp7·gp9·save_load·save_validation·v04_p4·v04_p7·v04_p9 103건과 문서 14건을 합쳐 Rust 117건 통과. docs.log의 gp9 재실행과 자식 잠금 시험은 중복 집계하지 않았다. GP-9 실창 7건 및 같은 모달을 경유하는 GP-8 기도 버튼 1건 통과. 기존 P6 전 구간과 P9 양방향 전 구간은 이번에 다시 실행하지 않았다.

**재현** · 위 GP-9 빌드 절차로 최신 EXE를 준비한다. 루트에서 `cargo test --locked -p aihack --test gp9 --test gp7 --test v04_p9 --test v04_p7 --test v04_p4 --test save_load --test save_validation --test r8_documentation`을 실행한다. [감사 79 §5](../audit/audit_report_79.md)의 새 폴더·배치명을 사용해 원본 recheck.py, digits.mjs, routes.mjs, plain.mjs, redo.mjs를 실행한다. 추가 검사는 fix79/green.py와 fix79/digits-check 디렉터리(수정 전 저장)를 recheck.py 실행 폴더와 별개의 같은 깊이 새 폴더로 복사해 green.py를 실행한다. 같은 빌드에서 `node --test --test-concurrency=1 apps/aihack-desktop/tests/gp9.mjs`로 정규 회귀를 실행한다. compare.py는 이번 배치에 대한 검산 전용이다.

**독립 재감사 요청** · A79-IMP-01·02의 동일 실패 표본과 정상·의도적 중단 대조를 확인해 주십시오. 초기 입력은 `.antigravity/archive/20261216-eec04391f8bb-GP9-fix79/before.zip`, 시정 증거는 같은 폴더의 inputs.sha256과 evidence.zip에 보존한다. GP-9 자체 시정 완료, 독립 판정까지 HOLD. GP-10과 배포는 보류한다.

**최종 판정** · [감사 80](../audit/audit_report_80.md) GP-9 PASS. A79-IMP-01·02 종결. gp9-count 최초 묶음 6/7과 재시도 기록을 유지하고 A80-DBG-01은 GP-10에서 시험 순서를 보완한다.
