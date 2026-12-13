# AIHack Audit 51 · V04-P6 재감사

2026-12-13 14:04 KST · Windows x64 · Rust/Cargo 1.94.1 · **P6 PASS · P7 통합 진입 가능**

[감사 50](audit_report_50.md)의 시드 상한 오류를 종결한다. 기존 실패 입력이 두 빌드에서 정상 시작됐고, 수정 전 릴리스의 아이템 배치와 저장 복구 결과도 유지됐다. 이번 통과 범위는 P6의 진행 및 생성 안정성이다.

|기존 ID · Re-audit #1|판정|근거|
|---|---|---|
|A50-DBG-01 · Major|Verified · 종결|13직업의 경계 양쪽 26건에서 panic 0건. Classic과 Headless의 debug·release 실행 정상|
|A50-IMP-01|Verified 유지|고정 키 재생 74행 일치. 이전 2,134턴 저장에서 취소 후 재봉헌, 승천 및 새 게임 복귀 성공|
|A50-CAT-01|별도 HOLD 유지|[공급원 대장](../V04_P6_CATALOG.md)의 아이템 23종과 DemiLich 자연 공급은 여전히 미확인|

## 1. 범위와 방법

`main`의 `8a7467b96a23288612d7a552e16cad0561d5e57a` 위 미커밋 작업본이다. 시작 시 변경·미추적 95개 파일을 해시로 고정했다. [감사 표준](../../AI_AUDIT_DOC_STANDARD.md) §16, [감사 계획](../../audit_roadmap.md) 17행, [진행 기록](../V04_P6_PROGRESS.md), [시정 기록](audit_report_50_remediation.md), [신규 회귀](../../crates/aihack-runtime/src/bootstrap/seed_tests.rs)와 생성기 변경을 대조했다.

감사 50의 보존 ZIP 해시와 입력 파일 네 개의 일치를 확인했다. 수정 전 release 로그 1개와 저장 8개는 시정 보존 ZIP과 해시 대조했다. 이 기준은 수정 직전의 로컬 개발판이다. 공개 배포 태그를 별도로 재빌드하지 않았다.

## 2. Pass 1 · 승천·사망과 저장 호환

- [고정 입력 검사](../../tests/v04_p6.rs)를 새 게임부터 실행했다. seed 42 기사 승천은 2,135턴·15,470점·`8eb83194ee9e2b69`, 사망은 692턴·214점·`b5f96ddfe3d3e8e8`이었다. 본선과 갈림길의 진행 행 74개를 감사 50 출력과 대조해 모두 일치했다.
- 감사 50의 2,134턴 V4 저장을 복사해 새 Classic 앱에서 L → O → Esc로 취소했다. 관측과 해시 `5541e02933e07277`이 유지됐다. 이어서 Od로 같은 승천 결과를 얻었고 N을 눌러 seed 43의 타이틀로 돌아왔다. 원본과 복사본의 저장 바이트가 유지됐다.
- 52개 생성 표본에서 몬스터 95행·주문 28행·아이템 130행이 이전과 같았다. 기존 공급 미확인 항목의 자연 획득 여부는 이 비교로 확정할 수 없다. [감사 계획](../../audit_roadmap.md)에 따라 별도 추적한다.

## 3. Pass 2 · A50-DBG-01

[bootstrap.rs](../../crates/aihack-runtime/src/bootstrap.rs) 1242~1250행은 직업 오프셋과 마법서·완드 위치를 usize 폭에서 순환시킨 다음 표 길이로 나눈다. 슬롯은 0~12이므로 두 번째 책까지의 추가 오프셋은 최대 25다.

|대조|관측 결과|
|---|---|
|Classic 키 이벤트|직업 순번 i별 첫 실패 시드 `u64::MAX - 24 - 5*i`와 그 직전 값에서 26/26 모두 선택한 직업으로 Playing 진입. 감사 50에서는 13건 panic|
|실제 Classic 80×24 ConPTY|기사 시드 18446744073709551590·18446744073709551591·18446744073709551615로 Enter → 1 → COMMANDS → Q → y. debug·release 총 6건 모두 종료 0|
|Headless 실제 실행|위 세 시드와 42에서 두 빌드 모두 1턴 저장이 수정 전 release와 바이트 일치. 수정 전 1턴 저장을 읽고 진행한 2턴 저장도 일치. Scout 및 Archeologist의 추가 경계 3개에서도 프로필 간 저장 일치|
|독립 산술 대조|직업·시드 조합 129개(상한 77·일반 52), 13개 층씩 1,677세트의 책 두 권과 완드, 초기 및 대기 후 해시가 수정 전 release·수정 후 debug·release에서 일치|

Python 정수로 합산 후 64비트에서 순환한 기대값을 생성 결과와 대조했다. 순환을 생략하고 곧바로 표 길이로 나눈 음성 대조는 129개 중 64개 조합에서 차이가 났다. 첫 Headless 비교는 실행 디렉터리 전환으로 상대 로그 경로가 잘못돼 제외했다. 새 폴더와 절대 로그 경로로 전체 비교를 다시 완료했다.

## 4. Pass 3 · 경계와 제한

확인한 u64 상한 입력에서 비정상 종료는 재발하지 않았다. 신규 외부 연결·저장 형식 변화·입력 원본 변경은 없었다. 추가 차단 결함과 관점 간 충돌은 없다. 전체 workspace, Linux, 32비트와 64비트의 배치 동등성, Desktop, 실제 배포는 제외했다. 실물 키보드는 사용자 지정 후속 비차단이다. A44-DBG-01은 P9, A41-DBG-01은 P0 유지보수로 유지한다.

## 5. 실행과 증거

**고유 자동 검사 63건 성공, 실패·무시 0건**이다. 루트 61건과 구형 V1 회귀 1건, 두 프로필에서 실행한 시드 회귀 1건이다. 프로필 중복과 내부 129개 조합은 별도 합산하지 않았다. 두 제품 빌드, runtime Clippy, fmt, diff 검사도 성공했다. Git은 bootstrap.rs와 npc.rs의 LF 변환을 예고했다.

~~~powershell
$env:CARGO_TARGET_DIR = "$pwd/target/v04-p1"
cargo build --locked -p aihack-tui -p aihack-headless --bins
cargo build --locked --release -p aihack-tui -p aihack-headless --bins
cargo test --locked -p aihack-runtime --lib branch_seed_boundaries -- --nocapture --test-threads=1
cargo test --locked --release -p aihack-runtime --lib branch_seed_boundaries -- --nocapture --test-threads=1
cargo test --locked -p aihack --test v04_p6 --test v04_p6_catalog --test v04_p5 --test audit37_remediation --test save_load --test save_validation --test r8_documentation --no-fail-fast -- --nocapture
cargo test --locked -p aihack-tui --test ma2_play a42_v1
cargo clippy --locked -p aihack-runtime --all-targets -- -D warnings
cargo fmt --all -- --check
git diff --check
~~~

원시 자료는 `target/v04/P6/audit51/`에 있다. 로컬 보존본 `.antigravity/archive/20261213-8a7467b96a23-V04-Audit51/evidence.zip`의 54개 항목을 해시 대조했다. ZIP SHA-256은 `D95C673C5AD223740F12C17E425A52435F361D6C385606257734C31BD2FF9A9F`이다. 실행 파일별 해시는 baseline.log에 있다.

별도 폴더에서 재현할 때는 감사 50의 run/quick-save.json을 last/quick-save.json으로 복사한다. 루트에서 복사본 check.ps1에 `seedcase debug`, `resume debug`, `pty debug`, `pty release`를 각각 전달한다. headless.ps1은 수정 전 저장, compare.py는 수정 전 release 로그와 새 debug.log·release.log를 사용한다. 로컬 rlib 경로와 버전을 대조한 뒤 실행한다.

## 6. Coder Handoff

~~~text
docs/audit/audit_report_51.md를 현행 문서·코드와 대조해 A50-DBG-01 종결과 P6 PASS를 구현 로드맵·현황에 반영하세요. P7 진입이 가능합니다. A50-CAT-01의 미확인 아이템 23종과 DemiLich는 별도 HOLD로 유지하고 기존 입력 경로와 저장 증거를 보존하세요.
~~~
