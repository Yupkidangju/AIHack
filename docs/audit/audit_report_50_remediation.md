# Audit 50 시정 기록 · V04-P6

2026-12-13 KST · Windows x64 · main 8a7467b 위 미커밋 개발판 · [감사 50](audit_report_50.md) · [진행 검증](../V04_P6_PROGRESS.md) · [공급원](../V04_P6_CATALOG.md)

## 판정 범위

- A50-DBG-01은 [공통 캠페인 생성기](../../crates/aihack-runtime/src/bootstrap.rs)에서 시정했다. 독립 재감사 전 P6 HOLD, P7 미착수다.
- A50-IMP-01의 감사 판정은 Verified다. 기존 키 파일 네 개를 그대로 재생했다.
- A50-CAT-01은 23종과 DemiLich의 자연 공급 **미확인**으로 따로 추적한다. 이번 변경에서 등장 확률, 공급원과 난이도를 조정하지 않았다. 실물 키보드는 후속 비차단, A44-DBG-01은 P9, A41-DBG-01은 P0 유지보수로 남긴다.

## 원인과 산술 계약

Classic·Headless 모두 u64 시드를 받는다. 0부터 시작하는 직업 순번 i에 대해 생성기는 기존 usize 폭에서 seed + 5i를 순환시킨다. 분기 슬롯 j는 0~12이며 마법서 인덱스 두 개에는 2j와 2j+1, 완드에는 j를 추가한다. 기존 일반 덧셈은 마지막 슬롯에서 최대 25를 더하며 debug의 범위 검사를 통과하지 못했다. 직업별 최초 실패 값은 Windows x64에서 u64::MAX − 24 − 5i다.

세 덧셈에 wrapping_add를 적용하고 그 결과를 각각 28, 28, 17로 나눈 나머지를 쓴다. 먼저 나머지를 구하면 상한을 넘을 때 기존 release 결과와 달라진다. 예를 들어 기사 최초 실패 시드의 마지막 슬롯에서 두 번째 책은 ForceBolt(인덱스 0)다. 시드·저장 스키마·분기 순서·아이템 표·RNG는 유지했다. 기존 플랫폼의 usize 폭을 그대로 사용하며 32비트와 64비트 간 동일 배치는 판정하지 않았다.

## 회귀 및 프로필 비교

- 수정 전 감사 seedcase.rs 복사본에서 Classic 13직업의 경계 직전 13건은 Playing, 경계 13건은 overflow였다. 신규 [회귀](../../crates/aihack-runtime/src/bootstrap/seed_tests.rs)도 두 번째 책 계산에서 실패했다. 테스트 모듈 선언 추가로 오류 위치는 1243행에서 1246행으로 이동했다.
- 신규 검사는 각 직업의 L = u64::MAX − 5i에서 L−25, L−24, L−23, L−11, L, u64::MAX를 검사한다. 기사의 중복을 뺀 77건과 정상 42·7·1234·0의 52건으로 총 129건이다. u128로 독립 합산한 뒤 usize 폭으로 자르는 기대값과 실제 생성된 13개 층의 책 두 권·완드를 대조한다. 초기 JSON 왕복과 관측·revision, 복원 후 대기 결과·해시·RNG를 확인한다.
- 동일 작업본의 수정 전 release와 수정 후 debug·release 간 129개 행의 직업·시드·초기 해시·대기 후 해시·배치 내용이 일치했다. 근거는 old-release.log, debug.log, release.log와 compare.csv다. 배포 태그를 재빌드한 결과는 아니다.

|기사 시드|초기 해시|대기 1턴|Headless survival-v1 1턴|기존 저장 복귀 2턴|
|---|---|---|---|---|
|42|f2f7005998fdb0bd|db0706a9b0932747|f0b2bab64b3ea311|3cc59f94088b0af3|
|18446744073709551590|dab961efacf3474f|a0b5d20cad56b527|6340a750a81df6b8|672321df4aa5b6a1|
|18446744073709551591|4283514fe9214426|26d68ba150716c9b|cbfc165e4bf5fd06|f92b7e8426a8a9d1|
|18446744073709551615|ece26e92260d9f3e|742b082e1be300b6|9463ef6fb7991011|6173dc5b7889d922|

대기와 survival-v1은 서로 다른 입력이다. 각 열에서 프로필 간 동일성을 비교했다.

## 실제 입력과 복귀

- Classic 80×24 ConPTY에서 표의 마지막 세 시드로 Enter → 1 → COMMANDS → Q → y를 검사했다. 수정 전 debug는 직전만 성공, 경계·최대는 종료 101이었다. Headless 1턴도 같은 경계에서 종료 101이었다.
- 수정 후 13직업 Classic 키 입력은 경계 양쪽 모두 성공했다. 감사 도구의 고정 rlib 경로는 캐시별로 다르다. 현재 빌드의 라이브러리를 연결한 current.ps1의 seedcase-current.log와 resume-current.log를 판정에 사용한다. 이전 라이브러리를 가리킨 resume-fixed.log와 고정 경로의 추가 seedcase 실행은 수정 후 근거에서 제외한다.
- 감사 50의 기존 2,134턴 V4 저장 복사본으로 새 앱에서 L → O → Esc 후 5541e02933e07277 유지, Od 후 2,135턴·15,470점·8eb83194ee9e2b69로 승천했다. 새 캠페인 고정 키 본선의 승천도 동일했다. 사망은 692턴·214점·b5f96ddfe3d3e8e8이다. 52개 생성 표본의 몬스터 95행·아이템 130행·주문 28행과 P5 대장 출력 130행도 이전 기록과 일치했다.
- 수정 후 Classic은 debug·release 모두 세 상한 시드에서 COMMANDS에 진입하고 정상 종료했다. start-green.log와 start-release.log는 현재 실행파일을 대상으로 한 ConPTY 결과다. Headless도 두 프로필에서 표의 네 시드가 모두 종료 0이었다. 수정 전 release로 생성한 1턴 저장을 두 프로필에서 읽어 진행했으며 새로 시작한 각 프로필의 1턴 및 복원 후 2턴 저장이 기존 release의 해당 턴과 각각 바이트 단위로 일치했다.
- regression.log에서 P5·P6·감사 37·save_load·save_validation 합계 47건을 통과했다. 검사 1건 안의 129개 조합이나 debug·release 중복 실행은 이 합계에 더하지 않았다.

- 최종 확인에서 A42 구형 V1 표시·클릭·재로드 1건과 문서 검사 14건이 추가로 통과했다. runtime 전체 타깃 Clippy, 전체 형식과 diff 공백 검사를 통과했다. Git에서 bootstrap.rs·npc.rs의 LF 변환 예고를 출력했다. 기존 파일의 줄바꿈 형식을 유지했다.
- 보조 도구의 최초 고정 경로 실행은 라이브러리 재빌드로 인한 링크 불일치가 있어 제외했다. current.ps1은 새 통합 검사 빌드의 runtime·TUI·crossterm·ratatui 조합을 사용했다. ConPTY 시작 검사는 프로필별 EXE를 별도 실행했다.

## 재현과 증거 위치

루트 PowerShell에서 다음 명령을 실행한다. 이전 실패는 보존한 red.log와 seedcase-red.log, start-red.log, before-debug 폴더에서 확인한다. 수정 전 실행파일은 당시 작업본으로 빌드한 것이다.

~~~powershell
$env:CARGO_TARGET_DIR = "$pwd/target/v04-p1"
cargo test --locked -p aihack-runtime --lib branch_seed_boundaries -- --nocapture --test-threads=1
cargo test --locked --release -p aihack-runtime --lib branch_seed_boundaries -- --nocapture --test-threads=1
cargo build --locked -p aihack-tui -p aihack-headless --bins
cargo build --locked --release -p aihack-tui -p aihack-headless --bins
cargo test --locked -p aihack --test v04_p6 --test v04_p6_catalog --test v04_p5 --test audit37_remediation --test save_load --test save_validation -- --nocapture
cargo test --locked -p aihack-tui --test ma2_play a42_v1
cargo test --locked -p aihack --test r8_documentation
cargo clippy --locked -p aihack-runtime --all-targets -- -D warnings
cargo fmt --all -- --check
git diff --check
~~~

감사 원본은 target/v04/P6/audit50과 .antigravity/archive/20261213-8a7467b96a23-V04-Audit50에 있다. 작업 전 입력 91개가 일치했다. 원본 ZIP의 38개 항목과 네 .keys 파일을 다시 대조했다. 새 증거는 target/v04/P6/fix50 및 .antigravity/archive/20261213-8a7467b96a23-V04-Audit50-fix/evidence.zip에 보존한다. 저장별 SHA-256과 프로필 간 비교는 verify.py와 verify.log를 참고한다. 실행 보조 스크립트는 당시 Windows 빌드 경로 및 로컬 rlib에 의존한다. 전체 워크스페이스·Linux·실물 키보드·Desktop·배포는 이번 판정 범위 밖이다.
