# AIHack v0.4.0 문서 색인과 P0 작업 기록

2026-12-12 21:36 KST 작성 · [제품 계약](../spec.md) → [실행 순서](../IMPLEMENTATION_ROADMAP.md) → [감사 기준](../audit_roadmap.md). 입력은 docs/CODER_HANDOFF_V0_4_0.md(로컬 미추적), AGENTS.md 1.4, AI_IMPLEMENTATION_DOC_STANDARD.md, AI_CODING_STANDARD.md, AI_AUDIT_DOC_STANDARD.md 및 아래 경로다. 인계서 없이도 추적 대상 문서만으로 구현을 이어갈 수 있게 한다.

## 현황 · 2026-12-13 P10 HOLD · [감사 59](audit/audit_report_59.md)

[감사 57](audit/audit_report_57.md) P9 PASS. [P10 검증 절차](V04_P10_RELEASE.md)를 적용했다. 미커밋 미리보기와 동일 커밋의 정식 후보를 구분한다. A50-CAT-01 별도 HOLD 유지.

## 2026-12-13 P9 독립 감사 대기

[P9 교환 기록](V04_P9_EXCHANGE.md)에 실제 양방향 저장·복구·거절·리플레이, A44 공개 이력 검증 범위와 A56 실행기 결과를 정리했다. A50-CAT-01은 별도 HOLD다. P10 미착수.

## 2026-12-13 P9 착수 기준

[감사 56](audit/audit_report_56.md)에서 P8 PASS. A54·55 검사 유지, A56-DBG-01은 비차단 실행기 후속이다. 공통 크레이트와 두 잠금 파일 → A44 공개 참조 변이와 WebView 포트 경계 → 실제 Classic·Desktop 양방향 저장 → 단일 세션·리플레이·다음 RNG → W+D 검증 순으로 진행한다. 모든 자료는 target/v04/P9에 분리한다. A50-CAT-01 아이템 23종과 DemiLich는 별도 HOLD, 실물 장비는 비차단, A41-DBG-01은 P0 유지보수다.

## 2026-12-13 감사 55

[재감사 55](audit/audit_report_55.md)에서 A54-DBG-01·02와 A54-IMP-01을 종결했다. A55-IMP-01의 새 게임 직전 저장 제한 안내와 취소, 저장 창의 선택 안내를 실제 창 실패 → 시정 → 양쪽 보호 및 한쪽 빈 슬롯 대조 순으로 검증한다. [시정 결과](audit/audit_report_55_remediation.md)와 원본에서 분리한 target/v04/P8/fix55에 기록한다. P8 HOLD, 재감사 통과 전 P9 통합 보류.

## 2026-12-13 감사 54

[감사 54](audit/audit_report_54.md)로 P8 HOLD. A52-IMP-03 해소. A54-DBG-01·02와 A54-IMP-01의 실제 창 실패를 먼저 고정한 뒤 슬롯별 Rust 승인 기준과 화면 재조회, 검색을 시정한다. target/v04/P8/fix54에 별도 기록한다. [시정 기록](audit/audit_report_54_remediation.md)을 확인한다. P9 통합은 재감사 통과 후 진행한다.

## 2026-12-13 P8 구현

[Desktop 실행 경로와 검증](V04_P8_DESKTOP.md)에서 A52-IMP-03의 동명 물건 연결을 시정했다. P8 독립 감사 대기, P9 미착수. A50-CAT-01은 별도 HOLD다.

## 2026-12-13 P8 착수

[재감사 53](audit/audit_report_53.md)에서 A52-IMP-01·02와 A52-DBG-01 종결, P7 PASS. A50-CAT-01 별도 HOLD, 실물 키보드 비차단, A44-DBG-01은 P9, A41-DBG-01은 유지보수로 남긴다. P8은 A52-IMP-03 실패 확인 → Rust 공개 연결 추가 → React와 Canvas → 실제 WebView2에서 키·클릭·정렬·축소·오류 복구·재조회 → 독립 빌드 검증 순으로 진행한다. 기존 증거와 분리해 target/v04/P8에 기록한다.

## 2026-12-13 감사 52

[시정 기준](V04_P7_SESSION.md)에 따라 A52-IMP-01·02와 A52-DBG-01을 [시정](audit/audit_report_52_remediation.md)했다. P7 HOLD, A52-IMP-03은 P8 이관. A50-CAT-01의 별도 HOLD를 유지한다.

## 2026-12-13 P7 구현

[공통 세션·공개 표시·슬롯과 Tauri v2.13 명령 경계](V04_P7_SESSION.md)를 구현했다. 독립 감사 전이며 P8 미착수다. A50-CAT-01 별도 HOLD는 유지한다.

## 2026-12-13 P7 착수

[감사 51](audit/audit_report_51.md)에서 A50-DBG-01 종결, P6 PASS. A50-CAT-01의 아이템 23종과 DemiLich 자연 공급은 별도 HOLD. 기존 저장·입력·감사 ZIP은 유지한다. [ADR-0044](../DESIGN_DECISIONS.md)에 따라 공통 세션과 투영, Classic 연결, 별도 Tauri 작업공간과 권한, 슬롯 보호를 구현한다. 동일 명령·비공개 경계, 중복·순서·동시성, 충돌·손상, 독립 빌드와 루트 회귀로 판정한다. P8 화면 작업은 제외한다. 외부 소비자 오프라인 컴파일 검사는 레지스트리 변경으로 캐시만 보고 새 의존성을 고르다가 실패했다. 원래 검사를 재실행하고 임시 프로젝트에 루트 잠금 파일을 복사해 검사하려는 읽기 허용과 변경 금지 경계가 캐시 상태에 의존하지 않도록 한다. 잠금 파일은 교체 경쟁을 막기 위해 남긴다. A46 임시 폴더 정리에서는 앱을 모두 닫은 후 이 두 파일만 추가 정리한다.

## 2026-12-13 감사 50

[감사 50](audit/audit_report_50.md)에서 A50-IMP-01 Verified, A50-DBG-01로 P6 HOLD. 13직업 경계 직전·경계·상한과 정상 52개 생성 대조를 먼저 고정한다. 기존 release의 정수 폭과 순환 덧셈 순서를 보존해 분기 마법서 두 권·완드에 명시적으로 적용한다. 시드 범위나 배치표·저장 형식은 바꾸지 않는다. 수정 전후 배치·초기 해시·저장 복구 및 seed 42 승천과 Classic·Headless 시작을 비교한다. 증거는 target/v04/P6/fix50에 분리한다. [시정 결과](audit/audit_report_50_remediation.md)에서 기존 release와 배치·저장 일치를 확인했다. A50-CAT-01은 별도 미확인 항목이다.

## 2026-12-13 P6 검증

[경로와 결과](V04_P6_PROGRESS.md) 및 [95종·28주문·미확인 공급원](V04_P6_CATALOG.md)을 기록했다. P6 자체 검증 후 독립 감사 대기. P7 미착수.

## 2026-12-13 P6 착수

[감사 49](audit/audit_report_49.md)에서 A48-IMP-01·02·03 Verified, P5 PASS. P6 착수. [검증 설계](V04_BEHAVIOR.md)에 따라 24개 미확인 아이템과 몬스터·주문 공급원 대조 → 기존 캠페인 명령 경로 분석 → 새 게임부터 고정 키 재생·저장 복구·승천과 사망 → 분기·감각·자원 경계 점검 순이다. 경로 탐색 도구의 내부 조회는 별도 분류하고 N 재생은 World 편집·비공개 상태 분기 없이 실행한다. 진행 차단은 실패를 보존하고 시정 후 같은 조건으로 검증한다. target/v04/P6에 증거를 분리하고 미도달 목표를 명시한다. 실물 키보드는 비차단, A44-DBG-01은 P9, A41-DBG-01은 P0 유지보수다.

## 2026-12-13 감사 48

[P5 HOLD](audit/audit_report_48.md). 원본과 별도 경로 target/v04/P5/fix48에서 저장 복사본 및 감사 shop.rs 구성으로 실패 확인 → 공통 처분 제한·구매 후보·습득 표시 시정 → 동일 키·상태·저장 재검증 순으로 진행한다. [세 건 시정과 자체 검증](audit/audit_report_48_remediation.md)을 마쳤다. P6는 재감사 이후다.

## P5 구현 · 2026-12-13 10:36 KST

[P5 아이템](V04_P5_ITEMS.md) 구현 후 독립 감사 대기. P6 미착수. 130종의 등록과 초기 생성 표본을 실제 자연 진행과 구분했다. 기존 감사 원본과 회귀 저장은 유지한다.

## P5 착수 · 2026-12-13 10:12 KST

[Audit 47](audit/audit_report_47.md)에서 A46-IMP-01·02 Verified, P4 PASS. 감사 입력 68개, Audit 46·47 ZIP, 분수 저장과 A42 V1 표본의 해시가 일치했다. 실기는 비차단 후속, A44-DBG-01은 P9, A41-DBG-01은 P0 검사 유지보수로 유지한다.

P5는 [행동표](V04_BEHAVIOR.md)의 네 경계를 따른다. 130종 원장과 획득원 조사 → G06·충전·지식·스택 실패 회귀 → 공통 공개 상태와 효과 시정 → 키·목록·조사·AI·실제 저장 복귀 대조 순서다. 신규 증거는 target/v04/P5에 분리한다. 생성된 아이템과 정상 플레이로 획득한 아이템을 구별한다.

상점의 미식별 Buy는 내부 명령으로만 유지한다. AI 후보에서는 제외하고 F9는 종류를 숨긴다. 발견 후 복원과 기존 구매 경로를 모두 대조한다.

기존 campaign_p5의 저주 문자열 부분 검사는 uncursed에도 일치한다. 원본을 별도 보존하고 두 대상 ID의 미상·감정 후 표기를 각각 확인한다.

## P4 시정 시점 · 2026-12-13 09:17 KST

[Audit 46](audit/audit_report_46.md)에서 A41-IMP-01 종결. [시정 기록](audit/audit_report_46_remediation.md)에 분수·싱크대 행 표기와 사용 불가 직접 명령 안내, 선별 138건 및 ConPTY 네 쌍 결과를 기록했다. P4는 독립 재감사까지 HOLD다. A44-DBG-01은 P9, A41-DBG-01은 P0 검사 유지보수, 실물 키보드는 후속 비차단으로 유지한다.

## P4 최초 검증 · 2026-12-13 02:06 KST

V04-P4 구현과 코더 검증을 완료했다. [43종 검증 대장](V04_P4_COMMANDS.md)에 실제 명령·부분 경로·종료 예외와 증거를 기록했다. [Audit 46](audit/audit_report_46.md)에서 A41-IMP-01은 종결됐다. P4는 [시정 기록](audit/audit_report_46_remediation.md)에 따라 재감사까지 HOLD다. A44-DBG-01은 P9, 실기 네 조합은 후속 비차단, A41-DBG-01은 P0 검사 유지보수로 유지한다. 다음 구현은 P5다.

## P4 착수 · 2026-12-13 01:46 KST

[Audit 45](audit/audit_report_45.md)에서 A44-IMP-01·02 Verified, V04-P3 PASS. 감사 45의 입력 63개, 보존 ZIP과 A42 V1 표본은 해시가 일치했다. 편집 저장의 이력 신뢰 A44-DBG-01은 P9, A41-DBG-01은 P0 검사 유지보수, 실기 네 조합은 비차단 후속이다. 아래 감사 기록은 당시 판정이다.

P4 기준은 [행동표](V04_BEHAVIOR.md)의 43개 명령과 UI 경계다. A41-IMP-01, 목록 잘림·오선택·무응답을 실패 회귀로 고정 → 공통 입력 및 페이지·거절 표시 수정 → 실제 dispatcher·처리 결과와 엔진 대조 → 저장 복귀·ConPTY 및 기존 회귀 확인 순서로 진행한다. target/v04/P4에 신규 보고용 증거를 분리한다.

P4 추가 재현 · 80×24 ConPTY에서 구형 t → e → PgUp 간격 100ms로 1턴 투척이 실행되었으나 한 줄에는 몬스터의 빗나간 공격만 남았다. 실제 피격과 위험 경고는 유지하고 빗나간 반격보다 본인 명령 결과를 우선한다. 같은 입력의 화면과 저장 원본을 대조한다.

검색 결과가 없을 때 1턴이 지나도 이전 시작 메시지가 남은 사례도 재현했다. 이번 턴에 공개할 검색 결과·피격·경고가 없다면 검색 완료를 표시한다. 80×24 한 줄 로그의 남는 공간에 구분선이 붙지 않도록 한다.

## P3 시정 시점 · 2026-12-13 01:09 KST

[Audit 44](audit/audit_report_44.md)에서 V04-P3 HOLD. [시정 기록](audit/audit_report_44_remediation.md)에서 행동 전 방향 후보와 투척 결과의 공개 범위를 시정했다. 303건 코더 검증 성공, 독립 재감사 대기다. A44-DBG-01은 [저장 신뢰 계약](../DESIGN_DECISIONS.md)에 따라 P9 후속이다. P4 통합은 독립 재감사 이후 진행한다. A41 이관과 실기 후속 비차단은 유지한다.

## P3 최초 구현 · 2026-12-13 00:33 KST

[Audit 43](audit/audit_report_43.md)에서 A42-IMP-01·02 Verified, P2 PASS. P3 착수 전 감사 43 입력 45개와 증거 ZIP·V1 표본의 해시가 일치했다. 실기와 Audit 41 이관은 유지한다. P7은 JSON만으로 비표준 지도 크기를 추정하지 않는다.

P3는 [설계](../designs.md)와 [행동표](V04_BEHAVIOR.md) G04·05를 따른다. 실패 재현 → 시야·기억 → 이벤트 공개 → 진영·지도 외부 라벨 → 저장·터미널·AI 회귀 순서로 진행한다. 자료는 target/v04/P3에 분리한다.

### V04-P3 구현 및 코더 검증 완료 · 독립 감사 대기

- 수정 전 red-ui.log에서 seed 42 기사 Pony(7,3)가 HostileAdjacent로 분류되고 w → a의 첫 줄이 moved (64,5)였다. red-memory.log에서 보이지 않는 닫힌 문의 실제 상태를 Open으로 바꾸자 기억도 즉시 바뀌었다.
- [지형 기억](../crates/aihack-core/src/domain/level.rs)은 관측 시점에 숨은 정보를 가린 칸을 기록하고 재관측 시 갱신한다. [시야](../crates/aihack-runtime/src/systems/vision.rs)의 밝기·실명 판정을 단일 위치와 범위 계산에 함께 적용한다. 시야 밖 감각만으로 감지한 개체는 물음표로 표시하고 AI에 종류·체력·진영을 보내지 않는다. 엔진의 내부 Observation에는 실제 종류가 남아 있으므로 P7에서 그대로 직렬화하지 않는다.
- [행동 이력](../crates/aihack-runtime/src/session.rs)은 원시 이벤트를 보존한다. 몬스터가 행동하기 직전의 목격 여부와 행동 결과의 공개 조건으로 최근 8개 참조를 선별한다. 현재 턴의 주인공 행동과 피격이 주변 이동에 묻히지 않게 하고, 실제 진영 라벨은 INSPECT 제목에 넣어 지도와 인벤토리 클릭 행을 보존한다.
- [저장](../crates/aihack-runtime/src/save.rs)은 동일 버전의 선택 필드 remembered와 public_event_indices를 사용한다. 저장 파일을 일괄 변환하지 않는다. 구 저장의 미가시 칸은 마지막 관측 근거가 없으면 다시 보기 전까지 표시하지 않고 과거 비공개 여부가 불명확한 이력은 노출하지 않는다. 게임 규칙 해시는 표시용 기억과 공개 인덱스를 포함하지 않으므로 복구 검사는 관측과 원본 이벤트도 비교한다. 새 Rust 필드를 모두 명시해 생성하는 외부 코드 및 이전 실행파일의 신규 저장 읽기는 검증하지 않았다.
- N · Windows ConPTY 80×24에서 Enter → 1 → w → a → j → M → Esc → S → Q → y를 실행했다. terminal.ansi에 equip Melee, pet, You moved (8,5), Creature moved (8,4)가 표시됐다. terminal-save.json의 원본 이벤트 4·7에 남은 이동 (64,5)·(65,4)는 화면과 공개 인덱스에서 제외됐다. [화면 회귀](../apps/aihack-tui/tests/ma2_play.rs)로 같은 키·장비 로그와 AI 요약을 대조했다.
- F · [시야 회귀](../tests/vision.rs)는 비가시 문 변경·재관측·재로드, 각인과 제단 정렬 기억, 숨은 타일·잘못된 이벤트 인덱스 거절, 보이는 이동과 숨은 이동의 구분을 확인했다. [광원·안대](../tests/stage3_p9.rs)와 단계별 감각 회귀를 재사용했다. Pony와 같은 종류의 개체를 적대로 바꾼 대조는 합성 관측이다.
- 호환 · Audit 43의 원본 대신 V1·V4·wide 복사본을 사용했다. 감사 도구가 예전 rlib를 골라 컴파일되지 않아 별도 check.ps1에서 현재 빌드의 aihack_ai_contract를 명시했다. restore-p3.log의 60×24·80×24·160×48 모두 @ 1개, 다음 대기 V1 baeb7bb339a190d6·V4 eddd0607ec0b81f4가 기존 결과와 일치했다. A42의 42×20 회귀와 V3 합성 승격도 성공했다.

루트 PowerShell에서 개발 빌드와 선별 회귀를 실행했다. TUI 54건, 루트 221건, 런타임 4건으로 총 279건 성공, 실패·무시 0건이다. 루트 검사 시작 후 이동 주체 문구를 구분해 최종 TUI·ConPTY와 표시 관련 검사를 다시 확인했다. 전체 workspace·장기 자연 승천·Linux·실물 장치·Desktop·배포 검사는 이번 범위 밖이다.

~~~powershell
cargo build --locked -p aihack-tui --bin aihack
$env:CARGO_TARGET_DIR = "$pwd/target/v04-p1"
cargo test --locked -p aihack-tui
cargo test --locked --no-fail-fast -p aihack --test vision --test stage1_fixes --test stage2_p8 --test stage3_p9 --test stage4_p10 --test stage5_p11 --test stage6_p12 --test stage7_p13 --test save_load --test save_validation --test replay --test ui_debug --test ui_effect_projection --test ui_labels --test ui_layout --test ma2_ui_selection --test llm_tui_integration --test llm_transport --test ai_api_schema --test audit35_remediation --test audit37_remediation --test r8_documentation --test ma2_headless_regression --test combat --test campaign_p4 --test audit36_remediation --test transaction --test ui_input_mapping
cargo test --locked -p aihack-runtime --test game_client_contract --test projection_contract --test game_session_contract --test vision_contract
cargo clippy --locked -p aihack-tui -p aihack-runtime -p aihack-core -p aihack-llm --all-targets -- -D warnings
cargo fmt --all -- --check
git diff --check
~~~

기본 개발판 target/debug/aihack.exe SHA-256은 6003222647B3867093E0ABFBA0F05BC213A28C7B96686A39E1804BE751810968이다. 로컬 증거는 .antigravity/archive/20261213-8a7467b96a23-V04-P3/evidence.zip에 보존한다. 다음 구현 단위 P4는 43종 명령의 실제 접근·승인·턴 경로와 A41-IMP-01을 다룬다.

## P2 시정 시점 · 2026-12-13 00:01 KST

[Audit 42](audit/audit_report_42.md)에서 P2 HOLD. [시정 기록](audit/audit_report_42_remediation.md)에 A42-IMP-01·02의 수정 전 실패와 수정 후 코더 검증을 기록했다. 두 건은 독립 재감사 대기이며 P3 통합은 보류한다. 실물 키보드 네 조합은 후속 비차단이며 A41 두 Minor의 이관은 유지한다.

## P2 최초 구현 · 2026-12-12 23:23 KST

[Audit 41](audit/audit_report_41.md)에서 V04-P1 PASS. A40-IMP-01·A40-DBG-01 원 재현은 종결됐다. A40-HW-01은 실기 미실시, 비차단 후속이다. 아래 Audit 40 시정 시점의 HOLD는 당시 판정이다. [로드맵](../IMPLEMENTATION_ROADMAP.md)에 A41-IMP-01은 P4, A41-DBG-01은 P0 문서 검사 유지보수로 이관했다. 감사 입력 26개에서 보고서에 적힌 감사 계획 변경만 확인했다.

V04-P2 범위는 [설계](../designs.md)의 시작·지도·카메라다. 변경 전 무선택 Enter와 확인 클릭은 Wait, 방과 통로는 Floor였으며 카메라 원점이 음수가 됐다. 시정 후 결과는 아래에 기록했다. P3의 관측 기억·라벨, P4의 포커스 정책은 분리한다.

P2의 시작 변경으로 구형 모드의 기존 R6/R8 tmux 검사는 두 번째 Enter를 0으로 명시한다. 500ms 보호와 현재 Q → y 확인, 인벤토리 닫기까지 맞추고 종료 지연은 최종 승인 키부터 측정한다. Windows 호스트에서는 스크립트 문법과 ConPTY를 구분한다.

### V04-P2 결과 · 구현·코더 검증 완료, 독립 감사 대기

[클라이언트](../apps/aihack-tui/src/tui/mod.rs)의 생성 화면은 기본 기사·Enter·확인 클릭을 일치시켰다. 0·Legacy 클릭으로 구형 2층을 선택한다. [지도](../crates/aihack-runtime/src/terrain.rs)는 생성기의 방 배치와 관측된 타일을 결합해 바닥과 복도, 벽·문 기호를 결정한다. 저장 스키마와 게임 RNG를 변경하지 않았다. [뷰포트](../apps/aihack-tui/src/tui/viewport.rs)는 창 경계에서 원점을 제한하고 지도보다 큰 영역에서는 중앙 정렬된 지도 밖 클릭을 무시한다.

- red.log에서 변경 전 seed 42의 첫 Enter 후 기본 확인은 구형 c8849218d6fad8fd, 기사 1은 f2f7005998fdb0bd로 달랐다. 80×24 카메라 원점은 (-18,-6)이었다. 변경 후 기본 확인과 1은 기사 0턴으로 같고 원점은 (0,0)이다. 80×24 → 160×48 → 50×18 → 60×24 → 80×24에서 크기 안내·잔여 여백·클릭 변환과 턴 불변을 확인했다.
- [P2 경로 회귀](../apps/aihack-tui/tests/ma2_play.rs)에서 상태 주입 없이 Enter → Enter → l 5회 → j → o → l → l 2회로 동쪽 문을 열고 복도 (15,5)에 9턴째 진입했다. 첫 검사의 9턴 문 기호 기대가 실패했다. 따라온 Pony가 문 위에 있어 실제 표시가 u였고 바닥은 열린 문 /였다. 둘을 각각 확인하도록 수정했다. 별도 합성 관측은 미탐험·숨은 문·양쪽 벽·조사 문자열을 비교한다.
- Windows ConPTY에서 기본 기사와 0 구형의 별도 프로세스 저장 복귀를 검사했다. P2 변경 직전 빌드로 생성한 seed 42의 V1·V4 1턴 파일을 변경 후 다시 읽고 원본 바이트 불변 및 신규 세션 대조 해시 66391f3685dd0cbc·db0706a9b0932747 일치를 확인했다. V3는 audit37_remediation의 합성 승격 검사다.
- campaign 테스트에서 seed 42·7·1234의 전체 층 경로, 기사·정찰자·마법사·성직자의 엔진 명령 기반 승천 검사가 성공했다. P6의 전 구간 사용자 입력 검증은 별도다.

루트 PowerShell에서 아래 명령으로 확인했다. 캐시 경로 v04-p1은 기존 캐시 재사용을 의미한다. 빌드·실행 결과는 target/v04/P2/의 tui-complete.log 50건과 root.log 126건으로 총 176건 성공, 실패·무시 0건이다. before.log·after.log는 구 저장 대조, natural.log·natural2.log는 Pony 표본이다.

~~~powershell
cargo build --locked -p aihack-tui --bin aihack
$env:CARGO_TARGET_DIR = "$pwd/target/v04-p1"
cargo test --locked -p aihack-tui
cargo test --locked --no-fail-fast -p aihack --test stage7_p13 --test save_load --test save_validation --test campaign --test campaign_p4 --test audit37_remediation --test audit35_remediation --test stage4_p10 --test ma2_ui_selection --test ui_input_mapping --test ui_screens --test ui_runtime_smoke --test r8_documentation --test build_contract
cargo clippy --locked -p aihack-tui -p aihack-runtime --all-targets -- -D warnings
cargo fmt --all -- --check
git diff --check
~~~

기본 개발 EXE는 target/debug/aihack.exe다. Clippy·fmt·diff와 R6/R8 셸 스크립트 3종 bash -n 성공. Linux tmux 실제 실행·전체 workspace·신규 배포는 미검증이다. P3는 시야와 마지막 관측 기억, 실제 진영·자동 라벨·메시지 공개 범위부터 점검한다.

## V04-P1 착수 · 2026-12-12 KST

사용자 지시로 P0 대기를 해제했다. [첫 구현 단위](../IMPLEMENTATION_ROADMAP.md)와 [입력 계약](../designs.md)을 적용한다. 이전 Cargo 산출물과 공개 해시 일치 output을 정리하고 감사 증거·세이브는 보존한다. seed 42 기사에서 l/→/6 비교 실패를 먼저 기록하고 TUI 입력·방향 메뉴·도움말을 수정한 뒤 메뉴·반복·저장 복귀·ConPTY를 검사한다. 엔진과 저장 스키마는 유지한다.

### Audit 40 후속 · 2026-12-12 22:57 KST

[입력 설계](../designs.md)의 전환 보호와 [문서 검사](../tests/r8_documentation.rs)를 시정했다. A40-IMP-01·A40-DBG-01 코더 검증 110건 성공, 독립 재감사 대기. A40-HW-01은 101/103키 각각 NumLock 켬·끔 네 조합의 실제 장비 증거가 없어 HOLD다. P1 전체 HOLD와 P2 통합 보류를 유지한다. 감사 원문은 docs/audit/audit_report_40.md, 실패·시정·대조 결과는 docs/audit/audit_report_40_remediation.md에 있다.

### P1 최초 결과 · 2026-12-12 KST

공개판 G02와 같은 증상을 변경 전 로컬 HEAD에서 재현했다. [기사 회귀](../apps/aihack-tui/tests/ma2_play.rs)의 80×24, seed 42, Enter → 1에서 l은 (8,4)→(9,4), 1턴, 해시 31664893906d198d였고 →와 6은 (8,4), 0턴, f2f7005998fdb0bd였다. 수정 후 세 입력의 좌표·턴·해시가 일치한다. 메뉴가 일반 입력보다 먼저 이벤트를 소비하므로 방향 모달과 목록을 분리했다. [입력 정책](../designs.md)의 5 대기는 문자 5가 전달된 경우에 적용한다.

- cargo test --locked --target-dir target/v04-p1 -p aihack-tui 에서 42건 성공. [ConPTY](../apps/aihack-tui/tests/conpty_contract.rs)는 실제 프로세스에서 오른쪽 화살표 이스케이프 시퀀스 → 저장·종료 → 새 프로세스 로드 → 6 → 저장 결과를 엔진 동쪽 두 번의 revision과 비교한다. [키 검사](../apps/aihack-tui/tests/tui_contract.rs)는 8방향 숫자·탐색 키, 상태별 선택과 반복을 다룬다.
- cargo test --locked --target-dir target/v04-p1 -p aihack --test ui_input_mapping --test r8_documentation --test audit35_remediation --test ma2_ui_selection --test ui_screens 를 두 그룹으로 실행해 6+13+9+7+9건 성공. [경계 회귀](../tests/ma2_ui_selection.rs)에서 벽 거절은 위치를 배치한 F 표본이고 인접 공격은 기존 2층 모드 시작 상태다. 문자·탐색 키·숫자의 후보·턴·해시·화면을 비교했다.
- 합계 86건 성공. ConPTY는 키보드 하드웨어를 대체하지 않는다. 101/103키 각각 NumLock on/off 실제 장치 결과는 미확인으로 실기 판정 HOLD다. 전체 workspace·Linux·릴리즈 패키징은 이번 검사에서 제외했다. 다음 구현 단위는 P2 일반 시작과 구형 진입 분리, 방·통로·카메라와 저장 호환이다.

### P1 이전 빌드 정리

기본 dev 75,437개(38.1 GiB), release 4,138개(2.1 GiB), Audit 37의 분리 Cargo 캐시 6,691개(4.6 GiB)와 P12 캐시 1,498개(736.9 MiB), 잔여 캐시 표지 4개를 cargo clean으로 정리했다. 합계 약 45.5 GiB는 Cargo 보고량이며 신규 빌드 이후 순 확보량과 다르다. 공개 릴리즈 API의 SHA-256과 개별 대조한 output 파일 9개 및 P0 재생용 중복 EXE 한 개도 제거했다. P0 당시 output 대조 기록은 정리 전 관측이다. GitHub 게시물과 사용자 runtime, P0 재생 기록, Audit 37 조사 도구·원본·로그·실패 증거는 보존했다.

P1 검증은 별도 target/v04-p1에 빌드했다. cargo clippy --locked --target-dir target/v04-p1 -p aihack-tui --all-targets -- -D warnings, cargo fmt --all -- --check, git diff --check 이상 없음.

## P0 보충 · 2026-12-12 21:54 KST

사용자 변경 지시로 Desktop 기준을 Tauri v2.13으로 통일했다. [설계 결정](../DESIGN_DECISIONS.md)의 ADR-0044 → [의존성·포터블 판정](../BUILD_GUIDE.md) → [검증](../audit_roadmap.md) 순서로 읽는다. 첫 인계서의 Desktop 기술과 공수, 초판 ADR-0043은 변경 전 기록으로만 사용한다. 제품 구현·패키지 설치·잠금 파일 변경은 제외한다.

변경 직전 미커밋 P0 문서 11개와 문서 검사 1개를 별도 .antigravity/archive/20261212-8a7467b96a23-V04-P0-pre-tauri/에 보존했다. originals.zip SHA-256은 cfd01d547cc26bc7efe5e837b6c557da4b9b18001ce18d7d14b675dda886ba55다. 원본과 12/12 바이트 대조 후 편집했다. 복구는 아래와 같은 방식으로 이 폴더의 manifest.json을 사용한다. 첫 아카이브는 유지한다.

변경 전 문서 검사 12건 성공. 변경 후에는 현행 선언에서 폐기된 실행 구조를 거부하고 이전 ADR 원문 보존, Tauri v2.13·공개 모델·독립 빌드·WebView2 전제 조건과 단계별 검증 연결을 확인한다. 아래 P0 마감 수치는 초판 당시 기록이다.

### 보충 검증 결과 · 21:55 KST

- cargo test --locked -p aihack --test r8_documentation --test build_contract --test release_gate에서 13 + 12 + 7건 성공. 현행 구조 회귀와 잘못된 버전 변이 거절을 포함한다. cargo fmt --all -- --check 및 git diff --check 이상 없음.
- 두 패키지에 cargo tree --locked -p 패키지명 -e features를 각각 적용해 aihack-tui·aihack-headless에 tauri·wry·aihack-runtime/testing 유입이 없음을 확인했다. Desktop 추가 전 기준값이다.
- 빈 폴더 복원 12/12 크기·해시 일치, 이전 ADR-0043 본문과 V03 역사 영역 보존 확인. 11단계 합계 59~100인일. 실제 잠금·컴파일·WebView2 초기화·권한과 정보 차단·단일 EXE·양방향 교환 검증은 미실행이다. P1 지시 대기를 유지한다.

## 동결 범위와 작업 순서

main 8a7467b96a23288612d7a552e16cad0561d5e57a, 로컬 origin/main 대비 +1. 시작 시 인계서만 미추적. [공개 v0.3.0](https://github.com/Yupkidangju/AIHack/releases/tag/v0.3.0) 태그 8e3e7eb4534a1fcc62319dafe91a3eaab51a28dd와 비교해 apps/aihack-headless/src/lib.rs, spec.md, [Audit 39](audit/audit_report_39.md)만 변경. [릴리즈 API](https://api.github.com/repos/Yupkidangju/AIHack/releases/tags/v0.3.0) 직접 첨부 9개, 두 EXE digest와 output 일치, 내부 SHA256SUMS 8/8 일치. output/RELEASE-METADATA는 태그를 가리킨다.

1. 변경 전 문서 검사 및 참조 조사 → 원본 복사와 검증 → 현행 계약·비교표·로드맵 → 문서 회귀 검사 동기화 → 선별 게이트와 복구 확인. 제품 소스, 버전, 워크플로, 저장 파일 변경은 제외.
2. 현행 문서는 첫 부분에서 범위를 선언한다. 접힌 원문 속 현재·다음·PASS는 각 작성 시점에 한정한다. 이전 절에 남은 규칙 중 아래에서 승계한 것만 계속 적용하며 충돌 시 새 spec과 캠페인 최신 시정 절을 우선한다. [Audit 32](audit/audit_report_32.md)와 [시정](audit/audit_report_32_remediation.md)은 R8/R9 계보, 33~39는 캠페인 계보다. [문서 자체감사](../DOCUMENTATION_AUDIT_REPORT.md) §10.19도 당시 기록이다.
3. [Audit 38](audit/audit_report_38.md) 잔여 차단 건은 39에서 종결. 39의 Windows 조건부 통과(599건)는 태그 한정이다. IMP-F009(V4·ADR-P13-04), DBG-F011(current_shop_debt) 변경은 HEAD diff로 확인, 후자는 dbg_f011_survival_pay_branch_uses_current_shop_debt_not_global_debt로 회귀 확인한다. SEC-F004(rustix/tokio)는 당시 수용 위험으로 P10에서 다시 검토한다. 공개 사실과 당시 게시 HOLD를 모두 유지한다. HEAD 전체·양 OS 동일 SHA·승인 이력은 미확인.

## 사용처와 보존 정책

|원위치|유효 범위와 충돌 처리|소비자와 이관|
|---|---|---|
|[spec](../spec.md), [캠페인](campaign_spec.md)|구형 2층·초기 8층과 현행 24층 구분. 공식·저장·호환 경계 승계|r8_documentation의 R9/SC-CAUSE·권한 검사 유지, 새 계약은 첫 절|
|[설계](../designs.md), [결정](../DESIGN_DECISIONS.md)|기존 NGPL·ADR-0030·0042는 역사 검증, 새 화면과 결정은 상단|R8 문구와 과거 판정 보존, P1~9 입력·공개 모델|
|[요약](../IMPLEMENTATION_SUMMARY.md), [감사](../audit_roadmap.md), [GAP](../GAP_CLOSURE_ROADMAP.md)|옛 구현 순서·완료표와 새 개발 순서 분리|build_contract의 파일 수·명령 범위, R8의 상태·테스트 매핑 유지|
|[빌드](../BUILD_GUIDE.md), [README](../README.md), [변경 이력](../CHANGELOG.md)|5개 언어는 한 파일의 섹션. 기존 8월 표제와 12월 태그 날짜 구별|r8_checkpoint.sh가 위 루트 7개 문서의 첫 Latest와 .archive 실파일, Cargo 0.3.0 문구·날짜 표제를 검사. release_gate는 fixture이므로 실트리도 검사|
|[호환 색인](compatibility/README.md), [출처](../PROVENANCE.md)|C001~010만 기존 승인. 신규 판단은 [행동표](V04_BEHAVIOR.md)로 분리|r7_checkpoint.sh, provenance_manifest, license_compliance. 승인 원본 변경 없음|
|[구 인계](CODER_HANDOFF_P7_TO_P13.md), [기록](campaign_implementation.md), [구 계획](../tasks/plan.md), [체크리스트](../tasks/todo.md)|P1~13·Stage 7.x 시점 기록. Active 문구와 미체크 항목은 신규 지시로 사용하지 않는다|상점·저장·직업 장비·엔드게임은 P5~6에 재사용. 원위치 보존|
|docs/audit, docs/multi_audit, docs/provenance, .archive|판정·봉인·manifest·미해결 증거 원형 유지|신규 판정은 별도 번호와 원 ID로 연결|

## P0에서 확인한 문서 충돌

[구 인계서](CODER_HANDOFF_P7_TO_P13.md)의 Active 범위와 구 spec의 예정 사항은 구현 순서에서 제외했다. 태그의 12월 시점은 기존 CHANGELOG 날짜를 덮어쓰지 않고 별도 기록했다. [현행 설계](../designs.md)의 방향 모달 우선순위는 실제 dispatcher의 메뉴 선처리를 반영한다. 초판 ADR-0043은 보존된 변경 이력이다. 현재 [ADR-0044](../DESIGN_DECISIONS.md)는 GameClient의 공개 시그니처를 유지한다.

## 복구와 검증

로컬 전용 `.antigravity/archive/20261212-8a7467b96a23-V04-P0/`의 originals.zip(위 개편 문서 11개, tests/r8_documentation.rs, 인계서)과 manifest.json. 원본 경로·크기·복사시각·SHA-256·기준 커밋 기록. ZIP SHA-256 `e402e5d89e2aad6060e3bc78d1fe1ec8b9eb17c75294053ead6bef25e1f388e5`. 변경 전 13/13 바이트 일치. ZIP은 문서 링크 스캐너에 복구본을 섞지 않는다.

복원은 Get-FileHash로 ZIP 확인 → 새 빈 임시 폴더에 Expand-Archive → manifest.files의 path별 bytes와 sha256 전수 비교 → 현재본 별도 보존·diff 후 필요한 상대 경로만 선별 복구한다. 다음 체크아웃에서는 추적 원본을 위 기준 SHA의 git show로 조회한다. 미추적 인계서는 로컬 복구본에만 포함된다.

[문서 검사](../tests/r8_documentation.rs)는 과거 32 계보와 현행 범위를 분할한다. 현행에서 32 복귀, 과거 감사의 전역 권위 선언, 잘못된 태그 판정, 신규 PASS, 잘못된 링크 및 단계 누락을 거부해야 한다. 원문 링크 검사·옛 상태 변이·출처 10건 검사는 유지한다. 변경 전 cargo test --locked -p aihack --test r8_documentation 11/11.

## V04-P0 마감 · 2026-12-12 21:46 KST

문서 정비와 검사 동기화 완료. 신규 문서는 이 색인, 행동표와 실행 로드맵이다. 원본 612,944바이트를 새 빈 폴더에 복원해 manifest 크기·SHA-256 13/13, 현행 Markdown 내 원문 12/12를 확인했다. CommandIntent 선언 이름과 행동표 명령 열의 다중 집합 비교는 43/43이다.

|실행한 검사|결과와 범위|
|---|---|
|cargo test --locked -p aihack --test r8_documentation|변경 전 11, 변경 후 12 성공. 새 검사 첫 시도에서 ‘통과 불가’ 문장을 오탐해 판정 대상과 결과를 함께 확인하도록 수정. 상대 경로 검사는 파일 존재 기준이며 외부 URL·앵커 유효성 보장은 제외|
|cargo test --locked -p aihack --test build_contract --test license_compliance --test provenance_manifest --test release_gate|각 12, 7, 14, 7 성공. 위 문서 검사 포함 고유 52건|
|Git Bash에서 bash scripts/r8_checkpoint.sh|실트리 PASS. 기존 버전의 정적 검사|
|cargo test --locked -p aihack-headless dbg_f011_survival_pay_branch_uses_current_shop_debt_not_global_debt|대상 회귀 1 성공. 타점포 채무 정책 분기 한정|
|cargo fmt --all -- --check 및 git diff --check|이상 없음|

공개판 Headless 표본의 명령과 결과는 [행동표](V04_BEHAVIOR.md)에 있다. 이번 작업은 독립 제품 감사가 아니다. 전체 workspace·실물 패키징·양 OS CI·실기·자연 승천·교차 저장은 미검증이다. P1 착수 지시 전까지 제품 변경을 시작하지 않는다.
