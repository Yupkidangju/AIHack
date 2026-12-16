# AIHack v0.4.0 독립 감사 계획

R8/R9 [Audit 32](docs/audit/audit_report_32.md) · v0.3.0 [Audit 39](docs/audit/audit_report_39.md) 8e3e7eb Windows CONDITIONAL PASS · v0.4.0 UNVERIFIED · publication HOLD

[P0 · 2026-12-12](docs/V04_BASELINE.md) · [V04-P0~P10](IMPLEMENTATION_ROADMAP.md)

> [감사 89](docs/audit/audit_report_89.md) · A50-CAT-01 공급 추적은 종결했다. [감사 90](docs/audit/audit_report_90.md)에서 GP-14를 종결했다. [감사 91](docs/audit/audit_report_91.md)의 통합 HOLD는 [시정본](docs/audit/audit_report_91_remediation.md)의 동일 SHA 증거로 재감사한다.

> 2026-12-15 · [GP-1~7 단계별 감사](docs/GAMEPLAY_REWORK_ROADMAP.md)는 완료됐다. [GP-8~14 후속 로드맵](docs/GAMEPLAY_EXPANSION_ROADMAP.md)의 각 단계에서 [기능 53행](docs/gameplay/GP-8_14_scope.csv)과 담당 증거를 독립 대조한다. GP-8은 두 원래 실패와 인접 대조군, GP-12는 아이템 23종의 자연 획득, GP-14는 DemiLich의 실제 조우와 24행 최종 판정을 확인한다. [A50-CAT-01 추적표](docs/gameplay/A50_CAT_01.csv)에 후보·강제 표본만 있으면 종결하지 않는다. 감사 번호는 실제 수행 시 부여하며 릴리즈 판정은 보류한다.

[실행 계획](IMPLEMENTATION_ROADMAP.md)의 완료 주장을 대상 SHA에서 독립 검증한다. [행동표](docs/V04_BEHAVIOR.md)의 N(자연)·F(강제)·A(자동 정책), 모의 터미널·물리 장비를 구분한다. 각 단계는 계약/도달성 → 원인·회귀·실패 복구 → 정보·입력·저장·배포 경계의 3회 관점으로 검토한다. 한 증거를 여러 관점에 재사용한다.

|단계|독립 대조와 실패 조건|
|---|---|
|V04-P0|빈 폴더 복구, 32와 39 오인·링크 변이 거부. 과거 원본 손상 또는 최신 통과 오표기 시 중단|
|V04-P1|문자와 동일 시작 비교, 전환 직후 중복·선택 누출 시 HOLD. 2026-12-12 사용자 지시로 101/103키 × NumLock 켬/끔 실기는 후속 검증으로 이관한다. 미실시는 P1 완료와 P2 진입을 차단하지 않는다. [재감사 41](docs/audit/audit_report_41.md)|
|V04-P2|[재감사 43](docs/audit/audit_report_43.md)에서 A42 두 건 종결. 구형/캠페인·저장 시작, 방→통로→문→계단, 작은 화면 왕복 후 같은 칸을 가리키는지 검사|
|V04-P3|[재감사 45](docs/audit/audit_report_45.md)에서 두 Major 종결. 시야 밖 문·각인 변화 전후, 실명·재관측, 펫과 적대, 로그·기록·조사 누출 비교|
|V04-P4|[재감사 47](docs/audit/audit_report_47.md)에서 A46 두 건 종결. [검증 대장](docs/V04_P4_COMMANDS.md)의 A41-IMP-01, 9~11번째 선택, AI 64/65, 거절·빠른 입력과 43종과 UI 대장을 실제 키·메뉴·클릭에 역매핑. 취소 시 턴·RNG 변경, 표시만 있는 명령 차단|
|V04-P5|[재감사 49](docs/audit/audit_report_49.md)로 세 건 종결. [130종과 네 경계](docs/V04_P5_ITEMS.md)에서 G06·상점 Buy(F9/AI)·빈 완드 은닉을 재검증. 미상/기지 두 개체, 저주·활성 장비, 변환 후 타점포·복구. 지식 누출과 자원 복제 차단|
|V04-P6|[재감사 51](docs/audit/audit_report_51.md)에서 A50-DBG-01 종결, 공급원 HOLD 유지. [감사 50](docs/audit/audit_report_50.md)에서 A50-IMP-01 확인. 재감사는 직업별 상한 시드와 정상 승천·저장 복구, debug·release 배치 일치를 확인한다. A50-CAT-01은 별도 추적. [진행 경로](docs/V04_P6_PROGRESS.md)와 [공급원](docs/V04_P6_CATALOG.md)의 미확인 경계를 검토한다. F와 N을 독립 재생. 첫 진행 정지·사망 원인을 기록하고 자연 승천 공백을 자동 턴 수로 대체하지 않는다|
|V04-P7|[재감사 53](docs/audit/audit_report_53.md)에서 A52-IMP-01·02, A52-DBG-01 종결. 복원 질문 거절·취소 후 이전 선택과 잠금 해제 후 재시도를 검증한다. [재현·근거](docs/V04_P7_SESSION.md). Tauri v2.13 Commands·State와 Classic의 동일 SessionAdapter 호출 확인. 중복·순서 역전·동시 요청·손상 슬롯·동시 쓰기로 턴과 저장 원본 보존 검사. 두 [빌드 그래프](BUILD_GUIDE.md)의 역의존과 testing 혼입 차단|
|V04-P8|[감사 56](docs/audit/audit_report_56.md)에서 A55-IMP-01 해소. [재감사 55](docs/audit/audit_report_55.md)에서 감사 54 종결. 두 슬롯 보호 시 시작 전 취소·명시적 Load·저장 없이 진행, 한 슬롯 유효 시 정상 저장을 대조한다. quick·alternate 충돌 후 재로딩, Busy·외부 변경·응답 지연 구분과 상태 단어 검색을 재검증한다. [실행 경로](docs/V04_P8_DESKTOP.md)의 A52-IMP-03 동명 내용물의 상태·선택 연결과 정렬 전후 키·클릭 대조. 실제 WebView2에서 키보드·마우스·축소·새로고침과 처리 중 응답 지연 검사. 허용되지 않은 창·출처·선택 ID 거절, [공개 정보 대조](docs/V04_BEHAVIOR.md) 적용|
|V04-P9|[감사 57](docs/audit/audit_report_57.md)에서 P9 종결. [교환 기록](docs/V04_P9_EXCHANGE.md) 재현. A56-DBG-01은 실행기 비차단 시정 확인. A44-DBG-01의 변경된 공개 참조와 신뢰 범위 대조. 단일 실행 대조군과 Classic→Desktop→Classic 및 역순. 동일 빌드·콘텐츠·seed·빌드 선택·행동마다 승인·턴·월드 해시·다음 난수 결과·지식·시야·메시지 비교. UI 원본 입력도 보존|
|V04-P10|[감사 59](docs/audit/audit_report_59.md) HOLD. A57-DBG-01·A58-IMP-01·A58-DBG-01 해소. 제품 ZIP 단독 안내와 배포 소스의 SHA·날짜 검증 후 [후보 점검표](docs/V04_RELEASE_CANDIDATE.md)로 재감사한다. 동일 SHA의 양 OS 기존 번들과 Windows 두 제품을 독립 CWD·최소 PATH에서 기동·저장·재로드·종료. WebView2 정상/부재/손상과 오프라인 안내, EXE 단독·소스·체크섬·고지·버전·날짜 확인|

신규 보고서는 docs/audit에서 다음 빈 번호를 사용한다. 발견 ID, 심각도, 재현, 예상/실제, 영향, 증거, 수정·재감사 조건을 남긴다. Critical·미수용 Major·보안 경계 미확정·필수 증거 공백은 통과 불가다. Minor는 담당 단계와 함께 이관한다. 충돌은 XPF로 남기고 기존 ID와 인접 경계만 재검증한다. 최종 감사는 실제 배포 후보 전체를 대상으로 하며 게시 승인은 별도다.

<!-- V03-HISTORY -->

<details>
<summary>이전 원문 · 당시 상태와 계획은 작성 시점에 한정</summary>

# AIHack Audit Roadmap v2

> Archive chain
> - Latest: `.archive/audit_roadmap_archive_260715.md`
> - Previous: first archive
>
> 과거 Phase 0~20 감사 이력은 아카이브에 있다. 이 문서는 v0.3.0 리팩터링의 활성 검증 게이트만 정의한다.

문서 상태: active verification contract
작성일: 2026-07-15
목표 버전: 0.3.0
기준: `spec.md`, `IMPLEMENTATION_SUMMARY.md`, `GAP_CLOSURE_ROADMAP.md`, `AI_IMPLEMENTATION_DOC_STANDARD.md`

## 1. 판정 규칙

### 1.1 상태

| 상태 | 의미 |
| --- | --- |
| NOT RUN | 구현 또는 검증을 시작하지 않음 |
| FAIL | 필수 명령, 수동 시나리오, 산출물 중 하나 이상 실패 |
| BLOCKED | 외부 승인·환경 때문에 검증 불가하며 우회 증거도 없음 |
| PASS | 이 문서에 명시한 자동·수동 증거가 모두 충족 |
| PASS WITH KNOWN RISKS | 선택 게이트만 남고 필수 성공 기준은 모두 충족 |

### 1.2 공통 원칙

- 구현 존재 여부가 아니라 재현 가능한 명령과 산출물로 판정한다.
- 한 필수 항목이 FAIL이면 해당 checkpoint 전체는 FAIL이다.
- baseline hash는 예상값 불일치를 숨기기 위해 갱신하지 않는다.
- `--locked` 없는 Cargo 결과는 릴리즈 증거로 사용하지 않는다.
- 조기 `GameOver`는 1000 accepted-turn 성공이 아니다.
- LLM 응답 내용은 core 정합성 증거가 아니다.
- `Unknown` 또는 `Blocked` provenance 자산은 런타임 포함 즉시 FAIL이다.
- 문서가 target 구현을 현재 완료 상태로 표현하면 R0 FAIL이다.

## 2. 감사 환경과 증거 보존

검증 루트는 repository root다. clean target을 사용하여 기존 산출물에 의한 오판을 막는다.

```bash
export CARGO_TARGET_DIR=/tmp/aihack-audit-target
rustc --version
cargo --version
git status --short
```

필수 기록:

- 실행 일시와 OS
- `rustc --version`, `cargo --version`
- 명령, exit code, 실패한 test 이름
- long-run seed별 accepted/submitted/final hash
- LLM mock 요청의 request ID, revision, status
- provenance report와 compatibility report
- 최종 Git diff의 변경 파일 목록

`/tmp/aihack-audit-target`은 검증 캐시이며 저장소 산출물이 아니다.

## 3. R0 문서 구현 가능성 게이트

현재 판정 대상은 문서만이다. 이 게이트 PASS는 R1~R8 코드 구현 완료를 뜻하지 않는다.

### 3.1 필수 파일

```bash
test -s spec.md
test -s IMPLEMENTATION_SUMMARY.md
test -s GAP_CLOSURE_ROADMAP.md
test -s designs.md
test -s DESIGN_DECISIONS.md
test -s BUILD_GUIDE.md
test -s audit_roadmap.md
test -s CHANGELOG.md
test -s PROVENANCE.md
test -s docs/compatibility/README.md
test -s DOCUMENTATION_AUDIT_REPORT.md
```

### 3.2 계약 ID 폐쇄성

다음 ID는 정의 문서와 실행 계획·감사 문서에 모두 나타나야 한다.

```bash
for id in \
  SC-BUILD-01 SC-BUILD-02 SC-CORE-01 SC-CORE-02 SC-DATA-01 \
  SC-TEST-01 SC-TEST-02 SC-ARCH-01 SC-LLM-01 SC-LLM-02 SC-LLM-03 \
  SC-COMPAT-01 SC-LICENSE-01 SC-DOC-01; do
  rg -q "$id" spec.md
  rg -q "$id" GAP_CLOSURE_ROADMAP.md audit_roadmap.md
done

for id in DEC-PRODUCT-01 DEC-RUST-01 DEC-STATE-01 DEC-LLM-01 \
  DEC-LLM-02 DEC-CONTENT-01 DEC-WORKSPACE-01 DEC-LICENSE-01; do
  rg -q "$id" spec.md
  rg -q "$id" DESIGN_DECISIONS.md
done

for id in R0-1 R0-2 R0-3 R1-1 R1-2 R1-3 R2-1 R2-2 R2-3 \
  R3-1 R3-2 R3-3 R4-1 R4-2 R5-1 R5-2 R6-1 R6-2 R6-3 R7-1 R7-2 R8-1; do
  rg -q "$id" IMPLEMENTATION_SUMMARY.md
  rg -q "$id" GAP_CLOSURE_ROADMAP.md audit_roadmap.md
done
```

### 3.3 표준 금지 표현과 링크

활성 계획 문서에서 아래 표현은 구체적 수치·주체·파일로 교체한다.

```bash
bad_terms='적당''히|필요''시|원하''면|추후'' 고려|게임답''게|자연스럽''게|유연하''게|대충'' 이 정도|적절''히|알''아서|충분''히|일반적인'' 방식|적당한'' 값|나중에'' 결정'
! rg -n "$bad_terms" \
  spec.md IMPLEMENTATION_SUMMARY.md GAP_CLOSURE_ROADMAP.md designs.md \
  DESIGN_DECISIONS.md BUILD_GUIDE.md audit_roadmap.md PROVENANCE.md \
  README.md docs/compatibility/README.md
```

상대 경로로 참조한 필수 문서와 archive가 실제로 존재해야 한다.

```bash
test -s .archive/spec_archive_260715.md
test -s .archive/IMPLEMENTATION_SUMMARY_archive_260715.md
test -s .archive/GAP_CLOSURE_ROADMAP_archive_260715.md
test -s .archive/audit_roadmap_archive_260715.md
test -s .archive/designs_archive_260715.md
test -s .archive/BUILD_GUIDE_archive_260715.md
test -s .archive/DESIGN_DECISIONS_archive_260715.md
```

### 3.4 AI 구현 문서 표준 12항목

| # | 검사 | PASS 증거 |
| --- | --- | --- |
| 1 | 목표·성공·비목표 폐쇄 | `spec.md` 2~4절 |
| 2 | 현재와 target 분리 | 모든 활성 문서의 상태 표 |
| 3 | architecture와 의존 방향 | `spec.md` 6절, `designs.md` 3절 |
| 4 | typed contract | `spec.md` 9절 |
| 5 | concrete number/default | `spec.md` 10~12절 |
| 6 | real data sample | `spec.md` 11절, compatibility template |
| 7 | error/degraded behavior | `spec.md` 9.5, `designs.md` 7절 |
| 8 | task file/dependency/acceptance | `IMPLEMENTATION_SUMMARY.md` 7절 |
| 9 | command/artifact path | `BUILD_GUIDE.md`, 이 문서 R1~R8 |
| 10 | decision/alternative/consequence | ADR-0021~ADR-0027 |
| 11 | cross-document ID closure | R0 3.2 명령 |
| 12 | final completion gate | R8-1, `DOCUMENTATION_AUDIT_REPORT.md` |

R0는 위 12항목과 3.1~3.3 명령이 모두 통과할 때만 PASS다.

## 4. R1 재현 빌드 게이트

연결 gap: G-BUILD-001..004, G-RUN-001
성공 기준: SC-BUILD-01, SC-BUILD-02

```bash
test "$(rustc --version | awk '{print $2}')" = "1.94.1"
cargo metadata --locked --no-deps --format-version 1
cargo tree -d
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --all-targets --locked
cargo build --workspace --all-targets --locked
cargo build --workspace --release --locked
cargo audit
cargo deny check licenses bans sources
# default-run이 TUI binary를 선택하는지 확인한다. TUI event loop은 CI에서 열지 않는다.
cargo run --locked -- --help
./build.sh --test
test -x output/aihack
test -x output/aihack-headless
```

추가 판정:

- `Cargo.lock`은 검증 전후 byte-identical이다.
- `cargo tree -d`에 crossterm이 한 버전만 있다.
- Linux와 Windows CI가 동일 commit에서 green이다.
- `build.sh`와 `build.bat`은 artifact 누락을 exit code 0으로 숨기지 않는다.

Checkpoint R1 현재 상태: SC-BUILD-01 PASS; SC-BUILD-02는 commit `b9bd680200d82b20d7c9ba961a2758caa3d49e16`의 Actions run `29886410221`에서 Linux/Windows PASS.

## 5. R2 상태 무결성 게이트

연결 gap: G-CORE-001..003
성공 기준: SC-CORE-01, SC-CORE-02

```bash
cargo test -p aihack --locked --test world_invariants
cargo test -p aihack --locked --test transaction
cargo test -p aihack --locked --test save_load --test replay
cargo test -p aihack --locked --test golden_phase8_rules
! rg -n "session\.(meta|rng|turn|state|world|event_log)\s*=" src tests
! rg -n "world\.(levels|current_level|entities|inventory|status)\s*=" src/ui src/llm tests
```

PASS 조건:

- accepted turn당 검사한 invariant 수는 6이다.
- reject와 invariant error에서 turn, RNG draw, snapshot hash가 모두 불변이다.
- transaction 전후 시스템 순서가 player, tile/item, monster, status, death, commit 순서다.
- 기존 P8-G01..P8-G20 결과가 바뀌지 않는다.

Checkpoint R2 현재 상태: local command PASS (2026-07-15). `world/levels/entities/inventory`는 crate 외부 비공개이며, integration test는 읽기 accessor 및 저장 기반 fixture 경계만 사용한다.

## 6. R3 콘텐츠 레지스트리 게이트

연결 gap: G-DATA-001..002
성공 기준: SC-DATA-01

```bash
cargo test -p aihack --locked --test content_validation
cargo test -p aihack --locked --test content_runtime
cargo test -p aihack --locked --test data_loading --test items --test monster_ai --test levels
```

PASS 조건:

- embedded TOML은 process 시작 시 1회 파싱된다.
- duplicate ID, unknown reference, invalid dice, out-of-bounds position, unpaired stairs, unsupported schema가 typed error로 반환된다.
- dagger, jackal, main:1, main:2가 registry 정의로 생성된다.
- 동일 embedded content hash를 3회 생성했을 때 같은 16자리 lowercase hex다.
- invalid content 테스트에서 panic 0건이다.

Checkpoint R3 현재 상태: LOCAL PASS (2026-07-16). `ContentRegistry`의 OnceLock parse·validation, runtime item/monster/level factory 및 main:1/main:2 초기 배치는 local test를 통과했다. TUI/headless는 fallible `GameSession` bootstrap을 사용하며, injected malformed content와 누락된 시작 아이템은 `ContentError`로 반환하는 regression test로 고정했다.

## 7. R4 장기 결정론 게이트

연결 gap: G-TEST-001..002
성공 기준: SC-TEST-01, SC-TEST-02

```bash
cargo test -p aihack --locked --release --test headless_policy
cargo test -p aihack --locked --release --test long_run
cargo test -p aihack --locked --test save_load --test replay
for seed in 42 7 1234; do
  cargo run --locked --release -p aihack-headless --bin aihack-headless -- \
    --seed "$seed" --turns 1000 --policy survival-v1
done
```

각 run의 필수 report:

```json
{
  "policy": "survival-v1",
  "requested_turns": 1000,
  "accepted_turns": 1000,
  "submitted_commands": 1000,
  "final_state": "Playing",
  "final_hash": "16-lowercase-hex"
}
```

PASS 조건:

- seed 42, 7, 1234 각각 accepted_turns가 정확히 1000이다.
- 각 성공 report는 `accepted_turns <= submitted_commands <= accepted_turns * 16`을 만족한다.
- 각 seed의 동일 command sequence 3회 hash가 일치한다.
- policy가 한 turn에 16개 legal candidate를 모두 거부당하면 성공이 아니라 `NoAcceptedAction`이다.
- save/load continuation hash가 direct run hash와 같다.

Checkpoint R4/R9 현재 상태: LOCAL PASS. `tests/long_run.rs`는 seed 42, 7, 1234 각각의 1000 accepted turn과 seed별 3회 hash 일치를 검증한다. R9 `survival-v1` release runner hash는 각각 `c734eeafedc77c82`, `de24bb6e33a8c43f`, `c6f5e6ca9498ef35`이고 submitted command는 각각 1000이다. 별도 `causal-v1` fixture는 9종 필수 witness를 seed별 각 1회 집계하며 final hash는 `5cde4a5f145ff3af`, `942403c665e19ad9`, `01a8631d0ad95d96`이다. witness multiset과 hash는 각 seed 3회 반복 일치하고 event-only·turn-only·witness 누락 fixture는 acceptance validator를 통과하지 못한다.

## 8. R5 workspace 경계 게이트

연결 gap: G-ARCH-001

성공 기준: SC-ARCH-01

```bash
cargo metadata --locked --no-deps --format-version 1
cargo tree -p aihack-core
cargo test --workspace --all-targets --locked
cargo run --locked --bin aihack -- --seed 42
cargo run --locked -p aihack-headless --bin aihack-headless -- --seed 42 --turns 1000 --policy survival-v1
```

PASS 조건:

- `aihack-core` dependency tree에 ratatui, crossterm, HTTP client가 없다.
- `aihack-ai-contract`은 mutable core type을 export하지 않는다.
- TUI/headless binary 이름, CLI flag, save/replay v1 경로가 유지된다.
- R4의 command sequence와 hash가 workspace 이동 전후 동일하다.

Checkpoint R5 현재 상태: **PASS**. core/content/AI contract/LLM/runtime/TUI/headless 분리, root compatibility facade, binary CLI, R4 hash, cargo-deny와 문서 시정을 `audit_report_9.md`가 재검증했다. 다음 구현 단계는 R6다.

## 9. R6 local LLM 격리 게이트

연결 gap: G-LLM-001..004
성공 기준: SC-LLM-01, SC-LLM-02, SC-LLM-03

```bash
cargo test -p aihack --locked --test llm_transport
cargo test -p aihack --locked --test llm_narrative
cargo test -p aihack --locked --test llm_decision_support
cargo test -p aihack --locked --test llm_revision_gate
cargo test -p aihack --locked --test llm_soft_adjudication
```

필수 failure matrix:

| case | 기대 status | core hash |
| --- | --- | --- |
| disabled | Disabled | 불변 |
| queue 16개 사용 중 | Busy | 불변 |
| endpoint가 non-loopback으로 resolve | Invalid | 불변 |
| request JSON 32,768 bytes 초과 | Invalid | 불변 |
| connection refused | Unavailable | 불변 |
| connect 500ms 초과 | Timeout | 불변 |
| narrative 2000ms 초과 | Timeout | 불변 |
| invalid JSON | Invalid | 불변 |
| empty text | Invalid | 불변 |
| unknown request ID | Invalid | 불변 |
| stale turn/hash | Stale | 불변 |
| action outside current ActionSpace | Invalid | 불변 |

수동 PASS:

1. provider 없이 TUI 시작
2. `G`, `A`, `J` CTA를 각각 실행
3. fallback/status 텍스트 확인
4. core snapshot hash 비교
5. suggestion은 `Y` 명시 승인 전 submit되지 않음을 확인

transport test는 redirect 0회, system proxy 미사용, response body 65,536 bytes 제한, request body 32,768 bytes 제한, queue capacity 16, C0/C1/ANSI 제거를 추가로 검증한다.

exit smoke는 pending request 중 terminal restore가 먼저 수행되고 worker 종료 대기가 250ms를 넘지 않는지 검증한다.

Checkpoint R6 현재 상태: **PASS / CLOSED**. `audit_report_10.md`의 IMP-F009/010/011과 DBG-F004를 시정해 versioned public boundary, synchronous input error, response schema gate, non-exhaustive enum, 저장소 fixture와 pending-exit smoke를 추가했다. `audit_report_11.md`가 모든 연결 finding과 XPF-F007을 Verified하고 R6 checkpoint를 종결했다. 실제 model provider smoke는 비차단 고려 대상이다.

## 10. R7 출처·호환성 게이트

연결 gap: G-LICENSE-001, G-COMPAT-001
성공 기준: SC-COMPAT-01과 provenance inventory/checksum/legacy 격리/fail-closed validator. SC-LICENSE-01의 owner approval와 whole-work NGPL 결정은 2026-07-20 R8 준비에서 반영했다.

```bash
test -s PROVENANCE.md
test -s docs/compatibility/README.md
rg -q "98cf67df6debf9668a61745aa84c09bcab362e5d33f5b944ec5155d44d2aacb2" PROVENANCE.md
! rg -n "legacy_nethack_port_reference" Cargo.toml crates apps src --glob '*.toml' --glob '*.rs'
cargo test -p aihack --locked --test nethack_367_compat
cargo test -p aihack --locked --test golden_phase8_rules
scripts/r7_checkpoint.sh
```

R7 checksum manifest와 검증 대상 content TOML은 `.gitattributes`에서 LF canonical checkout으로 고정한다. 스크립트도 manifest 입력에서 CR을 제거해 외부 CRLF fixture를 동일하게 처리해야 하며, `tests/provenance_manifest.rs`는 CRLF positive와 checksum drift negative를 별도로 검증한다. Windows authority도 Git Bash의 같은 `scripts/r7_checkpoint.sh`이며 `build.bat --release`는 이를 대체하지 않는다.

PASS 조건:

- runtime 포함 파일의 provenance status가 모두 `Approved`다.
- 공식 source archive checksum이 `PROVENANCE.md`와 일치한다.
- NH367-C001..C010 각각 source locator, 관찰, 명령, 기대 event, test function이 있다.
- 레거시 경로 직접 import와 path dependency가 0건이다.
- 라이선스 적용 범위는 담당자 검토 결과와 배포 결정을 기록한다. 본 감사는 법률 자문을 대체하지 않는다.

Checkpoint R7 현재 상태: **PASS WITH KNOWN RISKS**. `audit_report_14.md`까지 기술 finding과 표적 42개·전체 322개 검증은 완료됐다. 2026-07-20 프로젝트 소유자의 파생물 분류·NGPL 승인 evidence를 PROV-0004와 scenario 10개에 기록해 validator는 PASS한다. R7 통과만으로 외부 배포할 수 없으며 R8 기술 감사가 남아 있다.

## 11. R8 통합 릴리즈 게이트

연결 gap: G-DOC-001
선행: R1~R7 모두 PASS

R8은 승인된 whole-work NGPL, version 0.3.0, 공식 LICENSE checksum, packaging/notice/source archive와 외부 배포 가능 여부를 함께 판정한다. workspace package가 NGPL이 아니거나 R7/R8 중 하나라도 HOLD면 release artifact 외부 게시를 중단한다.

R8 최종 PASS 전에 SC-LICENSE-01을 재실행해 PROV-0004와 NH367-C001..C010의 project-owner approval authority/evidence를 확인한다. 공식 LICENSE, NOTICE와 complete corresponding source packaging도 함께 검증한다.

2026-07-20 R8-0에서 `scripts/r8_checkpoint.sh`와 fixture 회귀 테스트 5개를 추가했다. 이어 프로젝트 소유자의 파생물 분류에 따라 workspace 0.3.0/NGPL, 공식 `LICENSE`, `NOTICE`, release source archive 계약과 provenance approval를 반영하고 licensing 회귀 테스트 4개를 추가했다. checkpoint의 로컬 PASS는 R8 독립 감사 또는 외부 게시 승인이 아니다.

같은 날 R8-1C에서 `designs.md`의 current v0.3.0/R8 release contract를 동기화하고, 역사적 R0 문서 감사 판정을 보존한 별도 R8 12항목 self-check와 `tests/r8_documentation.rs` 회귀 계약을 추가했다. 2026-07-20 당시 문서 self-check와 R8 checkpoint는 로컬 PASS였고 수동 TUI matrix·SC-BUILD-02 원격 CI·독립 R8 감사는 pending이었다. 후속 상태는 아래 보고서 19 closure가 대체한다.

`audit_report_16.md` HOLD 시정에서 compatibility index를 Approved record와 동기화하고, project-owner 직접 지시를 `AIHACK-OWNER-2026-07-20-NGPL-01`로 추적했다. 배포되지 않는 Git history 주장은 `MODIFICATIONS.md`와 commit-expanded `RELEASE-METADATA`로 대체했고 `scripts/verify_release_bundle.sh` 및 실제 임시 Git archive 회귀 테스트가 필수 문서, commit, checksum과 legacy 제외를 검증한다. 이는 qualified legal opinion을 주장하지 않으며 clean R8 commit/same-commit CI gate를 면제하지 않는다.

동일 commit이 push되면 CI는 Ubuntu의 `./build.sh --release`와 Windows의 `cmd /c build.bat --release`를 각각 실행해 실제 platform bundle을 검증한다. 로컬 dirty worktree에서는 release script가 의도대로 중단되므로, 이 원격 결과가 DBG-F006의 clean-tree evidence가 된다.

`audit_report_17.md`의 `DBG-F007` 시정은 approval record를 output/source archive와 checksum의 필수 항목으로 추가하고, archive/output metadata의 owner/modification ID를 각 bundled record ID와 대조한다. positive actual-archive fixture와 문서 누락·metadata 누락·record ID 불일치 negative cases가 이 reference-integrity boundary를 검증한다. 이 로컬 시정도 clean commit/same-commit CI evidence를 대체하지 않는다.

`audit_report_18.md`의 exactness 시정은 metadata를 부분 문자열로 찾지 않고 key/value로 파싱해 필수 key가 정확히 한 번만 존재하며 전체 값이 expected와 같은지 검사한다. archive/output 양쪽의 wrong, suffixed, duplicate owner/modification values를 actual archive fixture로 거부하고 Windows release gate에도 같은 단일-key 계약을 적용한다.

`audit_report_19.md`는 2026-07-22 기준 commit `b9bd680200d82b20d7c9ba961a2758caa3d49e16`의 [Actions run `29886410221`](https://github.com/Yupkidangju/AIHack/actions/runs/29886410221)에서 `ubuntu-latest quality gate`와 `windows-latest quality gate`가 success였고, clean release bundle 및 보고서 18 exactness 시정도 Verified했다고 판정했다. 당시 최종 판정은 활성 문서 불일치 때문에 HOLD였고 남은 gate는 `IMP-F016`/`XPF-F011` 문서 동기화 시정의 독립 재감사였다. 기술 gate와 SC-BUILD-02를 다시 pending으로 되돌리지 않는다.

`audit_report_20.md`는 report 19의 핵심 동기화를 부분 Verified했지만 implementation summary 최상단, `G-LICENSE-001`, BUILD_GUIDE 테스트 수와 document-wide false-green gate를 `IMP-F016`/`DBG-F008`로 HOLD했다. 해당 active-state를 교정하고 section/row별 positive·negative 회귀 계약으로 강화했으며, 당시 남은 gate는 report 20 시정의 독립 재감사였다.

`audit_report_21.md`는 report 20의 `IMP-F016`, `DBG-F008`, `XPF-F011` 시정을 Verified/Resolved하고 R8 문서 remediation을 PASS로 종결했다. 따라서 report 20 재감사 대기는 역사적 상태이며 현재 blocker가 아니다. R9 commit `41a1b63f11a57a671b0f705883431dab24298b5a`와 Actions run `32034295607`이 후속 양 OS 기준선이다.

`docs/audit/audit_report_23.md`는 이 후속 기준선에 SEC-F001, TEST-F001, DBG-F009, IMP-F016/017의 새 HOLD를 열었고, `audit_report_24.md`와 후속 same-SHA CI가 해당 시정을 역사적으로 종결했다. report 23은 현재 pending gate가 아니다.

`docs/audit/audit_report_24.md`의 DBG-F011, SEC-F003, IMP-F019 시정은 cargo-deny 0.19.4, platform permission regression, SC-CAUSE 개별 mapping regression과 전체 로컬 quality gate를 PASS했다. implementation SHA `2519bc8e0ede81c39f46b5778e62a41d4ca66901`의 [Actions run `32107862171`](https://github.com/Yupkidangju/AIHack/actions/runs/32107862171)은 Ubuntu/Windows test, canonical R7/R8, release build/bundle, cargo-audit, cargo-deny와 lockfile 불변을 모두 PASS했다.

final multi-audit report 1과 report 25~30은 historical/technical evidence로 보존한다. report 31 successor `8c042d48/32741917348`의 summary lifecycle/FIN-F012는 Report 32에서 independent Closed로 종결됐다.

현재 최상위 권위는 `docs/audit/audit_report_32.md`다. R32-DBG-F001/FIN-F015의 current HEAD `%cs`, modification Notice ID/period, release metadata와 양 verifier를 2026-08-25 revision으로 정렬했고 actual HEAD-date early gate, 전체 local quality gate 453 tests와 candidate `57d8108a` clean Windows actual bundle은 PASS했다. final verification authority는 current final `headSha`와 일치하는 Ubuntu/Linux·Windows Actions completed-success record이며 후속 독립 PASS 전에는 전체 program PASS로 전환하지 않는다.

```bash
scripts/r8_checkpoint.sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --all-targets --locked
cargo build --workspace --release --locked
cargo metadata --locked --no-deps --format-version 1
cargo audit
cargo deny check licenses bans sources
git diff --check
cargo test -p aihack --locked --test release_bundle
```

`scripts/r8_checkpoint.sh` exit code는 PASS 0, 승인·release 준비 대기 HOLD 1, version dependency drift·archive 손상 등 구조적 FAIL 2다. R8 최종 감사에서는 먼저 checkpoint PASS를 확인한 뒤 나머지 전체 명령을 실행한다.

Windows CI는 release bundle 외에 Git Bash로 R7/R8 canonical checkpoint를 실제 checkout에서 실행한다. R7/R8 모두 exit 0이어야 하며 CRLF manifest 허용이 checksum drift 허용으로 확장되지 않아야 한다.

최종 수동 확인:

```bash
scripts/r8_tui_core_flow.sh
scripts/r6_pty_matrix.sh
scripts/r6_pending_exit_smoke.sh
```

- Cargo, README, CHANGELOG의 release version이 0.3.0이다.
- Title → character creation → play → inventory → game over → new run 흐름이 동작한다.
- reduced motion과 high contrast에서 LLM 상태와 CTA를 텍스트만으로 구분한다.
- provider disabled/timeout/stale flow에서 core hash가 변하지 않는다.
- archive chain의 모든 경로가 존재하며 이전 파일을 덮어쓰지 않았다.
- `AI_IMPLEMENTATION_DOC_STANDARD.md` 12항목을 다시 PASS한다.

2026-07-20 로컬 PTY 결과: core flow는 high contrast/reduced motion에서 Title → Character Creation → Playing → Inventory → Game Over → New Run과 59x23 최소 크기 clean exit를 PASS했다. deterministic loopback degraded matrix는 success/timeout/stale/down을, pending-exit smoke는 terminal restore-before-worker-wait를 PASS했다. 실제 LLM/API는 호출하지 않았다.

## 12. R9 SC-CAUSE 계약 추적 게이트

각 ID는 `spec.md` 정의, production 책임 심볼과 실제 회귀 테스트 함수에 개별 연결되어야 한다. range 표기만으로는 PASS하지 않는다.

| ID | Production 책임 | 검증 파일·함수 |
| --- | --- | --- |
| SC-CAUSE-01 | `CausalProjection`, `CausalSummary`, `CausalWitnessRecord` attribution | `tests/r8_documentation.rs::sc_cause_contract_ids_map_to_code_and_tests` |
| SC-CAUSE-02 | content-backed runtime data, `observe_monster_speed_pair`, `observe_monster_ai_pair`, `observe_monster_difficulty_pair` | `tests/causal_content.rs::monster_speed_content_changes_actual_turn_movement`, `monster_ai_content_changes_actual_turn_intent`, `monster_passive_content_changes_player_status`, `armor_content_bonus_changes_player_defense_state` |
| SC-CAUSE-03 | `systems::items::eat`, `systems::death::collect_death_events_if_hp_depleted` | `tests/causal_content.rs::eating_food_changes_nutrition_hunger_and_item_lifecycle`, `jackal_death_creates_an_edible_corpse_that_changes_hunger` |
| SC-CAUSE-04 | 동일 world/turn의 gold/no-gold clone이 모두 production `death_score`를 통과한 exact pair, Pray/luck 경로, `hallucinating` time-bounded risk | `tests/causal_content.rs::item_base_price_changes_actual_game_over_score`, `tests/long_run.rs::gold_score_witness_uses_a_paired_production_score`, `prayer_created_luck_changes_the_next_attack_roll`, `tests/r8_documentation.rs::sc_cause_contract_ids_map_to_code_and_tests` |
| SC-CAUSE-05 | `REQUIRED_CAUSAL_WITNESSES`, attributed record required-set validator | `tests/long_run.rs::causal_fixture_covers_every_required_witness_for_each_seed` |
| SC-CAUSE-06 | attributed record multiset equality와 stable snapshot hash | `tests/long_run.rs::causal_witness_multiset_and_final_hash_are_stable_across_three_runs` |
| SC-CAUSE-07 | event/turn-only, command/observer omission과 field attribution drift 거부 | `tests/long_run.rs::causal_validator_rejects_event_only_and_turn_only_changes`, `causal_field_only_ab_loses_exactly_one_witness_and_preserves_other_records`, `tests/causal_content.rs::monster_speed_content_changes_actual_turn_movement`, `monster_ai_content_changes_actual_turn_intent` |

검증 명령:

```bash
cargo test -p aihack --locked --test causal_content --test long_run --test r8_documentation
```

## 13. 최종 판정 템플릿

```text
AIHack v0.3.0 Audit
Commit:
Date/OS/Rust:
R0 Documentation: PASS|FAIL
R1 Build: PASS|FAIL
R2 State: PASS|FAIL
R3 Content: PASS|FAIL
R4 Long-run: PASS|FAIL
R5 Workspace: PASS|FAIL
R6 Local LLM: PASS|FAIL
R7 Provenance/Compatibility: PASS|FAIL
R8 Release: PASS|FAIL
Mandatory failures:
Known risks:
Evidence paths:
Verdict: PASS|FAIL|PASS WITH KNOWN RISKS
```

현재 구현 판정: report 31 successor `8c042d48/32741917348`까지의 기술·문서 회귀는 Verified되고 FIN-F012는 independent Closed다. current HEAD date가 manifest period 밖인 R32-DBG-F001/FIN-F015 때문에 release/program은 HOLD다. 실제 model provider smoke는 비차단 고려 대상이다.

현재 문서 감사 판정: 단일 current authority는 `docs/audit/audit_report_32.md`이며 current remediation은 `docs/audit/audit_report_32_remediation.md`다.

Report 31 lifecycle finding은 Closed로 보존한다. R32-DBG-F001/FIN-F015는 repository에서 `Implemented`를 유지하며 current final `headSha`의 clean Windows와 동일 SHA Actions completed-success가 external verification evidence다. 새 independent PASS 뒤에만 `Closed`와 전체 program 판정을 갱신한다.

</details>
