# AIHack 감사 77 · GP-8 구현 독립 감사

2026-12-16 00:26 KST · Windows x64 · HEAD `eec04391f8bb0f8bc621acfed170a744b46eb6be` 위 감사 시작 작업본

**GP-8 HOLD · GP-9 착수 보류.** Desktop에서 같은 기도를 해도 직접 키 `p`는 운과 신벌 피해를 표시하고, 명령 사전의 Pray는 완료 안내로 스크롤되어 두 줄을 모두 가린다. 640×480 첫 화면과 복귀 화면에서 모두 재현했다. HP·이력·저장은 같다. 일반 물품 상태 검색과 감사 76 원장 보완은 통과했다.

|ID|심각도·판정|범위|
|---|---|---|
|A77-IMP-01|Major · Needs Fix|GP-8 핵심 표시 조건을 명령 사전 경로에서 충족하지 못한다. 아래 한 건이 차단한다.|
|A70-IMP-01|기존 Minor · 직접 입력 Verified, 전체 종결 보류|원래 피해 문장 하단 잘림은 해소됐다. 사전 입력에서 발생하는 별도 원인을 A77-IMP-01로 추적한다.|
|A74-IMP-01|기존 Minor · Verified|두 UI의 일반 물품 검색, 불일치·취소·확정·복원을 확인했다.|
|A75-IMP-02 · 재감사 #2|기존 Minor · Verified|[감사 76](audit_report_76.md)의 CAT-04·16 담당과 효과 기준 분리 완료. 공급·효과 자체의 PASS는 부여하지 않는다.|

## 1. 대상과 기준

[GP-8 작업 보고](../gameplay/GP-8.md), [로드맵](../GAMEPLAY_EXPANSION_ROADMAP.md#L29), [spec](../../spec.md#L1011), [화면 계약](../../designs.md#L501), [감사 70](audit_report_70.md#L44)과 [감사 74](audit_report_74.md#L61)를 공통 Rust 사전·Classic·Desktop 코드와 실제 Windows 실행에 대조했다. AGENTS.md §4·16과 AI_AUDIT_DOC_STANDARD.md §3.1·7~9·16을 적용했다. 제품 소스·테스트·설정·구현 문서는 수정하지 않았다.

감사 76 기준 기존 15파일의 변경 전 해시, 코더 before.zip 18개, inputs.sha256 30개, evidence.zip 104개를 대조했다. 두 압축 fixture는 풀었을 때 각각 감사 70 overlap 및 감사 74 mix 원본과 바이트가 일치했다. 해시가 일치하는 Classic과 Desktop release 실행파일을 사용했다. 변경된 사전에서 Pray도 실행할 수 있어 직접 키와 사전 경로를 같은 저장으로 교차 확인했다.

## 2. Pass 1 · A77-IMP-01 명령 사전의 완료 안내가 기도 결과를 가림

**담당 코더 · GP-8 재감사 전 시정.** 두 줄이 일부 잘리던 원래 사례보다 영향이 크다. 명령 사전으로 실행한 사용자는 기도 직후 운 변화와 신벌 피해를 모두 놓친다. 좁은 화면 기도 결과의 가시성은 이번 단계의 직접 완료 조건이다.

**재현** · 원본 overlap 사본을 Desktop 640×480에서 불러온다. 키보드 `#` 또는 상단 Command directory 버튼으로 사전을 열고 `pray` 검색 → Enter → Pray 행 선택 → Confirm selection을 누른다. 별도 사본에서 `p`로 실행한다. 다음 입력 전에 각 문자 영역과 피드 경계를 측정한다. 1200×800으로 확대한 뒤 640×480으로 복귀한다. 보조 대조로 1024×480과 1023×480을 포함했다.

|경로·화면|피드 세로 범위 px|운 −1 문자 px|신벌 7 문자 px|관찰|
|---|---:|---:|---:|---|
|직접 p · 640 최초·복귀|392.80~446|394.36~411.36|412.55~429.55|모두 보임|
|사전 #·버튼 · 640 최초·복귀|392.80~446|352.36~369.36|370.55~387.55|두 줄 모두 가려짐|
|직접 p · 1200|670.80~754|679.17~696.17|697.36~714.36|모두 보임|
|사전 #·버튼 · 1200|670.80~754|661.17~678.17|679.36~696.36|운 문장 위쪽 잘림|

세 입력 모두 1턴에 HP 28→20, M 이력에 운 −1과 신벌 7이 있었다. 640에서 사전 경로의 기본 피드는 투명 해제·중독·`1/1 complete · 1 turns`만 읽을 수 있었다. 1023·1024 경계에서도 두 줄 전체를 읽지 못했다. 화면 크기 변경 전후 공개 응답은 같았다. 직접 대조 2개와 사전 대조 2개의 저장 SHA-256은 모두 `f35ae9e8490251c161f93266c226808838fa500485d186d7220beed25ff8f718`이었다.

**원인** · [사전 실행 응답](../../crates/aihack-runtime/src/adapter/protocol.rs#L336)이 완료 정보를 보낸다. [클라이언트](../../apps/aihack-desktop/src/client.ts#L263)가 이를 notice로 만들면 [피드 위치 결정](../../apps/aihack-desktop/src/main.tsx#L169)의 `prayer && !notice`가 거짓이 된다. [기도 행과 안내](../../apps/aihack-desktop/src/main.tsx#L1090)가 같은 피드에 들어가고 스크롤은 맨 끝으로 간다. 같은 높이에서 scrollTop은 직접 55px, 사전 97px였다. [좁은 창의 124px 확보](../../apps/aihack-desktop/src/style.css#L897)만으로는 두 경로가 일치하지 않는다. [기존 회귀](../../apps/aihack-desktop/tests/gp8.mjs)는 기도에 p만 사용한다.

**수정 방향** · 이번 행동에서 새로 발생한 기도 결과를 우선 표시한다. 사전 완료 요약은 따로 표시하거나 사용자가 계속 접근할 수 있게 둔다. 모든 notice를 일괄 무시하면 이후 저장 성공·오류 안내가 가려질 수 있다. 이전 기도 이력과 새 기도 결과를 구별하고, M 이력·중독·효과 만료·다른 명령의 완료 안내를 보존한다. 이번 증거에서 턴·피해·저장 규칙을 변경할 근거는 없다.

## 3. Pass 1·3 · 물품 대상과 공개 정보

[대상 연결](../../crates/aihack-runtime/src/adapter/field.rs#L594)과 [일반 행 구성](../../crates/aihack-runtime/src/adapter/field.rs#L672)을 확인했다. 감정은 대상, 침지는 담그는 물건, 방향 행동은 도구·투척물, 탈착은 해당 슬롯에 연결한다. 반지 해제의 오른쪽 우선순위가 [실행부](../../crates/aihack-runtime/src/systems/items.rs#L1406)와 같다. [Classic](../../apps/aihack-tui/src/tui/directory.rs#L52)과 [Desktop](../../apps/aihack-desktop/src/Directory.tsx#L61)이 상태 단어를 공개 필드와 일치 비교한다.

- 원본 mix에서 Drop·Quaff Blessed e 각 1행, Wield Uncursed a 1행, Wear BUC? c 1행, Throw Uncursed long 8방향, Wait BUC? 0행을 Desktop에서 확인했다. Classic 60·80열 프레임의 일치·해제·0건·취소가 통과했다.
- 별도 실창에서 Throw의 장검 a 동쪽을 선택하고 `cursed long`으로 바꾸면 0행·확정 비활성, Enter 후 리비전 불변이었다. `UNCURSED LONG`으로 복원해 확정하니 개체 211만 (13,4)로 이동하고 가방 b~e가 남았다. 1턴·RNG 추출 1회였다.
- Classic 80×24 ConPTY에서 Wear 검색 취소 직후 상태를 원본의 기본값 정규화와 비교했다. Quaff e 후 새 프로세스 재저장과 Desktop 저장이 동일했다. 턴 1·시드 42·추출 2, SHA-256 `1229e1fd335b1720bb3e92da3bba1de83721f6a84a241cedd5ab5591443c96a9`이다.
- [대상·보조물·비해당·숨은 값 회귀](../../tests/gp8.rs)와 감사 73의 오선택 회귀를 포함한 gp7이 통과했다. 미상 방패의 실제 BUC만 바꿔도 사전 직렬화가 동일했다. 이번 변경에 따른 추가 비공개 정보 노출은 확인되지 않았다.

## 4. Pass 2 · 증거 및 재현

[CAT 원장](../gameplay/A50_CAT_01.csv)의 변경은 CAT-04·16 기준 5칸이다. CAT-04 재료 정상 획득은 N, 제조·음용·만료는 F, CAT-16 현행 차단은 F, 실제 형태 전환은 GP-14 연동으로 분리됐다. 가상 CSV 왕복 72/72, 실제 N 24건 HOLD와 미판정 유지.

|독립 실행|결과|
|---|---|
|원본 mix 지정 Rust 통합 시험|gp5 10, gp7 19, gp8 3, r8_documentation 14, 합계 46 통과|
|기존 WebView2 gp8.mjs|2/2 통과. Classic 실제 ConPTY 저장·재개 통과|
|추가 실창|직접 p와 Throw 통과. 버튼·# 사전 Pray는 문자 경계 단언 실패|
|무결성|기준선 151파일 보존, git diff --check 종료 0. 코더의 전체 185건·TUI 55건·웹 11건은 별도 재실행 수에 더하지 않았다.|

루트에서 [로드맵 §3](../GAMEPLAY_EXPANSION_ROADMAP.md)의 Cargo 환경과 `$opt`를 적용한다. 실창은 수정본으로 다시 빌드하고 배치명과 출력 폴더를 새로 지정한다. 아래 스크립트의 사전 두 경우는 현재 종료 1이 재현 결과다.

~~~powershell
$a = 'target/v04/gameplay/GP-8/audit77'
$env:AIHACK_GP8_MIX = "$PWD/target/v04/gameplay/GP-7/audit74/cases/mix.json"
cargo test --locked @opt -p aihack --test gp8 --test gp7 --test gp5 --test r8_documentation
python -X utf8 target/v04/gameplay/GP-8/run1/axes.py
python -X utf8 "$a/native.py" "repeat-$([guid]::NewGuid())"
$env:CARGO_TARGET_DIR = "$PWD/target/v04-desktop"
$env:AIHACK_TEST_BATCH = "gp8-check-$([guid]::NewGuid())"
node --test --test-concurrency=1 apps/aihack-desktop/tests/gp8.mjs
node "$a/keyboard.mjs" direct
node "$a/keyboard.mjs" directory
node "$a/keyboard.mjs" keys
node "$a/throw.mjs"
~~~

증거는 `target/v04/gameplay/GP-8/audit77/`의 direct.log, directory-confirm.log, hash.log, throw.log, verify.log 및 `target/v04/P8/webview/gp8-audit77*`의 실창 화면·저장이다. 최초 버튼 시험에서 M을 닫을 때 canvas 복귀를 가정했고 최초 키 시험은 Shift+3으로 사전을 열지 못했다. 호출 버튼으로 초점이 복귀하는 경우를 허용하고 기존 키 시험과 같은 Shift+Digit3으로 다시 실행했다. 최종 실패는 저장과 이력 대조 후의 문자 경계 단언이다.

보존본 `.antigravity/archive/20261216-eec04391f8bb-GP8-Audit77/evidence.zip`은 51파일, SHA-256 `b1c43bcd4df2363c475801417396073f6e664b6ca0a4d0c527b0ee9a2fc1535a`이다. 압축 검사와 원본 바이트 대조를 마쳤다.

## 5. 통과 조건과 최종 판정

**GP-8 HOLD.** 기존 GP-1~7 PASS는 유지한다. GP-9는 GP-8 독립 재감사 통과 및 별도 지시 후 진행한다. 실물 101/103키·NumLock·IME는 미실시·비차단이다. 새 Accepted Risk는 없다. 릴리즈·자연 공급과 전체 플랫폼 검증은 제외했다.

1. 같은 overlap의 p·# 사전·버튼 사전에서 다음 입력 전 운과 피해 두 줄의 실제 문자 상하단이 640×480 → 1200×800 → 640×480 모두 피드 안에 들어와야 한다. 실패 회귀를 먼저 남긴다.
2. 세 경로에서 한 번만 실행되고 M·저장·RNG·HP가 유지돼야 한다. 이후 저장 안내와 다른 사전 완료 안내, 상태 탐색·취소·복귀를 확인한다.
3. 영향받는 gp5·gp8 및 사전 회귀 결과와 새 실창 증거를 연결한다. 종결한 물품·CAT 판정은 관련 변경이 없으면 유지한다.

## 6. Coder Handoff

~~~text
docs/audit/audit_report_77.md를 읽고 A77-IMP-01을 현행 spec·designs·실제 코드와 대조하세요.
overlap에서 p와 #·버튼 사전 Pray의 표시 차이를 실패 회귀로 먼저 고정하세요.
사전 완료 안내와 기도 결과의 스크롤 우선순위를 조정하고 리사이즈 전후 두 줄의 문자 경계, M·저장 안내·동일 저장을 검증하세요.
A74-IMP-01과 A75-IMP-02 종결을 유지하고 결과와 증거를 남겨 GP-8 재감사를 요청하세요. GP-9는 보류합니다.
~~~
