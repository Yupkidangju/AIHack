# AIHack Audit 40 · V04-P1 공통 방향 입력 및 P0 기준 점검

2026-12-12 22:42 KST · Windows 11 Pro 10.0.26300 x64 · Rust/Cargo 1.94.1 · **HOLD**

G02의 기본 이동은 시정됐다. 직업 선택과 방향 확정에 쓴 키가 이동·대기로 다시 소비되는 경로가 남아 있다. 기존 검사 105건은 모두 통과했으나 이 경로를 잡지 못했다. 실물 101/103키 검증도 열려 있다.

|ID|판정|담당과 종료 조건|
|---|---|---|
|A40-IMP-01|Major · Needs Fix|P1 코더가 화면 전환을 넘는 동일 키 반복을 차단하고 정상 연속 이동을 보전|
|A40-DBG-01|Minor · Needs Fix|P0 문서 검사 담당이 과거 판정의 잘못된 재사용 3종을 거부하도록 보완|
|A40-HW-01|Hold · 필수 증거 공백|P1 실기 담당이 키보드 두 종류와 NumLock 두 상태의 결과를 기록|

## 1. 범위와 기준

- 대상은 `main`의 `8a7467b96a23288612d7a552e16cad0561d5e57a` 위 미커밋 작업본이다. 추적 변경 20개와 미추적 문서 4개를 시작 시 해시로 고정했다. HEAD만으로 현재 동작을 재현할 수 없다. [Audit 39](audit_report_39.md)의 Windows 조건부 통과는 과거 `8e3e7eb`에 한정한다.
- 사용자의 첫 단계는 [실행 계획](../../IMPLEMENTATION_ROADMAP.md) 25~32행의 V04-P1로 해석했다. [감사 계획](../../audit_roadmap.md) 11~12행에 따라 P0의 원본 복구와 문서 검사도 점검했다. 기준은 [AGENTS](../../AGENTS.md), [감사 표준](../../AI_AUDIT_DOC_STANDARD.md), [제품 계약](../../spec.md), [입력 설계](../../designs.md) 20~22행, [ADR-0044](../../DESIGN_DECISIONS.md), [행동표](../V04_BEHAVIOR.md), [작업 기록](../V04_BASELINE.md), README 및 IMPLEMENTATION_SUMMARY의 현행 절이다. 구 인계서의 Desktop 제안은 대체된 기록이다.
- 검토한 제품 경로는 `apps/aihack-tui/src/tui/{input,mod,play_menu,render_panels}.rs`, runtime의 session·observation 관련 분기, 잠긴 crossterm 0.29.0의 Windows 키 해석이다. 변경된 TUI 검사 3개와 루트 ma2_ui_selection·r8_documentation을 대조했다. 제품 소스, 테스트, 구성 및 구현 문서는 수정하지 않았다.
- 제외 범위는 P2 이후 제품 기능, 전체 workspace, Linux, 실제 배포본·CI·게시, 과거 감사 전체 재실행이다. 일반 목록의 화면 밖 단축키는 계획대로 P4에서 판정한다. 물리 장치 입력은 아래 별도 보류다.

## 2. Pass 1 · 구현 준수

### A40-IMP-01 · 전환에 사용한 키가 다음 화면에서 턴을 소비한다

**예상** 직업 선택은 무턴이고 던지기는 한 번만 처리한다. 해당 입력에서 이어진 명시적 `Repeat`는 새 이동을 시작하지 않아야 한다. Playing 안에서 새로 시작한 이동의 반복은 허용한다.

**재현** 80×24, seed 42, 공개 `runtime_event_to_candidate → handle_candidate_owned` 경로다. 특별히 표시하지 않은 선행 입력은 650ms 간격이다. 가상 시계에서 50ms마다 idle을 전달했다.

|입력 및 대조|작업본 관측|
|---|---|
|Enter → 1 Press → 1 Repeat, Release 없음|즉시와 450ms는 0턴. 650ms에서는 남서 이동 (8,4) → (7,5), 1턴, `d5766cc32111f1f1`|
|Enter → 1 Press → Tab Press → 1 Repeat, idle·Release 없음|Tab은 FocusNext. 이어진 반복으로 즉시 같은 남서 이동 발생. Tab을 빼면 0턴|
|Enter → 5 Press → 650ms 뒤 5 Repeat|직업 선택 후 Wait로 1턴, `00f0e4e1a38afdaf`|
|구형 시작 상태 → t → e → Right Press → 650ms 뒤 Right Repeat|동쪽 던지기 1턴 `1671084a7d8e3c29`에서 Move(East) 2턴 `da071c0d7b528daa`로 변경|
|Playing에서 새 Right Press → Right Repeat|정상 동쪽 이동 2턴 유지 필요|

**실제 프로세스 대조** Windows ConPTY에서 Enter → 1 이후 COMMANDS 수신 80ms 뒤에 바이트 `1`만 쓰면 저장 후 복구 결과는 0턴이었다. 같은 시점에 한 번의 쓰기로 `\t1`을 전달하면 1턴, (7,5)였다. `tab.log` 참조. 이 검사는 Tab 이후 차단 해제를 증명한다. 바이트 스트림만으로 사용자가 키를 계속 눌렀는지는 판정할 수 없다. 명시적 Repeat는 별도 이벤트 검사에서 확인했다.

**원인과 영향** [mod.rs](../../apps/aihack-tui/src/tui/mod.rs) 1177~1253행에서 idle 조건을 충족하거나 다른 반복 허용 후보가 들어오면 이전 키를 지운다. FocusNext도 그 대상이다. 이후 반복은 현재 화면에 맞는 Move·Wait이면 허용한다. [input.rs](../../apps/aihack-tui/src/tui/input.rs) 173~191, 297~301행의 숫자·탐색 키 추가로 직업 번호와 방향 확정 키가 이 경로에 연결됐다. 같은 의존성으로 HEAD의 TUI 모듈만 별도 컴파일한 대조군에서 직업 1·5 반복은 무턴이었다. 문자 l 던지기 후 이동 문제는 HEAD에도 있었다. 기존 필터의 문제가 새 키로 확장된 것이다.

**수정과 재감사** 전환 키의 반복과 Playing에서 시작된 이동 반복을 구분한다. 포커스 이동이 직전 선택 키의 보호를 해제하지 않게 한다. 단순 대기시간 연장이나 모든 반복 금지는 피한다. 전환 직후·450ms·650ms, Tab 삽입, 명시적 Repeat와 별도 Press, 합성 Release, 정상 이동 반복 및 5 대기를 함께 회귀로 고정한다. Press만 오는 환경에서 긴 간격의 두 Press를 구별할 수 있는 범위는 문서에 명시한다. 기존 [ma2_play.rs](../../apps/aihack-tui/tests/ma2_play.rs) 26~36행은 매번 1초와 idle 2회를 넣으므로 시간차가 다른 경계는 직접 이벤트를 넣어야 한다.

### 확인된 정상 경로

- HEAD에서 l만 (9,4)로 진행하고 →·6은 0턴이었다. 작업본 세 입력은 모두 1턴 `31664893906d198d`였다. 기사 8방향 × 문자·숫자·탐색 키의 후보·좌표·revision·최근 이벤트가 방향별로 같았다. 점과 5의 대기 결과도 같았다.
- 구형 시작 상태에서 t → e 후 8방향 × 3종의 던지기 후보·revision·최근 이벤트가 일치했다. 5·0·Insert 및 확정 전 Repeat는 선택을 유지했다. 강제 구성한 Mage의 ForceBolt 방향 질문에서 5는 무시하고 PgDn은 남동 Cast로 처리했다. 주문 자연 습득은 검증 범위 밖이다.
- 실제 ConPTY에서 Home·PgUp·End·PgDn 시퀀스별 저장·복구 결과는 각각 북서·북동·남서·남동의 문자 대조군과 일치했다. 기존 두 프로세스 →·저장·로드·6 검사와 벽 거절·범프·취소·페이지 검사도 성공했다.

## 3. Pass 2 · 디버그와 검사 품질

### A40-DBG-01 · 현행 판정 문구와 모순되는 추가 선언이 검사를 통과한다

[P0 기록](../V04_BASELINE.md) 67행은 과거 감사의 전역 적용과 잘못된 태그 판정을 거부하도록 한다. [r8_documentation.rs](../../tests/r8_documentation.rs) 21~44, 47~94, 199행 부근은 상태 한 줄과 일부 주어·판정어의 조합만 검사한다.

추적 파일 865개에 신규 기준 문서 3개를 더한 격리 복사본에서 원본 검사 파일을 `rustc --test`로 실행했다. 로컬 인계서를 제외해도 원본은 13/13이었다. README 첫 줄에 아래 문장을 한 번에 하나씩 덧붙이면 매번 **13/13 통과**했다.

- `현재 감사 기준은 Audit 32입니다.`
- `Audit 39 is the current baseline for all versions.`
- `8a7467b Windows CONDITIONAL PASS`

반면 기존 상태 줄 변조, `HEAD PASS`, `v0.4.0 전체 통과`, 제품 계약 링크 파손은 각각 해당 검사 하나가 실패했다. 현행 문서에 잘못된 판정이 실제 기재됐다는 뜻은 아니다. 향후 오기재를 막는 자동 검사에 공백이 있다. P0 담당은 허용된 판정의 적용 버전과 SHA를 명시적으로 검사하고 위 변이와 정상 역사 인용을 함께 고정한다. 재감사 시 각 변이가 해당 이유로만 실패해야 한다.

### 증거와 재실행

P0 최초 ZIP 13개 612,944바이트와 Tauri 전환 전 ZIP 12개 547,360바이트를 각각 빈 경로에 복원했다. ZIP 해시와 manifest별 길이·SHA-256이 모두 일치했다.

프로젝트 루트 PowerShell에서 다음 명령을 실행했다. TUI 42건, 루트 63건으로 총 105건 성공, 실패·무시 0건이다. 이 중 기존 P1 보고 범위는 86건, 추가 build_contract와 release_gate는 19건이다. Clippy·fmt·diff 검사도 성공했다.

~~~powershell
$env:CARGO_TARGET_DIR = "$pwd/target/v04/P1/audit40-20261212/build"
cargo test --locked -p aihack-tui
cargo test --locked -p aihack --test ui_input_mapping --test r8_documentation --test audit35_remediation --test ma2_ui_selection --test ui_screens --test build_contract --test release_gate
cargo clippy --locked -p aihack-tui --all-targets -- -D warnings
cargo fmt --all -- --check
git diff --check
~~~

- 원시 증거는 `target/v04/P1/audit40-20261212/`에 있다. `inputs.csv` SHA-256은 `AEF98035E20AB9BC0C704BA47371C45CCC5506A121A044360F25FCEF0059ADE7`이다. ConPTY 대상 debug EXE는 `24DD9E8E01C39DAAF1E38DC5A21103F5DCDC2E4EE4899191CB707AEDA454EBD9`이다.
- 별도 보존본은 `.antigravity/archive/20261212-8a7467b96a23-V04-Audit40/evidence.zip`이다. 30개 파일을 원본과 해시 대조했다. ZIP SHA-256은 `E4B21C07008C576DF1AC818512688F731371ECBBD2C3BA5B5CFAE12E0936CC4E`이다. 로컬 전용이며 빌드 캐시는 제외했다.
- 재현 시 새 실행 폴더에서 TUI를 먼저 빌드해 그 폴더 아래 `build`를 만든 뒤 보존본 스크립트를 해당 폴더에 푼다. 현재 디렉터리는 프로젝트 루트로 유지한다. `run.ps1`에 각각 `probe`, `adjacent`, `pty`, `tab`을 전달하면 같은 이름의 로그가 생성된다. `compare.ps1`은 위 기준 HEAD의 TUI 소스가 든 `head.zip`이 필요하다. `git archive --format=zip --output=<실행폴더>/head.zip 8a7467b apps/aihack-tui/src`로 만든다. `full-doc.ps1`이 격리 변이 검사다. 기존 로그는 보존한다.

## 4. Pass 3 · 입력과 저장 경계

변경된 제품 4개 파일에서 신규 네트워크·외부 명령·저장 경로·인증 변경은 발견하지 않았다. 숫자와 탐색 키의 모달 분기, 저장 전후 상태와 무효 방향을 확인했다. A40-IMP-01은 세션 조작 정확성 문제로 집계했다. 저장 형식·파일 권한 전체, 의존성 취약점, 미래 WebView 권한은 이번 판정에 포함되지 않는다. Audit 39의 SEC-F004는 P10 재검토 대상으로 남는다.

## 5. 미확인 사항과 최종 판정

- **A40-HW-01** · 101키 켬/끔, 103키 켬/끔 네 조합 모두 미확인이다. 실기에서 장치·터미널·NumLock 상태별로 숫자열과 패드, 8방향, 중앙 5의 실제 전달 코드, 직업·페이지·방향 질문, 길게 누르기와 재입력의 턴·좌표를 기록한다. ConPTY와 합성 KeyEvent는 실기 증거에서 제외한다.
- **정책 확인** · t를 눌렀다 뗀 뒤 100/450ms에 e를 누르면 항목 선택이 무시되어 뒤의 PgUp이 목록 페이지로 처리됐다. 500/650ms에서는 북동 던지기가 됐다. 기존 전환 보호 방식과 일치하므로 별도 신규 결함으로 세지 않았다. [행동표](../V04_BEHAVIOR.md) 18행에 따라 서로 다른 빠른 입력을 허용할 범위는 반복 처리와 구분해 정한다.
- 관점 간 판정 충돌 및 신규 수용 위험은 없다. **V04-P1은 HOLD**다. A40-IMP-01 시정과 재감사, 실기 네 조합 증거가 필요하다. A40-DBG-01은 P0 검사 보완으로 추적한다. P2 통합 승인, 전체 v0.4.0 및 게시 승인은 부여하지 않는다.

## 6. Coder Handoff

~~~text
docs/audit/audit_report_40.md의 A40-IMP-01과 A40-DBG-01을 현행 문서와 코드에 대조하고 먼저 실패 회귀를 확보하세요. 계약 변경이 필요하면 문서부터 갱신하세요. 직업·방향 선택 반복과 정상 이동 반복을 구분하고 P0 판정 변이 검사를 보완한 뒤 결과를 기록하세요. A40-HW-01은 실제 장비 검증 전까지 HOLD로 유지하세요.
~~~
