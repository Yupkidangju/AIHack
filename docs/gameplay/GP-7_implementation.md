# GP-7 · 승인 범위 구현과 독립 감사 요청

2026-12-15 KST · Windows x64 · eec04391f8bb0f8bc621acfed170a744b46eb6be 위 작업본 · [사용자 승인 범위](GP-7.md#4-사용자-결정-요청--모두-미채택) · [ADR-0050](../../DESIGN_DECISIONS.md)

조사 당시의 [대응표](GP-7_commands.csv)와 [결정 묶음](GP-7_groups.csv)은 이전 분모다. 승인된 41개 원작 행에 걸친 개선을 구현했다. 엔진은 기존 44개와 Manage 1개로 총 45개다. 사전의 55개 주제에는 조회·안내·지원하지 않는 명령도 들어간다. 원작 전체 기능 동등성이나 감사 통과를 뜻하지 않는다.

[승인 41행별 구현 위치와 확인 수준](GP-7_coverage.csv)에서 조사 ID로 연결한다. 실창은 대표 ConPTY 또는 WebView2 조작이다. 모든 세부 경우를 두 창에서 각각 실행했다는 뜻은 아니다.

## 사용 방법

- 플레이 중 **#** 또는 Desktop의 # 버튼으로 명령 사전을 연다. **:** 는 발밑 상세로 바로 들어간다. 기존 ?는 현재 행동 목록으로 유지한다. 이름·별칭·키로 찾는다. 예를 들어 pickup, droptype, loot, known, seearmor, settle을 입력한다. 현재 불가 사유는 주제의 요구 조건과 공개된 상태까지만 표시한다.
- Classic에서는 방향키·PgUp/PgDn·휠로 찾아 Enter나 행 클릭으로 연다. 숫자를 **선택 전에** 입력하고 Enter로 행을 표시한다. 수량을 생략하면 그 행의 최대 허용량이다. 다시 선택하면 해제된다. Letter에서는 선택한 뒤 새 문자를 누른다. *는 표시된 검색 결과 전체, @는 그 결과 반전, ~는 역순, Tab은 색인, !는 확정, Esc는 취소다. 전체·반전은 현재 선택을 표시 결과 기준으로 다시 만든다.
- Desktop에서는 검색 후 행을 누르거나 Enter로 주제를 연다. 실행할 행을 선택하고 개수를 편집한다. Select listed, Invert, Clear, Reverse와 숨겨진 선택 수를 지원한다. Confirm selection으로만 확정한다. Esc나 닫기로 취소한다. 선택한 뒤 필터를 바꿔도 같은 물건을 가리킨다.
- 한 번에 같은 작업의 최대 52행을 선택한다. 긴 목록은 먼저 필터로 좁힌다. 한 행의 부분 수량은 1턴이며, 가방 문자 재배정·분리·합산과 정보 조회는 무턴이다. 턴 소비와 어댑터 리비전 증가는 별개다. 확정된 행마다 몬스터와 상태가 진행한다. 선택 순서로 실행하고 중단되면 완료 행은 유지한다. 새 게임·이전 저장·기존 단일 명령의 의미를 유지했다.

## 승인안 이행

|묶음과 원작 행 수|사용할 수 있는 경로|경계|
|---|---|---|
|Z 1|이력 M 또는 Messages. 미배정 Ctrl·Alt 문자 차단|Ctrl+P를 새 이력 키로 등록하지 않았다. Shift와 전용 방향·편집 키는 기존 처리|
|A 6|#의 Help, 키·별칭 검색, 실행 후보와 비활성 주제, Unavailable, 질문 취소·방향 선택|원작 키 체계 전체 교체나 임의 명령 문자열 실행 없음|
|B 21|Underfoot, Nearby, Terrain, Overview, Inventory, Equipment, Discoveries, Status, Spells, Messages|알려진 위치·기호·좌표·지형·각인과 인접 행동을 목록에서 탐색한다. 기존 지도 조사·클릭도 유지한다. 기억되지 않은 과거 정보 복원, 새 백과사전 또는 원작의 맹목 접촉 판정은 제외|
|C 8|Pickup, Drop, Split, Merge, Letter, Settle, 기존 단발 Throw와 목록 선택|한 행의 수량 지정, 여러 행, 부분 외상 결제, 문자열·종류·BUC·미결제 검색. 같은 상태의 첫 호환 묶음에 합산한다. 부분 결제는 유료분을 담을 빈 칸이 필요하다. 소모 후 남은 금액은 기존 Pay에서 처리한다. 연사는 보류|
|D 5|Put, Take, Tip, Eat, Offer|가방과 발밑 출처를 표시한다. Tip은 선택한 내용물을 바닥으로 옮긴다. 미결제 음식·제물은 먼저 결제하고 승천 아뮬렛은 직접 들어야 한다. 안장과 원작 m 키 재배정은 제외|

## 실행 및 보존 계약

[공통 사전](../../crates/aihack-runtime/src/adapter/field.rs)이 공개 관측에서 설명과 선택 행을 만들고 비공개 의도는 직렬화하지 않는다. 식별 목록과 방문 층은 기존 지식·탐험 자료로만 구성한다. [Classic](../../apps/aihack-tui/src/tui/directory.rs)과 [Desktop](../../apps/aihack-desktop/src/Directory.tsx)은 편집 상태만 유지한다. Desktop은 기존 game_submit의 header와 picks를 사용한다. 빈 배열은 조회, 그 밖에는 세션·리비전·주제·행에 귀속된 128비트 토큰과 수량, 필요한 경우 새 문자만 보낸다. 기존 actionId와 choice 형식도 유지했다.

서버는 다른 세션, 오래된 선택, 중복 개체, 범위 밖 수량, 다른 주제 혼합을 첫 실행 전에 거절한다. 이후에는 현재 상태에서 같은 내부 대상과 수량 한도가 여전히 유효한지 확인한다. 위치·층 변경, 피해·전투·새 위협, 마비·상태 악화·위험 사건, 쇠약·새 과적, 대상 변경 또는 거절 시 잔여 작업을 중단한다. 메뉴 대기열은 저장·AI 관측에 들어가지 않는다.

[Manage와 ItemTask](../../crates/aihack-core/src/action.rs#L191)는 확정된 행을 나타낸다. [세션](../../crates/aihack-runtime/src/session/manage.rs)이 기존 복제 트랜잭션에서 [물품](../../crates/aihack-runtime/src/systems/items.rs)·[용기](../../crates/aihack-runtime/src/systems/containers.rs)·[제단](../../crates/aihack-runtime/src/systems/altar.rs) 규칙을 재사용한다. 부분 분리는 원래 ID에 잔량을 유지하고 해당 부분만 새 ID로 만든다. 상태와 지식·채무 출처를 복사하고 소유 관계를 갱신한다. [사건 기록](../../crates/aihack-runtime/src/session/item_history.rs)은 처리 당시 명칭과 처리 수량을 사용한다. 저장 스키마와 구형 명령의 의미는 유지한다. 새 Manage 직렬화는 새 실행파일에서 재생해야 한다. 기존 UI에 별도 리플레이 파일 자동 생성 기능을 추가하지 않았다.

## 검증과 남은 판정

자료는 target/v04/gameplay/GP-7/impl1, WebView2 화면은 target/v04/P8/webview/gp7-final 및 gp7-magic에 있다. 최초 실패 회귀는 red.log, 승인 전 실제 실행은 study1/ctrl.log와 [조사 기록](GP-7.md)에 보존했다.

|시험|관찰 결과|근거|
|---|---|---|
|GP7-01|수정 전 Ctrl+P는 기도, Ctrl+L은 동쪽 이동으로 2턴·RNG 2. 수정 후 동일한 ConPTY 입력 두 번 모두 0턴·RNG 0, 각 저장이 원본과 동일했다. Ctrl·Alt 문자 합성 입력도 거절했다.|red.log, green.log, classic.log, ctrl.py|
|A68-IMP-01|수정 전 돌 39개에서 엔진이 승인한 행이 없었다. 수정 후 38·39개 모두 후보가 있다. 보이지 않는 일반·마법 가방만 다른 사본의 사전은 동일하다. 일반 중첩은 용량 초과 거절, 마법 중첩은 기존 피해 처리다.|[GP-7 검사](../../tests/gp7.rs), extra.log|
|감사 68의 실제 사본|돌 39개·용량 400에서 Classic C → 2 → f와 Desktop ? 검색·f 행으로 확인 후 실행했다. 두 결과가 1턴·RNG 3·피해 9로 같고 저장 바이트가 일치했다.|magic.log, magic.py, magic.mjs|
|상점 동일 입력|GP4 상점 사본에서 두루마리 2개 중 1개 획득 후 턴 1·RNG 2·채무 80·금액 500, Settle 후 턴 2·RNG 4·채무 0·금액 420. 두 시점 모두 Classic과 Desktop의 저장 SHA-256 일치.|native.log, finalweb.log, [실창 검사](../../apps/aihack-desktop/tests/gp7.mjs)|
|정렬과 복수 선택|실제 Desktop의 발밑 37행 전체 선택·반전·필터·역순 후 단검과 돌 한 행을 선택했다. 2턴 후 돌 35행만 남았다. 과적 중단·중복·다른 세션·오래된 토큰은 Rust에서 대조했다.|finalweb.log, extra.log|
|소유·재개|수납 한도에 일부만 들어가는 묶음, 부분 줍기·버리기·결제·분리·합산·문자·꺼내기·쏟기, 바닥 음식·제단을 통제 상태로 시험했다. 직렬화 후 저장과 관측을 대조했고 0턴 문자 변경과 부분 버리기를 Headless로 재생했다.|extra.log|
|정보 보호|숨은 문·관측 밖 생물의 변화가 공개 화면과 사전 직렬화를 바꾸지 않았다. 미감정 반지는 외형으로만 표시했고 행에 원시 개체 번호를 보내지 않았다.|[P7 검증](../../tests/v04_p7.rs), extra.log|

초기 시험에서 저장하지 않는 공격 프로필의 내부 이름까지 구조체 비교에 포함한 검사를 바로잡아 실제 저장 바이트와 복원 관측을 비교했다. Desktop # 시험은 Shift+Digit3를 사용했다. 첫 Classic 비교기는 0인 채무 필드의 직렬화 생략을 처리하지 못했다. 기본값 0을 적용해 새 폴더에서 재실행했다.

### 실행 결과와 감사 경계

- 루트 회귀는 15개 대상 173건 통과했다. 별도 세션·선택 토큰 검사를 1건 추가한 뒤 GP-7 11건과 P7 14건을 재검사했다. 잠금 자식과 반복 실행은 합산하지 않는다. 숨은 문·생물·미식별 반지 대조는 기존 P7 검사에 사전 검사를 더했다.
- Classic·Headless 69건, 실제 WebView2 선별 7건, 루트 전체 대상 컴파일, Clippy 경고 오류화, TypeScript, rustfmt, Prettier, 문서 검사, git diff --check 통과. 근거는 finalreg.log, extra.log, classic_tests.log, finalweb.log, workspace.log, lint2.log, docs.log다.
- 수동 호환 P6에서 승천 2,135턴 8eb83194ee9e2b69와 사망 692턴 b5f96ddfe3d3e8e8이 유지됐다. P9는 Classic→Desktop→Classic과 역순 각각 9개 체크포인트, full·tail 재생 9턴, landing·terminal·V1·V3 복원, 손상·미지원 6건 원본 보호를 통과했다. p9.log와 target/v04/P9/exchange-0189314c89e648f0b2d9946365e0178b에 기록했다.
- 이후 Underfoot·Nearby와 기도 비용 설명을 명확히 하고 loot 검색을 용기 항목으로 좁혔다. 최종 Windows 릴리즈 빌드에서 GP-7 11건·P7 14건·문서 14건과 실제 Desktop GP-7 2건을 다시 확인했다. lastclassic.log와 lastweb.log의 두 시점 저장은 양 UI에서 일치했다. 재검사는 전체 집계에 더하지 않았다. 마지막 안내 변경 후에는 P9 전체를 반복하지 않았다. 워크스페이스 전체 시험 실행, 물리 키보드·IME, 실제 AI 호출, 타 OS·원격 CI·배포는 미검증이다. A70-IMP-01은 별도 비차단 후속으로 유지한다.

~~~powershell
$env:CARGO_TARGET_DIR="$pwd/target/v04-p1"
$env:CARGO_PROFILE_TEST_DEBUG="0"
$env:CARGO_PROFILE_TEST_INCREMENTAL="false"
$opt=@("--config","profile.test.package.aihack-runtime.opt-level=1","--config","profile.test.package.aihack-core.opt-level=1")
cargo test --locked @opt -p aihack --test gp7 --test v04_p7 --test v04_p6 --test v04_p9 -- --nocapture
cargo test --locked @opt -p aihack-tui -p aihack-headless
cargo build --locked --release -p aihack-tui -p aihack-headless
cargo build --locked @opt -p aihack-tui --profile test --example p9_classic
$env:CARGO_TARGET_DIR="$pwd/target/v04-desktop"
$env:AIHACK_TEST_BATCH="gp7-"+[guid]::NewGuid().ToString("N")
Push-Location apps/aihack-desktop
npm run typecheck
npm run tauri build -- --no-bundle -- --locked
node --test tests/gp7.mjs
Pop-Location
./scripts/check-p9.ps1
~~~

양 UI 바이트 대조는 impl1과 같은 깊이의 빈 폴더에 native.py 사본을 놓고 python native.py fresh를 실행한다. AIHACK_GP7_COMPARE에 fresh 절대 경로를 지정한 뒤 새 배치명으로 gp7.mjs를 실행한다. ctrl.py는 조사 당시의 초기 저장 사본, magic.py와 magic.mjs는 감사 68의 magic-39-BagOfHolding-false.json 및 shift.json 사본을 사용한다. 기존 실행 폴더를 재사용하지 않는다.

**독립 감사 요청** · 승인 41행과 미채택 경계를 확인하고 GP7-01과 A68-IMP-01의 종결 여부를 판정한다. 새 명령의 세션·행 재검증, 수량·장비·채무 보존, 중간 위험 중단, 발밑 출처와 식별 전후의 공개 범위, 저장·재생 결과를 중심으로 검토한다. 보존본은 .antigravity/archive/20261215-eec04391f8bb-GP7-impl/evidence.zip이다. 이 요청은 배포 판정과 별개다.

## 감사 73 시정 기준 · 당시 기록 · 2026-12-15 KST

[감사 73](../audit/audit_report_73.md) 당시 GP-7 HOLD. GP7-01과 A68-IMP-01은 종결됐다. 릴리즈 판정은 보류한다. 기존 승인 계약과 단일 명령·재생 의미를 유지한다. 격리한 감사 입력과 자동 검사에서 세 실패를 먼저 고정한 뒤 공통 사전과 양 UI를 수정한다.

1. A73-IMP-01 · 대소문자를 구분하지 않는 상태 단어 Cursed, Uncursed, Blessed, BUC? 는 조작하는 물건의 공개 상태와 정확히 일치해야 한다. 그 밖의 단어는 부분 일치, 여러 단어는 모두 일치한다. 필터 결과를 기준으로 전체·반전·역순과 미일치, 취소 후 불변을 확인한다.
2. A73-IMP-02 · Take·Tip의 자식, Put의 넣을 물건과 용기의 공개 수량·BUC·보정·잔량·부식 및 위치를 구별한다. 용기 상태가 내용물 상태 검색에 섞이지 않게 한다. 숨은 값이 달라도 표시·후보는 같아야 한다.
3. A73-IMP-03 · 사전의 Eat·Offer는 원점포나 위치에 관계없이 미결제 물건을 후보와 확정 경계에서 제외한다. 부분 결제 후 결제된 물건만 허용한다. 기존 단일 명령은 별도 대조군이다.

양 UI에서 실제 선택·취소·확정과 저장 재개를 대조한다. 소유·수량·장비·채무·금화·턴·난수 추출과 공개 이력을 비교하고 독립 재감사를 요청한다.

[감사 73 시정 결과](../audit/audit_report_73_remediation.md)와 검증 증거를 제출했다. 당시 판정은 재감사 대기였다.

## 재감사 74 · GP-7 PASS

2026-12-15 · [독립 재감사 74](../audit/audit_report_74.md)에서 A73-IMP-01·02·03이 모두 종결됐다. GP-1~7의 승인 범위는 단계별 독립 감사를 완료했다. 릴리즈·배포와 미채택 기능 구현은 별도 지시까지 보류한다.

[공통 행](../../crates/aihack-runtime/src/adapter/field.rs#L54)과 [Classic](../../apps/aihack-tui/src/tui/directory.rs#L41)·[Desktop](../../apps/aihack-desktop/src/Directory.tsx#L58)의 검색 조건, [물건과 용기 표시](../../crates/aihack-runtime/src/adapter/field.rs#L769), [선결제 판정](../../crates/aihack-runtime/src/adapter/field.rs#L430)과 [실행 직전 검사](../../crates/aihack-runtime/src/adapter/field.rs#L960)를 대조했다. 사전의 상태 비교와 일반 행동에 상태를 전달하는 범위는 구별해야 한다. [일반 등록 경로](../../crates/aihack-runtime/src/adapter/field.rs#L641)는 일부 물품의 공개 상태를 전달하지 않는다. A74-IMP-01과 A70-IMP-01은 [비차단 추적 목록](../GAMEPLAY_REWORK_ROADMAP.md#비차단-known-issue)에 남긴다.

감사 증거는 target/v04/gameplay/GP-7/audit74와 .antigravity/archive/20261215-eec04391f8bb-GP7-Audit74/evidence.zip에 있다. verify.log의 최종 저장 11쌍과 중간 정산 1쌍 일치, subject.log·adjacent.log·oracle.log의 상태 검색 반례를 함께 보존한다.
