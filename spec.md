# AIHack 제품 계약

R8/R9 [Audit 32](docs/audit/audit_report_32.md) · v0.3.0 [Audit 39](docs/audit/audit_report_39.md) 8e3e7eb Windows CONDITIONAL PASS · v0.4.0 UNVERIFIED · publication HOLD

[P0 · 2026-12-12](docs/V04_BASELINE.md) · [V04-P0~P10](IMPLEMENTATION_ROADMAP.md)

## V04 범위

2026-12-12 변경 기준은 [ADR-0044](DESIGN_DECISIONS.md)다. Desktop은 Tauri v2.13 / Rust / TypeScript / React / Vite / Canvas를 사용한다. Tauri Rust 백엔드는 aihack-runtime의 GameSession과 GameClient를 직접 사용하고 Classic과 같은 SessionAdapter의 명령·PublicView 계약을 따른다. 게임 로직·아이템·몬스터·월드·RNG·저장·리플레이의 유일한 구현은 공통 Rust 엔진이다. WebView에는 공개된 데이터와 선택지만 전달한다. [P7 명령 및 슬롯 경계](docs/V04_P7_SESSION.md)를 따른다. 복원 질문은 행동 설명과 무턴 취소를 제공한다. 거절로 질문이 닫히면 턴과 RNG는 유지하고 선택 리비전을 갱신한다. [P8 플레이 화면](docs/V04_P8_DESKTOP.md)은 Rust가 제공한 생성 조건과 선택만 사용하고, 동일 이름의 내용물도 해당 행의 takeActionId로 실행한다. Desktop의 슬롯 조회와 쓰기 승인을 분리한다. 일시적인 잠금은 승인 버전을 바꾸지 않으며 WebView 재로딩은 충돌 보호를 해제하지 않는다. 새 게임을 시작할 때 Desktop에서 사용 가능한 저장 슬롯이 없으면 진행 손실을 안내하고 취소·기존 저장 선택·저장 없이 시작을 구분한다. [P9 저장 교환](docs/V04_P9_EXCHANGE.md)은 양방향으로 같은 행동을 이어가면 승인·거절과 저장 결과 및 다음 난수 결과가 단일 실행과 같아야 한다. 공개 이력의 명백한 탐험·시야 모순은 로드 전에 거절한다. 외부 편집 이력의 진위는 보장하지 않는다.

[게임플레이 감사 60 시정 기준](docs/audit/audit_report_60_remediation.md)에 따라 두 UI가 공개된 이동 사유·기도 상태·발밑 선택·당시 물품 기록을 공유한다.

[GP-1](docs/gameplay/GP-1.md)에서 방향 후보와 차단 사유는 현재 공개 정보로 판정한다. 과적이어도 공격 후보는 유지하며 막힌 모서리·열린 소코반 구덩이를 구별한다. 보지 못한 교환 상대의 종류는 기록으로 공개하지 않는다. 지도 이동·대기로 시작한 키만 같은 조작 상태에서 반복한다. Desktop에서 지도가 숨겨져 있으면 방향·대기 키의 첫 누름과 반복 모두 게임 명령을 제출하지 않는다. 검색 종료는 입력값을 유지한 채 지도에 초점을 복구한다.

[GP-2](docs/gameplay/GP-2.md)에서 물품 이력은 행동 당시의 공개 이름·문자와 실제 처리 수량을 사용한다. 교체 장착은 양쪽을, 변환은 결과를 구분한다. 이전 기록을 현재 소지 문자로 해석하지 않는다. 침지로 묶음 속성이 바뀌면 대상 묶음 전체와 소비한 재료 한 개를 구분한다. 한 개 분리·변환은 한 개로 표시한다. 도구 설명은 행동에 속한 공개 결과 메시지에만 붙인다.

[GP-3](docs/gameplay/GP-3.md)에서 필수 선택이 끝날 때까지 명령을 제출하지 않는다. 같은 공개 후보의 문자·행·클릭은 같은 대상과 방향을 가리킨다. 지정 감정과 소원 후보가 있으면 해당 물건의 일반 읽기·발사 진입도 명시 선택으로 연결한다. 로컬 취소는 턴과 요청을 소비하지 않는다. 세션·리비전이 바뀌면 이전 후보는 무효다. 저장된 엔진 질문의 취소는 기존 응답 계약을 따른다. 일반 플레이 중 현재 칸 클릭은 대기 1회다. 도구 방향 질문의 현재 위치 선택은 점만 허용한다. [GP-4](docs/gameplay/GP-4.md)에서 바닥 용기 선택과 내용물에 발밑 순번 및 공개 속성을 표시하고, 묶음 회수 수량을 구분한다. 용량 후보는 직접 보이는 내용물 기준으로 제한하며 전체 수납 가능 여부는 실행할 때 판정한다.


[감사 61 시정](docs/audit/audit_report_61_remediation.md)에서 감정된 강화 수치(+0 포함)·잔량과 공개 부식을 선택 전에 구분한다. 구매 기록은 실제 획득량과 결과 문자·공개 이름을 쓴다. 과적 중에도 기도 위험과 명령 대기를 알리고 기도 직후 운의 변화를 기록한다. [GP-5](docs/gameplay/GP-5.md)에서 기도 결과는 동시 상태 만료보다 우선해 보존하며 Desktop 기본 메시지에도 바로 보인다. 상태 목록에 초점이 있는 동안 탐색 키는 이동이나 대기 명령을 제출하지 않는다. 장비로 효과가 지속되면 해제됐다고 알리지 않는다. 마비·위급 HP·독·허기와 시간제 효과를 공개 정보에 따라 우선 표시한다.

배포 대상은 Windows 11 x64 일반 사용자용 Classic과 Desktop이다. 플랫폼을 추가할 때도 지원을 명시한 일반 소비자 환경에서 컴파일·실행·게임 진행·저장과 배포물 검증에 집중한다. 특수한 OS 구성이나 외부 런타임 손상·재설치를 매 릴리즈의 필수 조건으로 삼지 않는다. Linux는 기존 호환성 검사로 유지하고 macOS는 현재 배포 대상에서 제외한다.

[P10 패키지](docs/V04_P10_RELEASE.md)는 정식 후보와 미커밋 미리보기를 구분하고 사용자 ZIP마다 제품 EXE 하나와 고지를 제공한다. Classic 단일 EXE와 Headless의 독립 빌드·실행을 유지한다. Windows x64 Desktop은 WebView2가 있는 환경에서 앱 EXE 하나로 실행하는 것을 목표로 한다. 런타임 부재·초기화 실패는 네이티브 안내 후 안전 종료한다. [독립 빌드와 배포 조건](BUILD_GUIDE.md)을 만족하기 전에는 단독 실행을 보장하지 않는다.

현재 Cargo 0.3.0의 Rust TUI·Headless와 고유 캠페인을 유지한다. [캠페인](docs/campaign_spec.md)의 최신 보정, 아래 기존 §8~10의 턴·타입·공식, §13~14의 호환·저장 원칙과 §16 보안 경계를 승계한다. 예전 단계별 수치·출시 일정은 적용하지 않는다. Unix 0600과 Windows parent directory DACL의 차이를 보존한다.

v0.4.0 목표는 문자키·화살표·패드, 읽을 수 있는 지형과 관측 기억, 실제 명령·아이템 효과와 자연 진행, 단일 EXE Classic과 확장 Desktop의 같은 행동·양방향 저장, 재현 가능한 배포다. 두 제품 모두 Rust가 규칙과 공개 정보를 소유한다. [화면](designs.md) · [공통 계약](DESIGN_DECISIONS.md) · [행동 비교](docs/V04_BEHAVIOR.md) · [검증](audit_roadmap.md).

완료하려면 P1~10의 경로별 결과, 자연 승천, 비공개 정보 차단, 같은 빌드에서 교차 복구 후 연속성, 대응 소스와 번들 검증이 필요하다. 전체 원작 복제·신규 타일셋·자동 업데이트·설치기는 제외한다. Classic은 배포명이며 구형 모드와 독립이다.

P2에서는 생성 화면 Enter와 확인 클릭으로 기본 기사 캠페인을 시작한다. 0 또는 Legacy 선택은 구형 2층 전용이다. 기존 엔진 명령, 시드별 맵 연결, 월드 해시와 저장 형식은 유지한다. 지형 구분은 Rust의 표시용 파생 정보로 구현한다.

P3에서는 지형·각인·제단의 마지막 공개 상태를 층별로 기억한다. 현재 보이지 않는 개체는 감각으로 감지된 경우만 표시한다. 엔진 원본 이벤트와 재생을 유지하고 화면·기록·AI 요약에는 인식 가능한 결과를 제공한다. 기존 V1/V3/V4 읽기를 유지한다.

행동 전 방향 후보는 공개 관측에 따른 시도이며 최종 승인과 구분한다. 투척 착지 좌표는 착지 시점의 직접 관측이 있는 경우만 공개한다. 원본 이벤트는 재생용으로 유지한다. 수정된 외부 저장의 과거 공개 이력은 인증되지 않는다. [저장 신뢰 및 호환성](DESIGN_DECISIONS.md)을 따른다.

P4에서 Classic은 전체 공개 명령 후보를 사용한다. UI 선택 경로는 AI용 64개 제한과 독립이며 동일한 명령은 키·메뉴·마우스 경로에서 같은 월드·턴 결과를 내야 한다. [선택 계약](designs.md)에 따라 미제공·거절·취소와 턴을 소비하는 실패를 구분한다.

P5는 종류별 발견과 개체별 BUC·강화·사용 잔량 지식을 구분한다. 확인한 일반과 +0, 장비 위치, 부식, 수량, 미결제 가격을 공통 Rust 관측으로 제공한다. 변하지 않는 부적으로 변신 자체가 차단되면 소모만으로 종류를 새로 공개하지 않는다. 회복이 발동해도 최대 HP에서 순증이 0인 경우는 기존 자동 발견 규칙을 유지한다. 기존 시작 장비·착용·완드 종류 식별 계약은 [캠페인](docs/campaign_spec.md)의 Stage 7.6~7.7을 따른다. 개별 상태·원점포 채무와 RNG는 저장 복원 후에도 일치해야 한다. 장착 저주는 묶음의 일부 투척·판매에도 적용한다. 구매 시도 목록은 공개된 정보만 사용하며 실제 병합은 제출 시 확인한다.

**Assumption** Windows x64 우선, 기존 Linux Rust 검증 유지, ASCII 기본, 원작 키 프리셋 보류, P10 후보 준비 시 버전 일괄 전환. 추가 Desktop OS와 공개 API·비가역 형식 변경은 미확정이다.

<!-- V03-HISTORY -->

<details>
<summary>이전 원문 · 당시 상태와 계획은 작성 시점에 한정</summary>

# AIHack Master Spec v2

> Archive chain
> - Latest: `.archive/spec_archive_260715.md`
> - Previous: first archive
>
> 이 문서는 active 계약만 포함한다. Phase 1~20의 완료 이력과 과거 hash는 위 아카이브에 있다.

문서 상태: active implementation target
작성일: 2026-07-15
목표 버전: 0.3.0
현재 코드 기준: Cargo package 0.3.0, report 30 technical successor SHA `ed02dbff3911194e1c4aaaf9b989e5bd41c1b80a`의 [Actions `32733235414`](https://github.com/Yupkidangju/AIHack/actions/runs/32733235414) clean same-SHA Ubuntu/Windows actual bundle Verified.
Report 31 implementation-summary lifecycle finding과 FIN-F012는 successor `8c042d48df57621e23a9c2a3406cc6fa68bea0af`의 [Actions `32741917348`](https://github.com/Yupkidangju/AIHack/actions/runs/32741917348) 및 Report 32 독립 재감사에서 종결됐다.
현재 독립 감사 권위는 `docs/audit/audit_report_32.md`다. `MODIFICATIONS.md` 고지 기간(`2025-05-20..2026-12-06`)은 현 `HEAD` 및 `2026-12-06` candidate를 포괄하나, R32-DBG-F001/FIN-F015 후속 및 이후 미커밋 스테이지·시정 작업의 새 final same-SHA 양 OS evidence와 후속 독립 PASS 및 별도 게시 승인 전까지 PROGRAM/PUBLICATION HOLD를 유지한다.
기준 문서: `AI_IMPLEMENTATION_DOC_STANDARD.md`

## 1. 문서 운영 규칙

### Stage 7 (P13) 풀 엔드게임 및 시정 기준 (`P13`, `ADR-P13-01`~`ADR-P13-04`, 2026-11-28..2026-12-06)

`DESIGN_DECISIONS.md` (`ADR-P13-01`~`ADR-P13-04`) 및 `docs/campaign_spec.md` `## Stage 7 (P13)` ~ `## Stage 7.7 (Audit-38-Fix)` 계약을 따른다:
- **24층 브랜치 토폴로지 & 소코반 필수 퍼즐**: `Main 1..6`, `Mines 1..2`, `Sokoban 1..4`(`x = 42` 벽 장벽 + 구덩이 메우기 필수, 직접 도보 통과 차단, `ScrollLevelTeleport` 소코반 층 건너뛰기 차단), `Quest 1..3`(13직업 고유 유물), `Gehennom 1..4`(`AmuletAscension` 수호 + `Gehennom 1` 희귀 `WandWishing` + 28마법서/17완드 분기 순회 공급), `Planes 1..5`(원소 포탈 및 아스트랄 3고위 제단 진정한 승천).
- **13직업 고유 시작 소지품 & Turn-0 운반 한도 (`Stage 7.6`, `ADR-P13-03`)**: 공통 5슬롯을 폐지하고 13직업 고유 키트·stackable 수량화·`Priest` 성수·전 유효 `(Role, Race)` Turn-0 `carried_weight <= carrying_capacity` 및 미장착(`AC: 10`) 계약을 강제한다(레거시 `initial_world()` 불변).
- **상점별 채무 원장 · 결정론 스냅샷 · Audit 38 시정 (`Stage 7.5`/`7.7`, `ADR-P13-02`/`ADR-P13-04`)**: `WorldState::shop_debts: Vec<(LevelId, u32)>`로 상점 층별 외상 잔액을 추적하고, 소비(`Consumed`)/타 상점 드롭/`#dip` 제자리 변환 시 `unpaid`/`unpaid_level`을 정리하되 원산지 상점 채무는 유지하며, `container_take`의 미결제 스택 병합을 차단하고 `ScrollLevelTeleport` 상점 이탈 절도 검사를 적용한다. `EntitySnapshot::unpaid_level`·`GameSnapshot::{shop_debts, learned_spells}`를 스냅샷 해시에 포함한다(레거시 V1/R9 해시 불변).
- **아이템 종류 감정 분리 & TUI/저장 경계 (`ADR-P13-04`)**: `ItemKind::requires_kind_identification()`으로 외형 풀 84종 마법 품목(`WandMagicMissile`/`WandFire` 포함)과 비풀 일반 품목/고유 아티팩트를 구분하고 캠페인 시작 마법 소지품을 사전 식별한다(`SEC-F002`/`MAJ-03` 마스킹 및 BUC/인챈트 은닉 보존). `PlayerObservation.current_shop_debt`로 TUI `$` 메뉴에 현재 상점 결제액을 노출하며, `campaign.rs` Turn>0 `PotionGainLevel` 검증은 실제 소비(`Consumed`) 근거를 요구한다.
- **저장 스키마 `V4` 및 P12 `V3` 비파괴 업그레이드**: 현행 P13 24층 저장은 `SAVE_SCHEMA_VERSION_V4 = 4`를 기록하며, 미수정 P8–P12 8층 `V3`(`!Victory`) 세이브만 디스크 원본 수정 없이 메모리에서 `V4`로 업그레이드·검증한다.

### Stage 6 (P12) 마법 체계 심화 및 대규모 도감 기준 (`P12`, 2026-11-28)

`docs/CODER_HANDOFF_P7_TO_P13.md`의 Stage 6(`P12`, `ADR-P12-01`) 및 `ADR-P10-02` 6항에 따라 아래 시스템을 확장한다. 세부 계약은 `docs/campaign_spec.md` `## Stage 6 (P12)`, 의사결정은 `DESIGN_DECISIONS.md` `ADR-P12-01`, 실행 계획은 `tasks/plan.md`를 따른다:
- **하이브리드 `build.rs` 정적 카탈로그 + 매크로 단일 테이블**: `crates/aihack-content/build.rs`(표준 라이브러리 전용, `Cargo.lock` 불변)와 `define_item_kinds!`/`define_monster_kinds!` 매크로 단일 테이블로 130종 아이템·85종 몬스터를 관리하고 `unidentified_pool`·`damage_small`/`damage_large`·`hp_dice`를 런타임에서 소비한다.
- **마법서(`+`) 학습 · 기억 감퇴 · 실패율 · 7학파 28주문**: `ItemClass::Spellbook`, 7개 `SpellSchool` 28종 `SpellKind`, `SPELL_MEMORY_TURNS = 20_000`턴 기억 만료·재학습, `spell_failure_percent`(`Int`·주문 난이도·금속 갑옷/방패·`Spellcasting` 숙련도)를 구현한다.
- **18종 완드 · 소원 · 변이 · 12종 반지 · 6종 아뮬렛 · 5종 확장 저항**: `Resistances`(`REFLECTION`, `MAGIC_RESISTANCE`, `CONFLICT`, `TELEPORT_CONTROL`, `SEARCHING`), `WandEffect` 18종(`Polymorph`, `Death`, `Digging`, `Teleport`, `Cancellation`, `Wishing` 등)과 `CommandIntent::Wish { item, wish: WishChoice }`(`Copy` 유지), `AmuletLifeSaving`, `AmuletReflection`, `RingConflict` 등을 구현한다.
- **대규모 도감 130 아이템 · 85 몬스터**: 전 도감 스폰·관찰·TUI 렌더링·시체/전리품 스모크 테스트, 동적 TUI 마법/소원 메뉴, Headless 부적/주문 연동, `SaveV3`/레거시 V1 격리(`MAX_XP = 180`·`long_run.rs` R9 해시·`LlmObservationView < 32 KiB`·`ActionSpace <= 64` 보존)를 완료한다.

### Stage 4 (P10) 감사 보고서 35 시정 기준 (`P10-Audit-Fix`, 2026-11-27)

`docs/audit/audit_report_35.md` 및 `ADR-P10-02`에 따라 Stage 4.5 시정 계약을 적용한다. 세부 계약은 `docs/campaign_spec.md` `## Stage 4.5 (P10-Audit-Fix)`, 의사결정은 `DESIGN_DECISIONS.md` `ADR-P10-02`, 실행 계획은 `tasks/plan.md`를 따른다:
- **트랜잭션 & ActionSpace (`CRIT-01`~`03`)**: `!outcome.accepted` 시 전수 롤백(선검증 후변이), `playing_actions` 공간/생존 명령 우선순위 배치 + TUI `legal_actions` 전환(LLM 64개 상한 분리 유지), `TileKind::is_movement_passable()` 기반 근접 공격과 `Water`/`Lava` 추격 스폰 제외.
- **미식별 은닉 · `60x24` 생성 UI · 종족/행운/무결성 (`MAJ-01`~`06`)**: 미식별 외형 기반 색상(`color_for_appearance`), 컨테이너/Dip/상점 로그 은닉, `LlmObservationView` 미식별 `kind` 마스킹, Headless `SurvivalV1` 미식별 약물/반지 사용 억제(레거시 유지); `60x24` 비클리핑 13역할 UI·키 충돌 해소·동적 스탯; 유니콘 뿔 종족 보정, 행운 상한 `MAX_LUCK(13)` 통일, `monster_resistances`/`con_regen_reduction`/`spawn_weight` 연결 및 `P12` `build.rs`+데이터 디스패치 ADR 확정; `SaveV3` P10 필드 검증·치명 `Hole` 즉시 사망·대기 에너지 클램프·물/용암 정지/추락 피해.
- **이월 및 소결함 (`MIN-01`~`07`, `GAP-01`)**: `PutOn` 아뮬렛 포함, TUI 색상·`Apply`/아이템 `'V'` 메뉴, `Stormbringer` 시야선 및 상자 아티팩트 반발, 투척 보너스, `FloatingEye` 난이도 `5` 통일, Mines 1/2 스폰 좌표 분리, 8층 깊이(`P11`/`P13` 확장)·`MAX_XP=180`(`P12` 확장)·`SaveV2` 비호환 유지.

### Stage 4 (P10) 성향·종족·신앙·고유 아티팩트·13역할·숙련도(#enhance) (2026-11-27)

`docs/CODER_HANDOFF_P7_TO_P13.md`의 Stage 4(`P10`, `ADR-P10-01`)에 따라 아래 시스템을 확장한다. 세부 계약은 [campaign_spec.md](docs/campaign_spec.md) `## Stage 4 (P10)`, 의사결정은 `ADR-P10-01`, 실행 계획은 `tasks/plan.md`를 따른다:
- **3 성향 · 5 종족 · 13 역할**: `Alignment`(`Lawful`/`Neutral`/`Chaotic`), `Race`(`Human`/`Elf`/`Dwarf`/`Gnome`/`Orc` 능력치·HP/MP·내재 저항·암시), 13종 `Role`(`Knight`, `Scout`, `Mage`, `Cleric`, `Valkyrie`, `Wizard`, `Rogue`, `Priest`, `Samurai`, `Barbarian`, `Ranger`, `Monk`, `Archeologist`) 및 `role × race × alignment` 조합 검증을 구현한다.
- **신앙·제단 심화**: 제단별 성향(`GameLevel::altar_alignments`, `Main 3` 동정렬 / `Mines 2` 비정렬), `god_anger`/`prayer_timeout`, 비정렬 기도 신벌(`DeathCause::DivineWrath`), 비정렬 `#offer` 개종, 동정렬 헌납 분노 해소 및 아티팩트 하사, 비정렬 `#dip` 저주를 구현한다.
- **무기 5종 · 고유 아티팩트 6종 · `#invoke`**: `LongSword`, `Katana`, `BattleAxe`, `Quarterstaff`, `BroadSword` 추가 및 6종 고유 아티팩트(`excalibur`, `sunsword`, `magicbane`, `cleaver`, `stormbringer`, `sting`), 전역 1회 생성, `Lawful` 레벨 5+ 분수 `#dip` `Excalibur` 획득, 비정렬 아티팩트 반발(`DeathCause::ArtifactBlast`), `erosion_proof`, `CommandIntent::Invoke { item }` (`'V'`, 25턴 쿨다운)을 구현한다.
- **숙련도 & `#enhance`**: 8종 `SkillCategory` × 6단계 `SkillRank`(`0..=5`), 전투/시전 숙련도(`skill_practice`) 누적, 명중/피해/주문 스케일링, `CommandIntent::Enhance { skill }` (`'X'`) 및 TUI·Headless·LLM·SaveV3 통합 검증을 완성한다(레거시 V1/R9 해시 및 `LlmObservationView < 32 KiB`/`ActionSpace <= 64` 보존).

### Stage 3 (P9) 도구·컨테이너·#dip/#engrave·지형/함정 생태계 (2026-11-27)

`docs/CODER_HANDOFF_P7_TO_P13.md`의 Stage 3(`P9`, `ADR-P9-01`)에 따라 아래 시스템을 확장한다. 세부 계약은 [campaign_spec.md](docs/campaign_spec.md) `## Stage 3 (P9)`, 의사결정은 `ADR-P9-01`, 실행 계획은 `tasks/plan.md`를 따른다:
- **도구 클래스(`(`, `ItemClass::Tool`) & `#apply` (`CommandIntent::Apply`)**: `SkeletonKey`, `LockPick`, `PickAxe`, `DwarvishMattock`, `TinWhistle`, `OilLamp`, `Blindfold`, `UnicornHorn` 8종 도구 및 암흑방 시야(`OilLamp`), 눈가리개+텔레파시(`Blindfold`), 벽 굴착(`PickAxe`/`DwarvishMattock`), 상태/능력치 복구(`UnicornHorn`), 잠금/함정 해제(`SkeletonKey`/`LockPick`), 펫 호출(`TinWhistle`)을 지원한다.
- **컨테이너 & `#loot` (`CommandIntent::ContainerPut`, `ContainerTake`)**: `Sack`, `BagOfHolding`(BUC별 내용물 무게 배율 및 중첩 폭발 `DeathCause::Explosion`), `Chest`(잠금/함정 지원)와 양방향 저장 무결성(`EntityLocation::InContainer` ↔ `contained_items`), `AmuletAscension` 수납 차단을 구현한다.
- **`#dip` (`CommandIntent::Dip`) & 성수/연금술**: 제단 물 축복(`Blessed PotionWater`, 성수) 및 BUC 정화/저주, 분수·싱크·물 희석/세척·철강 장비 녹(`erosion: 0..=3`)·등불 소등, 물약 간 조합 연금술을 구현한다.
- **`#engrave` (`CommandIntent::Engrave`) & `Elbereth`**: 손가락(Dust)·무기/곡괭이(Engraved)·화염 지팡이(Burned) 바닥 각인과 혼란 시 오탈자, 공격/턴 경과 마모, `Minotaur` 제외 비이성 몬스터 회피(후퇴) AI를 연결한다.
- **지형 & 12종 함정 생태계**: `Fountain`, `DryFountain`, `Sink`, `Water`(부유/수영/익사 `DeathCause::Drowning`), `Lava`(부유/화염 저항/`DeathCause::Lava`), `#drink`(`CommandIntent::Drink`), 9종 신규 함정(`Teleport`, `SleepingGas`, `Rust`, `Polymorph`, `Hole`, `AntiMagic`, `FallingRock`, `Magic`, `Fire`), TUI(`a`/`C`/`v`/`E`/`g`)·Headless(`UnicornHorn` 활용)·LLM 직렬화 및 `SaveV3` 검증을 완성한다(레거시 V1/R9 해시 및 `LlmObservationView < 32 KiB`/`ActionSpace <= 64` 보존).

### Stage 2 (P8) 엔진 기반 업그레이드 (2026-11-27)

`docs/CODER_HANDOFF_P7_TO_P13.md`의 Stage 2(`P8`, `ADR-P8-01`)에 따라 대량 콘텐츠·규칙 확장을 수용할 수 있는 엔진 기반을 구축한다:
- **P8-A**: `items.toml`/`monsters.toml` 메타데이터 확장(`name`, `color`, `material`, `stackable`, `resistances`, `corpse_*`, `ai_flags`, `spawn_*`), `speed` 0..=36 확장, 다슬롯 방어구/아뮬렛/상태 물약/`Bat` 추가, TUI의 데이터 주도 메타데이터 소비 전환.
- **P8-B**: 10 장비 슬롯(`Melee`, `Shield`, `Helm`, `Body`, `Cloak`, `Gloves`, `Boots`, `LeftRing`, `RightRing`, `Amulet`) 및 통합 하강 AC, 에너지 버킷(`energy`, 임계값 12) 턴 스케줄러, 6대 능력치(`Str`/`Dex`/`Con`/`Int`/`Wis`/`Cha`), 8종 `Resistances` 비트셋(내재+외재) 및 7종 `StatusTimers`(`Blind`/`Confused`/`Stunned`/`Hallucinating`/`Fast`/`Levitation`/`Invisible`), 일반화된 몬스터 시체(드롭·부패·저항 획득·트롤 부활).
- **P8-C & Hooks**: `80×21` 가변 방·복도·루프·어둠/조명·특수방(`Shop`, `Temple`, `Vault`, `Barracks`) 절차 생성기 v3, 데이터 주도 `BranchGraph`(`Main`, `Mines`, 예약 분기), 구조적 `validate_persisted_map`, 캠페인 세이브 `SaveV3`(`schema_version = 3`, 레거시 V1/R9 해시 및 `observation_v1.json` 호환 보존), P9~P13 스키마 훅(`engravings`, `contained_items`, `artifact_id`, `alignment`, `race`, `god_anger`, `prayer_timeout`, `weapon_skills`, `spell_skill`, `learned_spells`, `generated_artifacts`, `ascension_altars`, `Faction::{Pet, Peaceful, Shopkeeper}`, `monster_inventory`).

### P7 캠페인 확장 (2026-11-26)

P1–P6 캠페인 위에 제단(`TileKind::Altar`, `Offer`/제단 기도)·역할별 마나(`mp`/`max_mp`) 및 주문(`ForceBolt`/`Heal`/`Detect`), 시드별 미식별 외형 및 자동 식별, 소모품/투사체 수량 스택(`1..=99`), 심층 보스(`Minotaur`/`Dragon` `FireBreath`) 및 아뮬렛 귀환 추격(`ascension_pursuit_stage`)을 확장한다. 세부 계약은 [campaign_spec.md](docs/campaign_spec.md) `## P7`, 의사결정은 `ADR-P7-01`, 실행 계획은 `tasks/plan.md`를 따른다.

### P6 캠페인 확장 (2026-11-26)

P1–P5 캠페인 위에 반지 슬롯(`ItemClass::Ring`, `EquipmentSlot::Ring`, `Inventory::equipped_ring`), 신규 반지 3종(`RingPoisonResistance`, `RingFireResistance`, `RingProtection`), 화염 개미(`FireAnt`, `FireOnMelee`), 상점 타일(`TileKind::Shop`) 및 `Buy`/`Sell` 골드 경제를 확장한다. 세부 계약은 [campaign_spec.md](docs/campaign_spec.md) `## P6`, 의사결정은 `ADR-P6-01`, 실행 계획은 `tasks/plan.md`를 따른다.

### P5 캠페인 확장 (2026-11-26)

P1–P4 캠페인 위에 아이템 BUC/인챈트(`-3..=+5`), 인챈트/저주 해제 두루마리 3종, `DoorState::Locked`, 독 상태이상(`poison_turns`·`DeathCause::Poison`), 치료 물약(`PotionCure`)·화염 완드(`WandFire`), 특수 몬스터 3종(`GiantSpider`·`GnollArcher`·`Troll`, `RangedOnSight`/`PoisonOnMelee`/`Regenerate`)을 확장한다. 세부 계약은 [campaign_spec.md](docs/campaign_spec.md) `## P5`, 의사결정은 `ADR-P5-01`, 실행 계획은 `tasks/plan.md`를 따른다.

### P4 캠페인 확장 (2026-11-26)

P1–P3 첫 캠페인 위에 생성 던전의 문/비밀문/다종 함정(`Pit`/`Dart`/`Bear`) 상호작용 및 전이-인식 V2 저장 검증, 4번째 역할 `Cleric`, 신규 아이템 5종(`ShortSword`, `Mace`, `ArmorChainMail`, `PotionExtraHealing`, `ScrollCharging`), 신규 몬스터 3종(`Kobold`, `Orc`, `Ogre`)을 확장한다. 세부 계약은 [campaign_spec.md](docs/campaign_spec.md) `## P4`, 의사결정은 `ADR-P4-01`, 실행 계획은 `tasks/plan.md`를 따른다.

### P1–P3 캠페인 확장 (2026-09-05)

사용자가 P3까지 구현을 요청했다. 역할·성장→seed 생성 탐험→아뮬렛 귀환·승천의 현재 계약은 `docs/campaign_spec.md`, 실행 계획은 `tasks/plan.md`다. 기존 2층 run은 저장/시나리오 호환 경로다. 기존 release 감사 권위/게시 HOLD는 별개다.

### 멀티 감사 2 플레이 시정 계약 (2026-09-05)

사용자가 선택한 후속 제품 목표는 넓은 NetHack식 탐험·역할·경험 성장·승천의 단계별 구현이다. 이번 기존 플레이 복구 후 역할/성장→생성 던전/탐험→목표/승천 순으로 구현하며 상세 단계는 `docs/multi_audit/2/remediation.md`에서 관리한다. TUI production 저장소는 기본 `runtime/tui`이며 `--save-dir`로 지정할 수 있다. 명시적 S 저장/L 복원만 수행하고 Quit은 확인 후 종료한다. 테스트용 TuiApp 기본 생성자는 실행별 저장소를 유지하며 production은 명시적 지속 저장 constructor를 사용한다. 지속 저장에도 ArtifactStore의 atomic/capability/link 방어가 동일하게 적용된다.

현재 플레이 시정은 `docs/multi_audit/2/final_audit_report_2.md`와 `docs/multi_audit/2/remediation.md`를 따른다. 기존 release authority와 분리한다. visible_entities는 시야 안의 살아 있는 actor와 바닥 item을 포함하며 inventory/tombstone/off-level은 제외한다. Playing q는 물약 선택, Q는 종료 확인을 요청한다. 방향/물건 선택과 취소는 TUI-only 상태이며 최종 concrete command만 submit한다. 전체 inventory 접근과 최소 화면의 메시지/hunger 표시를 보장한다. MorePrompt는 저장 호환 상태이며 현재 자동 overflow producer를 제공하지 않는다. 마비 중 legal action은 Wait/Quit로 제한하고 prayer cooldown과 문 존재를 legal action에 반영한다. headless의 absolute target이 loaded turn보다 작으면 mutation 없이 오류, 같으면 0 accepted turn 성공, 크면 실제 진행해야 한다.

이 문서는 AIHack v0.3.0 리팩터링의 최상위 계약이다.

- 구현 전 이 문서와 `IMPLEMENTATION_SUMMARY.md`의 해당 Task를 읽는다.
- 계약 변경은 이 문서를 먼저 수정하고 `DESIGN_DECISIONS.md`에 새 ADR을 추가한다.
- 완료 표시는 `audit_roadmap.md`의 명령과 산출물 증거가 모두 통과한 뒤에만 변경한다.
- 현재 구현과 목표 구현을 같은 문장에서 완료로 표현하지 않는다.
- active 문서 구간은 현재 감사 보고서를 정확히 한 번 가리켜야 한다. predecessor를 현재 권위로 표현하거나 이미 Verified된 predecessor의 구현·로컬 gate·CI를 다음 단계 또는 pending으로 다시 여는 문장은 report 번호에서 파생하는 공통 negative gate로 거부한다. 역사 문맥은 명시적으로 구분된 historical 구간에서만 허용한다.
- release candidate는 exact final commit의 `%cs`를 사용하며, bundled `MODIFICATIONS.md`의 단일 canonical Gregorian period가 그 날짜를 포함해야 한다. current release Notice ID는 `AIHACK-MODIFICATIONS-2026-12-06-01`, covered period는 `2025-05-20..2026-12-06`다. 이 증거가 stale하면 전체 test에서 actual bundle보다 먼저 실패하고 양 verifier도 staging 승격 전에 fail-closed한다.
- `legacy_nethack_port_reference/`의 코드, 데이터, 문자열을 출처 기록 없이 복사하지 않는다.
- UI와 LLM은 `GameSession` 또는 `GameWorld`의 내부 상태를 직접 변경하지 않는다.
- LLM 출력은 신뢰하지 않으며, 현재 turn과 snapshot hash를 재검증한다.

## 2. 프로젝트 정체성

AIHack은 NetHack 3.6.7의 관찰 가능한 규칙을 시나리오별로 재구현하는 Rust 턴제 로그라이크다. 목표는 C 소스의 줄 단위 번역이 아니라 다음 세 가지를 동시에 만족하는 호환 엔진이다.

1. 같은 seed와 command sequence에서 동일한 결과를 내는 결정론적 코어
2. NetHack 3.6.7 규칙을 출처와 golden scenario로 추적할 수 있는 호환성 계층
3. 로컬 LLM을 메시지, 상황 요약, legal-action 추천, 비상태성 소프트 판정에 사용하는 격리된 adapter

## 3. v0.3.0 목표와 성공 기준

### 3.1 목표

- 빌드 도구·의존성·명령을 고정하여 깨끗한 환경에서 같은 결과를 재현한다.
- `GameSession`과 `GameWorld`의 mutable 상태를 private으로 만들고 명령 트랜잭션만 변경 경로로 허용한다.
- TOML 데이터를 실제 런타임 `ContentRegistry`가 소비하게 한다.
- 요청 turn과 snapshot hash가 일치하는 LLM 응답만 표시 또는 추천에 사용한다.
- `--turns 1000` 검증이 실제로 accepted turn 1000개를 수행하게 한다.
- NetHack 참조 항목마다 출처, 변환 방식, 테스트 ID를 추적한다.
- 기존 Phase 1~20의 사용자 동작과 save/replay schema v1을 회귀 없이 유지한다.

### 3.2 정량 성공 기준

| ID | 기준 |
| --- | --- |
| SC-BUILD-01 | `cargo build --workspace --all-targets --locked`가 새 target 디렉터리에서 통과 |
| SC-BUILD-02 | Linux와 Windows CI가 fmt, clippy, test, release build를 통과 |
| SC-CORE-01 | `src/ui`, `src/llm`, integration test에서 session/world 필드 직접 대입 0건 |
| SC-CORE-02 | 모든 accepted turn 뒤 invariant 검사 오류 0건 |
| SC-DATA-01 | 시작 월드의 item, monster, level 데이터가 `ContentRegistry`에서 생성 |
| SC-TEST-01 | seed 42, 7, 1234 각각 `final_turn = 1000` |
| SC-TEST-02 | 같은 seed와 같은 1000-command sequence를 3회 실행한 hash가 모두 동일 |
| SC-ARCH-01 | `aihack-core` dependency tree에 TUI/HTTP 0건이며 기존 binary CLI 유지 |
| SC-LLM-01 | provider 미설정, 연결 실패, 2초 초과, 빈 응답에서 코어 hash 불변 |
| SC-LLM-02 | stale turn 또는 stale snapshot hash 응답 실행 0건 |
| SC-LLM-03 | narrative/soft verdict core effect 0건, suggestion은 명시 승인 전 submit 0건 |
| SC-COMPAT-01 | 기존 P8-G01..P8-G20과 신규 NH367-C001..C010 모두 통과 |
| SC-LICENSE-01 | runtime 포함 자산 provenance가 모두 machine-validated `Approved`이고, reviewer/date/license/scope/notice/evidence와 checksum이 유효하며 project-owner approval ID가 추적되고 legacy direct import 0건 |
| SC-DOC-01 | AI 문서 표준 체크리스트 12개 항목 전부 PASS |

SC-LICENSE-01은 외부 배포를 시작하기 전 R8 최종 런칭 게이트다. 2026-07-20 프로젝트 소유자는 AIHack을 NetHack 3.6.7 원본 소스로 의도를 추론한 AI-assisted semantic rewrite 파생물로 분류하고 whole-work NGPL 적용을 승인했다. 직접 지시, 범위와 경계는 `PROJECT_OWNER_LICENSE_APPROVAL.md`의 `AIHACK-OWNER-2026-07-20-NGPL-01`로 추적한다. runtime/scenario provenance, 공식 라이선스 원문, `NOTICE`, `MODIFICATIONS.md`, `RELEASE-METADATA`, `SHA256SUMS`와 complete corresponding source 배포 계약을 함께 검증하며 metadata의 필수 key는 archive와 output에 정확히 한 번 존재하고 owner/modification 값 전체가 실제 record ID와 일치해야 한다. 이 project-owner 결정은 qualified legal opinion, R8 기술 감사 `PASS`나 외부 게시 자체를 뜻하지 않는다.

## 4. v0.3.0 비목표

- NetHack 3.6.7의 모든 몬스터, 아이템, 특수 레벨을 한 번에 구현
- NetHack C 소스를 자동 번역해 Rust 모듈로 포함
- LLM이 HP, 위치, 인벤토리, RNG, score 또는 save 데이터를 직접 변경
- LLM 자유 텍스트를 명령으로 실행
- 네트워크 멀티플레이와 원격 계정 시스템
- 그래픽 타일 렌더러
- save schema v2 배포
- ECS 도입
- 비동기 또는 다중 스레드 게임 규칙 실행

## 5. 동결된 핵심 결정

| 결정 ID | 값 |
| --- | --- |
| DEC-PRODUCT-01 | NetHack 3.6.7 행동 호환 재구현, 줄 단위 포트 금지 |
| DEC-VERSION-01 | v0.3.0 구현 종료 시 Cargo와 문서 버전을 0.3.0으로 동기화 |
| DEC-RUST-01 | `rust-toolchain.toml` channel 1.94.1, `rust-version = "1.94"` |
| DEC-UI-DEP-01 | v0.3.0은 RustSec 경고가 없는 `ratatui 0.30`와 `crossterm 0.29` 한 계열 사용 |
| DEC-RUNTIME-01 | 단일 스레드 deterministic turn transaction |
| DEC-STATE-01 | `GameSession`이 유일한 mutable session owner이며 필드는 private |
| DEC-AI-01 | AI read는 `Observation`, write 제안은 `ActionIntent` |
| DEC-LLM-01 | loopback OpenAI-compatible HTTP endpoint만 기본 허용 |
| DEC-LLM-02 | LLM 소프트 판정은 presentation-only verdict이며 core effect 없음 |
| DEC-RNG-01 | 모든 난수는 `GameRng`을 통과 |
| DEC-SAVE-01 | v0.3.0은 JSON `SaveDataV1`과 replay JSONL v1 유지 |
| DEC-CONTENT-01 | embedded TOML을 시작 시 한 번 파싱해 consumer-safe immutable registry 생성 |
| DEC-WORKSPACE-01 | core, content, AI contract, LLM adapter, TUI/headless app 경계로 분리 |
| DEC-LICENSE-01 | 출처 상태가 `Approved`가 아닌 NetHack 자산은 런타임에 포함 금지 |

## 6. 기술 스택과 목표 워크스페이스

```text
Cargo.toml
rust-toolchain.toml
src/
  lib.rs                  # aihack compatibility facade와 root integration-test host
crates/
  aihack-core/
  aihack-content/
  aihack-ai-contract/
  aihack-llm/
  aihack-runtime/
apps/
  aihack-tui/
  aihack-headless/
tests/
  compatibility/
  fixtures/
  long_run/
docs/
  compatibility/
runtime/
  saves/
  replays/
```

root package `aihack`은 `publish = false`인 compatibility facade와 기존 `tests/**`의 host로 유지한다. production binary는 `apps/aihack-tui`와 `apps/aihack-headless`가 각각 `aihack`, `aihack-headless` 이름으로 생성한다. facade는 core, content, AI contract, LLM, TUI/headless library의 승인된 public API를 기존 module path로 re-export하되 private mutable field는 노출할 수 없다. facade는 배포 binary dependency가 아니다.

의존 방향:

```text
aihack-content ------> aihack-core
aihack-ai-contract --> aihack-core read-only DTO
aihack-llm ----------> aihack-ai-contract
aihack-runtime ------> core + content + AI contract
aihack-tui ----------> runtime + AI contract + LLM
aihack-headless -----> runtime + AI contract
root aihack facade --> all public workspace libraries, tests only
```

금지 방향:

- `aihack-core -> aihack-llm`
- `aihack-core -> ratatui/crossterm/http client`
- `aihack-content -> UI`
- `aihack-tui/headless -> aihack-core` 직접 접근
- adapter에서 core 내부 필드 접근

워크스페이스 이동은 R5에서 수행한다. R1~R4 동안 현재 `src/` 구조를 유지하여 기능 변경과 파일 이동을 분리한다.

## 7. 빌드 및 런타임 파이프라인

### 7.1 고정 명령

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --all-targets --locked
cargo build --workspace --all-targets --locked
cargo build --workspace --release --locked
cargo run --locked --bin aihack -- --seed 42
cargo run --locked -p aihack-headless --bin aihack-headless -- --seed 42 --turns 1000 --policy survival-v1
```

R5 이전에는 `--workspace`를 제거하고 같은 명령을 사용한다.

### 7.2 산출물

| 산출물 | 경로 |
| --- | --- |
| TUI debug binary | `target/debug/aihack` |
| headless debug binary | `target/debug/aihack-headless` |
| release binaries | `target/release/aihack*` |
| save | `runtime/saves/dev_save_v1.json` |
| replay | `runtime/replays/<seed>-<policy>-<turns>.jsonl` |
| long-run report | `runtime/reports/long-run-<seed>.json` |
| compatibility report | `runtime/reports/compatibility-v0.3.0.json` |

빌드 스크립트는 복사할 두 binary가 없으면 exit code 1을 반환한다. 성공 메시지는 두 파일 존재와 실행 가능 권한 확인 뒤에만 출력한다.

## 8. 상태 전이와 턴 파이프라인

```text
Title --Start--> CharacterCreation --Confirm--> Playing
Playing --TUI action key--> UI-only selection --concrete command/cancel--> Playing
AwaitingDirection / AwaitingInventorySelection (저장 호환 상태) --selection/cancel--> Playing
MorePrompt (저장 호환 상태) --ack--> Playing
Playing --death/quit--> GameOver
GameOver --new run--> Title
```

위 quit는 core `CommandIntent::Quit`의 기존 sentinel 계약이다. production TUI의 Q는 UI 확인 후 프로세스를 종료하며 core GameOver로 변환하지 않는다. 저장은 S로 명시적으로 수행한다.

new run은 이전 seed에 `wrapping_add(1)`을 적용한다. session/world/RNG/turn/event와 LLM/UI transient state는 초기화하고 접근성 theme 설정은 유지한다. 기존 save/replay artifact는 자동 삭제하지 않는다.

accepted turn 순서:

1. 요청의 run state와 command legality 검증
2. `TurnTransaction` 생성
3. player action 적용
4. tile/item/level 상호작용 적용
5. monster intent 수집
6. monster intent 적용
7. status tick
8. death/score 계산
9. invariant 검사
10. event log commit
11. snapshot hash 생성
12. observation 생성

검증 실패 시 transaction은 commit하지 않고 `TurnOutcome { accepted: false, turn_advanced: false, .. }`를 반환한다. UI-only command의 `accepted=true, turn_advanced=false`와 거절을 같은 상태로 취급하지 않는다. `Result<..., SubmitError>`와 revision 기반 public boundary는 R5/R6에서 도입할 후속 계약이다.

## 9. 경계 타입 계약

### 9.1 Session API

```rust
pub struct GameSession {
    meta: GameMeta,
    rng: GameRng,
    turn: u64,
    state: RunState,
    world: GameWorld,
    event_log: Vec<GameEvent>,
}

pub struct TurnOutcome {
    pub accepted: bool,
    pub turn_advanced: bool,
    pub events: Vec<GameEvent>,
    pub snapshot_hash: SnapshotHash,
    pub next_state: RunState,
}
```

현재 공개 getter는 `seed()`, `turn()`, `run_state()`, `event_log()`, `world()`, `snapshot()`, `observation()`이며 `action_space`는 observation의 read-only field다. `submit(&mut self, CommandIntent) -> TurnOutcome`의 `accepted`가 command acceptance를 나타내고, `turn_advanced=true`인 결과만 headless accepted turn에 합산한다. invariant failure와 allocation/projectile/monster/death 처리처럼 mutation 뒤 실패할 수 있어 `transaction_aborted`로 표시한 오류는 working world/RNG/turn/event log/state를 전부 폐기한다. 반면 action-space 내 다단계 입력의 ordinary rejection은 invariant-valid한 `AwaitingDirection`/`AwaitingInventorySelection` 복귀 같은 기존 state transition을 commit할 수 있으며 `accepted=false`만으로 전체 rollback을 뜻하지 않는다. `GameSession`, `GameWorld`, runtime `EntityStore`는 외부 crate에 `DerefMut` 또는 동등한 범용 mutable reference를 제공하지 않으며, production mutation은 `submit`과 저장 복원 validator만 통과한다. default `aihack-runtime` public surface는 read-only `GameWorld` query, validated save/bootstrap, `GameSession::submit`, 순수 score/vision projection만 제공한다. mutating `GameWorld` method와 combat/death/doors/items/movement/monster/projectile/stairs/traps system은 transaction-managed crate 내부 primitive다. 외부 consumer의 fallible·atomic mutation 경계는 `GameSession::submit` 하나다. 호환성용 depleted-death 등 직접 fixture는 opt-in `testing` feature 아래에서만 제공하고 비원자 test primitive임을 명시하며, shipped TUI/headless와 default external consumer는 이 feature를 활성화하거나 import할 수 없다. 일반 integration test 상태 설정은 `aihack::testing::SessionBuilder`의 persisted validator 경로만 사용한다.

`GameClient`, `SessionRevision`, typed `SubmitError`, `ReplayTurnOutcomeV1` projection은 현재 R2 완료 범위가 아니다. R5-2에서 `aihack-runtime`은 content bootstrap·명령 실행·저장 경계를 조합하고, TUI/headless에는 `GameClient` trait만 노출한다. 이 trait의 최소 읽기 계약은 `observation()`, `revision()`, `run_state()`이며 mutation entry는 `submit(CommandIntent) -> TurnOutcome`이다. 저장 I/O와 실제 session 구현은 runtime 내부에 남긴다. R6-2에서 stale-response 판정을 이 revision 계약에 연결한다.

### 9.2 Turn transaction과 invariant

```rust
pub enum WorldInvariantError {
    CurrentLevelMissing { level: LevelId },
    PlayerMissing { player: EntityId },
    PlayerIsNotPlayer { player: EntityId },
    PlayerLevelMismatch { current_level: LevelId, player_level: LevelId },
    PlayerOutOfBounds { level: LevelId, pos: Pos },
    InventoryOwnerMismatch { player: EntityId, owner: EntityId },
}

pub struct InvariantReport {
    pub checked: u8,
    pub errors: Vec<WorldInvariantError>,
}
```

v0.3.0 invariant 수는 6종이며 accepted turn마다 모두 검사한다.

### 9.3 Content registry

```rust
pub struct ContentRegistry {
    schema_version: u16,
    content_hash: String,
    items: BTreeMap<ItemId, ItemDefinition>,
    monsters: BTreeMap<MonsterId, MonsterDefinition>,
    levels: BTreeMap<LevelId, LevelDefinition>,
}

pub enum ContentError {
    Parse { file: String, message: String },
    DuplicateId { id: String },
    UnknownReference { owner: String, target: String },
    InvalidDice { value: String },
    InvalidCoordinate { level: LevelId, x: i16, y: i16 },
    MissingStairsPair { level: LevelId },
}
```

`schema_version = 1`. 동일 ID 중복, 존재하지 않는 참조, 맵 밖 좌표는 시작 실패다. production bootstrap에는 panic fallback을 허용하지 않는다. v0.3.0의 알려진 item ID는 wire·TUI·ActionSpace가 공유하는 canonical `ItemKind`를 정하며 각 ID는 고정 declared kind/class와 정확히 일치해야 한다. class-changing custom override는 지원하지 않고 registry 단계에서 typed `ContentError`로 거부한다. item glyph는 core `char`와 같은 정확히 한 Unicode scalar여야 하며 empty, 여러 scalar, 결합문자 sequence를 조용히 축약하지 않는다. monster glyph는 현재 typed runtime consumer에 연결되지 않은 schema 값이므로 이번 item 계약의 완료 근거로 계산하지 않고 후속 orphan 판정으로 분리한다.
현재 ID 저장·조회는 콘텐츠 파일과의 호환성을 위해 `String`/`&str`를 사용한다. read-only query는 `schema_version()`, `content_hash()`, `item(id)`, `monster(id)`, `level(id)`이며, 검증·diagnostic/import 지원을 위해 `items()`, `monsters()`, `levels()` iterator와 `from_toml_sources(...)` source constructor도 공개한다. 후자는 runtime mutation API가 아니며 동일 validation path를 테스트와 content import에 제공한다.

### 9.3.1 현재 구현 상태와 R3-4 정렬 조건

R3-4에서 `GameSession::try_new`, `try_new_for_playing` 및 registry-injected variants가 `Result<_, ContentError>`로 bootstrap 오류를 반환하도록 전환했다. TUI와 headless binary는 이 fallible production 경로를 사용한다. 기존 `new`/`new_for_playing` 및 phase fixture는 기존 test fixture 호환을 위해 남아 있는 infallible adapter이며, production startup contract의 근거가 아니다. `from_toml_sources(...)`는 injected-source validation과 import 지원의 명시적 public 경계다. typed ID newtype은 콘텐츠 형식/API를 넓게 바꾸는 후속 호환성 작업으로 분리하며, 현재 SC-DATA-01의 범위는 String ID 계약과 fallible bootstrap을 문서·구현 모두에서 일치시키는 것이다.

### 9.4 LLM 설정과 요청

R6-2에서 stale response를 판정하기 위해 아래 revision type을 도입한다. 이는 현재 R2 `GameSession` public API가 아니라 LLM contract target이다.

```rust
pub struct SessionRevision {
    pub turn: u64,
    pub snapshot_hash: SnapshotHash,
}
```

```rust
pub struct LocalLlmConfig {
    enabled: bool,
    base_url: String,
    model: String,
    connect_timeout_ms: u64,
    narrative_timeout_ms: u64,
    decision_timeout_ms: u64,
    max_output_chars: usize,
}

impl LocalLlmConfig {
    pub fn disabled() -> Self;
    pub fn from_env() -> Result<Self, LlmConfigError>;
    pub fn enabled(&self) -> bool;
    pub fn endpoint(&self) -> &str;
    pub fn model(&self) -> &str;
    pub fn connect_timeout_ms(&self) -> u64;
    pub fn request_timeout_ms(&self, kind: &LlmRequestKind) -> u64;
    pub fn max_output_chars(&self) -> usize;
}

pub enum LlmConfigError {
    InvalidBoolean { name: String },
    InvalidRange { name: String, min: u64, max: u64 },
    MissingModel,
    InvalidEndpoint,
}

pub struct RequestId(String);

pub struct LlmRequestInput {
    pub schema_version: u16,
    pub revision: SessionRevision,
    pub observation: LlmObservationView,
    pub action_space: ActionSpace,
    pub kind: LlmRequestKind,
}

pub struct LlmObservationView {
    pub turn: u64,
    pub run_state: RunStateSummary,
    pub player: PlayerObservation,
    pub visible_tiles: Vec<VisibleTile>,
    pub visible_entities: Vec<VisibleEntity>,
    pub inventory: Vec<InventoryObservation>,
    pub last_events: Vec<GameEventSummary>,
}

pub enum LlmRequestKind {
    Narrative,
    Decision,
    SoftAdjudication { user_text: String },
}

pub trait LocalLlmPort {
    fn enqueue(&self, input: LlmRequestInput) -> Result<RequestId, LlmEnqueueError>;
    fn try_recv(&self) -> Option<LlmResponseEnvelope>;
}

pub enum LlmEnqueueError {
    Disabled,
    Busy { capacity: u16 },
    InvalidEndpoint,
    InvalidModel,
    UnsupportedSchema { expected: u16, actual: u16 },
    InvalidInput { code: LlmInputCode },
    WorkerStopped,
}

pub enum LlmInputCode {
    EmptyUserText,
    TextTooLong,
    ControlCharacter,
    PayloadTooLarge,
}
```

`RequestId`는 worker가 생성하는 opaque UUID 문자열이며 caller가 임의 문자열을 만들 수 없다. input과 output type을 분리하고 모든 external response는 worker boundary에서 validate한다.

`LlmObservationView`는 `Observation`에서 만든 read-only projection이다. visible tiles 최대 800개(Stage 1 `DEF-07` 이후 `tile.visible == true`인 현재 시야 타일만 투영해 explored 타일 누적으로 인한 32 KiB 초과를 방지), visible entities 128개, inventory 52개, last events 20개, action space 64개로 제한한다. canonical request JSON이 32,768 bytes를 넘으면 `PayloadTooLarge`다. soft-adjudication user text는 trim 후 1..=240자이며 control/ANSI escape를 거부한다.

기본값:

```toml
[llm]
enabled = false
base_url = "http://127.0.0.1:11434/v1"
model = ""
connect_timeout_ms = 500
narrative_timeout_ms = 2000
decision_timeout_ms = 1500
max_output_chars = 240
```

`enabled=true`이면 model은 1..=128자다. Narrative는 2000ms, Decision과 SoftAdjudication은 1500ms deadline을 사용한다. URL은 `http` scheme, userinfo 없음, query/fragment 없음, host가 `127.0.0.1`, `localhost`, `[::1]` 중 하나, port 1..=65535여야 한다. 연결 직전에 resolve한 모든 IP가 loopback인지 다시 검사한다.

transport는 `reqwest 0.13.4`의 `blocking`, `json` feature만 사용하고 default feature, redirect, system proxy를 끈다. TUI thread에서 직접 호출하지 않고 capacity 16의 bounded request/response channel과 LLM worker thread 1개를 사용한다. queue가 가득 차면 `Busy { capacity: 16 }`을 즉시 반환한다. 같은 request kind의 outstanding 요청은 1개이며 CTA cooldown은 250ms다.

실제 모델 추론 smoke는 SC-LLM-01..03 또는 R6 완료의 필수 조건이 아니다. 자동 failure matrix와 실제 PTY/loopback fixture가 wire, timeout, stale, 승인 및 core effect 경계를 충족하면 R6 구현 증거로 인정한다. 최종 통합 단계에서 추가 호환성 증거가 반드시 필요하다고 판단될 때만, AIHack의 loopback 제한을 유지한 채 localhost OpenAI-compatible 임시 adapter가 Google AI Studio Gemini 같은 원격 API를 대리 호출할 수 있다. 이 adapter는 재사용 가능하게 분리하고 API key는 adapter process의 환경변수로만 주입하며, 실제 model ID는 실행 시점의 제공 목록을 확인해 선택한다. 이 선택 검증은 기본 release gate를 차단하지 않는다.

HTTP contract:

```text
POST {base_url}/chat/completions
Content-Type: application/json
```

```json
{
  "model": "local-model",
  "messages": [
    {"role": "system", "content": "Return one JSON object matching the requested AIHack schema. Never emit a state patch."},
    {"role": "user", "content": "<canonical LlmRequestInput JSON>"}
  ],
  "temperature": 0.0,
  "max_tokens": 128,
  "stream": false
}
```

성공 HTTP body는 최대 65,536 bytes까지만 읽고 `choices[0].message.content`를 JSON object로 다시 parse한다. 분류는 다음과 같이 단일화한다.

| 경계 결과 | typed result |
| --- | --- |
| DNS/connect/read/write 오류 | `Unavailable` |
| request deadline 초과 | `Timeout` |
| HTTP 2xx 외 | `HttpStatus { code }` |
| body 65,536 bytes 초과 | `BodyTooLarge { limit_bytes: 65536 }` |
| outer JSON/content JSON 불일치 | `InvalidSchema { code }` |
| current revision 불일치 | `Stale` |

### 9.5 LLM 출력

```rust
pub struct LlmResponseEnvelope {
    pub schema_version: u16,
    pub request_id: RequestId,
    pub revision: SessionRevision,
    pub result: Result<LlmPayload, LlmResponseError>,
}

pub enum LlmPayload {
    Narrative(NarrativePayload),
    Decision(DecisionPayload),
    SoftAdjudication(SoftAdjudicationPayload),
}

pub struct NarrativePayload {
    pub text: String,
}

pub struct DecisionPayload {
    pub action: ActionIntent,
    pub rationale: String,
    pub confidence: f32,
}

pub enum SoftVerdict {
    Favorable,
    Neutral,
    Unfavorable,
}

pub struct SoftAdjudicationPayload {
    pub verdict: SoftVerdict,
    pub reason_code: String,
    pub message: String,
}

pub enum LlmResponseError {
    Unavailable,
    Timeout,
    HttpStatus { code: u16 },
    BodyTooLarge { limit_bytes: usize },
    InvalidSchema { code: LlmValidationCode },
    Stale,
}

pub enum LlmValidationCode {
    UnknownRequestId,
    MissingChoice,
    NonTextContent,
    WrongKind,
    EmptyText,
    TextTooLong,
    InvalidAction,
    InvalidConfidence,
    InvalidReasonCode,
    ControlCharacter,
}
```

wire JSON은 camelCase field와 UPPER_SNAKE enum을 사용한다.

`request_id`와 `revision`은 provider content에서 읽지 않는다. worker가 enqueue 시 보관한 값을 response envelope에 복사하며, provider는 `LlmPayload` JSON만 반환한다.

```json
{"kind":"DECISION","action":{"type":"MOVE","direction":"EAST"},"rationale":"Visible floor is clear.","confidence":0.72}
```

검증 규칙:

- response request ID가 outstanding request와 다르면 `InvalidSchema { code: UnknownRequestId }`
- payload kind가 요청 kind와 다르면 `InvalidSchema { code: WrongKind }`
- response turn 또는 snapshot hash가 현재 session과 다르면 `Stale`
- action이 현재 action space에 없으면 `InvalidAction`
- narrative/message는 trim 후 Unicode scalar 1..=240자
- rationale은 trim 후 Unicode scalar 1..=160자
- confidence는 finite `0.0..=1.0`
- reason code는 ASCII `[A-Z0-9_]{1,32}`
- C0/C1 control과 ANSI escape를 포함하면 `ControlCharacter`
- unknown JSON field는 거부하고 누락 field에 default를 넣지 않음
- soft verdict는 message 표시 외 상태 변경 권한이 없음
- provider 실패의 UI fallback은 narrative `Local narrator unavailable.`, decision 없음, soft verdict `Neutral/LLM_UNAVAILABLE`이며 snapshot hash를 바꾸지 않음
- v0.3.0 runtime TUI와 built-in fallback의 canonical locale은 English다. 다국어 README는 runtime locale 지원을 뜻하지 않으며, provider가 반환한 유효 Unicode text는 번역 없이 표시한다. runtime 5-locale 지원은 versioned message catalog가 승인되는 후속 범위다.

### 9.6 Public contract 안정성

- public struct field는 DTO 외 private이며 constructor가 validation을 수행한다.
- public error와 command enum은 `#[non_exhaustive]`로 선언하고 consumer는 wildcard branch를 가진다.
- LLM wire, save, replay, content schema는 각각 명시적 `schema_version = 1`을 가진다.
- version 불일치는 default 보정 없이 `UnsupportedSchema { expected, actual }`로 실패한다.
- 기존 field 제거, type 변경, enum 의미 변경은 v0.3.x에서 금지한다.
- 새 optional wire field는 default가 기존 동작과 같고 golden fixture를 추가한 경우에만 허용한다.
- dependency와 public DTO는 한 version만 사용하며 병렬 v1/v2 type을 같은 release에 노출하지 않는다.
- v2가 필요한 변경은 새 ADR, migration fixture, 한 minor release의 deprecation notice를 먼저 추가한다.

### 9.7 TUI transition gesture

TUI 입력은 key code 열거가 아니라 candidate의 repeat 안전성과 한 gesture의 lifecycle로 판정한다. soft-input의 문자·Backspace와 안정된 `Playing` 상태의 이동/대기처럼 명시된 연속 동작만 `Repeat`를 허용한다. Title/CharacterCreation/GameOver 전환, Load, Inventory open/close/selection, MorePrompt acknowledge, direction selection, LLM request/result/apply, Esc/Enter/F9/Quit 등 state·overlay·soft-input·debug presentation을 바꾸는 candidate는 `Press` 한 번만 소비한다.

`Release` event 자체는 후보를 만들지 않지만 ConPTY가 한 byte마다 합성 `Press/Release`를 만들 수 있으므로 transition quarantine을 즉시 해제하는 authority로 쓰지 않는다. 논리 identity는 modifier 차이를 제외하고 Enter/CR/LF, Esc/ESC, Backspace/DEL alias를 각각 하나로 정규화한다. transition candidate 뒤 같은 논리 key 또는 새 state의 다른 transition/control candidate를 최소 500ms quiet window와 production loop의 50ms poll 두 번 연속 empty가 모두 충족될 때까지 억제한다. 중간에 억제 대상이 도착하면 quiet window와 idle count를 다시 시작한다. 다른 논리 key가 repeat-safe movement/text candidate이면 즉시 새 gesture로 허용한다. 따라서 `Press→Repeat`, Release 없는 즉시 `Press→Press`, 한 transport write가 합성한 빠른 `Press→Release→Press`는 state 경계를 넘지 않으며, Release 뒤에도 quiet/drain을 확인한 독립 Press는 정상 허용된다. physical key-hold를 직접 재현했다는 주장은 backend parser·ConPTY 증거와 분리한다.

## 10. 동결된 게임 공식

`ADR-P7-02`(`Stage 1 / P7-Fix`, `DEF-01` · `DEF-04`)로 하강 AC 전면 통일과 허기 런타임 효과를 반영한 현재 공식이다.

```text
attack_roll = d20 + attacker.hit_bonus + weapon.hit_bonus (+ weak_hunger_penalty)
defense = 20 - defender.ac
hit = attack_roll >= defense

damage = max(1, damage_roll + attacker.damage_bonus - defender.damage_reduction)

death_score = gold + kill_count * 10 + depth * 100 + carried_item_base_price - turn / 10

vision_radius = 8
low_hp = hp * 100 <= max_hp * 30
trap_pit_damage = 3
weak_hit_penalty = -2 (nutrition in 1..=50 or Fainting <= 0)
starvation_threshold = nutrition <= -150 -> DeathCause::Starvation
```

- `hallucinating`의 자연 유발원(포션/몬스터 등)과 `damage_reduction`의 방어구 피해 경감 확장은 `Stage 2 (P8) / Stage 3 (P9)` 범위로 보류한다(`hallucinating == true`일 때 TUI 로그는 `hallucination_message`를 적용한다).

## 11. 실데이터 기준

아래 Phase fixture 데이터와 Adventurer 기본값은 legacy 호환 경로의 기준이다. P1–P7 역할별 시작·생성 던전·승천은 `docs/campaign_spec.md`의 campaign 계약을 적용한다.

### 11.1 플레이어

```toml
[player]
id = "player.adventurer"
hp = 16
max_hp = 16
energy = 6
# strength / dexterity 6능력치는 Stage 2 (P8-B)에서 도입 예정
ac = 10
hit_bonus = 2
damage_bonus = 0
vision_radius = 8
start_items = ["item.weapon.dagger", "item.food.ration"]
```

### 11.2 몬스터

```toml
[[monster]]
id = "monster.jackal"
glyph = "d"
hp = 4
ac = 10
hit_bonus = 0
damage = "1d2"
ai = "wander"
speed = 12
difficulty = 1
```

### 11.3 아이템

```toml
[[item]]
id = "item.weapon.dagger"
kind = "weapon"
glyph = ")"
weight = 10
slot = "melee"
hit_bonus = 1
damage = "1d4"
base_price = 4
```

### 11.4 레벨

```toml
level_id = "main:1"
branch = "Main"
depth = 1
width = 40
height = 20
player_start = [5, 5]
stairs_down = [34, 15]

[[monster]]
id = "monster.jackal"
pos = [6, 5]
```

### 11.5 SaveDataV1 기본값

기존 `SaveDataV1`의 top-level 필드를 생략하지 않는다.

| field | type | 새 게임 기본값 |
| --- | --- | --- |
| schema_version | u16 | 1 |
| seed | u64 | CLI seed, 예: 42 |
| turn | u64 | 0 |
| run_state | RunState | `GameSession::new`은 Title, headless `new_for_playing`은 Playing |
| rng_state | RngStateV1 | `{ seed: 42, draws: 0 }` |
| world | SavedWorldV1 | `ContentRegistry`의 main:1과 player fixture |
| event_log | Vec<GameEvent> | 빈 배열 |

`SavedWorldV1` 필드는 `levels`, `current_level`, `entities`, `player_id`, `inventory`, `nutrition`, `luck`, `prayer_cooldown`, `paralysis_turns`, `hallucinating`, `kill_count`, `gold`, `identified_items` 13개다.

`world` JSON shape는 현재 save/load v1 fixture를 source of truth로 유지한다. R2/R3는 serialization field 이름과 enum tag를 바꾸지 않는다. R8 전에 `tests/fixtures/save_v1.json`을 현재 serializer로 생성하고 load→save canonical-JSON stable test를 추가한다.

#### Save/replay v1 입력 예산과 semantic validation

v0.3.0의 artifact 입력은 신뢰하지 않는다. decoder와 `GameSession::from_save_data*`는 live session을 만들기 전에 아래 예산과 관계 invariant를 fail-closed로 검사한다.

| 항목 | 상한 | 경계 동작 |
| --- | ---: | --- |
| save JSON | 16 MiB (`16,777,216` bytes) | `+1` byte부터 `InvalidSave(ResourceLimit)` |
| replay JSONL 전체 | 64 MiB (`67,108,864` bytes) | `+1` byte부터 artifact read 실패 |
| replay record | 100,000 lines | 100,001번째 record 전에 실패 |
| replay 한 line | 65,536 UTF-8 bytes | `+1` byte부터 실패 |
| save event log | 100,000 events | `+1` event부터 `InvalidSave(ResourceLimit)` |
| save entity store | 100,000 entities | `+1` entity부터 `InvalidSave(ResourceLimit)` |
| RNG restore | 1,000,000 draws | `+1` draw부터 `InvalidSave(ResourceLimit)` |
| persisted message/rejection text | 512 UTF-8 bytes | C0/C1/DEL control 문자 또는 `+1` byte부터 `InvalidSave(InvalidText)` |
| headless target | `1..=1,000,000` accepted turns | Clap parse 단계에서 범위 밖 값을 거절 |

semantic validator는 최소한 schema, save seed와 RNG seed 일치, consumer-safe turn·score 산술, current level 존재, unique entity ID와 allocator 진행값, player 존재·종류·위치·map bounds, actor stat 범위, item 위치, inventory owner/중복/letter/location, equipped item의 class/location/derived AC, event text를 검사한다. persisted `ItemData`는 복원에 전달된 immutable `ContentRegistry`가 같은 `ItemKind`에 제공하는 typed 값과 정확히 일치해야 한다. allocator `next_id`는 persisted maximum entity ID의 `checked_add(1)`과 정확히 같아야 하며 임의 gap을 허용하지 않는다. allocation은 checked/fallible API이고 ID 고갈은 command transaction을 typed rejection으로 끝내며 원본 world/RNG/hash를 보존한다. persisted level ID 집합은 active registry의 `Main` depth 집합과 같아야 하며 registry depth는 `1..=i16::MAX-1`이다. stairs target depth는 checked arithmetic으로 계산한다. item의 dynamic `charges`와 registry `max_charges`는 optional shape가 같고, 값이 있으면 `charges <= max_charges`여야 한다. 실패는 panic이나 임의 문자열 성공이 아니라 typed `GameError::InvalidSave`다. injected content를 사용하는 복원은 같은 registry를 명시적으로 전달하며, v1 wire에는 registry 자체를 새 필드로 추가하지 않는다.

actor와 inventory의 저장 불변조건은 다음처럼 닫는다.

- 모든 actor는 `max_hp > 0`, `hp <= max_hp`, `alive == (hp > 0)`을 만족한다. `GameOver`가 아닌 save의 player는 살아 있어야 하며, 죽은 player는 `GameOver`여야 한다. 현재 `Quit`은 `DeathCause::Combat { attacker: EntityId(0) }` sentinel을 사용하는 호환 경로이므로 이 경우에만 살아 있는 player의 `GameOver`를 허용한다.
- 모든 `EntityLocation::Inventory { owner }` item은 `owner == player_id`이고 inventory index에 정확히 한 번 존재해야 한다. 반대로 모든 inventory entry는 동일 item location과 letter를 가리켜야 한다. v1은 monster/다른 actor inventory를 지원하지 않는다.
- persisted item의 class, glyph, weight, base price, AC/attack/effect/charge/nutrition 데이터는 복원 registry와 일치해야 한다. armor 적용 후 AC는 넓은 정수형의 checked arithmetic으로 계산하고 `i16` 범위와 persisted player AC가 모두 일치해야 한다. body armor를 착용하지 않은 player AC도 adventurer base AC와 정확히 일치해야 한다.
- `ContentRegistry::from_toml_sources`는 runtime consumer보다 먼저 item kind별 required/forbidden field shape와 numeric 범위를 검증한다. weight와 price는 음수가 아니어야 하고, food/corpse nutrition은 `1..=10,000`, armor AC bonus는 `0..=10,000`, live monster HP는 `1..=10,000`, level depth는 `1..=i16::MAX-1`이다. weapon만 melee slot·hit bonus·damage를, wand만 positive `charges`와 wand effect를, armor만 body slot·AC bonus를 가질 수 있다. armor의 `damage`/`hit_bonus`를 포함해 kind 전용이 아닌 필드는 거부한다. accepted registry bootstrap은 반환 전에 동일 persisted/save invariant를 통과해야 한다. accepted armor는 adventurer base AC에서 직접 derive하고 inventory에서 item을 제거하는 Drop/Throw/consume/read 경로는 공통 fallible unequip lifecycle을 사용하여 Wear→removal→save가 가역적이어야 한다.
- `turn`, gold, kill count, inventory value와 score 조합은 다음 정상 command·observation·Quit에서 좁은 정수 overflow나 wraparound를 만들지 않는 범위여야 한다. runtime의 turn 증가, kill count 증가, 전투·회복·무게·점수 산술도 malformed state가 내부 경계를 통과하더라도 wrapping하지 않는 widening 또는 saturating 정책을 사용한다.
- writer는 `to_save_data` 결과를 같은 semantic validator로 검사하고 pretty JSON을 16 MiB capped buffer에 직렬화한 뒤에만 destination을 원자 교체한다. 성공한 write는 같은 version loader로 즉시 읽을 수 있어야 하며, validation/byte 초과 실패는 기존 destination을 바꾸지 않는다.

## 12. Headless policy

```rust
pub enum HeadlessPolicy {
    WaitV1,
    SurvivalV1,
    ReplayFile,
}

pub struct HeadlessRunReport {
    pub seed: u64,
    pub policy: HeadlessPolicy,
    pub requested_turns: u64,
    pub accepted_turns: u64,
    pub submitted_commands: u64,
    pub final_state: RunState,
    pub final_hash: SnapshotHash,
}

pub enum HeadlessRunError {
    NoAcceptedAction { turn: u64, attempts: u8, submitted_commands: u64 },
    GameOver { turn: u64, submitted_commands: u64 },
    ReplayExhausted { turn: u64, submitted_commands: u64 },
}
```

성공 report는 `HeadlessRunReport`만 serialize한다. runner 실패 시 CLI는 같은 경로에 현재 session의 seed, accepted/submitted command 수, final state/hash와 `HeadlessRunError`를 포함한 failure report를 기록한 뒤 성공 exit로 처리하지 않는다.

`survival-v1` 규칙:

1. 중독(`poison_turns > 0`) 시 해독 물약(`PotionCure`) legal이면 quaff
2. HP가 max HP의 50% 이하이고 `Heal` 주문 또는 healing potion legal이면 회복
3. 허기(`hunger <= 150`, `Hungry`/`Weak`/`Fainting`) 시 소지 식량(`FoodRation`, `CorpseJackal`) `Eat` legal이면 섭취
4. 사거리 5 이내 적에게 `ForceBolt` 주문 legal이면 시전; 또는 adjacent hostile에 대한 bump attack legal이면 공격
5. 미착용 상태의 반지 착용(`PutOn`) 및 현재 tile pickup legal이면 pickup, 잠긴 문 `Kick`
6. 통과 가능한 방향을 North, East, South, West, NorthEast, SouthEast, SouthWest, NorthWest 순으로 선택
7. 이동이 모두 불법이면 Wait
8. GameOver가 되면 같은 seed의 새 session을 만들지 않고 report를 실패 처리

`--turns 1000` 성공은 `accepted_turns == 1000`일 때만 인정한다.

CLI의 canonical 기본 policy는 `survival-v1`이며 `--turns`는 `1..=1,000,000`만 허용한다. help, implicit-default 실행, BUILD 예시는 이 값을 공유한다.

`--turns` 상한은 실행 target 계약이며 모든 target에서 `--save` 성공을 보장하지 않는다. event history 또는 serialized payload가 위 save 예산을 넘으면 headless는 save 단계에서 typed resource error를 출력하고 exit code 2로 실패하며 기존 save를 보존한다. v0.3.0은 자동 event compaction으로 기록을 조용히 버리지 않는다.

## 13. NetHack 3.6.7 호환성 계약

호환 시나리오 ID 형식은 `NH367-Cnnn`이다.

v0.3.0 신규 10개:

| ID | 규칙 |
| --- | --- |
| NH367-C001 | 벽 방향 이동의 위치와 turn 정책 |
| NH367-C002 | 닫힌 문의 이동·LOS·open 전이 |
| NH367-C003 | bump attack의 hit/damage/death event |
| NH367-C004 | pickup/wield/quaff의 inventory와 item state |
| NH367-C005 | stairs 왕복의 level state 보존 |
| NH367-C006 | hidden door/trap search의 reveal 조건 |
| NH367-C007 | throw/zap/read의 charge와 projectile stop |
| NH367-C008 | hunger/status threshold 전이 |
| NH367-C009 | save/load 후 command와 RNG continuation 일치 |
| NH367-C010 | death cause와 GameOver final state |

각 시나리오는 `docs/compatibility/NH367-Cnnn.md`에 출처 파일/함수, 관찰 규칙, AIHack 입력, 기대 이벤트, 저작권 상태를 기록한다.

NH367-C008 hunger projection은 3.6.7 `newuhs` 경계를 따른다: nutrition `<= 0`은 Fainting, `1..=50`은 Weak, `51..=150`은 Hungry, `151..=1000`은 NotHungry, `> 1000`은 Satiated다. FAINTED/STARVED와 메시지 전이는 v0.3.0 범위 밖이다.

## 14. 저장·replay 정책

- `SaveDataV1` schema_version은 1 유지
- 저장 직후와 load 직후 snapshot hash가 같아야 함
- replay line은 turn_before, command, outcome, snapshot_hash_after를 포함
- replay v1은 command-only log가 아니라 self-verifying artifact다. 소비자는 각 line의 `turn_before`, submit 결과 전체(`accepted`, `turn_advanced`, `events`, `snapshot_hash`, `next_state`), `snapshot_hash_after`를 실제 결과와 비교한다.
- replay 적용은 cloned working session에서 수행하고 소비한 prefix 전체가 일치할 때만 원 session을 교체한다. mismatch, exhaustion, GameOver를 포함한 실패는 원 session을 부분 변경하지 않으며 typed `ReplayMismatch`가 field와 line index를 제공한다.
- LLM narrative, rationale, soft verdict는 save와 replay truth에 포함하지 않음
- content_hash는 save metadata에 추가하지 않고 v0.3.0 load 시 현재 registry와 fixture test로 검증
- schema 필드 추가가 필요하면 v0.4.0 spec에서 SaveDataV2를 정의
- production artifact I/O는 마지막 root component를 no-follow로 연 directory capability와 정규화된 상대 경로를 결합한 단일 경계를 사용한다. `.` component를 제거하고 absolute/parent/root/prefix component를 거부한다. 기존 symbolic link, Windows junction/reparse root는 거절한다.
- save 임시 파일은 대상과 같은 directory에서 원자적 `create_new`로 생성하고, 일반 파일·single hard link를 handle 기준으로 확인한 뒤 sync와 atomic replace 수행
- Unix는 replace 후 parent directory handle도 `sync_all`하여 directory entry crash durability를 요청한다. Windows는 payload file sync와 atomic replace를 보장 범위로 두며 parent-directory metadata의 전원 손실 내구성은 filesystem/OS flush 정책에 따른 잔여 위험이다.
- Unix save/temp는 mode `0600`을 강제한다. Windows save/temp는 parent directory DACL을 상속하며 runtime이 owner-only DACL을 재작성하지 않으므로, Windows 기밀성 경계는 사용자가 선택한 runtime root의 ACL이다.
- replay 기록은 기존 payload를 bounded read·검증한 뒤 새 임시 파일로 atomic rewrite한다. 따라서 외부 inode를 직접 append하지 않으며 destination link 검증과 file sync를 save와 공유한다.
- `--replay-in`과 `--replay-out`은 정규화 상대 경로, Windows case-insensitive path, 열린 파일의 device/file identity 중 하나라도 같으면 동일 artifact로 판정해 실행 전에 거부한다. Windows 상대 경로 component는 trailing dot/space, ADS 구분자, 제어·금지 문자와 reserved device name을 받지 않아 compare/open/replace가 같은 이름 의미를 사용하게 한다.
- TUI production 저장은 `--save-dir` (기본 `runtime/tui`)의 `ArtifactStore`와 relative `quick-save.json`을 소유한다. 입력 candidate에는 저장 경로를 포함하지 않으며 재실행한 같은 저장소에서 L로 복원한다. 테스트 기본 생성자는 실행별 임시 저장소를 제공한다. 모든 저장/복원은 동일 capability·atomic 경계를 사용한다.
- runtime root는 한 프로세스가 쓰는 사용자 전용 directory다. 같은 계정의 악성 프로세스가 root directory entry를 동시에 교체하거나 여러 writer가 같은 replay를 갱신하는 상황은 OS sandbox가 없는 v0.3.0의 비목표다. 다만 사전 배치 link/reparse와 외부 inode write는 fail-closed하며 atomic rewrite가 open-after-link hard-link write race를 제거한다.

현재 replay wire는 `TurnOutcome`을 직접 직렬화한다. `ReplayLineV1`은 turn_before, command, outcome, snapshot_hash_after를 보유하며, `outcome.accepted=false`는 거절/no-commit 결과를 나타낸다. v1 소비자는 이 모든 필드를 검증하되 wire field를 추가하거나 제거하지 않는다. canonical JSON fixture의 추가와 `Result<TurnOutcome, SubmitError>` projection은 후속 versioned schema에서만 정의한다.

## 15. 구현 단계

| Phase | 이름 | 선행 | 완료 게이트 |
| --- | --- | --- | --- |
| R0 | 문서·출처 기준 확정 | 없음 | 문서 세트와 gap register PASS |
| R1 | 빌드 재현성 | R0 | SC-BUILD-01..02 |
| R2 | 코어 캡슐화·transaction | R1 | SC-CORE-01..02 |
| R3 | ContentRegistry 실연결 | R2 | SC-DATA-01 |
| R4 | 장기 실행·테스트 정당성 | R3 | SC-TEST-01..02 |
| R5 | 워크스페이스 경계 분리 | R4 | SC-ARCH-01 |
| R6 | 실제 로컬 LLM adapter | R5 | SC-LLM-01..03 |
| R7 | NetHack 호환성·출처 추적 | R3 | SC-COMPAT-01, provenance inventory/checksum/legacy 격리 evidence; SC-LICENSE-01은 R8로 defer 가능 |
| R8 | v0.3.0 통합 감사·런칭 승인 | R6, R7 | SC-LICENSE-01을 포함한 전체 SC와 문서 gate PASS |

세부 Task와 파일 단위는 `IMPLEMENTATION_SUMMARY.md`가 정의한다.

R7 provenance validator는 runtime asset과 NH367 scenario의 승인 근거를 판정하며 root `Cargo.toml`의 배포 라이선스는 검사하지 않는다. R8 release gate는 workspace 전체 `NGPL`, version 0.3.0, 공식 `LICENSE` checksum, owner approval ID, `NOTICE`, modification manifest, expanded commit metadata, checksums와 source archive 계약을 최종 검증한다. 라이선스 승인이 완료돼도 R8 기술 감사 PASS 전에는 release artifact를 외부 게시하지 않는다.

release `output/` directory 전체가 게시 bundle이다. build는 workspace 내부의 예측 불가능한 새 staging directory에 create-new 방식으로 bundle을 완성하고 검증한 뒤 directory 단위로 `output/`에 승격한다. 기존 output root가 symbolic link, junction 또는 다른 reparse 경계면 쓰기 전에 실패하며, 기존 expected-name hard link inode를 직접 덮어쓰지 않는다. platform verifier는 no-follow root와 각 expected file의 single-link 상태를 확인하고 top-level actual entry 집합을 선언된 binary, 문서, metadata, source archive, `SHA256SUMS`의 exact set과 비교한다. extra file, directory, symbolic link, hard link 또는 Windows reparse point는 bundle 실패다. source archive는 ZIP/TAR를 공통 format-aware parser로 읽어 raw entry name, regular-file/directory type, link target 부재와 extraction prefix를 검사한다. 각 component는 C0/C1/DEL과 Windows 금지문자, trailing dot/space, `CONIN$`/`CONOUT$`, classic 및 superscript COM/LPT device, Unicode normalization·casefold collision을 거부하고 file-vs-directory prefix 충돌과 excluded canonical root를 fail-closed한다. symlink, hardlink, device, FIFO와 알 수 없는 type은 허용하지 않는다. 검증된 entry만 임시 root에 추출해 exact manifest를 대조하고, 같은 `ExpectedCommit`에서 같은 format으로 새로 만든 `git archive`와 byte-identical하지 않으면 omission/substitution/safe extra/mode·type mutation을 모두 거부한다. `RELEASE-METADATA`의 `candidate_date`는 exact commit에서 생성되고 bundled modification period 안에 포함되어야 하며 양 OS 모두 year `0001..9999`의 canonical Gregorian date만 수용한다. `license_compliance`는 repository HEAD의 실제 `%cs`와 manifest period를 직접 파싱해 이 포함 관계를 actual bundle 전에 검사한다. 최종 CI evidence 문서는 CI 실행 전에 final commit에 포함하고, 그 commit의 `headSha`와 일치하는 completed-success Actions run을 외부 evidence로 기록하여 결과 기록용 후속 commit으로 final SHA를 바꾸지 않는다.

## 16. 보안 및 구현 경계

- LLM endpoint는 loopback 기본이며 remote host는 v0.3.0에서 거부
- prompt에 save 경로, 환경변수, 파일 내용, 비밀정보를 넣지 않음
- LLM response를 로그에 남길 때 최대 240 chars로 제한
- content 파일은 embedded read-only이며 실행 중 임의 경로를 읽지 않음
- save/replay/report path는 열린 runtime root capability 아래의 상대 경로로만 처리하고 absolute path, 상위 디렉터리 탈출, root 밖 symbolic link를 거부
- save/replay 쓰기는 no-follow open, 일반 파일·single hard-link handle 검증, 충돌 없는 `create_new` 임시 파일을 강제하며 검사 후 bare path를 다시 열지 않음
- Windows에서 다른 principal의 읽기를 차단해야 하는 배포는 사용자 전용 application directory를 runtime root로 사용해야 하며, 일반 workspace root를 owner-only 저장소로 간주하지 않음
- `unsafe` 도입은 별도 ADR과 Miri 검증 없이는 금지
- 레거시 라이선스 파일은 수정하지 않고 공식 원문과 checksum으로 교체 계획을 별도 기록

## 17. 잔여 리스크

| 리스크 | 영향 | 구현을 막지 않는 완화 |
| --- | --- | --- |
| NetHack 파생물 배포 의무 누락 | 높음 | whole-work NGPL, 공식 LICENSE, NOTICE, complete corresponding source와 R8 fail-closed gate 적용 |
| workspace 이동 중 대형 diff | 중간 | R5 이전 behavior gate 고정, crate별 순차 이동 |
| HTTP dependency 증가 | 중간 | LLM crate에만 격리, core dependency tree 비교 |
| hash 변경 가능성 | 높음 | R2는 behavior-preserving, 의도된 hash 변경은 ADR과 새 baseline 필요 |
| 1000-turn survival policy 실패 | 중간 | 실패 seed와 command index를 report에 기록하고 원인 수정 후 재실행 |
| 문서와 구현 재드리프트 | 중간 | 각 Phase 종료 시 문서 표준 checker와 audit roadmap 실행 |

## 18. v0.3.0 최종 완료 조건

아래가 모두 충족되어야 완료다.

- SC-BUILD-01..02, SC-CORE-01..02, SC-DATA-01, SC-TEST-01..02, SC-ARCH-01, SC-LLM-01..03, SC-COMPAT-01, SC-LICENSE-01, SC-DOC-01 PASS
- `Cargo.toml`, README, CHANGELOG 버전 0.3.0 일치
- `cargo tree -d`에 crossterm 중복 0건
- provider 없는 환경에서도 TUI와 headless가 정상 동작
- `PROVENANCE.md`에 Unknown 상태로 런타임에 포함된 자산 0건
- `audit_roadmap.md`의 R8 판정이 PASS

## 19. R9 후속 목표: 콘텐츠 인과 폐쇄

작성일 2026-08-17 기준 최신 사용자 요구에 따라, v0.3.0 릴리스 기준을 훼손하지 않는 후속 구현 단계 R9를 추가한다. 현재 Cargo version은 R9 완료와 릴리스 결정 전까지 0.3.0을 유지한다.

진행 상태: 2026-08-17 R9-1..R9-5 표적 인과 루프를 구현했고 report 25 시정에서 동일 world/turn의 gold/no-gold production score pair까지 완료했다. report 26의 최종 predecessor는 SHA `1e84a94`/Actions `32660514315`다. report 27이 omission branch가 command/observer를 생략한 점을 재개방하여, 9종 모두 동일 flow에서 대상 field/state만 neutralize하고 나머지 8개 full record equality를 검사하는 matrix로 교체했다. SHA `ea7822a5`/Actions `32683076204`에서 전체 gate와 clean same-SHA 양 OS actual bundle까지 Verified됐으며, 후속 독립 재감사 전까지 전체 R9/program은 HOLD다. `hallucinating`은 SaveDataV1 호환성 orphan으로 명시적 제외하며 owner는 Project owner/runtime maintainer, 재검토 시점은 SaveDataV2·v0.4.0 범위 승인 또는 2026-10-31 중 먼저 도래하는 때다.

### 19.1 목표

- 주요 콘텐츠마다 생성 원인, 소비 주체, 직접 상태 변화, 후속 영향을 추적한다.
- 다른 시스템의 원인도 결과도 되지 않는 orphan content를 제거하거나 실질적 simulation 경로에 연결한다.
- embedded content 값이 kind 기반 하드코딩에 가려지지 않고 runtime behavior의 진실원이 되게 한다.
- 장기 테스트는 함수 호출이나 이벤트 존재가 아니라 관찰 가능한 semantic world state delta를 증명한다.

### 19.2 인과 PASS 계약

인과 루프 하나는 다음 조건을 모두 만족해야 PASS다.

1. 동일 seed와 초기 상태에서 원인 입력을 재현할 수 있다.
2. producer가 콘텐츠 또는 세계 상태를 생성·변경한다.
3. 별도 consumer가 그 값을 규칙 판정의 입력으로 사용한다.
4. 명령 전후 snapshot에서 turn, event count, last event를 제외한 semantic field가 변한다.
5. 그 변화가 후속 행동의 legality, 위치, HP, AC, nutrition, gold, score, run state, entity lifecycle 중 하나 이상에 다시 영향을 준다.
6. 같은 seed와 command sequence의 반복 실행은 같은 witness와 final hash를 만든다.

이벤트만 추가되거나 코드가 호출되기만 한 경우, 또는 turn 증가만 있는 경우는 FAIL이다.

### 19.3 초기 orphan register

상세 근거와 함수 경로는 `docs/audit/audit_report_22.md`를 따른다. 초기 수정 대상은 item `nutrition`/food/corpse, `ac_bonus`, `base_price`/gold, monster `ai`/`passive`/`speed`/`difficulty`, production producer가 없는 luck/hallucination이다.

### 19.4 검증 기준

| ID | 기준 |
| --- | --- |
| SC-CAUSE-01 | active content와 world state의 인과 매트릭스에 생성 원인·소비 주체·직접 delta·후속 영향이 기록됨 |
| SC-CAUSE-02 | 지원한다고 선언한 content behavior field가 runtime typed data에 투영되고 A/B registry test에서 다른 semantic delta를 생성 |
| SC-CAUSE-03 | 음식/시체가 nutrition과 hunger 후속 전이를 실제 명령 경로에서 변경 |
| SC-CAUSE-04 | 가격/경제, luck, hallucination은 producer-consumer 루프를 갖거나 명시적으로 비목표·제거 대상으로 닫힘 |
| SC-CAUSE-05 | seed 42, 7, 1234 각각 1000 accepted turn 이상의 장기 simulation에서 필수 causal witness가 모두 1회 이상 발생 |
| SC-CAUSE-06 | 각 seed를 3회 실행한 witness summary와 final hash가 모두 동일 |
| SC-CAUSE-07 | causal regression은 event-only 또는 turn-only 변화에서 실패 |

`SC-CAUSE-05..07`의 필수 typed witness 집합은 `FoodNutrition`, `CorpseNutrition`, `ArmorDefense`, `MonsterSpeed`, `MonsterAi`, `MonsterPassive`, `MonsterDifficultyEconomy`, `PrayerLuckCombat`, `GoldScore` 9개다. 일반 사용자 정책 `survival-v1`은 변경하지 않고, 테스트 전용 deterministic `causal-v1` fixture가 같은 `GameSession::submit` 경로에서 각 원인 명령과 downstream delta를 만든 뒤 absolute turn 1000까지 진행하고 마지막 score projection을 닫는다. 각 witness record는 scenario ID, producer entity/item, 원인 content field와 before/after value, consumer delta를 보유한다. 9개 isolation 회귀는 active/control 양쪽에서 동일 producer command, consumer command와 observer를 실행하고 대상 content field 또는 producer state 하나만 변경한다. omission은 observer 호출이나 Eat/Wear/Pray/attack/kill/Quit 명령을 생략해서 만들지 않는다. difficulty pair도 양쪽에서 같은 kill을 수행하고 difficulty 차이와 gold delta 차이를 대조한다. 각 omission run은 정확히 대상 witness 하나만 잃고 나머지 8개 record의 전체 attribution 값이 complete run과 같아야 한다. `MonsterSpeed`는 speed budget에 의해 실행 기회가 달라진 경우에만, `MonsterAi`는 동일 speed에서 AI 선택이 달라진 경우에만 기록한다. `GoldScore`는 동일 world/turn에서 gold만 제거한 paired score와 실제 final score의 차이가 정확히 gold와 같을 때만 기록한다. witness는 명령·event 이름만으로 기록하지 않으며 command 전후 `CausalProjection`의 실제 semantic field가 함께 변한 경우에만 집계한다.

각 seed의 완료 증거는 9개 witness count map과 final hash다. seed 42, 7, 1234를 각각 3회 반복했을 때 두 값이 모두 같아야 한다. 동일 projection을 전후 값으로 넣은 event-only fixture와 turn만 증가한 projection은 실패해야 한다. 누락 negative는 완성 summary의 record/count를 사후 삭제하지 않고 각 producer command, content field 또는 paired production scenario를 실행 전에 하나씩 제거한 9-case full run이어야 하며, 해당 witness만 빠지고 나머지 required witness가 유지되는지를 검증한다.

### 19.5 구현 순서

R9-1은 semantic delta/witness 테스트 기반, R9-2는 음식·영양·시체, R9-3은 content behavior projection, R9-4는 경제·점수, R9-5는 상태 orphan 폐쇄, R9-6은 3 seed 장기 회귀와 전체 감사다. 각 단계는 RED 테스트를 먼저 만들고 해당 단계의 workspace build/test가 통과한 뒤 다음 단계로 진행한다.

## 20. 캠페인 확장 기준 (`Stage 1` ~ `Stage 7 / P13`)

- 캠페인 모드(`campaign.is_some()`, `SAVE_SCHEMA_VERSION_V4 = 4`)의 세부 계약은 `docs/campaign_spec.md`와 `DESIGN_DECISIONS.md` (`ADR-P7-01` ~ `ADR-P13-04`)을 따른다.
- `Stage 5 (P11, ADR-P11-01)`은 캠페인 전용 반려동물(펫) 동반·길들이기·성장·진화·저주 회피·상점 절도·층간 동반, 실제 NPC(`Shopkeeper`, `TemplePriest`, `Oracle`, `Watchman`)·바닥 진열 상품·`shop_debt` 채무 정산(`Chat`/`Pay`)·도둑질 적대화, 고급 몬스터 AI(문 열기·아이템 줍기/장착/사용/사망 드롭·금화/아이템 훔치기+텔레포트·금속 부식·분열·소환·실명 방어 시선 공격·파벌전)를 추가한다.
- `Stage 6 (P12, ADR-P12-01)`은 `build.rs` 정적 카탈로그 + 선언적 매크로 단일 테이블, `ItemClass::Spellbook` 학습/20,000턴 감퇴/실패율/7학파 28종 `SpellKind`, 18종 `WandEffect`·`CommandIntent::Wish`·변이, 12종 `RingEffect`·6종 `AmuletEffect`(`LifeSaving`/`Reflection`/`MagicalBreathing`/`Unchanging`)·5종 확장 저항(`REFLECTION`/`MAGIC_RESISTANCE`/`CONFLICT`/`TELEPORT_CONTROL`/`SEARCHING`), 130종 아이템·85종 몬스터 대규모 도감을 추가한다.
- `Stage 7 (P13, ADR-P13-01)`은 24층 던전 토폴로지(`Main 1..6`, `Mines 1..2`, `Sokoban 1..4`, `Quest 1..3`, `Gehennom 1..4`, `Planes 1..5`), `TileKind::{Boulder, MagicPortal}`, 소코반 바위/구덩이 퍼즐, 13직업 고유 퀘스트 아티팩트(`ARTIFACTS` 19종), 게헤놈 성소 `AmuletAscension` 이관·`WizardOfYendor` 탈출 추격·95종 몬스터 도감, 4원소계+아스트랄계 3성향 고위 제단 봉헌 진정한 승천(`RunState::Victory`), 그리고 `LlmObservationView` 32,768B 이내 구조화 캠페인 요약을 추가한다.
- 레거시 2층 모드(`campaign.is_none()`, `SAVE_SCHEMA_VERSION_V1 = 1`), `CommandIntent: Copy`, `LlmObservationView < 32,768B`, `ActionSpace <= 64`, `tests/long_run.rs` R9 causal 해시 불변조건은 모든 캠페인 확장에서도 유지한다.

</details>

## GP-6 시작 경험

신규 Classic·Desktop 캠페인은 equipped-v2 장비 구성을 사용하고 GP-14부터 규칙 재생 원점은 equipped-v3로 분리한다. 13직업 지급과 한도는 유지하고 직업별 지정 주무기와 방어구를 턴·난수 소비 없이 착용한다. 이름은 선택이며 미입력 시 직업명으로 표시한다. 저장된 상태와 헤더 없는 재생은 변경하지 않는다. [사용자 승인 D1~D5와 세부 기준](docs/gameplay/GP-6.md)을 따른다.

GP-6의 Headless 저장·재생 입출력과 최종 시드의 기본 또는 명시 보고서 경로는 실행 전 분리한다. 같은 저장의 명시적 불러오기·재저장만 예외다. 충돌은 코드 2로 거부하며 실패 보고서를 포함해 어떤 산출물도 쓰지 않는다. 이름의 숨은 변형 선택자는 기존 저장에서도 거부하고 원본을 보존한다.

## GP-7 명령과 물품 선택

신규 # 명령 사전과 : 발밑 조사는 무턴이다. 미배정 Ctrl·Alt 문자는 명령으로 승격하지 않는다. 기존 키·전체 묶음 동작과 구형 저장을 보존한다. 수량과 복수 선택은 행별 처리, 위험 시 잔여 취소, 문자 정리는 무턴으로 한다. 바닥 출처와 미결제 수량은 소유·채무를 함께 검증한다. [사용자 승인 범위](docs/gameplay/GP-7.md)를 적용한다.

## GP-8~14 후속 개발 기준 · 계획

[GP-8~14 후속 로드맵](docs/GAMEPLAY_EXPANSION_ROADMAP.md)에 따라 잔여 이슈 두 건과 기존 보류 기능 53개를 단계별로 다룬다. 현재 동작은 GP-7 승인 계약을 유지한다. 실사용 규칙·기본 키·세이브·생성표는 단계 착수 후 결정된 범위만 이 문서와 캠페인 계약에 먼저 반영한다.

GP-12에서 [A50-CAT-01 추적표](docs/gameplay/A50_CAT_01.csv)의 아이템 23종을 각각 정상 캠페인의 공개 경로로 획득하고 GP-14에서 DemiLich의 실제 조우와 잔여 연동을 검증하는 것이 목표다. 시드·생성 방식·입력열·실제 소유권 또는 조우·효과·복원·감사 근거가 필요하다. 감사 89에서 세 축 각각 24/24로 공급 추적을 종결했다. 감사 90에서 GP-1~14 단계별 검증이 완료됐다. 감사 91의 통합 및 게시 판정은 별도다.

### 감사 75 반영 · 구현 전 검증 기준

[감사 75 구현 전 결정안](docs/gameplay/GP-8_14_design.md)을 GP-9부터 적용할 계획 기준으로 둔다. 사용자가 착수한 [GP-8](docs/gameplay/GP-8.md)은 기도 결과의 가시성과 일반 물품 명령의 공개 상태 검색을 시정한다. 직접 키와 명령 사전의 기도는 다음 입력 전 운과 피해 문장을 모두 읽을 수 있어야 한다. 아래 내용은 현행 플레이 계약을 변경하지 않는다.

- 자동 획득은 공개 정보만으로 허용·제외·판단 불가를 구별한다. 안전한 무게 상한 또는 합산 가능성을 알 수 없으면 기본 건너뛰고 수동 선택을 유지하는 안이다. 숨은 상태만 다른 두 판의 자동 판단·안내·미실행 비용은 같아야 한다.
- 공통 실행은 한 요청씩 확정한다. 정상 인접 도착과 의도하지 않은 위치 변경을 구분한다. 취소·응답 불명 뒤 다음 발행은 없고 확정한 결과를 임의로 되돌리거나 재전송하지 않는다.
- 옵션 편집 화면보다 먼저 행동의 소유·저장·재생 단위를 결정한다. 재생은 기록된 단일 행동열만 한 번씩 실행하는 안이다. 다른 PC의 자동 설정이 반대여도 동일 상태가 필요하다. 기존 V1·V3→V4·V2 거절 및 수동·장착·재개 재생의 호환 경계를 보존한다.
- 공급 N·효과 F·연동은 각각의 증거와 독립 판정이 필요하다. 현행 원작 미지원 안내는 각 명령 도입 시 직접 키·목록·대상·클릭과 함께 검증한다. 제품 수치·키·신규 콘텐츠와 저장 형식은 해당 단계의 사용자 결정까지 미확정이다.

## GP-9 적용

[GP-9](docs/gameplay/GP-9.md)의 NH121·120·007 계약을 채택한다. 카운트는 1~99, 재실행은 원 대상 단회, 자동 획득은 게임별 기본 꺼짐이다. 공개적으로 안전한 전체 행만 별도 턴으로 획득한다. 자동 획득 설정만 선택 필드로 저장하고 실행 잔량은 복원하지 않는다.

[감사 79 시정 기준](docs/gameplay/GP-9.md)에 따라 횟수 범위 초과도 편집 상태를 유지하고 잘못된 값은 전체 거절한다. 직접·키보드 사전·버튼 사전에서 같은 보행은 같은 자동 획득 결과를 낸다.

## GP-10 적용

[이동 의도 계약](docs/gameplay/GP-10.md)을 채택한다. 일반 이동은 유지한다. 자동 경로는 공개 기억만 사용하고 자동 공격·교환·밀기와 재계획을 허용하지 않는다. 단일 안전 보행과 제자리 공격은 명시적인 재생 행동이다.

GP-10 방향 대기 중 인접 지도 클릭은 선택한 이동 의도로 한 번만 처리한다. 자기 칸·먼 칸은 무턴 취소하고 일반 Move·Wait로 넘기지 않는다. 여행 목적지 선택은 별도다.

## GP-11 적용

[장비 운용](docs/gameplay/GP-11.md)의 가방 개체 참조, 손·저주 충돌과 단계별 해제 기준을 적용한다. 기존 초기 지급과 빈 슬롯 저장은 유지한다.

사용자 결정으로 RuneBow·RuneArrow 한 쌍과 명시적 이도류를 채택했다. 전용 탄약은 주무기 일치와 준비 상태가 필요하다. 추가 공격은 한손 무기 2개와 빈 방패 칸을 갖추고 첫 판정 후 생존·장비를 재확인한 때만 발생한다.

### 감사 83 재생과 장착 효과

[GP-11 시정 기준](docs/gameplay/GP-11.md)에 따라 기존 목표 턴 종료를 유지한다. 별도 --replay-all은 마지막 무턴 명령까지 검증한 뒤에만 결과를 확정한다. 일반 저주 해제 두루마리와 해당 주문은 활성 이도류 보조를 포함하고 보관 보조·준비 묶음을 제외한다.

## GP-12 적용

[GP-12](docs/gameplay/GP-12.md)에서 현재 관측 가능한 대상과 실제 소유권을 확인한다. 문을 닫을 때 생물 또는 바닥 물품이 문을 막으면 무턴 거절한다. 공개된 함정 해체·도구 사용의 사전 거절과 실행 후 위험을 구분한다. 정상 공급·통제 효과·후속 연동 판정을 분리한다.

GP-12 사용자 결정으로 [주문·강제 개방·문지르기·해체 계약](docs/gameplay/GP-12.md)을 채택한다. CAT-04를 제외한 22종은 기존 상점 도달 후 별도 주문한다. 해체된 바닥은 원 함정 정보를 보존한다.
[감사 85 시정 기준](docs/gameplay/GP-12.md)에 따라 물품 차기의 출발지·당시 공개 이름·전량을 이동 또는 반동 사건과 연결한다. Force·Untrap의 상태 검색 대상은 사용하는 도구다.
## GP-13 적용

[기록과 설정](docs/gameplay/GP-13.md)의 J 8개를 공통 사전에 추가한다. 개인 메모와 별칭은 판별 저장에 보존하고 AI·규칙·이벤트와 분리한다. 도전 기록의 구판 결손은 미상으로 둔다.
GP-13 승인 범위는 새 캠페인의 금식·직접 비살생 기록과 판별 지도 추가 키다. 자동 확정 행위는 포함하고 펫 처치와 가해자 불명 지속 피해는 제외한다. 구판의 과거는 미상이며 키 충돌은 기본 조작을 변경하지 않는다.
[GP-13 감사 87 시정](docs/gameplay/GP-13.md) · name은 Call의 명시적 별칭이다. 소지물 명명 행의 검색은 공개 상태에 따른다. 방문 근거가 없는 기존 메모는 저장에 유지하며 현재 층 또는 탐험한 층의 메모만 조회한다.
## GP-14 특수 능력

[승인 범위와 실행 조건](docs/gameplay/GP-14.md)을 적용한다. 공통 사전의 7개 명령은 공개 행으로 선택하고 기존 지도 키·Esc·선택 만료를 유지한다. 안장·두 칸 승마, 일시적 늑대와 얼굴 오염은 저장 및 규칙 검증 대상이다. 기존 지역 생성표와 입력열을 보존하기 위해 새 장비 캠페인에 게헨놈 자동 조우 정책을 분리한다.
[감사 89 시정 계약](docs/gameplay/GP-14.md)에 따라 자동 조우 표식과 원시 진입 기록이 모순되면 복원을 거절한다. 오염과 안대를 포함한 최종 시야 상태를 공개 회복 안내에 적용한다. Ride의 검색 대상은 실제 사용하는 소지 안장이다.
