# AIHack 게임플레이 재작업 · 코더 인계서

2026-12-14 20:45 KST · 작업 루트 `D:\rust\AIHack` · [7단계 로드맵](GAMEPLAY_REWORK_ROADMAP.md) · [기존 감사 61](audit/audit_report_61.md) · [61호 시정 기록](audit/audit_report_61_remediation.md)

**2026-12-15 종료 인계 · GP-1~7 승인 범위의 단계별 독립 감사 완료(7/7 PASS).** [로드맵 §4](GAMEPLAY_REWORK_ROADMAP.md)에서 단계별 판정과 시정 근거를 확인한다. 남은 자동 착수 단계는 없다. 릴리즈 판정·배포와 미채택 기능 구현은 별도 지시까지 보류한다.

**[감사 88](audit/audit_report_88.md) GP-13 PASS** · A87-IMP-01·02·03 및 A87-DBG-01 종결. [GP-14](gameplay/GP-14.md) 감사 90 종결 · GP-1~14 완료 · 통합 재감사 대기. [감사 89](audit/audit_report_89.md)에서 A50-CAT-01 세 축 각 24/24 종결. [감사 90](audit/audit_report_90.md)에서 세 지적 종결. [통합 시정](audit/audit_report_91_remediation.md)은 동일 SHA로 재감사한다.

**후속 개발 인계** · [GP-8~14 실행 순서와 완료 기준](GAMEPLAY_EXPANSION_ROADMAP.md)을 적용한다. [GP-12 상호작용](gameplay/GP-12.md)의 재현 위치와 판정 범위를 확인한다. [53개 기능](gameplay/GP-8_14_scope.csv)과 [자연 공급 24행](gameplay/A50_CAT_01.csv)을 보존하고, 매 단계의 구현 전후에 명세·화면 설계·설계 결정·실행 계획·구현 현황·감사 계획의 영향 범위를 동기화한다. GP-12에서 누락 아이템 23종, GP-14에서 DemiLich와 잔여 연동을 인수한다.

|단계|최종 판정|
|---|---|
|GP-1 이동·과적|[감사 63 PASS](audit/audit_report_63.md)|
|GP-2 물품 정보|[감사 65 PASS](audit/audit_report_65.md)|
|GP-3 명령 선택|[감사 67 PASS](audit/audit_report_67.md)|
|GP-4 발밑·루팅|[감사 68 PASS](audit/audit_report_68.md)|
|GP-5 기도·상태 이상|[감사 70 PASS](audit/audit_report_70.md)|
|GP-6 시작 경험|[감사 72 PASS](audit/audit_report_72.md)|
|GP-7 명령 대응·승인 41행|[재감사 74 PASS](audit/audit_report_74.md)|

[감사 73](audit/audit_report_73.md)의 [세 건 시정](audit/audit_report_73_remediation.md)을 재감사해 모두 종결했다. GP7-01 조합키와 A68-IMP-01 마법 가방 경계도 종결 상태를 유지한다.

- **A73-IMP-01 종결** · Uncursed 5개는 cursed 일괄 선택에 포함되지 않는다. 미일치·취소 시 장착·턴·RNG와 저장을 유지한다.
- **A73-IMP-02 종결** · Take·Tip의 내용물과 Put의 원본을 용기 상태와 구별한다. 필터·역정렬 후에도 선택한 물건과 수량을 유지한다.
- **A73-IMP-03 종결** · 사전의 Eat·Offer는 부분 정산한 분량만 허용하며 원점포 채무와 기존 단일 명령의 의미를 유지한다.

**GP-7 당시 비차단 Known Issue 후속** · [감사 77](audit/audit_report_77.md)에서 A74-IMP-01과 CAT-04·16 기준 A75-IMP-02가 종결됐다. 감사 78에서 세 입력 모두 통과했다.

시정 전후 표본과 재감사 증거는 원본 그대로 유지한다. 감사 74의 oracle.py는 원래 세 지적의 대조를 통과한 뒤 A74-IMP-01을 검출해 코드 1로 종료했다. 이 결과는 미해결 근거로 보존한다. 아래 최초 지시·검증 양식·인계 문안은 재작업 당시의 기록이다.

## 1. 최초 코딩 세션 지시 · 과거 기록

~~~text
D:\rust\AIHack에서 AGENTS.md와 docs/GAMEPLAY_REWORK_ROADMAP.md, docs/CODER_HANDOFF_GAMEPLAY_REWORK.md를 읽고 GP-1만 진행하세요.
감사 60·61의 원문과 시정 기록을 spec.md, designs.md, DESIGN_DECISIONS.md의 ADR-0048 및 현재 코드와 대조하세요. 감사 61 시정 입력과 실행 증거를 먼저 보존하고 미커밋 작업을 유지하세요. 시정본의 독립 재감사는 별도로 요청합니다.
첫 산출물은 docs/gameplay/GP-1.md의 이동 판정표입니다. 후보 생성, 실제 엔진 판정, 양 UI의 입력과 안내가 갈라지는 지점을 찾으세요. 기존 통과 사례는 재사용하고 새로 확인한 누락만 실패 회귀로 고정하세요. 변경 계획과 검증 기준을 문서에 적은 다음 필요한 코드와 테스트를 수정하세요.
과적·대각선·상태 이상·공격·펫 교환·초점 전환을 대조하고 미관측 정보와 턴·RNG를 보호하세요. 완료 시 변경 파일, 재현 입력, 실패와 성공 증거, 남은 위험, 독립 재감사 요청을 남기고 GP-2에 착수하기 전에 인계하세요. 별도 지시 없이 직업·이름·무게 규칙·원작 기능 범위·버전·배포를 변경하지 마세요.
~~~

## 2. 인수 시 확인할 기준

1. 작업 시작 시 `git rev-parse HEAD`, `git status --short`, `git diff --stat`과 관련 미추적 파일을 확인한다. 이 문서 작성 당시 HEAD는 `eec04391f8bb0f8bc621acfed170a744b46eb6be`다. 감사 60·61 시정은 이 위의 작업본에 있다. 코드·표본·테스트까지 묶어서 확인한다.
2. [구현 문서 표준](../AI_IMPLEMENTATION_DOC_STANDARD.md)과 [코딩 표준](../AI_CODING_STANDARD.md)을 적용한다. 저장 형식·규칙·공개 관측·조작 계약 변경 시 [spec.md](../spec.md) → [설계 결정](../DESIGN_DECISIONS.md)·[화면](../designs.md) → 구현·회귀 → [구현 요약](../IMPLEMENTATION_SUMMARY.md)과 사용자 안내 순서로 동기화한다. 소규모 변경은 영향을 받는 문서에만 기록한다.
3. 개발판은 [Classic](../apps/aihack-tui/src/tui/mod.rs)과 [Tauri Desktop](../apps/aihack-desktop/src/main.tsx)이 공통 Rust를 사용한다. 초기 인계서의 Electron 논의, 과거 P4의 43종, 과거 릴리즈 판정은 역사 자료다. 현재 게임플레이 계약과 구분한다.
4. 감사 61의 재감사 대상은 A61-IMP-01·02·03 및 A61-DBG-01이다. A60-IMP-03·04 종결 여부는 감사자가 판단한다. A60-IMP-01·02는 통과한 기준을 유지한다. 기존 대응이 충분한 경로는 추가 변경 없이 근거만 연결한다.

### 보존 자료

|위치|용도|
|---|---|
|`target/v04/audit60/`|37턴 loot-save.json, 당시 starting-items.csv·catalog.csv·commands.csv, 실창 입력·화면. 역사 비교용|
|`target/v04/audit61/`|pair.json, shop.json, shop-final.json 및 pty-combined의 57·58턴 저장. 수정 전 대조군|
|`target/v04/fix61/`|코더 시정 증거. inputs.json, red.log, verified.log, comparison.log, ui-final.log와 평면 복사본|
|`.antigravity/archive/20261214-eec04391f8bb-A61-gameplay-fix/evidence.zip`|동일 시정 입력의 로컬 보존본. 원본 위치에 덮어 풀지 않는다.|
|[Rust 회귀](../tests/audit60_remediation.rs) · [Desktop 회귀](../apps/aihack-desktop/tests/audit60.mjs)|공유 저장 표본이 없는 환경에서는 재생성 경로와 저장소의 gzip 표본을 사용한다. 원본 바이트 대조 여부를 결과에 명시한다.|

새 증거는 `target/v04/gameplay/GP-번호/실행별-폴더/`에 분리한다. 현재 작업본과 일치하지 않는 과거 EXE로 새 동작을 판정하지 않는다. 이미 검증한 자료를 사용할 때는 동일성의 근거를 남긴다.

## 3. GP-1 이동 판정표 시작안

아래는 기대 기준이다. 실제 결과와 증거 경로를 채워야 한다. 기본 조건은 시드 42·기사·기본 종족 및 성향이다. [P6 키열](../tests/fixtures/v04_p6/win.keys)의 첫 행은 첫 두 필드 뒤의 키열만 사용한다.

|구분|사전 상태와 입력|관찰할 차이와 기대|
|---|---|---|
|정상 왕복|새 게임 7 → 3|시작점 (8,4)로 복귀한다. 마지막 방향 입력을 일괄 차단하지 않는다.|
|대각선 옆 칸|별도 새 게임 7 → 4 → 7 → 3|3턴 (5,2), (6,2)에 조랑말. 남동 목적지는 바닥이다. 거절 후 2로 4턴 진행한다.|
|공개 경계|벽·닫힌 문·보이는 생물과, 현재 관측이 동일한 숨은 장애물을 짝지음|보이는 이유만 설명한다. 미관측 좌표·은문·숨은 생물은 후보와 안내에서 구분되지 않는다.|
|한도와 초과|P6 첫 행 → l → l → 쉼표 → l → 쉼표|35턴 140/140에서 이동 허용. 37턴 160/140에서 일반 이동 차단, 초과 20과 가능한 회복 수단 표시|
|복구|37턴 복사본 두 개에서 각각 q → e 또는 d → a, 이후 왼쪽|38턴에 140/140 또는 120/140, 39턴 재이동. 전후 저장 재개 시 동일하다.|
|행동 예외|적이 있는 칸·우호 교환·바위 밀기, 정상과 과적 짝|일반 이동과 공격·교환·밀기의 후보·판정을 구분한다. 엔진에서 허용한 공격은 과적만으로 제거하지 않는다.|
|상태와 초점|마비·혼란·실명, Filter 입력 → Esc → 방향키, 문 개방 직후 이동|입력 미제출, 거절, 시간 소모를 구분한다. 초점 복귀 후 같은 키를 자동 재전송하지 않는다.|

첫 사례부터 모든 시드·키·크기를 곱해 반복하지 않는다. 대표 경로에서 실패 또는 판정 차이가 생길 때만 같은 원인을 가르는 대조군을 늘린다.

## 4. 단계별 인계와 검증 선택

아래 표는 단계별 최초 지시와 검증 범위를 보존한다. 모든 행의 최종 판정은 문서 상단과 로드맵 §4를 따른다.

|단계·결과물|이번 세션의 지시|최소 대조와 인계점|
|---|---|---|
|GP-1 · `docs/gameplay/GP-1.md`|3절에서 시작한다. 후보 부재와 실행 거절, 입력 미제출을 나눠 공개 이유와 복구 흐름을 정리한다.|overload_and_recovery, corner_and_equipment, legacy_overload_uses_the_actual_legacy_limit, a60-overload·corner·door-next-frame. 새 차이와 원인을 넘긴다.|
|GP-2 · `docs/gameplay/GP-2.md`|130종 정의를 현행으로 다시 세고 경로별 공개 이름·지식·수량·장비·이력의 결정 지점을 확인한다. 한 개 매입과 합산, 개체 소멸을 구분한다.|audit61_buy, 미감정 소비·투척 회귀, a61-shop, v04_p5, audit44_remediation. 현재 이름과 당시 이름을 분리한 표를 넘긴다.|
|GP-3 · `docs/gameplay/GP-3.md`|물건·방향·장비·원본과 대상이 필요한 명령에 선택 단계를 부여하고 키와 클릭을 같은 결과에 연결한다.|a60-wand·equipped·door-next-frame, v04_p4·v04_p7. 입력별 최종 대상과 취소 후 상태를 넘긴다.|
|GP-4 · `docs/gameplay/GP-4.md`|GP-2·3을 연결해 같은 이름·다른 속성, 발밑·용기·상점, 긴 목록과 합산, 획득 후 과적·재개를 한 흐름으로 확인한다.|audit61_floor_facts, floor_choice_and_receipts, a60-pile·a61-swords, v04_p8. 순서 교체와 미감정 대조를 포함한다.|
|GP-5 · `docs/gameplay/GP-5.md`|상태별 조건·효과·남은 시간·위험과 표시 우선순위를 정한다. 과적·기도·발밑이 함께 있는 경우를 양 UI에서 확인한다.|prayer_clock, audit61_prayer_effect·save_and_rules·legacy_prayer_clamp, a60-pray. GP-1~5 통합 증거와 남은 결정 사항을 넘긴다.|
|GP-6 · `docs/gameplay/GP-6.md`|먼저 13직업과 이름의 설계안을 제출한다. 직업별 현재값·권고값·이유·첫 행동·호환 영향을 적고 제품 결정 뒤 해당 범위만 구현한다.|13직업 지급 행·총량과 장착 후 능력, 이름 입력·취소·저장·복원, P6·P9에 대한 영향. 결정 전에는 현재 기본값을 유지한다.|
|GP-7 · `docs/gameplay/GP-7.md`와 대응표|원작 3.6.7의 명령·별칭·접두·조건부 항목을 수집하고 아래 44종과 UI 전용 동작을 역대조한다. 우선순위와 채택 제안서를 제출한다.|원본 분모, 분류 합계, 근거, 누락·차이·미확인·제품 고유 목록을 검증한다. 채택 기능의 구현과 검증은 표 작성과 따로 인계한다.|

### GP-7 조사 시점의 엔진 기준선 · 44종

조사 당시 [CommandIntent](../crates/aihack-core/src/action.rs) 44종을 한 번씩 분류했다. 현재는 Manage를 추가한 45종이며 [승인 41행의 구현 범위](gameplay/GP-7_coverage.csv)를 별도로 보존한다. 이 분류는 엔진에서 출발하는 조사용이다. 각 UI에서 도달하거나 원작과 일치한다는 판정은 포함하지 않는다.

|기능|현재 열거형|
|---|---|
|생성·시간·종료·질문|StartCampaign, StartCampaignWithBuild, Wait, Quit, AcknowledgeMore|
|이동·지형|Move, Search, Kick, Open, Close, Descend, Ascend, EnterBranch|
|획득·가방·용기|Pickup, PickupItem, Drop, Throw, ShowInventory, ContainerPut, ContainerTake|
|장비|Wield, Wear, PutOn, RemoveRing, TakeOff|
|거래·대화|Buy, Sell, Chat, Pay|
|소비·도구·마법|Quaff, Eat, Zap, Read, Identify, Cast, Apply, Dip, Engrave, Drink, Wish|
|신앙·성장|Offer, Pray, Invoke, Enhance|

조사·발밑 보기, 가방과 주문 탭, 검색·정렬, 확대, 기록, 가이드, 타이틀 복귀, 저장·불러오기 등 UI 전용 동작도 별도 행으로 적는다. PickupItem은 엔진에서 추가된 유형이고 공개 선택에서는 Pickup에 속한다. Quit과 타이틀 복귀, ShowInventory와 가방 열기를 동등하다고 가정하지 않는다.

### 단계별 기록 양식

아래 필드는 Markdown 표 또는 CSV 열로 사용한다. 샘플의 ‘기대’와 새로 관찰한 ‘실제’를 분리한다.

~~~text
행동 ID | 출처·버전 | N/F/A | 시드·직업·층 | 사전 상태·초점 | UI·입력 | 공개 후보·거절 이유 | 실제 명령·대상 | 기대 | 실제 | 턴·RNG·상태 전후 | 표시·저장·재개 | 판정 | 증거 경로
GP-1-MOVE-01 | 감사 60 | N | 42·Knight·Main1 | 3턴 (5,2), 동쪽 펫 | Desktop·Numpad3 | 남동 이동 후보 없음 | 요청 미제출 예상 | 방향 사유 표시, 3턴 유지 | 미실행 | 미실행 | 미실행 | 대기 | 실행 시 기록
~~~

- N은 실제 진행, F는 통제 표본, A는 자동 정책이다. 입력 장치는 Classic ConPTY·모의 프레임·Desktop WebView2·실물 검증으로 별도 기록한다. N과 F를 섞어 자연 도달을 주장하지 않는다.
- GP-2·4에는 물건 종류·공개 사실·표시 이름·변경 전후 수량·증감량·결과 문자·무게·채무를 더한다. 내부 번호는 로컬 감사 증거에만 둔다.
- GP-6에는 직업·종족·성향·현재 지급·변경안·착용 칸·충돌·시작 총량·한도·첫 획득·저장 영향·결정자를 둔다.
- GP-7에는 원작 버전·출처 위치·기능 ID·기본키·숫자패드·접두·별칭·모드·Classic·Desktop·엔진 또는 UI 경로·차이 사유·우선순위·채택 상태를 둔다. 같은 기능의 별칭은 기능 수에 중복 합산하지 않는다.

## 5. 검증 명령과 증거

Windows PowerShell에서 저장소 루트를 사용한다. 현재 구현의 대표 명령이며 각 단계에서 실제로 영향받는 대상과 새 회귀만 선택한다. [빌드 안내](../BUILD_GUIDE.md)의 개발 환경과 [P9 절차](V04_P9_EXCHANGE.md)를 전제로 한다. 실행기와 빌드가 같은 EXE를 동시에 사용하지 않게 한다.

**Rust 및 이전 입력** · 환경 변수가 없으면 기존 시험이 생성하는 통제 표본을 사용한다. 아래 파일이 모두 존재하고 해당 시정 기록과 일치할 때만 이전 입력 경로를 연결한다.

~~~powershell
$env:CARGO_TARGET_DIR = "$pwd/target/v04-p1"
$env:CARGO_PROFILE_TEST_DEBUG = "0"
$env:CARGO_PROFILE_TEST_INCREMENTAL = "false"
if (Test-Path -LiteralPath "target/v04/audit60/loot-save.json") {
    $env:AIHACK_A60_DIR = "$pwd/target/v04/audit60"
}
$needed = "pair.json","shop.json","shop-final.json","combined-0.json","combined-1.json"
$missing = @($needed | Where-Object { -not (Test-Path -LiteralPath "target/v04/fix61/$_") })
if ($missing.Count -eq 0) { $env:AIHACK_A61_DIR = "$pwd/target/v04/fix61" }
$opt = @("--config","profile.test.package.aihack-runtime.opt-level=1","--config","profile.test.package.aihack-core.opt-level=1")
cargo test --locked @opt -p aihack --test audit60_remediation -- --nocapture
~~~

**화면** · 기존 의존성을 유지한다. 새 체크아웃에서 필요한 설치는 빌드 안내를 따른다. Classic은 실제 터미널에서 3절의 입력과 저장 전후를 기록한다. Desktop은 release 빌드 후 실제 창으로 확인한다.

~~~powershell
cargo build --release --locked -p aihack-tui -p aihack-headless
$env:CARGO_TARGET_DIR = "$pwd/target/v04-desktop"
Push-Location apps/aihack-desktop
try {
    npm run typecheck
    if ($LASTEXITCODE) { throw "typecheck" }
    npm run tauri build -- --no-bundle -- --locked
    if ($LASTEXITCODE) { throw "desktop build" }
    node --test --test-concurrency=1 tests/audit60.mjs
    if ($LASTEXITCODE) { throw "WebView2" }
} finally { Pop-Location }
~~~

**통합** · GP-5 종료와 규칙·저장·초기값 변경 시 적용한다. 직업·선택 흐름을 바꾼 경우 기존 입력열의 첫 차이를 먼저 설명한다. 과거 기준을 새 수치로 덮어쓰지 않는다.

~~~powershell
$env:CARGO_TARGET_DIR = "$pwd/target/v04-p1"
cargo test --locked @opt -p aihack --test audit44_remediation --test audit60_remediation --test v04_p4 --test v04_p5 --test v04_p6 --test v04_p7 --test v04_p8 --test v04_p9 --test save_load --test save_validation --test ai_api_schema --test ui_screens --test r8_documentation --no-fail-fast
./scripts/check-p9.ps1
git diff --check
~~~

화면 공통 처리·저장 경계가 바뀌면 Desktop 대상 경로로 돌아가 [전체 실제 창 검사](../apps/aihack-desktop/package.json)의 `npm run test:e2e`와 Desktop Rust 검사를 추가한다. 원래 P6 기준은 시드 42 승천 2,135턴·사망 692턴이다. P9는 양방향 9개 체크포인트와 다음 Wait를 비교한다. 시정으로 추가된 item_notes·prayer_luck은 규칙 해시와 구분해 실제 공개 내용도 검사한다. 다른 저장 세대의 파일 전체 해시를 같은 기준으로 강제하지 않는다.

## 6. 완료 보고 및 다음 세션

각 단계의 `docs/gameplay/GP-번호.md`에 결과를 기록하고 [로드맵](GAMEPLAY_REWORK_ROADMAP.md) 4절의 해당 행에 연결한다. 다음 네 가지를 누락하지 않는다.

1. 변경·유지·미결정 범위와 근거 문서, 실제 수정 파일
2. 입력·실행 파일 식별자, 수정 전 재현, 수정 후 동일 입력, 인접 반례
3. 실행 명령·통과·실패·미실시, 저장·RNG·공개 범위와 원본 보존 위치
4. 차단 항목·담당·재검증 조건과 다음 한 단계. 증거가 부족하면 완료로 표시하지 않는다.

**단계별 감사 요청 문안 · 과거 기록**

~~~text
docs/GAMEPLAY_REWORK_ROADMAP.md의 현재 단계와 docs/CODER_HANDOFF_GAMEPLAY_REWORK.md를 기준으로 해당 결과 문서·실제 변경분·보존 증거를 독립 대조하세요. 원래 실패와 인접 상태를 재현하고 과거 종결·미결정 사항을 구분하세요. AI_AUDIT_DOC_STANDARD.md에 따라 다음 번호의 통합 감사보고서와 복사 가능한 코더 핸드오프를 남기세요. 제품 코드는 수정하지 마세요.
~~~

**종료 이후 인계**

~~~text
GP-1~13과 A50-CAT-01 종결을 유지하세요. 감사 90의 GP-14 종결을 유지하세요. 감사 91의 시정 후 동일 후보에서 CI·실창·패키지·고지와 소스를 대조하세요. 릴리즈는 별도입니다.
~~~
