# AIHack 감사 85 · GP-12 상호작용과 자연 공급 독립 감사

2026-12-16 16:25 KST · Windows x64 · HEAD `eec04391f8bb0f8bc621acfed170a744b46eb6be` 위 감사 시작 작업본

**GP-12 HOLD · GP-13 착수 보류.** 아이템 23종의 자연 획득과 이번 단계의 효과·연동은 확인됐다. 신규 Kick으로 이동한 물품의 이름과 수량이 이력에서 사라지고, Force·Untrap의 상자 행은 공개 상태로 검색되지 않는다. 같은 표본에서 물품 이동과 소유권은 정확했다.

|ID|심각도·상태|판정 근거|
|---|---|---|
|A85-IMP-01 · NH031|Major · Needs Fix|서로 다른 물품 묶음을 선택해도 결과와 저장 후 이력이 동일하다. GP-2의 물품 이력 계약을 충족하지 못해 이번 단계를 차단한다.|
|A85-IMP-02 · NH022·087|Minor · Needs Fix|상자와 도구의 공개 상태가 보이는데 상태 필터를 적용하면 상자 행만 사라진다. 이름으로는 선택할 수 있다.|

## 1. 범위와 기준

[감사 84](audit_report_84.md), [GP-12 계약 및 코더 보고](../gameplay/GP-12.md), [H 기능표](../gameplay/GP-8_14_scope.csv), [공급표](../gameplay/GP-12_supply.csv), [CAT 원장](../gameplay/A50_CAT_01.csv), [로드맵](../GAMEPLAY_EXPANSION_ROADMAP.md#L53), [spec](../../spec.md#L1040)·[기존 물품 이력](../../spec.md#L15), [화면 계약](../../designs.md#L523), [캠페인](../campaign_spec.md#L457)을 대조했다. AGENTS.md §4·16, AI_AUDIT_DOC_STANDARD.md §3.1·7~9·13~14를 적용했다. 원작 전체의 동등성은 범위 밖이다.

감사 84 기준 기존 변경 26파일의 원본, 코더 검증 입력 424개, 증거 ZIP 416파일과 감사 84 보존본 130파일을 확인했다. 입력 목록과 해시가 일치하는 Windows release 실행파일을 사용했다. 제품 코드·시험·설정·원장·구현 문서는 수정하지 않았다.

## 2. Pass 1 · 신규 지적과 재감사 기준

### A85-IMP-01 · Kick으로 이동한 물품을 이력에서 구별할 수 없음

**담당 공통 Rust 상호작용·물품 이력.** [spec의 GP-2 계약](../../spec.md#L15)과 [화면 계약](../../designs.md#L13)은 이동한 물품의 당시 공개 명칭과 실제 수량을 보존한다. [GP-12의 비공개 경계](../gameplay/GP-12.md#L50)는 미관측 착지 좌표와 원인에 적용된다. 클릭 전에 이미 공개된 출발 물품을 기록할 수 있다.

**통제 재현** · 시드 42 기사 (8,4)의 동쪽 (9,4)에 돌 3개와 식량 2개를 함께 놓은 floor.json을 두 번 읽었다. 각 사전 행의 토큰으로 하나씩 확정하고, 제출된 명령과 결과를 직접 세션에서 대조한 뒤 저장·재개했다.

|선택한 공개 행|행동 뒤 (9,4)|행동 뒤 (10,4)|복원된 공개 결과|
|---|---|---|---|
|Kick East #1 · rock x3|식량 2|돌 3|You kick the stack away.|
|Kick East #2 · food ration x2|돌 3|식량 2|You kick the stack away.|

양쪽의 item_notes는 비어 있었고 전체 공개 로그가 동일했다. 별도 Desktop WebView2에서도 첫 행을 클릭하고 저장·재개한 뒤 M을 열었다. 실제 저장은 돌을 선택한 Rust 사본과 구조가 일치했고 M에는 위 일반 문장만 있었다. 양 UI 공통 데이터에서 처음부터 구별 정보가 빠졌다. 전체 신규 물품 차기 성공 경로에서 이력이 유실되므로 Major로 판정한다. 물품 자체의 소실이나 오선택은 확인되지 않았다.

**원인** · [사전](../../crates/aihack-runtime/src/adapter/field.rs#L1183)은 방향·순번·공개 물품을 표시한다. [상호작용](../../crates/aihack-runtime/src/session/interaction.rs#L51)은 KickItem의 보충 설명을 None으로 두고 [성공·반동](../../crates/aihack-runtime/src/session/interaction.rs#L94)에 일반 메시지만 만든다. [기존 물품 설명](../../crates/aihack-runtime/src/session/item_history.rs#L18)은 행동 전 바닥 이름과 전량을 구할 수 있다.

**시정과 종결** · 행동 직전의 공개 이름·바닥 출처·실제 전량을 해당 사건에 연결한다. 막힘·반동은 시도 대상과 실제 미이동을 구별한다. 사전 거절은 무턴·무소비로 유지한다. 기존 이력 검증을 전반적으로 완화하지 말고 필요한 사건 경계만 허용한다. 같은 두 행을 각각 실행한 후 Classic·Desktop M, 재개와 전체 재생에서 서로 다른 이름·수량이 유지되고 미관측 좌표·개체 ID가 출력되지 않아야 한다.

### A85-IMP-02 · Force·Untrap의 상자 행에서 상태 검색 누락

**담당 공통 명령 사전.** [GP-8 대상 규칙](../gameplay/GP-8.md)과 [공개 상태 검색 계약](../../designs.md#L503)을 적용했다. 잠긴 문과 발견한 함정 표본에 각각 공개 Blessed 도구와 Uncursed 잠금 상자를 함께 준비했다.

|명령|필터 없음|Blessed|chest|chest Blessed / chest Uncursed|
|---|---:|---:|---:|---:|
|Force|문·상자 2행|문 1행|상자 1행|각 0행|
|Untrap|바닥 함정·상자 2행|바닥 1행|상자 1행|각 0행|

Classic 80×24 실제 키 이벤트·프레임과 Desktop 640×480 실창에서 일치했다. 상자 행을 상태 필터 없이 선택하면 엔진은 정상 처리했다. [행 생성](../../crates/aihack-runtime/src/adapter/field.rs#L1241)에서 상자만 [Page::add](../../crates/aihack-runtime/src/adapter/field.rs#L52)를 통해 buc=None으로 기록한다. [Classic](../../apps/aihack-tui/src/tui/directory.rs#L55)과 [Desktop](../../apps/aihack-desktop/src/Directory.tsx#L63)은 상태 단어를 이 필드로 비교한다.

**시정과 종결** · 다중 대상 중 상태 검색 기준을 명시한다. 도구의 저주가 실패를 결정하고 문·바닥 행도 도구 기준이므로 상자 행에도 해당 도구의 공개 ItemFacts를 연결하는 안을 권한다. 반대 상태의 상자와 도구를 함께 놓고 소지·발밑 양쪽에서 일치·불일치·미상·취소·실제 대상과 비용을 확인한다. 숨은 상자 함정만 바꾼 쌍의 사전은 계속 같아야 한다. 기존 GP-8 종결은 유지한다.

## 3. H 16개 실행 경계

|조사ID|판정|
|---|---|
|NH005 Apply·NH022 Force|열쇠와 강제 개방 차이, 문·지정 상자, 실패 도구 소모·함정 피해·미결제 거절과 낡은 토큰 대조 통과. 상자 필터는 A85-IMP-02|
|NH087 Untrap·NH060 Search|공개 전 후보 없음, 발견 후 반복 중단, 해체·실패·복원 통과. 상자 필터는 A85-IMP-02|
|NH011 Close·NH041 Open|생물·물품 점유 시 닫기 거절, 문 변경 후 시야·기억 갱신 통과|
|NH031 Kick|단일 개체 이동, 미결제 거절, 막힘 반동 통과. 이력은 A85-IMP-01|
|NH058 Rub|점등과 구분, 꺼진 등불의 연료 1 소모·감정·재개, 빈 등불·이미 확인한 대상 거절 통과|
|NH013 Dip·NH051 Quaff·NH054 Read|정상 재료 조합과 감정·사용 분리, 상태 발동·만료 및 실물 두루마리 소비 통과|
|NH009 Cast·NH112 Zap·NH029 Invoke|기존 주문·완드·소원·유물의 관련 회귀 통과. GP-14 전용 능력과 구분|
|NH010 Chat·NH048 Pray|보이는 우호 대상·펫, 실명·상점 적대 거절, 기존 기도 시간·징벌 회귀 통과|

**집계** · 13행에서 신규 미결 없음, 2행의 명령 실행 통과·필터 보완, 1행의 이력 시정 필요. 기존 통과 단계의 전체 판정을 다시 열지 않는다.

## 4. Pass 2 · 자연 공급과 효과 독립 판정

|축|판정|범위|
|---|---|---|
|N 자연 획득|**23/23 PASS**|CAT-01~23. 시드 42의 두 직업에서 실제 입력으로 상점에 도달했다. 22종은 같은 마법사 저장에서 각각 분기하고 CAT-04는 수도승이 제조했다.|
|F 통제 효과|**19/19 PASS**|CAT-01~16·21~23. CAT-17~20은 감사 83의 지정 F 판정 유지. 누적 아이템 F 23/23|
|후속 연동|**18/18 PASS**|CAT-01~05·07~10·13~15·17~21·23. 나머지 CAT-06·11·12·16·22는 GP-14 담당|
|CAT-24 DemiLich|미판정|GP-14의 실제 조우와 관련 효과·연동을 남긴다. A50-CAT-01 전체 HOLD 유지|

1. [새 캠페인 입력](../../tests/gp12.rs)과 [분기별 사전 주문](../../tests/gp12/natural.rs)을 재실행했다. 독립 생성 저장·입력 72개가 기존 n3·n4와 바이트 단위로 일치했다. Headless release의 --replay-all로 23개 전체를 처음부터 재생했다. 최종 저장 23개가 모두 일치했다. 개별 행의 정의 ID·직업·개체·문자·수량·무게·가격·잔액·채무·후속 명령과 해시를 checked.csv에 연결했다.
2. 마법사는 110턴 354골드에서 공개 주문 행 22개를 각각 선택했다. 각 111턴에 한 개를 소유하고 채무는 0이었다. CAT-17은 180/105 과적이 되는 결과를 유지한다. 한 캠페인에서 전 종류를 동시에 확보했다는 의미는 없다.
3. 수도승은 105턴 75골드에서 106턴에 amber potion 60골드를 구매했다. 107턴 실제 두 재료로 violet potion을 제조하고 108턴 감정, 109턴 음용했다. 제조 시 환각 미발동과 음용 후 발동을 확인했다.
4. [효과 대조](../../tests/gp12/effects.rs)에서 물약의 잔여 시간과 만료, 층 이동·지도 기억, 냉기·전격·수면·독 저항, 가시성·갈등·부양·호흡, 레벨 상한 및 변신 방지를 확인했다. CAT-22의 현재 효과는 소비·회복·차단까지다. 실제 형태 변화의 PASS는 부여하지 않았다.
5. 양 UI에서 정상 경로 2개와 통제 표본 3개의 저장 10지점이 일치했다. CAT-04 제조 107턴·CAT-19 구매 111턴은 Classic → Desktop, 음용 109턴·방패 해제 113턴은 Desktop → Classic으로 재개·재저장해 4건 모두 바이트 일치했다. 23개 전체를 양 UI로 처음부터 직접 조작하지는 않았다.

## 5. Pass 3 · 공개 정보와 저장 검증

- 상점 밖에서는 주문 실행 행이 없었고, 0골드에서는 표시 22행·실행 0행이었다. 60골드인 amber potion은 59골드에서 비활성·직접 거절·저장 불변, 60골드에서 성공 후 잔액 0이었다. 미감정 행에 실제 종류가 미리 표시되지 않았다.
- 두 상자 표본 모두 내부 함정 유무만 바꿨을 때 사전 직렬화가 일치했다. 해체 성공 저장은 Disarmed(SleepingGas), 공개 관측은 Floor였다. 같은 지점을 Disarmed(Dart) 또는 일반 Floor로 바꾼 통제 저장은 모두 거절됐다.
- A85-IMP-01의 이력 보완에 미관측 착지·내부 ID를 포함하지 않는다. 이번 확인 범위에서 신규 비공개 정보 노출이나 저장 손상을 발견하지 못했다. 새 Accepted Risk는 없다.

## 6. 검증 증거와 재현

**독립 실행** · Rust 248/248 통과(GP-12 16, 기존 회귀 122, 추가 H 관련 110). WebView2 GP-12 정규 5/5, ConPTY 5경로와 양방향 재개 4건 통과. git diff --check 종료 0. 별도 kick.rs·history.mjs·filters.mjs의 실패는 위 지적에 포함했다. 코더의 334건을 독립 실행 수에 더하지 않았다.

[프로젝트 재현 절차](../gameplay/GP-12.md#L105)와 [로드맵](../GAMEPLAY_EXPANSION_ROADMAP.md)의 Cargo 환경을 사용했다. 감사 자료는 `target/v04/gameplay/GP-12/audit85/` 아래에 있다. gp12.log, cli.log, checked.csv, verify.py·verify.log, classic.log·web.log·cross.log와 n/·replay/는 공급 검증 근거다. 추가 사례는 probe.rs·extra.log, bounds.rs·bounds.log, kick.rs·kick.log, filters.log·history.log다. 실창 자료는 `target/v04/P8/webview/gp12-audit85*`에 있다.

다음은 격리 폴더에서 원 반례를 재현하는 명령이다. filters.mjs는 도구 기준안, history.mjs는 실제 공개 이름·수량 표시를 단언한다. 출력 형식이 달라지면 동등한 의미를 확인한다.

~~~powershell
$src = 'target/v04/gameplay/GP-12/audit85'
$id = "check-$([guid]::NewGuid())"
$out = "target/v04/gameplay/GP-12/$id"
New-Item -ItemType Directory -Path $out | Out-Null
Copy-Item "$src/floor.json","$src/rock.json","$src/locked-chest.json","$src/trap-chest.json" $out
$env:CARGO_TARGET_DIR = "$PWD/target/v04-desktop"
$env:AIHACK_TEST_BATCH = "gp12-$id"
node "$src/filters.mjs" "$PWD/$out"
node "$src/history.mjs" "$PWD/$out"
~~~

history.mjs의 현행 저장 대조는 감사 당시 rock.json 전체와 비교한다. 시정 후에는 새 이력으로 달라지는 필드를 분리하고 물품 위치·수량·턴·RNG를 같은 기준으로 유지한 뒤 보강된 이력을 별도 단언한다. 과거 기대 저장을 덮어쓰지 않는다.

보존 ZIP `.antigravity/archive/20261216-eec04391f8bb-GP12-Audit85/evidence.zip` 242파일, SHA-256 `525620c467ebc6df37c751dfa7e414d8738e8ea50533580982342ea573bd28e0`의 압축 검사와 원본 바이트 대조를 완료했다. 별도 release 재빌드·실물 101/103키·마우스·NumLock·IME 및 다른 OS의 검증은 제외했다. 물리 입력은 기존 지시대로 비차단이다.

## 7. 최종 판정 및 Coder Handoff

**GP-12 HOLD.** GP-1~11 PASS 및 감사 84의 두 종결을 유지한다. §4에서 확인된 공급·효과·연동은 각 축별로 기록한다. 이력·검색 시정에 영향받지 않은 자연 진행 전체를 반복할 필요는 없다. GP-13은 독립 재감사 통과 후 진행한다. 릴리즈 승인은 별도다.

~~~text
docs/audit/audit_report_85.md를 현행 spec·GP-2·GP-8·GP-12 계약과 실제 코드에 대조하세요.
A85-IMP-01은 Kick의 돌 3개·식량 2개가 같은 이력으로 남는 문제입니다. 당시 공개 명칭과 전량을 보존하고 미관측 좌표·내부 ID는 노출하지 마세요.
A85-IMP-02는 Force·Untrap 상자 행의 상태 검색 누락입니다. 도구·상자 중 필터 기준을 문서화하고 양 UI에서 반대 상태·미상·0건·취소·확정을 확인하세요.
실패 회귀부터 확보하고 수정 전후 M 이력·재개·재생과 선택 결과를 남기세요.
감사 85의 N 23·이번 F 19·연동 18 PASS를 각각 원장에 반영하고 기존 F 4건과 GP-14 미결을 보존하세요. GP-13은 보류하고 GP-12 재감사를 요청하세요.
~~~
