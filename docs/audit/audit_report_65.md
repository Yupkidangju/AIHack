# AIHack 감사 65 · GP-2 물품 정보와 사건 이력 재감사 #1

2026-12-15 02:25 KST · Windows x64 · **GP-2 PASS · GP-3 진입 가능**

[감사 64](audit_report_64.md)에서 실패한 원본 판정기를 같은 입력에 다시 적용했다. 창 3개와 재료 1개가 구분되고, 굴착·잠금·해제의 사용 도구가 저장 후에도 남았다. 원본의 두 Major를 종결한다. 이번 범위에 신규 차단 결함은 없다.

|원래 ID|심각도·상태|독립 판정 근거|
|---|---|---|
|A64-IMP-01 · Re-audit #1|Major · Verified|창 1개·3개 각각 실제 부식 수량과 기록이 일치했다. 한 개 투척·축복·희석은 x1을 유지했다.|
|A64-DBG-01 · Re-audit #1|Major · Verified|굴착과 문 변경 직후 해당 행동의 메시지에만 도구가 기록됐다. 잘못된 전이·다른 메시지·비공개 참조는 거절됐다.|
|A61-DBG-01 · GP-2 연결|Verified 유지|실제 상점에서 식량 두 번과 미감정 물약을 각 x1로 기록했다.|

## 1. 대상과 범위

[프로젝트 규칙](../../AGENTS.md), [감사 표준](../../AI_AUDIT_DOC_STANDARD.md) §3.1·6·16, [명세](../../spec.md#L15), [설계](../../designs.md), [ADR-0048](../../DESIGN_DECISIONS.md#L17), [로드맵](../GAMEPLAY_REWORK_ROADMAP.md#L63), [인계서](../CODER_HANDOFF_GAMEPLAY_REWORK.md), [GP-2 시정 기록](../gameplay/GP-2.md#L142), 구현 요약·변경 이력과 제품 코드 및 회귀 검사를 대조했다.

- main `eec04391f8bb0f8bc621acfed170a744b46eb6be` 위 미커밋 작업본이다. 시작 시 변경·미추적 파일 60개를 고정했다. 코더의 fix64 입력 목록 70개와 시정 ZIP 71개 항목이 현재 파일과 일치했다.
- 실제 사용한 최종 release의 SHA-256 앞 16자리는 Classic `ad1fb6ed1c9ff315`, Desktop `0775a7309d490503`이다. Headless `1acbcae932b0417a`는 빌드 해시를 확인했다.
- 감사 64 보존 ZIP의 해시를 확인한 뒤 원래의 spear-1·spear-3·dig·key 저장 및 boundaries.mjs, expect.py를 새 폴더에 복사해 바이트를 대조했다. 사용자 저장·프로필과 이전 감사 증거를 수정하지 않았다.

## 2. 제외 범위

N은 시드 42 고고학자 새 게임에서 직접 진행한 경로다. F는 엔진 검증을 통과한 기사 창·열쇠 표본이다. Classic의 굴착은 N의 동일한 2턴 저장에서 시작했다. 130종의 정의와 감정 전후 이름·후보는 전수 비교하고 실행 효과는 처리 경로별로 확인했다. 전체 워크스페이스·전체 E2E·P9 전 구간 교환·원격 CI·배포는 재실행하지 않았다. 실물 101/103키·NumLock은 미실시·비차단이다.

## 3. Pass 1 · A64-IMP-01 영향 수량

**기존 실패** · 창 3개가 모두 부식돼도 사용 기록은 창 x1이었다. [DipEffect](../../crates/aihack-runtime/src/systems/dip.rs#L20)에서 영향 수량과 변환 결과를 분리하고, [일반 물 부식](../../crates/aihack-runtime/src/systems/dip.rs#L570)에만 대상 묶음 수량을 전달한다. [이력](../../crates/aihack-runtime/src/session/item_history.rs#L10)은 재료 수량을 별도로 표시한다.

|대조|기대와 관측|
|---|---|
|일반 물과 창 1개|창 x1 + 물 x1. 수정 전 저장과 전체 바이트 일치|
|일반 물과 창 3개|f spear x3 + g potion of water x1. 창 3개 모두 부식 1, 물 한 개 소모|
|침지 후 재개·투척|가방 2개와 바닥 1개 모두 부식 1. 침지 x3과 후속 투척 x1 공존|
|축복·희석|축복은 2개가 남고 한 개만 분리. 희석은 제자리 교체·분리·기존 묶음 합산 모두 변환량 x1|
|별도 지형 침지 F|같은 창 묶음을 Main 1 (36,12)에서 지형에 담그면 f spear x3만 표시. 가방 재료를 소비한 것으로 기록하지 않음|

Classic 80×24 ConPTY에서 v → f → g → S, 새 프로세스에서 L → M → Esc → t → f → l → S를 실행했다. Desktop은 실제 명령 목록의 Dip 선택 후 S → Load → M으로 대조했다. `expect.log`, `verified.log`, `extra.log`, `spear-3-history.png`에서 확인했다. **Verified, 추가 시정 없음.**

## 4. Pass 2 · A64-DBG-01 도구 사건 연결과 호환

**기존 실패** · TileRevealed나 DoorChanged가 먼저 오면 도구 정보가 사라졌다. [Apply 처리](../../crates/aihack-runtime/src/session.rs#L1301)는 실행 전 도구 설명을 확보하고, [결과 처리](../../crates/aihack-runtime/src/session/item_history.rs#L53)는 턴 후처리 전에 직접 결과 중 첫 메시지 위치를 정한다. 이후 공개 목록에 남았을 때만 연결한다.

- N 고고학자 k → k → 북쪽 굴착. 3턴 기록에 `a pick-axe x1`이 남았다. Classic에서는 동일 위치에서 a → a → k로 실행했다.
- F 기사 동쪽 문 잠금·해제. 두 메시지에 각각 `f skeleton key x1`이 남았다. 도구를 바꾼 추가 대조에서는 잠금에 f skeleton key, 해제에 g lock pick이 연결됐다.
- 같은 턴 후속 오크 회복 메시지에 열쇠 설명이 붙지 않았다. f를 단검에 재사용해도 이전 잠금 기록은 열쇠였다. 거절된 사용은 저장을 바꾸지 않았고, 이력에서 밀려난 주석은 제거됐다.

|경로|턴 / RNG 추출|Rust·Classic·Desktop 동일 SHA-256 앞 16자리|
|---|---|---|
|창 3개 침지|1 / 1|`f6531ed16cdfdc7b`|
|곡괭이 굴착|3 / 3|`42d849ada11919ba`|
|문 잠금·해제|2 / 2|`656eb25548b2328a`|

세 경로 모두 두 UI에서 저장 재개와 M 기록을 확인했다. 감사 64의 저장과 비교해 세 결과 및 후속 투척에서 달라진 최상위 필드는 item_notes뿐이었다. 월드·원시 사건·턴·RNG가 유지됐다. 과거 저장에 없던 설명을 현재 가방으로 재구성하지 않았다. **Verified, 추가 시정 없음.**

## 5. Pass 3 · 저장 검증과 정보 공개

[저장 검증](../../crates/aihack-runtime/src/save.rs#L649)과 [전이·메시지 대조](../../crates/aihack-runtime/src/systems/tools.rs#L21)를 확인했다. 원본 저장 복사본에서 문구만 반대로 교체, 전이 방향만 반전, Info를 Warning으로 변경, 굴착 결과 Floor를 Wall로 변경한 네 사례가 모두 `invalid item history`로 거절됐다. 기존 비공개 참조·범위 초과·제어문자·후속 메시지 검사도 통과했다. 새 도구 주석이 임의의 후속 메시지에 붙는 경로는 확인되지 않았다.

[130종 원장](../gameplay/GP-2_items.csv)을 새 실행 로그와 대조했다. 외형 84종·고정 이름 46종을 확인했다. 감정과 잔량 지식 분리, 미감정 연금술 결과와 미관측 착지 보호도 유지됐다. A61-DBG-01은 실제 Desktop 매입 저장에서 식량 d x1 두 번, 새 f murky potion x1, 3턴·금화 820으로 확인했다.

## 6~9. 교차 관점·필수 시정·잔여 위험·명세

- 미해결 교차 충돌이나 GP-2 통과 전 필수 시정, 신규 Accepted Risk 및 추가 명세 결정 요청은 없다.
- 현행 검증은 과거 기록의 구조와 공개 범위에 한정된다. 도구 원문 변경 시 기존 저장의 세 문구 호환을 유지해야 한다. 시정 전 개발 실행 파일이 새 주석을 읽지 못할 수 있으므로 교환 검증은 양 UI의 같은 엔진을 기준으로 한다.
- [GP-1 PASS](audit_report_63.md)를 유지한다. 감사 61 전체의 별도 종결, A50-CAT-01의 자연 공급 HOLD 및 GP-6·7 제품 결정은 이번 판정과 분리한다.

## 10. 검증 명령과 증거

기존 표적 검사 **187건 통과**. GP-2 25건, 다른 루트 14개 대상 129건, Classic ma2_play 24건, Desktop Rust 5건, 실제 WebView2 4건이다. 잠금 자식 프로세스의 중복 출력, 감사 64의 세 경로 직접 재현, 별도 탐침과 문서 재검사는 합산하지 않았다. P6 승천 2,135턴 및 사망 692턴의 규칙 해시는 각각 `8eb83194ee9e2b69`, `b5f96ddfe3d3e8e8`을 유지했다. Git 공백 검사도 통과했다.

~~~powershell
$env:CARGO_TARGET_DIR = "$pwd/target/v04-p1"
$env:CARGO_PROFILE_TEST_DEBUG = "0"
$env:CARGO_PROFILE_TEST_INCREMENTAL = "false"
$env:AIHACK_A64_DIR = "$pwd/target/v04/gameplay/GP-2/audit64"
$env:AIHACK_A60_DIR = "$pwd/target/v04/audit60"
$env:AIHACK_A61_DIR = "$pwd/target/v04/fix61"
$env:AIHACK_A44_DIR = "$pwd/target/v04/P3/audit44-20261213"
$opt = @("--config","profile.test.package.aihack-runtime.opt-level=1","--config","profile.test.package.aihack-core.opt-level=1")
cargo test --locked @opt -p aihack --test gp2 -- --nocapture --test-threads=1
cargo test --locked @opt -p aihack --test gp1 --test audit44_remediation --test audit60_remediation --test v04_p4 --test v04_p5 --test v04_p6 --test v04_p7 --test v04_p8 --test v04_p9 --test save_validation --test save_load --test ai_api_schema --test ui_screens --test r8_documentation --no-fail-fast -- --nocapture
cargo test --locked @opt -p aihack-tui --test ma2_play
$env:CARGO_TARGET_DIR = "$pwd/target/v04-desktop"
cargo test --locked --manifest-path apps/aihack-desktop/src-tauri/Cargo.toml
node --test --test-concurrency=1 --test-name-pattern="gp2-|a61-shop|a61-swords|a60-wand" apps/aihack-desktop/tests/gp2.mjs apps/aihack-desktop/tests/audit60.mjs
~~~

- 자료는 `target/v04/gameplay/GP-2/audit65/`와 `target/v04/P8/webview/gp2-audit65`, `gp2-audit65-orig`에 있다. [GP-2 회귀](../../tests/gp2.rs#L600)를 실행할 때 AIHACK_A64_CAPTURE와 AIHACK_GP2_CAPTURE에 새 결과 폴더와 별도 감정 폴더를 지정했다. [원장 검사기](../../scripts/gp2_catalog.py)에 gp2.log를 쓰기 옵션 없이 전달했다.
- [시정 절차](../gameplay/GP-2.md#L156)에 따라 Classic에서 각 경로의 첫 저장은 trial-0.json, 재개 결과는 resume-0.json으로 분리했다. 창의 투척 결과를 원본 판정기 입력명 trial-1.json에도 복사했다. Desktop은 같은 깊이의 새 폴더에 복사한 boundaries.mjs에 해당 경로를 전달해 실행했다. 감사 64에서 종료 코드 1을 냈던 expect.py는 이번에 코드 0으로 통과했다. `check.rs`와 `verify.py`는 인접 반례, 이전 파일과의 차이 및 원장 검산에 사용했다.
- 보존본 `.antigravity/archive/20261215-eec04391f8bb-GP2-Audit65/evidence.zip`의 62개 항목을 원본과 해시 대조했다. SHA-256은 `5F7E9D2BB5F95857CF3133BE3F4F2763DC7852F3A09EDDB4FD55B38152982196`이다.

## 11. 최종 판정

**GP-2 PASS** · A64-IMP-01과 A64-DBG-01을 종결한다. [GP-3 명령·대상·방향과 입력 일치](../GAMEPLAY_REWORK_ROADMAP.md#L73)에 진입할 수 있다. 이번 결과는 새 릴리즈 승인과 구분한다.

## 12. Coder Handoff

~~~text
docs/audit/audit_report_65.md를 docs/gameplay/GP-2.md, spec.md, ADR-0048 및 실제 코드와 대조하고 GP-2 PASS와 감사 64 두 건 종결을 로드맵에 반영하세요. docs/CODER_HANDOFF_GAMEPLAY_REWORK.md에 따라 GP-3만 진행하세요. docs/gameplay/GP-3.md에 명령별 입력 단계를 먼저 기록하고 직접 키·전체 목록·개별 행·클릭의 대상과 방향, 취소·초점 복귀·이전 선택 거절을 비교하세요. 실제 누락은 실패 회귀로 고정하고 계약 변경 시 문서를 먼저 갱신하세요. GP-1·2 회귀와 구형 저장 호환을 유지하고 수정·검증 결과를 남겨 독립 감사를 요청하세요.
~~~
