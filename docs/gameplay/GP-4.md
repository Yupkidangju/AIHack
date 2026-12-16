# GP-4 발밑 선택과 루팅

2026-12-15 KST · [로드맵 §3](../GAMEPLAY_REWORK_ROADMAP.md) · [코더 인계서](../CODER_HANDOFF_GAMEPLAY_REWORK.md) · 구현 문서 표준 §14, 코딩 표준 §5~6

[감사 67](../audit/audit_report_67.md)에서 GP-3 PASS. Classic apply_candidate의 방향 우선 선택, Desktop restoreFocus의 호출 행·지도·활성 탭 순서가 spec.md·designs.md·ADR-0048의 필수 선택과 취소 기준에 맞는다. A66-IMP-01·A66-DBG-01 종결. 감사 67은 초기 구현 참여자의 시정본 재검증으로 별도 인적 승인과 구분한다. HEAD eec04391f8bb0f8bc621acfed170a744b46eb6be 위의 작업본과 실행 파일은 target/v04/gameplay/GP-4/run1/before.zip에 원본 대조 후 보존했다.

## 구현 전 확인 기준

공통 Rust observation에서 공개 후보를 만들고 adapter/view에서 발밑·가방·용기·거래 행과 현재 actionId를 연결한다. Classic은 input·play_menu의 문자·번호·좌표, Desktop은 selection·Panels·main의 필터·정렬과 클릭을 대조한다. 처리부는 systems/items·containers·shop·npc, 이력은 session/item_history에서 확인한다.

|ID|선택 경로와 경계|완료 기준|
|---|---|---|
|01|발밑 0·1·복수, 포인터 이동, 쉼표·목록·취소|0은 미제출, 1은 기존 Pickup, 복수는 확정 전 무턴. 첫 대상과 추가 PickupItem의 실제 ID 및 남은 바닥 확인|
|02|동명 +0/+3 순서 교체, 미감정·잔량 0·부식|공개 차이만 표시. [A61-IMP-01](../audit/audit_report_61_remediation.md) 연결. 숨은 값에 따른 정렬·표시 차이 금지|
|03|Classic 10행 초과, Desktop 단축키 수 초과|번호·페이지·마우스 또는 검색으로 마지막 대상까지 도달. 취소와 낡은 선택은 무변화|
|04|소지·바닥 용기, 동일 이름 내용물과 정렬·필터|선택한 용기와 자식만 이동. 넣기·회수의 소유자·문자·수량·무게·채무 대조|
|05|가방 52칸, 합산 허용·불가, 미결제|합산량과 획득량, 중복·유실 없음. 실패는 턴·RNG·저장 불변. 숨은 상태로 후보를 미리 거르지 않음|
|06|상점 줍기·반환·지불, 일반 구매|원점포·미결제 단가·총액·채무와 금화 일치. 구매와 외상 습득 구분|
|07|140/140 이동 → 160/140 과적 → 해소 → 재이동|한 플레이의 이력과 저장 교환·재개 후 다음 행동을 동일 입력과 비교|

정상 진행 N과 통제 표본 F를 구분한다. 실제 차이는 수정 전 실패를 먼저 고정하고, 동일 입력으로 결과 상태·턴·RNG·저장 및 양 UI를 검증한다. GP-1~3과 이전 저장 계약을 유지한다. 일괄 획득·수량 분할 규칙과 GP-5는 제외한다.
### 검토 중 발견한 조건

Classic C의 바닥 용기 행은 이름만, Desktop contents.container와 ContainerPut·Take의 대상은 이름만 사용한다. 발밑에서 구별되던 용기가 같은 표시로 바뀌는지 검증한다. Desktop Pack은 내용물 수량을 표시하지만 Actions와 ?의 Take가 수량을 잃는지도 대조한다. 용기 안 물건이 든 자루를 넣을 때 후보는 자루 자체 무게만, 실제 처리부는 재귀 총중량을 사용하는 차이가 있다. 공개된 무게에 한정해 확인하고 숨은 속성으로 후보를 구분하지 않는다.
### 인접 공개 경계

목적지의 사용량은 재귀 총중량을 그대로 읽으므로 바닥 자루 안에 든 자루의 비공개 내용물에 따라 넣기 후보가 달라질 수 있다. 바깥 자루와 직접 보이는 내용물이 같은 상태를 한 쌍으로 고정한다. 같은 공개 속성의 바닥 용기도 현재 발밑 순서로 구분할 수 있는지 확인한다.
## 수정 전 결과와 계약 결정

red2.log에서 6건 중 5건 실패, ui-red.log에서 2건 중 자루 사례 실패. Classic C의 두 자루가 모두 sack (floor), Desktop 꺼내기 3개가 모두 Take rock from sack이었다. 37번째 바닥 물건은 Classic 4페이지와 Desktop 필터에서 정상 선택됐다.

용량 200의 빈 자루에 자루(15)와 직접 공개된 돌 19개(190)를 넣는 명령은 표시됐지만 거절됐다. 반대로 바닥 자루 안쪽 자루의 보이지 않는 돌 1·17개에 따라 장검 넣기 후보가 달랐다. 공개된 직접 내용물의 무게까지만 후보에 쓰고 실제 수납은 기존 전체 무게·깊이·폭발 순서를 유지한다. 숨은 내용물 때문에 실제 시도가 거절될 수 있다. 마법 가방의 폭발 여부를 비공개 내용물로 미리 판정하지 않는다.

동일 이름 바닥 용기는 발밑 전체의 공개 순번 floor #N으로 연결한다. 이는 이번 관측에서 비교하는 표시이며 입력은 실제 후보와 선택 ID를 쓴다. 해당 칸의 개체가 바뀌면 순번을 다시 매긴다. 용기의 보이는 속성과 꺼내기 묶음 수량을 명령 목록에 유지한다.
### 재개와 리플레이 보완

기존 P9의 습득 이외 재생과 별도로 단일 Pickup과 복수의 추가 PickupItem 후 Wait를 실제 헤드리스 재생으로 검증한다. 외상 습득 후 Classic과 Desktop 사이에 1턴과 6턴 저장을 넘기고 7턴의 연속 실행 대조군까지 비교한다.
## 구현 결과

- [공통 공개 표시](../../crates/aihack-runtime/src/adapter/view.rs)와 adapter.rs에서 바닥 용기 이름에 공개된 속성과 전체 발밑 순번을 붙인다. [Classic C](../../apps/aihack-tui/src/tui/play_menu.rs)와 [짧은 화면](../../apps/aihack-tui/src/tui/mod.rs)도 같은 함수를 쓴다. Desktop의 Pack·Actions·?는 공통 응답을 이용한다. 여러 개를 꺼내는 명령에는 x수량을 추가한다. 같은 이름과 공개 속성이 같아도 현재 칸의 서로 다른 자루를 구별한다. floor #N은 정렬한 검색 결과나 페이지의 단축키가 아니다. 실행은 기존 actionId 및 용기·자식 쌍을 유지한다.
- [후보 생성](../../crates/aihack-runtime/src/observation.rs)은 직접 보이는 내용물의 단위 무게와 수량을 합한다. 공개 상태만으로 수납 용량 초과가 확정되는 일반 자루는 후보에서 제외한다. 잠긴 용기 안과 재귀 내용물은 미리 읽지 않는다. 마법 가방을 대상으로 넣는 경우 중첩 효과가 용량 검사보다 먼저 실행될 수 있으므로 넣을 용기의 내용물로 그 시도를 미리 제한하지 않는다. 실제 수납·폭발·합산·과적·거래 규칙과 저장 구조는 바꾸지 않았다.
- [Rust 검사](../../tests/v04_p4/gp4.rs)는 v04_p4의 Classic 키·마우스 경로, SessionAdapter·직접 제출과 저장 결과를 대조한다. [Desktop 검사](../../apps/aihack-desktop/tests/gp4.mjs)는 package.json에 연결했다. tests/fixtures/gp4-{bags,pile,shop}.json.gz는 같은 시드에서 생성한 통제 입력의 압축 사본이다.

### 판정과 근거

기본 시드 42 기사. N은 실제 진행, F는 저장 검증을 통과한 통제 상태다. 실창을 별도로 표기했다.

|ID|실제 결과|검증 자료|
|---|---|---|
|01|F 빈 바닥에서 쉼표 미제출. 단일 감정 완드는 알려진 uses 0 표시 후 기존 Pickup으로 1턴 획득. 복수는 Esc까지 무턴, 선택 후 낡은 ID 거절|verified.log, a60-pile|
|02|F +0/+3 장검의 순서를 바꿔도 대상 일치. 미감정 수치만 다른 두 장검은 같은 문구. 잔량 0과 미상, 부식 1 표기 및 부식이 다른 돌의 합산 거부 확인|audit61_floor_facts, v04_p5, a61-swords|
|03|F 돌 36개와 단검 한 개. Classic 쉼표 → > 3회 → 7 또는 해당 행 클릭, Desktop 지도 호버 → Underfoot → 취소 → 쉼표 → dagger 검색 → Enter. 단검만 획득하고 바닥에 36개 남음|gp4_long_pile_click_number_and_last_id, gp4-pile|
|04|F 바닥 자루 두 개와 같은 이름의 돌 세 묶음. Classic C22, Desktop 명령 검색 취소 후 역정렬과 Blessed 필터에서 두 번째 자루의 2개 행을 선택. 다른 한 개씩 두 묶음 유지, 가방 120→140, 채무 0. 다시 읽은 후 Wait 확인|gp4-bags, v04_p8, gp4_nested_hidden_contents_cannot_signal_capacity|
|05|F 가방 52칸. 바닥과 바닥 자루에서 식량 2개를 기존 d에 합쳐 1→3, 원본 소멸·52칸 유지·167→207·1턴·RNG 1. 숨은 저주로 합산 불가한 경우 선택 전 공개 응답 동일, 거절 뒤 저장·0턴·RNG 0 유지|gp4_full_pack_keeps_hidden_merge_rules_private|
|06|F Mines 1의 미결제 두루마리 2개. 단가 80, 원점포·수량과 160g 청구 대조, 반환으로 채무 해소 후 재획득·결제. A61-DBG-01의 별도 매입은 d 식량 x1씩 두 번과 f murky potion x1 유지|gp4-shop-recovery, audit48, audit61_buy|
|07|N P6 시작 키열로 진행해 140/140에서 이동 가능, 160/140에서 이동 차단 후 q e 또는 d a로 회복하고 39턴 재이동. 아래 F에서는 채무와 저장 교환도 함께 확인|a60-overload, overload_and_recovery, exchange.log|

단일 Pickup과 ID 지정 PickupItem은 각각 원래 시작 저장에서 명령을 직렬화하고 Headless로 2턴까지 재생했다. 대상 개체·공개 관측·저장 결과가 연속 실행과 같았다. 단일 방식은 첫 항목을 유지한다. 추가 대상 지정은 해당 명령을 지원하는 엔진에서 같은 시작 상태로 재생하며 구 실행 파일에 새 명령 재생을 요구하지 않는다.
## 실행 및 재현

Windows x64 Classic 3abfb0f0f1df262c, Desktop 809b3b3ea56e1058, Headless 8e4ee0baf5d6d348. 식별자는 SHA-256 앞 16자리이며 exe.csv에 전체 해시가 있다. GP-3 fix66의 80개 입력과 감사 67 ZIP(f24c17672fe999a6c6b76a5b20238906c1b62495811754ae019f5ccb649d3685)을 대조했다. 시정 전후는 target/v04/gameplay/GP-4/run1에서 분리했다.

- red2.log와 ui-red.log → verified.log, ui-green.log, ui-shop.log. 초기 검사 작성 중 pairs.log의 Rust 소유권 오류는 대조에 Play 사용을 마친 뒤 저장하도록 시험만 고쳤다. 제품 실패로 세지 않는다. pairs2와 compare의 초기 입력 및 대조 저장은 final-pairs의 대응 파일과 바이트 일치했다.
- reg.log의 15개 대상 164건(당시 GP-4 9개 포함, 잠금 자식 제외), tui.log의 ma2_play·tui_contract 45건 통과. 헤드리스 재생 검사를 포함한 최종 verified.log 10건과 root-final.log의 P4 38건·문서 14건을 별도 확인했다. 재실행 중복 합산은 하지 않는다. P6 승천 2,135턴 8eb83194ee9e2b69와 사망 692턴 b5f96ddfe3d3e8e8 유지. Classic GP-3 대표 저장 9개가 모두 감사 67 pairs와 일치했다.
- Rust fmt, 런타임·TUI·v04_p4 대상 Clippy, TypeScript, Desktop 검사 파일과 package.json의 Prettier, git diff --check 통과. Git의 기존 줄바꿈 예고가 있었다.

저장소 루트에서 다음 명령을 사용한다. 보존 폴더를 재사용하지 않는다. 이전 감사 입력은 각 인계서 원본이 있는 환경에서만 연결한다.

~~~powershell
$dir=(New-Item -ItemType Directory "target/v04/gameplay/GP-4/$([guid]::NewGuid())").FullName
$env:CARGO_TARGET_DIR="$pwd/target/v04-p1"
$env:CARGO_PROFILE_TEST_DEBUG="0"
$env:CARGO_PROFILE_TEST_INCREMENTAL="false"
$env:CARGO_BUILD_JOBS=4
$env:AIHACK_A60_DIR="$pwd/target/v04/audit60"
$env:AIHACK_A61_DIR="$pwd/target/v04/fix61"
$env:AIHACK_A44_DIR="$pwd/target/v04/P3/audit44-20261213"
$env:AIHACK_A64_DIR="$pwd/target/v04/gameplay/GP-2/audit64"
$env:AIHACK_GP3_CAPTURE="$dir/gp3"
$env:AIHACK_GP4_CAPTURE=(New-Item -ItemType Directory "$dir/final-pairs").FullName
$opt=@("--config","profile.test.package.aihack-runtime.opt-level=1","--config","profile.test.package.aihack-core.opt-level=1")
cargo test --locked @opt -p aihack --test v04_p4 --test gp1 --test gp2 --test audit37_remediation --test audit44_remediation --test audit60_remediation --test v04_p5 --test v04_p6 --test v04_p7 --test v04_p8 --test v04_p9 --test save_validation --test save_load --test ui_screens --test ai_api_schema --no-fail-fast -- --nocapture
cargo test --locked @opt -p aihack-tui --test ma2_play --test tui_contract
cargo build --release --locked -p aihack-tui -p aihack-headless
cargo build --locked @opt -p aihack-tui --example p9_classic --profile test
$env:CARGO_TARGET_DIR="$pwd/target/v04-desktop"
$env:AIHACK_GP4_COMPARE=$env:AIHACK_GP4_CAPTURE
$env:AIHACK_GP3_COMPARE=$env:AIHACK_GP3_CAPTURE
$env:AIHACK_TEST_BATCH="gp4-"+[guid]::NewGuid().ToString("N")
Push-Location apps/aihack-desktop
npm run typecheck
npm run tauri build -- --no-bundle -- --locked
node --test --test-concurrency=1 --test-name-pattern="gp4-|gp3-|gp2-equipped|a60-pile|a60-overload|a61-swords|a61-shop|gp1-a62-shrink|loot-filtered-(Blessed-key|Cursed-click)" tests/gp4.mjs tests/gp3.mjs tests/gp3-boundaries.mjs tests/gp2.mjs tests/audit60.mjs tests/gp1.mjs tests/webview.mjs
cargo test --locked --manifest-path src-tauri/Cargo.toml
Pop-Location
Copy-Item -LiteralPath target/v04/gameplay/GP-4/run1/transfer.mjs -Destination $dir
node "$dir/transfer.mjs"
~~~
### 실제 창과 저장 교환 결과

Tauri Rust 검사 5건(tauri.log), Windows WebView2 표적 Node 검사 27건(부모 검사 포함)이 통과했다. web.log와 target/v04/P8/webview/gp4-final의 화면을 연결한다. 37개 목록·자루·상점 세 저장은 각각 Classic과 같았다. GP-3의 아홉 행동은 감사 67과 양 UI의 저장 해시가 일치했다. A66-IMP-01과 A66-DBG-01, GP-1의 축소 반복 차단과 GP-2의 장비 이력도 통과했다. 초기 저장 세 개는 Rust가 만든 입력과 gzip 해제 바이트를 대조했다.

F, 시드 42 기사 Mines 1 (35,3). 실제 Classic 80×24 ConPTY와 Desktop WebView2에서 같은 슬롯을 교대로 열었다. CDC는 Classic → Desktop → Classic, DCD는 역순이다. 각 실행에서 클라이언트 종료 뒤 새 프로세스가 저장을 열었다. transfer.mjs가 각 저장의 전체 바이트를 final-pairs의 대조군과 비교했다. 두 순서 모두 다음 세 지점이 일치했다(exchange.log, matched.json).

|지점|결과|턴 / RNG 추출|SHA-256 앞 16자리|
|---|---|---|---|
|쉼표 → h 차단 → S|140→150/140, f 미감정 두루마리 2개, 채무 160, 금화 500. 차단 시 추가 진행 없음|1 / 2|9f91020892b19922|
|재로드 → d f → 쉼표 → 지불 → q e → h → S|반환으로 채무 0, 재습득 160, 결제 후 0과 금화 340. 무게 130/140, (34,3) 이동|6 / 13|0088a57e34579719|
|재로드 → . → S|위치·소유·지불 상태 유지, 다음 턴 결과 일치|7 / 15|f9141a6572c8210a|

## 인계

이번 범위는 GP-4의 직접 선택과 관련된 화면·공개 후보·저장 재개다. 전체 워크스페이스·전체 E2E·기존 P9 전 프로세스 교환·실물 키보드·원격 CI·배포는 반복하지 않았다. 구형 저장은 기존 save_load·save_validation·P9 제어 및 감사 67 근거를 유지하고 새 실행 파일로 위 상점 교환을 별도 실시했다. 보존 위치는 .antigravity/archive/20261215-eec04391f8bb-GP4/evidence.zip이다.
**GP-4 독립 감사 요청** · [로드맵](../GAMEPLAY_REWORK_ROADMAP.md)과 인계서에 따라 실제 변경분·원본 입력·검증 증거를 대조해 주세요. 같은 이름의 바닥 용기와 묶음 수량, 긴 목록의 마지막 대상과 취소, 중첩 수납의 공개 한계, 52칸의 숨은 합산 조건, 외상·반환·결제·과적 해소와 양방향 재개를 우선 재현해 주세요. GP-1~3의 종결 근거와 실제 새 반례를 구분해 제품 수정 없이 다음 번호의 보고서와 코더 인계문을 남겨 주세요. GP-5는 GP-4 감사 통과 전 보류합니다.
