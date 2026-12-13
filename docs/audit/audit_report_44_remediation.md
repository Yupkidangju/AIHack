# Audit 44 시정 기록 · V04-P3

2026-12-13 01:02 KST · [감사](audit_report_44.md) · [표시 계약](../../designs.md) · [저장 신뢰](../../DESIGN_DECISIONS.md) · [로드맵](../../IMPLEMENTATION_ROADMAP.md)

감사 시작 입력 58개, 증거 ZIP 및 실행파일 해시를 대조했다. 별도 target/v04/P3/a44-fix/red와 green 폴더에 감사 재현 도구를 복사하고 출력 경로를 분리한다.

1. A44-IMP-01은 벽·숨은 문과 실명 중 열린 문·닫힌 문의 공개 후보, 메뉴, F9와 AI 목록을 먼저 대조한다. 가시성 회복과 실제 성공·거절도 확인한다.
2. A44-IMP-02는 가시·비가시·실명 투척을 재현하고 실행 시점의 공개 결과와 원시 이벤트를 분리한다. 이후 재관측·저장 복귀로 소급 노출을 검사한다.
3. A44-DBG-01은 저장 신뢰 경계를 명문화하고 P9에 이관한다. 게임 규칙과 원본 이벤트는 수정 대상에서 제외한다.

## A44-IMP-01 · 코더 시정 완료, 독립 재감사 대기

[관측 생성](../../crates/aihack-runtime/src/observation.rs)에서 공개 타일과 감지된 개체로 방향 후보를 구성한다. 대각선 경유 칸, 바위 뒤쪽과 열쇠·굴착 도구 방향도 미관측 원본으로 가르지 않는다. 보이는 벽은 숨은 문 여부와 무관하게 발차기 시도를 허용한다. 시야가 닿지 않는 맵 안 방향은 이동·개폐·발차기를 시도할 수 있다. 마비 등 기존 제약은 유지한다. [방향 메뉴](../../apps/aihack-tui/src/tui/play_menu.rs)에서는 불확실한 조작을 Try로 표시한다. legal_actions와 이를 앞에서 64개로 제한하는 action_space는 공개 시도 목록이다. 실행은 기존 이동·문·발차기 규칙에서 실제 상태로 판정한다.

- N · seed 42, 80×24, Enter → 0 → l 9회 → o → l 3회 → K. 두 빌드 모두 12턴 (11,5), ed20aa2ebba878fa. 수정 전 동쪽만 드러났다. 수정 후에는 일반 벽과 동일하게 동·북동·남동이 각각 Try로 나타난다. AI도 일반 벽과 숨은 문 모두 Kick(East)를 제시한다. red 및 green의 natural-K.txt를 대조했다.
- F · 같은 위치의 Wall/HiddenDoor에서 공개 후보 순서, 키, K·o·c·F9 화면, AI 요약과 후보를 비교했다. 일반 벽에 대한 Kick은 거절되고 저장 상태·RNG가 그대로다. 숨은 문은 Kick이 승인되어 1턴을 쓴다. 별도 Search로 발견한 뒤에는 Open이 표시된다.
- F · 실명 4턴, (14,5) 기억은 Closed, 실제는 Closed/Open으로 나눴다. 수정 전 AI 후보는 Open·Kick 대 Move·Close였다. 수정 후 저장 복귀한 두 세션의 동쪽 후보는 Move·Open·Close·Kick 순서로 같다. o·c·K 화면은 쌍별로 바이트 일치한다. 4회 대기 후 실제 상태에 따라 달라졌다. 직접 제출한 네 명령은 두 상태에서 각각 반대 승인 결과를 냈고 거절은 무턴·무변경이었다.
- 기존 보조 스크립트의 K-east와 menus-east는 문자열 [l] East만 탐색한다. 수정 후 false는 후보 삭제를 뜻하지 않는다. [l] Try East가 실제로 존재하는지 별도 회귀와 화면 원본으로 확인했다.

## A44-IMP-02 · 코더 시정 완료, 독립 재감사 대기

[세션](../../crates/aihack-runtime/src/session.rs)이 투척 처리 직후, 실명 만료·몬스터 행동 전에 직접 시야를 확인한다. [저장](../../crates/aihack-core/src/save.rs)의 선택 필드 seen_landings는 최근 공개 이력 중 직접 본 ItemThrown 인덱스만 담는다. 이력이 만료되면 참조도 제거한다. 근거가 없으면 공개 관측에는 좌표 없는 투척 메시지를 넣고 원본 이벤트와 규칙 해시는 유지한다. P3 초기 저장에도 같은 보수적 복원 원칙을 적용한다. 공개 Rust 저장 구조체를 직접 생성하는 외부 코드는 추가 필드 대응이 필요할 수 있다.

- N · Windows ConPTY, seed 42, Enter → 1 → l 5회 → j → o → l → t → a → l → M → Esc → S → Q → y. 수정 전 한 줄 로그와 M에 / threw (30,5)가 노출됐고 타이틀 L 후 F9·AI에도 남았다. 수정 후 / threw an item만 남고 이후 L로 읽은 M·F9·AI 요약에도 미관측 좌표가 없다.
- red/landing-save.json과 green/landing-save.json의 SHA-256은 모두 441D8F655BF0890FAEE2EB1D609A7CE1292BD0FFC81585B0160AF052C46D6D50이다. 8턴, 월드 해시 f0d676d18592735b, ItemThrown의 실제 (13,5) → (30,5)와 전체 원본 이력이 동일하다.
- F · 가시 착지는 (13,5)를 공개했고 비가시 착지 (30,5)는 공개하지 않았다. 실명 1턴이 투척 턴에 풀려도 발밑과 먼 착지 모두 좌표 없이 처리했다. 직렬화·재로드 후 반대로 시야를 바꾸어도 공개 여부는 같았다. 과거 저장에서 착지 증거가 없으면 좌표를 표시하지 않는다. 범위 오류와 다른 종류의 이벤트 참조도 거절했다.

## A44-DBG-01 · 신뢰 범위 명시, P9 추적

[ADR-0046](../../DESIGN_DECISIONS.md)의 신뢰 범위는 엔진 작성 후 편집되지 않은 로컬 저장이다. [검증 코드](../../crates/aihack-runtime/src/save.rs)는 길이·순서·범위 및 착지 참조의 공개 목록 소속과 타입을 확인한다. 과거의 실제 목격 여부를 인증하지 않는다. 감사 표본에 인덱스 4를 삽입한 복사본은 여전히 (64,5)를 드러낸다. 정상본과 같은 dd068f4f2a03c6f8이므로 게임 규칙 해시로 인증할 수 없다. 중복과 범위 오류는 거절됐다. 이 제한은 [P9 감사 계획](../../audit_roadmap.md)에 이관했다. 실물 키보드는 비차단, A41의 이관은 유지한다.

## 재현 및 증거

제품 수정 전 [신규 회귀](../../tests/audit44_remediation.rs) 3건이 후보·착지 공개 차이로 실패했다(cases-red.log). 테스트 작성 중 실명 타입을 u8로 맞춘 초기 컴파일 오류는 실패 회귀에서 제외했다. 감사 보조 실험은 실제 입력 N과 통제 표본 F로 구분하며 외부 모델을 호출하지 않았다. 기존 증거에서 복사한 check.ps1의 rlib 이름은 해당 로컬 빌드용이다. 새 실행 폴더에서 landing.rs·terminal.rs의 출력 경로를 바꾸고 terminal-save.json 복사본을 둔 뒤 natural, boundary, impact, landing, history를 차례로 실행한다. 감사 원본 디렉터리에서는 재실행하지 않는다.

~~~powershell
cargo build --locked -p aihack-tui --bin aihack
$env:CARGO_TARGET_DIR = "$pwd/target/v04-p1"
cargo test --locked -p aihack-tui
cargo test --locked --no-fail-fast -p aihack --test vision --test stage1_fixes --test stage2_p8 --test stage3_p9 --test stage4_p10 --test stage5_p11 --test stage6_p12 --test stage7_p13 --test save_load --test save_validation --test replay --test ui_debug --test ui_effect_projection --test ui_labels --test ui_layout --test ma2_ui_selection --test llm_tui_integration --test llm_transport --test ai_api_schema --test audit35_remediation --test audit37_remediation --test r8_documentation --test ma2_headless_regression --test combat --test campaign_p4 --test audit36_remediation --test transaction --test ui_input_mapping --test audit44_remediation --test projectiles --test movement --test headless_policy --test campaign_p5
cargo test --locked -p aihack-runtime --test game_client_contract --test projection_contract --test game_session_contract --test vision_contract
cargo clippy --locked -p aihack-tui -p aihack-runtime -p aihack-core -p aihack-llm --all-targets -- -D warnings
cargo fmt --all -- --check
git diff --check
~~~

2026-12-13 01:14 KST · TUI 54건, 루트 245건, 런타임 4건 총 303건 성공, 실패·무시 0건. Clippy·fmt·diff 및 개발 빌드 성공. ConPTY 검증 EXE는 F9ED8B6B651B07549B7E8D710E4F2E13C9884137B2796BB4DAEE2375478959F7, 기본 target/debug/aihack.exe는 83EA7A8F4B6BFE6C771C2D5BBA01823F5B24C702BBE864474813AA22C804C083이다. 전체 workspace, 장기 승천, Linux, Desktop, 배포는 미검증이다. 두 Major는 시정 후 독립 재감사 대기이며 P3 HOLD를 유지한다.

로컬 증거는 .antigravity/archive/20261213-8a7467b96a23-V04-Audit44-fix/evidence.zip과 sha256.json에 보존한다. red·green 재현 파일과 스크립트, 로그, 시정 보고서를 포함한다.
