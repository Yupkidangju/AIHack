# AIHack 감사 78 · GP-8 독립 재감사 #1

2026-12-16 00:55 KST · Windows x64 · HEAD `eec04391f8bb0f8bc621acfed170a744b46eb6be` 위 감사 시작 작업본

**GP-8 PASS. [감사 77](audit_report_77.md)의 HOLD를 해제한다.** 같은 overlap에서 직접 p, # 사전, 버튼 사전 모두 첫 화면과 크기 변경 후에 운 −1과 신벌 7 피해 문장이 전부 보였다. 완료 요약과 후속 저장·오류 안내도 읽을 수 있었다. GP-9는 별도 착수 지시 후 진행 가능하다. 릴리즈 판정과 A50-CAT-01의 자연 공급 HOLD는 별도다.

|지적|판정|근거|
|---|---|---|
|A77-IMP-01 · 재감사 #1|Major · Verified · 종결|감사 77과 동일한 실창 검사에서 사전 두 경로가 각각 1/10 → 10/10으로 개선됐다. 직접 p는 10/10 유지|
|A70-IMP-01|기존 Minor · Verified · 전체 종결|상태 목록의 가로 넘침 127px가 남은 좁은 화면에서 두 문장의 위·아래와 좌우가 모두 피드 안에 있다.|
|A74-IMP-01·A75-IMP-02|종결 유지|물품 상태·실행 회귀 통과. CAT 원장과 판정 구조에 변경이 없다.|

## 1. 범위와 판정 기준

[감사 77 §5](audit_report_77.md), [GP-8 시정 보고](../gameplay/GP-8.md#L66), [화면 계약](../../designs.md#L503), [spec](../../spec.md#L1011), [후속 로드맵](../GAMEPLAY_EXPANSION_ROADMAP.md#L29)을 대조했다. AGENTS.md §4·16, AI_AUDIT_DOC_STANDARD.md §3.1·7~9·16에 따라 기존 반례의 재현, 표시 변경의 인접 영향, 공개 정보와 저장 경계를 확인했다.

직전 기준에서 바뀐 기존 12파일은 Desktop client.ts·main.tsx, gp8.mjs와 문서 9개다. 직전 보고서 77이 별도로 추가됐다. 변경 전 보관본 12개, 코더 입력 해시 19개와 증거 ZIP 79개를 검산했다. 감사 77의 keyboard.mjs와 원래 실패 로그는 해당 감사 ZIP과 바이트가 같다. 시험 fixture는 압축 해제 후 감사 70의 원본 overlap과 일치한다. 제품 소스·테스트·설정·계획 문서는 수정하지 않았다.

## 2. Pass 1 · A77-IMP-01과 A70-IMP-01

[클라이언트](../../apps/aihack-desktop/src/client.ts#L267)는 사전 완료가 턴을 썼고 실제 턴 번호가 바뀌었으며 응답에 공개 기도 위치가 있을 때만 기도 우선 표시를 요청한다. [피드](../../apps/aihack-desktop/src/main.tsx#L169)는 해당 응답에서 기도 행으로 이동한다. [새로운 안내](../../apps/aihack-desktop/src/client.ts#L185)는 기본값으로 우선 표시를 해제한다. 저장과 재시도 안내가 앞선 기도 위치에 묶이지 않는다.

감사 77과 같은 스크립트로 각각 새 프로필과 저장 사본을 열었다. 직접 p, Shift+Digit3으로 연 사전, 버튼으로 연 사전에서 같은 기도를 한 번씩 실행했다. 다음 입력 전 DOM 문자 영역을 측정하고 크기를 바꿀 때마다 공개 응답이 원래 기도 직후와 같은지 확인했다.

|경로·크기|피드 y 범위(px)|운 −1 y 범위(px)|신벌 7 y 범위(px)|
|---|---:|---:|---:|
|감사 77 사전 · 640×480|392.80~446|352.36~369.36|370.55~387.55|
|이번 세 경로 · 640×480 최초·복귀|392.80~446|394.36~411.36|412.55~429.55|
|이번 직접 p · 1200×800|670.80~754|679.17~696.17|697.36~714.36|
|이번 사전 두 경로 · 1200×800|670.80~754|673.17~690.17|691.36~708.36|
|이번 세 경로 · 1024×480|370.80~434|373.17~390.17|391.36~408.36|
|이번 세 경로 · 1023×480|382.80~446|385.17~402.17|403.36~420.36|

원래 감사 시험은 경로별 5화면 × 2문장으로 총 30/30 통과했다. [확장된 프로젝트 회귀](../../apps/aihack-desktop/tests/gp8.mjs)는 640 복귀를 한 번 더 포함해 경로별 6화면 × 2문장, 총 36/36 통과했다. 두 측정은 같은 경계를 공유하므로 독립 기능 수로 합산하지 않았다. 실제 휠로 사전 완료 요약을 읽었고 M의 운·피해, 상태 목록 탐색 중 입력 차단, Esc 복귀, 저장 성공 안내와 재개 후 Wait의 완료 안내를 확인했다.

## 3. Pass 2 · 저장·충돌·같은 턴의 후속 동작

- 세 경로의 기도는 HP 28→20, 턴 1, 시드 42, RNG 추출 2회다. 두 시험 묶음에서 얻은 기도 저장 6개가 직전 기준과 일치했다. SHA-256 `f35ae9e8490251c161f93266c226808838fa500485d186d7220beed25ff8f718`. 재개 후 HUD·맵·가방·이력·발밑·과적과 재저장 결과도 일치했다.
- 추가 실창 시험에서는 버튼 사전 Pray 직후 격리한 quick-save 사본 끝에 줄바꿈 한 바이트를 추가해 다른 창의 변경을 모의했다. Shift+S로 저장 시 충돌 경고가 640×480 안에 표시됐다. 경고 중 대기 입력은 턴을 진행시키지 않았다. Refresh session 후 공개 상태는 기도 직후와 같았고 외부 변경 사본도 보존됐다.
- 복구 안내와 즉시 p 재시도의 대기 19·위험 179·분노 1 안내가 y 425.11~442.11에 보였다. 장검 a를 Letter로 Z에 재지정하자 턴 1, 기도 행 인덱스 3이 남은 상태에서도 0턴 완료 안내가 y 425.30~442.30에 표시됐다. 피드 하단은 446이다. 이전 기도 행이 있는 상황에서 새 안내로 우선순위가 넘어갔다.

## 4. Pass 3 · 공개 경계 및 교차 검토

현재 턴과 이미 공개된 기도 행 위치만 사용한다. IPC·Rust 세션·저장 형식·권한·외부 연결의 추가 변경은 없었다. 저장 충돌 시 기존 파일 보호가 유지됐다. gp8의 숨은 속성 대조와 gp7의 필터·대상 회귀를 재실행했다. 시정 범위에서 추가 노출이나 안전 경계 충돌은 확인되지 않았다. 신규 지적과 Accepted Risk는 없다.

## 5. 재현 및 증거

루트에서 [로드맵 §3](../GAMEPLAY_EXPANSION_ROADMAP.md)의 Cargo 시험 환경과 `$opt`를 적용했다. Desktop은 시정본 입력 목록의 release 실행파일 SHA-256 `5233f8c864965a911cc696d9c3f64812389a6d30afcb01433eee89cc295dc6f4`를 확인한 뒤 사용했다. 다음 명령은 새 실행 폴더를 사용한다.

~~~powershell
$env:AIHACK_GP8_MIX = "$PWD/target/v04/gameplay/GP-7/audit74/cases/mix.json"
cargo test --locked @opt -p aihack --test gp8 --test gp7 --test gp5 --test r8_documentation
npm --prefix apps/aihack-desktop run typecheck
git diff --check
$env:CARGO_TARGET_DIR = "$PWD/target/v04-desktop"
$batch = "gp8-audit78-extra-$([guid]::NewGuid())"
$env:AIHACK_TEST_BATCH = "$batch-paths"
foreach ($mode in 'direct','directory','keys') {
  node target/v04/gameplay/GP-8/audit77/keyboard.mjs $mode
}
$env:AIHACK_TEST_BATCH = "$batch-reg"
node --test --test-concurrency=1 apps/aihack-desktop/tests/gp8.mjs
$env:AIHACK_TEST_BATCH = $batch
node target/v04/gameplay/GP-8/audit78/followup.mjs
~~~

독립 실행 결과는 Rust gp5 10·gp7 19·gp8 3·문서 14로 **46/46**, WebView2 gp8 **4/4**, 감사 77 원본 세 경로와 추가 충돌·복구 시험 통과다. 타입 검사와 git diff --check는 종료 0이며 기존 줄바꿈 경고가 있었다. 코더의 별도 gp5·gp7 실창 10건은 증거를 검토했고 독립 실행 수에 포함하지 않았다.

감사 자료는 `target/v04/gameplay/GP-8/audit78/` 아래 direct.log, directory.log, keys.log, reg.log, followup.log, rust.log, verify.py·verify.log 등이다. 화면과 격리 저장은 `target/v04/P8/webview/gp8-audit78*`에 있다. 보존 ZIP은 `.antigravity/archive/20261216-eec04391f8bb-GP8-Audit78/evidence.zip` 48파일, SHA-256 `0d145e8cdbdb1a8cbc0a098df45456537e9a87993c0cffcf86f0deda5c1e63f8`이다. 압축 검사와 원본 바이트 대조를 마쳤다.

## 6. 최종 판정 및 Coder Handoff

GP-8의 차단 항목은 0건이다. GP-1~7 통과를 유지한다. Classic 변경이 없어 감사 77 실제 ConPTY 결과를 유지했고 이번에 별도 재실행하지 않았다. 실물 101/103키·NumLock·IME는 미실시·비차단이다. 별도 Desktop 재빌드·전 플랫폼·릴리즈·자연 공급 전수 검증은 제외했다.

~~~text
docs/audit/audit_report_78.md를 현행 spec·designs·실제 코드와 대조하고 GP-8 PASS 및 A77-IMP-01·A70-IMP-01 종결을 로드맵과 인계서에 반영하세요.
A74-IMP-01·A75-IMP-02 종결과 A50-CAT-01 별도 HOLD를 유지하세요.
GP-9는 별도 착수 지시 후 docs/gameplay/GP-9.md에 감사 75의 자동 획득·중단과 취소·설정 및 재생 결정 근거와 반례별 기대값을 먼저 기록하세요.
~~~
