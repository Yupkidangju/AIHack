# AIHack 3-Pass 협력 감사 보고서 (Audit 38)

- **감사 일자:** 2026-12-06 (KST)
- **감사 대상:** 커밋 `a48441fc8fc6190bbed12f488c396133eff7603d` (`feat: implement Stage 7 (P13) endgame and Audit 36-37 remediations`) 기준선 + 동일 세션 내 선반영·검증된 Phase 2 13직업 고유 시작 소지품 시정 작업(미커밋 수정 파일 8개: [DESIGN_DECISIONS.md](../../DESIGN_DECISIONS.md), [campaign_spec.md](../campaign_spec.md), [bootstrap.rs](../../crates/aihack-runtime/src/bootstrap.rs), [campaign.rs](../../tests/campaign.rs), [campaign_p4.rs](../../tests/campaign_p4.rs), [campaign_p6.rs](../../tests/campaign_p6.rs), [campaign_p7.rs](../../tests/campaign_p7.rs), [stage2_p8.rs](../../tests/stage2_p8.rs))
- **이전 기준 감사:** [audit_report_36.md](audit_report_36.md), [audit_report_37.md](audit_report_37.md)
- **적용 기준 문서:** [AGENTS.md](../../AGENTS.md) (v1.4), [AI_AUDIT_DOC_STANDARD.md](../../AI_AUDIT_DOC_STANDARD.md), [spec.md](../../spec.md), [campaign_spec.md](../campaign_spec.md), [DESIGN_DECISIONS.md](../../DESIGN_DECISIONS.md), [BUILD_GUIDE.md](../../BUILD_GUIDE.md)
- **검증 툴체인:** `rustc 1.94.1 (e408947bf 2026-03-25)`, `cargo 1.94.1 (29ea6fb6a 2026-03-24)` (Windows 호스트)
- **최종 판정:** **`HOLD`** (잔여 차단 `Needs Fix`: Major 4건 `DBG-F007`·`DBG-F008`·`DBG-F009`·`DBG-F010`, Minor 2건 `IMP-F007`·`SEC-F005`, 교차 패스 충돌 1건 `XPF-F003`; 세션 내 시정 완료 1건 `IMP-F008`; 수용 위험 1건 `SEC-F004`)

---

## 1. Audit Scope

### 1.1 감사 범위 구분 (기준선 커밋 vs 세션 내 시정 작업)

1. **커밋 기준선 (`a48441f`, 74 files, `+9233/-1248`):**
   - Stage 7 (`P13`) 풀 엔드게임(24층 6개 분기, 95종 몬스터, 13직업 퀘스트 아티팩트, 4원소계 및 아스트랄계 3대 성향 고위 제단 진정한 승천, 32 KiB 압축 `LlmCampaignSummary`) 구현 전체.
   - Audit 36 시정(`tests/audit36_remediation.rs` 11건) 및 Audit 37 시정(`tests/audit37_remediation.rs` 6건, `shop_debts` 상점별 채무 원장, `SAVE_SCHEMA_VERSION_V4 = 4` 및 P12 8층 `V3` 비파괴 메모리 내 승격, `Gehennom 1` `WandWishing` 및 13분기 층 28마법서/17완드 공급, `Sokoban 1..4` `x = 42` 퍼즐 게이팅).
2. **세션 내 선반영된 Phase 2 작업 (미커밋 8개 파일, `+412/-128`, `ADR-P13-03`):**
   - [DESIGN_DECISIONS.md](../../DESIGN_DECISIONS.md) (`ADR-P13-03` 추가), [campaign_spec.md](../campaign_spec.md) (`## Stage 7.6` 추가), [bootstrap.rs](../../crates/aihack-runtime/src/bootstrap.rs) (`starting_kit_for_role` 13직업 고유 시작 소지품 개편), [campaign.rs](../../tests/campaign.rs) (`all_13_roles_and_valid_races_start_distinct_unencumbered_and_preserve_legacy` 추가 등), [campaign_p4.rs](../../tests/campaign_p4.rs), [campaign_p6.rs](../../tests/campaign_p6.rs), [campaign_p7.rs](../../tests/campaign_p7.rs), [stage2_p8.rs](../../tests/stage2_p8.rs).
   - 본 보고서는 기준선 `a48441f`에 대한 독립 3-Pass 재감사 및 정적·게이트 검증 결과와, Phase 2 시정 후 재실행한 게이트 결과를 명확히 분리 기록한다.

### 1.2 관측된 검증 게이트 결과

#### A. 기준선 커밋 `a48441f` 8개 게이트 및 정적 스캔 결과

| # | 게이트 명령 | 종료 코드 | 결과 및 관측 증거 |
| --- | --- | --- | --- |
| 1 | `cargo fmt --all -- --check` | `0` | **PASS** (포맷 차이 0건) |
| 2 | `cargo clippy -j 2 --workspace --all-targets --locked -- -D warnings` | `0` | **PASS** (경고 0건, 17.58s) |
| 3 | `cargo audit` (온라인 fetch) / `cargo audit --no-fetch` (캐시 DB) | `1` / `0` | 온라인 fetch는 Windows 환경 TLS 인증서 체인(`rustls_platform_verifier::verification::windows: invalid peer certificate: UnknownIssuer`, `https://github.com/RustSec/advisory-db.git`)으로 실패. 캐시 DB 기준 `cargo audit --no-fetch` (1,571개 공지, 318개 의존성)는 종료 `0`, 취약점 0건, 허용 `unsound` 경고 2건(`rustix 1.1.4` `RUSTSEC-2026-0486`, `tokio 1.52.4` `RUSTSEC-2026-0386`). |
| 4 | `cargo deny check licenses bans sources` | `0` | **PASS** (`bans ok, licenses ok, sources ok`) |
| 5 | `bash scripts/r7_checkpoint.sh` (WSL) / Git Bash | `2` / `0` | Windows 기본 PATH의 WSL `bash` (`C:\Windows\System32\bash.exe`)에서는 CRLF 체크아웃의 `docs/compatibility/NH367-C001..C010*.md` 개행 문자로 실패(`exit 2`). 공식 canonical 환경인 Git Bash (`C:\Program Files\Git\bin\bash.exe`, [BUILD_GUIDE.md](../../BUILD_GUIDE.md) 기준)에서 **`R7 CHECKPOINT: PASS` (`exit 0`)**. |
| 6 | `bash scripts/r8_checkpoint.sh` (WSL) / Git Bash | `2` / `0` | WSL `bash`에서는 R7 연쇄 실패 및 CRLF `Cargo.toml` 파싱 실패(`exit 2`). Git Bash에서 **`R8 CHECKPOINT: PASS` (`exit 0`)**. |
| 7 | `cargo test -j 2 --workspace --all-targets --locked --no-fail-fast` | `0` | **PASS**: **105개 스위트**(유효 100, 빈 5), **588 통과 / 0 실패 / 0 무시**, 경고 0건 (`audit35_remediation` 9, `audit36_remediation` 11, `audit37_remediation` 6, `stage6_p12` 6, `stage7_p13` 6, `campaign` 12, `r8_documentation` 11, `build_contract` 12, `provenance_manifest` 14, `tui_contract` 20, `ma2_play` 9, `conpty_contract` 4 등). |
| 8 | `cargo build -j 2 --workspace --all-targets --release --locked` | `0` | **PASS** (경고 0건, 15.61s) |

기준선 정적 지표:
- `unsafe` 키워드 스캔 (`crates/`, `apps/`, `src/`): **0건**.
- `legacy_nethack_port_reference` 스캔 (`Cargo.toml`, `src`, `crates`, `apps`): **0건**.
- 비결정론 RNG/시계 스캔 (`thread_rng|rand::random|SystemTime::now`): `crates/` 내부 **0건**, RNG 누출 **0건**; `SystemTime::now`는 [mod.rs](../../apps/aihack-tui/src/tui/mod.rs) (`L920`, `L1581`) TUI 라벨 만료 타이머 및 [p10_cli_build.rs](../../apps/aihack-headless/tests/p10_cli_build.rs) (`L10`) 테스트 헬퍼에만 국한.
- 콘텐츠 카탈로그 수량: [items.toml](../../crates/aihack-content/src/data/items.toml) `[[item]]` **130종**, [monsters.toml](../../crates/aihack-content/src/data/monsters.toml) `[[monster]]` **95종**.
- `cargo tree -p aihack-core --locked`: 직접 의존성은 `rand 0.8.6`, `serde 1.0.228`, `thiserror 1.0.69` 3종만 유지(TUI/HTTP/비동기 의존성 0건).
- `cargo tree -d --locked`: 중복 의존성 10개 패밀리(21개 버전, `crossterm` 중복 0건).

#### B. Phase 2 13직업 시작 소지품 시정 후 재검증 게이트 결과 (미커밋 8개 파일 반영)

| # | 게이트 명령 | 종료 코드 | 결과 및 관측 증거 |
| --- | --- | --- | --- |
| 1 | `cargo fmt --all -- --check` | `0` | **PASS** |
| 2 | `cargo clippy -j 2 --workspace --all-targets --locked -- -D warnings` | `0` | **PASS** (경고 0건, 1m 58s) |
| 3a | `"C:\Program Files\Git\bin\bash.exe" scripts/r7_checkpoint.sh` | `0` | **PASS** (`R7 CHECKPOINT: PASS`) |
| 3b | `"C:\Program Files\Git\bin\bash.exe" scripts/r8_checkpoint.sh` | `0` | **PASS** (`R8 CHECKPOINT: PASS`) |
| 4 | `cargo test -j 2 --workspace --all-targets --locked --no-fail-fast` | `0` | **PASS**: **105개 스위트**(유효 100), **589 통과 / 0 실패 / 0 무시** (`campaign` 12 -> 13, 신규 Turn-0 운반 한도·13직업 차별화·레거시 보존 회귀 추가), 경고 0건 |
| 5 | `cargo build -j 2 --workspace --all-targets --release --locked` | `0` | **PASS** (경고 0건, 6m 29s) |

### 1.3 Audit 36 재감사 판정표 (기존 16건 + 교차 충돌 2건)

| 기존 ID | 기존 심각도 | 재감사 상태 | 확인 증거 (`file` 및 행 번호) |
| --- | --- | --- | --- |
| `DBG-F001` | Critical | **Closed** | [campaign_map.rs](../../crates/aihack-runtime/src/campaign_map.rs) `L1207-1223` (`Closed\|Open\|HiddenDoor -> Locked` 허용), [stage6_p12.rs](../../tests/stage6_p12.rs) `L524-532` (`door_sess` 직렬화), [audit36_remediation.rs](../../tests/audit36_remediation.rs) `L251`. |
| `DBG-F002` | Critical | **Closed** | [campaign_map.rs](../../crates/aihack-runtime/src/campaign_map.rs) `L1197-1206`, `L1251-1257` (소코반 `Trap(Pit)\|HiddenTrap(Pit) -> Floor\|Boulder` 및 보존식 검증), [audit36_remediation.rs](../../tests/audit36_remediation.rs) `L350`. |
| `IMP-F001` | Major | **Closed** | [altar.rs](../../crates/aihack-runtime/src/systems/altar.rs) `L105-112` (`Planes 5`/`ascension_altars` 비정렬 개종 차단), [observation.rs](../../crates/aihack-runtime/src/observation.rs) `L799-803`, [audit36_remediation.rs](../../tests/audit36_remediation.rs) `L418`. |
| `IMP-F002` | Major | **Closed** | [spells.rs](../../crates/aihack-runtime/src/systems/spells.rs) `L50-78`, `L132-197`, `L236-258` (`campaign.level()` 반영, `0..=100%` 클램프, `rng` 학습 실패 판정, 저주 실명+혼란+1d6, 실패 시 MP 반감(최소 1)+숙련도), [audit36_remediation.rs](../../tests/audit36_remediation.rs) `L533`. |
| `IMP-F003` | Major | **Closed** | [monsters.toml](../../crates/aihack-content/src/data/monsters.toml) `L385, 403, 421, 439, 1778, 1800, 1822, 1844, 1930, 1952, 1974` (11종 NPC/보스/사기사 `"npc"` 플래그 추가 및 [PROVENANCE.md](../../PROVENANCE.md) `L5` 동기화), [spells.rs](../../crates/aihack-runtime/src/systems/spells.rs) `L616, 735` (`DEFAULT_PET_HUNGER` 초기화), [audit36_remediation.rs](../../tests/audit36_remediation.rs) `L725`. |
| `IMP-F004` | Major | **Closed** | [projectiles.rs](../../crates/aihack-runtime/src/systems/projectiles.rs) `L613-626` (`set_actor_invisible` 부여, [combat.rs](../../crates/aihack-runtime/src/systems/combat.rs) `L67-76` `-4` 명중 페널티, [observation.rs](../../crates/aihack-runtime/src/observation.rs) `L285-291` 은신), `L125-127` (`-3..=3` 외 소원 거부), `L206-215` (적대 성향 아티팩트 폭발), [audit36_remediation.rs](../../tests/audit36_remediation.rs) `L860`. |
| `DBG-F003` | Major | **Closed** | [npc.rs](../../crates/aihack-runtime/src/systems/npc.rs) `L295-331` (`on_shopkeeper_died` 해당 층 한정 정리), `L462-478` (오라클 `reveal_all_hidden_tiles` 이벤트 발행 및 `set_item_enchant_known(item_id, true)`), [audit36_remediation.rs](../../tests/audit36_remediation.rs) `L1051`. |
| `SEC-F001` | Major | **Closed** | [campaign.rs](../../crates/aihack-runtime/src/campaign.rs) `L209-295` (Turn-0 `xp==0`/`kill_count==0`/정확한 `max_hp`/`max_mp` 및 진행 예산 검증, `#[cfg(test)]` 우회 없음), [audit36_remediation.rs](../../tests/audit36_remediation.rs) `L1258`. *(Turn>0 휴리스틱 보강 메모는 `SEC-F005`로 분리.)* |
| `SEC-F002` | Major | **Closed** | [observation.rs](../../crates/aihack-runtime/src/observation.rs) `L994-1004, 1040-1042, 1153-1160, 1180-1204`, [play_menu.rs](../../apps/aihack-tui/src/tui/play_menu.rs) `L161, 520, 780`, [pets.rs](../../crates/aihack-runtime/src/systems/pets.rs) `L368, 407`, [monster_ai.rs](../../crates/aihack-runtime/src/systems/monster_ai.rs) `L334, 1004-1009, 1061-1063`, [service.rs](../../crates/aihack-llm/src/service.rs) `L83, 144, 244-253` 미식별/BUC 은닉 확인, [audit36_remediation.rs](../../tests/audit36_remediation.rs) `L1324`. |
| `SEC-F003` | Major | **Closed** | [campaign.rs](../../crates/aihack-runtime/src/campaign.rs) `L132-163` 및 [save.rs](../../crates/aihack-runtime/src/save.rs) `L599-623, 749-763` (`Planes 5` 고위 제단 3좌표 및 `{Lawful, Neutral, Chaotic}` 불변성 검증), [audit36_remediation.rs](../../tests/audit36_remediation.rs) `L418`. |
| `IMP-F005` | Minor | **Closed** | [campaign_spec.md](../campaign_spec.md) `L349-357`, [session.rs](../../crates/aihack-runtime/src/session.rs) `L231, 271`, [render_panels.rs](../../apps/aihack-tui/src/tui/render_panels.rs) `L612, 717`, [PROVENANCE.md](../../PROVENANCE.md) `L106` (`2027-02-20`), [IMPLEMENTATION_SUMMARY.md](../../IMPLEMENTATION_SUMMARY.md) `L22-38` 동기화 완료. |
| `IMP-F006` | Minor | **Closed** | [DESIGN_DECISIONS.md](../../DESIGN_DECISIONS.md) (`ADR-P12-01` `L103`) 및 [campaign_spec.md](../campaign_spec.md) `L328`이 [spells.rs](../../crates/aihack-runtime/src/systems/spells.rs) `L59` (`mithril` 면제)와 완전 일치. |
| `DBG-F004` | Minor | **Closed** | [observation.rs](../../crates/aihack-runtime/src/observation.rs) `L955-977` (`Sokoban` 및 `Planes 2..5` 비굴착 벽 `Dig` 필터 제거), [audit36_remediation.rs](../../tests/audit36_remediation.rs) `L1491`. |
| `DBG-F005` | Minor | **Closed** | 6개 세부 항목 모두 수정: [death.rs](../../crates/aihack-runtime/src/systems/death.rs) `L48-59` (`status_timers` 초기화+AC 재계산), `L129-144` (플레이어 킬 한정 크레딧/골드), [monster_ai.rs](../../crates/aihack-runtime/src/systems/monster_ai.rs) `L335-350` (슬롯별 최고 AC 치환), `L573-583` (반사 죽음 광선 언데드 면역), [artifacts.rs](../../crates/aihack-runtime/src/systems/artifacts.rs) `L393-397` (`DoorChanged` 이벤트 발행), [build.rs](../../crates/aihack-content/build.rs) `L64-255` (주석/테이블/이스케이프/후행 토큰 검증 강화), [audit36_remediation.rs](../../tests/audit36_remediation.rs) `L1543`. |
| `DBG-F006` | Minor | **Closed** | [stage6_p12.rs](../../tests/stage6_p12.rs) `L524-532` (`door_sess` 직렬화 수정) 및 정당 진행 픽스처 정렬 완료. |
| `SEC-F004` | Minor | **Accepted Risk** | 전이 의존성 `rustix 1.1.4` (`RUSTSEC-2026-0486`)·`tokio 1.52.4` (`RUSTSEC-2026-0386`) 허용 경고 유지(섹션 8 참조). |
| `XPF-F001`, `XPF-F002` | Cross-Pass | **Closed** | `Planes 5` 불변성(`XPF-F001`) 및 `campaign::validate`/테스트 정합화(`XPF-F002`)로 해소. |

### 1.4 Audit 37 재감사 판정표 (기존 7건)

| 기존 ID | 기존 심각도 | 재감사 상태 | 확인 증거 (`file` 및 행 번호) |
| --- | --- | --- | --- |
| `A37-01` | Major | **Closed** | [items.rs](../../crates/aihack-runtime/src/systems/items.rs) `L115-122` (`mark_item_consumed`가 `Consumed` 전이 시 `unpaid`/`unpaid_level` 정리, 모든 소모 경로 [items.rs](../../crates/aihack-runtime/src/systems/items.rs) `L61, 141`, [spells.rs](../../crates/aihack-runtime/src/systems/spells.rs) `L200`, [death.rs](../../crates/aihack-runtime/src/systems/death.rs) `L49`, [containers.rs](../../crates/aihack-runtime/src/systems/containers.rs) `L269, 416`, [pets.rs](../../crates/aihack-runtime/src/systems/pets.rs) `L71, 349`, [monster_ai.rs](../../crates/aihack-runtime/src/systems/monster_ai.rs) `L282`에 일괄 적용), 외부 드롭 [items.rs](../../crates/aihack-runtime/src/systems/items.rs) `L232-255`, 투척 [projectiles.rs](../../crates/aihack-runtime/src/systems/projectiles.rs) `L308-310`; [audit37_remediation.rs](../../tests/audit37_remediation.rs) `L177`. |
| `A37-02` | Major | **Partial** | 상점별 원장 `shop_debts: Vec<(LevelId, u32)>` ([npc.rs](../../crates/aihack-runtime/src/systems/npc.rs) `L217-331, 374-397`, [campaign.rs](../../crates/aihack-runtime/src/campaign.rs) `L85-104`, [audit37_remediation.rs](../../tests/audit37_remediation.rs) `L266`)가 소비·정산·상점주인 사망 시 타 상점 채무를 격리하나, 인접한 미결제 아이템 변이 경로 2곳에서 채무 우회 결함 신규 발견 -> **`DBG-F007`**, **`DBG-F008`**. |
| `A37-03` | Major | **Closed** | [bootstrap.rs](../../crates/aihack-runtime/src/bootstrap.rs) `L67-136`, `L1113`, `L1235-1280` (`Gehennom 1` `centers[4]` 미식별 `WandWishing` 확정 배치 + 13개 분기 층에 28종 `BRANCH_SPELLBOOKS`·17종 `BRANCH_WANDS` 결정론 순회 공급), [audit37_remediation.rs](../../tests/audit37_remediation.rs) `L482`. |
| `A37-04` | 설계 확인 | **Closed** | [DESIGN_DECISIONS.md](../../DESIGN_DECISIONS.md) (`ADR-P13-02` `L59-60`)에서 소코반 퍼즐 필수화 확정; [campaign_map.rs](../../crates/aihack-runtime/src/campaign_map.rs) `L737-766` (`x = 42` 수직 벽·구덩이 장벽), [movement.rs](../../crates/aihack-runtime/src/systems/movement.rs) `L19-51, 60, 92, 298` 및 [spells.rs](../../crates/aihack-runtime/src/systems/spells.rs) `L758` (미충전 구덩이 도보/대각선/점프 차단), [audit37_remediation.rs](../../tests/audit37_remediation.rs) `L642`. |
| `A37-05` | Major | **Closed** | [save.rs](../../crates/aihack-core/src/save.rs) `SAVE_SCHEMA_VERSION_V4 = 4` 도입 및 [save.rs](../../crates/aihack-runtime/src/save.rs) `L347-404, 407-559` (24층 V4 / 레거시 2층 V1 / 미수정 8층 P8–P12 비-`Victory` V3의 비파괴 메모리 내 V3->V4 승격 + 전체 V4 검증, 8층 V4/24층 V3/`V3 Victory`/V2 거부), [audit37_remediation.rs](../../tests/audit37_remediation.rs) `L802`. |
| `A37-06` | Major | **Partial** | [snapshot.rs](../../crates/aihack-runtime/src/snapshot.rs) `L95-96, 188-189, 275, 346` (`EntitySnapshot::unpaid_level`, `GameSnapshot::shop_debts` 반영 및 레거시 V1/R9 해시 보존, [audit37_remediation.rs](../../tests/audit37_remediation.rs) `L410`) 완료했으나, `GameSnapshot`이 `world.learned_spells` ([world.rs](../../crates/aihack-core/src/world.rs) `L71`)를 여전히 누락 -> **`DBG-F009`**. |
| `A37-07` | Minor | **Partial** | [BUILD_GUIDE.md](../../BUILD_GUIDE.md) `L16` 및 [spec.md](../../spec.md) `L14, 19-24`는 현행화됐으나, [README.md](../../README.md) `L11, 13, 15, 17, 19` (5개 언어 전부)가 여전히 `SAVE_SCHEMA_VERSION_V3 = 3`을 표기 -> **`IMP-F007`**. |

---

## 2. Excluded Scope

- **양 OS(Ubuntu/Windows) 동일 커밋 실제 릴리스 번들 및 CI 재검증:** 본 감사는 Windows 로컬 호스트(`rustc 1.94.1`)에서만 수행됐으며, 원격 Git 푸시·GitHub Actions 실행·외부 배포 번들 생성 및 서명/게시는 수행하지 않았다. `target/`, `.git/`, `legacy_nethack_port_reference/`는 기존 정책과 동일하게 런타임 감사 대상에서 제외했다.
- **실제 외부 로컬 LLM 추론 서버 연동:** [service.rs](../../crates/aihack-llm/src/service.rs) 및 [transport.rs](../../crates/aihack-llm/src/transport.rs)의 경계 검증·마스킹·32 KiB 압축을 정적 감사 및 23개 전송·11개 TUI 통합 회귀 스위트로 확인했으며, 실제 실행 중인 추론 서버에 대한 수동 연결은 제외했다.
- **온라인 RustSec DB 원격 동기화:** 호스트 환경의 TLS 인증서 체인(`UnknownIssuer`) 제약으로 `cargo audit` 온라인 fetch가 차단되어, 로컬 캐시 DB(1,571개 공지) 기준 `cargo audit --no-fetch` 결과를 기록했다.

---

## 3. Pass 1: Implementation Compliance Findings

### `[IMP-F007]` `README.md` 5개 언어 `SAVE_SCHEMA_VERSION_V3` 잔존 및 TUI `$` 메뉴 전역 채무 표기 불일치

- **Pass:** Implementation
- **Pattern:** `IMP-004` (Secondary Document & UI Copy Drift)
- **Area:** [README.md](../../README.md) (`L11, L13, L15, L17, L19`), [play_menu.rs](../../apps/aihack-tui/src/tui/play_menu.rs) (`L277-278`)
- **Severity:** `Minor`
- **Status:** `Needs Fix`
- **Summary:** `A37-05`에서 P13 24층 캠페인 저장 스키마가 `SAVE_SCHEMA_VERSION_V4 = 4`로 승격됐음에도 [README.md](../../README.md) 5개 언어 안내가 모두 `SAVE_SCHEMA_VERSION_V3 = 3`으로 남아 있으며, TUI `$` 상점 메뉴의 `Pay` 항목이 현재 층 상점 채무 대신 전역 총채무(`player.shop_debt`)를 표시한다.
- **Evidence:** [README.md](../../README.md) `L11`(한국어), `L13`(영어), `L15`(일본어), `L17`(번체), `L19`(간체)에 `SAVE_SCHEMA_VERSION_V3 = 3`이 잔존한다(실제 구현 [save.rs](../../crates/aihack-runtime/src/save.rs) `L351` 및 [BUILD_GUIDE.md](../../BUILD_GUIDE.md) `L16`은 `SAVE_SCHEMA_VERSION_V4 = 4`). 또한 [play_menu.rs](../../apps/aihack-tui/src/tui/play_menu.rs) `L277-278`은 `format!("Pay shop debt ({}g)", observation.player.shop_debt)`를 표시하지만 실제 `CommandIntent::Pay` ([npc.rs](../../crates/aihack-runtime/src/systems/npc.rs) `L374-380`)는 현재 층의 `shop_debt_on(world, current_level)`만 결제한다.
- **Expected:** [README.md](../../README.md) 5개 언어 조작 안내가 `SAVE_SCHEMA_VERSION_V4 = 4`(및 P12 V3 비파괴 승격)와 일치하고, TUI `$` 상점 메뉴가 현재 층 결제 예정액(또는 총채무와의 구분)을 정확히 안내해야 한다.
- **Actual:** 문서와 실제 출력 파일 스키마 번호가 불일치하며, `Main 2`와 `Mines 1` 양쪽에 채무가 있을 때 `$` 메뉴에 실제 결제액보다 큰 총합 금액이 표시된다.
- **Impact:** 사용자·운영자의 세이브 호환성 오해 및 다상점 채무 결제 UX 혼선.
- **Suggested Fix:** [README.md](../../README.md) `L11, L13, L15, L17, L19`의 `SAVE_SCHEMA_VERSION_V3 = 3`을 `SAVE_SCHEMA_VERSION_V4 = 4`로 갱신([r8_documentation.rs](../../tests/r8_documentation.rs) 권위 구간 보존)하고, `PlayerObservation`에 현재 층 상점 채무를 노출하거나 [play_menu.rs](../../apps/aihack-tui/src/tui/play_menu.rs) `L277-278` 표기를 현재 상점 결제 기준으로 정렬한다.
- **Re-audit Method:** `rg "SAVE_SCHEMA_VERSION_V3" README.md` 0건 확인, `cargo test --locked -p aihack --test r8_documentation` 통과, 다상점 채무 시 `$` 메뉴 표기 검증.
- **Owner:** Coder
- **Notes:** Audit 37 `A37-07` 및 `A37-02` 잔여 항목.

### `[IMP-F008]` 13직업 공통 5종 시작 소지품 획일화 및 Turn-0 과중량 이동 봉쇄 (`Closed (In-Session)`)

- **Pass:** Implementation
- **Pattern:** `IMP-001` / `DBG-001` (Role Starting Kit Uniformity & Turn-0 Encumbrance Lockout)
- **Area:** [bootstrap.rs](../../crates/aihack-runtime/src/bootstrap.rs) (`L176-345`), [DESIGN_DECISIONS.md](../../DESIGN_DECISIONS.md) (`ADR-P13-03`, `L15-32`), [campaign_spec.md](../campaign_spec.md) (`## Stage 7.6`, `L384-407`), [campaign.rs](../../tests/campaign.rs)
- **Severity:** `Major`
- **Status:** `Verified` (`Closed (In-Session)`)
- **Summary:** 기준선 `a48441f`에서는 13직업 모두 동일한 앞 5슬롯(`a..e`: `Dagger`, `FoodRation`, `WandMagicMissile`, `ScrollReveal`, `Rock`, 무게 52)을 먼저 지급해 `60x24` Inspect 패널(5행, [layout.rs](../../apps/aihack-tui/src/tui/layout.rs) `L61`)에서 전 직업 소지품이 동일하게 보였으며, `Barbarian`(212/150–160)·`Wizard`(119/95–110)·`Elf Priest`(112/110)가 Turn 0부터 `carried_weight > carrying_capacity`로 이동이 전면 차단됐다.
- **Evidence:** 동일 세션 내 Phase 2 시정에서 [DESIGN_DECISIONS.md](../../DESIGN_DECISIONS.md) `L15-32` (`ADR-P13-03`)와 [campaign_spec.md](../campaign_spec.md) `L384-407` (`Stage 7.6`)을 선반영하고, [bootstrap.rs](../../crates/aihack-runtime/src/bootstrap.rs) `L176-285` (`starting_kit_for_role`) 및 `L322-345`로 13직업 고유 키트·stackable 수량화(`Scout`/`Wizard`/`Ranger`)·`Priest` 성수(`Blessed PotionWater`)를 적용했다. 기존 `initial_world()` 레거시 모드, `items.toml`/`monsters.toml`, Turn-0 미장착 `AC: 10`, 시작 골드 `50`을 모두 보존했다.
- **Expected:** 13직업이 서로 구별되는 직업별 시작 소지품을 보유하고, 모든 유효 `(Role, Race)` 조합이 Turn 0에서 과중량 없이 이동 가능해야 한다.
- **Actual:** Phase 2 시정 후 모든 13직업이 고유 시작 키트를 가지며, `campaign.rs` 신규 회귀 테스트(`all_13_roles_and_valid_races_start_distinct_unencumbered_and_preserve_legacy`) 포함 전체 **105개 스위트 / 589개 테스트 PASS**, `fmt`/`clippy`/Git Bash `r7`·`r8`/release build 전수 통과로 종결 확인됐다.
- **Impact:** 기준선 `a48441f`의 치명적 Turn-0 이동 불가 결함 및 직업 획일화 해소.
- **Suggested Fix:** 이미 작업 트리의 미커밋 8개 파일에 반영 및 검증 완료. 후속 코더 작업 시 해당 8개 파일의 변경 사항을 보존할 것.
- **Re-audit Method:** `cargo test --locked -p aihack --test campaign all_13_roles_and_valid_races_start_distinct_unencumbered_and_preserve_legacy` 및 전체 워크스페이스 게이트 통과 재확인.
- **Owner:** Coder / Auditor (Verified)
- **Notes:** 현재 작업 트리에 미커밋 상태로 반영되어 있으므로 후속 시정 커밋에 함께 포함해야 한다.

---

## 4. Pass 2: Debug / Engineering Quality Findings

### `[DBG-F007]` `container_take`가 유료 스택 아이템을 미결제(`unpaid`) 인벤토리 스택에 병합 (상점 채무 우회)

- **Pass:** Debug
- **Pattern:** `DBG-002` / `TEST-001` (Unpaid Stack Isolation Omission)
- **Area:** [containers.rs](../../crates/aihack-runtime/src/systems/containers.rs) (`L357-375`, `L412-417`), [items.rs](../../crates/aihack-runtime/src/systems/items.rs) (`L232-255`)
- **Severity:** `Major`
- **Status:** `Needs Fix`
- **Summary:** 컨테이너(`Sack`/`BagOfHolding`/`Chest`)에서 유료 스택 가능 아이템을 꺼낼 때, 인벤토리의 기존 `unpaid == true` 스택을 제외하지 않아 유료 아이템이 미결제 스택에 합산되며 상점 내 드롭 시 초과 환불로 타 상품 채무를 소거할 수 있다.
- **Evidence:** [items.rs](../../crates/aihack-runtime/src/systems/items.rs) `L48`, [shop.rs](../../crates/aihack-runtime/src/systems/shop.rs) `L84`, [dip.rs](../../crates/aihack-runtime/src/systems/dip.rs) `L472, L578`은 모두 `item_unpaid() != Some(true)`로 미결제 스택 병합을 차단하지만, [containers.rs](../../crates/aihack-runtime/src/systems/containers.rs) `L357-375`의 `stack_target` 탐색 조건에는 `existing.item_unpaid() != Some(true)` 검사가 누락되어 있다. 결과적으로 `L415`가 `existing_id`의 수량을 늘리면서 `unpaid = true`와 `unpaid_level`을 유지한다.
- **Expected:** 컨테이너에서 꺼낸 유료 아이템은 미결제(`unpaid`) 스택과 절대 병합되지 않고 별도 슬롯(또는 기존 유료 스택)에 수납되어야 한다.
- **Actual:** `Main 2` 상점에서 미결제 `ScrollIdentify` 1개를 집은 뒤(`shop_debts[Main 2] += 20`), `Sack`에 들어 있던 유료 `ScrollIdentify` 1개를 꺼내면 수량 `2`짜리 미결제 스택이 된다. 이를 상점 안에 버리면 [items.rs](../../crates/aihack-runtime/src/systems/items.rs) `L240-249`가 `price * 2 = 40`골드를 차감해 같은 상점의 다른 미결제 상품 채무까지 무단 소거한다(또는 버리지 않으면 유료 아이템이 미결제 처리된다).
- **Impact:** `A37-02` 상점별 채무 원장(`shop_debts`) 정합성 파괴 및 결정론적 채무 소거 악용 가능.
- **Suggested Fix:** [containers.rs](../../crates/aihack-runtime/src/systems/containers.rs) `L362-366`의 `stack_target` 조건에 `&& existing.item_unpaid() != Some(true)`를 추가한다.
- **Re-audit Method:** [audit37_remediation.rs](../../tests/audit37_remediation.rs)에 회귀 테스트 추가: `Main 2`에서 미결제 `ScrollIdentify` 픽업 후 `Sack`의 유료 `ScrollIdentify`를 `ContainerTake`했을 때 별도 슬롯에 분리 저장되고, 미결제 1개 드롭 시 1개분 가격만 차감됨을 검증.
- **Owner:** Coder
- **Notes:** `A37-02` 부분 재개 사유.

### `[DBG-F008]` `dip` 제자리 변환(`spawn_or_replace_single`)이 미결제(`unpaid`) 플래그를 유지해 가격 변동 채무 왜곡 유발

- **Pass:** Debug
- **Pattern:** `DBG-002` / `TEST-001` (Unpaid Lifecycle Drift on Alchemy/Dilution)
- **Area:** [dip.rs](../../crates/aihack-runtime/src/systems/dip.rs) (`L556-638`, 특히 `L627-637`), [items.rs](../../crates/aihack-runtime/src/systems/items.rs) (`L232-255`)
- **Severity:** `Major`
- **Status:** `Needs Fix`
- **Summary:** 수량 1개인 미결제 물약이나 두루마리를 `#dip`(물 희석·세척 또는 물약 연금술)으로 다른 `ItemKind`로 변환할 때 `spawn_or_replace_single`이 `unpaid`/`unpaid_level`을 정리하지 않아, 변환 후 상점에 버리면 원래 청구액이 아닌 변환된 아이템 가격으로 채무가 차감된다.
- **Evidence:** [dip.rs](../../crates/aihack-runtime/src/systems/dip.rs) `L627-637` (`source_qty <= 1`이고 병합 대상이 없을 때)은 `entities.set_item_kind_and_data(source_item, new_kind, new_data)`로 아이템 종류와 `ItemData.base_price`를 제자리 교체하면서도 `set_item_unpaid(source_item, false)` / `set_item_unpaid_level(source_item, None)`을 호출하지 않는다. 이후 상점 내 드롭 시 [items.rs](../../crates/aihack-runtime/src/systems/items.rs) `L240-249`는 변경된 `base_price`로 `sub_shop_debt`를 실행한다.
- **Expected:** 미결제 아이템이 `#dip`으로 다른 종류의 아이템으로 변질·소비되면 `mark_item_consumed` (`A37-01`) 및 `throw_item` ([projectiles.rs](../../crates/aihack-runtime/src/systems/projectiles.rs) `L308-310`)과 일관되게 `unpaid = false`, `unpaid_level = None`으로 정리하고 원래 상점 채무 `shop_debts[origin]`은 그대로 유지해야 한다.
- **Actual:** (1) 미결제 `PotionHealing`(50g)을 유료 `PotionHealing`에 담가 `PotionExtraHealing`(100g)으로 합성([dip.rs](../../crates/aihack-runtime/src/systems/dip.rs) `L346-348`)한 뒤 상점에 버리면 `100g`이 환불되어 다른 상품 채무 `50g`이 공짜로 소거된다. (2) 미결제 `ScrollEnchantArmor`(80g)를 물에 세척해 `ScrollBlank`(10g)로 만든 뒤 버리면 `10g`만 환불되고 `70g` 채무가 남으면서 바닥에 미결제 `ScrollBlank`가 남는다.
- **Impact:** `A37-01`·`A37-02` 상점 채무 원장 정합성 훼손 및 연금술 채무 소거 악용.
- **Suggested Fix:** [dip.rs](../../crates/aihack-runtime/src/systems/dip.rs) `L628-635`에서 `source_item`이 제자리 변환될 때(`new_kind` 변경 시 또는 변질 경로 전체에서) `entities.set_item_unpaid(source_item, false); entities.set_item_unpaid_level(source_item, None);`을 호출하고 `shop_debts[origin]`은 유지한다.
- **Re-audit Method:** [audit37_remediation.rs](../../tests/audit37_remediation.rs)에 회귀 테스트 추가: 미결제 `ScrollEnchantArmor` 물 세척 및 미결제 `PotionHealing` + 유료 `PotionHealing` 연금술 후 `item_unpaid == false`, `shop_debts[origin]` 불변, `SaveV4` 왕복 성공 확인.
- **Owner:** Coder
- **Notes:** `A37-01`·`A37-02` 연장선 결함.

### `[DBG-F009]` `GameSnapshot::stable_hash()`가 `WorldState::learned_spells`를 누락

- **Pass:** Debug
- **Pattern:** `DBG-002` (Incomplete Deterministic Snapshot Projection)
- **Area:** [snapshot.rs](../../crates/aihack-runtime/src/snapshot.rs) (`L144-190`, `L301-348`) vs [world.rs](../../crates/aihack-core/src/world.rs) (`L71`)
- **Severity:** `Major`
- **Status:** `Needs Fix`
- **Summary:** `GameSnapshot`이 영속 캠페인 상태인 `world.learned_spells`를 투영하지 않아, 습득한 주문 집합이나 기억 만료 시점(`learned_at_turn`)이 달라 후속 `CommandIntent::Cast` 결과가 달라지는 두 상태가 동일한 `SnapshotHash`를 산출한다.
- **Evidence:** [world.rs](../../crates/aihack-core/src/world.rs) `L70-71`의 `pub learned_spells: Vec<LearnedSpell>`는 [spells.rs](../../crates/aihack-runtime/src/systems/spells.rs) `L26-48` (`knows_spell_at`, `is_spell_expired`)과 [observation.rs](../../crates/aihack-runtime/src/observation.rs) `L884-890`의 합법 행동 생성을 직접 좌우한다. 그러나 [snapshot.rs](../../crates/aihack-runtime/src/snapshot.rs) `L144-190` (`GameSnapshot`) 및 `L301-348` (`from_world`)에는 `learned_spells` 필드가 존재하지 않는다. *(참고: 캠페인 가변 액터 필드인 `stats.max_hp`/`ac`/`speed`/`resistances` 역시 `EntitySnapshot`에 미포함되어 있으나, 최우선 차단 결함은 `learned_spells` 누락이다.)*
- **Expected:** 후속 명령 수락 여부와 실행 결과가 달라지는 캠페인 상태 차이(`learned_spells` 종류·`learned_at_turn`)는 반드시 서로 다른 `GameSnapshot::stable_hash()`를 생성해야 하며, 레거시 V1/R9 해시는 불변이어야 한다.
- **Actual:** `world.learned_spells`를 변경해도(주문 습득 유무 또는 `20_000`턴 만료 경계 전후 `learned_at_turn` 차이) `snapshot().stable_hash()`가 완전히 동일하다.
- **Impact:** 결정론적 스냅샷 해시 및 `SessionRevision` 기반 stale 판정(`SC-LLM-02`, `A37-06` 동일 유형 결함) 신뢰성 저하.
- **Suggested Fix:** [snapshot.rs](../../crates/aihack-runtime/src/snapshot.rs) `L189` 인근 `GameSnapshot`에 `#[serde(default, skip_serializing_if = "Vec::is_empty")] pub learned_spells: Vec<aihack_core::campaign::LearnedSpell>`을 추가하고 `from_world`에서 `world.learned_spells.clone()`을 대입한다. 레거시 V1은 `learned_spells`가 항상 비어 있으므로 `skip_serializing_if = "Vec::is_empty"`로 V1/R9 골든 해시가 비트 단위로 보존된다.
- **Re-audit Method:** [audit37_remediation.rs](../../tests/audit37_remediation.rs)에 `learned_spells`만 다른 두 유효 `SaveV4` 상태의 `stable_hash()`가 서로 다르고, 동일 `Cast` 명령 결과가 분기함을 검증하는 테스트 추가 + `long_run` R9 해시 불변 확인.
- **Owner:** Coder
- **Notes:** `A37-06` 부분 재개 사유.

### `[DBG-F010]` 일반 장비·식량·도구·시작 소지품을 포함한 모든 아이템이 미감정(`?`)으로 표시되고 감정 자원을 낭비하는 버그

- **Pass:** Debug
- **Pattern:** `DBG-001` / `IMP-001` (Missing Identification Category Distinction Across Observation, TUI, and Identify Systems)
- **Area:** [world.rs](../../crates/aihack-runtime/src/world.rs) (`L223-225`), [item.rs](../../crates/aihack-core/src/domain/item.rs) (`L61-65, L85-86`), [items.toml](../../crates/aihack-content/src/data/items.toml) (`L52-65, L326-339`), [observation.rs](../../crates/aihack-runtime/src/observation.rs) (`L323, L383, L510, L1230-1239`), [bootstrap.rs](../../crates/aihack-runtime/src/bootstrap.rs) (`L322-345, L1113-1139`), [projectiles.rs](../../crates/aihack-runtime/src/systems/projectiles.rs) (`L447-451`), [items.rs](../../crates/aihack-runtime/src/systems/items.rs) (`L828-860`), [spells.rs](../../crates/aihack-runtime/src/systems/spells.rs) (`L503-522`), [npc.rs](../../crates/aihack-runtime/src/systems/npc.rs) (`L423, L471, L490-501`), [terrain.rs](../../crates/aihack-runtime/src/systems/terrain.rs) (`L68-78`), [input.rs](../../apps/aihack-tui/src/tui/input.rs) (`L147-170`), [labels.rs](../../apps/aihack-tui/src/tui/labels.rs) (`L128-137`)
- **Severity:** `Major`
- **Status:** `Needs Fix`
- **Summary:** 사용자 제보("모든 아이템이 미감정으로 나오는 버그")가 **100% 사실로 확인**됐다. 캠페인과 레거시 모드 모두에서 일반 무기·방어구·식량·바위·도구·보석·시체·`AmuletAscension`·퀘스트 아티팩트·시작 소지품까지 전부 `ItemObservation.identified == false`로 투영되어 TUI 인벤토리 모든 줄에 `" ?"`가 붙고 `[? item]` 라벨이 상시 노출되며, 5개 게임플레이 감정 시스템이 일반 장비에 두루마리/주문/골드를 낭비한다.
- **Evidence:** 5개 복합 근본 원인(`RC-1`..`RC-5`) 확인:
  1. **`RC-1` (주원인 — 비풀(non-pooled) 일반 아이템 무시):** [item.rs](../../crates/aihack-core/src/domain/item.rs) `L61-65`와 [lib.rs](../../crates/aihack-content/src/lib.rs) `L585-591`은 130종 중 82종(물약 12, 두루마리 8, 반지 12, 부적 6, P12 완드 16, 마법서 28)에만 `unidentified_pool`을 두고 나머지 48종(무기 14, 방어구 12, 식량 2, 시체 2, 도구 11, 보석 2, `AmuletAscension` 1, 예외 4종)은 외형 풀이 없다. 그러나 [world.rs](../../crates/aihack-runtime/src/world.rs) `L223-225`의 `is_item_identified`는 `self.identified_items.contains(&kind)`만 검사하며 `identified_items`는 빈 `Vec`로 시작한다([bootstrap.rs](../../crates/aihack-runtime/src/bootstrap.rs) `L1646`). 이로 인해 [observation.rs](../../crates/aihack-runtime/src/observation.rs) `L383, L510`이 모든 아이템에 `identified = false`를 반환하고, [input.rs](../../apps/aihack-tui/src/tui/input.rs) `L156`이 전 항목에 `" ?"`를 붙이며 [labels.rs](../../apps/aihack-tui/src/tui/labels.rs) `L128-137`이 `[? item]`을 상시 띄운다. 또한 비지정 `ScrollIdentify`([items.rs](../../crates/aihack-runtime/src/systems/items.rs) `L828-844`), 지정 `Identify` 합법 목록([observation.rs](../../crates/aihack-runtime/src/observation.rs) `L1230-1239`), `IdentifySpell`([spells.rs](../../crates/aihack-runtime/src/systems/spells.rs) `L503-522`), 사제·오라클 유료 감정([npc.rs](../../crates/aihack-runtime/src/systems/npc.rs) `L423, L471, L490-501`), 분수 물의 요정([terrain.rs](../../crates/aihack-runtime/src/systems/terrain.rs) `L68-78`) 5곳 모두 일반 무기·식량을 우선 소모 대상으로 잡는다. *(반면 [service.rs](../../crates/aihack-llm/src/service.rs) `L144`와 [lib.rs](../../apps/aihack-headless/src/lib.rs) `L325`는 `appearance.is_some()`/`is_none()`으로 국소 우회하고 있었다.)*
  2. **`RC-2` (시작 소지품 미감정):** [bootstrap.rs](../../crates/aihack-runtime/src/bootstrap.rs) `L322-345`는 시작 소지품에 `buc_known = true`, `enchant_known = true`를 설정하면서도 `state.identified_items`에는 추가하지 않아, Cleric/Wizard/Monk/Archeologist가 시작 시 보유한 `ScrollIdentify`조차 난수 라벨로 표시되어 지정 감정 메뉴를 열지 못한다.
  3. **`RC-3` (`WandMagicMissile`·`WandFire` 분열 버그):** [item.rs](../../crates/aihack-core/src/domain/item.rs) `L85-86`과 [items.toml](../../crates/aihack-content/src/data/items.toml) `L52-65, L326-339`에서 이 두 완드만 `appearance: false` 및 `unidentified_pool` 누락 상태이며([appearance.rs](../../crates/aihack-runtime/src/appearance.rs) `L63-82` `WAND_APPEARANCES`는 이미 18칸 보유), [projectiles.rs](../../crates/aihack-runtime/src/systems/projectiles.rs) `L447-451`이 이 둘을 자프 자동 식별에서 명시적으로 제외한다. 그런데 Audit 36 `SEC-F002`([observation.rs](../../crates/aihack-runtime/src/observation.rs) `L1040-1042`)는 `WandFire` 각인에 `is_item_identified(WandFire)`를 요구하므로, `WandFire`는 평문 이름 `"wand of fire"`를 노출하면서도 `"wand of fire ?"`로 표시되고 자프해도 영구히 식별되지 않는다.
  4. **`RC-4` (외형 풀 기반 퀘스트 아티팩트):** `AmuletReflection`·`AmuletEsp` 기반 퀘스트 아티팩트([campaign.rs](../../crates/aihack-core/src/campaign.rs) `L387, L447`)는 [bootstrap.rs](../../crates/aihack-runtime/src/bootstrap.rs) `L1113-1139`에서 `artifact_id`·`buc_known`·`enchant_known`이 설정되지만 [observation.rs](../../crates/aihack-runtime/src/observation.rs) `L383`이 `entity.item_artifact_id().is_some()`을 `identified = true`로 취급하지 않아 고유 아티팩트 이름 옆에 `" ?"`가 붙는다.
  5. **`RC-5` (종류 감정 vs BUC/인챈트 감정 구분):** 던전 전리품 일반 무기·방어구는 `buc_known = false`, `enchant_known = false`로 숨겨지는 것이 정상(`DEF-06`/`MAJ-03`)이며, `RC-1` 수정 후 일반 장비는 `" ?"` 없이 표시되되 미감정 BUC/인챈트는 계속 은닉되고 `ScrollIdentify` 대상 우선순위에서는 미감정 마법 품목 다음 순위로만 감정된다.
- **Expected:** 비풀 일반 품목(무기 14·방어구 12·식량 2·시체 2·도구 11·보석 2·`AmuletAscension`·`PotionWater`·`ScrollBlank`) 및 고유 아티팩트는 종류가 자동 식별(`identified == true`)되어 `" ?"`와 `[? item]`을 유발하지 않고, 마법 품목(물약 12·두루마리 8·반지 12·부적 6·마법서 28·완드 18)만 미감정 외형+`" ?"`로 표시되며, 캠페인 시작 소지품의 마법 품목은 NetHack 관례대로 시작 시 종류 식별되어야 한다(단, `SEC-F002`/`MAJ-03` 은닉과 레거시 V1/R9 해시 100% 보존).
- **Actual:** 전 품목이 `identified == false`로 노출되어 TUI 가독성이 크게 훼손되고 감정 두루마리/주문/NPC 기부가 일반 장비에 낭비된다.
- **Impact:** 핵심 플레이어 경험(TUI 인벤토리·라벨)과 감정 경제 전반이 손상됨.
- **Suggested Fix (9단계 시정 계획 — `MAJ-03`/`SEC-F002` 및 레거시 V1/R9 해시 보존):**
  1. [item.rs](../../crates/aihack-core/src/domain/item.rs) `L61-65, L85-86`: `pub const fn requires_kind_identification(self) -> bool` 추가(`self.has_randomized_appearance()`) 및 `WandMagicMissile`·`WandFire`를 `appearance: true`로 전환.
  2. [items.toml](../../crates/aihack-content/src/data/items.toml) `L52-65, L326-339` + [r7-content.sha256](../provenance/r7-content.sha256) + [PROVENANCE.md](../../PROVENANCE.md) + content golden hash: `item.wand.magic_missile`·`item.wand.fire`에 `unidentified_pool="wand"` 추가 및 LF SHA-256·provenance 동기화 *(또는 `items.toml` 불변 유지가 필요할 경우 `requires_kind_identification`에 예외 분기 적용하되 `unidentified_pool="wand"` 방식이 `WandFire` 평문 누출까지 함께 닫아 권장됨)*.
  3. [world.rs](../../crates/aihack-runtime/src/world.rs) `L223-225`: `is_item_identified`를 `!kind.requires_kind_identification() || self.identified_items.contains(&kind)`로 수정(`world.identified_items` `Vec`와 레거시 V1/R9 스냅샷 해시 무변경; [golden_phase8_rules.rs](../../tests/golden_phase8_rules.rs) `L178` 및 [save_load.rs](../../tests/save_load.rs) `L138` 보존).
  4. [observation.rs](../../crates/aihack-runtime/src/observation.rs) `L323, L383, L510`: `let identified = entity.item_artifact_id().is_some() || world.is_item_identified(kind);` 적용 및 바닥 `appearance` 계산 시 `entity.item_artifact_id().is_none()` 가드 추가.
  5. [projectiles.rs](../../crates/aihack-runtime/src/systems/projectiles.rs) `L447-451`: `!matches!(wand_kind, ItemKind::WandMagicMissile | ItemKind::WandFire)` 제외 조건 제거로 모든 완드 자프 시 자동 식별.
  6. [bootstrap.rs](../../crates/aihack-runtime/src/bootstrap.rs) `L322-345`: `campaign_world_with_build`에서 시작 소지품 중 `kind.requires_kind_identification()`인 종류를 `state.identified_items`에 중복 없이 추가(레거시 `initial_world()`는 수정 금지).
  7. [items.rs](../../crates/aihack-runtime/src/systems/items.rs) `L828-860`, [spells.rs](../../crates/aihack-runtime/src/systems/spells.rs) `L503-522`, [npc.rs](../../crates/aihack-runtime/src/systems/npc.rs) `L490-501`, [terrain.rs](../../crates/aihack-runtime/src/systems/terrain.rs) `L68-78`: 3단계 수정과 함께 `entity.item_artifact_id().is_none()` 가드를 더해 진짜 미감정 마법 품목 우선 -> 미감정 BUC/인챈트 순으로 감정하도록 정렬.
  8. `SEC-F002` / `MAJ-03` 검증 유지: `WandWishing`, `WandFire`, 12물약, 8두루마리, 12반지, 6부적, 28마법서는 미식별 시 계속 `identified == false` 유지; `PotionWater`는 종류만 보이고 `buc_known == false`가 [observation.rs](../../crates/aihack-runtime/src/observation.rs) `L1157-1160` 및 [dip.rs](../../crates/aihack-runtime/src/systems/dip.rs) `L112-121`의 성수/저주 은닉을 유지해 [audit36_remediation.rs](../../tests/audit36_remediation.rs) `L1324-1488` 통과 보장.
  9. 영향 테스트 정비 및 신규 회귀 추가: [stage1_fixes.rs](../../tests/stage1_fixes.rs) `L520-560` (시작 소지품 사전 식별 시 비시작 물약 사용으로 조정), [campaign_p7.rs](../../tests/campaign_p7.rs) `L725-730`, [stage6_p12.rs](../../tests/stage6_p12.rs) `L1082-1099` (18완드 vs 18외형 풀 유일성 확인), 그리고 (a) Turn-0 일반 장비 `" ?"`/`[? item]` 부재, (b) 5개 감정 시스템의 일반 장비 건너뛰기, (c) `WandFire`/`WandMagicMissile` 미감정 마스킹 및 자프 식별, (d) 퀘스트 부적 아티팩트 `identified == true` 회귀 테스트 추가.
- **Re-audit Method:** 위 신규 회귀 4종 + [audit35_remediation.rs](../../tests/audit35_remediation.rs), [audit36_remediation.rs](../../tests/audit36_remediation.rs), [audit37_remediation.rs](../../tests/audit37_remediation.rs), `long_run` R9 해시, 전체 워크스페이스 테스트 및 R7/R8 체크포인트 통과 확인.
- **Owner:** Coder
- **Notes:** Cross-Pass Conflict `XPF-F003`과 연계됨.

---

## 5. Pass 3: Security Findings

*(긍정적 통제 확인: [save.rs](../../crates/aihack-runtime/src/save.rs) `ArtifactStore`의 `cap-std` 디렉터리 핸들·no-follow 심볼릭 링크 차단·단일 하드링크 검사·원자적 임시 파일 교체·Unix `0600` 권한, [service.rs](../../crates/aihack-llm/src/service.rs)·[transport.rs](../../crates/aihack-llm/src/transport.rs)의 루프백 고정·DNS 핀닝·프록시/리다이렉트 차단·32 KiB/64 KiB 제한·`deny_unknown_fields`·미식별 `kind` 마스킹, 그리고 `a48441f`의 `Planes 5` 대제단 불변성 및 P12 `V3 -> V4` 비파괴 승격 검증이 정상 동작함을 확인했다.)*

### `[SEC-F004]` 전이 의존성 `cargo audit` 허용 `unsound` 경고 2건 (`rustix 1.1.4`, `tokio 1.52.4`)

- **Pass:** Security
- **Pattern:** `SEC-006` (Allowed Transitive Dependency Advisory)
- **Area:** [Cargo.lock](../../Cargo.lock), [deny.toml](../../deny.toml)
- **Severity:** `Minor`
- **Status:** `Accepted Risk`
- **Summary:** `cargo audit --no-fetch` (캐시 DB 1,571개 공지, 318개 의존성)에서 하드 취약점 0건, 허용 `unsound` 경고 2건(`rustix 1.1.4` `RUSTSEC-2026-0486`, `tokio 1.52.4` `RUSTSEC-2026-0386`)이 유지되고 있으며, `cargo deny check licenses bans sources`는 통과한다.
- **Evidence:** `cargo audit --no-fetch` exit `0` (`warning: 2 allowed warnings found`: `rustix 1.1.4` xattr zero-length buffer, `tokio 1.52.4` `AsyncFd::new` I/O safety); 워크스페이스 자체 코드 `unsafe` 0건; `cargo deny check licenses bans sources` exit `0`.
- **Expected:** 미조치 High/Critical CVE 0건 및 허용 전이 경고의 명시적 추적.
- **Actual:** 두 건의 전이 `unsound` 경고가 허용 경고로 잔존하며, `Cargo.lock` 동결 정책 및 `unsafe` 0건 범위 내에서 관리 중이다.
- **Impact:** Windows 호스트 및 루프백 전용 `reqwest blocking` 경로에서 즉각적 악용 가능성은 낮으나, 정기 의존성 유지보수 시 업스트림 패치 반영이 필요하다.
- **Suggested Fix:** 호환 패치 버전 출시 및 `Cargo.lock` 갱신 주기 도래 시 `rustix`/`tokio` 버전을 상향하고 `dependency-duplicate-budget.json`과 함께 재검증한다.
- **Re-audit Method:** `cargo audit` (또는 네트워크 격리 시 `--no-fetch`) 및 `cargo deny check licenses bans sources` 재실행.
- **Owner:** Maintainer / Supply Chain
- **Notes:** 섹션 8(`Accepted Risks`)에 소유자·근거·재검토 조건 기록.

### `[SEC-F005]` Turn>0 `PotionGainLevel` 세이브 검증 휴리스틱 완화 및 `ScrollLevelTeleport` 상점 절도/소코반 우회

- **Pass:** Security
- **Pattern:** `SEC-005` / `DBG-002` (Save Anti-Tamper Tolerance & Teleport Guard Consistency)
- **Area:** [campaign.rs](../../crates/aihack-runtime/src/campaign.rs) (`L228-233`, `L248-266`), [items.rs](../../crates/aihack-runtime/src/systems/items.rs) (`L880-930`), [stairs.rs](../../crates/aihack-runtime/src/systems/stairs.rs) (`L53, L99`)
- **Severity:** `Minor`
- **Status:** `Needs Fix`
- **Summary:** (1) `turn >= 9`인 변조 `SaveV4`에서 월드 어딘가에 미소비 `PotionGainLevel` 엔티티가 존재하기만 해도 `identified_items`에 `PotionGainLevel`을 추가하면 `xp = 180` 및 초과 `max_hp`/`max_mp` 상한이 열리며, (2) `ScrollLevelTeleport`가 상점 층을 이탈할 때 `check_shop_theft_on_move_or_stairs`를 호출하지 않고 `Sokoban 1..4` 내부 층 간 이동도 허용한다.
- **Evidence:**
  1. [campaign.rs](../../crates/aihack-runtime/src/campaign.rs) `L228-233`: `used_gain_level`이 `world.identified_items.contains(&ItemKind::PotionGainLevel)`과 전체 엔티티 중 `PotionGainLevel` 존재 여부(`Consumed` 여부 미검사)만 확인해, `turn >= 9`이면 `L250, L258-262`에서 `max_potion_xp = 180`과 추가 HP/MP 버퍼를 허용한다.
  2. [items.rs](../../crates/aihack-runtime/src/systems/items.rs) `L880-930`: `stairs.rs` `L53, L99`와 달리 `world.set_player_location(to_level, to_pos)` 호출 전에 `npc::check_shop_theft_on_move_or_stairs(world, true)`를 호출하지 않아 미결제 채무 보유 상태로 `Main 2`에서 탈출해도 상점주인이 적대화되지 않는다. 또한 `BranchId::Sokoban`에서 읽으면 `Sokoban 1 -> Sokoban 4`로 층을 건너뛸 수 있다(도착점은 `x = 42` 서쪽이므로 4층 퍼즐 자체는 여전히 봉쇄됨).
- **Expected:** `ScrollLevelTeleport`로 상점 층을 떠날 때 계단 이동과 동일하게 상점 절도 적대화 검사가 수행되어야 하며(소코반 층 건너뛰기 정책도 명시/차단 권장), `campaign::validate`의 Turn>0 `PotionGainLevel` 경계는 소비 근거를 강화하거나 휴리스틱 한계를 명확히 문서화해야 한다.
- **Actual:** `ScrollLevelTeleport`가 상점 절도 검사를 건너뛰고 소코반 1~3층 퍼즐을 우회하며, Turn>=9 세이브 변조 시 `identified_items` 한 줄 편집으로 경험치/스탯 상한을 완화할 수 있다.
- **Impact:** Turn-0 세이브 위조(`SEC-F001`)는 여전히 엄격히 차단되므로 치명적은 아니나, 상점 절도 일관성과 Turn>0 세이브 무결성 강도가 낮아진다.
- **Suggested Fix:** [items.rs](../../crates/aihack-runtime/src/systems/items.rs) `L916` 직전에 `events.extend(crate::systems::npc::check_shop_theft_on_move_or_stairs(world, true));`를 추가하고 `from.branch == BranchId::Sokoban`에서의 `LevelTeleport`를 차단(또는 거부 메시지 출력)한다. [campaign.rs](../../crates/aihack-runtime/src/campaign.rs) `L228-233`은 `PotionGainLevel` 소비 수량 추적 또는 `Consumed`/부분 소모 근거로 강화하거나 설계 한계를 명시한다.
- **Re-audit Method:** `Main 2` 미결제 채무 상태에서 `ScrollLevelTeleport` 시 `Main 2` 상점주인이 `Faction::Hostile`로 전환되는지, 소코반에서 `ScrollLevelTeleport`가 차단되는지 회귀 테스트로 검증.
- **Owner:** Coder
- **Notes:** 기존 Audit 36 `SEC-F001` Turn-0 게이트를 재개하지 않는 별도 경미 보강 항목.

---

## 6. Cross-Pass Conflicts

*(이전 `XPF-F001` 및 `XPF-F002`는 커밋 `a48441f`에서 종결 확인됨.)*

### `[XPF-F003]` 일반/시작 아이템 감정 UX 복구 (`DBG-F010`) vs 미식별 마법 품목 정보 은닉 (`SEC-F002` / `MAJ-03`)

- **Related Findings:** `DBG-F010` (Pass 2, `Needs Fix`), `SEC-F002` (Pass 3, `Closed`), `IMP-F008` (Pass 1, `Closed (In-Session)`)
- **Conflict:** Pass 2(`DBG-F010`)는 일반 무기·방어구·식량·도구·아티팩트 및 캠페인 시작 소지품이 TUI에서 `" ?"`/`[? item]`으로 오표시되고 감정 자원을 낭비하지 않도록 `is_item_identified`가 `true`를 반환할 것을 요구한다. 반면 Pass 3(`SEC-F002` / Audit 35 `MAJ-03`)는 외형 풀이 있는 미식별 마법 아이템(물약·두루마리·반지·부적·마법서·완드)과 미감정 BUC/인챈트 정보가 `Observation`, `legal_actions`, TUI 메뉴, 로그, `LlmObservationView` 어디에서도 누출되지 않을 것을 요구한다.
- **Resolution:** 종류 식별 필요 여부를 `ItemKind::requires_kind_identification()`(외형 풀을 가진 84종 마법 품목: 기존 82종 + `WandMagicMissile`/`WandFire`)으로 명확히 분리한다. 비풀 일반 품목과 고유 아티팩트는 `is_item_identified == true`로 처리하되 던전 전리품의 `buc_known`/`enchant_known`은 기존대로 `false` 은닉을 유지하고, 외형 풀 84종 마법 품목은 사용·감정 전까지 `SEC-F002` 마스킹을 100% 유지한다. 캠페인 시작 소지품의 마법 품목만 `bootstrap.rs`에서 명시적으로 사전 식별하며, 레거시 2층 모드 `initial_world()`는 변경하지 않아 V1/R9 해시를 보존한다.
- **Gate Impact:** `DBG-F010` 수정 시 `audit35_remediation`, `audit36_remediation` (`a36_sec_f002_*`), `audit37_remediation`, `long_run` R9 해시가 단 한 건도 약화되거나 실패해서는 안 된다.
- **Required Fix Before PASS:** `DBG-F010` 9단계 시정 계획 적용 및 Pass 2/Pass 3 양측 회귀 동시 통과.

---

## 7. Required Fixes Before PASS

다음 **6건의 잔여 `Needs Fix` (Major 4건 + Minor 2건)**를 시정하고 재감사 통과 후 `PASS`로 전환한다. *(현재 작업 트리에 이미 반영·검증된 `IMP-F008` 8개 파일은 그대로 보존한다.)*

1. **Major 차단 결함 (4건):**
   - `DBG-F007`: [containers.rs](../../crates/aihack-runtime/src/systems/containers.rs) `L362-366` `container_take` 스택 병합에 `&& existing.item_unpaid() != Some(true)` 가드 추가 + 회귀 테스트.
   - `DBG-F008`: [dip.rs](../../crates/aihack-runtime/src/systems/dip.rs) `L628-635` `spawn_or_replace_single` 제자리 변환 시 `unpaid`/`unpaid_level` 정리(`shop_debts[origin]` 보존) + 회귀 테스트.
   - `DBG-F009`: [snapshot.rs](../../crates/aihack-runtime/src/snapshot.rs) `L189` `GameSnapshot`에 `learned_spells` (`skip_serializing_if = "Vec::is_empty"`) 투영 추가 + 해시 분기 및 레거시 V1/R9 불변 회귀 테스트.
   - `DBG-F010` (`XPF-F003`): [item.rs](../../crates/aihack-core/src/domain/item.rs), [items.toml](../../crates/aihack-content/src/data/items.toml) (+ [r7-content.sha256](../provenance/r7-content.sha256)·[PROVENANCE.md](../../PROVENANCE.md)), [world.rs](../../crates/aihack-runtime/src/world.rs), [observation.rs](../../crates/aihack-runtime/src/observation.rs), [projectiles.rs](../../crates/aihack-runtime/src/systems/projectiles.rs), [bootstrap.rs](../../crates/aihack-runtime/src/bootstrap.rs), 감정 시스템 4곳([items.rs](../../crates/aihack-runtime/src/systems/items.rs), [spells.rs](../../crates/aihack-runtime/src/systems/spells.rs), [npc.rs](../../crates/aihack-runtime/src/systems/npc.rs), [terrain.rs](../../crates/aihack-runtime/src/systems/terrain.rs))에 9단계 감정 시정 적용 및 `SEC-F002`/레거시 V1/R9 보존 검증.
2. **Minor 정리 결함 (2건):**
   - `IMP-F007`: [README.md](../../README.md) `L11, L13, L15, L17, L19`를 `SAVE_SCHEMA_VERSION_V4 = 4`로 동기화 및 [play_menu.rs](../../apps/aihack-tui/src/tui/play_menu.rs) `L277-278` `$` 메뉴 상점 채무 표기 정렬.
   - `SEC-F005`: [items.rs](../../crates/aihack-runtime/src/systems/items.rs) `L916` `ScrollLevelTeleport` 이탈 시 `check_shop_theft_on_move_or_stairs(world, true)` 호출(+ 소코반 층 건너뛰기 가드) 및 [campaign.rs](../../crates/aihack-runtime/src/campaign.rs) `L228-233` `PotionGainLevel` 검증 경계 보강/명시.

---

## 8. Accepted Risks

- **`SEC-F004` (`Accepted Risk`):** 전이 의존성 `rustix 1.1.4` (`RUSTSEC-2026-0486`, `unsound`) 및 `tokio 1.52.4` (`RUSTSEC-2026-0386`, `unsound`).
  - **영향 범위:** `termina`/`tempfile`/`cap-*`/`crossterm` 및 `reqwest`/`hyper`/`tower` 경유 전이 의존성(워크스페이스 자체 `unsafe` 0건, 로컬 루프백 전용 HTTP).
  - **소유자:** Maintainer / Supply Chain.
  - **만료·재검토 조건:** 차기 `Cargo.lock` 의존성 갱신 또는 릴리스 번들 생성 시 업스트림 패치 버전 가용성을 재검토하고 `cargo audit`·`cargo deny`를 재실행한다.

---

## 9. Needs Spec Clarification

- 본 감사 시점에서는 미결정 사양(`Needs Spec Clarification`) 항목이 없다. Audit 36 `IMP-F006` (`mithril` 면제)과 Audit 37 `A37-04` (소코반 퍼즐 필수화), `A37-05` (`SaveV4` 및 P12 `V3` 승격 정책), Phase 2 `IMP-F008` (`ADR-P13-03` 13직업 시작 소지품) 모두 문서 계약으로 확정되었다.

---

## 10. Re-audit Checklist

Audit 39 재감사 시 아래 항목을 전수 확인한다:

- [ ] `DBG-F007`: `container_take`가 유료 아이템을 미결제 스택과 병합하지 않으며, 상점 드롭 환불이 1개분만 차감됨을 회귀 테스트로 확인.
- [ ] `DBG-F008`: 미결제 물약 연금술 및 미결제 두루마리 세척 후 `unpaid == false`, `shop_debts[origin]` 유지, `SaveV4` 왕복 성공을 회귀 테스트로 확인.
- [ ] `DBG-F009`: `learned_spells`만 다른 두 캠페인 상태의 `GameSnapshot::stable_hash()`가 다르고, 레거시 V1/`long_run` R9 해시가 불변임을 확인.
- [ ] `DBG-F010` + `XPF-F003`: 일반 장비/식량/도구/아티팩트/시작 소지품에 `" ?"`와 `[? item]`이 사라지고, 5개 감정 시스템이 미감정 마법 품목을 우선하며, `WandFire`·`WandMagicMissile`·물약·두루마리·반지·부적·마법서가 `SEC-F002`/`MAJ-03` 은닉 계약을 100% 유지함을 확인.
- [ ] `IMP-F007`: [README.md](../../README.md) 5개 언어 `SAVE_SCHEMA_VERSION_V4 = 4` 동기화 및 [play_menu.rs](../../apps/aihack-tui/src/tui/play_menu.rs) 채무 표기 확인.
- [ ] `SEC-F005`: `ScrollLevelTeleport` 상점 이탈 절도 적대화 및 소코반/Turn>0 `PotionGainLevel` 경계 확인.
- [ ] Phase 2 `IMP-F008` 미커밋 8개 파일(`ADR-P13-03`)이 훼손 없이 보존되었음을 확인.
- [ ] 전체 검증 게이트(`cargo fmt --all -- --check`, `cargo clippy -j 2 --workspace --all-targets --locked -- -D warnings`, `cargo audit --no-fetch`, `cargo deny check licenses bans sources`, Git Bash `scripts/r7_checkpoint.sh` & `scripts/r8_checkpoint.sh`, `cargo test -j 2 --workspace --all-targets --locked --no-fail-fast`, `cargo build -j 2 --workspace --all-targets --release --locked`) 전원 `EXIT 0` 확인.

---

## 11. Final Decision

- **판정:** **`HOLD`**
- **근거:** 커밋 `a48441f`는 Audit 36의 모든 차단·경미 결함(Critical 2, Major 8, Minor 3, Open 1, Clarification 1, XPF 2)과 Audit 37의 4개 핵심 결함(`A37-01`, `A37-03`, `A37-04`, `A37-05`)을 성공적으로 종결했고, 동일 세션 Phase 2에서 13직업 고유 시작 소지품 및 Turn-0 과중량 봉쇄(`IMP-F008`)까지 시정·검증(105 스위트, 589 PASS)을 마쳤다. 그러나 독립 3-Pass 재감사 및 아이템 감정 파이프라인 추적에서 **Major 4건**(`DBG-F007` 컨테이너 미결제 스택 병합 채무 악용, `DBG-F008` `#dip` 제자리 변환 미결제 가격 왜곡, `DBG-F009` `GameSnapshot` `learned_spells` 해시 누락, `DBG-F010` 전 품목 미감정 표시 및 감정 자원 낭비)과 **Minor 2건**(`IMP-F007` README V3 잔존·TUI 채무 표기, `SEC-F005` `ScrollLevelTeleport` 상점 절도 누락·Turn>0 `PotionGainLevel` 경계)이 확인됐다. [AI_AUDIT_DOC_STANDARD.md](../../AI_AUDIT_DOC_STANDARD.md) 9절에 따라 잔여 Major `Needs Fix` 4건이 해소·재감사될 때까지 **`HOLD`**를 유지한다. *(외부 배포 게시는 별도 동일 커밋 양 OS CI/번들 증거와 게시 승인을 요한다.)*

---

## 12. Coder Handoff

아래 프롬프트를 코더 세션에 전달하여 Audit 38 잔여 결함 6건을 시정하고 재검증을 진행할 수 있다.

```text
`docs/audit/audit_report_38.md`의 Audit 38 결과(판정: HOLD)를 읽고, 관련 프로젝트 문서(`spec.md`, `docs/campaign_spec.md`, `DESIGN_DECISIONS.md`) 및 실제 코드와 대조한 뒤 잔여 `Needs Fix` 6건(Major 4 + Minor 2)을 시정해 주세요.

[중요 보존 조건]
- 현재 작업 트리에는 Phase 2(`IMP-F008`, `ADR-P13-03`) 13직업 고유 시작 소지품 시정 8개 파일(`DESIGN_DECISIONS.md`, `docs/campaign_spec.md`, `crates/aihack-runtime/src/bootstrap.rs`, `tests/campaign.rs`, `tests/campaign_p4.rs`, `tests/campaign_p6.rs`, `tests/campaign_p7.rs`, `tests/stage2_p8.rs`)이 이미 반영 및 검증(589 PASS)되어 있습니다. 이 변경 사항을 덮어쓰거나 되돌리지 말고 보존한 채 그 위에서 작업하세요.
- 계약 변경이 필요한 항목은 문서(`DESIGN_DECISIONS.md`, `docs/campaign_spec.md`, `PROVENANCE.md` 등)를 먼저 또는 동일 작업 단위에서 동기화하세요.

[필수 시정 항목]
1. `DBG-F007` (Major): `crates/aihack-runtime/src/systems/containers.rs` (`container_take`, L357-375)의 스택 병합 조건에 `&& existing.item_unpaid() != Some(true)`를 추가해 유료 아이템이 미결제 스택에 합산되지 않도록 수정하고 회귀 테스트 추가.
2. `DBG-F008` (Major): `crates/aihack-runtime/src/systems/dip.rs` (`spawn_or_replace_single`, L627-637) 제자리 변환 시 미결제 아이템의 `unpaid`/`unpaid_level`을 정리하되 `shop_debts[origin]` 채무는 유지하도록 수정하고 연금술/세척 회귀 테스트 추가.
3. `DBG-F009` (Major): `crates/aihack-runtime/src/snapshot.rs` `GameSnapshot`에 `#[serde(default, skip_serializing_if = "Vec::is_empty")] pub learned_spells: Vec<LearnedSpell>`을 투영해 `learned_spells` 차이가 `stable_hash()`에 반영되도록 수정(레거시 V1/R9 해시 불변 검증 포함).
4. `DBG-F010` + `XPF-F003` (Major): 보고서의 9단계 계획에 따라 `ItemKind::requires_kind_identification()`, `WandMagicMissile`/`WandFire` 외형 풀 및 자프 자동 식별(`items.toml` 변경 시 `docs/provenance/r7-content.sha256`·`PROVENANCE.md`·content golden hash 동시 동기화), `world.rs::is_item_identified`, `observation.rs` 아티팩트 식별 처리, `bootstrap.rs` 캠페인 시작 마법 소지품 사전 식별(레거시 `initial_world()` 불변), 5개 감정 시스템의 일반 장비 건너뛰기를 구현. `audit35_remediation`·`audit36_remediation`(`SEC-F002`)·`long_run` R9 해시를 100% 보존하고 신규 회귀 테스트 추가.
5. `IMP-F007` (Minor): `README.md` 5개 언어(L11, 13, 15, 17, 19)의 `SAVE_SCHEMA_VERSION_V3 = 3`을 `SAVE_SCHEMA_VERSION_V4 = 4`로 동기화(`tests/r8_documentation.rs` 통과 유지) 및 `apps/aihack-tui/src/tui/play_menu.rs`(L277-278) `$` 메뉴의 채무 표기 정렬.
6. `SEC-F005` (Minor): `crates/aihack-runtime/src/systems/items.rs`(L880-930) `ScrollLevelTeleport`에 `npc::check_shop_theft_on_move_or_stairs(world, true)` 호출(+ 소코반 층 건너뛰기 가드)을 추가하고, `crates/aihack-runtime/src/campaign.rs`(L228-233) Turn>0 `PotionGainLevel` 검증 경계를 보강 또는 명시.

[검증 게이트]
수정 후 아래 게이트 전부 `EXIT 0`을 확인하고 결과를 기록하세요:
- `cargo fmt --all -- --check`
- `cargo clippy -j 2 --workspace --all-targets --locked -- -D warnings`
- `cargo audit --no-fetch` (또는 온라인 `cargo audit`) & `cargo deny check licenses bans sources`
- Git Bash: `"C:\Program Files\Git\bin\bash.exe" scripts/r7_checkpoint.sh` & `"C:\Program Files\Git\bin\bash.exe" scripts/r8_checkpoint.sh`
- `cargo test -j 2 --workspace --all-targets --locked --no-fail-fast`
- `cargo build -j 2 --workspace --all-targets --release --locked`
```
