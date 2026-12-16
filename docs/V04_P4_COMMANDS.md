# V04-P4 명령 검증 대장

후속 개발판의 [대상 지정 줍기](audit/audit_report_60_remediation.md)는 기존 Pickup에 추가로 PickupItem을 사용한다. 아래 43종과 이벤트 문자열은 최초 검증 당시 기록이다.

2026-12-13 02:07 KST · Windows x64, main 8a7467b 위 미커밋 개발판 · 최초 구현 검증 기록

[감사 46](audit/audit_report_46.md)에서 A41-IMP-01은 Verified로 종결했다. 아래 Drink와 Quaff는 서로 다른 캐릭터 상태의 독립 표본이다. 동일 저장에서 분수·싱크대와 물약 g를 함께 비교한 결과는 [시정 기록](audit/audit_report_46_remediation.md)에 있다. 당시 HOLD는 [재감사 47](audit/audit_report_47.md)에서 종결됐다.

[Audit 45](audit/audit_report_45.md)의 P3 PASS로 진입했다. [원칙](V04_BEHAVIOR.md) · [실행 계획](../IMPLEMENTATION_ROADMAP.md) · [회귀 코드](../tests/v04_p4.rs). [CommandIntent](../crates/aihack-core/src/action.rs)의 정의 순서에 맞춰 target/v04/P4/matrix.log의 P4 행을 집계했다. 43개 이름이 누락·중복 없이 일치한다.

## 결과 해석

- 아래 입력은 80×24, seed 42의 대표 사례다. N 16행은 직접 상태를 편집하지 않은 경로로, 시작 상태 준비에 엔진의 공개 명령도 사용한다. F 27행은 위치·물건·기술·주문·대화 상태를 통제한 표본이다. 각 행은 별도 분기이며 표 전체를 순서대로 입력하는 방식으로 재현할 수 없다.
- 42종은 표시 클라이언트의 runtime_event_to_candidate → handle_candidate_owned 경로를 거쳐 마지막 후보가 실제 CommandIntent인지 확인했다. 같은 초기 세션에 그 명령만 한 번 직접 제출한 대조군과 승인, 턴, 관측 전체와 월드 해시를 비교했다. 선택 중에는 revision이 유지됐다. 결과는 전부 승인이다. S → 점 대기 → L로 복구하고 다시 대기하여 대조군의 다음 해시와 일치했다. 종료는 아래 예외다.
- Quit는 Q → n 취소와 Q → y ConfirmQuit 반환을 확인했다. 클라이언트를 닫을 때 세션을 사망 처리하지 않으며 자동 저장하지 않는다. 별도 복제본의 엔진 Quit는 무턴 GameOver다. AcknowledgeMore는 복원 호환 상태 MorePrompt를 주입해 Enter로 확인했다. 자연 발생 빈도는 검증하지 않았다.
- 기본은 기사다. StartCampaignWithBuild는 Tab으로 Scout, Cast는 ForceBolt를 배운 Mage, Zap·Quit·AcknowledgeMore는 구형 모드다. Move는 기사 동쪽 5회 후 남쪽, Open·Kick은 (13,5)에서 동쪽, Close는 연 뒤의 같은 문이다. 층 이동은 계단에서, 거래는 Mines 1, Offer는 Main 3 제단, Drink·Dip은 분수에서 검사했다. 개별 초기 상태와 지급 절차는 테스트의 같은 명령 이름으로 찾을 수 있다.
- 반응은 대조군의 원시 이벤트 중 비플레이어 이동과 공격 횟수다. 0은 반응 기회가 없다는 뜻으로 해석하지 않는다. 아이템 수는 가방의 항목 수다. 화면 열은 한 줄 로그 또는 열린 화면을 기록하며 피해 경고는 명령 결과보다 우선할 수 있다. MP·금액·개별 수량과 원본 hash는 matrix.log에도 있다.

## 명령별 대표 경로

|명령|분류|실제 키|대상·방향|턴|HP / MP / 금액 / 항목|반응|화면|복원 해시|
|---|---|---|---|---|---|---:|---|---|
|StartCampaign|N|`Enter`|Knight|0→0|16→28 / 0→4 / 0→50 / 5→5|0|Knight: recover the Amulet in Gehennom 4 and offer it on your Astral high altar.|`f2f7005998fdb0bd`|
|StartCampaignWithBuild|N|`Tab → Enter`|Scout, Human, Neutral|0→0|16→22 / 0→6 / 0→50 / 5→6|0|Neutral Human Scout: recover the Amulet in Gehennom 4 and offer it on your Astra|`c4be9cc55d65a5f7`|
|EnterBranch|F|`B`| (15,5)→(14,5)|0→1|28→28 / 4→4 / 50→50 / 5→5|2|> level Mines:1|`3f403d38da7e9d88`|
|Wait|N|`.`|—|0→1|28→28 / 4→4 / 50→50 / 5→5|1|. wait (turn 1)|`db0706a9b0932747`|
|Quit|N|`Q → n / Q → y`|ConfirmQuit / engine Quit|0→0|unchanged|0|Quit this run?|`client exit`|
|Move|N|`j`|South (13,4)→(13,5)|5→6|28→28 / 4→4 / 50→50 / 5→5|1|> You moved (13,5)|`f9504f3efe854463`|
|Search|N|`s`|—|0→1|28→28 / 4→4 / 50→50 / 5→5|1|Search complete. Nothing new found.|`1a4ffc134d6f0a0c`|
|Kick|N|`K → l`|East|6→7|28→28 / 4→4 / 50→50 / 5→5|1|> door Open|`166b77e2a156f077`|
|Open|N|`o → l`|East|6→7|28→28 / 4→4 / 50→50 / 5→5|1|> door Open|`9d5a94529173f9c4`|
|Close|N|`c → l`|East|7→8|28→28 / 4→4 / 50→50 / 5→5|1|> door Closed|`834de3800e2f7306`|
|Pickup|F|`,`|—|0→1|28→28 / 4→4 / 1000→1000 / 5→6|2|+ pickup f|`31fe363c21567cbe`|
|Drop|N|`d → a`|물건 ID 211|0→1|28→28 / 4→4 / 50→50 / 5→4|1|- drop (8,4)|`5c03d939463088e0`|
|Throw|N|`t → a → l`|물건 ID 211, East|0→1|28→28 / 4→4 / 50→50 / 5→4|1|/ threw (13,4)|`275a1b8c782cd066`|
|ShowInventory|N|`i`|—|0→0|28→28 / 4→4 / 50→50 / 5→5|0|INVENTORY|`f2f7005998fdb0bd`|
|Wield|N|`w → a`|물건 ID 211|0→1|28→28 / 4→4 / 50→50 / 5→5|1|= equip Melee|`c401b1925a78f90c`|
|Wear|F|`e → f`|물건 ID 228|0→1|28→28 / 4→4 / 50→50 / 11→11|1|= equip Body|`6227a450f4861655`|
|PutOn|F|`P → g`|물건 ID 229|0→1|28→28 / 4→4 / 50→50 / 11→11|1|= equip LeftRing|`22f49a68b869377a`|
|RemoveRing|F|`T`|—|1→2|28→28 / 4→4 / 50→50 / 11→11|1|You take off your ring.|`c9b6013fee72c7d2`|
|TakeOff|F|`x → 1`|Body|1→2|28→28 / 4→4 / 50→50 / 11→11|1|You take off your body armor.|`c896771f621d432f`|
|Buy|F|`$ → 1`|kind: FoodRation|0→1|28→28 / 4→4 / 1000→955 / 5→5|2|+ pickup d|`508c7c1bc99f92c0`|
|Sell|F|`$ → a`|물건 ID 211|0→1|28→28 / 4→4 / 1000→1007 / 5→4|2|Sold long sword for 7 gold.|`e83e6ccafd7c52b1`|
|Quaff|F|`q → i`|물건 ID 231|0→1|28→28 / 4→4 / 50→50 / 11→10|1|- consumed item|`243a632ab8ba28af`|
|Eat|F|`f → h`|물건 ID 230|0→1|28→28 / 4→4 / 50→50 / 11→10|1|- consumed item|`d7832baf791393a4`|
|Zap|N|`z → c → l`|물건 ID 7, East|0→1|16→14 / 0→0 / 0→0 / 5→5|1|! hit for 2|`02e90c8fb4fa8c63`|
|Read|F|`r → j`|물건 ID 232|0→1|28→28 / 4→4 / 50→50 / 11→10|1|* read scroll|`fe19ab18ea744497`|
|Identify|F|`r → f → g`|두루마리 ID 228, 대상 ID 229|0→1|28→28 / 4→4 / 50→50 / 7→6|1|* identified item|`61ce44a3b529e535`|
|Offer|F|`O → a`|물건 ID 211|0→1|28→28 / 4→4 / 50→50 / 5→4|0|* identified item|`17feb5a20376094a`|
|Cast|F|`Z → 1 → l`|ForceBolt, 동쪽|0→1|18→18 / 14→10 / 50→50 / 8→8|1|* cast ForceBolt (mp 10)|`04d0d17b6f148e58`|
|Pray|N|`p`|—|0→1|28→28 / 4→4 / 50→50 / 5→5|1|* prayed (cd 20)|`07200eb42ad026e3`|
|Apply|F|`a → k`|물건 ID 233, 방향 없음|0→1|28→28 / 4→4 / 50→50 / 11→11|1|You light your oil lamp.|`179ebf313ed34710`|
|ContainerPut|F|`C → 1 → a`|용기 ID 228, 물건 ID 211|0→1|28→28 / 4→4 / 50→50 / 6→5|1|You put the long sword into the sack.|`cc838bcd98ee0ab2`|
|ContainerTake|F|`C → 1 → 1`|용기 ID 228, 물건 ID 211|1→2|28→28 / 4→4 / 50→50 / 5→6|1|+ pickup a|`1c4c1573429df71b`|
|Dip|F|`v → a → 0`|물건 ID 211, 대상 Tile|0→1|28→28 / 4→4 / 50→50 / 5→5|2|The fountain water ripples around your sword, but you lack the experience to cla|`dac2c7d29cd54aba`|
|Engrave|F|`E → 0 → e`|Fingers, Elbereth|0→1|28→28 / 4→4 / 50→50 / 6→6|1|You write "Elbereth" on the floor.|`4a02b26b65a9b6a9`|
|Drink|F|`g`|—|0→1|28→28 / 4→4 / 50→100 / 5→5|2|You find 50 gold coins at the bottom of the fountain!|`22b1d3966519536e`|
|Invoke|F|`V → f`|물건 ID 228|0→1|28→28 / 4→4 / 50→50 / 6→6|1|Sunsword erupts in a blinding solar flare!|`99d727ad0e291a5e`|
|Enhance|F|`X → 2`|Sword|0→1|28→28 / 4→4 / 50→50 / 6→6|1|You feel more skilled in Sword (Skilled)!|`570f45f4d4bca4bc`|
|Chat|N|`m → y`|NorthWest|0→1|28→28 / 4→4 / 50→50 / 5→5|1|Your pony responds affectionately (friendly, tameness 5, xp 0).|`db0706a9b0932747`|
|Pay|F|`D`|—|1→2|28→28 / 4→4 / 1000→920 / 6→6|2|You pay 80 gold to the shopkeeper. Thank you for your business!|`3aa687d95ae498e0`|
|Wish|F|`z → f → 1`|물건 ID 228, 소원 ArmorSilverDragonScale, 축복 +2|0→1|28→28 / 4→4 / 50→50 / 6→7|1|Your wish is granted! You receive silver dragon scale mail.|`2f8312ddc7d24fd6`|
|Descend|F|`>`| (66,14)→(12,5)|0→1|28→28 / 4→4 / 50→50 / 5→5|1|> level Main:2|`d506a6bd00d0c28c`|
|Ascend|F|`<`| (12,5)→(66,14)|1→2|28→28 / 4→4 / 50→50 / 5→5|2|> level Main:1|`90a128c8f1027bd3`|
|AcknowledgeMore|F|`Enter`|—|0→0|16→16 / 0→0 / 0→0 / 5→5|0|Playing|`c8849218d6fad8fd`|

## 실패 회귀와 경계

|경계|수정 전 증거|수정 후 확인|
|---|---|---|
|A41-IMP-01|red.log에서 Right → Tab → Right Repeat의 두 번째 이동이 None|Tab과 BackTab 모두 2턴. Release 뒤 Repeat 무시. 직업 1 → 포커스 → 1은 계속 0턴|
|빠른 선택|t 후 100ms의 e가 무시됨|t → e → PgUp이 1턴 투척. 같은 키의 Repeat는 추가 턴 없음. Q 직후의 y는 보호하고 독립 y는 종료|
|페이지 밖 단축키|첫 화면에서 보이지 않는 k로 Drop 실행|무시 후 페이지 이동 시에만 같은 k가 실행됨|
|용기·내용물|9개 이후 잘려 10번째 0과 다음 페이지 누락|10번째 용기·내용물 0, 11번째는 다음 쪽의 1. 키·클릭·휠로 정확한 ID 확인|
|AI 경계|메뉴의 9개 제한 때문에 목록 뒤쪽을 고를 수 없었음|226개 공개 후보의 64·65번째 ContainerPut 모두 UI 실행. AI는 앞 64개만 유지. 211번째 ContainerTake를 클릭해 실제 가방 이동과 해시 일치|
|로그|red-log.log와 before-log에서 투척 후 빗나간 반격만 표시. search-red.log에서 검색 후 이전 시작 문구 유지|피격·위험을 우선하면서 빗나간 반격은 뒤로 배치. 새 발견이 없는 검색은 완료 문구 제공|
|거래·정보 행|결제 P와 물건 P 충돌 위험, 미준비 기술 키가 창을 닫음|판매 P가 있으면 결제는 !, 판매는 P 유지. 미준비 기술은 설명만 표시. 준비된 X → 2 실행|

처음 결제·판매 대조는 미결제 물건을 주운 칸이 판매 가능한 상점 칸이 아니어서 판매 항목이 없었다(paths3.log). 기존 채무를 유지하고 상점 칸에 배치한 후 두 경로를 비교했다.

## 메뉴·마우스·거절

- 명령 선택은 ? 또는 하단 All이다. 직접 키와 목록 안 키는 구별한다. 목록 D/U는 하강/상승, !는 결제, F는 디버그다. Playing에서는 >/<, D, F9를 쓴다. 이동은 별도의 방향 키 또는 인접 클릭이다. 명령 목록은 현재 후보가 있는 동작군과 조회·저장·종료 등을 표시한다. 지원하지 않는 동작을 직접 열면 빈 목록을 안내한다.
- 현재 페이지의 문자와 클릭이 같은 후보를 고른다. 페이지는 PgUp/PgDn, < 또는 >, 버튼과 휠로 이동한다. 방향 창에서는 PgUp/PgDn을 대각선으로 먼저 해석한다. 인벤토리에서 알려진 감정 두루마리의 대상 선택도 공통 경로를 따른다. 취소는 Esc다. 화면 너머 단축키로 다른 항목을 고르는 동작은 지원하지 않는다.
- 43종의 모든 키·마우스 조합을 반복하지 않았다. 대표 ?/All → 페이지 → Wield → 물건 선택의 키·마우스 동등성, 10/11번째 용기와 내용물, 기존 ma2_ui_selection의 문·가방·취소·새 게임 시작 경로, UI 패널과 좌표 역변환을 확인했다. 적용 전 거절은 문 없는 벽의 K, 취소는 Esc·Q/n, 턴을 소비하되 원하는 효과가 보장되지 않는 예는 분수 Dip이다. 거절 안내에는 내부 지형과 식별자를 넣지 않는다.
- 실제 Windows ConPTY에서 Enter → 0 → t → e → PgUp → ? → > → Esc → S → Q → y를 보냈다. e와 PgUp 간격은 각각 100ms다. terminal.ansi에 방향 창·/ threw (9,1)·Page 2/2가 남았으며 terminal-save.json은 1턴이다. 로그 우선순위 수정 전후 이 표본의 저장 파일은 바이트 단위로 동일하다. 시작·종료·저장과 사용자 키의 실경로 표본이며 실물 키보드 판정은 제외한다.

## 재현

~~~powershell
$env:CARGO_TARGET_DIR = "$pwd/target/v04-p1"
cargo test --locked -p aihack --test v04_p4 -- --nocapture
cargo test --locked -p aihack-tui
cargo test --locked --no-fail-fast -p aihack --test vision --test stage1_fixes --test stage2_p8 --test stage3_p9 --test stage4_p10 --test stage5_p11 --test stage6_p12 --test stage7_p13 --test save_load --test save_validation --test replay --test ui_debug --test ui_effect_projection --test ui_labels --test ui_layout --test ma2_ui_selection --test llm_tui_integration --test llm_transport --test ai_api_schema --test audit35_remediation --test audit37_remediation --test r8_documentation --test ma2_headless_regression --test combat --test campaign_p4 --test audit36_remediation --test transaction --test ui_input_mapping --test audit44_remediation --test projectiles --test movement --test headless_policy --test campaign_p5 --test campaign_p6 --test campaign_p7 --test ui_screens --test ui_runtime_smoke --test llm_revision_gate --test inventory --test items --test build_contract
cargo clippy --locked -p aihack-tui --all-targets -- -D warnings
cargo clippy --locked -p aihack --test v04_p4 -- -D warnings
cargo fmt --all -- --check
git diff --check
~~~

신규 검사 14건, TUI 54건, 기존 루트 선별 312건이다. 기존 루트 검사는 최종 한 줄 로그 조정 전에 실행했고, 변경 후 TUI·명령 대장과 영향받은 표시·회귀 검사를 재확인했다. 380건은 중복을 제외한 코더 검증 수다. 전체 workspace, Linux, 외부 모델, 실제 키보드, Desktop·배포는 제외했다. A44-DBG-01은 P9, A41-DBG-01은 P0 유지보수에 남는다. 다음 단계는 P5 아이템 상태와 지식·효과 대조다.

기본 개발 EXE는 target/debug/aihack.exe이며 SHA-256은 1F7C2F759B2B6BBEDF07A7E7570EBEF467813075B723247E2D76A9F72C1671B3이다. 로컬 증거는 .antigravity/archive/20261213-8a7467b96a23-V04-P4/evidence.zip에 보관한다.
