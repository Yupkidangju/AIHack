# Audit 40 시정 기록 · V04-P1

2026-12-12 22:52 KST · [감사 원문](audit_report_40.md) · [입력 계약](../../designs.md) · [P0/P1 기준](../V04_BASELINE.md) · [감사 계획](../../audit_roadmap.md)

시작 시 main 8a7467b 위 미커밋 작업본의 24개 파일이 감사 inputs.csv와 일치했다. 원본 감사와 증거를 유지하고 신규 로그는 target/v04/P1/a40-fix에 분리한다.

1. A40-IMP-01 우선. dispatcher와 실제 처리기를 통한 직업 1·5, 던지기 방향, Tab, 합성 Release, idle 전후와 정상 연속 이동·대기 회귀를 먼저 실패시킨다. 입력 출처와 짧은 전환 보호를 분리하고 실제 ConPTY로 Tab 경로를 확인한다.
2. A40-DBG-01. 현행 판정의 Audit 32 전역 적용, Audit 39 전 버전 적용, 잘못된 SHA의 조건부 통과를 각각 실패시키고 버전·SHA가 맞는 역사 인용은 유지한다. 별도 복사본에서 변이가 의도한 검사만 실패시키는지 확인한다.
3. 기존 P1·빌드·문서·배포 회귀 및 정적 검사를 재실행한다. A40-HW-01은 101/103키 × NumLock 켬/끔 실기 전까지 HOLD다. P2와 제품 배포는 범위 밖이다.

## A40-IMP-01 · 시정 후 독립 재감사 대기

[이벤트 필터](../../apps/aihack-tui/src/tui/mod.rs)의 기존 차단 키는 idle과 포커스 이동으로 사라졌다. 이전에는 현재 후보가 반복 가능한지만 검사했다. [실패 회귀](../../apps/aihack-tui/tests/ma2_play.rs)를 먼저 추가해 80×24, seed 42, 가상 idle 50ms 간격에서 기존 제품의 실패 3건과 정상 연속 입력 대조군 성공을 확인했다. red-input.log에 남겼다.

Playing에서 실제로 받은 이동·대기 Press의 키를 별도로 추적한다. idle이 지나도 시작 Press가 없는 명시적 Repeat는 턴을 쓸 수 없다. 선택·확정은 이전 반복 연속성을 끊는다. 포커스 이동은 선택 키 보호를 없애지 않는다. Release는 이동 반복만 끝내며 전환 보호를 해제하지 않는다. 엔진·저장 형식은 유지했다.

|경계|시정 전|시정 후|
|---|---|---|
|직업 1 → 650ms Repeat|남서 1턴 d5766cc32111f1f1|즉시·450·650ms 모두 0턴 f2f7005998fdb0bd|
|직업 5 → Repeat|감사에서 650ms에 대기 1턴|세 시점 모두 0턴. 650ms 후 새 5 Press와 Repeat는 2턴|
|직업 1 → Tab → 같은 키|전환 직후 이동. 합성 Release 삽입도 재현|Tab은 FocusNext, 직후 Press·Repeat 무시. Release 없는 인접 검사도 0턴|
|t → e → Right → 650ms Repeat|던지기 뒤 Move(East) 발생|1턴 1671084a7d8e3c29 유지. 문자 l도 유지. 새 Right Press는 2턴 da071c0d7b528daa|
|Playing Right Press → Repeat|정상|동쪽 2턴 b318d3cda4358628 유지|

감사 원본의 probe.rs·adjacent.rs·tab.rs를 별도 실행 경로에 복사해 사용했다. run.ps1 복사본에서 빌드 위치만 CARGO_TARGET_DIR로 연결했다. probe.log에서 이동·던지기 8방향과 강제 주문 방향, adjacent.log에서 포커스와 연속 이동을 확인했다. tab.log의 실제 ConPTY는 COMMANDS 수신 80ms 뒤 1 또는 Tab+1 바이트를 보냈다. 둘 다 저장 복구 후 (8,4), 0턴 f2f7005998fdb0bd였다. 사용한 debug EXE SHA-256은 5FE921C967AF7DB8B58F4B7E9CB1B6AB87A8602EA02346BB0B48C79DF4A7778D다.

Press 전용 환경에서는 500ms 조용한 구간과 idle 2회 이후 같은 키의 Press가 새 입력인지 지연된 자동 반복인지 판별할 수 없다. 서로 다른 비반복 입력 t → e의 기존 간격 정책도 유지됐다. 100/450ms에 항목 선택은 차단됐고 500/650ms에 선택됐다.

## A40-DBG-01 · 시정 후 독립 재감사 대기

[검사](../../tests/r8_documentation.rs)의 기존 주어·판정어 조합은 현재 기준 선언과 단독 SHA 판정을 놓쳤다. red-doc.log에서 세 선언이 모두 허용되어 신규 검사가 실패했다. 현행 절에서 전역 권위 선언을 거절하고 별도 조건부 통과 인용은 Audit 39·v0.3.0·8e3e7eb 태그 SHA·Windows 범위가 맞아야 허용한다. R8/R9의 Audit 32 역사 인용도 정상 대조했다. 이 검사는 구조와 문구 회귀용이며 임의 자연어의 모든 표현을 판별하지 않는다.

감사의 full-doc.ps1 복사본으로 격리한 README에 한 번에 한 문장씩 추가했다. 원본 14/14 성공. 다음 변이는 각각 v04_scopes_evidence_and_rejects_stale_claims 하나만 실패했다(13 성공, 1 실패).

- full-stale_32.log — 현재 감사 기준은 Audit 32입니다.
- full-global_39.log — Audit 39 is the current baseline for all versions.
- full-wrong_commit.log — 8a7467b Windows CONDITIONAL PASS

기존 bad_header·new_pass·head_pass도 판정 검사 하나만 실패했고 bad_link는 상대 링크 검사에서만 실패했다.

## 재현 명령과 증거

루트에서 아래 명령을 사용한다. 복제한 감사 스크립트는 기존 로그를 덮어쓰므로 재감사 때 새 실행 폴더에 복사한다. 원본 감사의 실행 폴더와 봉인 ZIP은 변경하지 않았다.

~~~powershell
$env:CARGO_TARGET_DIR = "$pwd/target/v04-p1"
cargo test --locked -p aihack-tui
cargo test --locked -p aihack --test ui_input_mapping --test r8_documentation --test audit35_remediation --test ma2_ui_selection --test ui_screens --test build_contract --test release_gate
cargo clippy --locked -p aihack-tui --all-targets -- -D warnings
cargo fmt --all -- --check
git diff --check
~~~

green-input.log 46건, green-root.log 64건 성공. 실패·무시 0건. TUI Clippy·포맷·diff 검사 성공. 기록 시각 2026-12-12 22:57 KST. 전체 workspace·Linux·배포는 미검증이다.

## A40-HW-01 · HOLD

101키 켬/끔과 103키 켬/끔 모두 미확인이다. 실기별 장치·터미널·NumLock, 숫자열과 패드·중앙 5의 전달 코드, 8방향·직업·페이지·방향 질문, 길게 누르기와 재입력의 턴·좌표를 기록해야 한다. ConPTY와 합성 이벤트는 제외한다. V04-P1 전체는 독립 재감사와 실기 증거 확보 전까지 HOLD다.
