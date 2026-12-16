# GP-7 감사 73 시정 · 독립 재감사 요청

2026-12-15 KST · Windows x64 · [감사 73](audit_report_73.md) · [구현 계약](../gameplay/GP-7_implementation.md) · [화면 계약](../../designs.md) · [ADR-0050](../../DESIGN_DECISIONS.md)

**세 건의 시정과 코더 검증을 완료했다. GP-7 HOLD와 릴리즈 판정 보류를 유지한다.** GP7-01과 A68-IMP-01은 감사 73에서 종결됐다. GP-1~6 기존 판정과 A70-IMP-01의 비차단 추적을 유지한다.

## 1. 수정 전 실패 고정

제품 수정 전에 GP7-impl 매니페스트 92개 파일과 감사 73 ZIP의 SHA-256을 대조했다. 감사용 입력 사본과 [신규 회귀](../../tests/gp7/audit73.rs) 4건으로 먼저 실패를 확인했다. 원래 감사 보고서·입력·사용자 슬롯은 수정하지 않았다.

|ID|실패와 원인|수정 후|
|---|---|---|
|A73-IMP-01|시드 42 기사 0턴. cursed가 uncursed의 일부로 일치했다. 양 UI에서 5개를 모두 버려 가방 0개, 턴·RNG 5, SHA-256 앞 16자리 0bdd7ef3f4d21785였다.|0행, 실행 없음. 가방 5개와 장검·갑옷·방패 장착, 0턴·RNG 0, 원본 해시 ae9fdff96e8e2870 유지|
|A73-IMP-02|바닥 자루 #1에 같은 수량의 돌 2행. 이름만 사용해 Take·Tip에서 같은 문구였다. Blessed 검색 결과 0행이었다.|두 상태를 확정 전에 구분한다. Blessed 1행과 Cursed 1행, 다른 상태 0행. 같은 용기의 상태는 자식 상태 검색에 영향을 주지 않는다.|
|A73-IMP-03|가방의 기존 단일 후보를 재사용해 미결제 g가 사전의 Eat와 Offer에 나타났다. Eat 실제 실행은 2→3턴, g 소멸, 채무 125g·보유 500g이었다.|두 주제 모두 유료분 d만 남는다. 미결제 g의 소비 없이 2턴·RNG 4, 금액 불변. 분리 결제 후 새 h만 추가로 허용된다.|

초기 실패는 red.log, native-red.log, web-red2.log에 있다. web-red.log는 비교용 take-0.json 사본을 준비하지 않아 중단된 첫 실행이다. 누락된 비교본만 복사해 새 배치에서 재실행했다.

## 2. 시정 방식

- [공통 Rust 사전](../../crates/aihack-runtime/src/adapter/field.rs)은 각 물품 행에 대상의 공개 ItemFacts에서 얻은 상태를 별도 제공한다. [Classic](../../apps/aihack-tui/src/tui/directory.rs)과 [Desktop](../../apps/aihack-desktop/src/Directory.tsx)은 상태 단어를 대소문자 무관 완전 일치로, 다른 단어를 부분 일치로 처리한다. 검색어 모두를 충족한 결과로 전체·반전 대상을 만든다. 빈 결과는 확정하지 않는다. 검색과 정렬은 토큰을 재구성하지 않는다.
- Take·Tip은 내용물 자체의 공개명·수량·BUC·알려진 보정·잔량·부식 뒤에 용기를 표시한다. Put은 보내는 물건과 대상 용기를 구분하며 일부 수납만 가능한 경우도 같은 규칙을 적용한다. 미감정은 BUC?로 표시한다. 비공개 BUC·보정·잔량만 바꾼 사본의 사전 직렬화가 같았다. Classic은 선택 행의 긴 뒷부분을 최대 두 줄에 이어 표시한다.
- 사전에서 Eat·Offer 후보 구성과 제출 직전에 소지품·발밑의 미결제 상태와 출처를 확인한다. 현재 후보와 일치하지 않는 이전 토큰은 거절한다. 바닥 직접 실행은 Manage의 기존 검사를 유지한다. 기존 단일 Eat·Offer는 별도 사본에서 소비되고 채무가 유지됐다. 이 차이는 호환 계약에 따른 것이다. CommandIntent, 세이브 구조, 재생 명령과 거래 규칙은 그대로다.

## 3. 실제 UI 대조

Windows 80×24 ConPTY와 640×480 WebView2에서 동일한 격리 입력을 사용했다. 기본 저장은 GP-6에서 생성한 기사다. 혼합 상태·용기·상점·제단은 통제 표본 F다. 각 UI에서 저장 후 다시 열고 재저장했다. verify.py로 최종 11쌍과 중간 정산 1쌍의 전체 바이트, 실제 보유자·가방 문자·부모와 자식 관계·수량·장착·원점포·턴·난수 추출·금액을 대조했다.

|표본|확인 결과|턴 / RNG 추출|채무 / 금화|
|---|---|---:|---:|
|drop|전부 Uncursed인 기사에서 cursed 검색 후 전체·반전이 빈 상태. 가방 a~e와 장착 3개 유지|0 / 0|0 / 50|
|mixed|Cursed·Uncursed·Blessed·미상 혼합. 역순, 대소문자 혼합과 food 조합, 전체·반전·재반전 후 d만 (8,4)에 놓임. 미감정 방패 포함 장착 유지|1 / 1|0 / 50|
|cancel|Blessed 물약 선택 후 Esc. 보유·장비·저장 불변|0 / 0|0 / 50|
|take|Blessed 돌만 f로 획득하고 Cursed 돌은 부모 자루 안에 유지|1 / 1|0 / 50|
|tip|Cursed 돌만 바닥으로 쏟고 Blessed 돌은 자루 안에 유지|1 / 1|0 / 50|
|partial|내용물 순서를 바꾼 Blessed 자루에서 Cursed 돌 3개 중 2개만 f로 획득. 자루에는 Cursed 1개·Blessed 3개|1 / 1|0 / 50|
|put|Blessed 자루 검색이 원본 선택에 섞이지 않음. Uncursed 식량 d만 자루로 이전|1 / 1|0 / 50|
|eat / offer|Mines 1 상점과 Main 3 제단에서 각각 g가 후보에 없고 취소 후 원래 상태 유지|2 / 4|125 / 500|
|중간 정산|미결제 g 식량 2개의 1개만 45g 결제. g 외상 1개, h 결제 1개, 기존 d 2개. 채무 170→125|3 / 6|125 / 455|
|settle|정산 후 h만 먹었다. 원점포 Mines 1과 g 외상 수량 유지|4 / 8|125 / 455|
|paid|같은 정산 결과 사본을 제단으로 옮겨 h만 봉헌했다. d·g와 원점포의 채무 유지|4 / 6|125 / 455|

실행기 보정도 구분했다. ConPTY 드라이버는 대문자 S마다 저장을 기다린다. 혼합 검색어의 S를 소문자로 바꿔 대소문자 혼합 조건을 유지했다. 수동 작성한 혼합 JSON의 buc_known=false는 저장기가 기본값이라 생략한다. 이 한 필드 외의 상태 일치를 대조한 뒤 게임이 재저장한 정규 사본으로 취소를 다시 실행해 전체 바이트 불변을 확인했다. 근거는 native-green.log, retry.log, cancel.log, web1.log, plusnative.log, plusweb.log, verify.log다.

## 4. 검증과 재현

- 루트 Rust 15개 대상 181건 통과(잠금 자식 중복 제외). 이후 선결제 이전 토큰·미결제 바닥 직접 요청 거부 회귀를 보강하고 감사 73 전용 8건 모두 재검사했다. Classic·Headless 69건과 실제 Desktop GP-7 3건 통과. 별도 양 UI 비교는 중복 합산하지 않았다. rust.log, final.log, clients.log, gp7web.log 참조.
- GP7-01 조합키, A68-IMP-01의 38·39개 후보·숨은 중첩 비교, GP-1~6 관련 회귀 및 P9 Rust 재생·호환 검사 통과. P6 승천 2,135턴 8eb83194ee9e2b69와 사망 692턴 b5f96ddfe3d3e8e8 유지. Windows Classic·Headless·Desktop release 빌드, TypeScript, Clippy 경고 오류화, rustfmt, Prettier, 문서 검사와 git diff --check 통과. 전체 P9 실창 교환·워크스페이스 전수 검사·물리 키보드·타 OS·실서비스 AI·원격 CI는 이번에 반복하지 않았다.

~~~powershell
$env:CARGO_TARGET_DIR="$pwd/target/v04-p1"
$env:CARGO_PROFILE_TEST_DEBUG="0"
$env:CARGO_PROFILE_TEST_INCREMENTAL="false"
$env:CARGO_BUILD_JOBS="2"
$opt=@("--config","profile.test.package.aihack-runtime.opt-level=1","--config","profile.test.package.aihack-core.opt-level=1")
cargo test --locked @opt -p aihack --test gp7 --test v04_p4 --test v04_p6 --test v04_p7 --test v04_p9
cargo test --locked @opt -p aihack-tui -p aihack-headless
cargo build --locked --release -p aihack-tui -p aihack-headless
cargo build --locked @opt -p aihack-tui --profile test --example p9_classic
$env:CARGO_TARGET_DIR="$pwd/target/v04-desktop"
$env:AIHACK_TEST_BATCH="gp7-fix73-"+[guid]::NewGuid().ToString("N")
Push-Location apps/aihack-desktop
npm run typecheck
npm run tauri build -- --no-bundle -- --locked
node --test tests/gp7.mjs
Pop-Location
~~~

추가 증거는 target/v04/gameplay/GP-7/fix73, 화면은 target/v04/P8/webview/gp7-fix73-{red2,web1,web2}, 보존본은 .antigravity/archive/20261215-eec04391f8bb-GP7-fix73/evidence.zip이다. 감사 73의 별도 보존본 SHA-256은 b32013145942c4d9ea0d3ae19a2d3a9336cb6c5d46dc8e5def58a99af7c9613e다.

실창 사본 재현은 fix73과 같은 깊이의 새 빈 폴더에 보존한 조사 스크립트를 복사하고 prepare.py로 cases를 만든다. 표본 기반 Rust 회귀는 AIHACK_A73_DIR에 cases 절대 경로를 지정하고 --test gp7 audit73으로 실행한다. 환경 변수가 없으면 자체 생성 표본을 쓴다. Classic은 repeat.py green green drop take tip partial, repeat.py green second mixed eat offer settle을 사용한다. 취소는 새 폴더에서 repeat.py green second cancel의 재저장 후 기본값 생략 차이를 확인하고 cancel.py green canonical cancel로 재검사한다. 이어서 follow.py, plus.py green verify paid put 순으로 실행한다. Desktop은 별도 배치에서 node web.mjs web1과 node plus.mjs web2 paid put을 사용한다. verify.py로 양쪽 저장을 비교한다. 기존 감사 폴더나 사용자 저장을 출력 대상으로 사용하지 않는다.

## 5. 재감사 요청

A73-IMP-01은 혼합 상태와 빈 결과 일괄 선택, A73-IMP-02는 원본과 용기의 상태가 다른 경우 및 미감정 대조, A73-IMP-03은 가방·바닥의 선결제와 원점포가 다른 제단에서 부분 정산 후 실행을 확인한다. 실제 보유자·장비·수량·잔여 채무·턴·복원을 최종 기준으로 GP-7 독립 재감사를 요청한다. 릴리즈 판정은 별도 지시까지 보류한다.

