# 행동 비교와 검증 설계

2026-12-12 KST · [기준과 복구](V04_BASELINE.md) · [NetHack 3.6.7 Guidebook](https://www.nethack.org/v367/Guidebook.html) Figure 2, Commands, Objects, Options와 [승인 사례](compatibility/README.md)를 행동 기준으로 사용한다. 비교 판정은 일치 / 의도적 차이 / 결함 / 미구현 / 미확인 중 하나로 기록한다. AIHack 캠페인과 원작의 수치·층수 동일성은 요구하지 않는다. C 번호는 기존 사례에만 부여한다.

## 표본과 정정

기준은 태그 EXE, 별도 빈 작업 폴더, 80×24, aihack.exe --seed 42, Enter → 1. G01~06의 실제 화면 관찰은 선행 세션 기록이다. 이번에는 코드 대조와 Headless 재생을 수행했다. UI 재실행·물리 입력은 미확인이다.

|ID와 재현|독립 대조 결과|분류와 판정할 경계|
|---|---|---|
|G01 타이틀 Enter → 무선택 Enter 또는 1|[dispatcher](../apps/aihack-tui/src/tui/mod.rs) 1796~1815, 2174 이후 선택별 Wait/StartCampaign/WithBuild|공개판의 무선택 구형 진입은 P2에서 Enter 기본 기사, 0 구형으로 분리했다|
|G02 →, 6, l|[입력](../apps/aihack-tui/src/tui/input.rs) keyboard_baseline, dispatcher 1901. 문자 방향은 Figure 2와 일치, 공개 태그에서 화살표·패드 매핑 누락. [P1 결과](V04_BASELINE.md)에서 개발판 시정 확인|P1 이동 및 방향 질문에서 동일 결과. 원작 number_pad의 숫자 반복·접두 체계는 제외. 그림 중앙은 점이며 5 대기를 원작 일치로 판정하지 않는다|
|G03 방에서 복도로 이동|[생성](../crates/aihack-runtime/src/campaign_map.rs) 160~207 방·통로 모두 Floor. 원작은 방 바닥 점과 통로 #을 구분|P2는 생성기의 방 범위를 공용으로 사용해 화면과 조사에서 복도를 구분한다. 기존 Floor와 저장은 유지한다|
|G04 w → a 뒤 Pony 옆 대괄호|[라벨](../apps/aihack-tui/src/tui/labels.rs) 61 FloatingEye 특례, [맵](../apps/aihack-tui/src/tui/render_map.rs) 113~130은 첫 문자만 우측 출력. 이미 플레이어와 visible_entities를 피한다|진영 대용 판정과 지형 덮임 위험. 행위자 덮임은 미확인. P3은 같은 종 다른 진영·셀 경계 대조|
|G05 w → a, j → M|[표시](../apps/aihack-tui/src/tui/render_panels.rs) 463 EntityMoved 좌표 문자열에 주체 필터 없음. 재생 첫 턴 entity 2도 (65,5)→(64,5). 이것만으로 종·노출은 확정 불가|선행 로그 누출을 P3에서 재현. 숨은 이동과 보이는 이동을 나누고 최신 로그·기록·조사·AI 요약 전부 비교|
|G06 장검 장비 → i|input.rs 451 item_observation_label은 알려진 +0·Uncursed를 생략, 장비 슬롯 직접 출력 없음. 원작 implicit_uncursed는 기본적으로 가능한 경우 일반 표기를 생략|일반 생략 자체는 결함 근거가 아니다. P5 상세의 명시적 일반·+0은 의도적 차이. 장비 패널·목록·재로드 대조|

추가 경계는 각각 독립적으로 판정한다. [observation.rs](../crates/aihack-runtime/src/observation.rs) 86~95에서 미가시 탐험 칸도 현재 map·각인·제단을 읽는다. 마지막 관측과 달라지는 이벤트의 실제 도달성을 P3에서 확인한다. 183~190의 64개 제한은 [LLM](../crates/aihack-llm/src/service.rs)의 action_space이고 TUI·Headless는 legal_actions를 사용한다. 65번째 합법 명령을 메뉴에서도 누락하는지는 별도 검사한다. [play_menu](../apps/aihack-tui/src/tui/play_menu.rs)의 take(9) 세 지점은 9/10번째 선택·페이지·대체 입력을 비교한다. 전환 보호 500ms는 동일 키 반복과 서로 다른 빠른 정상 입력을 구분한 뒤 변경한다.

### P3 개발판 대조

위 G04·G05와 추가 가설은 공개판·P0 당시 관측이다. [P3 기록](V04_BASELINE.md)의 42번 시드 기사에서 w → a 뒤 Pony를 pet으로 구분하고 장비 결과를 표시한다. j → M으로 본인과 보이는 개체 이동을 대조한다. 내부 이벤트는 재생용으로 보존한다. 시야 밖에는 remembered의 공개 지형만 제공하고 감각으로만 발견한 개체는 지형·체력·진영·종류를 추가 공개하지 않는다. 엔진 내부 Observation의 실제 종류를 직접 표시하면 안 된다.

### Audit 44 대조 기준

벽·숨은 문, 같은 기억의 비가시 문은 행동 전 legal_actions의 순서와 키·메뉴·F9, 64개 제한을 적용한 AI 요청 후보가 같아야 한다. Try는 탐색적 시도다. 선택 후 엔진 승인과 거절, 턴·RNG를 대조한다. 착지 칸을 직접 본 투척만 좌표를 남긴다. 비가시·실명·안대·이전 저장의 근거 누락은 투척 사실만 공개한다. 재관측과 저장 복귀 뒤에도 과거 공개 범위를 유지한다.

## P4 명령 분류와 실행 결과

[CommandIntent](../crates/aihack-core/src/action.rs) 43종 전부를 아래에 배정했다. 입력 상태·선택·실행·저장 대조는 [P4 검증 대장](V04_P4_COMMANDS.md)을 기준으로 한다. 아래 표는 동작군별 검증 경계를 요약한다. C001~010 기존 사례의 PASS를 새 경로에 옮기지 않는다.

|상태·입력 후보|명령|검증할 효과와 반례|
|---|---|---|
|타이틀·생성 Enter, 직업 번호, 빌드 선택|StartCampaign, StartCampaignWithBuild, Wait|초기 장비·과적·시작 턴, Playing 점 대기와 구별|
|Playing yuhjklbn, s, K/o/c + 방향|Move, Search, Kick, Open, Close|C001~003/006 벽·은문·잠금·우호 대상·범프 전투·소음|
|계단 > < 및 B|Descend, Ascend, EnterBranch|C005 연결점·펫·포털·잘못된 위치|
|쉼표, d/t + 물건·방향, i|Pickup, Drop, Throw, ShowInventory|C004/007 무게·스택·착지와 조회 무턴|
|w/e/P/T/x + 물건·슬롯|Wield, Wear, PutOn, RemoveRing, TakeOff|저주·양손 충돌·방어·저항·슬롯 회복|
|$ 거래, D 결제, m 방향|Buy, Sell, Pay, Chat|현재 점포·잔액·타점포 채무 보존·NPC 반응|
|q/f/g, 지형 선택|Quaff, Eat, Drink|원작 q 일치, e 섭취와 달리 f 섭취·e 착용 유지. C008 허기·분수·소모|
|z/r/Z 및 후속 대상|Zap, Wish, Read, Identify, Cast|C007 충전·소원·감정 대상·방향 유무·마나|
|a/C/v/E 및 대상·문구|Apply, ContainerPut, ContainerTake, Dip, Engrave|광원·잠금·중첩 방지·변환·문자 길이|
|O/p/V/X|Offer, Pray, Invoke, Enhance|제단·신앙·유물·숙련·승천 조건|
|확인 창, Q, More 응답|Quit, AcknowledgeMore|C010 종료 취소·사망 후 입력·중복 확인|

q 목록에서 0은 분수·싱크대, 물약은 가방의 문자로 선택한다. 일반 Playing에서 g는 직접 물 마시기다. 가방 문자 g와 물 행의 키·클릭 대응 및 현재 후보가 없는 명령의 무턴 안내는 [Audit 46 시정 기록](audit/audit_report_46_remediation.md)에서 추적한다.

UI 전용 대장은 ?/All, 페이지·휠·버튼, M, 조사·hover, Tab/역순, Esc·뒤로, S/L(C009), F9·AI 입력, 리사이즈와 Desktop 확대·검색·정렬을 포함한다. i와 Q는 UI와 엔진 양쪽 경계를 확인한다. 각 명령별로 제공하는 키·메뉴·클릭을 추적하고 미제공은 사유를 기록한다. 숨은 명령과 표시만 되는 항목은 분리한다.

결과 행에는 빌드·시드·직업·입력 전 상태·실제 키/클릭·선택 대상·예상 근거·생성 intent·승인/거절/취소·전후 턴/자원·월드 차이·몬스터 행동 기회와 실제 반응·표시·저장 복구 후 다음 행동·판정·증거 경로를 남긴다. 조회와 취소는 턴/RNG 불변, 거절과 턴을 쓰는 실패를 구분한다. 실제 턴 증가는 엔진 결과와 대조하며 속도에 따른 반응 0회도 원인을 확인한다.

## P5 아이템 판정

[130종 판정과 근거](V04_P5_ITEMS.md)에서 G06과 아래 네 경계를 확인한다. [정의](../crates/aihack-content/src/data/items.toml)별 획득원·사용 명령·효과 소비자·지식 획득 시점·저장·자연 도달 여부를 분류한다. 원작 Objects의 외형과 종류 발견, 저주와 장비 제약, 완드 사용을 비교한다. [캠페인](campaign_spec.md) Stage 7.5~7.7의 자동 식별·원장을 회귀 기준으로 삼는다.

|경계|대조 조건|통과 조건|
|---|---|---|
|종류/개체|동일 외형 두 개 중 하나 감정, 미식별 물약 사용|종류 지식만 공유, 개별 BUC·강화·잔량은 해당 증거만 공개. 사용만으로 무조건 식별하지 않는다|
|장비/효과|저주 교체 실패, 알려진 +0과 미상, 부식 전후|슬롯·착용 표시·실효 능력과 전투 효과가 함께 바뀌며 실패 시 복제·탈락 없음|
|소모/용기|빈 완드와 미상 잔량, 분할→용기→꺼내기→병합|알려지기 전 수치 은닉, 수량·무게·상태·소유권 보존. 다른 상태의 정보 합성 금지|
|표시/상점|미결제 사용·침지·타점포 결제 후 로드|목록·상세·바닥·선택·AI에 같은 공개 규칙, 원점포 채무·가격 추적|

## P6 연결 검증

[경로별 실행 결과](V04_P6_PROGRESS.md)와 [공급원 대장](V04_P6_CATALOG.md)에서 관측·후보·미확인을 구분한다.

- 자연 N은 새 게임부터 공개 조작만 사용한다. 시작→탐색·숨은 문·함정→전투·시체→섭취·성장·숙련→Mines/Sokoban/Quest→Gehennom 아뮬렛→추격·귀환→Planes 포털·Astral 제단 승천을 분기별로 기록한다. 필수 여부는 실제 진입 조건으로 판별한다. 실명·광원·감각, 펫 동행·층 전환, 허기·상태 이상·사망과 종료 복구는 별도 갈래로 본다.
- 강제 F는 [상점](../tests/audit37_remediation.rs)의 지급·이동과 [엔드게임](../tests/stage7_p13.rs)의 teleport_player·clear_hostiles_on 등을 포함한다. F에서 가능한 퍼즐·보상·제단 결과가 N에서도 도달하는지 확인한다. 편집된 저장에서 이어 한 구간은 계속 F다.
- [95종 몬스터](../crates/aihack-content/src/data/monsters.toml)·[28주문](../crates/aihack-core/src/campaign.rs)도 출현/습득원과 효과 경로를 전수 분류한다. 공격성·감각·속도·패시브·마법 저항·방향형 등 규칙별 대표를 실행한다. 무진행은 마지막 정상 전이와 반복 상태·가능 행동을 남기고 정책 한계와 진행 불가를 나눈다.

P0 재생 표본은 빈 target 하위 임시 폴더의 공개 aihack-headless.exe로 수행했다. 아래 두 실행 모두 Playing, 1000턴 승인, 해시 3770b3628abf0f7e. runtime/knight.jsonl 집계 Move 998, Quaff 1, Eat 1, entity 1 이동 목적지 8곳. 자동 정책 A의 결정론 증거로만 사용한다.

~~~powershell
.\aihack-headless.exe --role knight --seed 42 --turns 1000 --replay-out knight.jsonl --report knight-report.json
.\aihack-headless.exe --role knight --seed 42 --turns 1000 --policy replay-file --replay-in knight.jsonl
~~~

## P7~9 공개 정보 대조 · Tauri v2.13

[P8 실행 기록](V04_P8_DESKTOP.md)에서 정렬·필터·취소, 감정 전후와 재조회를 대조한다.

[ADR-0044](../DESIGN_DECISIONS.md)의 SessionAdapter에서 같은 공개 상태를 가진 두 장면을 만든다. 한쪽만 미식별 실제 종류·시야 밖 몬스터 위치·미관측 지형을 바꾼 F 표본이다. 정상 플레이 N에서 감정·시야 진입 전후를 별도로 관찰한다.

1. Classic 공개 모델, 실제 invoke 응답과 이벤트, 실패 사유·메뉴·정렬·툴팁·로그·AI 요약을 대조한다. 세션별 불투명 ID는 대응 관계만 정규화한다. 비공개 값에 따른 선택지·순서·문구 차이나 원시 값의 전달은 결함이다. 화면에서만 감춘 경우도 포함한다.
2. 정당한 감정·재관측 후에는 공개 차이가 나타나야 한다. 스크린샷과 직렬화 경계의 캡처를 함께 남긴다. 테스트용 관측기로만 월드·RNG·리플레이를 대조하고 제품 WebView에 진단 명령을 추가하지 않는다.
3. 저장·로드 직후 낡은 선택, 중복 클릭, 새로고침 중 Submit을 대조한다. 실행된 명령·턴이 한 번만 기록되고 리플레이와 다음 행동이 [양방향 교환 대조군](V04_P9_EXCHANGE.md)에 일치해야 한다.
