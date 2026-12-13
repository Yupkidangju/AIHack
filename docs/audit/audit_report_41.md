# AIHack Audit 41 · V04-P1 재감사

2026-12-12 23:05 KST · **P1 PASS · P2 진입 가능** · v0.4.0 전체 및 게시 판정은 유지

[감사 40](audit_report_40.md)의 추가 턴과 문서 오판 세 사례 모두 시정됐다. [시정 기록](audit_report_40_remediation.md)을 독립 대조하고 새로 확인한 Minor 두 건을 후속 작업으로 이관했다. 현재 범위에 미해결 Critical·Major는 없다.

|기존 ID · Re-audit #1|결과|근거|
|---|---|---|
|A40-IMP-01 · Major|Verified · 종결|직업 및 방향 확정 후 Repeat 차단, Tab 삽입 후에도 0턴, 새 이동·대기 반복 성공|
|A40-DBG-01 · Minor|Verified · 원 재현 3건 종결|격리한 README에 각 문장을 넣으면 의도한 검사 한 건만 실패|
|A40-HW-01|Deferred · 미실시, 비차단|사용자가 이번 재감사에서 101/103키 × NumLock 켬·끔 실기를 추후 진행하도록 지정|

**판정 기준 변경** · [감사 계획](../../audit_roadmap.md) P1 행에 사용자 결정을 반영했다. [구현 로드맵](../../IMPLEMENTATION_ROADMAP.md) 3·8·32행 및 [P0/P1 기록](../V04_BASELINE.md) 11행의 재감사 대기·실기 HOLD는 이번 판단 이전의 상태다. P1 종료와 P2 진입에는 이번 결정이 우선한다. 실기 때 장치·터미널별 전달 키, 중앙 5, 방향·직업·목록, 길게 누르기와 재입력을 기록한다. 실물 결과를 ConPTY로 대체하지 않았다.

## 1. 범위와 방법

Windows 11 x64, Rust/Cargo 1.94.1. 대상은 `main`의 `8a7467b96a23288612d7a552e16cad0561d5e57a` 위 미커밋 작업본이다. 감사 시작 시 변경·미추적 파일 26개의 SHA-256을 기록했다. 감사 40의 24개 중 달라진 파일은 `apps/aihack-tui/src/tui/mod.rs`, `apps/aihack-tui/tests/ma2_play.rs`, `tests/r8_documentation.rs`, `designs.md`, `CHANGELOG.md`, `IMPLEMENTATION_ROADMAP.md`, `docs/V04_BASELINE.md`다.

[감사 표준](../../AI_AUDIT_DOC_STANDARD.md) §16에 따라 [입력 설계](../../designs.md) 20~22행과 [행동표](../V04_BEHAVIOR.md) 18행을 해당 코드와 대조했다. 기존 증거 ZIP의 해시를 확인하고 새 폴더에서 재생했다. Cargo는 기존 빌드 캐시를 활용했고 별도 입력 검사는 현행 TUI 소스를 rustc로 다시 컴파일했다. 전체 workspace, Linux, P2 이후 기능, 배포·게시 및 물리 입력은 제외했다.

## 2. Pass 1 · 전환과 반복 입력

[이벤트 필터](../../apps/aihack-tui/src/tui/mod.rs) 1205~1285행은 짧은 전환 보호와 Playing에서 시작한 입력을 별도 관리한다. 825행 이후 처리기는 키보드 밖에서 들어온 모달 명령에도 반복을 종료한다. [회귀 검사](../../apps/aihack-tui/tests/ma2_play.rs)와 별도로 seed 42, 80×24에서 후보와 처리 후 revision을 비교했다.

|재현|결과|
|---|---|
|Enter → 1 또는 5 → 0·450·650ms Repeat|각각 0턴 유지. 650ms 해시 `f2f7005998fdb0bd`, `4af3ea61837e1ecb`|
|직업 1 → 합성 Release → Tab 또는 BackTab → 즉시 Press 또는 Repeat|포커스만 이동하고 0턴 유지. Release가 없는 Tab 대조도 성공|
|실제 Windows ConPTY, COMMANDS 수신 80ms 뒤 1 또는 Tab+1 → 저장·복구|둘 다 (8,4), 0턴 `f2f7005998fdb0bd`. 감사 40의 Tab+1은 1턴이었다|
|구형 t → e → Right 또는 l → 650ms Repeat|던지기 1턴 `1671084a7d8e3c29` 유지. 별도 Right Press는 2턴|
|새 Right Press → Repeat, 5와 점 대기, Release 후 Repeat|동쪽 2턴 `b318d3cda4358628`. 대기 1턴 해시 일치. Release 뒤 반복 차단 및 재입력 성공|
|8방향 이동·던지기 × 문자·숫자·탐색 키, 강제 구성 Mage 주문|방향별 후보·revision·최근 이벤트 일치. ForceBolt 방향 질문에서 5 무시, PgDn 남동 시전|

**입력 해석의 한계** · 직업 1 직후 다른 정상 행동 5를 먼저 받으면 이후 1 Repeat는 무시하지만 1 Press는 새 이동으로 받는다. ConPTY에서 80ms 뒤 `5`는 1턴, `51`은 2턴이었다. 기존 빌드도 두 Press를 수용했다. 다른 정상 행동이 개입한 두 Press는 독립 입력으로 해석했다. Press 전용 단말에서 반복 의도는 판별할 수 없다. 500ms 보호가 다른 행동 이후에도 무조건 유지된다고 해석하지 않는다.

### A41-IMP-01 · Minor · Known Issue · P4 입력 점검으로 이관

Playing에서 Right Press → Tab 또는 BackTab Press → Right Repeat를 Release 없이 전달했다. 수정 전에는 동쪽 2턴, 현재는 1턴에 멈춘다. [mod.rs](../../apps/aihack-tui/src/tui/mod.rs) 1230~1259행에서 기존 전환 차단이 없을 때 포커스 후보가 `playing_press`를 지운다. 선택 후 추가 턴과 달리 이미 시작한 이동이 중단된다. 키를 다시 누르면 진행 가능하다.

입력 설계상 포커스만 바뀌도록 하려면 정상 이동의 시작 키를 보존하고 선택 키 차단도 유지한다. 의도한 정지라면 계약에 명시한다. P4 담당은 `oldfocus.log`와 `neighbor.log`의 위 두 경로 및 직업 1 → Tab → 1 차단을 함께 확인한다.

## 3. Pass 2 · 회귀 검사와 문서 판정

격리 복사본의 원본과 올바른 전체 SHA 역사 인용은 각각 14/14 성공했다. 감사 40의 현재 기준 Audit 32, 모든 버전에 Audit 39 적용, 잘못된 SHA의 조건부 통과 선언은 각각 13/14로 `v04_scopes_evidence_and_rejects_stale_claims`만 실패했다. 잘못된 플랫폼과 마지막 자리만 다른 전체 SHA도 거부했다. 깨진 링크는 상대 링크 검사에서만 실패했다.

### A41-DBG-01 · Minor · Known Issue · P0 문서 검사 유지보수로 이관

[검사](../../tests/r8_documentation.rs) 23~82행의 부분 문자열 비교에서 아래 오판이 발생한다. 현행 문서 자체에 해당 허위 선언은 없다.

- 올바른 역사 인용에서 `Audit 39`만 `Audit 390`으로, 또는 `v0.3.0`만 `v0.3.0-rc.1`로 바꾸면 각각 14/14 성공한다. 두 값은 허용된 기록과 다르다.
- 현행 상태를 그대로 적은 별도 한 줄 `v0.4.0 UNVERIFIED`는 `verified`가 포함돼 13/14로 실패한다.

문서 검사 담당은 감사 번호·버전·판정어를 완전한 값 단위로 비교하고 위 세 사례와 기존 양성·음성 대조군을 함께 재검증한다. 증거는 `full-other_audit.log`, `full-other_version.log`, `full-neutral.log`다.

## 4. Pass 3 · 영향과 판정

제품 변경은 TUI 입력의 일시적 상태와 필터에 한정된다. 신규 저장 필드·외부 통신·권한 변경은 없었다. 확인한 저장·재로드 경로에서 의도하지 않은 추가 턴은 재발하지 않았다. 관점 간 충돌은 없다. 두 Minor는 담당과 재확인 시점을 지정한 비차단 과제다. P1 범위의 PASS이며 전체 제품·공개 배포 승인으로 확대하지 않는다.

## 5. 증거 및 재현

TUI 46건, 루트 64건으로 **110건 성공, 실패·무시 0건**이다. Clippy·fmt·diff도 성공했다.

~~~powershell
$env:CARGO_TARGET_DIR = "$pwd/target/v04-p1"
cargo test --locked -p aihack-tui
cargo test --locked -p aihack --test ui_input_mapping --test r8_documentation --test audit35_remediation --test ma2_ui_selection --test ui_screens --test build_contract --test release_gate
cargo clippy --locked -p aihack-tui --all-targets -- -D warnings
cargo fmt --all -- --check
git diff --check
~~~

- 원시 로그와 스크립트는 `target/v04/P1/audit41-20261212/`에 있다. 실제 ConPTY debug EXE SHA-256은 `5FE921C967AF7DB8B58F4B7E9CB1B6AB87A8602EA02346BB0B48C79DF4A7778D`다.
- 로컬 보존본 `.antigravity/archive/20261212-8a7467b96a23-V04-Audit41/evidence.zip`의 44개 파일 해시를 대조했다. ZIP SHA-256은 `5C53A750D762B786B169A8F9809E6FD49A09229C584AD22EB76E250E8A6F6A2B`다.
- 새 폴더에 풀고 프로젝트 루트에서 `check.ps1`에 각각 `probe`, `adjacent`, `compare`, `tab`, `neighbor`, `mixed`를 전달한다. `before.ps1 oldfocus`는 감사 40 당시의 별도 빌드 캐시를 사용한다. `doc41.ps1`은 격리 문서 변이 검사다. 감사 이후 새 문서 링크가 추가된 경우 해당 파일도 복사 목록에 포함한다.

## 6. Coder Handoff

~~~text
docs/audit/audit_report_41.md를 현행 문서·코드와 대조하세요. P1 재감사 통과와 A40-HW-01 실기 후속 이관을 구현 로드맵·현황에 반영하고 과거 기록은 보존하세요. A41-IMP-01은 P4 입력 점검, A41-DBG-01은 문서 검사 보완 때 함께 검증하세요. 두 건은 P2 진입을 차단하지 않습니다.
~~~
