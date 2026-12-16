# 게임플레이 감사 61 시정 · 2026-12-14

[감사 61](audit_report_61.md)의 HOLD 작업본에서 [감사 60 시정](audit_report_60_remediation.md)과 spec.md, designs.md, ADR-0048을 대조했다. A60-IMP-01·02 종결을 유지하고 03·04의 조합 누락을 고친다.

1. 원본을 보존하고 pair·shop(F), loot-save(37턴), 시드 42 기사의 실패를 먼저 고정한다.
2. 공개 ItemFacts의 알려진 수치만 발밑과 선택에 반영한다. 순서 교체·취소·미감정 대조와 실제 선택을 확인한다.
3. Classic 기본 화면 60×24·80×24·136×42에서 과적과 기도 위험을 함께 표시한다. 기도 직후 운의 실제 변화를 다른 턴 효과와 구분한다.
4. 구매 이벤트의 결과 문자·공개 외형과 수량 증가분을 기록한다. 합산·신규 구매, 가격·무게·저장 복원, 기존 획득과 공개 범위, 턴·RNG를 대조하고 두 UI 회귀 후 재감사를 요청한다.
## 수정 전

감사 61 ZIP SHA-256 B08087C9BB49BDAAE10D2D3EA5026E259D871EF847148E959ADBF9F2F45EB0C1을 확인했다. target/v04/fix61/before에 Classic 721648deed2d6e64와 Desktop 3e247cfcbd501d2d 실행 파일을 복사했다. 같은 폴더의 상위 경로에 원본 pair.json, shop.json, shop-final.json 사본과 red.log를 뒀다.

추가 검사 실행 결과 8 통과·4 실패. floor_label은 알려진 +0과 +3 모두 long sword x1 Uncursed였다. Classic은 57턴 60열 명령 제목에서 Overloaded만 보였다. capture_item_notes는 구매 전 개체를 찾아 식량 x1, x2, 물약은 문자 f만 남겼다. PrayerOffered는 실제 운 0→1에도 cooldown set to 20만 보였다.
## 구형 규칙 보완

기존 A42 V1 사본의 운을 8로 설정한 통제 검사에서 legacy.log의 invalid prayer history를 재현했다. 캠페인은 운 변화가 −2~+1이지만 구형 규칙은 기도 후 운을 최대 3으로 제한한다. 구형 저장에서는 i16 범위의 이전 운이 3으로 내려가는 경우도 인정한다. 동일 입력의 재저장·복구와 캠페인 변이 거절을 함께 확인한다.

## 시정과 확인 결과

- **A61-IMP-01** · [floor_label](../../crates/aihack-runtime/src/adapter/view.rs)은 발밑과 Pickup 두 경로에 같은 이름·수량·공개 강화·잔량·부식·BUC·청구액을 제공한다. 감정한 +0/+3 순서를 바꿔도 두 ID가 해당 장검과 연결됐다. 미감정 두 행은 같았다. 알려진 uses 0과 erosion 1도 확인했다. Desktop에서 취소 후 +3 행 클릭, Classic ConPTY에서 쉼표 → Esc → 쉼표 → 2 → S로 1턴에 f 장검 +3을 받았다.
- **A61-IMP-02** · [Classic](../../apps/aihack-tui/src/tui/mod.rs)은 명령 제목에 기도 상태를 유지하고 과적 중에는 마지막 안내 행에 초과량과 회복 키를 표시한다. 짧은 화면의 발밑 물건도 이 행을 쓰며 과적까지 겹치면 명령 제목 뒤에 붙인다. 이때 긴 목록은 쉼표로 확인한다. 이 행은 기본 LLM 안내보다 우선하며 마우스도 표시된 행을 기준으로 처리한다. 60×24·80×24·136×42에서 160/140 (+20)와 wrath risk 80이 함께 보였다. 메뉴와 직접 p 결과가 같았다. 실제 80×24 ConPTY에서 원래 37턴 표본에 p → 점 19개 → S → p → S를 입력했다. 57턴과 58턴 RNG draws는 57과 60, HP는 27→20이었다. 감사 61의 두 저장과 대조해 58턴의 prayer_luck 한 필드만 달랐다.
- **A61-DBG-01** · [세션](../../crates/aihack-runtime/src/session.rs)은 Buy의 결과 ID로 증가분을 구하고 결과 문자와 공개 이름을 쓴다. 기존 줍기·용기는 합산 전 원본을 유지한다. Desktop에서 실제 명령 목록으로 식량 1→2→3, 미감정 물약 신규 매입 후 S와 M, 화면 재로드를 확인했다. 식량 d x1 두 번과 f murky potion x1, 각각 +20 wt, 금화 1000→955→910→820이었다. 3턴·RNG draws 3의 저장은 감사 shop-final.json과 item_notes만 다르다. 과거 잘못된 문구는 재구성하지 않는다.
- **A61-IMP-03** · 기도 처리 직후 턴 진행 전에 운의 실제 차이를 구한다. 공개 사건이 남은 동안만 저장하고 관측에는 상대 위치를 전달한다. 운 0→1, 상한 13 유지, 신벌 −1, 동정렬 제단 +1과 비정렬 제단 −2를 확인했다. 기존 피해·회복 사건은 그대로다. 구형 이력 부재, V1의 8→3 복원과 캠페인 +4 변이 거절을 확인했다. 구 실행 파일로 다시 저장하면 새 선택 정보가 소실될 수 있다.

## 실행과 증거

Windows x64에서 [Rust 회귀](../../tests/audit60_remediation.rs), [Desktop 회귀](../../apps/aihack-desktop/tests/audit60.mjs)를 확장했다. 원본 없이도 Rust 기본 시험은 통제 상태를 생성한다. Desktop 표본은 감사 61의 pair와 shop을 그대로 gzip 압축했다. 아래는 저장소 루트에서 실행한다. 과거 저장과 직접 대조할 때는 새 폴더에 감사 61의 pair.json, shop.json, shop-final.json, pty-combined/combined-{0,1}.json을 평면 복사하고 AIHACK_A61_DIR을 그 경로로 지정한다. AIHACK_A60_DIR은 loot-save.json이 있는 폴더다.

~~~powershell
$env:CARGO_TARGET_DIR="$pwd/target/v04-p1"
$env:CARGO_PROFILE_TEST_DEBUG="0"
$env:CARGO_PROFILE_TEST_INCREMENTAL="false"
cargo test --locked --config profile.test.package.aihack-runtime.opt-level=1 --config profile.test.package.aihack-core.opt-level=1 -p aihack --test audit60_remediation --test audit44_remediation --test v04_p4 --test v04_p5 --test v04_p6 --test v04_p7 --test v04_p8 --test v04_p9 --test campaign_p7 --test inventory --test save_load --test save_validation --test ui_screens --test ai_api_schema --test r8_documentation --no-fail-fast -- --nocapture
cargo build --release --locked -p aihack-tui -p aihack-headless
$env:CARGO_TARGET_DIR="$pwd/target/v04-desktop"
Push-Location apps/aihack-desktop
npm run typecheck
npm run tauri build -- --no-bundle -- --locked
node --test --test-concurrency=1 tests/audit60.mjs
Pop-Location
~~~

- target/v04/fix61의 red.log·legacy.log가 실패 증거다. regressions.log는 15개 대상 133건 통과(잠금 자식 제외), tauri-test.log 5건과 ui.log WebView2 9건 통과다. P6 승천 2,135턴 8eb83194ee9e2b69와 사망 692턴 b5f96ddfe3d3e8e8이 유지됐다. 이전 착지 은닉, 과적 해소, 대각선·장비·방향, 일반 줍기·용기·청구와 저장 검사가 통과했다.
- V1 보완 후 final.log에서 시정·저장·P9·문서 51건을 다시 확인했다. 추가 수치 단언과 문서 반영 후 verified.log의 시정 14건과 문서 14건도 통과했다. 재실행은 합산하지 않는다. 최종 Windows release Classic c0d084cf1e3aec75와 Desktop b774f6fea7175312에서 pty-combined·pty-pair와 ui-final.log 3건을 확인했다. comparison.log에 저장 대조를 기록했다. Headless release 빌드, TypeScript, fmt와 git diff --check도 통과했다. Git의 기존 LF 변환 예고가 있다.
- 증거 위치는 .antigravity/archive/20261214-eec04391f8bb-A61-gameplay-fix/evidence.zip이다. 전체 워크스페이스·P9 전체 교환·원격 CI·실물 키보드는 재실행하지 않았다. 기존 릴리즈와 감사 자료는 유지한다.

## 재감사 요청

감사 61 HOLD 시정본의 A61-IMP-01·02·03, A61-DBG-01 및 연결된 A60-IMP-03·04 재감사를 요청합니다. +0/+3과 미감정 대조, 57턴 과적과 기도 위험, 실제 운 변화, 식량 두 번과 미감정 물약의 저장 이력을 원본과 독립 대조해 주세요. A60-IMP-01·02 종결, A50-CAT-01 별도 HOLD, A60-SPEC-01~03 별도 논의와 실물 키보드 비차단 방침은 유지합니다.

