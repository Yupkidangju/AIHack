# AIHack 구현 현황

R8/R9 [Audit 32](docs/audit/audit_report_32.md) · v0.3.0 [Audit 39](docs/audit/audit_report_39.md) 8e3e7eb Windows CONDITIONAL PASS · v0.4.0 UNVERIFIED · publication HOLD

[P0 · 2026-12-12](docs/V04_BASELINE.md) · [V04-P0~P10](IMPLEMENTATION_ROADMAP.md)

**후속 계획 보완** · [감사 76](docs/audit/audit_report_76.md)에서 A75-IMP-01·DBG-01·DBG-02를 계획 수준으로 종결했다. CAT-04·16의 시험 조건을 분리하고 기존 판정은 유지했다. [GP-8](docs/gameplay/GP-8.md)에서 일반 물건의 공개 상태를 사전 행에 연결하고 작은 화면 기도 직후 두 결과의 표시 영역을 확보했다. [감사 77](docs/audit/audit_report_77.md)에서 물품 검색과 CAT 기준은 종결했다. [감사 78](docs/audit/audit_report_78.md)에서 사전 기도와 직접 키 모두 종결됐다.

두 UI는 SessionAdapter의 단일 행동 실행기를 사용한다. 예약과 재실행은 메모리에만 남고 자동 획득 토글은 저장에 남는다.

공개 관측과 탐험 기억으로 경로를 만들고 한 번에 Step 한 건을 확정한다. Fight는 제자리 단발이다. UI의 접두 선택과 미확정 경로는 복원하지 않는다.

명령 사전이 공통 Rust의 장비 명령과 개체 참조를 사용한다. 기존 콘텐츠와 추가 한 쌍은 따로 관리하고 규칙 해시에는 사용 중인 보조·준비·이도류를 포함한다. 겹친 장비와 순차 해제에서 실행하지 않은 명령은 재개하지 않는다.

[GP-14 구현](docs/gameplay/GP-14.md) · session/ability.rs에서 7개 능력의 공개 선택과 실행을 관리한다. 새 장비 캠페인 원점 equipped-v3에서만 후반 자동 조우와 지속 변신을 활성화한다. 안장 정의를 포함한 [133종 전수표](docs/gameplay/GP-14_items.csv)를 갱신했다.

[GP-13 구현](docs/gameplay/GP-13.md) · 공통 journal 모듈이 개인 편집과 도전 집계, 지도 키 해석을 담당한다. 두 UI가 같은 사전 편집 토큰을 사용한다. 별칭과 설정은 판별 저장으로 교환하고 확정 행동만 재생한다.

**GP-11 종결 · [감사 86](docs/audit/audit_report_86.md) GP-12 종결 · A85-IMP-01·02 종결 · [감사 88](docs/audit/audit_report_88.md) GP-13 종결 · A87 네 건 종결 · [GP-14](docs/gameplay/GP-14.md) 감사 90 종결 · GP-1~14 완료 · 통합 재감사 대기** · [GP-8~14 후속 로드맵](docs/GAMEPLAY_EXPANSION_ROADMAP.md)에서 A70·A74 → F → G → E → H → J → I 순으로 진행한다. [기능 53개](docs/gameplay/GP-8_14_scope.csv)의 단계별 진행 상태를 따르며, GP-10의 방향 클릭은 키와 동일한 의도로 처리한다. GP-12의 [공급 대조표](docs/gameplay/GP-12_supply.csv)에서 상점 주문 22종과 조합 1종을 확인했다. [A50-CAT-01 추적표](docs/gameplay/A50_CAT_01.csv)에서 N·F·연동 각 24/24로 A50-CAT-01을 종결했다. GP-14의 세 지적은 감사 90에서 종결됐다. [통합 시정](docs/audit/audit_report_91_remediation.md)은 별도다. 단계별 독립 감사와 제품 승인 후에만 다음 단계에 진입한다. 배포 판정은 별도다.

[게임플레이 감사 60 시정](docs/audit/audit_report_60_remediation.md)은 게시 후 작업이다. 이전 배포 판정과 별개다. 공통 Rust의 공개 투영·획득·이력 경계와 두 UI를 정비한다. 당시 별도 설계 대상이었던 시작 경험과 명령 확장의 승인 범위는 GP-6·7에서 완료했다.

[감사 61 후속](docs/audit/audit_report_61_remediation.md)은 공통 floor_label, 구매 전후 수량 차, 기도 시점의 선택 이력 prayer_luck과 Classic의 동시 경고를 다룬다. 시정 후의 개별 판정은 [로드맵 §4](docs/GAMEPLAY_REWORK_ROADMAP.md)에 모았다.

[GP-1](docs/gameplay/GP-1.md)은 별도 재작업이다. aihack-runtime/src/public_move.rs의 MoveFacts가 후보와 차단 안내를 함께 판정한다. session.rs가 교환 시점의 관측 여부를 보존하고 Desktop main.tsx가 지도에서 시작한 키 반복만 허용한다. [감사 62](docs/audit/audit_report_62.md) 시정으로 실제 canvas 표시 여부를 확인하고, 숨김과 탭 전환에서 반복 자격을 지우며 좁은 화면의 Filter 종료 후 Map이 표시된 시점에 초점을 복구한다. Classic은 기존 입력과 공통 조언을 그대로 사용한다. tests/gp1.rs, Desktop tests/gp1.mjs 및 두 실행 파일의 저장 대조를 검증 근거로 삼는다. [감사 63](docs/audit/audit_report_63.md)에서 A62 두 건을 종결하고 GP-1을 완료했다. 단계별 판정은 [게임플레이 로드맵](docs/GAMEPLAY_REWORK_ROADMAP.md)에서 관리한다.

[GP-2](docs/gameplay/GP-2.md)에서 [130종 원장](docs/gameplay/GP-2_items.csv)을 대조했다. 공통 Rust session/item_history.rs에서 행동 당시 공개 정보와 처리 수량을 보존한다. 변환과 소원은 결과 개체를 직접 연결하고 도구는 몬스터 처리 전 반환된 행동 메시지를 기존 item_notes에 연결한다. [감사 64 시정](docs/gameplay/GP-2.md)에서 지형·문 변경이 앞선 도구 결과를 검증하고, 침지는 처리부의 실제 대상 수량을 사용한다. Classic M은 긴 항목을 여러 행에 표시한다. 이전 저장을 불러올 수 있지만 개발 중인 GP-1 실행 파일은 새 메시지 주석을 거절할 수 있다. 두 UI를 같은 빌드로 사용한다.

[감사 65](docs/audit/audit_report_65.md)로 GP-2를 종결했다. [GP-3](docs/gameplay/GP-3.md)는 공통 [후보](crates/aihack-runtime/src/adapter/view.rs)의 주문 키와 대상 단서를 [Classic](apps/aihack-tui/src/tui/play_menu.rs) 및 [Desktop](apps/aihack-desktop/src/selection.ts)의 해당 단계에서 사용한다. [Classic 회귀](tests/v04_p4/gp3.rs)가 만든 동일 입력과 행동별 대조 저장을 [실창 검사](apps/aihack-desktop/tests/gp3.mjs)에 연결할 수 있다. [감사 66](docs/audit/audit_report_66.md) 시정으로 Classic 도구 진입점은 같은 공개 후보를 검사하며 Desktop 모달은 원래 행으로 초점을 돌려줄 수 없으면 지도나 활성 탭을 사용한다. [감사 67](docs/audit/audit_report_67.md)에서 A66-IMP-01·A66-DBG-01을 종결하고 GP-3을 완료했다.

[GP-4](docs/gameplay/GP-4.md)는 공통 Rust의 공개 발밑 순번과 용기 표시를 Classic·Desktop의 같은 대상에 연결한다. 공개 후보는 바로 보이는 내용물의 무게만 계산하고 실제 수납은 기존 재귀 검사로 결정한다. 이전 저장 규격과 단일 Pickup을 유지한다. [감사 68](docs/audit/audit_report_68.md)에서 GP-4와 A61-IMP-01을 종결했다. 당시 비차단이던 A68-IMP-01은 GP-7에서 시정되어 [감사 73](docs/audit/audit_report_73.md)에서 종결됐다.

[GP-5](docs/gameplay/GP-5.md)는 공통 Rust HUD의 우선순위와 남은 시간 표시, 기도 직후 공개 결과 보존, 장비 효과가 남은 상태의 만료 안내를 다룬다. [감사 69](docs/audit/audit_report_69.md)에서 A61-IMP-02·03이 종결됐다. Desktop은 상태 목록 방향 입력을 독립 처리하며, 공개 기도 행을 기준으로 기본 메시지를 배치한다. [감사 70](docs/audit/audit_report_70.md)에서 A69-DBG-01·A69-IMP-01이 종결됐다. A70-IMP-01은 비차단 후속이다.

[GP-6 시작 경험](docs/gameplay/GP-6.md)은 승인된 D1~D5를 반영했다. 공통 creation 모듈에서 시작 무게와 장착을 계산한다. Classic과 Desktop은 equipped-v2를 기본으로 사용하고 F3로 이전 키 기록의 manual-v1을 선택한다. 이름은 선택적 저장 메타데이터이며 게임 관측과 분리한다. Headless는 신규 캠페인·재개 기록의 시작 해시와 생성 방식을 검증한다. [감사 71 시정](docs/audit/audit_report_71_remediation.md)으로 기본 보고서까지 파일 충돌 검사에 포함했다. 변형 선택자는 생성·복원에서 거절하고 Desktop은 검증된 슬롯의 직업을 표시한다. [재감사 72](docs/audit/audit_report_72.md)에서 A71-DBG-01·A71-IMP-01·A71-IMP-02가 종결됐다.

[GP-7 조사](docs/gameplay/GP-7.md)는 원작 기능 129개, 조사 당시 엔진 44종과 양 UI의 화면 작업 28개를 연결했다. GP7-01은 Classic에서 조합키가 일반 행동으로 실행되는 문제다. [승인된 Z·A·B·C·D 구현](docs/gameplay/GP-7_implementation.md)에서 조합키와 마법 가방 후보를 시정했다. 현재 의도는 45종이다. 공통 Rust의 공개 사전과 Manage를 두 UI가 사용하며 선택 중인 행은 세션 저장에서 제외한다. [감사 73 시정](docs/audit/audit_report_73_remediation.md)에서 공개 대상 상태에 따른 BUC 검색, 용기 내용물 속성 표시, 사전 전용 선결제 검사를 추가했다. GP7-01과 A68-IMP-01 종결에 이어 [재감사 74](docs/audit/audit_report_74.md)에서 A73-IMP-01·02·03을 종결했다. GP-1~7 단계별 감사가 완료됐다. [비차단 후속](docs/GAMEPLAY_REWORK_ROADMAP.md#비차단-known-issue)은 A70-IMP-01과 A74-IMP-01이다. 릴리즈·배포와 미채택 기능 구현은 별도 지시까지 보류한다.

[현행 근거](docs/V04_BASELINE.md)와 [실행 계획](IMPLEMENTATION_ROADMAP.md)을 먼저 읽는다. 현재 apps/aihack-tui와 apps/aihack-headless는 Rust 클라이언트다. crates/aihack-core는 상태·명령·규칙, aihack-content는 TOML 생성·레지스트리, aihack-runtime은 세션·관측·저장, aihack-ai-contract와 aihack-llm은 관측 계약과 로컬 정책을 담당한다.

[재감사 41](docs/audit/audit_report_41.md)에서 P1을 종결했다. 실기는 비차단 후속이다. [재감사 43](docs/audit/audit_report_43.md)에서 A42-IMP-01·02가 종결돼 P2를 마쳤다. [재감사 45](docs/audit/audit_report_45.md)에서 P3 A44-IMP-01·02가 종결됐다. A44-DBG-01은 P9에서 모순 검사와 이력 신뢰 한계를 기록했다. P4의 [명령 검증 대장](docs/V04_P4_COMMANDS.md)은 43개 유형을 포함한다. [감사 46](docs/audit/audit_report_46.md)으로 A41-IMP-01은 종결했다. [재감사 47](docs/audit/audit_report_47.md)에서 A46-IMP-01·02를 종결해 P4를 마쳤다. P5는 [130종 원장과 검증](docs/V04_P5_ITEMS.md)을 작성하고 공통 ItemFacts, 충전·감정, 장비·가격 표시와 스택 처리를 수정했다. [세 건 시정](docs/audit/audit_report_48_remediation.md) 후 [재감사 49](docs/audit/audit_report_49.md)에서 A48-IMP-01·02·03을 종결해 P5를 마쳤다. [P6](docs/V04_P6_PROGRESS.md)는 새 게임의 키 입력으로 2,135턴 승천과 692턴 사망, 분기 보상과 복구를 검증했다. [공급원](docs/V04_P6_CATALOG.md) 중 Sunsword 획득으로 BroadSword 경로를 확인했다. [감사 50](docs/audit/audit_report_50.md)에서 진행 경로가 검증됐다. [A50-DBG-01 시정](docs/audit/audit_report_50_remediation.md) 후 [재감사 51](docs/audit/audit_report_51.md)에서 P6를 종결하고 P7에 진입했다. 당시 별도 미확인으로 남긴 A50-CAT-01의 23종과 DemiLich는 감사 89에서 종결했다. 이관 항목은 [로드맵](IMPLEMENTATION_ROADMAP.md)에 있다.

V04-P4는 [선택 목록](apps/aihack-tui/src/tui/play_menu.rs)의 현재 페이지를 표시·클릭·키 검색에서 공유한다. [TUI](apps/aihack-tui/src/tui/mod.rs)의 submit_ui_command가 일반 명령·인벤토리 선택·검증된 AI 제안의 제출 결과를 반영한다. 모달 안에서만 서로 다른 후속 키를 빠르게 처리한다. 종료 확인과 생성 화면 보호는 유지한다.

V04-P3의 [층별 기억](crates/aihack-core/src/domain/level.rs)은 좌표순으로 마지막 공개 상태를 보관한다. [세션](crates/aihack-runtime/src/session.rs)은 행동 시점의 목격 여부와 공개 조건으로 원시 로그의 최근 공개 인덱스를 유지한다. [관측](crates/aihack-runtime/src/observation.rs)·[화면](apps/aihack-tui/src/tui/render_panels.rs)·[AI 요약](crates/aihack-llm/src/service.rs)을 함께 검증한다. 저장 호환성은 [ADR-0046](DESIGN_DECISIONS.md)을 참고한다.

V04-P2는 [캠페인 생성기](crates/aihack-runtime/src/campaign_map.rs)의 방 범위를 [TerrainView](crates/aihack-runtime/src/terrain.rs)에서 재사용한다. 관측된 타일만 기호로 변환하고 [Viewport](apps/aihack-tui/src/tui/viewport.rs)는 지도 표시와 마우스에 동일한 유효 영역을 적용한다. 생성 화면 Enter·확인 클릭은 기본 기사, 0·Legacy는 구형이다.

V04-P1 Classic은 [입력 표](apps/aihack-tui/src/tui/input.rs)의 DIRECTIONS로 탐색 키·숫자·문자를 공통 이동에 연결한다. [dispatcher](apps/aihack-tui/src/tui/mod.rs)는 상태에 따라 변환하고 [PlayMenu](apps/aihack-tui/src/tui/play_menu.rs)는 일반 목록과 방향·주문 방향을 구분한다. [검증 기록](docs/V04_BASELINE.md)에서 ConPTY와 물리 장비를 구분한다.

[P7 공통 세션](docs/V04_P7_SESSION.md)을 구현했다. [감사 52](docs/audit/audit_report_52.md) 세 건을 [시정](docs/audit/audit_report_52_remediation.md)한 뒤 [재감사 53](docs/audit/audit_report_53.md)에서 P7을 마쳤다. [감사 54](docs/audit/audit_report_54.md)에서 A52-IMP-03은 해소됐다. [저장 충돌·잠금 복구·검색 시정](docs/audit/audit_report_54_remediation.md)은 [재감사 55](docs/audit/audit_report_55.md)에서 종결됐다. [A55-IMP-01 시정](docs/audit/audit_report_55_remediation.md) 후 [감사 56](docs/audit/audit_report_56.md)에서 P8을 종결하고 P9에 진입했다. Classic은 SessionAdapter를 통해 게임을 실행하고 PublicView의 HUD·지도를 사용한다. Tauri v2.13 Rust 백엔드는 독립 workspace에서 aihack-runtime을 직접 참조한다. 여섯 Commands·State, 단일 작업 스레드, 고정 슬롯과 버전 충돌 보호를 연결했다. [P8 Desktop](docs/V04_P8_DESKTOP.md)은 React·TypeScript와 Canvas를 연결하고 동명 물건 선택을 행별로 구분한다. [P9 교환](docs/V04_P9_EXCHANGE.md)에서 두 방향 각 9개 저장과 다음 턴을 단일 실행에 대조했다. 공개 이력 모순 거절은 Rust 로더에서 공유한다. A56-DBG-01은 격리 프로필의 포트 파일만 읽도록 처리했다. [감사 57](docs/audit/audit_report_57.md)에서 P9 종결, A44-DBG-01의 신뢰 한계 명문화와 해당 회귀 해소, A56-DBG-01 종결을 확인했다. [P10](docs/V04_P10_RELEASE.md)은 0.4.0 버전·고지와 기존 Linux·Windows 번들 검사를 맞추고 두 사용자 ZIP·대응 소스·체크섬 생성과 EXE 단독 실행 검사를 추가했다. A57-DBG-01은 첫 줄 종결을 기다리도록 비차단 시정했다. [감사 58](docs/audit/audit_report_58.md)에서 A57-DBG-01 해소. [감사 59](docs/audit/audit_report_59.md)에서 A58-IMP-01 및 A58-DBG-01 종결과 미리보기 고지 확인. P10은 HOLD이며 [정식 후보 점검](docs/V04_RELEASE_CANDIDATE.md)을 따른다. 과거 파일 책임표와 SC-CAUSE는 회귀 추적용이다.

<!-- V03-HISTORY -->

<details>
<summary>이전 원문 · 당시 상태와 계획은 작성 시점에 한정</summary>

# AIHack Implementation Summary v2

> Archive chain
> - Latest: `.archive/IMPLEMENTATION_SUMMARY_archive_260715.md`
> - Previous: first archive
>
> Phase 1~20 구현 이력은 아카이브에 있다. 이 문서는 v0.3.0 구현 시작점과 작업 순서만 정의한다.

문서 상태: active implementation plan
작성일: 2026-07-15
기준 스펙: `spec.md`
기준 계획: `GAP_CLOSURE_ROADMAP.md`

## 1. 현재 기준과 목표

### 멀티 감사 2 플레이 작업 (2026-09-05)

P1–P3 당시 로컬 검증은 전체 491 tests, fmt/clippy/release PASS를 기록했고, 당시 content registry hash는 `f106d044fee3e340`(R5 완료 이력의 `c491b83c6f499a62`는 캠페인 item 추가 전 역사적 값)이었다.

플레이 시정 근거는 `docs/multi_audit/2/final_audit_report_2.md`다. P0 기록은 `docs/multi_audit/2/remediation.md`, 후속 P1–P4 계약·검증은 `docs/campaign_spec.md`와 `docs/campaign_implementation.md`에 있다. TUI-only 메뉴는 concrete submit을 사용한다. Enter의 legacy run과 V1 저장은 보존하고 campaign만 V2 save를 쓴다. 아래 release 감사 권위와 이 플레이 기능 작업은 별개다.

### Stage 7.3 (Phase 2 IMP-F008 & Audit 38 시정, `ADR-P13-03`/`ADR-P13-04`) (2026-12-06)

Phase 2 `IMP-F008`(`ADR-P13-03`, `Stage 7.6`) 13직업 고유 시작 소지품 개편(미커밋 8개 파일: `bootstrap.rs` `starting_kit_for_role`, stackable 수량화, `Priest` 성수, Turn-0 운반 한도 불변조건, Phase 2 검증 105 스위트 **589 PASS**)을 보존한 상태에서 `docs/audit/audit_report_38.md`의 잔여 6건(`DBG-F007`..`DBG-F010`, `XPF-F003`, `IMP-F007`, `SEC-F005`)과 `2026-12-06` 고지 정렬을 반영했다:
- 상점/연금술 채무 정합 & 스냅샷 주문 투영(`DBG-F007`, `DBG-F008`, `DBG-F009`): `containers.rs::container_take` 미결제 스택 병합 차단, `dip.rs::spawn_or_replace_single` 제자리 변환 시 `unpaid`/`unpaid_level` 정리(`shop_debts[origin]` 보존), `snapshot.rs` `GameSnapshot::learned_spells`(`skip_serializing_if = "Vec::is_empty"`) 투영으로 레거시 V1/R9 해시를 보존하며 해시 완전성을 닫았다.
- 9단계 아이템 감정 체계 & TUI/README/보안 경계(`DBG-F010`, `XPF-F003`, `IMP-F007`, `SEC-F005`): `ItemKind::requires_kind_identification()`, `WandMagicMissile`/`WandFire` 외형 풀 편입·자프 자동 식별(`items.toml` LF SHA-256 `0131f95df9337d6b7802240f6f36e34b4ea75c39d79eceff95ac9296623811d9`, `content_hash()` `"ff431c962a7c5861"`), `world.rs::is_item_identified` 비풀 자동 식별, `observation.rs` 아티팩트 식별 및 `PlayerObservation.current_shop_debt`, `bootstrap.rs` 시작 마법 소지품 사전 식별(레거시 `initial_world()` 불변), 5개 감정 경로 미감정 마법 품목 우선화(`SEC-F002`/`MAJ-03` 은닉 유지), `README.md` 5개 언어 `SAVE_SCHEMA_VERSION_V4 = 4` 동기화 및 TUI `$` 현재 상점 채무 표시, `ScrollLevelTeleport` 상점 절도 적대화·소코반 차단, `campaign.rs` Turn>0 `PotionGainLevel` 소비 근거 강화 및 `AIHACK-MODIFICATIONS-2026-12-06-01`(`2025-05-20..2026-12-06`) 13개 파일 원자 정렬을 적용했다.
- 검증: 8개 게이트 전원 EXIT 0 (`fmt`, `clippy -D warnings`, `cargo audit --no-fetch`, `cargo deny`, Git Bash `r7_checkpoint.sh`·`r8_checkpoint.sh`, `cargo test` **106개 스위트(유효 101, 빈 5) / 599 PASS / 0 FAIL / 0 ignored** [`audit37_remediation` 10/10, `audit38_remediation` 6/6, `long_run` 7/7 R9 해시 불변], `cargo build --release --locked`).

### Stage 7.2 (Audit 37 시정, `ADR-P13-02`) (2026-11-28)

`docs/audit/audit_report_37.md`의 7건(`A37-01`~`A37-07`)을 시정하고 연계 문서·회귀 테스트를 동기화했다:
- 상점 채무 원장 & 스냅샷 해시(`A37-01`, `A37-02`, `A37-06`): `WorldState`/`SavedWorldV1`에 `shop_debts: Vec<(LevelId, u32)>`, `EntitySnapshot`에 `unpaid_level`, `GameSnapshot`에 `shop_debts`를 optional serde로 추가(레거시 V1/R9 해시 불변). `mark_item_consumed`·`items::drop`(외부/타층 드롭) 시 `unpaid`/`unpaid_level`을 정리하되 `shop_debts[origin]` 채무를 보존하고, `npc::{pay, can_pay, on_shopkeeper_died, check_shop_theft_on_move_or_stairs, chat}`를 해당 상점 층 잔액으로만 제한했다.
- 소코반 필수 퍼즐·소원 완드/도감·저장 호환(`A37-03`, `A37-04`, `A37-05`, `A37-07`): `Sokoban 1..4` `x = 42` 벽 장벽 + 미충전 구덩이 도보/점프 차단(`A37-04`), `Gehennom 1` `WandWishing` 확정 희귀 배치 + 13분기 층 28마법서/17완드 결정론 순회 공급(`A37-03`), `SAVE_SCHEMA_VERSION_V4 = 4` 승격 및 미수정 P12 8층 `V3`(`!Victory`) 비파괴 메모리 내 `V3 -> V4` 업그레이드·절단/위조 거부(`A37-05`), `BUILD_GUIDE.md`/`spec.md` 동기화(`A37-07`) 및 `tests/audit37_remediation.rs`(**6 PASS**)를 완료했다.

### Stage 7.1 (Audit 36 시정) (2026-11-28)

`docs/audit/audit_report_36.md`의 차단 결함 12건(`DBG-F001`~`F006`, `IMP-F001`~`F006`, `SEC-F001`~`F003`)을 시정하고 연계 문서·회귀 테스트를 동기화했다:
- 영속성/변조/맵 무결성: `campaign_map.rs` 잠긴 문 전이(`Closed|Open|HiddenDoor -> Locked`, `DBG-F001`)·소코반 메워진 구덩이 위 2번째 바위 전이(`DBG-F002`), `altar.rs`/`observation.rs`/`campaign.rs`/`save.rs`의 `Planes 5` 대제단 개종 차단 및 `{Lawful, Neutral, Chaotic}` 3좌표 불변성 검증(`IMP-F001`/`SEC-F003`), `campaign::validate` Turn-0/XP·HP·MP 위조 차단(`SEC-F001`).
- 마법/NPC/소원/정보 은닉: `ADR-P12-01`/`campaign_spec.md`/`spells.rs` 미스릴 패널티 면제·레벨 감쇠·`0..=100%`·저주/고난도 마법서·실패 시 반감 MP+숙련(`IMP-F002`/`IMP-F006`), `monsters.toml` 11종 `"npc"` 플래그(LF SHA-256 `a01b37d5206117792a95a7d116663959452f4af9dd7af3b41559fb81acbb6c97`, `content_hash()` `"d4166bdceb5398dd"`) 및 `CharmMonster`/`CreateFamiliar` `pet_hunger` 초기화(`IMP-F003`), `WandMakeInvisible`·소원 `-3..=3`·적대 아티팩트 폭발(`IMP-F004`), `unpaid_level` 상점주인 사망 범위 제한 및 오라클 `enchant_known`+`TileRevealed`(`DBG-F003`), `observation.rs`/`play_menu.rs`/`dip.rs`/`pets.rs`/`monster_ai.rs` 미식별·BUC 비누설(`SEC-F002`)·Sokoban/`Planes 2..5` 비굴착 필터(`DBG-F004`), `death.rs`/`monster_ai.rs`/`artifacts.rs`/`build.rs` 엣지 케이스(`DBG-F005`) 및 `tests/stage{6_p12,7_p13}.rs`·`tests/audit36_remediation.rs`(**11 PASS**) 회귀 스위트를 완료했다.

### Stage 7 (P13) 풀 엔드게임 · 특수 분기 · 로컬 LLM 심화 통합 (2026-11-28)

Stage 7 (`P13`, `ADR-P13-01`)은 24층 캠페인 브랜치 그래프, 95종 몬스터, 13직업 퀘스트 아티팩트, 4원소계+아스트랄계 다중 고위 제단 승천, 구조화 로컬 LLM 통합을 구현했다:
- 월드/분기/도감: `BranchId::Planes` (`Main 1..6`, `Mines 1..2`, `Sokoban 1..4`, `Quest 1..3`, `Gehennom 1..4`, `Planes 1..5`: 총 **24층**), `TileKind::{Boulder, MagicPortal}`, `monsters.toml` 엔드게임 10종 추가(총 **95종**), `ARTIFACTS` 13직업 고유 퀘스트 아티팩트(`quest_role: Some(role)`), `WorldState.ascension_altars`를 추가했다.
- 게임플레이/LLM/보안: 소코반 바위·구덩이 물리 및 보상, `Quest 3` 성소 네메시스, `Gehennom 4` 아뮬렛 이관 및 `ascension_pursuit_stage` `1..=5` 추격, `Planes 1..5` 차원 포탈 및 `Planes 5` 성향 일치 고위 제단 봉헌 `Victory`, `LlmCampaignSummary` 32KiB 단계적 압축을 통합하고 `docs/audit/audit_report_36.md` 시정 사항(소코반/잠긴문 `SaveV3`, `Planes 5` 고위 제단 불변성, 주문 실패율·연구·MP/숙련, 고유 NPC 플래그/펫 허기, 투명/소원 범위·아티팩트 폭발, 상점 사망 범위/오라클, Turn-0 위조 차단, 미식별 은닉, 비굴착 `Dig` 필터)을 반영한다.

### Stage 6 (P12) 마법 체계 심화 & 대규모 도감 투입 (2026-11-28)

Stage 6 (`P12`, `ADR-P12-01`)은 `Cargo.lock` 변경·외부 크레이트 추가 없이 NetHack 핵심 마법·유틸리티 체계와 대규모 콘텐츠 도감을 구현했다:
- 도감/코드생성: `crates/aihack-content/build.rs` 정적 `std` TOML 검증·코드 생성기와 `items.toml` **130종**(LF SHA-256 `b41be10c0062df65bfd4ca868217a906f2276dc59335698f212d70c975cd493f`)·`monsters.toml` **85종**(LF SHA-256 `a9842fc24763791e2e78885080505812de179446f1e99ff1258d37fdbab1e6f1`, `registry.content_hash()` `"be911e628f7b01b5"`)를 `aihack-core`(`define_item_kinds!`, `define_monster_kinds!`)와 1:1 동기화했다.
- 마법/장신구/전투: `SpellSchool` 7학파·28종 `SpellKind`·마법서(`'r'`) 학습 및 `SPELL_MEMORY_TURNS = 20_000` 기억 감퇴·금속 방어구/방패 실패율(`+25%`/`+15%`, 비무장 고유 주문 0%), 18종 `WandEffect`·`CommandIntent::Wish`(`'z'`/`CURATED_WISHES`), 12종 `RingEffect`·6종 `AmuletEffect`·5종 `Resistances`(`REFLECTION`/`MAGIC_RESISTANCE`/`CONFLICT`/`TELEPORT_CONTROL`/`SEARCHING`), `AmuletLifeSaving` 부활, 크기별 무기 피해·은 특공, 신규 몬스터 패시브 4종, `SaveV3` 엄격 검증 및 레거시 V1 격리, TUI 동적 28주문/소원 메뉴와 Headless 부적/상급 치유 대응을 통합했다.
- 검증: `tests/stage6_p12.rs` (**6 PASS / 0 FAIL**), 102개 테스트 바이너리 **565 PASS / 0 FAIL / 0 ignored**(워크스페이스 561 PASS + ConPTY 단독 재실행 4 PASS), `cargo fmt --check`, `cargo clippy`(0 warnings), `--release` 빌드, `cargo audit`(0 vulnerabilities across 318 deps, 허용 2건), `cargo deny`, 레거시 참조 0건, `scripts/r7_checkpoint.sh`·`scripts/r8_checkpoint.sh` 모두 통과했다. 상세 기록은 `docs/campaign_implementation.md`에 있다.

### Stage 5 (P11) 살아 있는 던전 — 펫 · NPC · 고급 몬스터 AI (2026-11-27)

- 설계 결정 `ADR-P11-01`(`DESIGN_DECISIONS.md`), `spec.md`, `docs/campaign_spec.md`, `tasks/{plan,todo}.md`를 먼저 확정하고 Stage 5(`P11`) 전체를 구현·검증했다.
- `crates/aihack-core`/`aihack-content`/`aihack-ai-contract`/`aihack-llm`: 신규 P11 몬스터·동료·NPC 17종(총 30종) 및 `MonsterPassive` 6종, `CommandIntent::{Chat, Pay}`(`Copy` 유지), optional `tameness`/`pet_xp`/`pet_hunger`/`unpaid`/`shop_debt`/`faction` 필드, `monsters.toml` LF SHA-256 `704e48b35aeb3f3661fdab8f054a31447dd5771713c60b790330581d674c165c` 및 golden `content_hash()` `309a24cc82322f66`, `LlmObservationView < 32,768B` 및 `ActionSpace <= 64`를 동기화했다.
- `crates/aihack-runtime`: `systems/{pets,npc}.rs` 신설 및 시작 펫·우호 자리바꿈·음식 투척 길들이기·성장/진화·저주 회피·상점 절도·계단/분기 동반, `Shopkeeper`/`TemplePriest`/`Oracle`/`Watchman` NPC와 바닥 미결제 상품·`shop_debt`·`Chat`/`Pay`·도둑질 적대화(기존 `Buy`/`Sell` 호환), 고급 몬스터 AI(문 열기·아이템 줍기/착용/물약/완드 사용·사망 드롭·금화/아이템 훔치기+텔레포트·부식·분열·소환·실명 방어 시선 공격·오크 vs 드워프 파벌전), `SaveV3` 엄격 검증 및 레거시 V1 격리를 통합했다.
- `apps/{aihack-tui, aihack-headless}`: TUI `Faction` 색상/Inspect·`DEBT:` HUD·비충돌 `'m'`/`'D'`/`'$'` 메뉴 및 Headless `SurvivalV1` 비적대 비공격·무단 미결제 회피·`Pay` 우선을 반영했다.
- 검증: `tests/stage5_p11.rs` **6 PASS**, `cargo fmt --check`/`clippy -D warnings`/전체 `cargo test -j 2 --workspace --all-targets --locked --no-fail-fast` (**559 PASS / 0 FAIL / 0 ignored**, 101 binaries)/`release` 빌드/`cargo deny`/`cargo audit`/`r7_checkpoint.sh`/`r8_checkpoint.sh`/legacy `rg` 0건 모두 PASS. 커밋/푸시/태그는 미실행.

### Stage 4.5 (P10-Audit-Fix) 감사 보고서 35 시정 (2026-11-27)

- 기준 문서 `ADR-P10-02`(`DESIGN_DECISIONS.md`), `spec.md`, `docs/campaign_spec.md`, `docs/campaign_implementation.md`, `tasks/{plan,todo}.md`를 먼저 동기화한 뒤 `docs/audit/audit_report_35.md`의 `CRIT-01`~`03`, `MAJ-01`~`06`, `MIN-01`~`07`, `GAP-01`을 일괄 시정했다.
- `crates/aihack-runtime` & `aihack-content`: `playing_actions()` `Wait` 우선+Tier 1~3 정렬, `submit()` 거부 시 상태 롤백(`Awaiting* -> Playing` 프롬프트 복귀 예외 보존) 및 선검증 후변이, P9 지형 근접 bump attack·추격 스폰 `Water|Lava` 제외, `UnicornHorn` 종족 보정, `MAX_LUCK(13)` 통일, 미식별 외형 색상/컨테이너/Dip/상점 로그 비누설, `monster_resistances` 스폰/화염완드 면역, `con_regen_reduction()` 및 `Main 2..=5` Room 5 가중치 스폰, `SaveV3` 무결성·치명적 `Hole` 잔류·`Bat` 에너지 클램프·대기/부유 만료 지형 피해, `items.toml`/`monsters.toml` 동기화(LF SHA-256 `2f4e9b632ff68117571f1368a99fb6dbafdc5a058e73f8b6d9d8b3de6780cc56` / `e454e6629f17e85afe6f6124d3965fbfd2baccb3c36df22cefe326219a5dac38`, golden `content_hash()` `d8db553af945fe74`)를 완료했다.
- `crates/aihack-llm` & `apps/{aihack-tui,aihack-headless}`: `LlmObservationView` 미식별 `kind` 생략, `SurvivalV1` `kind_known` 제한, 60×24 13역할 생성 UI(키 충돌 해소·마우스 CTA·동적 스탯), `legal_actions` 기반 TUI 메뉴/`Apply` `.`/`'V'` Invoke/`render_map` 5색/`event_line` 24변형 완전 매치를 구현했다.
- 검증: `tests/audit35_remediation.rs` **9 PASS**, `cargo fmt --check`/`clippy -D warnings`/전체 `cargo test -j 2 --workspace --all-targets --locked --no-fail-fast` (**553 PASS / 0 FAIL / 0 ignored**, 100 binaries)/`release` 빌드/`cargo deny`/`cargo audit`/`r7_checkpoint.sh`/`r8_checkpoint.sh`/legacy `rg` 0건 모두 PASS. 커밋/푸시/태그는 미실행.

### Stage 4 (P10) 성향·종족·신앙·고유 아티팩트·13역할·숙련도(#enhance) (2026-11-27)

- 설계 결정 `ADR-P10-01`(`DESIGN_DECISIONS.md`)·`spec.md`·`docs/campaign_spec.md`·`tasks/{plan,todo}.md` 확정 후 Stage 4(`P10`) 전체를 구현·검증했다.
- `crates/aihack-core`/`aihack-ai-contract`/`aihack-llm`/`aihack-content`: 3성향(`Lawful`/`Neutral`/`Chaotic`), 5종족(`Human`/`Elf`/`Dwarf`/`Gnome`/`Orc` + 고유 내성·암시야), 13역할(`Knight`~`Archeologist`, `Role×Race×Alignment` 조합 검증 및 legacy 4역할 스타터 보존), 무기 5종(`LongSword`/`Katana`/`BattleAxe`/`Quarterstaff`/`BroadSword`, `items.toml` LF SHA-256 `eba715745046d08ef6fba30e5bdd93c6f848c42d6733acbba3b7e65afe591a27`, golden content hash `3aa9021924da9ea1`), 6종 고유 아티팩트(`ARTIFACTS`), 8종 `SkillCategory` × 6등급 `SkillRank`, `Invoke`/`Enhance` 명령·계약·LLM 뷰를 확장했다.
- `crates/aihack-runtime`: `systems/{artifacts,skills}.rs` 신설 및 제단(`Main 3` 동맹 / `Mines 2` 적대)·신앙심(`luck -13..=+13`)·개종·하사·`Excalibur` 분수 담금기·침식 면역/`Sunsword` 광원/`Stormbringer` 흡혈·`'V'` 발동·`#enhance` 수련·SaveV3 엄격 변조 검증을 통합했다.
- `apps/{aihack-tui, aihack-headless}`: 13역할×5종족×3성향 캐릭터 생성 UI, 제단 색상·상세 조회, `'V'`/`'X'` 메뉴·HUD 및 `--role`/`--race`/`--alignment` Headless 빌드를 구현했다.
- 검증: `tests/stage4_p10.rs` **6 PASS**, `p10_cli_build` **1 PASS**, `cargo fmt --check`/`clippy -D warnings`/전체 `cargo test -j 2 --workspace --all-targets --locked --no-fail-fast` (**544 PASS / 0 FAIL / 0 ignored**, 99 binaries)/`release` 빌드/`cargo deny`/`cargo audit`/`r7_checkpoint.sh`/`r8_checkpoint.sh` 모두 PASS. 커밋/푸시/태그는 미실행.

### Stage 3 (P9) 도구·컨테이너·#dip/#engrave·지형/함정 생태계 (2026-11-27)

현재 content registry hash는 `055379afe655af12`다(`items.toml` LF SHA-256 `b45ed709b09768670536e1d6a65e171c1787104ecd3078ee1e696e6470b340a3` 동기화). **P9-1~P9-5**: `ItemClass::Tool`/`ToolAction::Blindfold` 8종 도구(열쇠/자물쇠따개, 곡괭이/매톡 채굴, 오일 램프 시야/연료, 눈가리개/텔레파시, 호루라기, 유니콘 뿔)와 `CommandIntent::Apply`, `Sack`/`BagOfHolding`(BUC 무게 배율·중첩 폭발)/`Chest`(잠금/함정) 및 `EntityLocation::InContainer`·`ContainerPut`/`ContainerTake` 양방향 저장 검증, `PotionWater`/`ScrollBlank` 및 `CommandIntent::Dip`(제단 성수 축복·희석·세척·철제 녹 `erosion 0..=3`·연금술), `CommandIntent::Engrave` `Elbereth`(몬스터 회피·공격/시간 마모·혼란 왜곡), `TileKind::{Fountain, DryFountain, Sink, Water, Lava}`·12종 `TrapKind`·`DeathCause::{Drowning, Lava, Explosion}`·`Drink`를 구현하고 TUI(`a`/`C`/`v`/`E`/`g`)·Headless(`UnicornHorn`/`Lava`)·`tests/stage3_p9.rs`를 연결했다. legacy V1·R9 해시·`LlmObservationView < 32,768` bytes·`ActionSpace <= 64`를 보존하며 전체 검증은 97 test binaries **537 PASS / 0 FAIL / 0 ignored**, `fmt`/`clippy`/`release`/`deny`/`audit`/R7·R8 PASS를 기록했다.

### Stage 2 (P8) 기반 아키텍처 확장 (2026-11-27)

현재 content registry hash는 `cf2b7230608c64d2`다(`items.toml` LF SHA-256 `503687fa5688c986f7669c3ff6fa71ed26dcc9b1455c9b9650e16ffdb18777e3`, `monsters.toml` LF SHA-256 `1c73ddab91eeb8c1852885d6ad886357d341f64fb4aafc937160c79f6a9ee9b0` 동기화). **P8-A**: 콘텐츠 메타데이터·`speed 0..=36`·슬롯 스키마 확장, 방어구 5종/부적 1종/상태이상 물약 6종/일반화 시체(`Corpse`)/`Bat` 추가, `aihack-runtime` 메타데이터 어댑터 및 `aihack-tui` 데이터 주도 렌더링을 적용했다. **P8-B**: 10장비 슬롯·통합 9슬롯 하강 AC·`TakeOff`(`'x'` 메뉴), 에너지 버킷 턴 스케줄러, 6대 능력치(`Str`/`Dex`/`Con`/`Int`/`Wis`/`Cha`), 8플래그 `Resistances`(`Telepathy` 포함)·7종 `StatusTimers`, 일반화 시체(드롭률·부패 `> 50`·내성 부여·트롤 `>= 25` 부활)를 구현했다. **P8-C & P9~P13 훅**: `80×21` Generator v3(`lit_tiles`, 특수 방, BFS 연결성), `BranchGraph::campaign_v3()`, 구조적 `validate_persisted_map`, 캠페인 `SAVE_SCHEMA_VERSION_V3 = 3` 및 P9~P13 optional 훅을 추가하고 legacy V1(`campaign.is_none()`)·`LlmObservationView < 32,768` bytes·`ActionSpace <= 64`를 유지했다. 전체 검증은 96 test binaries **532 PASS / 0 FAIL / 0 ignored**, `fmt`/`clippy`/`release`/`deny`/`audit`/R7·R8 PASS를 기록했다.

### Stage 1 (P7-Fix) 결함 일괄 시정 (2026-11-27)

현재 content registry hash는 `bae2c53403902620`이다(`monsters.toml` 12종 하강 AC 전환, `r7-content.sha256` LF SHA-256 `ff7f0cd1e98550038909f19a395434ecb8057700f5dfc60bef442e74ca949c71` 동기화). `adventurer_template().ac = 10`·`defense = 20 - defender_ac`로 전 모드를 하강 AC(`DEF-01`)로 통일하고 HUD(`AC:<val>`)·생성 화면(`AC: 10`)·정적 스탯 정리·환각 로그(`hallucination_message`, `DEF-09`)를 반영했다. `Inventory`를 52슬롯(`a-z`/`A-Z`)·빈 문자 재사용·만석 스택 병합(`DEF-02`), `ScrollLevelTeleport` 아뮬렛 차단 및 분기 내 텔레포트(`DEF-03`), `HungerState::Weak`/`Fainting`/`DeathCause::Starvation` 및 Headless `hunger <= 150` 섭취(`DEF-04`), 캠페인 전용 자연 HP 회복(`(15 - level).max(5)`, `DEF-05`), 미식별 BUC/인챈트 은닉 및 상점 외형/가격 표시(`DEF-06`), `GameLevel.explored` 기억·TUI `muted` Fog of War·`LlmObservationView` 시야 필터(`DEF-07`), `aihack-content` 24종 통합 매핑 및 `"locked"`/`"dart"`/`"bear"` 레벨 로더(`DEF-08`), 두루마리 BUC 분기 및 `CommandIntent::Identify { scroll, target }` 대상 지정 감정(`ActionSpace.commands` 64상한 유지·전 대상 TUI/legal 노출, `DEF-10`)으로 일괄 시정했다. 전체 검증은 95 test binaries **525 PASS / 0 FAIL / 0 ignored**, `fmt`/`clippy`/`release`/`deny`/`audit`/R7·R8 PASS를 기록했다.

### P7 게임플레이 확장 (2026-11-26)

현재 content registry hash는 `ed9c458bfb906125`이다(`monsters.toml` `Minotaur`/`Dragon` 추가 반영, provenance/SHA-256 manifest 동기화 완료). `TileKind::Altar`(`Main 3`·`Mines 2` 생성 및 비인가 변조 거부), `systems/altar.rs` 공물(`Offer { item }` / `InventoryAction::Offer`, 시체/식량·비식량 보상) 및 제단 위 `Pray` 축복·MP 전량·HP `+6` 회복을 추가했다. `WorldState`/`SavedWorldV1`/`GameSnapshot`/`PlayerObservation` optional `mp`·`max_mp`, 역할별 마나 풀·레벨업 성장·5턴 자연 회복, `SpellKind::{ForceBolt, Heal, Detect}`(`CommandIntent::Cast`)를 연결했다. `appearance.rs`의 전투 RNG 독립 시드 셔플 외형(`appearance_for_kind`)·사용/공물/식별 주문서 자동 식별과 `quantity` 스택(`1..=99`, `Pickup`/`Buy` 병합, 1단위 소비, `Throw` 분리, 무게/점수/저장 검증)을 구현했다. 심층 보스 `Minotaur`(`Mines 2`)·`Dragon`(`Main 6`, `FireBreath` 화염 브레스), `ascension_pursuit_stage` 아뮬렛 귀환 추격·허기 부하, LLM `Offer`/`Cast` 매핑, TUI(`_`, `H`, `D`, `mp`, `<qty>x`, 외형 라벨, `'Z'`/`'O'` 메뉴) 및 Headless `survival-v1` `Heal`/`ForceBolt` 활용까지 통합 완료했다.

### P6 게임플레이 확장 (2026-11-26)

현재 content registry hash는 `aa720d339c7f0c77`이다(`items.toml` 반지 3종·`monsters.toml` `FireAnt` 추가 반영, provenance/SHA-256 manifest 동기화 완료). `ItemClass::Ring`/`EquipmentSlot::Ring`/`RingEffect`와 반지 3종(`RingPoisonResistance`, `RingFireResistance`, `RingProtection`) 및 `Inventory::equipped_ring`(optional serde omission)을 추가하고, `recompute_player_ac`와 `save::validate_inventory`가 갑옷+반지 합산 AC를 검증하며 `Cursed` 반지의 해제·교체·버리기·판매를 차단한다. `MonsterKind::FireAnt`(`a`, `FireOnMelee` 추가 `1d6` 화염 피해)와 독·화염 저항 반지를 연결했다. `TileKind::Shop`을 `Main 2`와 `Mines 1`에 생성(임의 상점 타일 변조 거부)하고 캠페인 골드(초기 `50`, 처치 `difficulty * 25`; legacy 모드 `0`/`difficulty` 보존) 및 `systems/shop.rs` 9종 구매/판매를 구현했다. `PlayerObservation` optional 필드(`gold`, `fire_resistant`, `poison_resistant`), `crates/aihack-llm` wire command 매핑, TUI(`$`/`shop`, `a`/`fire ant`, `=`, `G`/`RES:` HUD, `'P'`/`'T'`/`'$'` 메뉴), Headless `survival-v1` 반지 자동 착용까지 통합 완료했다.

### P5 게임플레이 확장 (2026-11-26)

현재 content registry hash는 `5b9ee4946ebf05d7`이다(`items.toml` 5종·`monsters.toml` 3종 추가 반영). `EntityPayload::Item`에 optional serde `buc`(`Blessed`/`Uncursed`/`Cursed`)·`enchantment`(`-3..=+5`)와 별도 `Entity`/`EntityStore` 접근자를 추가해 `Entity::item()` 5-튜플과 V1 저장/해시를 보존하면서 무기 명중/피해·방어구 AC·물약/주문서 BUC 효과와 `Cursed` 장착 해제/버리기/던지기 금지를 연결했다. `DoorState::Locked`를 추가해 `Mines 2` 입구 `(7, centers[0].y)`에 생성하고 `Kick` 해제 및 `validate_persisted_map` 변조 거부를 구현했다. 독 상태이상(`poison_turns`)·`DeathCause::Poison`, 치료 물약(`PotionCure`)·화염 지팡이(`WandFire`, `2d6+2`), 강화/저주 해제 주문서 3종(`ScrollEnchantWeapon`/`ScrollEnchantArmor`/`ScrollRemoveCurse`), 신규 몬스터 3종(`GiantSpider` 독, `GnollArcher` 직교 원거리, `Troll` 재생), TUI(`POIS:<n>`, `locked door`, BUC/인챈트 라벨, 사인)·Headless `survival-v1` 연동을 완료했다.

### P4 게임플레이 확장 (2026-11-26)

현재 content registry hash는 `f3767a7764223506`이다(`items.toml` 5종·`monsters.toml` 3종 추가 반영). 생성 캠페인 맵은 generator v2로 문(`Door`)·비밀문(`HiddenDoor`)·함정 3종(`Pit`/`Dart`/`Bear`, `Dart`/`Bear` 사인과 Bear 마비 반영)을 배치하며 `campaign_map::validate_persisted_map`으로 정당한 런타임 전이만 허용한다. 제4역할 `Role::Cleric`(`HP 24, hit +3, dmg +1`, `[4] Cleric`, `--role cleric`), 신규 5아이템(`ShortSword`, `Mace`, `ArmorChainMail`, `PotionExtraHealing`, `ScrollCharging`), 신규 3몬스터(`Kobold`, `Orc`, `Ogre`)를 추가하고 기존 11아이템·3몬스터·V1 저장/해시는 그대로 유지했다.

R1~R8 기존 시정과 report 23/24 finding은 `docs/audit/audit_report_24.md`, 후속 remediation, implementation SHA `2519bc8e0ede81c39f46b5778e62a41d4ca66901`의 Actions run `32107862171`에서 역사적으로 종결됐다. report 23의 독립 재감사 대기는 현재 gate가 아니다.

현재 권위는 `docs/audit/audit_report_32.md`다.

Report 32는 Report 31의 implementation summary 후반 false-green 시정과 FIN-F012를 독립 종결했다. report 25 `b732c42d62f295f4d8be64480c1d0a5a440fe738/32650404618`은 partial evidence이고 report 26~30 successor 계보는 historical/technical evidence로 보존한다.

report 27~29 evidence는 각 remediation 문서에 역사적/technical evidence로 보존한다. report 30 technical successor SHA `ed02dbff3911194e1c4aaaf9b989e5bd41c1b80a`의 Actions `32733235414`에서 submit-only visibility, external compile, Report 29 regression, 전체 gate와 clean same-SHA 양 OS actual bundle이 Verified됐고 Report 31이 이 기술/API 경계를 독립 확인했다.

Report 31 시정은 summary 1·10·11절 current exact-one과 predecessor lifecycle generic negative gate를 구현했고 successor `8c042d48/32741917348`에서 clean same-SHA 양 OS actual bundle까지 Verified된 historical closure다.

Report 32가 current HEAD `8045249`의 commit date `2026-08-25`와 modification period end `2026-08-24` 불일치로 R32-DBG-F001/FIN-F015를 열었다. Notice ID/period, metadata/build/verifier/checkpoint/tests의 2026-08-25 원자 동기화와 actual HEAD-date 조기 gate는 전체 local quality gate 453 tests까지 PASS했다. candidate `57d8108a`의 381-entry source ZIP·9-entry clean Windows actual bundle도 PASS했다. 최종 verification authority는 이 문서를 포함한 current final `headSha`의 clean Windows 결과와 동일 SHA GitHub Actions Ubuntu/Linux·Windows completed-success record다. 후속 독립 PASS와 별도 게시 승인 전에는 전체 program 또는 외부 게시 가능 상태로 올리지 않는다.

실제 model provider smoke는 필수 release gate가 아니다. 최종 통합에서 추가 호환성 증거가 반드시 필요할 때만 localhost OpenAI-compatible 임시 adapter를 통해 원격 provider를 선택 검증한다.

## 2. 전체 런타임 흐름

```text
TUI / Headless / LLM adapter
        |
        v
Observation + ActionSpace
        |
        v
CommandIntent
        |
        v
GameSession::submit()
  -> validate revision/state/action
  -> create TurnTransaction
  -> apply player/tile/monster/status/death systems
  -> validate 6 world invariants
  -> commit events
  -> hash snapshot
        |
        +--> Observation
        +--> ReplayLineV1
        +--> presentation-only LLM request
```

LLM은 마지막 presentation branch에서만 호출한다. core turn은 LLM 응답을 기다리지 않는다.

## 3. 시스템 분해와 파일 책임

### 3.1 R5 현재 구조와 compatibility facade

| 경로 | 현재 책임 |
| --- | --- |
| `crates/aihack-core/src/*` | 순수 domain, 결정론 규칙, generic state/save/transaction primitive |
| `crates/aihack-content/src/*` | embedded schema, canonical item ID-kind/glyph, TOML asset, registry 검증 |
| `crates/aihack-ai-contract/src/*` | read-only Observation/ActionSpace/ClientRevision 계약 |
| `crates/aihack-llm/src/*` | loopback transport, strict response validation, bounded worker, provider fallback와 R6 decision scaffold |
| `crates/aihack-runtime/src/*` | content-aware read-only world/session, crate-internal mutating system primitive, public atomic submit, feature-gated test helper, production score pair, projection, bounded save/replay `ArtifactStore` I/O |
| `apps/aihack-tui/src/*` | Observation render, 합성 Release 비신뢰·500ms quiet+2회 연속 queue-idle transition gesture dispatcher, render-derived CTA geometry, terminal lifecycle, `aihack` binary |
| `apps/aihack-headless/src/*` | policy 실행, normalized/file-identity replay guard, report/replay CLI, `aihack-headless` binary |
| `src/*` | 승인된 read-only/query·submit과 score/vision path, opt-in compatibility test helper만 유지하는 root facade |
| `tests/support/*` | 공개 필드 대입을 대체하는 fixture builder |

### 3.2 R5 구현 workspace

| crate/app | 허용 의존 |
| --- | --- |
| root `aihack` facade | core/content/AI/LLM/TUI read API와 runtime `testing` feature를 compatibility test host에서만 re-export; mutating systems re-export 금지 |
| `aihack-core` | serde, thiserror, rand |
| `aihack-content` | aihack-core ID/domain contract, serde, toml |
| `aihack-ai-contract` | aihack-core read-only DTO |
| `aihack-llm` | aihack-ai-contract, reqwest 0.13.4 blocking/json |
| `aihack-runtime` | core, content, AI contract; `GameClient` 구현과 save/bootstrap |
| `aihack-tui` | runtime, AI contract, LLM, ratatui, crossterm |
| `aihack-headless` | runtime, AI contract |

core Cargo manifest에 ratatui, crossterm, HTTP client가 나타나면 R5 실패다.

## 4. 경계 계약 요약

- mutable entry: `GameSession::submit(CommandIntent) -> TurnOutcome` 한 개
- read entries: snapshot, observation (내부 action_space 포함), seed, turn, run_state
- content entry: `ContentRegistry::from_embedded() -> Result<ContentRegistry, ContentError>`
- LLM entry: `LocalLlmService::request(context, kind)`
- replay truth: command, deterministic outcome, snapshot hash
- presentation truth: narrative, rationale, soft verdict
- stale response: request revision과 current revision이 다르면 폐기

자세한 타입은 `spec.md` 9절을 그대로 사용한다.

## 5. 알고리즘 메모

### 5.1 Turn transaction

1. session revision을 캡처한다.
2. 현재 action space에 command가 있는지 검사한다.
3. working state에 시스템을 순서대로 적용한다.
4. invariant 6개를 검사한다.
5. 오류가 있으면 working state와 RNG draw를 폐기한다.
6. 오류가 없으면 event log, world, RNG, turn을 한 번에 commit한다.

R2 구현에서는 behavior와 snapshot field order를 바꾸지 않는다. hash 변경이 발생하면 R2 gate는 실패다.

### 5.2 Content hash

- items, monsters, levels를 ID 오름차순으로 정렬한다.
- canonical JSON으로 serialize한다.
- FNV-1a 64-bit를 적용해 16자리 lowercase hex를 만든다.
- 같은 embedded content는 platform과 실행 순서에 관계없이 같은 hash를 가져야 한다.

### 5.3 LLM revision validation

```text
response.request_id == request.request_id
response.revision.turn == session.turn()
response.revision.snapshot_hash == session.snapshot().stable_hash()
proposal.action in session.action_space()
```

네 조건 중 하나라도 false면 status는 Invalid 또는 Stale이며 `submit`을 호출하지 않는다.

### 5.4 1000-turn run

`survival-v1`은 `spec.md` 12절 우선순위를 사용한다. submitted command가 reject되면 같은 turn에서 다음 legal candidate를 시도하며, 한 turn 최대 시도는 16회다. 16회 안에 accepted command가 없으면 report는 `NoAcceptedAction`으로 실패한다.

## 6. 동결된 공식

```text
attack_roll = d20 + attacker.hit_bonus + weapon.hit_bonus
defense = 10 + defender.ac
hit = attack_roll >= defense
damage = max(1, damage_roll + attacker.damage_bonus - defender.damage_reduction)
vision_radius = 8
trap_pit_damage = 3
```

리팩터링 Task는 이 공식을 변경하지 않는다.

## 7. 구현 Task

각 Task는 단독 세션에서 완료 가능한 크기다. Task 종료 시 지정 검증이 통과하지 않으면 다음 Task로 진행하지 않는다.

### Task R0-1: 제품·gap·실행 계약

**설명:** v0.3.0 목표, typed contract, gap과 구현 Task를 폐쇄한다.

**수용 기준:**

- [x] 목표·성공·비목표와 DEC ID가 동결됨
- [x] 모든 active gap이 Task와 SC ID에 매핑됨
- [x] Task별 파일, 선행, 수용 기준, 검증 명령이 정의됨

**검증:** `audit_roadmap.md` R0 3.2의 SC/Task ID 검사
**선행:** 없음
**파일:** `spec.md`, `IMPLEMENTATION_SUMMARY.md`, `GAP_CLOSURE_ROADMAP.md`
**범위:** M, 문서 3개

### Task R0-2: 결정·UI·빌드 계약

**설명:** architecture decision, LLM UI state, 현재/target build 명령을 동기화한다.

**수용 기준:**

- [x] ADR-0021..ADR-0027에 context/decision/alternatives/consequences가 있음
- [x] CTA ID, 활성 조건, 결과, degraded state가 정의됨
- [x] 현재와 target 명령·artifact·CI가 분리됨

**검증:** `audit_roadmap.md` R0 3.4의 항목 2, 3, 7, 9, 10
**선행:** R0-1
**파일:** `DESIGN_DECISIONS.md`, `designs.md`, `BUILD_GUIDE.md`
**범위:** M, 문서 3개

### Task R0-3: 출처·탐색·감사 계약

**설명:** README, changelog, provenance, compatibility template, final audit를 동기화한다.

**수용 기준:**

- [x] 공식 3.6.7 source URL과 SHA-256이 기록됨
- [x] Unknown/Reviewed/Approved/Blocked의 runtime 규칙이 정의됨
- [x] README와 changelog가 구현 미완료를 명시함
- [x] R0 자동·수동 문서 감사가 PASS

**검증:** `audit_roadmap.md` R0 3.1..3.4 전체, `DOCUMENTATION_AUDIT_REPORT.md`
**선행:** R0-2
**파일:** `PROVENANCE.md`, `docs/compatibility/README.md`, `README.md`, `CHANGELOG.md`, `audit_roadmap.md`
**범위:** M, 문서 5개

### Task R1-1: Rust와 dependency baseline 고정

**설명:** toolchain과 UI dependency를 검증된 한 계열로 고정한다.

**수용 기준:**

- [x] `rust-toolchain.toml`은 channel 1.94.1
- [x] Cargo package에 `rust-version = "1.94"`와 `default-run = "aihack"`
- [x] ratatui 0.30, crossterm 0.29
- [x] `cargo tree -d`에 crossterm 중복 0건

**검증:**

```bash
cargo metadata --locked --no-deps --format-version 1
cargo tree -d
cargo check --workspace --all-targets --locked
```

**선행:** R0-3
**파일:** `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`
**범위:** M, 3개

### Task R1-2: 빌드 스크립트 fail-fast

**설명:** test와 artifact 검증이 없는 성공 출력을 제거한다.

**수용 기준:**

- [x] `--test`는 locked test 실행
- [x] debug/release build는 `--locked` 사용
- [x] 두 binary 중 하나라도 없으면 exit code 1
- [x] Linux/Windows script 동작 계약 동일

**검증:**

```bash
./build.sh --test
test -x output/aihack
test -x output/aihack-headless
```

Windows는 `build.bat --test` 후 두 exe 존재를 확인한다.

**선행:** R1-1
**파일:** `build.sh`, `build.bat`, `tests/build_contract.rs`
**범위:** M, 3개

### Task R1-3: CI quality gate

**설명:** Linux와 Windows에서 동일한 locked gate를 자동 실행한다.

**수용 기준:**

- [x] push와 pull request에서 실행하도록 구성
- [x] fmt, clippy -D warnings, all-target tests, release build 포함
- [x] Ubuntu/Windows에서 각 플랫폼 release packaging script를 실제 실행
- [x] lockfile 변경 여부를 job 종료 시 확인
- [x] cargo-audit 0.22.1, cargo-deny 0.19.4를 pinned install
- [x] vulnerability, license, source, crossterm duplicate gate 포함
- [x] Linux/Windows 원격 CI green 및 실패 단계 로그 확인 — `b9bd680200d82b20d7c9ba961a2758caa3d49e16`, Actions run `29886410221`

**검증:**

- workflow YAML parse
- 로컬에서 workflow와 동일한 5개 명령 통과

**선행:** R1-2
**파일:** `.github/workflows/ci.yml`, `deny.toml`, `BUILD_GUIDE.md`
**범위:** S, 3개

### Checkpoint R1

- [x] SC-BUILD-01 PASS (R1 local audit 통과)
- [x] SC-BUILD-02 PASS — 동일 SHA Linux/Windows quality gate와 release bundle PASS (`29886410221`)
- [x] README quick start를 default-run 계약에 맞춤
- [x] package/version 상태가 문서와 일치

### Task R2-1: GameSession 캡슐화

**설명:** session 필드를 private으로 만들고 query API와 test builder를 도입한다.

**진행 상태 (2026-07-15):** 완료. `meta`, `rng`, `turn`, `state`, `world`, `event_log`은 crate 외부에서 보이지 않게 전환했고, `seed()`, `turn()`, `run_state()`, `event_log()`, `world()` 읽기 API를 제공한다. headless/TUI 생산 경로와 integration test 조회는 이 API를 사용하며, 특수 상태 구성은 저장 스키마 기반 `aihack::testing::SessionBuilder` fixture 경계에서만 수행한다.

**수용 기준:**

- [x] 외부 module의 session field 직접 대입 0건
- [x] seed, turn, state, snapshot, observation getter 존재
- [x] 기존 save/load와 TUI 동작 유지
- [x] test fixture는 builder로만 상태 구성

**검증:**

```bash
rg -n "session\.(meta|rng|turn|state|world|event_log)\s*=" src tests
cargo test -p aihack --locked --test save_load --test ui_runtime_smoke
```

첫 명령 결과는 `tests/support` 내부 허용 목록 외 0건이다.

**선행:** R1 checkpoint
**현재 파일:** `crates/aihack-runtime/src/session.rs`, `crates/aihack-runtime/src/save.rs`, `tests/support/session_builder.rs`, `tests/support/mod.rs`
**범위:** M, 4개

### Task R2-2: GameWorld 캡슐화와 invariant

**설명:** world public field 변경을 typed API로 교체하고 6개 invariant를 검사한다.

**진행 상태 (2026-07-15):** 완료. `WorldInvariantError` 6종과 `InvariantReport`를 도입했고, 정상 fixture와 save-schema로 구성한 각 위반 상태를 `tests/world_invariants.rs`로 검증한다. `GameWorld.levels`, `entities`, `inventory`와 status·score·식별·사망원인·player identity 필드는 crate 외부 비공개이며, 조회는 `levels()`, `entities()`, `inventory()` 및 typed getter로 제공한다. integration test의 상태 변경은 `aihack::testing::SessionBuilder`를 통해 저장 스키마를 재구성한다. 모든 submit은 transaction validation을 거쳐 invariant 오류 시 원본 world/turn/RNG/snapshot을 유지한다.

**수용 기준:**

- [x] `WorldInvariantError` 6종 구현
- [x] accepted turn마다 `InvariantReport.checked == 6`
- [x] UI/LLM/test에서 world field 직접 대입 0건
- [x] invariant failure는 no-commit/no-turn

**검증:**

```bash
cargo test -p aihack --locked --test world_invariants
cargo test -p aihack --locked --test levels --test inventory --test save_load
```

**선행:** R2-1
**현재 파일:** `crates/aihack-runtime/src/world.rs`, `crates/aihack-core/src/world.rs`, `crates/aihack-core/src/invariant.rs`, `tests/world_invariants.rs`
**범위:** M, 4개

### Task R2-3: submit transaction 분리

**설명:** `accept_turn`의 mutation을 prepare, validate, commit 단계로 나눈다.

**진행 상태 (2026-07-15):** 구현 및 동작 검증 완료. `TurnTransaction`이 cloned working copy에서 명령을 적용하고, 6개 invariant를 검증한 뒤에만 원본 session을 교체한다. invariant 오류는 `accepted=false` outcome으로 projection하며 turn, snapshot hash, RNG state를 보존한다. 기존 AwaitingDirection의 reject 후 Playing 복귀 계약도 유지한다.

**수용 기준:**

- [x] `TurnTransaction` 구현
- [x] player/monster/status/death 순서 유지
- [x] 기존 golden hash 유지
- [x] reject와 invariant error에서 RNG draws 유지
- [x] accepted-bool `TurnOutcome` replay wire shape와 save/load continuation 유지

**검증:**

```bash
cargo test -p aihack --locked --test combat --test monster_ai --test replay
cargo test -p aihack --locked --test golden_phase8_rules
```

**선행:** R2-2
**현재 파일:** `crates/aihack-runtime/src/session.rs`, `crates/aihack-runtime/src/transaction.rs`, `crates/aihack-core/src/rng.rs`, `tests/transaction.rs`, `tests/replay.rs`
**범위:** M, 5개

### Checkpoint R2

- [x] SC-CORE-01 PASS (R2 local gate: UI/LLM/integration test의 직접 대입 0건)
- [x] SC-CORE-02 PASS (accepted command transaction validation, invariant 오류 no-commit)
- [x] Phase 20 baseline hash 유지 (P8-G01..G20, replay/save regression 통과)
- [x] public mutable state type-level 완전 은닉

### Task R3-1: Content schema와 validator

**설명:** panic 기반 TOML parsing을 typed error와 registry validation으로 교체한다.

**상태:** 구현 완료. `ContentRegistry`는 schema v1 embedded TOML을 `OnceLock`으로 한 번 parse·검증하며 canonical FNV-1a hash를 제공한다. malformed/injected content의 session bootstrap은 R3-4에서 `ContentError`로 반환한다.

**수용 기준:**

- [x] ContentError 6종 구현
- [x] duplicate ID, unknown reference, invalid dice/coordinate 테스트
- [x] schema_version 1
- [x] canonical content hash 안정

**검증:**

```bash
cargo test -p aihack --locked --test content_validation
cargo test -p aihack --locked --test data_loading
```

**선행:** R2 checkpoint
**현재 파일:** `crates/aihack-content/src/schema.rs`, `crates/aihack-content/src/lib.rs`, `crates/aihack-core/src/error.rs`, `tests/content_validation.rs`
**범위:** M, 4개

### Task R3-2: Item과 monster registry 실연결

**설명:** hardcoded factory가 registry definition을 사용하게 한다.

**상태:** 구현 완료. `item_data`와 `monster_template`은 registry ID 조회 및 typed conversion을 사용한다. R3-4의 injected registry 경로는 초기 entity 생성에도 같은 registry를 사용한다.

**수용 기준:**

- [x] dagger/jackal 값이 TOML에서 생성
- [x] unknown ID는 ContentError
- [x] 기존 combat/item golden test 유지
- [x] runtime에서 `load_items/load_monsters` 중복 parsing 0회

**검증:**

```bash
cargo test -p aihack --locked --test items --test combat --test monster_ai
cargo test -p aihack --locked --test content_runtime
```

**선행:** R3-1
**현재 파일:** `crates/aihack-content/src/schema.rs`, `crates/aihack-runtime/src/domain/item.rs`, `crates/aihack-runtime/src/domain/monster.rs`, `crates/aihack-runtime/src/domain/entity.rs`, `tests/content_runtime.rs`
**범위:** M, 5개

### Task R3-3: Level registry 실연결

**설명:** main:1과 main:2를 TOML level definition에서 생성한다.

**상태:** 구현 완료. level map, player start, stairs 및 TOML에 선언된 monster/item 배치는 registry definition에서 생성하며, bootstrap 오류는 R3-4에서 fallible result로 전환됐다.

**수용 기준:**

- [x] 시작 위치, stairs, door, monster, item이 registry에서 생성
- [x] map bounds와 stairs pair 검증
- [x] 왕복 후 level state 유지
- [x] hardcoded fixture는 test builder로 이동

**검증:**

```bash
cargo test -p aihack --locked --test map --test levels --test stairs
cargo test -p aihack --locked --test content_runtime
```

**선행:** R3-2
**현재 파일:** `crates/aihack-content/src/schema.rs`, `crates/aihack-content/src/data/levels/main_2.toml`, `crates/aihack-runtime/src/world.rs`, `tests/content_runtime.rs`
**범위:** M, 4개

### Task R3-4: Content bootstrap 오류 경계 정렬

**설명:** embedded content 검증 실패가 `GameSession`/world bootstrap에서 panic이 아니라 `ContentError`로 반환되도록 전환하고, public registry API를 `spec.md` 9.3 계약과 정렬한다.

**수용 기준:**

- [x] malformed/injected content에서 fallible session/world bootstrap이 `Err(ContentError)`를 반환
- [x] TUI/headless production registry 생성 경로에 `expect`/`panic!` 0건
- [x] `from_toml_sources`의 test/import public boundary 이유를 `spec.md`에 기록
- [x] `ContentRegistry` String ID와 query surface를 `spec.md` 9.3 계약에 일치

**검증:**

```bash
cargo test -p aihack --locked --test content_validation --test content_runtime
rg -n 'registry\(\).*expect|try_item_data\(kind\)\.expect|try_monster_template\(kind\)\.expect' \
  src/core src/data src/domain
```

**선행:** R3-1..R3-3
**현재 파일:** `crates/aihack-content/src/schema.rs`, `crates/aihack-content/src/lib.rs`, `crates/aihack-runtime/src/session.rs`, `crates/aihack-runtime/src/world.rs`, `crates/aihack-runtime/src/domain/item.rs`, `crates/aihack-runtime/src/domain/monster.rs`, `tests/content_validation.rs`, `tests/content_runtime.rs`
**범위:** M, 8개

### Checkpoint R3

- [x] SC-DATA-01 PASS (R3-4 완료)
- [x] registry parse는 process당 1회
- [x] content hash 3회 동일
- [x] injected invalid content 검증 path panic 0건
- [x] production bootstrap invalid content path panic 0건

### Task R4-1: Headless policy와 report

**설명:** wait-only loop를 policy 기반 accepted-turn runner로 교체한다.

**수용 기준:**

- [x] `wait-v1`, `survival-v1`, `replay-file` 지원
- [x] replay-file은 `--replay-in` 필수이며 input/output canonical path 충돌 거부
- [x] report에 requested/accepted/submitted/final state/hash 포함
- [x] `--turns`는 absolute target turn, load run accepted 수는 target-current
- [x] save/load/replay/report path traversal와 symlink escape 거부
- [x] 16회 안에 accepted action이 없으면 명시적 실패
- [x] GameOver 조기 종료를 성공으로 출력하지 않음

**검증:**

```bash
cargo test -p aihack --locked --test headless_policy
cargo run --locked -p aihack-headless --bin aihack-headless -- --seed 42 --turns 1000 --policy survival-v1
```

**선행:** R3 checkpoint
**현재 파일:** `apps/aihack-headless/src/main.rs`, `apps/aihack-headless/src/lib.rs`, `crates/aihack-runtime/src/save.rs`, `tests/headless_policy.rs`, `tests/headless_paths.rs`
**범위:** M, 5개

### Task R4-2: 실제 장기 결정론 테스트

**설명:** 세 seed에서 실제 accepted turn 1000개와 반복 hash를 검증한다.

**수용 기준:**

- [x] seed 42, 7, 1234 모두 accepted_turns 1000
- [x] 각 seed 3회 hash 동일
- [x] 실패 report에 seed, turn, command index 포함
- [x] save/load continuation이 direct run과 동일

**검증:**

```bash
cargo test -p aihack --locked --test long_run --release
cargo test -p aihack --locked --test save_load --test replay
```

**선행:** R4-1
**파일:** `tests/long_run.rs`, `tests/release_candidate.rs`, `tests/save_load.rs`, `tests/replay.rs`
**범위:** M, 4개

### Checkpoint R4

- [x] SC-TEST-01 PASS (`tests/long_run.rs`: three seeds × three deterministic runs)
- [x] SC-TEST-02 PASS (`tests/save_load.rs`, `tests/replay.rs`)
- [x] 기존 release_candidate의 조기 사망 성공 기준 제거
- [x] long-run report 3개 생성 (`runtime/reports/r4-seed-{42,7,1234}.json`, ignored runtime artifacts)

### Task R5-1: Core와 content crate 추출

**설명:** behavior 변경 없이 core와 content를 workspace crate로 이동한다.

**수용 기준:**

- [ ] `aihack-core`에 UI/HTTP dependency 0건
- [ ] `aihack-content`가 registry를 소유
- [ ] public API fixture와 hash 유지
- [ ] 기존 integration tests 경로만 조정

**검증:**

```bash
cargo tree -p aihack-core
cargo test --workspace --locked
```

**선행:** R4 checkpoint

이동 slice는 순서를 바꾸지 않는다. `source -> target`은 한 파일 이동으로 계산하며 각 slice 뒤 `cargo check --workspace --all-targets --locked`를 실행한다.

**진행 상태 (R5-1):** 완료. R5-1A workspace skeleton과 `action`/`ids`/`position`/`rng`/`GameMeta`/`RunState`/`SnapshotHash`/`TurnOutcome`, `tile`/`combat`/`player`/`status`, `inventory`, item 및 monster 데이터 계약, `error`, `event`, `map`, `level`, `EntityStore` 저장·조회·변이 본체, world invariant 계약·검증, score·luck·hallucination 규칙, map 기반 LOS·가시 타일 계산, door 상태 전이, hidden tile reveal, combat 주사위·피해 계산을 `aihack-core`로 옮겼다. `WorldState<E>`, generic save DTO, `SessionState<W>`, cloned working-copy transaction과 death run-state 결정도 core가 소유한다. root의 `EntityStore`는 embedded content를 조회하는 기본 item/monster 생성 API만 호환 wrapper로 유지하고, root `GameWorld`는 content bootstrap 및 runtime adapter를 제공한다. content의 `LevelData`는 core `MapLayout` trait을 구현하고 world는 content layout iterator를 adapter로 전달한다. `aihack-content`가 schema Rust 파일, embedded registry, TOML asset을 물리적으로 단독 소유하고 item/monster 변환, level tile override, typed spawn plan을 제공하며 contract test로 schema v1, 필수 ID, hash `c491b83c6f499a62`를 검증한다. root `data`와 item/monster factory는 compatibility facade다. 기본 world fixture도 fallible production bootstrap으로 단일화해 content 검증을 우회하지 않는다. `tests/workspace_boundaries.rs`가 core의 UI/HTTP 무의존, content→core 단방향, content physical ownership 및 entity 저장소의 content-factory 무의존을 회귀 검사한다. core dependency tree, content/save/hash regression, headless CLI smoke를 통과했다.

| Slice | 파일, 최대 5개 |
| --- | --- |
| R5-1A | `Cargo.toml`, `crates/aihack-core/Cargo.toml`, `crates/aihack-core/src/lib.rs`, `crates/aihack-content/Cargo.toml`, `crates/aihack-content/src/lib.rs` |
| R5-1B | `src/core/action.rs -> crates/aihack-core/src/action.rs`, `src/core/error.rs -> crates/aihack-core/src/error.rs`, `src/core/event.rs -> crates/aihack-core/src/event.rs`, `src/core/ids.rs -> crates/aihack-core/src/ids.rs`, `src/core/position.rs -> crates/aihack-core/src/position.rs` |
| R5-1C | `src/core/rng.rs -> crates/aihack-core/src/rng.rs`, `src/core/save.rs -> crates/aihack-core/src/save.rs`, `src/core/session.rs -> crates/aihack-core/src/session.rs`, `src/core/snapshot.rs -> crates/aihack-core/src/snapshot.rs`, `src/core/turn.rs -> crates/aihack-core/src/turn.rs` |
| R5-1D | `src/core/world.rs -> crates/aihack-core/src/world.rs`, `src/core/invariant.rs -> crates/aihack-core/src/invariant.rs`, `src/core/transaction.rs -> crates/aihack-core/src/transaction.rs`, `src/core/policy.rs -> crates/aihack-core/src/policy.rs`, `src/core/mod.rs -> crates/aihack-core/src/core.rs` |
| R5-1E | `src/domain/combat.rs -> crates/aihack-core/src/domain/combat.rs`, `src/domain/entity.rs -> crates/aihack-core/src/domain/entity.rs`, `src/domain/inventory.rs -> crates/aihack-core/src/domain/inventory.rs`, `src/domain/item.rs -> crates/aihack-core/src/domain/item.rs`, `src/domain/level.rs -> crates/aihack-core/src/domain/level.rs` |
| R5-1F | `src/domain/map.rs -> crates/aihack-core/src/domain/map.rs`, `src/domain/mod.rs -> crates/aihack-core/src/domain/mod.rs`, `src/domain/monster.rs -> crates/aihack-core/src/domain/monster.rs`, `src/domain/player.rs -> crates/aihack-core/src/domain/player.rs`, `src/domain/status.rs -> crates/aihack-core/src/domain/status.rs` |
| R5-1G | `src/domain/tile.rs -> crates/aihack-core/src/domain/tile.rs`, `src/systems/combat.rs -> crates/aihack-core/src/systems/combat.rs`, `src/systems/death.rs -> crates/aihack-core/src/systems/death.rs`, `src/systems/doors.rs -> crates/aihack-core/src/systems/doors.rs`, `src/systems/items.rs -> crates/aihack-core/src/systems/items.rs` |
| R5-1H | `src/systems/mod.rs -> crates/aihack-core/src/systems/mod.rs`, `src/systems/monster_ai.rs -> crates/aihack-core/src/systems/monster_ai.rs`, `src/systems/movement.rs -> crates/aihack-core/src/systems/movement.rs`, `src/systems/projectiles.rs -> crates/aihack-core/src/systems/projectiles.rs`, `src/systems/score.rs -> crates/aihack-core/src/systems/score.rs` |
| R5-1I | `src/systems/stairs.rs -> crates/aihack-core/src/systems/stairs.rs`, `src/systems/traps.rs -> crates/aihack-core/src/systems/traps.rs`, `src/systems/vision.rs -> crates/aihack-core/src/systems/vision.rs` |
| R5-1J | `src/data/mod.rs -> crates/aihack-content/src/registry.rs`, `src/data/schema.rs -> crates/aihack-content/src/schema.rs`, `src/data/items.toml -> crates/aihack-content/src/data/items.toml`, `src/data/monsters.toml -> crates/aihack-content/src/data/monsters.toml` |
| R5-1K | `src/data/levels/main_1.toml -> crates/aihack-content/src/data/levels/main_1.toml`, `src/data/levels/main_2.toml -> crates/aihack-content/src/data/levels/main_2.toml` |

**범위:** 11개 sequential slice, 각 S 또는 M, slice당 5개 이하

### Task R5-2: AI contract와 adapter app 추출

**설명:** Observation/ActionSpace를 AI contract crate로, TUI/headless를 app으로 이동한다.

**진행 상태 (R5-2A~H):** 완료. `aihack-ai-contract`, `aihack-llm`, `aihack-runtime`, `apps/aihack-tui`, `apps/aihack-headless` workspace package를 생성했다. contract는 현재 turn과 snapshot hash를 담는 `ClientRevision`, `Observation`/`ActionSpace` 및 관련 DTO·read-only action type을 공개하며 mutable world/session은 노출하지 않는다. LLM의 decision/narrative request·fallback·provider 정책은 `aihack-llm`으로 이동했고, `GameSession::submit`을 호출하는 `execute_suggestion`만 compatibility adapter에 남긴다. `aihack-runtime`은 content-aware `EntityStore`, item/monster factory, content bootstrap, `GameWorld`, 모든 system adapter, observation projection, snapshot/hash, cloned transaction orchestration, 저장·replay I/O와 구체 `GameSession`을 소유한다. TUI는 `GameClient`를 확장한 저장·새 게임용 `TuiClient` trait object를 보유하고, headless policy는 generic `GameClient`만 소비한다. 두 app manifest는 root facade와 `aihack-core`를 직접 의존하지 않는다. production binary 소유권은 각 app package로 이동했고 root package는 기존 module path와 integration test를 유지하는 compatibility facade로 축소했다. transport/config의 실제 local provider 동작은 R6-1 범위이므로 아직 구현하지 않았다.

**수용 기준:**

- [x] AI contract는 mutable core type export 금지
- [x] TUI와 headless가 `GameClient`만 사용
- [x] binary 이름과 CLI 유지
- [x] save/replay 경로 유지

**검증:**

```bash
cargo test --workspace --all-targets --locked
cargo run --locked --bin aihack -- --seed 42
cargo run --locked -p aihack-headless --bin aihack-headless -- --seed 42 --turns 1000 --policy survival-v1
```

**선행:** R5-1

| Slice | 파일, 최대 5개 |
| --- | --- |
| R5-2A | `crates/aihack-ai-contract/Cargo.toml`, `src/lib.rs`, `crates/aihack-llm/Cargo.toml`, `src/lib.rs`, `apps/aihack-tui/Cargo.toml` |
| R5-2B | `src/core/observation.rs -> crates/aihack-ai-contract/src/observation.rs`, `crates/aihack-ai-contract/src/action_space.rs`, `crates/aihack-ai-contract/src/llm.rs` |
| R5-2C | `src/llm/mod.rs -> crates/aihack-llm/src/contract.rs`, `src/llm/decision.rs -> crates/aihack-llm/src/decision.rs`, `src/llm/narrative.rs -> crates/aihack-llm/src/narrative.rs`, `crates/aihack-llm/src/config.rs`, `crates/aihack-llm/src/transport.rs` |
| R5-2D0 | `crates/aihack-runtime/Cargo.toml`, `src/lib.rs`, `src/client.rs`, `src/domain/{entity,item,monster}.rs`, `tests/{game_client_contract,entity_store_contract}.rs`, root workspace manifest |
| R5-2D | `src/main.rs -> apps/aihack-tui/src/main.rs`, `apps/aihack-tui/src/lib.rs`, `src/ui/tui/mod.rs -> apps/aihack-tui/src/app.rs`, `src/ui/mod.rs -> apps/aihack-tui/src/ui.rs` |
| R5-2E | `src/ui/tui/config.rs -> apps/aihack-tui/src/config.rs`, `src/ui/tui/effects.rs -> apps/aihack-tui/src/effects.rs`, `src/ui/tui/input.rs -> apps/aihack-tui/src/input.rs`, `src/ui/tui/labels.rs -> apps/aihack-tui/src/labels.rs`, `src/ui/tui/layout.rs -> apps/aihack-tui/src/layout.rs` |
| R5-2F | `src/ui/tui/render_map.rs -> apps/aihack-tui/src/render_map.rs`, `src/ui/tui/render_panels.rs -> apps/aihack-tui/src/render_panels.rs`, `src/ui/tui/theme.rs -> apps/aihack-tui/src/theme.rs`, `src/ui/tui/viewport.rs -> apps/aihack-tui/src/viewport.rs` |
| R5-2G | `apps/aihack-headless/Cargo.toml`, `apps/aihack-headless/src/lib.rs`, `src/bin/aihack-headless.rs -> apps/aihack-headless/src/main.rs` |
| R5-2H | root `src/lib.rs` compatibility facade, root `Cargo.toml`에서 default-run 제거/default-members 설정, `apps/aihack-tui/Cargo.toml`에 default-run 이동 |

각 slice 뒤 compile, 마지막 slice 뒤 전체 workspace test와 R4 hash 비교를 실행한다. root `tests/**`는 facade를 통해 기존 test target으로 유지하며 R5에서 test 의미를 바꾸지 않는다.

**범위:** 8개 sequential slice, 각 S 또는 M, slice당 5개 이하

### Checkpoint R5

**2026-07-17 종료 노트:** R5 구현 slice는 완료됐다. core는 순수 도메인 계약·결정론 규칙·generic state/save/transaction primitive를, content는 embedded schema와 registry를, runtime은 content-aware entity/world/bootstrap·system adapter·projection·저장 I/O·구체 `GameSession`을 소유한다. `audit_report_9.md`가 보고서 8의 IMP-F008 시정과 R1~R5 전체 회귀를 PASS로 종결했다. R6~R8은 시작하지 않았다.

- [x] SC-ARCH-01 PASS (`audit_report_6.md`)
- [x] workspace dependency 방향 PASS
- [x] binary CLI compatibility PASS
- [x] core dependency tree에 TUI/HTTP 0건
- [x] R4 hash 유지

### Task R6-1: Local LLM transport와 narrative

**설명:** loopback OpenAI-compatible endpoint를 reqwest blocking worker 1개로 호출하고 강제 timeout/fallback을 구현한다.

**진행 상태 (2026-07-17):** 구현 및 local gate 완료. endpoint·resolve 결과를 loopback으로 제한하고 연결 주소를 client에 고정했으며 redirect/system proxy를 비활성화했다. narrative 요청은 전용 worker 1개와 capacity 16 request/response channel을 사용한다. request/response 크기, timeout, strict JSON, Unicode scalar 길이, C0/C1/ANSI control, soft user text 경계를 검증하고 실패 시 결정론적 fallback을 반환한다. R6 전체 checkpoint는 R6-2와 R6-3 완료 전까지 진행 중이다.

**수용 기준:**

- [x] disabled, success, connect failure, timeout, invalid JSON, empty text 처리
- [x] connect 500ms, narrative 2000ms
- [x] output 1..=240 Unicode scalar
- [x] bounded request/response channel capacity 16, queue full은 즉시 typed error
- [x] redirect/proxy 비활성, response body 최대 65,536 bytes
- [x] endpoint resolve 결과 loopback 재검사 및 연결 주소 고정, request JSON 최대 32,768 bytes
- [x] user text/control character/unknown JSON field boundary validation
- [x] provider 결과가 snapshot/save/replay를 변경하지 않음

**검증:**

```bash
cargo test -p aihack --locked --test llm_transport
cargo test -p aihack --locked --test llm_narrative
```

**선행:** R5 checkpoint
**파일:** `crates/aihack-llm/Cargo.toml`, `Cargo.lock`, `crates/aihack-llm/src/config.rs`, `crates/aihack-llm/src/transport.rs`, `tests/llm_transport.rs`
**범위:** R6-1A S, 5개

**파일:** `crates/aihack-llm/src/lib.rs`, `crates/aihack-llm/src/worker.rs`, `crates/aihack-llm/src/narrative.rs`, `tests/llm_narrative.rs`, `tests/ui_runtime_smoke.rs`
**범위:** R6-1B S, 5개

### Task R6-2: Decision revision gate

**설명:** action proposal에 request/revision correlation을 적용한다.

**진행 상태 (2026-07-17):** 구현 및 local gate 완료. `DecisionGate`가 kind별 outstanding 1개를 opaque UUID와 request revision으로 추적한다. unknown ID는 정상 outstanding을 소비하지 않으며 matching response만 소진한다. strict decision JSON은 현재 request ActionSpace의 canonical wire action으로만 변환되고, transport와 TUI에서 current revision·current ActionSpace·confidence·rationale를 검증한 뒤 private `ValidatedDecision`을 만든다. submit 직전 revision도 다시 확인하므로 validation과 실행 사이의 stale 응답은 core를 변경하지 않는다.

**수용 기준:**

- [x] stale turn/hash는 `LlmResponseError::Stale`
- [x] unknown request_id는 `InvalidSchema { code: UnknownRequestId }`
- [x] current action space에 없는 action은 `InvalidSchema { code: InvalidAction }`
- [x] valid action만 normal submit path 사용

**검증:**

```bash
cargo test -p aihack --locked --test llm_decision_support
cargo test -p aihack --locked --test llm_revision_gate
```

**선행:** R6-1
**파일:** `crates/aihack-ai-contract/src/llm.rs`, `crates/aihack-ai-contract/src/lib.rs`, `crates/aihack-llm/src/decision.rs`, `crates/aihack-llm/src/transport.rs`, `crates/aihack-llm/src/worker.rs`
**범위:** R6-2A S, 5개

**파일:** `src/llm/decision.rs`, `tests/llm_revision_gate.rs`, `tests/llm_decision_support.rs`, `tests/ui_runtime_smoke.rs`
**범위:** R6-2B S, 4개

### Task R6-3: Soft adjudication UI

**설명:** LLM 판정을 Favorable/Neutral/Unfavorable presentation으로 표시한다.

**진행 상태 (2026-07-17):** 구현 및 local gate 완료. strict `SOFT_ADJUDICATION` JSON은 UPPER_SNAKE verdict와 camelCase field만 허용하고 reason code·message·control 경계를 render 전에 검증한다. provider 실패는 `Neutral / LLM_UNAVAILABLE`로 표시하며 활성 결과는 인벤토리보다 우선해 INSPECT 패널에 나타난다. 결과 설정과 N/Esc dismiss는 core revision·save/replay truth를 바꾸지 않는다. TUI 종료 경로는 terminal 복원 뒤 sender를 닫고 worker를 최대 250ms 기다린 후 detach한다.

**수용 기준:**

- [x] reason_code와 message 표시
- [x] core effect 생성 0건
- [x] save/replay 포함 0건
- [x] reduced-motion/high-contrast에서도 텍스트 판독 가능
- [x] TUI exit에서 terminal restore 후 worker shutdown grace 250ms

**검증:**

```bash
cargo test -p aihack --locked --test llm_soft_adjudication
cargo test -p aihack --locked --test ui_runtime_smoke
```

**선행:** R6-2
**파일:** `crates/aihack-ai-contract/src/llm.rs`, `crates/aihack-llm/src/lib.rs`, `crates/aihack-llm/src/soft_adjudication.rs`, `crates/aihack-llm/src/transport.rs`, `src/llm/soft_adjudication.rs`
**범위:** R6-3A S, 5개

**파일:** `apps/aihack-tui/src/lib.rs`, `apps/aihack-tui/src/tui/input.rs`, `apps/aihack-tui/src/tui/mod.rs`, `apps/aihack-tui/src/tui/render_panels.rs`, `tests/llm_soft_adjudication.rs`
**범위:** R6-3B S, 5개

**파일:** `crates/aihack-llm/src/worker.rs`, `tests/llm_transport.rs`
**범위:** R6-3C S, 2개

### Task R6-4: Integrated TUI CTA and failure matrix

**설명:** local provider worker를 실제 TUI input/render loop에 연결하고 모든 결과를 core 권한 경계 안에서 처리한다.

**진행 상태 (2026-07-18):** local automated gate와 live PTY/loopback fixture matrix 완료. G/A/J가 narrative/decision/soft request를 enqueue하고 textual status와 Judge 240자 modal을 표시한다. suggestion은 current revision과 ActionSpace를 재검증한 뒤 Y 승인에서만 normal submit을 사용한다. N/Esc는 UI-only 결과를 제거하고 R은 새 request ID로 마지막 실패를 재시도한다. 동일 종류 outstanding 1개, 250ms cooldown, capacity 16 response oldest-drop, keyboard/mouse 동일 CTA candidate가 테스트로 고정됐다. `audit_report_10.md`의 HOLD 사유는 R6-6에서 시정했고 `audit_report_11.md` 독립 재감사가 R6 checkpoint를 PASS로 종결했다.

**수용 기준:**

- [x] G/A/J enqueue와 Disabled/Ready/Pending/Busy/Timeout/Unavailable/Invalid/Stale 텍스트 상태
- [x] Judge input trim·control 거부·Unicode 240자 경계
- [x] Y만 decision submit, N/Esc와 soft/narrative는 core effect 0건
- [x] stale/invalid/unavailable fallback에서 snapshot hash 불변
- [x] 표시 footer의 keyboard/mouse CTA candidate 일치
- [x] live PTY + loopback compatible fixture 수동 matrix
- [x] `audit_report_11.md` 시정 독립 재감사 PASS

**고려 대상:** 최종 통합에서 실제 provider 호환성 증거가 반드시 필요할 때만 재사용 가능한 localhost OpenAI-compatible 임시 adapter를 만들고 원격 provider smoke를 수행한다. Google AI Studio Gemini는 후보 provider이며 API key는 adapter 환경변수로만 전달한다.

**검증:**

```bash
cargo test -p aihack --locked --test llm_transport
cargo test -p aihack --locked --test llm_tui_integration
cargo test -p aihack --locked --test llm_revision_gate --test llm_soft_adjudication
```

**파일:** `crates/aihack-llm/src/service.rs`, `crates/aihack-llm/src/transport.rs`, `apps/aihack-tui/src/tui/mod.rs`, `apps/aihack-tui/src/tui/render_panels.rs`, `tests/llm_tui_integration.rs`
**범위:** R6-4A S, 5개

**파일:** `apps/aihack-tui/src/tui/input.rs`, `tests/llm_transport.rs`
**범위:** R6-4B S, 2개

### Task R6-5: Live PTY contract closure

**설명:** 승인된 terminal 크기·접근성·failure matrix를 실제 TUI binary에서 실행하고 event/render 경계 회귀를 닫는다.

**진행 상태 (2026-07-18):** 구현 및 live PTY/loopback fixture matrix 완료. 120x36, 80x24, 60x24는 full TUI를 유지하고 59x23은 안내 화면에서 gameplay 입력을 무시한 채 Q/Esc로 clean exit한다. runtime Enter와 `.` Wait가 표시 계약과 일치하며 TIMEOUT/DOWN은 Retry를 보존한다. Judge modal은 빈 입력 행을 포함해 underlying panel을 지운다. `--high-contrast`와 `--reduced-motion`으로 수동 접근성 상태를 선택할 수 있다.

**수용 기준:**

- [x] 120x36 disabled에서 OFF badge와 core play
- [x] 80x24 success fixture에서 G/A/J/Y/N CTA 판독
- [x] 60x24 timeout과 connection-refused에서 Retry/Dismiss 판독
- [x] 59x23 안내와 Q/Esc clean exit
- [x] delayed suggestion + Wait에서 STALE, Y CTA와 provider submit 0건
- [x] 실제 KeyCode, footer mapping, modal clear 회귀 테스트

**증거:** `docs/R6_MANUAL_MATRIX.md`

**파일:** `apps/aihack-tui/src/main.rs`, `apps/aihack-tui/src/tui/config.rs`, `apps/aihack-tui/src/tui/mod.rs`, `apps/aihack-tui/src/tui/render_panels.rs`, `apps/aihack-tui/tests/tui_contract.rs`
**범위:** R6-5A S, 5개

**파일:** `apps/aihack-tui/src/tui/input.rs`, `tests/ui_input_mapping.rs`, `tests/ui_layout.rs`, `tests/llm_tui_integration.rs`
**범위:** R6-5B S, 4개

### Task R6-6: Audit report 10 public contract and evidence remediation

**설명:** IMP-F009/010/011과 DBG-F004를 연결해 versioned public request/response boundary, enum 안정성, 재현 fixture와 control 문서 상태를 정렬한다.

**진행 상태 (2026-07-18):** 구현 및 local 표적 검증 완료, `audit_report_11.md` 독립 재감사 PASS. public request가 `schema_version`, `SessionRevision`, 소유형 `LlmObservationView`, 독립 `ActionSpace`, `LlmRequestKind`를 포함한다. enqueue는 schema 0/2, projection/action bound, canonical 32,768 bytes를 외부 work 전에 typed error로 거부하고 TUI는 response schema 0/2를 payload 수용 전에 거부한다. public error/command enum은 non-exhaustive이며 저장소 fixture와 PTY script가 success/timeout/stale/down 및 pending-exit를 재현한다.

**수용 기준:**

- [x] public DTO shape와 request schema 0/1/2 contract
- [x] response schema 0/2 TUI acceptance 0건
- [x] observation/action bound와 canonical oversize synchronous failure
- [x] public error/command enum non-exhaustive와 downstream wildcard
- [x] 저장소 fixture로 success/timeout/stale/down 재현
- [x] pending exit에서 terminal restore 선행, bounded shutdown
- [x] 감사 전 G-LLM 상태 `Implemented / Audit HOLD` 통일
- [x] IMP-F009/010/011, DBG-F004 독립 재감사 Verified

**검증:**

```bash
cargo test -p aihack --locked --test llm_transport --test llm_tui_integration
cargo clippy -p aihack-llm -p aihack-tui -p aihack --all-targets --locked -- -D warnings
scripts/r6_pty_matrix.sh
scripts/r6_pending_exit_smoke.sh
```

**파일:** `crates/aihack-llm/src/service.rs`, `crates/aihack-llm/src/transport.rs`, `crates/aihack-llm/src/worker.rs`, `crates/aihack-llm/src/config.rs`, `tests/llm_transport.rs`
**범위:** R6-6A S, 5개

**파일:** `crates/aihack-llm/src/decision.rs`, `crates/aihack-llm/src/narrative.rs`, `apps/aihack-tui/src/tui/mod.rs`, `tests/llm_tui_integration.rs`
**범위:** R6-6B S, 4개

**파일:** `scripts/r6_loopback_fixture.py`, `scripts/r6_pty_matrix.sh`, `scripts/r6_pending_exit_smoke.sh`, `docs/R6_MANUAL_MATRIX.md`, `BUILD_GUIDE.md`
**범위:** R6-6C S, 5개

**파일:** `GAP_CLOSURE_ROADMAP.md`, `IMPLEMENTATION_SUMMARY.md`, `audit_roadmap.md`, `README.md`, `CHANGELOG.md`
**범위:** R6-6D S, 5개

**파일:** `spec.md`, `DESIGN_DECISIONS.md`, `LESSONS_LEARNED.md`
**범위:** R6-6E S, 3개

### Checkpoint R6

- [x] SC-LLM-01 local evidence PASS
- [x] SC-LLM-02 local evidence PASS
- [x] SC-LLM-03 local evidence PASS
- [x] provider 없는 실행 PASS
- [x] stale/invalid response submit 호출 0건

### Task R7-1: Provenance inventory와 license scope

**설명:** 레거시 자산과 새 구현의 출처 상태를 파일 단위로 기록한다.

**진행 상태 (2026-07-20):** engineering inventory와 자동 차단 검증 완료. 공식 archive와 `dat/license` checksum을 확인했고, legacy code/data/license는 runtime 밖 `Blocked/Reviewed`로 격리했다. `audit_report_12.md`의 SEC-F002 시정으로 validator는 runtime file의 최구체 coverage, Approved reviewer/date/license/scope/notice/modification-notice/evidence, content full checksum, scenario schema/ID/function과 Blocked reference를 검사한다. `audit_report_13.md`의 IMP-F013/SEC-F003 시정으로 R7/R8 책임을 분리하고 검사 root를 script-relative repository로 고정했다. 프로젝트 소유자의 파생물 분류와 NGPL 승인 후 content/scenario provenance를 근거 포함 `Approved`로 전환했으며 R7 checkpoint는 PASS한다. R8 독립 기술 감사 전 외부 게시는 계속 보류한다.

**수용 기준:**

- [x] `PROVENANCE.md`에 상태 enum과 초기 inventory
- [x] 손상된 NGPL 33..35행과 local checksum 기록
- [x] Apache/NGPL 적용 범위 미확정 항목 격리
- [x] Unknown/Blocked 자산의 runtime import 0건
- [x] status-only·필수 field 누락·checksum drift·coverage ambiguity 우회 차단

**검증:**

- `audit_roadmap.md` provenance search 통과
- 공식 3.6.7 source checksum과 기록 일치

**선행:** R0-3
**파일:** `PROVENANCE.md`, `docs/compatibility/README.md`, `tests/provenance_manifest.rs`
**범위:** M, 3개

### Task R7-2: Compatibility scenario trace

**설명:** NH367-C001..C010의 출처와 기대 결과를 고정한다.

**진행 상태 (2026-07-18):** 10개 record와 10개 integration test 구현 완료. 각 record는 공식 archive checksum, C file/symbol locator, 관찰 규칙, typed command, expected event/state/hash field를 연결한다. C008 hunger drift를 수정했고, `audit_report_12.md`의 DBG-F005 시정으로 C003 hit/damage/HP/death/RNG와 C007 turn/item/charge/map/RNG를 직접 assert한다. schema gate는 ID 유일성, non-empty locator/command/event/hash/module과 실제 test function 연결을 검증한다. engineering tests는 PASS지만 provenance는 `Reviewed`이므로 승인 전 release compatibility count에는 포함하지 않는다.

**수용 기준:**

- [x] 10개 scenario 문서
- [x] 각 문서에 source, observation, command, expected event/hash fields
- [x] 각 scenario에 integration test
- [x] P8-G01..G20 regression 유지
- [x] record schema와 C003/C007 expected outcome 직접 assertion

**검증:**

```bash
cargo test -p aihack --locked --test nethack_367_compat
cargo test -p aihack --locked --test golden_phase8_rules
```

**선행:** R3 checkpoint, R7-1

| Slice | 파일 |
| --- | --- |
| R7-2A | `docs/compatibility/NH367-C001-wall-movement.md`, `docs/compatibility/NH367-C002-closed-door.md`, `tests/nethack_367_compat.rs` |
| R7-2B | `docs/compatibility/NH367-C003-bump-attack.md`, `docs/compatibility/NH367-C004-item-actions.md`, `tests/nethack_367_compat.rs` |
| R7-2C | `docs/compatibility/NH367-C005-stairs.md`, `docs/compatibility/NH367-C006-search.md`, `tests/nethack_367_compat.rs` |
| R7-2D | `docs/compatibility/NH367-C007-projectiles.md`, `docs/compatibility/NH367-C008-hunger-status.md`, `tests/nethack_367_compat.rs` |
| R7-2E | `docs/compatibility/NH367-C009-save-continuation.md`, `docs/compatibility/NH367-C010-game-over.md`, `tests/nethack_367_compat.rs` |

각 slice는 record 2개와 동일 test file의 case 2개만 수정한다.
**범위:** 5회 M Tasks, slice당 3개

### Checkpoint R7

- [x] SC-COMPAT-01 engineering evidence PASS
- [x] provenance inventory/checksum/legacy 격리/fail-closed validator PASS
- [x] SC-LICENSE-01 — project-owner NGPL approval와 machine validation 완료; `audit_report_19.md` 기술 evidence Verified
- [x] runtime included provenance Unknown/Blocked 0건
- [x] compatibility report 생성
- [x] source 직접 import 0건

**현재 판정:** `PASS WITH KNOWN RISKS`. 표적 42개와 전체 322개, build/security gate는 `audit_report_14.md`까지 검증됐다. 이후 2026-07-20 project-owner NGPL approval를 기록해 R7 checkpoint의 actual approval 조건도 로컬 PASS했다. 독립 R8 기술 감사와 외부 게시 승인은 별개다.

### Task R8-1: 통합 릴리즈 감사

**설명:** 모든 성공 기준과 문서 동기화를 검증한다.

**진행 상태 (2026-08-18):** R8-0 fail-closed preflight와 R8-1A/B/C를 구현했고 `audit_report_21.md`가 report 20의 active-state/false-green 시정을 PASS로 종결했다. `scripts/r8_checkpoint.sh`는 script-relative canonical root에서 R7 승인 상태, workspace 0.3.0/NGPL, 공식 LICENSE checksum, NOTICE, source packaging, 문서 archive target을 검사한다. R9 기준 commit `41a1b63f11a57a671b0f705883431dab24298b5a`의 Actions run `32034295607`은 Linux/Windows success다. report 23의 후속 HOLD는 R8 과거 시정 재발이 아니라 R9 witness·filesystem·Windows checkpoint·권한 문서의 새 finding이다.

**수용 기준:**

- [x] R1~R7 checkpoint/evidence 및 SC-BUILD-02 same-SHA Linux/Windows CI PASS
- [x] 승인된 whole-work NGPL과 notice를 workspace manifest 및 release 문서에 반영
- [x] Cargo/README/CHANGELOG 버전 0.3.0
- [x] archive chain 무결성 PASS
- [x] AI 구현 문서 표준 12개 self-check와 report 20 시정 독립 재감사 PASS (`audit_report_21.md`)

**검증:**

- `audit_roadmap.md` R8 명령 전체 실행
- Linux/Windows CI green
- 수동 TUI/LLM degraded flow 확인

**수동 로컬 상태 (2026-07-20):** `scripts/r8_tui_core_flow.sh`가 high contrast/reduced motion의 Title → Character Creation → Playing → Inventory → Game Over → New Run과 59x23 clean exit를 PASS했다. 기존 deterministic loopback PTY matrix와 pending-exit smoke도 success/timeout/stale/down 및 terminal restore를 PASS했다. 실제 LLM/API 호출은 없었다.

**보고서 16 HOLD 시정 (2026-07-20):** `IMP-F015`는 compatibility index 10행과 개별 Approved record를 동기화하고 파싱 회귀 테스트로 고정했다. `IMP-F012`는 프로젝트 소유자의 기존 직접 지시와 승인 범위를 `AIHACK-OWNER-2026-07-20-NGPL-01` record로 전사해 PROV/scenario evidence에 연결했으며 qualified legal opinion은 주장하지 않는다. `IMP-F014`의 배포되지 않는 Git history 의존은 제거하고 `MODIFICATIONS.md`, export-substitution `RELEASE-METADATA`, `SHA256SUMS`와 실제 tar archive verifier로 대체했다. `DBG-F006`의 clean R8 commit, 실제 release bundle 및 same-commit 양 OS CI는 commit/push 전까지 계속 HOLD다.

**보고서 17 HOLD 시정 (2026-07-20):** `DBG-F007`은 `PROJECT_OWNER_LICENSE_APPROVAL.md`를 output/source archive와 checksum의 필수 항목으로 승격하고, archive/output metadata의 owner/modification ID가 실제 Approval ID/Notice ID와 일치하도록 Linux verifier와 Windows release script를 강화했다. 완전 bundle은 PASS하고 문서 누락, metadata ID 누락, owner/modification record ID 불일치와 legacy 포함은 각각 FAIL하는 실제 Git archive fixture로 회귀를 고정했다. 이 tree를 포함하는 release commit과 해당 SHA의 양 OS CI는 별도 release gate다.

**보고서 18 HOLD 시정 (2026-07-22):** Linux verifier의 부분 문자열 비교를 key/value parser로 교체해 product, version, commit, source license, owner approval와 modification notice가 archive/output에 각각 정확히 한 번 존재하고 전체 값이 일치하도록 했다. Windows PowerShell gate도 동일한 단일-key·완전 값 계약을 사용한다. owner/modification 각각 wrong, suffix, duplicate를 archive와 output에 주입하는 12개 actual-archive case가 모두 fail-closed한다.

**보고서 19 HOLD 시정 (2026-07-22):** `audit_report_19.md`는 보고서 18의 기술 시정, clean bundle과 same-SHA CI를 모두 Verified하고 활성 문서 상태만 `IMP-F016`/`XPF-F011`로 HOLD했다. 2026-07-22 기준 evidence는 commit `b9bd680200d82b20d7c9ba961a2758caa3d49e16`의 [Actions run `29886410221`](https://github.com/Yupkidangju/AIHack/actions/runs/29886410221)이며 `ubuntu-latest quality gate`와 `windows-latest quality gate`가 success다. 활성 문서는 SC-BUILD-02 PASS와 report 19의 documentation-sync HOLD를 구분해 기록하며, 최종 R8 PASS는 이 문서 diff의 독립 재감사 전까지 선언하지 않는다.

**보고서 20 HOLD 시정 (2026-07-22):** 최상단 current baseline, `G-LICENSE-001`, BUILD_GUIDE 전체 테스트 표현을 현재 evidence와 정렬했다. 문서 회귀는 implementation summary 절, gap별 행과 checklist 행을 직접 식별하고 알려진 stale 상태의 부재까지 검사한다. `IMP-F016`/`DBG-F008` 시정의 독립 재감사 전까지 R8 전체와 외부 게시는 HOLD다.

**보고서 21 종결 (2026-07-22):** report 20의 `IMP-F016`, `DBG-F008`, `XPF-F011`을 Verified/Resolved하고 R8 문서 remediation을 PASS로 종결했다. 이후 문서에서 report 20 재감사 대기를 현재 상태로 사용하지 않는다.

**선행:** R6 checkpoint, R7 checkpoint

| Slice | 파일, 최대 5개 |
| --- | --- |
| R8-0 | `scripts/r8_checkpoint.sh`, `tests/release_gate.rs`, `IMPLEMENTATION_SUMMARY.md`, `audit_roadmap.md`, `BUILD_GUIDE.md` |
| R8-1A | `Cargo.toml`, `Cargo.lock`, `README.md`, `CHANGELOG.md`, `spec.md` |
| R8-1B | `IMPLEMENTATION_SUMMARY.md`, `GAP_CLOSURE_ROADMAP.md`, `BUILD_GUIDE.md`, `audit_roadmap.md`, `PROVENANCE.md` |
| R8-1C | `designs.md`, `DESIGN_DECISIONS.md`, `docs/compatibility/README.md`, `DOCUMENTATION_AUDIT_REPORT.md` |
| R8-1D | owner approval record, modification manifest/metadata, release bundle verifier와 report 16 회귀 시정 |

**범위:** R8-0 완료 후 3개 sequential slice, 각 S 또는 M, slice당 5개 이하

## 8. 병렬화와 순서

- R1, R2, R3, R4, R5, R6은 순차다.
- R7-1은 R1~R6과 병렬 가능하다.
- R7-2는 R3 완료 뒤 시작한다.
- 같은 파일을 수정하는 Task는 병렬 실행하지 않는다.
- R8은 모든 checkpoint 뒤에만 실행한다.

## 9. 유지보수 규칙

- refactor와 behavior change를 같은 Task에 넣지 않는다.
- Task당 변경 파일은 5개 이하로 유지한다.
- hash 변경은 오류로 취급하고 원인과 ADR이 없으면 baseline을 갱신하지 않는다.
- 새 dependency는 도입 이유, license, duplicate tree를 기록한다.
- 테스트 이름은 성공 조건을 표현한다.
- 문서의 `완료` 표시는 검증 로그와 함께 변경한다.
- LLM prompt와 response는 core type에 저장하지 않는다.
- compatibility ID 없는 NetHack 규칙 변경은 merge하지 않는다.

## 10. 구현 시작 순서

`docs/audit/audit_report_32.md` 시정의 release evidence gate는 final document-bearing `headSha`의 clean Windows actual bundle과 동일 SHA Ubuntu/Linux·Windows Actions completed-success다. 이 외부 gate가 충족된 뒤 다음 단계는 R32-DBG-F001/FIN-F015 후속 독립 재감사와 별도 사용자 게시 승인이다. ADR-0042, actual HEAD `%cs` containment regression, 전체 local quality gate 453 tests와 candidate `57d8108a` Windows bundle은 PASS했으며 Report 31 lifecycle finding은 independent closure로 다시 열지 않는다. 실제 model provider smoke는 비차단 고려 대상이다.

Report 30 technical successor `ed02dbf/32733235414`의 ADR-0040 public visibility, Report 29 기술 회귀와 양 OS actual bundle은 완료된 Verified evidence이며 lifecycle을 재개방하지 않는다.

2026-08-18 `audit_report_23.md` 시정은 문서 우선으로 시작한다. 첫 slice인 SEC-F001은 ADR-0032와 `spec.md` 14·16절을 구현 권한으로 삼아 `ArtifactStore` capability root, no-follow/single-link open, `create_new` save temp, 실행별 TUI quick-save 경계를 구현한다. 회귀 기준은 사전 배치 temp hard link와 replay symlink/hard link가 외부 victim을 바꾸지 않고, 기존 save 보존과 정상 save/load/replay가 함께 통과하는 것이다. 완료 표시는 표적 테스트와 workspace 검증 후에만 갱신한다.

DBG-F009의 platform authority는 두 OS 모두 Git Bash `scripts/r7_checkpoint.sh`와 `scripts/r8_checkpoint.sh`로 확정한다. `.sha256` checkout은 LF로 고정하되 스크립트는 CRLF fixture도 정규화하며, Windows CI가 실제 checkout checkpoint를 bundle gate와 별도로 실행한다. `tests/provenance_manifest.rs`의 CRLF positive와 checksum drift negative가 두 조건을 분리한다.

## 11. R9 콘텐츠 인과 폐쇄 Task

역사 기록 (2026-08-18~24): R9 causal field-only A/B와 나머지 8개 record equality는 report 27 `ea7822a5/32683076204`에서 양 OS Verified됐다. report 28은 이 causal 범위를 Verified로 유지하며 allocator/registry/equipment 등 인접 경계를 재개방했고 `9725c378/32694375654`에서 해당 시정도 양 OS Verified됐다. report 29 technical successor `a91a9c7/32706869079`는 content/allocator/TUI/archive 회귀를, report 30 technical successor `ed02dbf/32733235414`는 submit-only public visibility와 전체 gate를 양 OS Verified했다.

현재 authority는 `docs/audit/audit_report_32.md`다.

Report 31은 R9/Report 29 기술 회귀, Report 30 public visibility와 summary lifecycle generic gate를 독립 종결했다. Report 32의 current release-date HOLD는 R9 closure를 재개방하지 않는다. ADR-0042, 전체 local quality gate와 candidate `57d8108a` clean Windows actual bundle은 PASS했지만 R32-DBG-F001/FIN-F015의 final same-SHA 양 OS CI와 후속 독립 PASS 전에는 전체 program PASS를 선언하지 않는다.

### Task R9-1: semantic delta와 causal witness 기반

snapshot의 자동 메타 변화와 게임 의미 상태 변화를 구분한다. event-only와 turn-only 변화는 FAIL이고 위치, HP, AC, nutrition, gold, score, run state, entity lifecycle 변화만 witness가 된다.

### Task R9-2: 음식·영양·시체 루프

Food/Corpse item의 content nutrition을 Eat 명령으로 소비해 world nutrition과 hunger state에 연결한다. ration과 jackal corpse 모두 content 값만큼 nutrition을 바꾸고 consumed tombstone으로 전이해야 한다.

### Task R9-3: content behavior projection

`ac_bonus`, monster `ai`/`passive` 등 지원 필드를 typed runtime data에 보존하고 실제 규칙 소비자가 사용한다. `speed`/`difficulty`는 실제 소비 경로를 제공하거나 schema 비목표로 닫는다. injected registry A/B는 해당 값 하나의 차이로 예상한 semantic delta 차이를 생성해야 한다.

### Task R9-4: 경제·점수 루프

`base_price`와 production에서 생성 가능한 경제 상태를 후속 score에 연결한다. 가격이 다른 loot를 획득한 동일 seed scenario의 후속 score 또는 gold가 달라야 한다.

### Task R9-5: luck·hallucination 폐쇄

두 상태에 production producer와 별도 downstream consumer를 제공하거나 호환 경계만 남기는 비목표 결정을 문서화한다.

### Task R9-6: seed 기반 장기 인과 회귀

seed 42, 7, 1234 각각 absolute turn 1000 이상 실행하며 9종 `CausalWitnessRecord`와 final hash를 3회 반복 비교한다. record는 scenario, producer, content field/source value와 consumer before/after를 보유한다. MonsterSpeed/MonsterAi는 독립 A/B pair에서만, GoldScore는 동일 world/turn의 gold/no-gold clone이 모두 production `death_score`를 통과한 exact pair에서만 기록한다. 일반 `survival-v1`과 분리된 테스트 전용 fixture가 production `GameSession::submit`을 사용하며 event-only·turn-only·witness별 누락 negative validator가 false-green을 차단한다. SC-CAUSE-01..07과 전체 workspace quality gate 통과가 완료 조건이다.

### R9 SC-CAUSE 개별 책임 매핑

| ID | 구현 책임 | 테스트 책임 |
| --- | --- | --- |
| SC-CAUSE-01 | `CausalProjection`, `CausalSummary`, `CausalWitnessRecord` attribution | `sc_cause_contract_ids_map_to_code_and_tests` |
| SC-CAUSE-02 | content-backed armor·monster typed behavior, `observe_monster_speed_pair`, `observe_monster_ai_pair`, `observe_monster_difficulty_pair` | `monster_speed_content_changes_actual_turn_movement`, `monster_ai_content_changes_actual_turn_intent`, `monster_passive_content_changes_player_status`, `armor_content_bonus_changes_player_defense_state` |
| SC-CAUSE-03 | Food/Corpse Eat와 death corpse producer | `eating_food_changes_nutrition_hunger_and_item_lifecycle`, `jackal_death_creates_an_edible_corpse_that_changes_hunger` |
| SC-CAUSE-04 | production gold/no-gold exact score pair, Pray/luck와 hallucinating 비목표 risk | `item_base_price_changes_actual_game_over_score`, `gold_score_witness_uses_a_paired_production_score`, `prayer_created_luck_changes_the_next_attack_roll`, `sc_cause_contract_ids_map_to_code_and_tests` |
| SC-CAUSE-05 | `REQUIRED_CAUSAL_WITNESSES`, attributed record required-set validator | `causal_fixture_covers_every_required_witness_for_each_seed` |
| SC-CAUSE-06 | attributed witness record multiset와 final hash 결정론 | `causal_witness_multiset_and_final_hash_are_stable_across_three_runs` |
| SC-CAUSE-07 | event/turn-only, shared command/observer omission과 원인 field drift false-green 거부 | `causal_validator_rejects_event_only_and_turn_only_changes`, `causal_field_only_ab_loses_exactly_one_witness_and_preserves_other_records`, `monster_speed_content_changes_actual_turn_movement`, `monster_ai_content_changes_actual_turn_intent` |

</details>
