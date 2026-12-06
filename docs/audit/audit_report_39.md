# AIHack 3-Pass 협력 재감사 보고서 (Audit 39)

- **감사 일자:** 2026-12-06 (KST)
- **감사 대상:** 커밋 `8e3e7eb4534a1fcc62319dafe91a3eaab51a28dd` (`main` == `origin/main` == 태그 `v0.3.0`, `%cs = 2026-12-06`, `feat: implement Audit 38 & IMP-F008 remediations and align 2026-12-06 notices`, 48 files changed, `+2386/-266`, 클린 작업 트리)
- **이전 기준 감사:** [audit_report_38.md](audit_report_38.md) (`HOLD` — 차단 Major 4건 `DBG-F007`..`DBG-F010`, 교차 충돌 1건 `XPF-F003`, Minor 2건 `IMP-F007`·`SEC-F005`, 세션 내 시정 완료 1건 `IMP-F008`, 수용 위험 1건 `SEC-F004`)
- **적용 기준 문서:** [AGENTS.md](../../AGENTS.md) (v1.4), [AI_AUDIT_DOC_STANDARD.md](../../AI_AUDIT_DOC_STANDARD.md), [spec.md](../../spec.md), [campaign_spec.md](../campaign_spec.md), [DESIGN_DECISIONS.md](../../DESIGN_DECISIONS.md), [BUILD_GUIDE.md](../../BUILD_GUIDE.md), [PROVENANCE.md](../../PROVENANCE.md), [MODIFICATIONS.md](../../MODIFICATIONS.md)
- **검증 툴체인:** `rustc 1.94.1 (e408947bf 2026-03-25)`, `cargo 1.94.1 (29ea6fb6a 2026-03-24)` (Windows 로컬 호스트)
- **최종 판정:** **`CONDITIONAL PASS`** ([AI_AUDIT_DOC_STANDARD.md](../../AI_AUDIT_DOC_STANDARD.md) 9절 `PASS WITH KNOWN RISKS` — Windows 로컬 기술 게이트 `8e3e7eb` / `v0.3.0` 기준 **PASS**: 신규 Critical/Major/Security/Cross-Pass 차단 결함 **0건**, Audit 38 잔여 6건 및 교차 충돌 1건 전원 **Closed**, Phase 2 `IMP-F008` 원형 보존 확인; 비차단 `Minor` Known Issues 2건 `IMP-F009`·`DBG-F011` 및 `Accepted Risk` 1건 `SEC-F004` 유지; **외부 릴리스·게시 게이트(`PROGRAM/PUBLICATION HOLD`)는 동일 커밋 양 OS 실제 번들 CI 검증 및 별도 사용자 게시 승인 완료 전까지 `HOLD` 유지**)

---

## 1. Audit Scope

### 1.1 Git 정체성, 체크섬, 콘텐츠 출처 및 고지 정렬 검증

독립 검증자(`gate-39`)와 독립 3-Pass 재감사자(`auditor-39`)가 커밋 `8e3e7eb`의 읽기 전용 클린 트리에서 아래 정량 항목을 교차 확인했다.

| 검증 항목 | 관측 값 | 정합성 |
| --- | --- | --- |
| `git rev-parse HEAD` | `8e3e7eb4534a1fcc62319dafe91a3eaab51a28dd` | 일치 (`%cs = 2026-12-06`) |
| `git rev-parse origin/main` | `8e3e7eb4534a1fcc62319dafe91a3eaab51a28dd` | 일치 |
| `git rev-parse "v0.3.0^{commit}"` | `8e3e7eb4534a1fcc62319dafe91a3eaab51a28dd` | 일치 |
| `git status --short` | *(비어 있음 — 검증 전후 클린 트리)* | 일치 |
| [items.toml](../../crates/aihack-content/src/data/items.toml) LF SHA-256 | `0131f95df9337d6b7802240f6f36e34b4ea75c39d79eceff95ac9296623811d9` | [r7-content.sha256](../provenance/r7-content.sha256) `L1`, [PROVENANCE.md](../../PROVENANCE.md) `L5`, 제출 주장과 일치 |
| [monsters.toml](../../crates/aihack-content/src/data/monsters.toml) LF SHA-256 | `a01b37d5206117792a95a7d116663959452f4af9dd7af3b41559fb81acbb6c97` | [r7-content.sha256](../provenance/r7-content.sha256) `L4`, [PROVENANCE.md](../../PROVENANCE.md) `L9`와 일치 |
| `ContentRegistry::content_hash()` | `"ff431c962a7c5861"` | [registry.rs](../../crates/aihack-content/tests/registry.rs) `L11` (`1/1 PASS`) |
| 콘텐츠 카탈로그 수량 | `[[item]]` **130종** / `[[monster]]` **95종** | [item.rs](../../crates/aihack-core/src/domain/item.rs) `appearance: true` **84종** == [items.toml](../../crates/aihack-content/src/data/items.toml) `unidentified_pool` **84종** (대칭 차집합 0건, 비풀 46종) |
| 수정 고지 ID 및 기간 | `AIHACK-MODIFICATIONS-2026-12-06-01` / `2025-05-20..2026-12-06` | [MODIFICATIONS.md](../../MODIFICATIONS.md), [RELEASE-METADATA](../../RELEASE-METADATA), [BUILD_GUIDE.md](../../BUILD_GUIDE.md), [CHANGELOG.md](../../CHANGELOG.md), [spec.md](../../spec.md), [build.sh](../../build.sh), [build.bat](../../build.bat), [r8_checkpoint.sh](../../scripts/r8_checkpoint.sh), [verify_release_bundle.sh](../../scripts/verify_release_bundle.sh), [verify_release_bundle.ps1](../../scripts/verify_release_bundle.ps1), [license_compliance.rs](../../tests/license_compliance.rs), [release_bundle.rs](../../tests/release_bundle.rs), [release_bundle_windows.rs](../../tests/release_bundle_windows.rs) 13개 파일 원자 정렬 확인; `AIHACK-OWNER-2026-07-20-NGPL-01` 원형 보존 |

### 1.2 전체 8개 워크스페이스 검증 게이트 및 정적 스캔 결과

| # | 검증 게이트 명령 | 종료 코드 | 관측 결과 및 증거 |
| --- | --- | --- | --- |
| 1 | `cargo fmt --all -- --check` | `0` | **PASS** (포맷 차이 0건) |
| 2 | `cargo clippy -j 2 --workspace --all-targets --locked -- -D warnings` | `0` | **PASS** (경고 0건, `Finished dev profile in 9.72s`) |
| 3a | `cargo audit` *(온라인 fetch)* | `1` | **호스트 TLS 차단:** `rustls_platform_verifier::verification::windows: failed to verify TLS certificate: invalid peer certificate: UnknownIssuer` (`https://github.com/RustSec/advisory-db.git/info/refs?service=git-upload-pack`) |
| 3b | `cargo audit --no-fetch` *(로컬 캐시 DB)* | `0` | **PASS** (`Loaded 1571 security advisories`, `318 crate dependencies`, 취약점 0건, 기존 허용 `unsound` 경고 2건: `rustix 1.1.4` `RUSTSEC-2026-0486`, `tokio 1.52.4` `RUSTSEC-2026-0386`) |
| 4 | `cargo deny check licenses bans sources` | `0` | **PASS** (`bans ok, licenses ok, sources ok`) |
| 5 | `"C:\Program Files\Git\bin\bash.exe" scripts/r7_checkpoint.sh` | `0` | **PASS** (`R7 CHECKPOINT: PASS`) |
| 6 | `"C:\Program Files\Git\bin\bash.exe" scripts/r8_checkpoint.sh` | `0` | **PASS** (`R8 CHECKPOINT: PASS`) |
| 7 | `cargo test -j 2 --workspace --all-targets --locked --no-fail-fast` | `0` | **PASS** — **106개 스위트**(유효 101, 빈 5), **599 passed / 0 failed / 0 ignored**, 경고 0건 (`audit38_remediation` **6**, `audit37_remediation` **10**, `audit36_remediation` **11**, `audit35_remediation` **9**, `campaign` **13**, `stage6_p12` **6**, `stage7_p13` **6**, `r8_documentation` **11**, `build_contract` **12**, `provenance_manifest` **14**, `license_compliance` **7**, `tui_contract` **20**, `ma2_play` **9**, `conpty_contract` **4**, `long_run` **7**, `registry` **1**) |
| 8 | `cargo build -j 2 --workspace --all-targets --release --locked` | `0` | **PASS** (`Finished release profile [optimized] in 2.17s`, 경고 0건) |

정적 위생 및 의존성 트리 확인 결과:
- `rg -n "\bunsafe\b" crates/ apps/ src/`: **0건** (EXIT 1).
- `rg -n "legacy_nethack_port_reference" Cargo.toml src crates apps`: **0건** (EXIT 1).
- `rg -n "SAVE_SCHEMA_VERSION_V3" README.md`: **0건** (EXIT 1).
- `rg -n "thread_rng|rand::random|SystemTime::now" crates/ apps/ src/`: **3건** (전부 `SystemTime::now()`, `aihack-core`/`aihack-runtime` 내부 0건): [p10_cli_build.rs](../../apps/aihack-headless/tests/p10_cli_build.rs) `L10`, [mod.rs](../../apps/aihack-tui/src/tui/mod.rs) `L920`, `L1581`.
- `cargo tree -p aihack-core --locked`: 직접 의존성은 `rand v0.8.6`, `serde v1.0.228`, `thiserror v1.0.69` 3종만 유지(TUI/HTTP/비동기 의존성 0건).
- `cargo tree -d --locked`: 중복 크레이트 패밀리 10개(`bitflags`, `getrandom`, `hashbrown`, `io-lifetimes`, `syn`, `thiserror`, `thiserror-impl`, `windows-sys`, `windows-targets`, `windows_x86_64_msvc`; `crossterm` 중복 0건).

### 1.3 Audit 38 재감사 판정표 (기존 8건 + 교차 충돌 1건 + 고지 정렬)

| 기존 ID | 기존 심각도 | Audit 39 상태 | 확인 증거 (`file` 및 행 번호) |
| --- | --- | --- | --- |
| `DBG-F007` | Major | **Closed** | [containers.rs](../../crates/aihack-runtime/src/systems/containers.rs) `L357-377` (`container_take`가 `child.item_unpaid() != Some(true)` `L358` 및 `existing.item_unpaid() != Some(true)` `L364` 양쪽을 검사해 유료/미결제 스택 병합 차단); 회귀 테스트 [audit37_remediation.rs](../../tests/audit37_remediation.rs) `L990-1064`. |
| `DBG-F008` | Major | **Closed** | [dip.rs](../../crates/aihack-runtime/src/systems/dip.rs) `L627-639` (`spawn_or_replace_single` 제자리 변환 시 `set_item_unpaid(source_item, false)` `L630` 및 `set_item_unpaid_level(source_item, None)` `L631` 정리, `shop_debts[origin]`/`shop_debt` 보존; 타 `#dip` 경로 및 [npc.rs](../../crates/aihack-runtime/src/systems/npc.rs) `L83-91` 가격식·[bootstrap.rs](../../crates/aihack-runtime/src/bootstrap.rs) `L1383-1403` 상점 진열 품목 확인 완료); 회귀 테스트 [audit37_remediation.rs](../../tests/audit37_remediation.rs) `L1066-1196`. |
| `DBG-F009` | Major | **Closed** | [snapshot.rs](../../crates/aihack-runtime/src/snapshot.rs) `L190-191, L349` (`GameSnapshot::learned_spells`에 `#[serde(default, skip_serializing_if = "Vec::is_empty")]` 추가 및 `world.learned_spells.clone()` 투영, 레거시 V1 JSON 생략으로 R9 골든 해시 보존); 회귀 테스트 [audit37_remediation.rs](../../tests/audit37_remediation.rs) `L1198-1279` 및 `long_run` `7/7 PASS`. |
| `DBG-F010` + `XPF-F003` | Major + Cross-Pass | **Closed** | 9단계 시정 전원 확인: (1) [item.rs](../../crates/aihack-core/src/domain/item.rs) `L67-69, L89-90` (`requires_kind_identification()` 도입 및 `WandMagicMissile`/`WandFire` `appearance: true`), (2) [items.toml](../../crates/aihack-content/src/data/items.toml) `L62, L337` (`unidentified_pool="wand"` 편입, 84종 1:1 정합, LF SHA-256 `0131f95d...`·[r7-content.sha256](../provenance/r7-content.sha256) `L1`·[PROVENANCE.md](../../PROVENANCE.md) `L3-5`·[registry.rs](../../crates/aihack-content/tests/registry.rs) `L11` `"ff431c962a7c5861"` 동기화), (3) [world.rs](../../crates/aihack-runtime/src/world.rs) `L223-225` (`!kind.requires_kind_identification() \|\| self.identified_items.contains(&kind)`), (4) [observation.rs](../../crates/aihack-runtime/src/observation.rs) `L324-328, L384, L511` (아티팩트 `identified = true` 및 바닥 `appearance` 가드), (5) [projectiles.rs](../../crates/aihack-runtime/src/systems/projectiles.rs) `L447-449` (18종 전체 완드 자프 자동 식별), (6) [bootstrap.rs](../../crates/aihack-runtime/src/bootstrap.rs) `L345-349` (캠페인 시작 마법 소지품 사전 식별·정렬, 레거시 `initial_world()` `L1650` 무변경), (7) 5개 감정 경로([observation.rs](../../crates/aihack-runtime/src/observation.rs) `L1241-1269`, [items.rs](../../crates/aihack-runtime/src/systems/items.rs) `L835-842`, [spells.rs](../../crates/aihack-runtime/src/systems/spells.rs) `L510-515`, [npc.rs](../../crates/aihack-runtime/src/systems/npc.rs) `L490-514`, [terrain.rs](../../crates/aihack-runtime/src/systems/terrain.rs) `L69-89`)의 아티팩트 제외·미감정 마법 품목 우선 정렬, (8) `SEC-F002`/`MAJ-03` 은닉 유지([observation.rs](../../crates/aihack-runtime/src/observation.rs) `L995-998, L1041-1043, L1154-1212`, [play_menu.rs](../../apps/aihack-tui/src/tui/play_menu.rs) `L161, L294-304, L524, L658, L784`, [input.rs](../../apps/aihack-tui/src/tui/input.rs) `L156`, [labels.rs](../../apps/aihack-tui/src/tui/labels.rs) `L128-137`, [pets.rs](../../crates/aihack-runtime/src/systems/pets.rs) `L368, L407`, [monster_ai.rs](../../crates/aihack-runtime/src/systems/monster_ai.rs) `L334, L1004-1009, L1061-1063`, [service.rs](../../crates/aihack-llm/src/service.rs) `L144, L245`, [lib.rs](../../apps/aihack-headless/src/lib.rs) `L325`), (9) [stage1_fixes.rs](../../tests/stage1_fixes.rs) `L540` 및 [audit38_remediation.rs](../../tests/audit38_remediation.rs) `L120-671` (`4`개 스위트 + `audit35_remediation` `9/9`, `audit36_remediation` `11/11` 통과). |
| `IMP-F007` | Minor | **Closed** | [README.md](../../README.md) `L11, L13, L15, L17, L19` (5개 언어 전부 `SAVE_SCHEMA_VERSION_V4 = 4` 동기화, `V3` 잔존 0건); [observation.rs](../../crates/aihack-ai-contract/src/observation.rs) `L126-127` 및 [observation.rs](../../crates/aihack-runtime/src/observation.rs) `L254` (`current_shop_debt` 추가); [play_menu.rs](../../apps/aihack-tui/src/tui/play_menu.rs) `L274-288` (`Pay shop debt ({current}g; total {total}g)` / `Pay shop debt ({current}g)` / `Pay / Donate`); 회귀 테스트 [audit37_remediation.rs](../../tests/audit37_remediation.rs) `L1281-1359`. |
| `IMP-F008` | Major | **Closed (Preserved Intact)** | Phase 2 8개 파일 원형 보존 확인: [DESIGN_DECISIONS.md](../../DESIGN_DECISIONS.md) (`ADR-P13-03` `L67-84`), [campaign_spec.md](../campaign_spec.md) (`Stage 7.6` `L384-407`), [bootstrap.rs](../../crates/aihack-runtime/src/bootstrap.rs) `L176-285, L322-349`, [campaign.rs](../../tests/campaign.rs) `L1115-1214` (`13/13 PASS`), [campaign_p4.rs](../../tests/campaign_p4.rs), [campaign_p6.rs](../../tests/campaign_p6.rs), [campaign_p7.rs](../../tests/campaign_p7.rs), [stage2_p8.rs](../../tests/stage2_p8.rs); 레거시 `initial_world()` ([bootstrap.rs](../../crates/aihack-runtime/src/bootstrap.rs) `L1598-1668`) 불변. |
| `SEC-F005` | Minor | **Closed** | [items.rs](../../crates/aihack-runtime/src/systems/items.rs) `L882-887, L923-925` (`ScrollLevelTeleport` 소코반 층 건너뛰기 차단 및 층 이탈 직전 `npc::check_shop_theft_on_move_or_stairs(world, true)` 호출); [campaign.rs](../../crates/aihack-runtime/src/campaign.rs) `L228-233` (`EntityLocation::Consumed` `PotionGainLevel` 근거 요구; 정당 플레이에서 `PotionGainLevel`은 `qty > 1`로 생성되지 않으며 `pickup`/`container_take` 스택 병합 시 병합 엔티티가 `Consumed`로 기록되어 정상 세이브 오탐 없음 확인); 회귀 테스트 [audit38_remediation.rs](../../tests/audit38_remediation.rs) `L673-842`. |
| `SEC-F004` | Minor | **Accepted Risk (Maintained)** | [Cargo.lock](../../Cargo.lock) 무변경; 전이 `rustix 1.1.4` (`RUSTSEC-2026-0486`)·`tokio 1.52.4` (`RUSTSEC-2026-0386`) 허용 `unsound` 경고 2건 유지(섹션 8 참조). |
| 고지 / 출처 정렬 | Gate | **Verified** | `AIHACK-MODIFICATIONS-2026-12-06-01` 및 `2025-05-20..2026-12-06`이 13개 고지·스크립트·테스트 파일에 원자 정렬되어 `HEAD` `%cs = 2026-12-06`과 일치하며, `r7_checkpoint.sh`·`r8_checkpoint.sh`·`license_compliance`(`7/7`)·`provenance_manifest`(`14/14`) 전원 통과. |

---

## 2. Excluded Scope

- **동일 커밋(`8e3e7eb`) 양 OS(Ubuntu/Windows) 실제 릴리스 번들 및 원격 CI 재검증:** 본 재감사는 Windows 로컬 호스트(`rustc 1.94.1`)에서만 수행됐으며, GitHub Actions 원격 워크플로 실행, Ubuntu/Windows 실제 릴리스 번들 생성·교차 검증(`verify_release_bundle.sh` 및 `verify_release_bundle.ps1`), 외부 배포 게시는 수행하지 않았다. `target/`, `.git/`, `legacy_nethack_port_reference/`는 기존 정책에 따라 런타임 감사 범위에서 제외했다.
- **온라인 RustSec DB 원격 동기화:** Windows 호스트 TLS 인증서 체인(`rustls_platform_verifier::verification::windows: invalid peer certificate: UnknownIssuer`)으로 온라인 `cargo audit` fetch가 차단(`EXIT 1`)되어, 로컬 캐시 DB(1,571개 공지, 318개 크레이트) 기준 `cargo audit --no-fetch` (`EXIT 0`) 결과를 기록했다.
- **실제 외부 로컬 LLM 추론 서버 수동 연동:** [service.rs](../../crates/aihack-llm/src/service.rs)의 미식별 은닉 및 32 KiB 압축 경계는 정적 감사와 기존 워크스페이스 단위·통합 테스트로 확인했으며, 실제 실행 중인 추론 서버에 대한 수동 연결은 제외했다.

---

## 3. Pass 1: Implementation Compliance Findings

*(Pass 1 차단 결함: **Critical 0건, Major 0건**. [DESIGN_DECISIONS.md](../../DESIGN_DECISIONS.md) `ADR-P13-03`/`ADR-P13-04`, [campaign_spec.md](../campaign_spec.md) `Stage 7.6`/`Stage 7.7`, [README.md](../../README.md) 5개 언어, [PROVENANCE.md](../../PROVENANCE.md), [MODIFICATIONS.md](../../MODIFICATIONS.md)와 구현 코드·테스트 간 양방향 일치를 확인했다. 아래 비차단 `Minor` 잔여 문서 불일치 1건만 Known Issue로 기록한다.)*

### `[IMP-F009]` `spec.md` 20절 캠페인 요약 문장의 `SAVE_SCHEMA_VERSION_V3` 및 `ADR-P13-01` 상한 잔존

- **Pass:** Implementation
- **Pattern:** `IMP-004` (Secondary Summary Drift)
- **Area:** [spec.md](../../spec.md) (`L937`)
- **Severity:** `Minor`
- **Status:** `Needs Fix` (Non-blocking Known Issue)
- **Summary:** [spec.md](../../spec.md) 상단 Stage 7 기준(`L19-26`)은 `SAVE_SCHEMA_VERSION_V4 = 4` 및 `ADR-P13-01`~`ADR-P13-04`로 갱신됐으나, 하단 `## 20. 캠페인 확장 기준` 요약 항목(`L937`)에 구 표기 `SAVE_SCHEMA_VERSION_V3 = 3`과 `ADR-P7-01 ~ ADR-P13-01`이 남아 있다.
- **Evidence:** [spec.md](../../spec.md) `L937`: `- 캠페인 모드(campaign.is_some(), SAVE_SCHEMA_VERSION_V3 = 3)의 세부 계약은 docs/campaign_spec.md와 DESIGN_DECISIONS.md (ADR-P7-01 ~ ADR-P13-01)을 따른다.` 반면 동일 문서 상단 [spec.md](../../spec.md) `L19, L26`은 `ADR-P13-01`~`ADR-P13-04` 및 `SAVE_SCHEMA_VERSION_V4 = 4`를 명시한다.
- **Expected:** [spec.md](../../spec.md) `L937`이 상단 계약(`L19-26`) 및 실제 구현과 일치하게 `SAVE_SCHEMA_VERSION_V4 = 4`와 `ADR-P7-01 ~ ADR-P13-04`를 가리켜야 한다.
- **Actual:** `L937`에 `SAVE_SCHEMA_VERSION_V3 = 3` 및 `ADR-P13-01` 상한이 잔존한다.
- **Impact:** 낮음 — 내부 문서 요약 줄의 국소 드리프트이며 코드·테스트·[README.md](../../README.md) 5개 언어·게이트 실행에는 영향이 없다.
- **Suggested Fix:** 차기 정비 커밋에서 [spec.md](../../spec.md) `L937`의 `SAVE_SCHEMA_VERSION_V3 = 3`을 `SAVE_SCHEMA_VERSION_V4 = 4`로, `ADR-P7-01 ~ ADR-P13-01`을 `ADR-P7-01 ~ ADR-P13-04`로 갱신한다.
- **Re-audit Method:** `git grep -n "SAVE_SCHEMA_VERSION_V3" spec.md` 실행 시 현행 스키마 계약 행이 0건임을 확인하고 `cargo test --locked -p aihack --test r8_documentation` 통과를 확인한다.
- **Owner:** Coder
- **Notes:** [AI_AUDIT_DOC_STANDARD.md](../../AI_AUDIT_DOC_STANDARD.md) 8~9절 기준 비차단 `Minor` Known Issue.

---

## 4. Pass 2: Debug / Engineering Quality Findings

*(Pass 2 차단 결함: **Critical 0건, Major 0건**. 전체 8개 워크스페이스 게이트 `EXIT 0`, 106개 스위트 **599 PASS / 0 FAIL / 0 ignored**, 결정론적 R9 해시 불변, `container_take`·`#dip`·`GameSnapshot`·9단계 감정 파이프라인·13직업 시작 소지품의 경계 회귀를 확인했다. 아래 비차단 `Minor` 1건만 Known Issue로 기록한다.)*

### `[DBG-F011]` Headless `SurvivalV1`이 상점 채무 결제 분기에서 `current_shop_debt` 대신 전역 `shop_debt`를 참조

- **Pass:** Debug
- **Pattern:** `DBG-002` (Per-Shop Debt Consumer Parity)
- **Area:** [lib.rs](../../apps/aihack-headless/src/lib.rs) (`L441-446`)
- **Severity:** `Minor`
- **Status:** `Needs Fix` (Non-blocking Known Issue)
- **Summary:** `aihack-headless`의 `survival_candidates` 정책이 상점 채무 결제 분기에서 `observation.player.current_shop_debt > 0` 대신 전역 총채무 `observation.player.shop_debt > 0`을 검사한다.
- **Evidence:** [lib.rs](../../apps/aihack-headless/src/lib.rs) `L441-446`은 `observation.campaign.is_some() && observation.player.shop_debt > 0 && observation.legal_actions.contains(&CommandIntent::Pay)` 조건으로 `CommandIntent::Pay`를 반환한다. 반면 [observation.rs](../../crates/aihack-runtime/src/observation.rs) `L254`는 현재 층 상점 채무 `current_shop_debt`를 노출하며 [play_menu.rs](../../apps/aihack-tui/src/tui/play_menu.rs) `L275`는 이를 기준으로 정렬되었다.
- **Expected:** 다상점 채무 환경에서 `SurvivalV1`이 현재 층 상점 채무 정산 용도로 `CommandIntent::Pay`를 선택할 때 `observation.player.current_shop_debt > 0`을 확인해야 한다.
- **Actual:** A층 상점에 미결제 채무가 있고(`shop_debt > 0`) B층에서 사제·오라클과 인접한 상태(`current_shop_debt == 0`, `CommandIntent::Pay` 합법)에서 `SurvivalV1`이 상점 결제 분기로 진입해 사제 기부 또는 오라클 상담을 호출할 수 있다.
- **Impact:** 낮음 — 합법 명령 실행이며 크래시·채무 불일치·레거시 R9(`campaign.is_none()`) 영향은 없다.
- **Suggested Fix:** [lib.rs](../../apps/aihack-headless/src/lib.rs) `L442`의 `observation.player.shop_debt > 0`을 `observation.player.current_shop_debt > 0`으로 변경한다.
- **Re-audit Method:** [lib.rs](../../apps/aihack-headless/src/lib.rs) `L441-446` 확인 및 `cargo test --locked -p aihack-headless` 통과 확인.
- **Owner:** Coder
- **Notes:** [AI_AUDIT_DOC_STANDARD.md](../../AI_AUDIT_DOC_STANDARD.md) 8~9절 기준 비차단 `Minor` Known Issue.

---

## 5. Pass 3: Security Findings

*(Pass 3 차단 결함: **Critical 0건, Major 0건**. `SEC-F002`/`MAJ-03` 미식별 마법 품목 84종(`WandFire`·`WandMagicMissile`·`WandWishing`·물약·두루마리·반지·부적·마법서)과 던전 전리품 미감정 BUC/인챈트 은닉이 [observation.rs](../../crates/aihack-runtime/src/observation.rs), [play_menu.rs](../../apps/aihack-tui/src/tui/play_menu.rs), [pets.rs](../../crates/aihack-runtime/src/systems/pets.rs), [monster_ai.rs](../../crates/aihack-runtime/src/systems/monster_ai.rs), [service.rs](../../crates/aihack-llm/src/service.rs), [lib.rs](../../apps/aihack-headless/src/lib.rs) 전반에서 유지됨을 확인했고, `SEC-F005`의 `ScrollLevelTeleport` 상점 절도/소코반 가드 및 Turn>0 `PotionGainLevel` `Consumed` 근거 검증이 종결됐으며, 워크스페이스 자체 `unsafe` 0건 및 `cargo deny` PASS를 확인했다.)*

### `[SEC-F004]` 전이 의존성 `cargo audit` 허용 `unsound` 경고 2건 (`rustix 1.1.4`, `tokio 1.52.4`) (`Re-audit #1`)

- **Pass:** Security
- **Pattern:** `SEC-006` (Allowed Transitive Dependency Advisory)
- **Area:** [Cargo.lock](../../Cargo.lock), [deny.toml](../../deny.toml)
- **Severity:** `Minor`
- **Status:** `Accepted Risk`
- **Summary:** `cargo audit --no-fetch` (캐시 DB 1,571개 공지, 318개 의존성)에서 취약점 0건이며 기존 전이 허용 `unsound` 경고 2건(`rustix 1.1.4` `RUSTSEC-2026-0486`, `tokio 1.52.4` `RUSTSEC-2026-0386`)이 변동 없이 유지된다.
- **Evidence:** `cargo audit --no-fetch` EXIT `0` (`warning: 2 allowed warnings found`), `cargo deny check licenses bans sources` EXIT `0`, 워크스페이스 `unsafe` 0건, [Cargo.lock](../../Cargo.lock) 무변경.
- **Expected:** 미조치 High/Critical CVE 0건 및 허용 전이 경고의 명시적 소유자·재검토 조건 유지.
- **Actual:** 기존 `Accepted Risk` 상태 그대로 유지되며 신규 취약점/경고 유입 없음.
- **Impact:** Windows 로컬 호스트 및 루프백 전용 HTTP 경로에서 즉각적 악용 가능성은 낮으나 정기 의존성 갱신 시 업스트림 패치 검토 필요.
- **Suggested Fix:** 차기 `Cargo.lock` 갱신 또는 외부 릴리스 번들 생성 전 `rustix`/`tokio` 패치 버전 적용 가능 여부를 재검토하고 `cargo audit`·`cargo deny`를 재실행한다.
- **Re-audit Method:** 온라인 TLS 제약이 해소된 CI 환경(Ubuntu/Windows)에서 `cargo audit` 및 `cargo deny check licenses bans sources` 재실행.
- **Owner:** Maintainer / Supply Chain
- **Notes:** 섹션 8(`Accepted Risks`) 유지.

---

## 6. Cross-Pass Conflicts

- **신규 및 잔여 교차 패스 충돌: 0건.**
- Audit 38의 유일한 교차 충돌이었던 `XPF-F003`(일반/시작 아이템 감정 UX 복구 `DBG-F010` vs 미식별 마법 품목 정보 은닉 `SEC-F002`/`MAJ-03`)은 `ItemKind::requires_kind_identification()`(84종 풀 마법 품목 ↔ 46종 비풀 일반 품목) 분리, `WandMagicMissile`/`WandFire` 외형 풀 편입, 아티팩트 식별 가드, 캠페인 시작 마법 소지품 사전 식별(레거시 `initial_world()` 불변) 및 양측 회귀(`audit35_remediation` 9/9, `audit36_remediation` 11/11, `audit38_remediation` 6/6, `long_run` 7/7) 동시 통과로 완전히 해소(**Closed**)되었다.

---

## 7. Required Fixes Before PASS

- **로컬 기술 게이트(`CONDITIONAL PASS` / `PASS WITH KNOWN RISKS`) 기준 필수 차단 수정 항목: 0건.**
- **외부 릴리스·게시 승격(`PROGRAM/PUBLICATION HOLD` 해제) 전 필수 조건:**
  1. 동일 커밋(`8e3e7eb` 또는 후속 정비 커밋) 기준 Ubuntu/Windows 양 OS CI 환경에서 실제 릴리스 번들 생성 및 검증(`scripts/verify_release_bundle.sh`, `scripts/verify_release_bundle.ps1`) + 온라인 `cargo audit` 실행 증거 확보.
  2. 별도 사용자 외부 게시 승인 확보.
- *(비차단 권고 정리: 다음 유지보수 커밋 시 `IMP-F009` [spec.md](../../spec.md) `L937` 및 `DBG-F011` [lib.rs](../../apps/aihack-headless/src/lib.rs) `L442` 함께 반영 권장.)*

---

## 8. Accepted Risks

- **`SEC-F004` (`Accepted Risk`, 유지):** 전이 의존성 `rustix 1.1.4` (`RUSTSEC-2026-0486`, `unsound`) 및 `tokio 1.52.4` (`RUSTSEC-2026-0386`, `unsound`).
  - **영향 범위:** `termina`/`tempfile`/`cap-*`/`crossterm` 및 `reqwest`/`hyper`/`tower` 경유 전이 의존성(워크스페이스 자체 `unsafe` 0건, 루프백 고정 HTTP).
  - **소유자:** Maintainer / Supply Chain.
  - **만료·재검토 조건:** 차기 `Cargo.lock` 의존성 갱신 또는 양 OS 릴리스 번들 CI 실행 시 업스트림 패치 적용 여부를 재검토하고 온라인 `cargo audit`·`cargo deny`를 재실행한다.
- **비차단 Known Issues (차기 정비 대상):**
  - `IMP-F009` (`Minor`): [spec.md](../../spec.md) `L937`의 `SAVE_SCHEMA_VERSION_V3 = 3` / `ADR-P13-01` 요약 표기 갱신.
  - `DBG-F011` (`Minor`): [lib.rs](../../apps/aihack-headless/src/lib.rs) `L442`의 `SurvivalV1` 채무 결제 분기를 `current_shop_debt > 0`으로 정렬.

---

## 9. Needs Spec Clarification

- 본 재감사 시점에서 미결정 사양(`Needs Spec Clarification`) 항목은 없다. `ADR-P13-03`(13직업 시작 소지품 및 Turn-0 운반 한도)과 `ADR-P13-04`(Audit 38 시정 6건 및 9단계 감정 체계) 모두 문서 계약과 구현·테스트가 일치한다.

---

## 10. Re-audit Checklist

- [x] `DBG-F007`: `container_take` 유료/미결제 스택 병합 차단 및 1개분 드롭 환불 확인 (`Closed`).
- [x] `DBG-F008`: `#dip` 제자리 변환 `unpaid`/`unpaid_level` 정리 및 `shop_debts[origin]` 보존 확인 (`Closed`).
- [x] `DBG-F009`: `GameSnapshot::learned_spells` 해시 투영 및 레거시 V1/R9 해시 불변 확인 (`Closed`).
- [x] `DBG-F010` + `XPF-F003`: 9단계 아이템 감정 분리, 84종 외형 풀 1:1 정합, `items.toml` LF SHA-256 `0131f95d...` 및 `content_hash()` `"ff431c962a7c5861"` 동기화, 5개 감정 경로 우선순위, `SEC-F002`/`MAJ-03` 은닉 유지 확인 (`Closed`).
- [x] `IMP-F007`: [README.md](../../README.md) 5개 언어 `SAVE_SCHEMA_VERSION_V4 = 4` 동기화 및 `current_shop_debt`/TUI `$` 메뉴 표기 확인 (`Closed`).
- [x] `IMP-F008`: Phase 2 13직업 고유 시작 소지품 8개 파일 및 레거시 `initial_world()` 원형 보존 확인 (`Closed`).
- [x] `SEC-F005`: `ScrollLevelTeleport` 상점 절도/소코반 가드 및 Turn>0 `PotionGainLevel` `Consumed` 근거 확인 (`Closed`).
- [x] `AIHACK-MODIFICATIONS-2026-12-06-01` (`2025-05-20..2026-12-06`) 13개 파일 원자 정렬 및 `AIHACK-OWNER-2026-07-20-NGPL-01` 보존 확인 (`Verified`).
- [x] 로컬 8개 워크스페이스 검증 게이트(`fmt`, `clippy -D warnings`, `audit --no-fetch`, `deny`, Git Bash `r7_checkpoint.sh` & `r8_checkpoint.sh`, `cargo test` **106 스위트 / 599 PASS**, `release` build) 전원 `EXIT 0` 확인.
- [ ] *(외부 릴리스·게시 승격 시 별도 필요)* 동일 커밋 양 OS(Ubuntu/Windows) 실제 릴리스 번들 CI 검증, 온라인 `cargo audit` 통과 및 명시적 사용자 게시 승인.

---

## 11. Final Decision

- **판정:** **`CONDITIONAL PASS`** ([AI_AUDIT_DOC_STANDARD.md](../../AI_AUDIT_DOC_STANDARD.md) 9절 `PASS WITH KNOWN RISKS`)
- **근거 (로컬 기술 게이트 vs 외부 릴리스 경계):**
  1. **로컬 기술 게이트 (Windows 호스트, 커밋 `8e3e7eb` / 태그 `v0.3.0`) — `PASS`:** Audit 38의 모든 차단 `Needs Fix`(Major 4건 `DBG-F007`..`DBG-F010`, 교차 충돌 `XPF-F003`, Minor 2건 `IMP-F007`·`SEC-F005`)가 증거와 회귀 테스트로 완전히 종결됐고, Phase 2 `IMP-F008` 8개 파일과 `2026-12-06` 고지·`items.toml` 출처 해시가 원자 정합을 이룬다. 독립 검증자(`gate-39`)가 8개 워크스페이스 게이트 전원 `EXIT 0`(106 스위트 **599 PASS / 0 FAIL / 0 ignored**, 경고 0건)을 재현했고, 신규 Critical/Major/Security/Cross-Pass 결함은 **0건**이다. 잔여 항목은 명시된 `Accepted Risk` 1건(`SEC-F004`)과 비차단 `Minor` Known Issues 2건(`IMP-F009`, `DBG-F011`)뿐이다.
  2. **외부 릴리스·게시 게이트 (`PROGRAM/PUBLICATION HOLD`) — `HOLD` 유지:** [spec.md](../../spec.md) `L14` 및 [BUILD_GUIDE.md](../../BUILD_GUIDE.md) `L487` 정책에 따라, 동일 커밋(`8e3e7eb` 또는 후속 정비 커밋)의 Ubuntu/Windows 양 OS 실제 릴리스 번들 CI 검증(`verify_release_bundle.sh`·`verify_release_bundle.ps1`), 온라인 `cargo audit` 확인, 그리고 별도의 사용자 외부 게시 승인이 완료되기 전까지 외부 배포·게시는 수행하지 않는다.

---

## 12. Coder Handoff

로컬 기술 게이트는 `CONDITIONAL PASS` 상태이며 필수 차단 수정은 없다. 향후 비차단 `Minor` Known Issues 2건을 정리하거나 외부 릴리스 번들 CI 검증을 준비할 때 아래 프롬프트를 코더 세션에 전달할 수 있다.

```text
`docs/audit/audit_report_39.md`의 Audit 39 결과(판정: CONDITIONAL PASS — 로컬 기술 게이트 PASS, 외부 릴리스/게시 게이트 HOLD)를 읽고, 관련 문서(`spec.md`, `BUILD_GUIDE.md`) 및 실제 코드와 대조한 뒤 선택적 후속 정비 또는 릴리스 준비를 진행해 주세요.

[선택적 비차단 Minor 정리 (2건)]
1. `IMP-F009` (Minor): `spec.md` 20절(`L937`)의 `SAVE_SCHEMA_VERSION_V3 = 3` 및 `ADR-P7-01 ~ ADR-P13-01` 요약 표기를 상단 계약(`L19-26`)과 일치하게 `SAVE_SCHEMA_VERSION_V4 = 4` 및 `ADR-P7-01 ~ ADR-P13-04`로 동기화하세요(`tests/r8_documentation.rs` 통과 유지).
2. `DBG-F011` (Minor): `apps/aihack-headless/src/lib.rs` (`L442`) `survival_candidates`의 상점 채무 결제 분기를 `observation.player.shop_debt > 0`에서 `observation.player.current_shop_debt > 0`으로 정렬하세요.

[외부 릴리스/게시 준비 시 필수 체크리스트]
- 최종 릴리스 후보 커밋의 `%cs` 날짜가 `MODIFICATIONS.md` / `RELEASE-METADATA`의 `AIHACK-MODIFICATIONS-<YYYY-MM-DD>-01` 및 `2025-05-20..<YYYY-MM-DD>` 범위 안에 포함되는지 확인하세요.
- 동일 커밋 SHA 기준 Ubuntu/Windows 양 OS CI에서 `build.sh` / `build.bat` 및 `scripts/verify_release_bundle.sh` / `scripts/verify_release_bundle.ps1`, 온라인 `cargo audit`, `cargo deny check licenses bans sources`, 전체 워크스페이스 테스트를 실행하고 증거를 기록하세요.
- `SEC-F004`(`rustix 1.1.4`, `tokio 1.52.4`) 업스트림 패치 가능 여부를 재검토하고, 외부 게시는 별도 사용자 승인을 받은 뒤에만 수행하세요.
```
