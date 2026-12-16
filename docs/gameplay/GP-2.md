# GP-2 물품 정보와 사건 이력

2026-12-14 KST · [로드맵](../GAMEPLAY_REWORK_ROADMAP.md) §3~4, [인계서](../CODER_HANDOFF_GAMEPLAY_REWORK.md), [P5 원장](../V04_P5_ITEMS.md), spec.md, ADR-0048, 구현 문서 표준 §14와 코딩 표준 §5~6 적용.

[감사 63](../audit/audit_report_63.md) GP-1 PASS. main.tsx의 visibleMap·returnToMap·heldMove와 style.css의 1023px 분기, spec.md·designs.md·GP-1의 초점 계약이 판정과 일치한다. A62-IMP-01·DBG-01 종결, 기존 검사 유지. 기준 eec04391f8bb0f8bc621acfed170a744b46eb6be 위의 작업본과 실행 파일을 target/v04/gameplay/GP-2/run1/before.zip에 보존했다. 감사 61 독립 종결은 별개다.

## 구현 전 판정표와 계획

|경로|현행 결정 지점|검증 기준|
|---|---|---|
|정의·이름|items.toml → ItemKind → registry → appearance → observation → adapter|130개 정의·ID·내부 종류 일대일, 이름·분류·지식과 행동 경로 대조|
|줍기·구매·합산·꺼내기|systems/items, shop, containers → session.capture_item_notes|합산 전 원본과 증가분, 결과 문자, 무게·채무 분리. [A61-DBG-01 시정](../audit/audit_report_61_remediation.md)의 식량 1→2→3과 물약 신규 매입 대조|
|드롭·분리·투척|items, projectiles, 공개 착지|묶음과 1개 구분, 미관측 좌표 보호|
|소비·읽기·사용·감정|items, tools, projectiles → 공개 이력|당시 외형과 새 감정 결과 구별, 잔량 0과 미확인 구별|
|장착·해제·교체|inventory 슬롯, items → 장비·메시지|착용 칸·개체·문자 보존, 실패 시 불변|
|변환·소멸·판매|아이템 효과와 엔티티 상태 → 사건|변경 전 명칭·수량, 공개 결과, 사라진 개체와 재사용 문자 점검|
|저장·복원|public_event_indices, item_notes, history_line|구형 문구 유지, 당시 사실만 보존, 새 저장과 다음 행동의 턴·RNG·관측 일치|

정의 전수 대조 후 실제로 다른 처리 경계만 실행한다. 정상 진행 N과 통제 상태 F를 구분한다. 누락은 실패 회귀 확보 후 문서와 공통 Rust를 정비하고 두 화면·저장·기존 회귀를 확인한다. 규칙·신규 영속 필드·공급 정책은 변경하지 않는다. GP-3는 감사 통과 전 보류한다.
### 대조 중 발견한 누락 후보

해제·판매·보관·침지·마법서 최종 사용은 일반 메시지를 만들고, 기존 capture_item_notes는 물품 전용 사건만 처리한다. 교체 장착은 새 대상만 담는다. 거래·합산·분리·감정의 기존 회귀와 함께 결과 문자, 당시 공개 이름, 수량과 이력의 재로드를 비교한다. 130종은 정의 원본과 등록 목록을 비교한 뒤 생성 가능한 통제 소지품으로 실제 공개 이름과 행동 후보를 추출한다. 자연 공급 여부와 구별한다.
## 전수 대조와 시정 기준

red2.log에서 TOML 130행, P5 원장 ID 130개와 ItemKind 130종이 일치했다. 최초 통제 검사에서 중복 생성한 승천 아뮬렛은 검증에 거절되어 기존 고유 개체를 옮겨 확인했다. 84종의 외형과 46종 고정 이름을 확인했다. 카탈로그 원본 wand와 공개 wand of magic missile의 차이는 감사 60의 의도된 교정이다.

수정 전 검사는 원장 1건 통과, 장착 교체·갑옷 해제·반지 해제·판매·용기 보관·가방 폭발·물약 변환·소원·마법서 소진 9건 실패다. 반지 해제의 기대 이름은 착용으로 식별된 결과를 사용한다. 과거 착용 기록은 당시 외형으로 유지한다. 구매는 [기존 A61-DBG-01 증거](../audit/audit_report_61_remediation.md)와 같은 식량 1→2→3·미감정 물약 검사를 재사용한다.

기존 item_notes를 활용해 공개 턴 시작 직후 행동 메시지에만 보충 설명을 연결한다. 표현을 파싱해 행동이나 종류를 추정하지 않는다. 변환·소원 결과는 실제 생성·교체·합산 ID를 내부에서만 받아 당시 공개 이름과 결과 문자로 바꾼다. 비공개·다른 사건·범위 밖 참조, 제어문자, 길이 제한 검사는 유지한다. 원시 사건·저장 필드·규칙은 보존한다. 구형 저장의 누락 이력은 재작성하지 않는다. 기존 GP-1 작업본의 엄격한 이벤트 허용 목록은 새 메시지 주석 저장을 거절할 수 있어 두 UI 모두 같은 엔진으로 갱신한다.
### 화면·인접 경계 보완 계획

공통 기록이 길어지면 Classic의 최근 메시지 메뉴가 최대 72칸 고정 폭에서 변환 결과를 자를 수 있다. 60·80열에서 M으로 끝까지 읽을 수 있는지 먼저 고정한다. 실제 Desktop·Classic의 기사 장비 해제와 재저장, 합산과 한 개 투척, 문자 재사용, 변환 결과 감정과 사후 이력 불변, 구형 이력 부재와 변이 거절을 확인한다.
clip-red.log에서 60열 M이 변환 재료 첫 글자 뒤에서 잘려 결과를 잃었다. ui-red.log의 기존 Desktop은 2턴 저장 재로드 후 방어구 해제 문구에 대상이 없었다. M의 표시 줄만 나누고 원시 사건 수, 저장 및 슬롯 조작은 그대로 둔다.
### 인접 수량 경계

헌납에서 한 개 소비 뒤 같은 ID로 ItemIdentified가 이어지는 경우 감정 시점의 잔량을 확인한다. 소비는 이전 외형 한 개, 감정은 남은 묶음 또는 마지막 한 개의 식별 결과로 구분한다. 일반 감정은 전체 묶음을 유지한다.
offer-red.log에서 Main 3의 미감정 물약 세 개 중 한 개를 바쳤을 때 실제 잔량은 2, 감정 기록은 x3이었다. 감정 사건은 결과 개체의 수량을 사용하도록 한다. 도구 계열의 별도 사용 경로인 각인도 확인한다. 충전 횟수를 아는 것과 종류만 아는 경우를 구분하고 문구에 미공개 잔량을 넣지 않는다.
## 130종 원장 결과

[GP-2_items.csv](GP-2_items.csv)는 2026-12-14 시드 42 기사 Main 1의 통제 상태에서 수집했다. [TOML](../../crates/aihack-content/src/data/items.toml), [종류](../../crates/aihack-core/src/domain/item.rs), [P5 원장](../V04_P5_ITEMS.md), 실제 로딩된 레지스트리와 [catalog 검사](../../tests/gp2.rs)의 출력이 입력이다. [생성기](../../scripts/gp2_catalog.py)는 기본적으로 대조만 수행한다. 중복·누락 0건. 무게·묶음 허용·외형 풀 일치. 고정 이름도 개체 수치는 별도 감정한다.

|분류|건수|기본 칸에서 확인한 처리 경계|
|---|---:|---|
|무기·방어구·돌|13·12·1|장착·교체·해제, 부식, 투사체 분리|
|반지·아뮬렛|12·6|장신구 슬롯, 착용으로 종류 발견, 해제|
|식량·시체|2·2|먹기·투척·펫 먹이, 시체는 종별 이름 우선|
|물약·두루마리|13·9|한 개 복용·읽기, 감정, 조건부 침지|
|완드·마법서|18·28|발사·읽기. 종류 발견과 개체별 잔량이 독립적|
|도구|11|즉시 사용 4, 문·암벽 조건 4, 용기 3|
|보석·승천 물품|2·1|해당 상점·제단의 판매·헌납, 고유 아뮬렛 중복 생성 불가|

각 종류를 한 개씩 넣고 종류 미발견과 감정 상태의 공개 이름 및 그 문자에 직접 연결된 후보를 실제로 투영했다. 시작 시 아는 종류도 통제 사본에서 지식을 제거했다. 초기 문자 후보에 Drop만 있는 10개는 도구 7개·보석 2개·승천 물품 1개다. 다른 대상이나 장소가 필요한 기능과 문자 없이 제공되는 명령은 이 열에서 제외한다. 대표 처리 함수는 코드 대조이고 모든 효과·시드·자연 공급을 실행했다는 의미는 아니다. A50-CAT-01의 자연 공급 미확인 23종과 DemiLich는 별도 HOLD다.

## 전달 경로와 수정 결과

[기록 모듈](../../crates/aihack-runtime/src/session/item_history.rs)은 [세션](../../crates/aihack-runtime/src/session.rs)의 승인된 트랜잭션과 공개 인덱스만 사용한다. [침지](../../crates/aihack-runtime/src/systems/dip.rs)와 [소원](../../crates/aihack-runtime/src/systems/projectiles.rs)은 처리한 결과 ID를 엔진 내부에 전달한다. 소지 문자가 없는 바닥 결과는 floor로 구분한다. 중첩 가방 폭발은 두 직접 대상을 남기며 비공개 내용물을 열거하지 않는다. 사용한 한 개를 나타내는 x1은 도구·완드를 소비해 없앴다는 뜻이 아니다. 기존 공개 효과 문구는 유지한다.

감사 64 이전의 [저장 검증](../../crates/aihack-runtime/src/save.rs)은 물품 전용 사건 외에는 TurnStarted 바로 뒤의 공개 행동 Message만 허용했다. 이후 허용한 도구 전이는 아래 시정 기록을 따른다. 제어문자, 256바이트 초과, 범위 밖·비공개 참조와 다른 사건에 대한 변이를 거절했다. 이력에서 밀려난 주석은 제거한다. 기존 저장은 새 이름을 추측하지 않는다. 이 검사는 편집된 외부 저장의 진위를 인증하지 않는다. [Classic M](../../apps/aihack-tui/src/tui/play_menu.rs)과 [Desktop](../../apps/aihack-desktop/src/main.tsx)은 같은 history_line을 사용한다. Classic에서 줄을 나눈 뒤 페이지와 클릭 행을 계산한다. [Desktop 검사](../../apps/aihack-desktop/tests/gp2.mjs)는 package.json의 test:e2e에 연결했다.
### 대표 경로의 전후 판정

아래 N은 새 게임에서 입력한 경로, F는 저장 사본에 물건·상태를 준비한 뒤 실행한 경로다. 기본 시드 42·기사 Main 1. 수량은 보유량과 행동량을 구분하고 무게는 행동 후 전체 소지량이다. 상세 턴·RNG·금화·무게·채무는 verified.log와 regression.log에 있다.

|ID|경계 및 입력|수정 전 또는 대조군|확인한 결과|
|---|---|---|---|
|02-01 N|두 UI에서 e→b, Classic x→1 또는 Desktop 장비 행 해제, S·재로드·M|2턴에 장비 칸만 기록|장착과 해제 모두 b leather armor x1, 해제 후 빈 몸통 칸. 2턴·RNG 2·무게 120|
|02-02 F|장검에서 단검으로 교체, 반지 장착·해제|이전 장비 누락, 반지 일반 문구|f dagger x1이 a long sword x1을 교체. 반지는 f ruby ring → ring of protection, 해제 시 당시 식별된 이름 사용|
|02-03 F|바닥 돌 2개 줍기 → 동쪽 투척 → 드롭|기존 합산·분리 검증|3→5→4→0개, f x2·x1·x4. 합산 원본 소멸. 무게 170→160→120, 턴·RNG 1→2→3. 보지 못한 착지는 audit44와 audit60 유지|
|02-04 F|Main 2 상점 실제 명령 목록과 Buy·Sell|감사 61에서 기존 묶음 총량을 획득량으로 쓴 문제는 시정됨. 판매는 문자·수량 누락|audit61_buy와 a61-shop에서 매입 1→2→3은 매번 d x1, 새 f murky potion x1. 3턴 금화 820, 무게 180. 별도 판매는 3→2개·d x1·금화 50→72·무게 140·채무 0|
|02-05 F|식량 2개 보관 → 회수, 보관 가방 중첩|보관 시 수량 누락. 폭발 시 양쪽 대상 누락|d x2와 f sack, 회수 d x2. 무게 155 유지. 폭발은 f·g 두 가방 x1씩 사라지고 1턴·RNG 3|
|02-06 F|물약 복용 후 같은 문자로 단검 획득|문자로 현재 가방을 재해석하면 과거 이름 오염|f murky potion x1 소비와 f dagger x1 획득 공존. 이후 감정은 과거 소비 문구를 바꾸지 않음|
|02-07 F|두 화염 완드 중 하나 감정|감정 전 bamboo wand 두 행의 잔량 미상|종류 발견은 두 행에 반영, f만 0·g 미상. h 감정 두루마리는 이전 외형 유지. appraisal/before·after의 save와 view JSON 대조|
|02-08 F|물약을 물에 침지|원본과 결과 문자 누락, Classic M 끝부분 잘림|단일 교체 f, 두 개 중 한 개 분리 g, 기존 물 묶음 합산 g. 대상 물 한 개를 쓰고 한 개가 합쳐진 순증 0에도 처리량 x1. 세 경로 모두 1턴·RNG 1, 60·80열 M 결과 표시|
|02-09 F|마법서 마지막 읽기·소원·각인|마법서 소멸·소원 지급·각인 도구의 문자 또는 이름 누락|f ash-gray spellbook x1과 소멸 문구, f bone wand x1 → g dagger x1, f wand of fire x1. 각인 후 실제 잔량 1 감소, 미감정 숫자는 비공개|
|02-10 F|Main 3의 동정렬 제단에 미감정 물약 한 개 헌납|3개 중 1개를 소비했지만 x3으로 감정|소비 f murky potion x1, 감정 f cure potion x2. 1턴·RNG 0·무게 160|
|02-11 F|주석이 없는 이전 저장과 잘못된 참조, 5회 대기|자료 없는 이전 저장|기존 일반 문구 유지, 잘못된 참조 거절, 공개 범위에서 밀려난 주석도 함께 제거|

소멸·이전의 추가 코드 경계도 분리했다. 자발적 행동 외의 구명 아뮬렛 소멸은 death.rs, 몬스터 사용·도난은 monster_ai.rs, 펫 섭취는 pets.rs, 트롤 시체 부활은 session.rs에서 처리한다. 이들은 기존 공개 효과 문구와 시야 판정을 유지하며 비공개 개체의 전체 이동 장부를 추가하지 않는다. 모든 자동 효과의 자연 발생을 새로 검증한 것은 아니다.

## 재현 절차

PowerShell, 저장소 루트. 새 출력 경로에서만 실행한다. 원장 갱신은 대조 후 명시적으로 --write를 지정한다. 실제 저장이 없는 환경에서도 기본 GP-2 검사는 실행된다.

~~~powershell
$dir = (New-Item -ItemType Directory "target/v04/gameplay/GP-2/$([guid]::NewGuid())").FullName
$env:CARGO_TARGET_DIR="$pwd/target/v04-p1"
$env:CARGO_PROFILE_TEST_DEBUG="0"
$env:CARGO_PROFILE_TEST_INCREMENTAL="false"
$env:CARGO_BUILD_JOBS=4
$env:AIHACK_GP2_CAPTURE=(New-Item -ItemType Directory "$dir/appraisal").FullName
$opt=@("--config","profile.test.package.aihack-runtime.opt-level=1","--config","profile.test.package.aihack-core.opt-level=1")
cargo test --locked @opt -p aihack --test gp2 -- --nocapture --test-threads=1 *> "$dir/verified.log"
if ($LASTEXITCODE) { throw "gp2" }
python -X utf8 scripts/gp2_catalog.py "$dir/verified.log"
Remove-Item Env:AIHACK_GP2_CAPTURE
$env:AIHACK_A60_DIR="$pwd/target/v04/audit60"
$env:AIHACK_A61_DIR="$pwd/target/v04/fix61"
$env:AIHACK_A44_DIR="$pwd/target/v04/P3/audit44-20261213"
cargo test --locked @opt -p aihack --test gp2 --test gp1 --test audit44_remediation --test audit60_remediation --test audit37_remediation --test v04_p4 --test v04_p5 --test v04_p6 --test v04_p7 --test v04_p8 --test v04_p9 --test save_validation --test save_load --test ai_api_schema --test ui_screens --test r8_documentation --no-fail-fast -- --nocapture
cargo test --locked @opt -p aihack-tui --test ma2_play
cargo build --release --locked -p aihack-tui -p aihack-headless
$env:CARGO_TARGET_DIR="$pwd/target/v04-desktop"
Push-Location apps/aihack-desktop
npm run typecheck
npm run tauri build -- --no-bundle -- --locked
npm run test:e2e
cargo test --locked --manifest-path src-tauri/Cargo.toml
Pop-Location
./scripts/check-p9.ps1
~~~

AIHACK_A 계열의 세 이전 증거 경로는 [인계서](../CODER_HANDOFF_GAMEPLAY_REWORK.md)와 원본을 확인했을 때만 지정한다. Classic은 격리한 p9-sandbox 디렉터리에 p9_classic 드라이버의 new, ebx1SM^, armor 인자를 사용했다. Desktop의 gp2-equipped-history는 새 게임·클릭·저장·불러오기·기록까지 확인한다.
### 변환 공개 경계 추가 확인

희석은 결과가 고정 이름인 물이므로 미감정 결과까지 확인하려면 별도 조합이 필요하다. 희석의 결과 문자·잔량을 고정하고, 연금술 결과가 미감정일 때 현재 가방과 과거 문구에 같은 외형이 유지되는지 확인한다.
mixing.log에서 물 한 개로 희석한 경우 결과 f x1, 분리 시 g x1, 기존 묶음 합산 시 g x2를 확인했다. 후자의 행동량은 x1이다. 별도 연금술은 e healing potion x1 + f murky potion x1 → e silver potion x1로 표시했고 결과의 실제 종류를 공개하지 않았다.

## 검증 증거와 제한

- 로컬 증거 기준 경로는 target/v04/gameplay/GP-2/run1이다. red2.log의 9건과 추가 clip-red.log·offer-red.log·engrave-red.log에서 실패를 관측했다. 최초 반지 검사는 해제 문구에 이름 자체가 없었고, 이후 착용으로 식별된 이름을 기대하도록 정확히 구분했다. ui-red.log는 Desktop 실제 해제 이력 누락을 재현했다. 초기 검사 코드의 Vec 정렬 오류와 고유 개체 중복 생성은 제품 결함에서 제외했다.
- Windows x64 실창은 GP-2 초기 빌드 Desktop eb2117a00b5c5bf8에서 전체 49건(실창 46·실행기 3) 통과, e2e.log. GP-1 감사 63의 1024·1023·640과 탭·반복 입력, A61-DBG-01 실제 구매·저장도 포함한다. 같은 시점의 regression.log는 루트 16개 대상 154건 통과(잠금 자식 중복 제외), classic-test.log는 Classic 24건 통과. P6 승천 2,135턴 8eb83194ee9e2b69, 사망 692턴 b5f96ddfe3d3e8e8 유지. 전체 워크스페이스·실물 키보드·원격 CI·배포는 이번 범위 밖이다.
- 이후 헌납 감정 잔량과 각인 도구 이력을 보완했다. final.log의 직접 영향 7개 대상 85건과 tauri-tests.log의 Desktop Rust 5건 통과. verified.log·appraisal/에는 감정 전후 저장과 공개 응답이 있다. 실제 장비 경로는 최종 Classic cf745e23f3e1a8dc·Desktop 999fc1df54449349에서 재확인했다. Headless fb0a8b79cc8d1576도 빌드했다. 전체 49건을 최종 EXE에서 다시 실행하지는 않았다. 재실행 수를 합산하지 않는다.
- 최초 Classic ConPTY와 최종 빌드 재시도(pty-armor·pty-retry), Desktop 전체 검사와 최종 단독 검사(gp2-green·gp2-final)의 장비 해제 저장 SHA-256은 c2c7dfc1baad642d4d39f8f8104d43869295986d9dee79848e22d923216122db로 동일하다. 수정 전 저장과는 item_notes만 다르다. compare-armor.json과 ui-final.log 참조. 최종 Classic에서 한 번 pty-final.log의 체크포인트 0 저장 대기 시간 초과가 있었고 같은 드라이버·키열·EXE로 새 폴더에 재시도했다. 시간 초과 원인은 확정하지 않았다.
- 문서 검사에서 구현 요약의 감사 이름과 PASS를 릴리즈 판정으로 해석한 1건을 확인했다. 단계별 PASS는 로드맵에 두고 구현 요약에서 종결 범위를 기술해 기존 r8_documentation 14건 통과(docs-final.log). CSV 최초 생성기에서 줄 구분자 오류를 발견해 헤더와 130행을 다시 읽는 검사를 추가했고 PowerShell Import-Csv로 130개 고유 ID를 확인했다.
- 미감정 연금술 대조 추가 후 최종 [GP-2 검사](../../tests/gp2.rs) 18건 통과(gp2-final.log). 원장 재생성·검증, Rust fmt, 변경한 런타임·TUI·GP-2 대상 Clippy, TypeScript, 기존 줄바꿈을 보존한 Prettier와 Git 공백 검사 통과. Git의 기존 LF 변환 예고는 남아 있다.
- 최종 P9 교환(p9.log, target/v04/P9/exchange-1fd228fab0764a08a2e7d66567c9b820)에서 양쪽 시작 순서별 9개 체크포인트와 후속 9턴 재생 일치. 기존 착지 이력·종료 상태·V1·합성 V3는 두 UI에서 성공했고 변이·손상 6종은 원본 변경 없이 거절했다.
- 보존본은 .antigravity/archive/20261214-eec04391f8bb-GP2/evidence.zip이다. 변경분, before.zip, 감정 저장 쌍과 공개 자료, 실제 창 화면·주요 저장·검사 로그를 입력별 해시와 함께 보관한다. 각 항목을 원본과 바이트 대조했다. 감사 60~63 원문과 GP-1 기록은 유지했다.

## 독립 감사 요청 · GP-2 코더 검증 완료

로드맵, 인계서, GP-2 판정표와 실제 변경을 독립 대조해 주세요. 130종 원장의 정의·이름·후보 일치, A61-DBG-01과 일반 줍기·합산·분리, 문자 재사용, 해제·교체, 미감정 변환 결과와 헌납 후 감정 수량, 소멸 및 구형 저장의 공개 범위를 확인해 주세요. 메시지 주석의 허용 범위와 양 UI의 실제 기록·복구도 확인해 주세요. 기존 GP-1 PASS와 감사 61 시정의 별도 판정을 구분하고 제품 수정 없이 다음 번호의 감사 보고서와 인계문을 남겨 주세요. GP-3는 GP-2 감사 통과 전 착수하지 않는다.
## 감사 64 시정 기준 · 2026-12-15

[감사 64](../audit/audit_report_64.md)에서 GP-2 HOLD. 130종 원장과 A61-DBG-01 매입 이력은 검증됐으며 감사 61 전체 종결과 분리한다. 증거는 target/v04/gameplay/GP-2/fix64에 별도로 남긴다. 기존 감사 원본과 run1은 유지한다.

1. A64-IMP-01. spec.md의 실제 처리 수량과 달리 dip_inputs는 대상도 재료도 한 개로 만든다. 일반 물의 부식 분기는 묶음 전체를 수정한다. 창 1·3개와 물 한 개, 재로드 후 한 개 투척, 한 개만 분리하는 변환을 먼저 비교한다. 부식 규칙과 원시 사건을 보존하고 효과 처리부에서 수량을 전달한다.
2. A64-DBG-01. ADR-0048의 첫 행동 메시지 한정 때문에 지형·문 변경이 먼저인 도구 사용이 누락된다. 굴착·잠금·해제와 메시지 우선, 거절·후속 몬스터 사건을 구분해 실패를 먼저 고정한다. 직접 도구 처리부가 반환한 사건만 조회하고 저장은 허용된 직접 전이의 근거를 검사한다. 다른 메시지·비공개 참조·변이 거절과 과거 이력 부재를 유지한다.
3. 같은 표본의 승인·개체 상태·턴·RNG와 주석 제외 저장 내용을 대조한다. Classic ConPTY와 Desktop WebView2에서 S·재로드·M을 확인한다. GP-3는 재감사 통과 전 보류한다.
### 실패 고정과 설계

red.log에서 감사 64의 원본 표본과 직접 비교했다. 1개와 3개가 모두 x1로 기록됐고 3개 중 하나를 투척한 뒤에도 남은 2개와 분리 1개 모두 부식 1이었다. 굴착·문 잠금과 해제는 직접 효과만 기록되고 도구 문자가 없었다. 세 검사 실패, 첫 메시지가 나오는 호루라기 대조 통과. 게임 상태·턴·RNG와 원시 사건은 기존 결과와 같았다.

처리부는 침지 영향 수량과 변환 결과를 별도로 전달한다. Apply는 턴 후처리 전에 직접 생성한 결과 메시지를 지정한다. 저장 허용 범위는 ADR-0048의 세 가지 연속 전이와 대응하는 공개 Info 메시지로 제한한다. 기존 GP-2의 첫 메시지 규칙과 물품 전용 사건 검사는 유지한다. 새 필드나 원시 사건은 추가하지 않는다.
추가 대조는 같은 창 3개에 축복된 물을 써서 한 개만 분리되는 경우로 한정한다. 이전 저장은 파일을 검증해 직접 불러온 뒤 기존 주석 부재와 원문을 유지하는지 확인한다.
### 시정 결과와 재현

- **A64-IMP-01** · [dip.rs](../../crates/aihack-runtime/src/systems/dip.rs)의 DipEffect는 변환된 개체와 영향 수량을 분리한다. 일반 물의 금속 부식만 처리 대상 묶음의 수량을 전달하고 [이력 모듈](../../crates/aihack-runtime/src/session/item_history.rs)은 처리 전 공개 이름과 재료를 보존한다. 창 1개·3개 모두 부식 0→1, 물은 한 개 소모. 3개 중 투척한 1개와 남은 2개 모두 부식 1. 같은 창에 축복된 물을 쓴 대조군은 2개와 축복된 1개로 분리돼 대상 x1, 재료 x1, 결과 x1로 기록됐다.
- **A64-DBG-01** · [session.rs](../../crates/aihack-runtime/src/session.rs)에서 Apply의 직접 결과 배열 중 첫 메시지 위치를 선점하고 턴 처리 후 공개 범위에 남을 때만 당시 도구 설명을 붙인다. [tools.rs](../../crates/aihack-runtime/src/systems/tools.rs)와 [save.rs](../../crates/aihack-runtime/src/save.rs)는 전이 종류·방향과 대응하는 Info 원문을 확인한다. 도구 문구가 바뀔 경우 과거 저장에 쓰인 세 원문도 유지해야 한다. 이전 저장을 불러와 이력 누락을 소급 보정하지 않았다. 반대 방향으로는 시정 전 개발 실행 파일이 두 번째 사건에 붙은 주석을 거절할 수 있다.
- 호루라기, 사용 거절 시 저장 불변, 열쇠 사용과 같은 턴에 오크가 마신 회복 물약, 잘못된 전이·후속 메시지·비공개 참조 변이 거절을 확인했다. 문자 재사용 첫 시험에서 펫 이동으로 원래 사건이 공개 이력 8개 밖으로 밀려났다(target.log). 원래 잠금 표본은 유지하고 별도 F의 펫을 멀리 옮겨 열쇠를 내려놓은 뒤 단검이 f를 다시 쓸 때도 잠금 기록은 f skeleton key x1임을 확인했다. 제품 이력 한도는 바꾸지 않았다.

|동일 시드 42의 재현|S → 재로드 → M에서 양 UI 공통 결과|턴 / RNG draws|엔진·양 UI 동일 SHA-256 앞 16자리|
|---|---|---|---|
|F 기사 spear-3|f spear x3 + g potion of water x1|1 / 1|f6531ed16cdfdc7b|
|N 고고학자 k k 후 북쪽 굴착|a pick-axe x1|3 / 3|42d849ada11919ba|
|F 기사 동쪽 문 잠금·해제|두 메시지에 각각 f skeleton key x1|2 / 2|656eb25548b2328a|

새 게임 굴착은 엔진과 Desktop에서 직접 진행했고 Classic은 동일한 감사 2턴 저장을 열었다. Classic 80×24 ConPTY는 별도 p9-sandbox에 입력을 quick-save.json으로 복사해 vfgS, aakS, aflaflS를 실행했다. 매번 새 프로세스로 열어 M 뒤 Esc, 창은 tflS로 분리, 나머지는 S로 재저장했다. Desktop은 실제 WebView2 창의 명령 목록 → S → Load → M을 사용했다. engine 비교는 expect.log, Classic은 classic-history.json과 pty-*/resume.ansi, Desktop은 desktop-ui.log와 target/v04/P8/webview/gp2-fix64의 PNG에 있다. 기존 결과와 비교한 3개 경로와 후속 투척은 item_notes만 달랐다. 단일 창 대조는 결과가 그대로였다.

[tests/gp2.rs](../../tests/gp2.rs)의 audit64는 보존 표본이 없으면 자체 표본도 생성한다. 재현은 저장소 루트 PowerShell에서 아래와 같이 한다. AIHACK_A64_CAPTURE는 선택 사항이며 새 빈 폴더만 사용한다.

~~~powershell
$env:CARGO_TARGET_DIR="$pwd/target/v04-p1"
$env:CARGO_PROFILE_TEST_DEBUG="0"
$env:CARGO_PROFILE_TEST_INCREMENTAL="false"
$env:AIHACK_A64_DIR="$pwd/target/v04/gameplay/GP-2/audit64"
$opt=@("--config","profile.test.package.aihack-runtime.opt-level=1","--config","profile.test.package.aihack-core.opt-level=1")
cargo test --locked @opt -p aihack --test gp2 -- --nocapture --test-threads=1
cargo build --release --locked -p aihack-tui -p aihack-headless
$env:CARGO_TARGET_DIR="$pwd/target/v04-desktop"
Push-Location apps/aihack-desktop
npm run tauri build -- --no-bundle -- --locked
node --test --test-concurrency=1 --test-name-pattern="gp2-|a61-shop|a61-swords|a60-wand" tests/gp2.mjs tests/audit60.mjs
Pop-Location
~~~

실창 재현은 fix64와 같은 깊이의 새 폴더에 창·열쇠 입력과 fix64/boundaries.mjs 사본을 두고 새 AIHACK_TEST_BATCH로 node <새 폴더>/boundaries.mjs <새 폴더>를 실행한다. 감사 원본의 expect.py 사본은 그 폴더에서 엔진 결과와 양 UI 저장을 비교한다. 원본 생성기나 원본 슬롯에 덮어쓰지 않는다.
### 최종 확인과 재감사 요청

Windows x64 빌드 SHA-256 앞 16자리 Classic ad1fb6ed1c9ff315, Desktop 0775a7309d490503, Headless 1acbcae932b0417a. 원본 감사 ZIP의 SHA-256과 GP-2 run1 입력 83개 일치를 확인한 뒤 작업했다. regression.log에서 gp2 24건을 포함한 9개 대상 102건 통과. 축복 및 구형 저장 대조 보강 후 final.log에서 GP-2 25건과 문서 14건 통과. 수치를 중복 합산하지 않는다. Desktop 실창 세 경로 외에 webview.log의 장비·구매·동명 선택·완드 4건 통과. 130행 대조, Rust fmt, runtime 및 gp2 Clippy, git diff --check 통과. 이번 작업에서 전체 워크스페이스·전체 E2E·P9 전체 교환·원격 CI·정식 배포는 반복하지 않았다.

보존 위치는 .antigravity/archive/20261215-eec04391f8bb-GP2-fix64/evidence.zip이다. 이전 실행 파일과 변경 전 문서·소스, 시정 파일, 실패·성공 로그, 원본 대조용 입력 사본·결과 저장과 화면을 항목별 대조했다.

**독립 재감사 요청** · [감사 64](../audit/audit_report_64.md)의 A64-IMP-01·A64-DBG-01 시정본을 확인해 주세요. 1개와 3개 침지 후 투척, 축복·희석의 한 개 분리, 굴착·잠금·해제와 같은 턴의 후속 메시지, 잘못된 참조 거절·문자 재사용·양 UI 재로드를 대조해 주세요. 제품 수정 없이 다음 번호 보고서에 판정과 인계문을 남겨 주세요. GP-1 PASS와 A61-DBG-01 연결 검증을 유지하며 GP-3는 GP-2 재감사 통과 전 보류합니다.
