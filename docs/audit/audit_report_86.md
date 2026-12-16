# AIHack 감사 86 · GP-12 독립 재감사 #1

2026-12-16 16:57 KST · Windows x64 · HEAD `eec04391f8bb0f8bc621acfed170a744b46eb6be` 위 감사 시작 작업본

**GP-12 PASS. [감사 85](audit_report_85.md)의 HOLD를 해제한다.** Kick의 물품명과 수량이 저장·재개 후에도 구분된다. Force·Untrap의 소지·발밑 상자 검색은 도구의 공개 상태를 사용한다. 신규 제품 차단 항목은 없다. GP-13은 별도 착수 지시 후 진행할 수 있다.

|ID|판정|독립 근거|
|---|---|---|
|A85-IMP-01 · NH031|Major · Verified · 종결|돌 3개와 식량 2개의 재개 M이 구별된다. 감사 85 저장 대비 item_notes만 달라졌다.|
|A85-IMP-02 · NH022·087|Minor · Verified · 종결|상반된 상태와 미상 도구를 사용한 소지·발밑 8건에서 선택한 상자만 변경됐다.|
|A86-DBG-01|Minor · Needs Fix · Known Issue|Desktop 취소 회귀가 잘못된 위치에서 이력을 비교한다. 실제 화면 전체와 저장 보존은 별도 시험으로 확인했다.|

## 1. 기준과 범위

[감사 85 §2·§7](audit_report_85.md), [GP-12 시정 계약](../gameplay/GP-12.md#L131), [spec](../../spec.md#L1045)·[물품 이력 기준](../../spec.md#L15), [화면 계약](../../designs.md#L523), [기능표](../gameplay/GP-8_14_scope.csv)와 [공급 원장](../gameplay/A50_CAT_01.csv)을 실제 코드·기존 표본에 대조했다. AGENTS.md §4·16, AI_AUDIT_DOC_STANDARD.md §3.1·7~9·16에 따라 원래 결함과 영향받는 실행·공개·저장 경계에 집중했다.

직전 감사 기준 기존 변경 15파일의 원본, 코더 검증 입력 해시 145개, 시정 증거 ZIP 138파일 및 감사 85 보존본 242파일이 일치했다. Classic·Desktop·Headless는 해시를 확인한 Windows release 실행파일을 사용했다. 제품 소스·시험·설정·원장은 변경하지 않았다.

## 2. Pass 1 · A85-IMP-01 물품 차기 이력

[상호작용 처리](../../crates/aihack-runtime/src/session/interaction.rs#L51)가 행동 직전의 [공개 이름과 실제 전량](../../crates/aihack-runtime/src/session/item_history.rs#L32)을 얻어 해당 결과 메시지에 붙인다. 성공·반동의 원시 사건, 턴 처리, 저장 필드의 형식은 유지했다.

감사 85의 floor.json을 복사해 동쪽 한 칸에 있는 두 묶음을 각각 독립 선택했다. 두 경우 모두 0→1턴, 누적 RNG 추출 1회다.

|선택|출발 칸에 남은 물품|이동한 전량|재개 M에 남은 설명|규칙 해시|
|---|---|---|---|---|
|돌|식량 2|돌 3|`floor rock x3`|a0398663cfc5b8c4|
|식량|돌 3|식량 2|`floor food ration x2`|21a796830ea304be|

- Classic의 화면 버퍼·ConPTY와 Desktop 640×480 실창에서 저장 후 다시 열어 M 이력을 확인했다. 표시 문장에 착지 좌표와 내부 ID가 없었다.
- 감사 85의 rock.json·food.json과 이번 저장의 차이는 두 경우 모두 item_notes 하나였다. 구형 두 저장은 각각 빈 기록으로 전체 재생하고 다시 저장해 이전 이력이 소급 변경되지 않음을 확인했다.
- [반동·미결제 회귀](../../tests/gp12/interactions.rs#L277)에서 막힌 경우 실제 이동 없이 HP 1 감소와 시도한 물품 설명이 남았다. 미결제 거절은 저장 전체가 같았다.

## 3. Pass 1 · A85-IMP-02 상자 사용 도구 검색

[공통 사전](../../crates/aihack-runtime/src/adapter/field.rs#L1241)이 상자 행에 사용 도구의 공개 ItemFacts를 전달한다. 감사 85 원본 filters.mjs와 locked-chest.json·trap-chest.json에서 두 명령 모두 `chest Blessed`가 0→1행으로 바뀌었다. 상자 자체의 Uncursed는 일치 조건에서 제외됐다.

[추가 회귀](../../tests/gp12/interactions.rs#L507)에서는 소지 상자와 발밑 상자를 동시에 넣었다. Force·Untrap 각각 도구가 공개 Blessed일 때는 Blessed, 미상일 때는 BUC?로 두 상자를 모두 찾았다. Pack 또는 Floor를 추가하면 1행, 반대 상태는 0행이었다. 8개 조합 모두 직접 명령과 사전 입력의 저장 결과가 같았다.

- Force는 잠금 해제·함정 발동 후 2턴·누적 추출 5회, Untrap은 해체 후 2턴·누적 추출 3회였다. 실행 전후 두 상자의 위치를 대조했고 선택한 상자만 상태가 바뀌었다.
- 숨은 함정 여부만 바꾼 쌍은 사전 직렬화가 동일했다. 미상 도구의 실제 상태가 검색 결과로 노출되지 않았다.

## 4. Pass 2 · 검증 결과와 남은 시험 문제

|독립 실행|결과|
|---|---|
|Rust 통합|121/121. GP-12 상호작용·효과 17, GP-11 23, GP-2 25, GP-7 19, GP-8 3, 문서 14, 재생 3, 저장 검증 13, P9 4|
|Desktop WebView2|[시정 시험](../../apps/aihack-desktop/tests/gp12-audit85.mjs)에서 Kick 2건과 상자 8건 통과. 감사 85 원본 필터와 추가 취소 대조도 통과|
|Classic|80×24 이벤트·프레임 10건과 실제 ConPTY 대표 4건 통과. 돌·식량·미상 도구의 발밑 상자 2건 모두 Desktop과 저장 바이트 일치|
|Headless release|통제 시작 저장과 실제 한 행 기록으로 --replay-all 10/10. Desktop과 최종 저장 바이트 일치. 구판 2건 보존 확인|

### A86-DBG-01 · 취소 이력 비교가 실제 로그를 읽지 않음

**Minor · Needs Fix · 비차단 · 담당 Desktop 시험 코더.** [gp12-audit85.mjs 81~82행](../../apps/aihack-desktop/tests/gp12-audit85.mjs#L81)은 `canceled.log`와 `before.log`를 비교한다. [응답](../../crates/aihack-runtime/src/adapter/protocol.rs#L123)에서 이력은 [view.log](../../crates/aihack-runtime/src/adapter/view.rs#L262)에 있어 현재 비교는 양쪽 모두 undefined여도 통과한다. 턴 비교와 이후 확정 저장 대조는 유효하다.

독립 cancel.mjs는 미상 도구로 발밑 상자를 선택하고 필터를 Uncursed로 바꿔 0행을 만들었다. 확정 비활성·Enter 무실행·Esc 후 `view.log`가 실제 배열임을 확인하고 전체 view·리비전·턴·저장 파일을 비교했다. 턴 1·리비전 0과 저장이 유지됐다. 다음 요청 번호 1→2는 사전 조회 1건이다. 제품 동작을 직접 확인해 단계 통과를 막지 않는다.

**보완 기준** · 해당 시험의 다음 수정에서 같은 세션의 `canceled.view.log`와 `before.view.log` 또는 전체 view를 비교한다. 이력 필드가 없거나 취소 후 이력 한 줄이 달라지면 시험이 실패해야 한다.

## 5. Pass 3 · 공개 정보·원장·보존 범위

GP-2·GP-8의 기존 공개 투영을 재사용한다. 물품 설명과 상자 검색 변경으로 숨은 좌표·실제 미상 상태·함정 정보가 새로 노출된 증거는 없다. 기존 저장 및 재생 검증기를 완화한 변경도 없다. 신규 Accepted Risk는 없다.

[감사 85 §4](audit_report_85.md#L1)의 독립 결과와 checked.csv, [CAT 원장](../gameplay/A50_CAT_01.csv)을 ID별로 대조했다. 이번 두 코드 변경은 주문·조합·기존 자연 획득 입력열에 영향을 주지 않아 23종 전체를 재실행하지 않았다.

|축|유지 판정|
|---|---|
|아이템 자연 획득 N|CAT-01~23 감사 85 PASS 23건|
|통제 효과 F|감사 85의 19건과 감사 83의 CAT-17~20 4건으로 아이템 23종 PASS|
|후속 연동|감사 85 PASS 18건. CAT-06·11·12·16·22는 GP-14 미판정|
|CAT-24 DemiLich|자연 조우·통제 효과·연동 모두 GP-14 미판정. A50-CAT-01 전체 HOLD 유지|

GP-12의 H 16행은 감사 85에서 신규 미결이 없던 13행과 이번에 시정된 3행을 합쳐 단계 기준을 충족한다. 원장과 로드맵의 판정 반영은 코더에게 인계한다.

## 6. 재현과 증거

루트에서 [시정 회귀 절차](../gameplay/GP-12.md#L166)의 GP12_A85_INPUT과 GP12_H_CAPTURE를 사용했다. 이번 감사 폴더는 `target/v04/gameplay/GP-12/audit86/`이다. 아래 절차는 보존된 cases를 이용해 격리 사본에서 독립 검사만 반복한다.

~~~powershell
$a = 'target/v04/gameplay/GP-12/audit86'
$id = "repeat-$([guid]::NewGuid())"
$out = "target/v04/gameplay/GP-12/$id"
New-Item -ItemType Directory -Path $out | Out-Null
Copy-Item "$a/cases" $out -Recurse
Copy-Item "$a/native.py","$a/replay.py","$a/locked-chest.json","$a/trap-chest.json" $out
python -X utf8 "$out/replay.py" replay
python -X utf8 "$out/native.py" native
$env:CARGO_TARGET_DIR = "$PWD/target/v04-desktop"
$env:AIHACK_TEST_BATCH = "gp12-$id"
node target/v04/gameplay/GP-12/audit85/filters.mjs "$PWD/$out"
node apps/aihack-desktop/tests/gp12-audit85.mjs "$PWD/$out/cases" "$PWD/$out"
node "$a/cancel.mjs" "$PWD/$out"
~~~

targeted.log·reg.log·original-filters.log·web.log·native.log·replay.log·cancel.log와 verify.py·verify.log를 보존했다. 실창 자료는 `target/v04/P8/webview/gp12-audit86*`이다. 보존본 `.antigravity/archive/20261216-eec04391f8bb-GP12-Audit86/evidence.zip` 139파일의 SHA-256은 `f001aa1ba542405c385e0e2dbf1ea6eaf12c778f719aabc70b8cdb8416d160b3`다. 압축 검사와 원본 바이트 대조를 완료했다.

git diff --check 종료 0이다. 별도 release 재빌드·타 OS·전체 P9 실창 릴레이는 제외했다. 물리 키보드·마우스·NumLock·IME는 기존 지시대로 미실시·비차단이다.

## 7. 최종 판정과 Coder Handoff

**GP-12 PASS.** GP-1~11 통과를 유지한다. 릴리즈 승인과 GP-14 잔여 판정은 별도다.

~~~text
docs/audit/audit_report_86.md를 현행 spec·GP-12 계약·실제 코드에 대조하세요.
GP-12 PASS와 A85-IMP-01·02 종결을 로드맵·기능표·인계서에 반영하고 기존 CAT 판정을 보존하세요.
A86-DBG-01은 Desktop 취소 시험에서 실제 view.log 또는 전체 view 비교로 보완하세요. 비차단입니다.
GP-13은 별도 착수 지시 후 docs/gameplay/GP-13.md에 J 8행의 명명·기록·옵션·키 충돌·복원 기준을 먼저 정리하세요. GP-14 연동 5종과 CAT-24는 별도 추적하세요.
~~~
