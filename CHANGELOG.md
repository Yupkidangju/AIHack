# AIHack 변경 이력

R8/R9 [Audit 32](docs/audit/audit_report_32.md) · v0.3.0 [Audit 39](docs/audit/audit_report_39.md) 8e3e7eb Windows CONDITIONAL PASS · v0.4.0 UNVERIFIED · publication HOLD

[P0 · 2026-12-12](docs/V04_BASELINE.md) · [V04-P0~P10](IMPLEMENTATION_ROADMAP.md)

## 미배포 · 게임플레이 시정

- 2026-12-17 · GP-1~14 단계별 검증을 마치고 신규·구판 저장의 검증 기준과 133종 콘텐츠 원장을 동기화했다. 정식 게시 판정은 보류한다.

- GP-14 · 조우 표식이 모순되는 저장을 거절하고, 얼굴 오염 중 잘못된 시야 회복 안내를 억제했다. Ride에서 사용 안장의 공개 상태로 검색할 수 있다.

- GP-14 · 도약·자발 순간이동·앉기·얼굴 닦기·안장 승마·늑대 포효·직업 퇴마를 추가했다. 새 장비 캠페인은 게헨놈 자동 조우와 지속 변신을 지원한다. 이전 생성 정책의 재생을 유지한다.

- GP-13 · name으로 Call을 열 수 있고 소지품 이름 지정 시 공개 상태로 검색할 수 있다. Classic의 긴 한글 별칭과 미방문 층 메모 표시를 바로잡았다. 기존 메모는 유지된다.

- GP-13 · 두 UI의 명령 사전에 층 메모, 개체·외형·펫 이름, 금식·직접 비살생 기록, 제품 연혁과 버전 정보, 판별 설정과 지도 추가 키를 제공한다. 구형 저장의 이전 도전 실적은 미상으로 표시한다.

- GP-12 · 물품 차기 이력에 바닥 물품의 공개 이름과 전량을 표시하고 상자 강제 개방·함정 해체를 도구 상태로 검색하도록 수정했다.
- GP-12 · 상점 주문과 실제 물약 조합으로 23종의 획득 경로를 보완했다. 강제 개방·함정 해체·등불 조사와 물건 차기를 추가했다. 점유된 문 닫기와 관측하지 못한 상대에게 대화하기를 제한했다.

- GP-11 · 일반 저주 해제와 주문에서 활성 보조 장비의 저주도 풀린다. Headless에 최종 무턴 행동까지 검증하는 `--replay-all`을 추가했다.

- GP-11 · 보조 무기·교환·맨손·이도류와 준비 슬롯을 추가했다. 상점에서 룬 활과 룬 화살을 구매할 수 있다. 반지 좌우 선택과 망토 아래 장비 교체, 순차 해제를 지원한다. 취소하면 끝낸 단계만 남는다.

- GP-10 · 이동 방식을 선택한 뒤 지도를 클릭해도 해당 방식이 유지된다. 방향을 지정할 수 없는 클릭은 이동이나 대기로 처리하지 않는다.
- GP-10 · Classic과 Desktop에 연속 이동, 줍기·공격을 억제하는 이동, 제자리 공격, 공개 탐험 기억을 사용하는 여행을 추가했다. 진행 중 취소하면 남은 경로를 버린다.

- GP-9 · 횟수 범위를 넘겨 입력한 숫자가 이동으로 전달되던 문제와 Desktop 버튼 사전으로 이동할 때 자동 획득이 취소되던 문제를 수정했다.
- GP-9 · Classic과 Desktop에 횟수 입력, 직전 행동 재실행, 게임별 자동 획득 설정을 추가했다. 획득은 한 행마다 한 턴을 쓰며 새 위험이나 취소 시 중단한다.

- GP-8 · 작은 Desktop 창에서 긴 상태 목록과 함께 표시되는 기도 피해 문구의 잘림을 시정했다. 양 UI의 명령 사전에서 일반 물품 행동도 조작 대상의 공개 저주 상태로 검색할 수 있다.

- 명령 사전에서 Cursed 검색이 Uncursed 물건까지 선택하던 오류를 수정했다. Take·Tip·Put은 물건과 용기의 알려진 속성을 구분한다. 사전의 Eat·Offer는 결제한 물건만 허용한다.

- GP-7 · # 명령 사전과 : 발밑 조사, 공개 지형·발견·장비 조회, 수량 지정·복수 선택, 묶음 분리·합산, 문자 교환, 부분 결제, 용기 쏟기, 바닥 식사·봉헌을 추가했다. 기존 ?와 전체 묶음 명령은 유지한다.
- Classic 조합키가 일반 행동으로 전달되던 문제와 마법 가방의 용량 경계에서 중첩 행동이 누락되던 문제를 수정했다.

- Headless에서 기본·명시 보고서가 저장이나 재생 파일을 덮어쓸 수 있던 문제를 수정했다. 파일 역할이 충돌하면 쓰기 전에 종료한다.
- 영웅 이름에 숨은 변형 선택자가 들어가는 것을 차단했다. Desktop 불러오기 목록은 검증된 캠페인의 직업을 이름과 함께 표시한다.

- GP-6 · 신규 캠페인의 직업별 기본 장착과 생성 화면 중량 미리보기를 추가했다. Classic F2 및 Desktop 이름 입력, 로컬 저장·복원과 기록 표시를 지원한다. F3는 구판 수동 장착 입력용이다. 새 Headless 캠페인·재개 기록은 시작 해시를 검증한다.

- Desktop에서 상태 목록을 키보드로 읽는 동안 이동·대기가 실행되지 않는다. 여러 상태가 동시에 끝나도 기도 직후의 운 변화와 피해를 기본 메시지에서 확인할 수 있다.

- 기도 위험과 상태 잔량을 함께 표시한다. 동시에 여러 상태가 끝나도 기도 피해가 최근 이력에 남는다. 안대·부양 반지 등으로 효과가 유지되면 잘못된 해제 안내를 표시하지 않는다.

- GP-4에서 바닥 용기의 발밑 순번과 공개 상태, 꺼낼 묶음 수량을 구분한다. 수납 후보는 공개된 내용물의 무게를 반영하며 안쪽에 가려진 내용물을 추정할 수 없도록 수정했다.

- Classic 옆 패널에서 열쇠를 눌러도 문과 상자 중 하나를 선택하기 전에는 턴을 쓰지 않는다. Desktop은 창을 좁힌 뒤 취소해도 조작 가능한 위치로 초점을 돌려준다.

- 묶음 전체가 부식되면 영향을 받은 전체 수량을 기록한다. 굴착과 문 잠금·해제 기록에 사용한 도구 문자·이름·수량을 표시한다.

- GP-3에서 Desktop의 지정 감정·침지·소원·각인·주문·도구 선택과 검색 후 Enter를 수정했다. Classic 가방의 각인 도구 행에서도 문구를 선택할 수 있다. Classic도 현재 칸 클릭으로 한 턴 대기한다. 도구의 현재 위치를 5로 확정하거나 검색 종료 후 가방으로 초점이 되돌아가는 문제를 고쳤다.
- GP-2에서 장비 교체·해제, 판매, 가방 보관·소멸, 변환, 소원, 마법서와 각인 기록에 당시 물품 정보를 보강했다. 묶음을 헌납한 뒤 감정된 수량을 바로잡고 Classic의 긴 기록을 이어 표시한다.

- 좁은 Desktop 창에서 검색을 닫으면 지도가 다시 표시된다. 탭을 바꾸거나 창을 줄여 지도가 사라지면 이동과 대기 반복이 멈춘다.

- GP-1에서 대각선·소코반 이동 차단 안내와 실명 중 교환 기록을 수정했다. Desktop에서 검색·조사·모달을 닫을 때 누르고 있던 방향키가 이동으로 이어지지 않는다.

- 감정된 동명 장비를 줍기 전에 구별할 수 있다. 과적 중 기도 위험, 기도에 따른 운 변화, 구매한 물건의 이름과 수량을 바로잡았다.

- Classic과 Desktop이 이동 차단 사유, 과적 해소 방법, 기도 재사용과 신벌 위험을 구분한다.
- 여러 물건 중 원하는 대상을 줍고, Desktop에서 장비 행으로 해제하거나 지팡이와 방향을 순서대로 선택할 수 있다.
- 새 저장은 최근 물품 사건의 공개 명칭·수량·문자와 획득 무게를 기억한다. 감정한 마법 화살 지팡이의 명칭을 바로잡았다.

## [0.4.0] - 2026-12-14

배포 검증 후보이며 게시 보류 상태다. Classic과 Tauri Desktop의 공유 저장, 별도 사용자 ZIP과 대응 소스 검증을 추가했다.

- 제품 ZIP에 단독 실행·복구 안내를 넣고 Desktop의 WebView2 SDK 로더 고지를 추가했다. 배포 소스에서 실제 커밋과 날짜를 확인하는 R8 절차를 분리했다.

- Desktop에서 WebView2 설치 정보가 남아 있어도 창 초기화가 실패하면 오프라인 설치·복구 안내를 표시하고 종료한다.

## 개발판 V04-P9

- Classic과 Desktop에서 탐험 기록상 볼 수 없었던 이동이나 최대 시야 거리 밖의 투척 착지를 목격했다고 기록한 저장을 거절한다.

## 개발판 V04-P8

- Desktop에서 쓸 수 있는 저장 슬롯이 없으면 새 게임 시작 전에 진행 손실을 알린다. 취소하거나 기존 저장을 선택할 수 있고, 명시적으로 동의하면 저장 없이 시작한다.

- Desktop에서 충돌 후 창을 새로고침해도 변경된 저장을 보호한다. 일시적인 잠금이 풀리고 파일이 그대로면 다시 저장할 수 있다.
- 전체 명령의 Cursed 검색에서 Uncursed가 섞이던 문제를 수정했다.

- Windows Desktop에 캐릭터 생성, 확대 가능한 지도, 장비·가방·주문·명령·기록, 두 저장 슬롯을 연결했다.
- 용기 안의 동명 물건을 상태순으로 정렬하거나 검색한 뒤에도 해당 행의 물건을 꺼내도록 수정했다.
- 응답이 늦거나 저장이 충돌하면 자동 재전송을 막고 현재 세션을 다시 확인한다.

## 개발판 V04-P7

- 저장에서 복원한 질문에 실제 행동과 취소 선택을 표시한다. 거절로 질문이 닫히면 이전 선택을 다시 실행할 수 없다.
- Classic에서 시작 또는 불러오기 중 잠깐 잠겼던 저장을 다시 시도할 수 있다. 그사이 다른 앱이 기록했다면 덮어쓰지 않는다.

- Classic과 Tauri v2.13 개발용 호스트가 Rust 세션·공개 표시 계층과 저장 슬롯을 공유한다.
- 두 앱이 같은 저장을 열고 한쪽에서 먼저 변경한 경우 이전 버전으로 덮어쓰지 않는다. 손상된 파일은 복구 전에 교체하지 않는다.

## 개발판 V04-P6

- 상한에 가까운 시드에서 Classic과 Headless의 새 캠페인 시작이 중단되던 문제를 수정했다. 기존 Windows x64 release의 분기 전리품 배치와 저장 형식을 유지한다.

## 개발판 V04-P5

- 저주받은 장착 장비를 묶음에서 한 개만 던지거나 판매할 수 있던 문제를 수정했다.
- 가방이 가득 찼을 때 상점 목록이 미확인 상태에 따라 달라지던 문제를 수정했다. 실제로 합칠 수 없으면 구매를 취소하고 금액과 턴을 유지한다.
- 미결제 물품을 주울 때 기록에 해당 묶음의 수량과 합계, 점포 채무를 구분해 표시한다.

- 가방과 상세에서 장비 위치, 확인한 +0과 uncursed, 남은 사용 횟수, 미결제 가격을 표시한다.
- 미감정 완드 잔량과 미식별 구매 후보의 이름 노출, 변신이 차단된 물약의 자동 발견을 수정했다.
- 투척 분할 시 부식을 유지하고 줍기·용기·상점 병합에서 상태 손실과 지식 혼합을 방지했다.

## 개발판 V04-P4

- 분수·싱크대에서 q 목록의 물 마시기 표기를 0으로 통일했다. 가방 문자 g는 목록에서 해당 물약을 선택한다.
- 일반 플레이에서 현재 사용할 수 없는 직접 명령을 누르면 턴 소모 없이 안내한다.

- 용기와 내용물의 9개 제한을 없앴다. 열 번째는 0이고 다음 페이지는 다시 1부터 시작한다. 화면 밖 항목은 키로 실행되지 않는다.
- 이동 중 Tab·BackTab이 연속 이동을 끊던 문제, 빠른 물건·방향 입력이 무시되던 문제와 판매 문자 P의 결제 키 충돌을 수정했다.
- 사용할 수 없는 선택, 거절, 성과 없는 검색을 구분해 표시한다. 빗나간 반격이 투척 결과를 가리지 않도록 했다.

## 개발판 V04-P3

- 발견 전 벽과 숨은 문의 방향 선택지를 일치시켰다. 보이지 않는 방향의 문 조작과 벽 발차기는 Try로 표시하며 성공 여부는 실행 시 결정된다.
- 투척 시 착지를 직접 보지 못하면 기록과 AI 요약에 좌표를 표시하지 않는다. 재로드 후에도 같은 공개 범위를 유지한다.

- 시야 밖에서는 마지막으로 본 지형·각인·제단 정보를 유지한다. 구형 저장에서 기억 정보가 없는 칸은 다시 관측할 때 갱신한다.
- 인접 개체의 관계를 INSPECT 제목에 표시하고 지도 위의 한 글자 라벨을 없앴다. 감각만으로 확인한 개체는 ?로 표시한다.
- 보지 못한 몬스터 이동이 로그·M·AI 요약에 섞이지 않도록 하고 본인과 다른 개체의 이동을 구분한다.

## 개발판 V04-P2

- 기본 크기와 다른 구형 저장을 불러왔을 때 지도 가장자리의 플레이어가 보이지 않거나 클릭할 수 없던 문제를 수정했다.
- 생성 화면에서 직업 단축키가 거부돼도 선택한 직업·종족·성향이 바뀌던 문제를 수정했다.

- 생성 화면의 기본 선택은 기사 캠페인이다. 구형 2층은 0 또는 Legacy로 시작하며 기존 저장을 계속 읽는다.
- 방과 복도, 벽과 열린 문을 구분하고 지도의 화면 밖 여백을 줄였다. 지도보다 큰 영역은 중앙 정렬하고 여백 클릭은 무시한다.

## 개발판 V04-P1

- 직업 선택이나 던지기 방향 확정에 사용한 키가 다음 화면에서 반복 이동·대기로 이어지던 문제를 수정했다. Tab으로 포커스를 옮겨도 전환 직후 같은 키의 입력 보호가 유지된다.

- Classic 이동과 방향 선택에 화살표, 숫자패드 8방향, Home/End/PgUp/PgDn을 추가했다. 일반 플레이에서 5로 대기할 수 있다.

## 개발 문서 · 2026-12-12

Desktop 개발 기준을 Tauri v2.13과 Rust 라이브러리 직접 호출로 변경했다. 기존 Electron Main·Node 런타임·Rust 자식 stdio 계획은 [ADR-0043 변경 이력](DESIGN_DECISIONS.md)에 보존한다. [ADR-0044](DESIGN_DECISIONS.md)가 현행 기준이다. 실제 제품과 의존성은 변경하지 않았다.

v0.4.0 계획과 검증 기준을 정리했다. 제품 버전 변경은 없다. [공개 0.3.0](https://github.com/Yupkidangju/AIHack/releases/tag/v0.3.0)은 2026-12-06 태그 8e3e7eb 기준이다. 아래 8월 날짜와 Unreleased는 당시 분류다. 이후 캠페인 24층·저장 V4·직업 장비·상점 시정 이력은 [캠페인 기록](docs/campaign_implementation.md)과 [기준 색인](docs/V04_BASELINE.md)에 연결한다.

<!-- V03-HISTORY -->

<details>
<summary>이전 원문 · 당시 상태와 계획은 작성 시점에 한정</summary>

# AIHack Changelog

## [Unreleased]

### Added

- 기사·정찰자·마법사 선택과 처치 XP/최대 10레벨 성장, 캠페인 운반 한도 120 및 HUD를 추가했다.
- seed 기반 Main 6층/Mines 2층 생성·분기 왕복, 고유 아뮬렛 획득 후 지상 귀환 Victory를 연결했다.
- `--role` headless 시작, campaign wire save schema 2와 구형 V1 호환 읽기, 성장/목표/맵/승리 검증을 추가했다.
- 제4역할 `Cleric`(`[4] Cleric`, `HP 24, hit +3, dmg +1`, `--role cleric`), 캠페인 생성 문/비밀문·`Dart`/`Bear` 함정(마비 및 실제 함정 사인 기록)·전이 인식 V2 맵 저장 검증을 추가했다.
- 신규 5종 아이템(`ShortSword`, `Mace`, `ArmorChainMail`, `PotionExtraHealing`, 충전 주문서 `ScrollCharging`)과 신규 3종 몬스터(`Kobold`, `Orc`, `Ogre`), TUI 닫힌 문(`+`)/열린 문(`-`)·함정 라벨 구분 및 함정 위 근접 bump attack을 추가했다.
- P5 BUC(`Blessed`/`Uncursed`/`Cursed`)·인챈트(`-3..=+5`)·별도 `Entity` 접근자, 무기 명중/피해 및 방어구 AC 반영(저장 검증 포함), 물약/충전 주문서 BUC 효과, `Cursed` 장착 아이템 교체/버리기/던지기 금지, 잠긴 문(`DoorState::Locked`) 생성·`Kick` 해제·변조 거부를 추가했다.
- 독 상태이상(`poison_turns`)·`DeathCause::Poison`, 치료 물약(`PotionCure`)·화염 지팡이(`WandFire`, `2d6+2`)·강화/저주 해제 주문서 3종(`ScrollEnchantWeapon`, `ScrollEnchantArmor`, `ScrollRemoveCurse`), 신규 몬스터 3종(`GiantSpider` 독 근접, `GnollArcher` 직교 원거리, `Troll` 턴당 재생), TUI(`POIS:<n>`, `"locked door"`, BUC/인챈트 라벨, `"Killed by poison"`)·Headless `survival-v1` 연동을 추가했다.
- P6 반지 슬롯(`ItemClass::Ring`, `EquipmentSlot::Ring`, `RingEffect`), 반지 3종(`RingPoisonResistance`, `RingFireResistance`, `RingProtection`), 통합 방어력 계산·`Cursed` 반지 가드, 신규 몬스터 `FireAnt`(`FireOnMelee` 화염 추가 피해)·화염/독 저항, `TileKind::Shop`(`Main 2`/`Mines 1` 생성 및 비인가 변조 거부), 캠페인 골드(초기 `50`·처치 `difficulty * 25`) 및 `Buy`/`Sell` 9종 카탈로그 상점, TUI(`$`/`shop`, `a`/`fire ant`, `=`, `G`/`RES:` HUD, `'P'`/`'T'`/`'$'` 메뉴)·Headless `survival-v1` 반지 자동 착용을 추가했다.
- P7 제단 `TileKind::Altar`(`Main 3`/`Mines 2` 배치 및 비인가 변조 거부)·`Offer`/제단 `Pray` 축복, 역할별 `mp`/`max_mp` 풀·레벨업 성장·5턴 자연 회복·`SpellKind::{ForceBolt, Heal, Detect}`(`Cast`/`SpellCast`), 전투 RNG 독립 시드별 미식별 외형(`appearance_for_kind`)·사용/공물/식별 주문서 자동 식별, 캠페인 소모품/투사체 수량 스택(`quantity: 1..=99`, `Pickup`/`Buy` 병합, 1단위 소비·`Throw` 분리, 무게/점수/저장 검증), 심층 보스 `Minotaur`(`Mines 2`)·`Dragon`(`Main 6`, `FireBreath` 화염 브레스) 및 `ascension_pursuit_stage` 귀환 추격·허기 부하, LLM `Offer`/`Cast` 직렬화, TUI(`_`, `H`, `D`, `mp`, `<qty>x`, 외형 라벨, `'Z'`/`'O'` 메뉴)·Headless `survival-v1` `Heal`/`ForceBolt` 우선 사용을 추가했다.
- Stage 2 (`P8`): `items.toml`/`monsters.toml` 메타데이터 확장(`Bat` 및 방어구 5종·`AmuletEsp`·상태이상 물약 6종·`Corpse`), 데이터 주도 TUI/메타데이터 헬퍼, 10장비 슬롯·통합 9슬롯 하강 AC·`TakeOff`(`'x'` 메뉴), 에너지 버킷 턴 스케줄러(`speed 0..=36`), 6대 능력치(`Str`/`Dex`/`Con`/`Int`/`Wis`/`Cha`), 8플래그 `Resistances`(`Telepathy` 포함)·7종 `StatusTimers`(부유 함정 회피·혼란·은신·환각 등), 일반화 시체(부패 `> 50`·내성 부여·트롤 `>= 25` 부활), `80×21` Generator v3(`lit_tiles`, 특수 방, `BranchGraph::campaign_v3()`, 구조적 `validate_persisted_map`), 캠페인 `SAVE_SCHEMA_VERSION_V3 = 3` 및 P9~P13 optional 훅을 추가하고 legacy V1을 보존했다.
- Stage 3 (`P9`): 도구 8종·컨테이너 3종(`Sack`/`BagOfHolding`/`Chest`, `InContainer` 양방향 검증 및 `BagOfHolding` BUC 무게·중첩 폭발)·물/백지 두루마리 2종, `Apply`/`ContainerPut`/`ContainerTake`/`Dip`/`Engrave`/`Drink` 6종 명령과 `systems/{tools,containers,dip,engrave,terrain}`(채굴/오일 램프/눈가리개/성수·연금술·녹 `erosion`/분수·싱크·물·용암/12종 함정/`Elbereth` 반발·마모), `campaign_map` Room 4·5 지형·함정 배치, `bootstrap` 도구·잠긴 상자 스폰, TUI(`'a'`/`'C'`/`'v'`/`'E'`/`'g'`, 지형·각인·상태 표시)·Headless(`UnicornHorn` 치료/`Lava` 회피) 연동을 추가하고 legacy V1·R9 해시·LLM 예산을 보존했다.
- Stage 4 (`P10`): 3성향(`Lawful`/`Neutral`/`Chaotic`)·5종족(`Human`/`Elf`/`Dwarf`/`Gnome`/`Orc`, 종족 보정/내성/`INFRAVISION_RADIUS = 8`)·13역할(`Knight`~`Archeologist`, `Role×Race×Alignment` 조합 검증 및 legacy 4역할 호환)·무기 5종(`LongSword`/`Katana`/`BattleAxe`/`Quarterstaff`/`BroadSword`), 심화 신앙·제단(`Main 3` 동맹/`Mines 2` 적대, 이교 기도 `DivineWrath`, `#offer` 개종 및 아티팩트 하사, 성향별 `#dip` 반응), 6종 고유 아티팩트(`excalibur`/`sunsword`/`magicbane`/`cleaver`/`stormbringer`/`sting`, 전역 1회 생성, `Lawful` Lv5+ 분수 `Excalibur`, 타 성향 `ArtifactBlast`, 침식 면역·광원·흡혈·`'V'` 25턴 쿨다운 발동), `#enhance` 8종 `SkillCategory`×6등급 `SkillRank` 숙련도(`'X'`), TUI 13역할 생성 UI·HUD·Headless `--role`/`--race`/`--alignment`를 추가하고 SaveV3 변조 검증을 강화했다.
- Stage 5 (`P11`, `ADR-P11-01`): 반려동물(역할/종족별 시작 펫 `Kitten`/`LittleDog`/`Pony`, 우호 자리바꿈, 음식 투척/드롭 길들이기·친밀도·허기 야생화, 처치 `pet_xp` 진화 `Housecat`/`Dog`/`Warhorse`, 바닥 저주 아이템 회피+`buc_known` 경고, 상점 절도, 계단/분기 동반), 실제 NPC 4종(`Shopkeeper`, `TemplePriest`, `Oracle`, `Watchman`)과 `Main 2`/`Mines 1` 바닥 미결제 진열 상품·`shop_debt` 채무·`Chat`(`'m'`)·`Pay`(`'D'`/`'$'`)·도둑질/공격 적대화(기존 `Buy`/`Sell` 호환), 신규 특수·파벌 몬스터 7종(`Leprechaun` 금화 절도+텔레포트, `Nymph` 아이템 절도+텔레포트, `RustMonster` 철/강 부식, `BlackPudding` 피격 분열, `Dwarf` vs `Orc`/`OrcCaptain` 파벌전, `Medusa`/`FloatingEye` 실명·안대 방어 시선 공격, `OrcCaptain` 소환) 및 인간형 몬스터 문 열기·바닥 장비/물약/완드 줍기·사용·사망 드롭, `SaveV3` 엄격 검증(레거시 V1·R9 해시 보존), TUI `Faction` 색상/Inspect/`DEBT:` HUD, Headless `SurvivalV1` 평화/채무 대응을 추가했다(`monsters.toml` LF SHA-256 `704e48b35aeb3f3661fdab8f054a31447dd5771713c60b790330581d674c165c`, `content_hash()` `309a24cc82322f66`, 101 binaries **559 PASS / 0 FAIL / 0 ignored**).
- Stage 6 (`P12`, `ADR-P12-01`): `crates/aihack-content/build.rs` 정적 `std` TOML 코드 생성기와 `items.toml` **130종**(LF SHA-256 `b41be10c0062df65bfd4ca868217a906f2276dc59335698f212d70c975cd493f`)·`monsters.toml` **85종**(LF SHA-256 `a9842fc24763791e2e78885080505812de179446f1e99ff1258d37fdbab1e6f1`, `content_hash()` `"be911e628f7b01b5"`), 마법 심화(`SpellSchool` 7학파·28 `SpellKind`·마법서 `'r'` 학습 및 `SPELL_MEMORY_TURNS = 20_000` 기억 감퇴·금속 방어구/방패 실패율), 18종 `WandEffect` 및 `CommandIntent::Wish`(`'z'` `CURATED_WISHES`·고유 아티팩트 폴백), 12종 `RingEffect`·6종 `AmuletEffect`(`AmuletLifeSaving` 부활/`MagicalBreathing` 등)·`Resistances` 5플래그(`REFLECTION`/`MAGIC_RESISTANCE`/`CONFLICT`/`TELEPORT_CONTROL`/`SEARCHING`), 크기별 무기 피해 및 은 특공, 신규 몬스터 패시브 4종(`ColdBreath`/`LightningBreath`/`SleepOnMelee`/`DrainLife`), `SaveV3`/레거시 V1 보존, TUI 동적 28주문/소원 메뉴 및 Headless 부적·상급 치유 대응을 추가했다(`tests/stage6_p12.rs` **6 PASS / 0 FAIL**, 102 binaries **565 PASS / 0 FAIL / 0 ignored**).
- Stage 7 (`P13`, `ADR-P13-01`): 24층 6개 분기(`Main 6` + `Mines 2` + `Sokoban 4` + `Quest 3` + `Gehennom 4` + `Planes 5`), `Sokoban` 바위(`TileKind::Boulder`) 밀기/구덩이 메우기/굴착 금지·보존식 검증·시드 보상(`AmuletReflection`/`BagOfHolding`), `Quest` 분기(`QuestNemesis` + 13직업 고유 퀘스트 유물 `#invoke`), `Gehennom`(`Orcus`·`WizardOfYendor`·`HighPriestMoloch`·아뮬렛 이전 및 5단계 추격전), 4원소 차원(`TileKind::MagicPortal`)·`Astral Plane`(3기수 `RiderDeath`/`RiderPestilence`/`RiderFamine`·L/N/C 3대 성향 대제단 `world.ascension_altars`·동맹 제단 `Offer` 비소모 True Ascension vs 적대 `DivineWrath`), 엔드게임 몬스터 10종(총 **95종**, `monsters.toml` LF SHA-256 `cb0ba686f0aff7e861f545e099c90455355f2cfa0f50eb624e1bc565859e8c30`, `content_hash()` `"b5046b896120ef8c"`), 로컬 LLM 심화 `LlmCampaignSummary`(10슬롯·내성·주문·스킬·신앙·특수층/포털/제단·미식별 은닉·`< 32 KiB` 압축 및 해시 불변), TUI·Headless 대응, `SaveV3` 검증 및 legacy V1·R9 해시 격리를 추가했다(`tests/stage7_p13.rs` **6 PASS / 0 FAIL**, `tests/campaign.rs` **12 PASS / 0 FAIL**).

### Fixed

- Stage 7.3 (`Phase 2 IMP-F008` & `Audit 38`, `docs/audit/audit_report_38.md`, `ADR-P13-03`/`ADR-P13-04`): 13직업 고유 시작 소지품·stackable 수량화·`Priest` 성수·Turn-0 운반 한도 불변조건(`IMP-F008`), `container_take` 미결제 스택 병합 차단(`DBG-F007`), `dip` 제자리 변환 시 `unpaid`/`unpaid_level` 정리 및 `shop_debts[origin]` 보존(`DBG-F008`), `GameSnapshot::learned_spells` 해시 투영(`DBG-F009`, 레거시 V1/R9 해시 보존), 9단계 아이템 감정 카테고리 분리(`ItemKind::requires_kind_identification()`, `WandMagicMissile`/`WandFire` 외형 풀·자프 식별, 비풀 일반 품목/아티팩트/시작 마법 소지품 종류 식별, 5개 감정 경로 미감정 마법 품목 우선 및 `SEC-F002`/`MAJ-03` 마스킹 유지, `DBG-F010`/`XPF-F003`), `README.md` 5개 언어 `SAVE_SCHEMA_VERSION_V4 = 4` 동기화 및 `PlayerObservation.current_shop_debt`/TUI `$` 현재 상점 채무 표시(`IMP-F007`), `ScrollLevelTeleport` 상점 절도 적대화·소코반 차단 및 `campaign.rs` Turn>0 `PotionGainLevel` 소비 근거 강화(`SEC-F005`)를 반영했다.
- Stage 7.2 (`Audit 37`, `docs/audit/audit_report_37.md`, `ADR-P13-02`): `WorldState`/`SavedWorldV1`/`GameSnapshot` 상점별 채무 원장 `shop_debts: Vec<(LevelId, u32)>` 및 `EntitySnapshot.unpaid_level` 추가(레거시 V1·R9 해시 보존, `A37-06`), 미결제 소모품 `Consumed`/타층·외부 드롭 시 `unpaid` 플래그 정리·원상점 채무 보존(`A37-01`), 상점주인 사망/정산/절도/대화 층별 스코핑(`A37-02`), `Gehennom 1` 희귀 `WandWishing` 배치 및 13분기 층 28마법서/17완드 순회 자연 공급(`A37-03`), `Sokoban 1..4` `x = 42` 벽 장벽 및 미충전 구덩이 도보/점프 차단(`A37-04`), `SAVE_SCHEMA_VERSION_V4 = 4` 승격 및 미수정 P12 8층 `V3`(`!Victory`) 비파괴 메모리 내 업그레이드(`A37-05`), `BUILD_GUIDE.md`/`spec.md` 동기화(`A37-07`) 및 `tests/audit37_remediation.rs` 6개 회귀 테스트를 추가했다.
- Stage 7.1 (`Audit 36`, `docs/audit/audit_report_36.md`): 잠긴 문 `Closed|Open|HiddenDoor -> Locked` 및 소코반 2번째 바위의 메워진 구덩이 이동 `SaveV3` 왕복 허용(`DBG-F001`~`002`), `Planes 5` 대제단 개종 차단 및 3좌표·정렬 로드 불변성(`IMP-F001`/`SEC-F003`), `ADR-P12-01` 미스릴 면제 정합화 및 주문 실패율/마법서 연구/`cast_at` 실패 시 반감 MP+숙련(`IMP-F002`/`006`), NPC 11종 `"npc"` 플래그(`monsters.toml` LF SHA-256 `a01b37d5206117792a95a7d116663959452f4af9dd7af3b41559fb81acbb6c97`·`content_hash()` `"d4166bdceb5398dd"`) 및 펫 허기 초기화(`IMP-F003`), `WandMakeInvisible`·소원 `-3..=3`·반대 성향 아티팩트 폭발(`IMP-F004`), 상점주인 사망 시 해당 층 `unpaid_level` 한정 채무 정리 및 오라클 `enchant_known`+`TileRevealed`(`DBG-F003`), Turn-0/XP 진행 위조 차단 강화 및 `tests/stage{6_p12,7_p13}.rs` 정당 진행 정비(`SEC-F001`/`DBG-F006`), `WandWishing`/`WandFire`/`Dip`/로그 미식별·BUC 비누설(`SEC-F002`), 비굴착 `Dig` 액션 필터(`DBG-F004`), `AmuletLifeSaving`/비플레이어 킬/몬스터 AC 중복/반사 `WandDeath` 언데드 면역/`MasterKeyOfThievery` 이벤트/`build.rs` 파서 보강(`DBG-F005`), 연계 문서·`PROVENANCE.md`(`2027-02-20`) 동기화(`IMP-F005`) 및 `tests/audit36_remediation.rs` 11개 회귀 테스트를 추가했다.
- Stage 4.5 (`P10-Audit-Fix`, `docs/audit/audit_report_35.md`): `CRIT-01`~`03`(`ActionSpace` Tier 1~3 `Wait` 우선 정렬·TUI `legal_actions` 전환, `submit()` 거부 롤백 및 선검증 후변이, P9 지형 근접 bump attack/`Water|Lava` 추격 스폰 제외), `MAJ-01`~`06`(`UnicornHorn` 종족 보정, `MAX_LUCK(13)` 통일, 미식별 맵 색상·컨테이너/Dip/상점·LLM `kind`·Headless `SurvivalV1` 정보 은닉, 60×24 13역할 생성 UI·비충돌 키·동적 스탯·마우스 CTA, `monster_resistances` 스폰/화염완드 면역·`con_regen_reduction()`·`Main 2..=5` 가중치 스폰 연결 및 `ADR-P10-02` P12 스케일업 아키텍처 확정, `SaveV3` P10/엔티티 검증·`TrapKind::Hole` 사망 순서·`Bat` 대기 에너지 클램프·`Water`/`Lava` 대기/부유 만료 피해), `MIN-01`~`MIN-07`/`GAP-01`(목걸이 `PutOn`, `render_map` 5색, `Apply` `.` 및 `item_menu` `'V'`, `Stormbringer` LOS·상자 아티팩트 블라스트, `Throw` 보너스, `FloatingEye` `difficulty=5`, `event_line` 24변형 완전 매치, 할당 에러 전파, Mines 1/2 안전 좌표, `items.toml` 미사용 `artifact_id` 제거 및 SHA-256/`d8db553af945fe74` 동기화)을 시정하고 `tests/audit35_remediation.rs`(**9 PASS**) 포함 100 binaries **553 PASS / 0 FAIL / 0 ignored**를 검증했다.
- Stage 1 (`P7-Fix`, `DEF-01`~`DEF-10`): 전 모드 하강 AC(기본 10, `defense = 20 - defender_ac`, 12종 몬스터 하강 AC, HUD `AC:<val>`, 생성 화면 `AC: 10`), 52슬롯(`a-z`/`A-Z`) 빈 문자 재활용 및 만석 스택 `Pickup`/`Buy` 병합, `ScrollLevelTeleport` 아뮬렛 소지 차단·분기 내 유효 층 이동, 허기 `Weak`/`Fainting`/`DeathCause::Starvation` 및 Headless 식량 섭취(`hunger <= 150`), 캠페인 자연 HP 회복(`(15 - level).max(5)`턴), 미식별 BUC/인챈트 은닉 및 상점 미식별 외형/가격·로그 비누설, `GameLevel.explored` Fog of War(`muted` TUI·`LlmObservationView` LOS 필터), `aihack-content` 24종 통합 ID 매핑 및 `"locked"`/`"dart"`/`"bear"` 로더, `hallucination_message` TUI 로그 연결, 두루마리 BUC 분기 및 `CommandIntent::Identify { scroll, target }` 대상 지정 감정을 구현·검증했다.
- 멀티 감사 2의 적/바닥 물건 표시, q/Q 충돌, 방향·물건 선택, 전체 인벤토리 페이지, 최소 화면 로그/food 표시를 수정했다.
- 시작·생성·게임 종료 화면과 명령/선택 메뉴에 내부 마우스 조작을 연결하고 UI 선택 취소의 turn/RNG 보존을 검증했다.
- production TUI 저장소를 `--save-dir`로 구성 가능한 지속 경로로 전환했다. 저장은 명시적 S이며 자동 저장하지 않는다.
- 마비·기도 cooldown·문 조건에 legal action을 정렬하고 headless의 legal Wait fallback 및 loaded turn보다 낮은 target 거부를 추가했다.
- `cap-primitives` 4.0.3(`RUSTSEC-2026-0482`) 및 `url` 2.5.9(`RUSTSEC-2026-0592`) 취약점을 패치하고 `DEP-EXC-0001` 만료·트리거 버전과 duplicate budget 리뷰 일자를 갱신했다.
- `PROJECT_OWNER_LICENSE_APPROVAL.md`의 `R33-DOC-F001` stale modification 참조를 관계 계약으로 교체하고, `MODIFICATIONS.md`/`RELEASE-METADATA`/빌드·검증 스크립트와 회귀 테스트를 `AIHACK-MODIFICATIONS-2026-11-26-01`(`2025-05-20..2026-11-26`) 및 stale approval notice 거부 검증으로 정렬했다.
- `MODIFICATIONS.md`/`RELEASE-METADATA`/빌드·검증 스크립트, `spec.md`/`BUILD_GUIDE.md` 및 release 회귀 테스트를 `2026-11-27` candidate commit 기준 `AIHACK-MODIFICATIONS-2026-11-27-01`(`2025-05-20..2026-11-27`)으로 정렬했다.
- `MODIFICATIONS.md`/`RELEASE-METADATA`/빌드·검증 스크립트, `spec.md`/`BUILD_GUIDE.md` 및 release 회귀 테스트를 `2026-11-28` candidate commit 기준 `AIHACK-MODIFICATIONS-2026-11-28-01`(`2025-05-20..2026-11-28`)으로 정렬했다.
- `MODIFICATIONS.md`/`RELEASE-METADATA`/빌드·검증 스크립트, `spec.md`/`BUILD_GUIDE.md` 및 release 회귀 테스트를 `2026-12-06` candidate commit 기준 `AIHACK-MODIFICATIONS-2026-12-06-01`(`2025-05-20..2026-12-06`)으로 정렬했다.

## [0.3.0] - 2026-08-25

### Added

- 콘텐츠 생성 원인·소비 주체·직접 상태 변화·후속 영향을 추적하는 R9 인과 폐쇄 계약과 `docs/audit/audit_report_22.md`를 추가했다.
- 음식과 jackal 시체를 실제 nutrition/hunger/item lifecycle에 연결하는 `Eat` 행동과 상태-delta 회귀 테스트를 추가했다.
- 동일 seed의 A/B registry로 armor `ac_bonus`, monster `speed`/`ai`/`passive`, item `base_price`가 실제 simulation 상태를 바꾸는지 검증하는 테스트를 추가했다.
- `CausalProjection`, 9종 typed `CausalWitness`와 seed별 witness multiset/final hash 반복 및 negative acceptance gate를 추가했다.
- capability 기반 save/load/replay/report `ArtifactStore`와 hard-link/symlink/temp-file 보안 회귀를 추가했다.
- SaveDataV1 semantic validator, artifact/RNG/text 예산, replay field별 self-verification과 no-partial-commit 회귀를 추가했다.
- state-aware Inventory/MorePrompt/cancel/storage-error TUI, 실제 high-contrast renderer, mouse capture와 terminal restore failure-injection test를 추가했다.
- dependency exception JSON ledger와 expiry/graph negative gate, Windows release bundle PowerShell verifier와 tamper matrix를 추가했다.

### Changed

- monster speed, AI, passive, difficulty를 typed actor state에 보존하고 실제 turn cadence, intent, passive status, kill gold에 사용하도록 변경했다.
- 기도가 luck을 생성하고 player attack roll이 luck을 소비하도록 연결했다.
- 종료 점수에 소지 item의 content base price를 반영하고, 3 seed 장기 테스트가 turn/event metadata를 제외한 semantic world-state delta까지 요구하도록 강화했다.
- R7/R8 checkpoint를 Linux/Windows 공통 canonical 명령으로 고정하고 checksum manifest/content LF checkout과 CRLF 입력 정규화를 적용했다.
- report 20/21/22/23의 역사적 finding, 종결 권한, 새 HOLD와 coder remediation 상태를 분리했다.
- `SC-CAUSE-01`부터 `SC-CAUSE-07`까지 각 계약을 production 책임 심볼과 정확한 테스트 함수에 개별 매핑했다.
- save 권한 계약을 Unix mode `0600`과 Windows parent DACL 상속으로 구분해 Windows owner-only 과대주장을 제거했다.
- headless 기본 policy를 `survival-v1`, `--turns`를 `1..=1,000,000`으로 고정하고 public `DerefMut` mutation 우회를 제거했다.
- v0.3.0 release modification 범위를 2026-08-25 candidate commit까지 확장하고 CI action을 immutable commit으로 고정했다.
- report 25 재감사에 따라 save read/write 예산, replay path identity, GoldScore production pair, TUI dispatcher/CTA geometry, release output exact-set을 단일 production 계약으로 강화했다.
- active audit authority를 `docs/audit/audit_report_25.md` HOLD로 전환하고 first final-audit remediation의 broad-green 주장을 partial historical evidence로 분류했다.
- report 27 계약에 따라 9종 causal isolation을 command/observer 생략이 없는 field-only active/control pair와 나머지 8개 attribution record equality로 강화했다.
- F9 debug panel이 visible rect의 mouse authority를 갖도록 정하고 Judge editor의 문자 Repeat와 일반 LLM request Repeat를 분리했다.
- CI action pin gate가 repository-root local composite action의 metadata를 cycle-safe 재귀 검사하도록 확장했다.
- entity spawn API를 checked/fallible allocation으로 전환하고 rejected transaction이 working state를 commit하지 않도록 강화했다.
- TUI text-edit Repeat와 Esc/Enter/F9/Q transition control-key의 Press-only 정책을 분리했다.
- report 29 계약에 따라 item ID가 canonical declared kind/class를 강제하도록 결정하고, public mutation API를 atomic `GameSession::submit`으로 한정했다.
- transition 입력을 key blocklist가 아닌 Release/queue-idle gesture lifecycle로, corresponding source를 metadata 문자열이 아닌 `ExpectedCommit` complete archive identity로 검증하도록 계약을 강화했다.

### Fixed

- 예측 가능한 save `.tmp`와 replay hard-link/symlink가 외부 파일을 truncate하거나 변경할 수 있던 경로를 fail-closed handle 검증과 원자 교체로 수정했다.
- Windows 실제 checkout에서 CRLF checksum manifest 때문에 R7/R8 checkpoint가 FAIL 2로 끝나던 문제를 수정했다.
- `RUSTSEC-2026-0253`을 제거하도록 전이 의존성 `lru`를 0.18.2로 갱신했다.
- 두 binary의 `--help`에서 오래된 v0.1.0/Phase 설명을 제거하고 현재 제품 설명으로 교체했다.
- `winx 0.36.4`의 `Apache-2.0 WITH LLVM-exception`을 version-scoped cargo-deny exception으로 기록해 cargo-deny 0.19.4 license gate를 복구했다.
- malformed save panic/모호한 entity 수용, forged replay 성공, injected registry corpse drift와 armor drop AC 누적을 수정했다.
- TUI quick-save ambient path, dead inventory affordance, 전역 Esc quit, theme/mouse 미연결과 terminal cleanup short-circuit를 수정했다.
- Windows bundle의 legacy include, metadata/record 불일치, zero-size, duplicate/wrong checksum fail-open 경로를 수정했다.
- report 29가 재현한 TUI 동등 transition, archive raw component/type/extraction, complete-source substitution과 document-wide current-authority false-green을 시정 대상으로 등록했다.
- transition gesture를 합성 Release 비신뢰·500ms quiet+2 idle gate로 구현하고 Load/Inventory/MorePrompt/selection/LLM/GameOver/F9와 actual ConPTY repeated-byte 회귀를 추가했다.
- ZIP/TAR 공통 raw name/type/prefix validator, safe temporary extraction과 `ExpectedCommit` 독립 `git archive` byte identity를 양 release verifier에 연결했다.
- known item ID-kind mismatch와 empty/multi-scalar glyph를 registry에서 거부하고 projectile/monster mutating system을 crate 내부 transaction primitive로 축소했다.
- report 29 successor SHA `a91a9c7`의 Actions `32706869079`에서 Ubuntu/Windows 각 19 success step, actual platform bundle, cargo-audit/deny와 lockfile 불변을 clean same-SHA로 검증했다.
- report 30 계약에 따라 designs/compatibility/remediation/roadmap을 포함한 active authority gate와 submit-only default Rust visibility 시정을 시작했다.
- designs/compatibility/remediation/roadmap header를 report 30 lifecycle로 복구하고 모든 active section에 exact-one/predecessor mutation gate를 적용했다.
- default runtime의 mutating World/system surface를 crate-private로 축소하고 C010 direct-death fixture를 opt-in `testing` feature로 격리했으며 external compile pass/fail 회귀를 추가했다.
- report 30 successor SHA `ed02dbf`의 Actions `32733235414`에서 Ubuntu/Windows 각 19 success step, actual platform bundle, cargo-audit/deny와 lockfile 불변을 clean same-SHA로 검증했다.
- report 31이 재현한 implementation summary 1·10·11절 lifecycle 불일치를 시정 대상으로 등록하고, predecessor current 표현과 완료된 predecessor 구현·CI 재개방을 report 번호 기반 generic negative gate로 차단하도록 계약을 강화했다.
- report 31 successor SHA `8c042d48`의 Actions `32741917348`에서 Ubuntu/Windows 각 19 success step, actual platform bundle, cargo-audit/deny와 lockfile 불변을 clean same-SHA로 검증했다.
- Report 32에서 Report 31 lifecycle finding과 FIN-F012를 독립 종결하고, current HEAD 날짜가 modification period를 넘긴 R32-DBG-F001/FIN-F015를 새 HOLD로 등록했다.
- release modification evidence를 `2026-08-25`까지 확장하고 literal self-check를 actual HEAD candidate-date containment regression으로 교체하는 계약을 ADR-0042로 동결했다.
- inverse inventory owner/index, actor HP/alive와 armor overflow malformed save가 수용되거나 panic하던 경계를 typed `InvalidSave`로 닫고, writer가 self-unloadable 16 MiB 초과 save를 게시하지 않도록 수정했다.
- replay `path`/`./path`/Windows case/file-identity alias, TUI blocking-state 입력 우회와 late LLM response 오표시, 최소 화면 prompt clipping과 표시 밖 mouse command를 수정했다.
- Linux/Windows release verifier가 checksum에 없는 extra file/directory/link/reparse output을 허용하던 문제를 actual top-level exact-set 검증으로 수정했다.
- Linux에서 O_PATH 기반 `cap_std::Dir`를 직접 fsync해 atomic save가 EBADF로 실패하던 문제를 capability 아래 `.`의 syncable directory descriptor 재open으로 수정했다.
- report 26의 malformed scalar/ItemData, Win32 trailing-name alias, modal mouse·hidden Inspect CTA, causal producer-removal, release root/hardlink와 candidate-date 경계를 fail-closed 회귀로 수정했다.
- report 26 Linux verifier의 `tar | grep -q` SIGPIPE false-green을 전체 listing 선캡처로 수정하고 최종 SHA `1e84a94`/Actions `32660514315` 계보를 복구했다.
- report 27의 allocator exhaustion, registry level/charge shape, 비가역 custom armor를 load/import 전에 typed reject하고 Wear/Drop AC를 base-derived 가역 계산으로 수정했다.
- source archive의 dot/parent/absolute/backslash alias와 불가능한 Gregorian candidate/period 날짜가 양 OS verifier를 우회하던 경계를 canonical component/strict calendar 검사로 닫았다.
- report 27 시정 SHA `ea7822a5`/Actions `32683076204`에서 437 tests, R7/R8, actual 양 OS bundle, cargo-audit/deny와 lockfile 불변을 clean same-SHA로 검증했다.
- report 28의 allocator headroom, hp 0 custom monster, armor Wear→Throw derived AC와 F9 실제 경로를 fail-closed 회귀로 수정했다.
- archive component의 Windows case/trailing/reserved/collision alias와 Linux year 0000 calendar parity를 양 verifier에서 거부하도록 수정했다.
- report 28 시정 SHA `9725c378`/Actions `32694375654`에서 전체 tests, R7/R8, actual 양 OS bundle, cargo-audit/deny와 lockfile 불변을 clean same-SHA로 검증했다.

### 2026-07-20 기준 누적 내역

#### Added

- `AI_IMPLEMENTATION_DOC_STANDARD.md`에 맞춘 v0.3.0 리팩터링 구현 계획을 `spec.md`, `IMPLEMENTATION_SUMMARY.md`, `GAP_CLOSURE_ROADMAP.md`, `audit_roadmap.md`에 작성했다.
- build reproducibility, private state transaction, runtime content registry, accepted-turn 1000 검증, workspace 경계, local LLM transport/revision gate, provenance/compatibility의 R0~R8 Task와 종료 게이트를 정의했다.
- `PROVENANCE.md`와 `docs/compatibility/README.md`를 추가해 NetHack 3.6.7 공식 source checksum, 자산 상태, runtime 포함 차단 조건, NH367-C001..C010 record schema를 정의했다.
- `DOCUMENTATION_AUDIT_REPORT.md`를 추가해 AI 구현 문서 표준 12항목과 R0 자동 검증의 PASS 증거를 기록했다.
- ADR-0021~ADR-0027을 추가해 제품 범위, toolchain, state, content, workspace, LLM 권한, provenance 결정을 동결했다.
- 성장한 계획 문서 원문을 `.archive/*_archive_260715.md`에 immutable snapshot으로 보존했다.
- R1을 위해 `rust-toolchain.toml`, `deny.toml`, Linux/Windows CI workflow, build contract test를 추가했다.
- R2-1의 첫 세로 슬라이스로 `GameSession` 읽기 API(`seed`, `turn`, `run_state`, `event_log`)와 접근자 회귀 테스트를 추가했다.
- `tests/support/session_builder.rs`를 추가해 UI 상태 전환 테스트가 세션 필드 직접 대입 없이 fixture를 구성하도록 했다.
- `WorldInvariantError` 6종, `InvariantReport`, `tests/world_invariants.rs`를 추가해 현재 level/player/inventory 소유 관계를 명시적으로 검증하기 시작했다.
- `GameWorld`의 status·score·식별·사망원인 상태를 crate 외부 비공개로 전환하고 `Status` 및 score accessor로 테스트 fixture를 구성하도록 했다.
- `GameWorld::player_id()`를 추가하고 player identity 필드를 crate 외부 비공개로 전환했다.
- `TurnTransaction` working-copy 경로를 추가해 submit이 invariant 검증을 통과할 때만 world/turn/RNG/event log를 commit하도록 전환했다.
- `GameSession.world`와 `GameWorld.levels/entities/inventory`를 crate 외부 비공개로 전환하고, 읽기 accessor 및 저장 기반 `SessionBuilder` fixture로 integration test 경계를 정리했다.
- embedded TOML `ContentRegistry`와 `ContentError` 6종을 추가하고, item/monster factory와 main:1/main:2 map·초기 배치를 registry runtime으로 전환했다.
- `audit_report_1.md`를 추가하고, R1/R2 local PASS와 R3 bootstrap `ContentError` 경계가 아직 Hold라는 현재 상태를 활성 문서에 동기화했다.
- `GameSession`/`GameWorld`의 fallible content bootstrap과 registry injection을 추가하고, TUI/headless startup이 `ContentError`를 사용자 오류로 반환하도록 전환했다.
- R4 accepted-turn runner(`wait-v1`, `survival-v1`, `replay-file`), success/failure JSON report, replay trace 및 runtime-root path guard를 추가했다.
- 세 필수 seed의 1000 accepted-turn·3회 hash 안정성 테스트와 survival 기반 release candidate gate를 추가했다.
- R6-1 loopback OpenAI-compatible narrative transport, strict config/JSON 경계, 전용 worker 1개와 capacity 16 bounded channel, timeout/fallback 회귀 테스트를 추가했다.
- R6-2 decision payload 계약, opaque request correlation, strict action wire parser, current revision/ActionSpace gate와 submit 직전 stale 재검증을 추가했다.
- R6-3 strict soft-adjudication payload, `Neutral / LLM_UNAVAILABLE` fallback, presentation-only TUI 표시·dismiss와 250ms bounded worker shutdown을 추가했다.
- R6 통합으로 `LocalLlmService`, G/A/J CTA·Judge modal·LLM 상태 badge, Y 승인/N dismiss/R retry, 동일 종류 outstanding·250ms cooldown 및 표시 응답 oldest-drop queue를 실제 TUI loop에 연결했다.
- 표시된 LLM footer CTA가 동일한 keyboard/mouse candidate를 사용하도록 연결하고 decision metadata를 transport와 TUI 경계에서 이중 검증했다.
- TUI 접근성 수동 실행을 위한 `--high-contrast`, `--reduced-motion` 플래그와 60x24 최소 terminal 계약을 추가했다.
- R6 재감사를 위해 versioned `LlmRequestInput`/`LlmObservationView`, request·response schema mismatch gate와 synchronous payload bound를 추가했다.
- `scripts/r6_loopback_fixture.py`, `scripts/r6_pty_matrix.sh`, `scripts/r6_pending_exit_smoke.sh`를 추가해 success/timeout/stale/down과 pending-exit terminal 복원을 재현 가능하게 했다.

#### Changed

- `audit_report_20.md`의 `IMP-F016`/`DBG-F008` 후속 시정으로 구현 요약 최상단, `G-LICENSE-001`, R8 전체 테스트 표현을 실제 evidence와 정렬하고 section/row별 positive·negative 문서 회귀 gate를 추가했다.
- `audit_report_19.md`의 `IMP-F016`/`XPF-F011` 시정으로 활성 README, 구현 요약, gap/audit roadmap, build guide, ADR와 문서 감사표를 commit `b9bd680200d82b20d7c9ba961a2758caa3d49e16` 및 Actions run `29886410221`의 same-SHA 양 OS success와 동기화했다. 기술 gate PASS와 문서 시정 재감사 HOLD를 분리해 기록한다.
- 사용자 결정에 따라 R7을 `PASS WITH KNOWN RISKS`로 종결하고, PROV-0004/NH367 actual approval와 SC-LICENSE-01을 R8 실제 런칭 전 필수 검토사항으로 이관했다.
- 프로젝트 소유자가 AIHack을 NetHack 3.6.7 원본 소스의 AI-assisted semantic rewrite 파생물로 분류함에 따라 workspace 전체를 NGPL 0.3.0으로 동기화하고 공식 `LICENSE`, 파생·변경 `NOTICE`, complete corresponding source 배포 계약을 추가했다. crates.io publish는 계속 비활성화했다.
- `audit_report_16.md` HOLD 시정으로 project-owner 직접 결정 record `AIHACK-OWNER-2026-07-20-NGPL-01`, `MODIFICATIONS.md`, commit-expanded `RELEASE-METADATA`, `SHA256SUMS`와 실제 source archive verifier를 추가했다. 배포되지 않는 Git history 의존은 제거했다.
- `audit_report_17.md`의 `DBG-F007` 시정으로 approval record를 output/source archive 필수 항목에 포함하고 metadata owner/modification ID와 실제 record ID 일치 검증 및 누락·불일치 negative fixture를 추가했다.
- `audit_report_18.md`의 `DBG-F007` 재지적에 따라 Linux/Windows metadata 검증을 단일 key·완전 값 비교로 강화하고 archive/output의 wrong, suffix, duplicate owner/modification fixture를 추가했다.
- GitHub Actions clean checkout에서 R7/R8 checkpoint가 runner별 도구 설치 여부에 좌우되지 않도록 `rg` 의존을 기본 `grep`으로 교체했다. Windows CRLF working tree 검증은 LF로 정규화하고 binary bundle에는 Git blob의 공식 `LICENSE` 바이트를 기록하며, checkout 속성도 LF로 고정했다.
- compatibility index의 NH367-C001..C010 provenance를 개별 record와 동일한 `Approved`로 동기화하고 1:1 회귀 테스트를 추가했다.
- R7 공식 source 대조에 따라 hunger projection을 NetHack 3.6.7 `newuhs` 경계(Fainting/Weak/Hungry/NotHungry/Satiated)로 정렬하고 C008 경계값 회귀 테스트를 추가했다. 기존 `Oversatiated` variant는 직렬화/API 호환을 위해 보존하되 새 projection에서는 생성하지 않는다.

- `audit_report_9.md` 재감사에서 IMP-F008과 R5 문서 시정 계보가 PASS되어 다음 구현 단계를 R6-1로 전환했다.
- `audit_report_8.md`의 IMP-F008을 시정해 R3-2~R4-2 완료 Task의 현재 파일 수를 실제 owner 목록과 맞추고, R1~R5 목록-수량 일치 회귀 검사를 추가했다.
- `audit_report_7.md`의 문서 재현성 HOLD를 시정해 root integration test에 `-p aihack`, 전체 범위 명령에 `--workspace`를 명시하고 R2~R4 책임 경로와 `/output/` ignore 정책을 현재 workspace에 맞췄다.
- R5에서 core/content/AI contract/LLM/runtime/TUI/headless를 workspace package로 분리하고, root package를 기존 테스트용 compatibility facade로 축소했다.
- TUI와 headless가 `GameClient` 경계를 통해 runtime을 사용하도록 전환하고 app package의 root `aihack-core` 직접 의존성을 제거했다.
- Linux/Windows build script가 전체 workspace를 검사·빌드하고 두 production binary를 artifact로 검증하도록 갱신했다.
- 내부 workspace path dependency에 현재 package version을 함께 명시해 cargo-deny wildcard 정책을 복구하고, 실행 가능한 R5 audit 명령을 contract test로 고정했다.
- `audit_report_6.md` 재감사에서 R5 workspace, R4 결정론 회귀, 공급망·문서 gate가 PASS되어 G-TEST-001/002와 G-ARCH-001을 닫았다.
- README와 BUILD_GUIDE의 현재 실행 명령을 TUI default member와 headless package selector 계약에 맞게 수정했다.
- `designs.md`를 local LLM CTA, 상태, timeout/stale/error, 접근성, core 무결성 계약 중심의 v0.3.0 target 문서로 재구성했다.
- 현재 구현과 v0.3.0 target을 분리하고, 과거 Phase 완료 기록은 archive와 기존 changelog 이력으로 이동했다.
- UI dependency를 RustSec 경고가 없는 ratatui 0.30/crossterm 0.29 단일 계열로 올리고 ADR-0028에 근거를 기록했다.
- build script를 locked command와 artifact fail-fast 계약으로 전환하고 TUI default-run을 `aihack`으로 고정했다.
- headless runner와 TUI가 세션 메타데이터·turn·상태·event log를 공개 field가 아니라 `GameSession` 읽기 API로 소비하도록 전환했다.
- `GameSession`의 meta/RNG/turn/run-state/event-log 저장 필드를 crate 외부 비공개로 전환했다.
- invariant 오류는 원본 session을 보존한 reject로 처리하고, AwaitingDirection의 실패 입력 후 Playing 복귀 동작은 유지했다.
- R6 PTY matrix에서 발견한 Enter runtime mapping, `.` Wait mapping, retry footer 우선순위와 Judge modal 잔상을 보정했다.
- Windows 병렬 테스트에서 해제된 ephemeral port가 재사용되던 경합을 transport/TUI 통합 테스트에서 제거하고, 연결 직후 종료하는 loopback fixture로 LLM `Unavailable` 분류를 결정론적으로 검증한다. 환경 잠금 poison은 후속 독립 테스트로 전파하지 않는다.
- `audit_report_10.md`의 IMP-F009/010 시정으로 public LLM error/command enum을 non-exhaustive 계약에 맞추고 TUI consumer에 wildcard 처리를 추가했다.

#### Security

- LLM은 loopback endpoint와 presentation-only 권한을 기본으로 하며, stale/invalid response와 자유 텍스트 state mutation을 차단하는 계획을 명시했다.
- local LLM endpoint의 scheme/credential/query/fragment와 resolve 결과를 검증하고, client 연결 주소를 loopback으로 고정했으며 redirect와 system proxy를 비활성화했다.
- 출처 상태가 `Approved`가 아닌 legacy 코드·데이터·문자열은 runtime 포함 및 배포를 금지하는 gate를 명시했다.

#### Verification

- R0 문서 gate는 PASS다.
- R1의 로컬 fmt, clippy, test, release build, cargo audit, cargo deny gate는 통과했다. Linux/Windows 원격 CI는 workflow push 후에만 PASS로 기록한다.
- R6-1의 `llm_transport` 12개와 `llm_narrative` 7개 계약 테스트 및 대상 crate clippy가 통과했다.
- R6-2의 `llm_revision_gate` 9개와 기존 decision/TUI 회귀 테스트가 통과했다. R6 전체 checkpoint는 R6-3 뒤에 판정한다.
- R6-3의 `llm_soft_adjudication` 5개와 worker shutdown·TUI 회귀 테스트가 통과했다.
- R6 통합과 시정의 `llm_transport` 22개, `llm_tui_integration` 10개 및 LLM response queue 단위 테스트가 통과했다. public/observation schema 0/2, action/payload bound와 TUI response rejection을 포함한다.
- 120x36/80x24/60x24/59x23 PTY에서 disabled, success fixture, timeout, stale, connection-refused 흐름을 수동 PASS했다. 실제 model provider smoke는 최종 통합에서 필요성이 확인될 때만 localhost 호환 adapter로 수행하는 비차단 고려 대상으로 분리했다.
- 저장소 보존 PTY matrix가 success/timeout/stale/down을 PASS했고 pending-exit smoke가 restore-before-worker-wait와 291ms 종료를 PASS했다. `audit_report_11.md`가 보고서 10의 시정을 Verified하고 R6 checkpoint를 PASS로 종결했다.
- R7 provenance inventory에 공식 NetHack 3.6.7 archive/`dat/license` checksum, 손상된 legacy NGPL 증거, runtime inclusion과 external-distribution fail-closed 경계를 기록하고 `provenance_manifest` 회귀 테스트를 추가했다.
- NH367-C001..C010 source locator record 10개와 실제 `GameSession` 호환 integration test 10개를 추가했다. engineering 구현은 완료됐지만 content/scenario provenance와 배포 라이선스는 owner/qualified approval 전까지 HOLD다.
- R7 approval checkpoint가 상태 문자열만으로 우회되지 않도록 승인 필드, runtime coverage, content SHA-256, scenario schema/function과 Blocked reference를 검증하고 negative fixture를 추가했다.
- NH367-C003과 C007 연결 테스트가 문서화한 combat HP/RNG 및 projectile item/charge/map/RNG 결과를 직접 검증하도록 보강했다.
- R7 asset provenance와 R8 root distribution license의 단계 책임을 분리해 checkpoint 순환 의존을 제거했다.
- R7 checkpoint가 inherited `AIHACK_R7_ROOT`로 다른 tree를 검사하지 못하도록 script-relative repository root로 고정했다.
- R7/R8 checkpoint portable-search 회귀와 Windows LF checkout 계약을 추가하고 양 checkpoint의 로컬 PASS를 확인했다.
- Windows provenance/release-gate fixture는 WSL alias가 아닌 설치된 Git Bash를 명시적으로 찾아 R7/R8 checkpoint를 실행하고, checkout CRLF를 LF fixture로 정규화한다.

## 2026-05-18

### Added

- 문서-구현 Gap Closure 계획 문서(`GAP_CLOSURE_ROADMAP.md`)를 작성하여 spec.md 8.2/8.3, designs.md와 실제 코드 간의 25개 미구현 항목을 식별하고 Phase 16~20 구현 로드맵을 수립했다.
- Phase 16 RunState & CommandIntent 계약 정렬을 완료하여 Title, CharacterCreation, AwaitingDirection, AwaitingInventorySelection, MorePrompt, GameOver { cause, final_score } 상태를 추가하고, AcknowledgeMore 명령과 DirectionalAction, InventoryAction 타입을 추가했다.
- Phase 16 GameEvent::Message와 MessagePriority를 추가하여 TUI 메시지 로그의 중요도 표시 계약을 구현했다.
- Phase 16 GameWorld.last_death_cause를 추가하여 사망 원인 기록과 GameOver 상태 생성의 정합성을 확보했다.
- Phase 17 Game Flow Screens를 구현하여 Title, Character Creation, Game Over 화면을 TUI에 추가했다.
- Phase 17 `render_panels.rs`에 title_lines, character_creation_lines, game_over_lines, awaiting_direction_lines, awaiting_inventory_lines, more_prompt_lines 함수를 추가했다.
- Phase 17 `UiCommandCandidate::NewRun`을 추가하여 Game Over 화면에서 새 게임 시작을 지원했다.
- Phase 17 TUI 키 입력을 RunState별로 분기 처리하여 각 화면에 맞는 입력 매핑을 구현했다.
- Phase 17 `tests/ui_screens.rs`를 추가하여 Title/CharacterCreation/GameOver/ MorePrompt/AwaitingDirection 상태 전환과 입력 처리를 검증했다.
- Phase 18 F9 Debug Observation 토글을 구현하여 F9 키 입력 시 Observation 데이터 패널을 표시/숨김한다.
- Phase 18 `render_panels::debug_observation_lines()`를 추가하여 schema_version, seed, turn, run_state, player 상태, visible tile/entity 수, inventory 수, action_space 수, last_events, legal_actions를 표시한다.
- Phase 18 `TuiApp.debug_observation_visible` 상태를 추가하여 UI-only 토글 기능을 구현했다.
- Phase 18 `tests/ui_debug.rs`를 추가하여 debug observation lines 생성, 필수 항목 포함, hash 무영향을 검증했다.
- Phase 19 Auto-Label Priority System을 구현하여 hostile adjacent, low HP warning, stairs, unidentified item, passive monster 라벨을 자동 수집하고 우선순위별로 최대 3개 표시한다.
- Phase 19 `src/ui/tui/labels.rs`를 추가하여 LabelKind, AutoLabel, collect_auto_labels, filter_expired_labels를 구현했다.
- Phase 19 `MapWidget`에 라벨 오버레이 렌더링을 추가하여 맵 위에 자동 라벨 텍스트를 표시한다.
- Phase 19 `TuiApp`에 `active_labels` 상태를 추가하고, 턴 진행 시 새 라벨을 수집하도록 구현했다.
- Phase 19 `UiEffectKind::NewEntityLabel`을 추가하여 자동 라벨 관련 UI effect를 확장했다.
- Phase 19 `tests/ui_labels.rs`를 추가하여 라벨 수집, 우선순위 정렬, 최대 3개 제한, 만료 필터링을 검증했다.
- Phase 20 `src/domain/status.rs`를 생성하여 Status, HungerState를 구현하고 GameWorld에 `status()`/`set_status()`/`hunger_state()` 메서드를 추가했다.
- Phase 20 `src/data/items.toml`, `monsters.toml`, `levels/main_1.toml`을 생성하여 외부 데이터 파일 구조를 도입했다.
- Phase 20 `src/data/mod.rs`를 생성하여 TOML 파싱 로더(`load_items`, `load_monsters`, `load_level`)를 구현했다.
- Phase 20 `Cargo.toml`에 `toml` crate 의존성을 추가했다.
- Phase 20 `tests/data_loading.rs`를 추가하여 TOML 파일 로딩, Status 생성, HungerState 계산을 검증했다.

### Changed

- `RunState`를 spec.md 8.2 계약과 일치시켜 6개 변이체를 추가하고, `submit()`을 상태별 분기 처리하도록 재구성했다.
- `GameSession::new()`를 Title 상태로 시작하되, 기존 테스트 호환성을 위해 `new_for_playing()`를 추가했다.
- headless runner와 release candidate 테스트의 기준 hash를 Phase 16 변경사항에 맞게 갱신했다.
- Phase 15 v0.2 Accessibility and UX Polish를 완료하여 hover read-only inspect, inspect-panel inventory click, priority message, command hint, reduced motion/high contrast presentation tests를 추가했다.
- Phase 14 Release Candidate Hardening을 완료하여 multi-seed RC baseline smoke와 release gate triage를 추가했다.

### Changed

- TUI runtime이 `hovered_pos`, `focused_panel`, `UiTheme` selection을 presentation-only 상태로 유지하면서 mixed-input UX를 확장하도록 정렬했다.
- release candidate 문서/체크리스트를 현재 구현과 정렬하고 known debt를 blocker/non-blocking/deferred로 분류했다.


## 2026-05-17

### Added

- Phase 13 LLM Decision Support 구현을 완료하여 suggestion envelope, validator-gated execution, decision support smoke tests를 추가했다.

### Changed

- decision support를 persistence truth와 분리하고 fallback/disabled policy를 고정했다.


## 2026-05-17

### Added

- Phase 12 LLM Narrative 구현을 완료하여 provider-agnostic narrative adapter, timeout/fallback policy, narrative consumer smoke tests를 추가했다.

### Changed

- narrative output을 presentation-only artifact로 고정하고 core hash/save/load/replay와 분리했다.


## 2026-05-17

### Added

- Phase 11 AI API Freeze 구현을 완료하여 `ActionIntent`, canonical `Observation` DTO, `ActionSpace`, AI schema compatibility tests를 추가했다.

### Changed

- `Observation`을 AI-facing contract로 고정하고 `legal_actions`는 compatibility alias로 유지했다. save/load와 TUI가 same AI schema를 소비하도록 정렬했다.


## 2026-05-17

### Added

- Phase 10 TUI Adapter 구현을 완료하여 `src/ui/tui/*` runtime shell, layout/input/effect modules, layout/mouse/effect/smoke tests를 추가했다.

### Changed

- `src/main.rs`를 ASCII TUI adapter 진입점으로 전환했다. small-terminal 환경에서는 fallback 메시지를 렌더하고 clean exit 하도록 했다.


## 2026-05-17

### Added

- Phase 9 Save Load Replay 구현을 완료하여 `SaveDataV1`, `RngStateV1`, replay JSONL, `--save/--load/--replay-out` CLI를 추가했다.
- `tests/save_load.rs`와 `tests/replay.rs`를 추가하여 save/load hash equality, continuation equality, replay JSONL schema를 검증했다.

### Changed

- snapshot 기반 persistent state를 explicit save schema로 고정했다. Phase 9 기준 `seed=42 turns=100` final hash는 `4c77dafb19dd2226`, `seed=43 turns=100` final hash는 `f8324eacbce50087`이다.


## 2026-05-16

### Added

- Phase 8 Legacy Rule Absorption 구현을 완료하여 20개 golden scenario(P8-G01~P8-G20)와 kick/drop/wear/pray, identify/teleport, hunger/luck/score/meta state를 추가했다.

### Changed

- snapshot hash 입력에 nutrition/luck/prayer cooldown/paralysis/gold/kill_count/identified item state를 포함했다. Phase 8 기준 `seed=42 turns=100` final hash는 `4c77dafb19dd2226`, `seed=43 turns=100` final hash는 `f8324eacbce50087`이다.


## 2026-05-16

### Added

- Phase 7 NetHack Interaction Set 1 구현을 완료하여 `Search`, hidden door/trap reveal, `Throw`, `Zap`, `Read` 상호작용을 추가했다.
- `tests/traps.rs`와 `tests/projectiles.rs`를 추가하여 trap/search/reveal, throw/zap/charge/wall stop golden scenario를 검증했다.

### Changed

- starting inventory를 wand/scroll/rock까지 확장하고 hidden tile/charge/item location을 snapshot hash 입력에 포함했다. Phase 7 기준 `seed=42 turns=100` final hash는 `5aecd83cf284cb25`, `seed=43 turns=100` final hash는 `5f5d5b89faa9a834`이다.


## 2026-05-16

### Added

- Phase 6 Monster AI 구현을 완료하여 `MonsterAiKind`, current-level hostile monster turn loop, goblin chase, jackal wander, floating eye stationary policy를 추가했다.
- `tests/monster_ai.rs`를 추가하여 turn gate, actor order, chase/wander/stationary, off-level freeze, player death stop을 검증했다.

### Changed

- `GameEvent::EntityMoved`를 `entity` id 포함 형태로 확장하고 player/monster movement event shape를 통일했다.
- headless deterministic baseline을 monster phase 포함 기준으로 갱신했다. Phase 6 기준 `seed=42 turns=100` final hash는 `2fb549b5d2e1e67f`이고 `seed=43 turns=100` final hash는 `ec98b802759e109c`이다.

## 2026-04-28

### Added

- Phase 5 Levels and Stairs 구현을 완료하여 fixed `main:1/main:2` level registry, `Descend`, `Ascend`, `LevelChanged` event를 추가했다.
- actor/item 위치를 `EntityLocation::OnMap { level, pos }`로 확장하고 `tests/levels.rs`, `tests/stairs.rs`를 추가했다.

### Changed

- `GameWorld`를 단일 map에서 `levels + current_level + EntityStore + Inventory` 구조로 전환했다.
- Snapshot hash 입력에 current level, deterministic level map state, level-aware actor/item location을 포함했다. Phase 5 기준 `seed=42 turns=100` final hash는 `88886c28698a1730`이다.

### Added

- Phase 4 Items and Inventory 구현을 완료하여 item entity, stable inventory letter, pickup, show inventory, dagger wield, healing potion quaff를 추가했다.
- `ItemPickedUp`, `ItemEquipped`, `ItemConsumed`, `EntityHealed` event와 `Observation.inventory`를 추가했다.
- `tests/items.rs`, `tests/inventory.rs`로 item fixture, pickup, wield, quaff, consumed tombstone, serde/snapshot roundtrip을 검증했다.

### Changed

- `Entity`를 `EntityPayload::Actor | EntityPayload::Item` 구조로 리팩터링했다.
- Snapshot hash 입력에 item location, assigned letter, inventory entries, equipped melee 상태를 포함했다. Phase 4 기준 `seed=42 turns=100` final hash는 `00ba578d933177f2`이다.


### Added

- Phase 3 Combat and Death 구현을 완료하여 `EntityStore`, player/monster entity, jackal/goblin/floating eye factory, bump attack, `AttackResolved`, `EntityDied`, player `RunState::GameOver`를 추가했다.
- `tests/combat.rs`와 `tests/death.rs`를 추가하여 stable `EntityId`, tombstone, hit/damage formula, monster death, dead monster movement, player death, snapshot hash 변경을 검증했다.

### Changed

- `GameWorld`를 map + `EntityStore` + `player_id` 구조로 확장하고 player position 원천을 player entity로 이전했다.
- Snapshot hash 입력에 entity id/kind/position/hp/alive 상태를 포함하도록 확장했다. Phase 3 기준 `seed=42 turns=100` final hash는 `8b20a23301eea977`이다.


### Added

- Phase 2 Map, Movement, Doors, Vision 구현을 완료하여 `GameMap`, `TileKind`, `DoorState`, `GameWorld`, `Pos/Direction`, movement/doors/vision systems, 최소 `Observation.visible_tiles`를 추가했다.
- 40x20 fixture map, player start `(5,5)`, radius 8 LOS, wall/closed-door blocker, open-door transparency, rejected command non-advance 검증을 추가했다.

### Changed

- Snapshot hash 입력에 `player_pos`, map size, map tile state를 포함하도록 확장했다. Phase 2 기준 `seed=42 turns=100` final hash는 `1aad6f4049778b0e`이다.

### Added

- Phase 1 Headless Core 구현을 완료하여 루트 `Cargo.toml`, `src/main.rs`, `src/bin/aihack-headless.rs`, `src/lib.rs`, `src/core/*` 최소 런타임을 추가했다.
- `GameRng`, `GameSession::new(seed)`, `CommandIntent::Wait`, `TurnOutcome`, stable FNV-1a snapshot hash를 추가했다.
- seed/turns 기반 `aihack-headless` runner를 추가하여 같은 seed와 turns의 final hash를 재현 가능하게 했다.
- Phase 1 검증 결과로 `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, seed 42/43 headless deterministic 검증을 통과했다.

### Added

- Added a modern TUI/UX refactoring plan grounded in Cogmind/Brogue/Ratatui references.
- Documented phased ASCII UI modernization: readability-first v0.1, mouse-accessible v0.2, presentation-only ASCII effects v0.3.
- Added UI-only contracts for `UiRuntimeConfig`, `UiInputEvent`, `UiCommandCandidate`, and `UiEffectEvent`.

### Changed

- Expanded TUI implementation and audit plans with layout, input mapping, effect projection, reduced-motion, and replay-hash verification criteria.


### Changed

- Moved the previous NetHack Rust port into `legacy_nethack_port_reference/`.
- Removed the `.gitignore` rule that ignored all Markdown documents.
- Reframed the root project as a Rust-native AIHack runtime rebuild.
- Added a new reference-grade root document set:
  - `README.md`
  - `spec.md`
  - `designs.md`
  - `IMPLEMENTATION_SUMMARY.md`
  - `DESIGN_DECISIONS.md`
  - `BUILD_GUIDE.md`
  - `audit_roadmap.md`
  - `CHANGELOG.md`
- Added `legacy_nethack_port_reference/REFERENCE_INDEX.md` to document how the old codebase should be used as a reference.

### Decision

The old codebase is preserved as a reference and test knowledge base. New implementation work must not directly import legacy source files. The new runtime will be built around `GameSession`, deterministic turns, typed `Observation`, and validated `ActionSpace`.

</details>
