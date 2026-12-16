# AIHack 감사 84 · GP-11 독립 재감사 #1

2026-12-16 15:13 KST · Windows x64 · HEAD `eec04391f8bb0f8bc621acfed170a744b46eb6be` 위 감사 시작 작업본

**GP-11 PASS. [감사 83](audit_report_83.md)의 HOLD를 해제한다.** 활성 보조 장비의 저주가 정상적으로 풀렸고, 전체 명령 재생으로 직접 플레이의 최종 이도류 상태를 복원했다. 두 Major를 종결한다. 신규 차단 항목은 없다. GP-12는 별도 착수 지시 후 진행할 수 있다.

|원래 ID · 재감사 #1|판정|독립 확인|
|---|---|---|
|A83-IMP-01|Major · Verified|일반 해제와 주문은 활성 보조까지 해제했다. 비활성 보조·준비 묶음은 저주를 유지했다. Classic·Desktop의 세 단계 저장 일치|
|A83-DBG-01|Major · Verified|기존 목표 2턴은 4/5행, 전체 모드는 5/5행이다. 마지막 무턴 설정까지 적용한 결과가 감사 83 직접 저장과 바이트 일치|

## 1. 대상과 판정 기준

[감사 83의 두 반례와 종결 기준](audit_report_83.md), [GP-11 시정 계약](../gameplay/GP-11.md#L105), [spec](../../spec.md#L1036), [캠페인 DEF-10](../campaign_spec.md#L198), [ADR-0056](../../DESIGN_DECISIONS.md#L1206), [기존 재생 계약](../../spec.md#L858)을 대조했다. AGENTS.md §4·16과 AI_AUDIT_DOC_STANDARD.md §3.1·7~9·16에 따라 원래 실패와 인접 조건, 재생 실패 처리 및 기존 상태 보존을 다시 확인했다.

변경 전 ZIP 16파일을 감사 83 기준과 Git 원본에 대조했다. 시정 입력 해시 30개, 코더 증거 91파일, 감사 83 보존본 71파일의 일치를 확인했다. 원본 active.json·gear.json·dual.jsonl의 사본을 사용했다. Classic·Desktop·Headless는 시정 입력 목록과 해시가 일치하는 Windows release 실행파일이다. 감사보고서와 독립 검증 자료만 추가했다.

## 2. Pass 1 · A83-IMP-01 활성 보조의 저주 해제

[공통 해제 함수](../../crates/aihack-runtime/src/systems/items.rs#L1306)가 기존 슬롯과 함께 dual이 켜진 secondary만 순회한다. [일반 두루마리](../../crates/aihack-runtime/src/systems/items.rs#L1232)와 [주문](../../crates/aihack-runtime/src/systems/spells.rs#L645)이 이 함수를 공유한다. [저주된 보조의 전환 거절](../../crates/aihack-runtime/src/gear.rs#L150)은 유지된다.

### 원래 실패 경로

감사 83의 활성 이도류 사본으로 실제 Dip → 저장·재개 → Read → 저장·재개 → Twoweapon Disable을 실행했다. Desktop은 감사 83 원본 curse.mjs, Classic은 80×24 ConPTY에서 단계마다 별도 프로세스로 확인했다. Desktop은 640×480 WebView2다.

|행동 후|턴 / RNG 추출|망치 228|이도류|양 UI 동일 저장 SHA-256 앞 12자|
|---|---|---|---|---|
|저주된 물에 침지|2 / 2|Cursed|켜짐|8d0eca46e17a|
|일반 저주 해제 두루마리 사용|3 / 3|Uncursed|켜짐|197ed81635b8|
|이도류 해제|3 / 3|Uncursed|꺼짐|91ee55468121|

저주 직후 저장은 감사 83과 동일했다. Read 후 두루마리 230은 소모됐고 보조 참조 228은 유지됐다. 다시 불러와 추가 턴·난수 소모 없이 이도류를 끌 수 있었다. 기본값이 생략되는 필드는 복원 값으로 검사했다.

### 효과별 대조

[시정 회귀](../../tests/gp11/audit83.rs)를 독립 실행했다. 망치의 세 위치와 효과 네 종류를 조합한 12조건에서 저주된 준비 돌을 함께 확인했다.

|대상|일반 두루마리|축복 두루마리|저주 두루마리|성공한 해제 주문|
|---|---|---|---|---|
|주무기·활성 보조|해제|해제|유지|해제|
|보관 보조·준비 묶음|유지|해제|유지|유지|

저주 상태의 직접 토글 거절, 공개 BUC, AC·소유권·준비 참조, 저장 재개, 두루마리 소비와 성공한 주문의 MP 비용도 통과했다. 주문은 주문 기억을 준비한 사제 표본에서 실제 시전했다. 자연 습득 근거로 집계하지 않는다.

## 3. Pass 2 · A83-DBG-01 무턴 명령까지 전체 재생

[공통 검증기](../../apps/aihack-headless/src/lib.rs#L91)는 목표 턴 도달과 입력 행 소진을 구분한다. [CLI](../../apps/aihack-headless/src/main.rs#L277)는 명시적 `--replay-all`에서 전체 검증을 선택한다. 기존 턴 모드, JSONL 구조 및 헤더는 유지됐다.

감사 83의 다섯 명령을 첫 0~5행으로 나누고 추가 Wait 없이 release CLI로 각각 실행했다. 헤더 없는 원본, 재개 헤더 v2, 재출력된 명령열의 순서도 대조했다.

|입력·종료 기준|처리 행|최종 절대 턴|확인한 상태|규칙 해시|
|---|---:|---:|---|---|
|빈 명령열 전체|0|0|초기 상태 유지|4d550bb1b917e317|
|첫 행 전체|1|0|보조 228|7d34a5da460348e8|
|첫 2행 전체|2|1|주 228·보조 211|d15ad0688a5cf438|
|첫 3행 전체|3|1|준비 230 추가|478173ed2e97b1f0|
|첫 4행 전체 및 기존 5행 `--turns 2`|4|2|방패 해제·이도류 꺼짐|8c9aa8af8283ff25|
|5행 `--replay-all`|5|2|주 228·보조 211·준비 230·이도류 켜짐|003bd1a810e57d74|

전체 결과는 감사 83의 Classic equip-0.json과 바이트가 같았다. 저장 SHA-256은 `cd5362140abc433a438a2cd5eeb37bb79901e83e0a543c44f9f94e9db6354482`다. 기존 2턴 출력도 감사 83의 4행 결과와 일치했다. 목표 3턴은 기록 부족으로 종료 1을 반환했다.

## 4. Pass 3 · 오류 검출과 원본 보존

- 재개 헤더를 붙인 사본의 마지막 행에서 turn_before, accepted, turn_advanced, events, snapshot_hash, next_state, snapshot_hash_after를 하나씩 바꿨다. **7/7 모두 5행의 정확한 필드에서 종료 1**이다. 잘못된 마지막 행을 포함하지 않는 기존 2턴 구간은 정상 사본의 같은 구간과 일치했다.
- 마지막 snapshot_hash_after만 0으로 바꾸면 SnapshotHashAfter, 제출 5건, 확정 턴 0, 초기 해시 4d550bb1b917e317이다. 실패한 전체 재생은 입력과 기존 출력 저장, 동일 파일 불러오기·저장 경로의 원본을 보존했다. [세션 원자성 시험](../../tests/gp11/audit83.rs)도 통과했다.
- `--turns` 동시 지정, 입력 누락, 다른 정책, 저장과 재생 입력의 경로 충돌은 종료 2로 쓰기 전에 거절됐다.
- 최초 독립 검사기는 turn_before 변이도 5건 제출로 가정했다. 해당 필드는 5번째 제출 전에 검사하므로 실제 제출은 4건이다. 검사기만 고쳐 새 폴더에서 모든 조건을 재실행했다. 최초 기록은 initial.py·endcheck.log, 최종 기록은 endcheck.py·second.log다.

## 5. 실행 기록과 한계

|독립 시험|결과|
|---|---|
|루트 통합 시험|100/100. gp11 23, gp10 12, gp6 7, gp9 9, headless_policy 7, r8_documentation 14, save_load 6, save_validation 13, v04_p9 4, v04_p6 5|
|Headless 패키지|15/15. 기존 목표 턴·헤더·경로·오류 및 무턴 종료 포함|
|Desktop 정규 실창|3/3. 장비 교환·소진, 상점, 순차 해제·중단·재개|
|감사 83 추가 경로|Classic·Desktop 저주 시나리오, release CLI 종료 경계·변이 대조 통과. git diff --check 종료 0|

[로드맵](../GAMEPLAY_EXPANSION_ROADMAP.md)의 Cargo 프로필과 [GP-11 절차](../gameplay/GP-11.md)를 사용했다. 다음은 루트에서 감사 83 원본과 release 실행파일로 추가 대조를 반복하는 명령이다. 이전 증거와 겹치지 않게 새 폴더를 사용한다.

~~~powershell
$a = 'target/v04/gameplay/GP-11/audit84'
$id = "repeat-$([guid]::NewGuid())"
$out = "target/v04/gameplay/GP-11/$id"
New-Item -ItemType Directory -Path "$out/green" | Out-Null
Copy-Item "$a/classic.py","$a/active.json" $out
Copy-Item "$a/active.json" "$out/green"
python -X utf8 "$out/classic.py"
$env:CARGO_TARGET_DIR = "$PWD/target/v04-desktop"
$env:AIHACK_TEST_BATCH = "gp11-$id"
node target/v04/gameplay/GP-11/audit83/curse.mjs "$PWD/$out"
python -X utf8 "$a/endcheck.py" $id
~~~

감사 폴더는 `target/v04/gameplay/GP-11/audit84/`다. classic.log·curse.log, second/runtime의 입력·출력·보고서, verify.py·verify.log에 비교 조건과 결과를 보존했다. 실창 자료는 `target/v04/P8/webview/gp11-audit84*`에 있다. `.antigravity/archive/20261216-eec04391f8bb-GP11-Audit84/evidence.zip` 130파일의 SHA-256은 `1bf3e08fdd484917781da93cc0fd22619eda185fd21ae17613bcdbb143c1d5db`다. 압축 검사와 원본 바이트 대조를 완료했다.

별도 release 재빌드 및 P9 전체 양방향 실창 릴레이는 반복하지 않았다. 물리 키보드·마우스·NumLock·IME는 미실시·비차단이다. 신규 Accepted Risk는 없다.

## 6. 판정 및 Coder Handoff

**GP-11 PASS.** 기존 GP-1~10 PASS를 유지한다. [CAT 원장](../gameplay/A50_CAT_01.csv)은 감사 83의 CAT-17~20 지정 통제 효과 F만 PASS이며 24개 모두 자연 공급·조우 N과 후속 연동은 미판정이다. A50-CAT-01 별도 HOLD와 릴리즈 결정은 유지한다.

~~~text
docs/audit/audit_report_84.md를 현행 spec·캠페인 DEF-10·ADR-0056·실제 코드와 대조하세요.
GP-11 PASS와 A83-IMP-01·A83-DBG-01 종결을 로드맵 및 인계서에 반영하세요.
GP-12는 별도 착수 지시 후 docs/gameplay/GP-12.md에서 H 16행과 CAT-01~23의 공급원·효과·연동 기준을 먼저 정리하세요.
CAT-17~20의 지정 F는 감사 83 근거를 유지하고 자연 획득과 후속 연동은 각각 검증하세요. GP-14 담당 연동과 CAT-24는 분리하세요.
~~~
