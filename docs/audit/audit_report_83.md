# AIHack 감사 83 · GP-11 장비 운용 독립 감사

2026-12-16 14:38 KST · Windows x64 · HEAD `eec04391f8bb0f8bc621acfed170a744b46eb6be` 위 감사 시작 작업본

**GP-11 HOLD · GP-12 착수 보류.** 실제 이도류에 사용 중인 보조 장비가 일반 저주 해제 대상에서 빠진다. 또 같은 턴의 마지막 장비 변경까지 재현할 종료 기준이 없다. 양 UI에서 만든 직접 저장은 일치했고, 동일한 행동열을 Headless로 재생했을 때만 마지막 이도류 설정이 달라졌다.

|ID|심각도·상태|판정 근거|
|---|---|---|
|A83-IMP-01 · NH086|Major · Needs Fix|활성 보조 장비를 저주한 뒤 일반 저주 해제 두루마리가 소모돼도 저주가 남고 이도류 해제가 거절된다.|
|A83-DBG-01 · NH086·053·097|Major · Needs Spec Clarification|목표 턴과 마지막 제출 사이의 차이를 처리할 계약이 빠졌다. 실제 2턴 장비 상태를 만든 5개 명령 중 4개만 재생한 뒤 정상 종료했다.|
|CAT-17~20|통제 효과 F · Verified|각 행의 지정된 효과를 독립 확인했다. 자연 공급 N과 획득 후 연동은 미판정으로 유지한다.|

## 1. 범위와 기준

[감사 82](audit_report_82.md), [GP-11 계약 및 구현 보고](../gameplay/GP-11.md), [E 11행](../gameplay/GP-8_14_scope.csv), [132종 대조표](../gameplay/GP-11_items.csv), [공급 원장](../gameplay/A50_CAT_01.csv), [로드맵](../GAMEPLAY_EXPANSION_ROADMAP.md#L47), [spec](../../spec.md#L1030), [캠페인 DEF-10](../campaign_spec.md#L198), [ADR-0055](../../DESIGN_DECISIONS.md#L1202), [결정안 §3](../gameplay/GP-8_14_design.md#L99)을 실제 코드·저장·입력과 대조했다. AGENTS.md §4·16 및 AI_AUDIT_DOC_STANDARD.md §3.1·7~9·13~14를 적용했다. 신규 한 쌍과 이도류의 범위는 현행 GP-11 문서와 ADR에 기록된 채택 결정을 기준으로 했다.

기존 변경 29파일의 원본을 코더 before 계열 ZIP과 play-menu-before.rs로 확인했다. 입력 해시 74개, 코더 증거 143파일 및 감사 82 보존본 86파일이 일치했다. Classic·Desktop·Headless는 입력 목록과 일치하는 최종 Windows release 실행파일을 사용했다. 제품 코드·시험·설정·구현 문서는 변경하지 않았다.

## 2. Pass 1 · A83-IMP-01 활성 보조 장비의 저주가 해제되지 않음

**담당 공통 Rust 장비·효과 처리 · GP-11 재감사 전 시정.** [장비 사전](../../crates/aihack-runtime/src/adapter/field.rs#L574)은 보관 중인 Secondary와 활성 Off hand를 구분한다. [이도류 전투](../../crates/aihack-runtime/src/session.rs#L905)는 활성 보조를 실제 공격에 사용하며 [해제 판정](../../crates/aihack-runtime/src/gear.rs#L150)은 보조가 저주됐으면 전환을 막는다. [캠페인 계약](../campaign_spec.md#L198)에 따르면 일반 RemoveCurse는 장착품, 축복된 경우는 가방 전체가 대상이다.

### 독립 재현과 영향

시드 42 기본 기사 사본에 저주되지 않은 망치 228, 저주된 물 229, 저주 해제 두루마리 230을 준비했다. 방패 해제 후 Secondary를 지정하고 Twoweapon을 켰다. 망치에 대한 Dip과 Read는 모두 현재 후보로 확인했다. 저주를 직접 장비에 써 넣지 않고 실제 Dip으로 발생시켰다.

1. Desktop 640×480에서 active.json을 불러와 # Dip으로 f 망치를 g 물에 담갔다. 2턴에 망치가 Cursed로 바뀌고 이도류가 유지됐다. 저장 후 재개했다.
2. # Read에서 h 일반 저주 해제 두루마리를 읽었다. 3턴에 두루마리가 소모되고 도움을 받았다는 안내가 나왔다. 저장에는 활성 보조의 저주가 남았다.
3. 다시 불러와 # Twoweapon의 Disable을 선택했다. 0/1 완료·0턴 거절로 이도류를 끄지 못했다. 읽은 직후와 거절 후 재저장 SHA-256은 모두 `0a314ddbeaef0e39f1426b2d9d0e8046141db81e0de3efb44fc9904c58925c1d`이다.

|같은 망치의 상태|사용한 두루마리|관측 결과|판정|
|---|---|---|---|
|주무기, 이도류 켬|일반|저주 해제, 토글 가능|대조 통과|
|보조 보관, 이도류 끔|일반|저주 유지, 보관 해제 가능|대조 통과|
|활성 보조|일반|저주 유지, 토글 거절|실패|
|활성 보조|축복|저주 해제, 토글 가능|대조 통과|
|활성 보조|저주|저주 유지, 토글 거절|대조 통과|

**원인** · [일반 두루마리 분기](../../crates/aihack-runtime/src/systems/items.rs#L1232)가 [uncurse_equipped_items](../../crates/aihack-runtime/src/systems/items.rs#L1306)를 호출한다. 이 함수가 순회하는 [기존 10개 슬롯](../../crates/aihack-core/src/domain/inventory.rs#L156)에는 활성 secondary가 없다. [동일 효과의 주문](../../crates/aihack-runtime/src/systems/spells.rs#L645)도 같은 함수를 호출한다. 주문 경로는 정적 확인이며 실제 시전 결과는 미검증이다. 축복된 두루마리로 복구할 수 있으므로 영구 진행 불능으로 판정하지 않는다.

**시정 및 종결 기준** · 효과 대상 산정에서 dual이 켜진 실제 보조 개체만 포함한다. 비활성 보조와 준비 묶음은 일반 해제에서 제외하고, 기존 중복 장착·AC·저주 물품의 무단 해제 방지를 보존한다. 위 다섯 조건과 공통 함수의 주문 경로에서 소비·상태 공개·토글·저장 재개를 대조한다. 저주 상태에서 강제로 토글을 허용하는 수정은 피한다.

## 3. Pass 2 · A83-DBG-01 마지막 무턴 장비 명령의 재생 종료 경계

**담당 설계·Headless 및 재생 검증 · GP-11 재감사 전 결정 필요.** [GP-11 기록 기준](../gameplay/GP-11.md#L49)은 같은 턴의 준비·토글을 명령 순서로 구분한다. [기존 재생](../../spec.md#L863)은 소비한 명령 구간을 검증하고, [공통 결정안](../gameplay/GP-8_14_design.md#L99)은 같은 턴의 여러 경계나 종료 위치를 보존할 수 없을 때 판별·호환 정책을 정하도록 한다.

### 실제 장비 사본 대조

프로젝트의 equipment 표본에서 Secondary 228 → Swap → Quiver 230 → 방패 해제 → Dual을 제출했다. 각 결과를 SessionAdapter의 last_step으로 기록했다. 다섯 명령 뒤 Rust 저장을 역직렬화해 비교하면 Classic equip-0.json과 전체 구조가 일치한다. Classic과 Desktop의 해당 시점 실제 저장 해시도 일치한다.

|대조|제출 수|턴 / RNG 추출|주·보조·준비|이도류|규칙 해시|
|---|---:|---:|---|---|---|
|실제 명령열 완료|5/5|2 / 2|228·211·230|켜짐|003bd1a810e57d74|
|Headless 목표 2턴|4/5|2 / 2|228·211·230|꺼짐|8c9aa8af8283ff25|
|같은 입력으로 목표 3턴|기록 소진|2턴에서 종료|출력 저장 없음|판정 불가|종료 코드 1|

[재생 루프](../../apps/aihack-headless/src/lib.rs#L109)는 목표 턴에 도달하면 다음 줄을 읽기 전에 멈춘다. [release CLI](../../apps/aihack-headless/src/main.rs#L271)도 동일하다. 목표 2턴에서 종료 코드 0은 **기존 턴 기준의 성공**이다. 이 결과로는 2턴 마지막 장비 상태까지 검증할 수 없다. 실제 재생 파일에는 다섯 번째 명령과 해시가 있다. 저장 자체의 손상이나 명령 직렬화 누락으로 분류하지 않는다.

별도 대조에서 시작 직후 Secondary 1건은 목표 0턴에서 0건, 방패 해제까지는 2/2건, 그 뒤 같은 턴 Quiver와 Dual까지는 2/4건만 처리됐다. 마지막에 Wait를 추가하면 5/5건이 일치했다. [기존 준비 시험](../../tests/gp11.rs#L241)은 턴을 쓰는 발사로 끝나 이 차이를 검출하지 못한다.

**시정 및 종결 기준** · 기존 목표 턴 재생과 별도로 확정 명령열 끝 또는 명시한 명령 순번까지 검증할 기준을 문서화하고 실행 가능한 경로와 회귀를 제공한다. 현행 줄 순서만으로 가능하다면 불필요한 형식 변경을 하지 않는다. 새 형식이 필요하면 ADR에 구판 판별·거절·복구를 명시한다. 0턴 보조 지정, 마지막 준비·토글, 실제 5행 표본이 추가 Wait 없이 원본 해시와 일치해야 한다. 마지막 줄의 결과 해시만 바꾼 시험에서는 해당 줄에서 불일치로 실패하고 원본을 보존해야 한다.

## 4. E 11행과 CAT-17~20 검산

|대상|판정과 범위|
|---|---|
|NH097 Wield·075 Swap|주·보조 교환, 맨손, 양손·방패 및 저주 거절, 기존 저장 조합 예외 통과. 마지막 무턴 보조 지정은 §3에 남음|
|NH053 Quiver·021 Fire|분리·합산·문자 변경·용기·부분 결제·마지막 소진과 재개 통과. 마지막 무턴 준비는 §3에 남음|
|NH086 Twoweapon·019 Enhance|첫 대상 사망 시 단일·이도류 모두 추출 4회, 생존 시 5회·7회. 별도 FloatingEye 대조에서 양쪽 모두 공격 1회, 마비 1, 추출 5회. 숙련 승급 통과. §2·3 미결|
|NH050 PutOn·056 Remove|명시적 오른손과 자동 왼손, 저주된 반지 해제·교체 거절과 복원 통과|
|NH094 Wear·076 TakeOff·077 Takeoffall|망토와 몸통 순서, AC·저항 복귀, 중간 저주·피격·Esc 정지·재개 통과|

[CAT 원장](../gameplay/A50_CAT_01.csv)에서 다음 판정은 지정된 **F 통제 효과에 한정**한다. CAT-18의 교환·숙련 확인과 §2의 활성 보조 저주 문제는 별도 추적한다. 원장의 N과 후속 연동은 GP-12에서 검증한다. A50-CAT-01 전체 HOLD 유지.

|ID|독립 F 판정|대조 근거|
|---|---|---|
|CAT-17|PASS|[양손·방패·교환·저주](../../tests/gp11.rs#L104) 거절 전후 저장 보존|
|CAT-18|PASS|[실제 교환 및 숙련](../../tests/gp11.rs#L132) Blunt 0→5, 승급 부족 거절과 승인 후 재개|
|CAT-19|PASS|[반사 대조](../../tests/gp11.rs#L165)에서 메두사 생존 차이 확인. 추가 시험에서 반사 방패 231과 양손 장비 229의 양방향 충돌 거절, 상태 불변|
|CAT-20|PASS|망토 착용·재개에서 저항 유지, 같은 적의 효과 차단·해제 대조|

## 5. Pass 3 · 공개 정보·호환 및 증거

[미상 저주 대조](../../tests/gp11.rs#L579)에서 보조의 숨은 BUC만 다른 사전 직렬화는 같았다. 잘못된 참조·중복 슬롯·신규 양손 충돌을 거절하고 [기존 V4 충돌 조합](../../tests/gp11.rs#L671)은 원래 장착을 유지하는 범위에서 열렸다. 기존 형식에는 생성 시점을 판별할 표식이 없다는 한계가 있다. 기존 130종과 신규 2종 및 출처 검사를 확인했다. 추가 보안 차단 사항이나 신규 Accepted Risk는 없다.

- **Rust 16타깃 202/202** · gp11 16개, gp2·6~10, AI 스키마·콘텐츠·출처·문서, 저장 복원·검증, v04_p4·p6·p9. 타입 검사 및 git diff --check 종료 0. Desktop GP-11 정규 실창 3/3. 추가 curse.mjs는 이도류 해제 단언에서 실패했다.
- **최종 실행파일 대조** · Classic 80×24 ConPTY와 Desktop 640×480 WebView2의 이도류 활성 2턴, 잔탄 1개 4턴, 소진·재개 5턴 저장 해시가 일치했다. 실제 상점에서 금화 400→370→360→350, 6턴·추출 6회 후 양 UI 저장이 바이트 일치했다. 최종 장비 저장은 `08173ab3b21d7cd0cb59cfc6de5c03fc1899b4d18d41f1a15523a3f1aedfa6c9`, 상점은 `a8bdd57e9de728847d7d222fba942f6d2b7cdae235fab2c6b171416c91770c42`다.
- 새로 생성한 장비·상점 fixture는 프로젝트의 압축 해제본과 바이트가 같다. 통제용 장비·상점·저주 표본을 자연 공급 증거에 넣지 않았다. 첫 Rust 보조 시험에서 간결한 JSON과 들여쓰기 저장을 바이트로 비교해 실패했다. 역직렬화한 전체 값으로 수정해 동등성을 재확인했다. 실제 두 UI 간 저장은 원본 바이트로 비교했다.
- 물리 키보드·마우스·NumLock·IME는 미실시·비차단이다. 별도 release 재빌드, 다른 OS와 전체 P9 실창 교환은 재실행하지 않았다. 코더의 288건을 독립 실행 수에 더하지 않았다.

## 6. 재현 및 인계

감사 자료는 `target/v04/gameplay/GP-11/audit83/`, 실창 자료는 `target/v04/P8/webview/gp11-audit83*`이다. probe.rs·extra.log·active.json·curse.mjs·curse.log와 curse-*의 단계별 저장은 §2, boundary.rs·boundary.log·runtime/dual.jsonl·dual-cli.log·runtime/dual-report.json·exceeded.log는 §3의 근거다. verify.py는 기존 실패 증거 검산용이다.

[GP-11 재현 절차](../gameplay/GP-11.md)의 환경으로 준비한다. 다음은 보존본을 건드리지 않고 저장 두 개를 재현하는 예다. 변경 후 원본 명령열의 마지막 해시와 실제 슬롯을 함께 확인한다.

~~~powershell
$a = 'target/v04/gameplay/GP-11/audit83'
$copy = "target/v04/gameplay/GP-11/recheck-$([guid]::NewGuid())"
New-Item -ItemType Directory -Path "$copy/runtime" | Out-Null
Copy-Item "$a/active.json" $copy
Copy-Item "$a/runtime/gear.json","$a/runtime/dual.jsonl" "$copy/runtime"
$env:CARGO_TARGET_DIR = "$PWD/target/v04-desktop"
$env:AIHACK_TEST_BATCH = "gp11-recheck-$([guid]::NewGuid())"
node "$a/curse.mjs" "$PWD/$copy"
$exe = "$PWD/target/v04-p1/release/aihack-headless.exe"
Push-Location $copy
try {
  & $exe --load gear.json --replay-in dual.jsonl --turns 2 --policy replay-file --save result.json --report report.json
} finally { Pop-Location }
~~~

보존본 `.antigravity/archive/20261216-eec04391f8bb-GP11-Audit83/evidence.zip`은 71파일, SHA-256 `07d7d8555ec214de9b7266f8b1919c4313e083eb46ec45aaf259de344a7210ca`이다. 압축 검사와 원본 바이트 대조를 마쳤다.

## 7. 최종 판정 및 Coder Handoff

**GP-11 HOLD.** 기존 GP-1~10 PASS를 유지한다. GP-12는 위 두 건을 재검증한 뒤 진행한다. 릴리즈는 별도 판정이다.

~~~text
docs/audit/audit_report_83.md를 현행 spec·캠페인 DEF-10·GP-11 계약과 실제 코드에 대조하세요.
A83-IMP-01은 이도류 활성 보조의 저주 해제 누락입니다. 주무기·활성 보조·보관 보조와 두루마리 상태별 실패 회귀를 먼저 고정하고 공유 주문 경로도 검증하세요.
A83-DBG-01은 마지막 무턴 장비 명령까지 재현할 종료 기준이 필요합니다. 기존 목표 턴 동작을 유지하고 0턴 및 2턴 5행 표본의 최종 상태·해시와 마지막 행 불일치 검증을 추가하세요.
CAT-17~20은 지정 F 효과만 감사 83에서 통과했습니다. N과 후속 연동은 미판정으로 보존하세요.
문서에 결정과 근거를 먼저 기록하고 수정 전후 증거를 남겨 GP-11 독립 재감사를 요청하세요. GP-12는 보류합니다.
~~~
