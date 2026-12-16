# AIHack 감사 91 · GP-1~14 통합 및 0.4.0 릴리즈 판정

2026-12-17 00:52 KST · Windows 11 Pro x64 26300 · Rust 1.94.1 · Node 24.22.1 · main `eec04391f8bb0f8bc621acfed170a744b46eb6be` 위의 작업본

**정식 릴리즈 NO-GO · 통합 게이트 HOLD.** 내부 플레이테스트는 가능하다. 현재 HEAD로 배포하면 GP 개선분이 빠진다. 작업본의 저장·레지스트리 회귀와 Clippy가 실패했고 새 후보 날짜는 고지 기간을 벗어난다. GP 단계별 PASS와 A50-CAT-01 종결은 유지한다.

## 1. 범위와 판정 기준

- 사용자 요청에 따라 [spec](../../spec.md), [1차 로드맵](../GAMEPLAY_REWORK_ROADMAP.md), [후속 로드맵](../GAMEPLAY_EXPANSION_ROADMAP.md), [감사 계획](../../audit_roadmap.md), [P10](../V04_P10_RELEASE.md), [최종 배포 범위](../V04_RELEASE_CANDIDATE.md), [기본 CI](../../.github/workflows/ci.yml), [Windows 제품 CI](../../.github/workflows/desktop.yml)를 적용했다. [감사 표준](../../AI_AUDIT_DOC_STANDARD.md) §3.1·7~9·18과 AGENTS.md §4·16을 따랐다.
- 감사 시작 시 수정 90개와 미추적 154개를 고정했다. [감사 90](audit_report_90.md)의 작업본과 차이는 해당 보고서 추가 1건이다. 이전 감사가 확인한 제품 코드의 적용 범위가 유지된다. 제품·테스트·설정·구현 문서는 수정하지 않았다. 감사용 대조 프로그램과 빌드 출력은 별도 위치에 두었다.
- 단일 독립 감사다. 아래 발견은 모두 Single-Model Finding이다. 같은 범위의 별도 감사 의견을 합산하지 않았다. 증거가 없는 공동 판정이나 외부 게시 승인은 부여하지 않는다.

## 2. 제외 범위와 증거 재사용

[감사 63](audit_report_63.md), [65](audit_report_65.md), [67](audit_report_67.md), [68](audit_report_68.md), [70](audit_report_70.md), [72](audit_report_72.md), [74](audit_report_74.md), [78](audit_report_78.md), [80](audit_report_80.md), [82](audit_report_82.md), [84](audit_report_84.md), [86](audit_report_86.md), [88](audit_report_88.md), [90](audit_report_90.md)의 증거 ZIP 14개를 각각 보고서 SHA-256과 대조하고 내부 CRC를 확인했다. 재사용 범위는 각 단계에서 통과한 기능·원 반례와 실창 증거다. 전 단계의 플레이 전체를 새로 수행했다고 집계하지 않는다.

- [GP-7 조사](../gameplay/GP-7_commands.csv) 129행과 [후속 범위](../gameplay/GP-8_14_scope.csv) 53행의 조사 ID·기능 ID 대응이 모두 일치했다. [A50 원장](../gameplay/A50_CAT_01.csv)의 24종은 자연 획득·조우, 통제 효과, 연동 각각 24/24 PASS다. 원작 모든 동작의 동일성을 의미하지 않는다.
- GP-14 시정 해시 345개 중 P9에서 재빌드한 시험기 `debug/examples/p9_classic.exe` 1개만 기존 목록과 달랐다. 제품 실행 파일 3개는 기존 해시와 일치했다. 명령 목록에 GP-14가 들어 있지 않은 [일반 실창 스위트](../../apps/aihack-desktop/package.json)와 별도로 [GP-14 시정 검증](../gameplay/GP-14.md) 및 감사 90 증거를 사용하고 미리보기 Desktop에서 시정 6건을 다시 실행했다.
- Windows 11 일반 환경이 주 대상이다. Linux는 기존 빌드 호환성까지다. 사용자 지시에 따라 101/103키 실물, NumLock·IME는 미검증 비차단 후속이다. 외부 게시, 커밋, 태그, 업로드, 시스템 WebView2 변경은 수행하지 않았다.

## 3. Pass 1 · 구현과 통합

### P9 세 실행 환경 교환 PASS

[공식 P9](../../scripts/check-p9.ps1)를 실행했다. 공통 그래프와 P7 분리, Rust 대조군 4건을 확인했다. [실제 교환](../../apps/aihack-desktop/tests/exchange.mjs)에서 Classic→Desktop→Classic과 역순 각 9지점의 저장을 대조했다. Headless 처음부터 재생과 8턴부터 재개가 9턴 결과에 일치했다. 손상·비공개·범위 위반 등을 포함한 6개 입력을 거부하고 파일을 보존했다. landing·terminal·v1·v3 정상 표본 4개는 두 UI에서 통과했다.

F3을 사용한 수동 시작 호환 경로다. 기본 생성 전체를 P9로 증명하지 않는다. 기본 장착·이름과 GP-14 상태는 각 단계 전용 증거를 함께 적용했다.

### A91-DOC-01 · Minor · 현행 단계 표시 불일치

[후속 로드맵](../GAMEPLAY_EXPANSION_ROADMAP.md#L3), [핸드오프](../CODER_HANDOFF_GAMEPLAY_REWORK.md#L7), [감사 계획](../../audit_roadmap.md#L7), [구현 요약](../../IMPLEMENTATION_SUMMARY.md#L19), [spec](../../spec.md#L1007)에 감사 89 HOLD 또는 재감사 대기가 남아 있다. 후속 53행에서 GP-9~11 22행과 GP-14 4행은 미판정, GP-14 3행은 HOLD다. GP-12·13 24행은 PASS다. 현재 상태와 각 행의 증거를 감사 80·82·84·90에 대조해 동기화한다. 개별 검증과 단계 판정을 구분한다. 과거 보고서와 GP-7 조사 당시 판정은 보존한다. 이 항목 단독으로 게임 기능을 차단하지 않는다.

## 4. Pass 2 · 품질과 릴리즈

### A91-DBG-01 · Major · CI 기본 환경에서 구매·기도 저장 회귀 실패

[구매](../../tests/audit60_remediation.rs#L572)와 [기도](../../tests/audit60_remediation.rs#L630)에서 JSON 복원 결과와 메모리 원본 전체를 비교한다. AIHACK_A60_DIR·AIHACK_A61_DIR 없이 시작하는 CI 기본 경로에서 양쪽 모두 실패했다. 직접 생성한 상태에 있던 [AttackProfile.name](../../crates/aihack-core/src/domain/combat.rs#L24)은 직렬화 대상에서 제외되고 복원 시 빈 문자열이 된다. 두 실패의 디버그 출력은 각각 해당 이름 5개만 제외하면 동일했다. 이전 감사에서 저장 표본을 지정한 경로와 입력이 다르다.

[GP-1의 비교 기준](../gameplay/GP-1.md#L56)을 참고해 별도 진단본에서 해당 두 비교를 JSON 바이트 및 공개 뷰 동등성으로 바꾸고 나머지 검사를 유지했다. 구매 1·2·3턴, 기도 57·58턴 모두 일치했다. 해당 표본에서 저장 손실은 관찰되지 않았다. 기본 생성과 이전 표본 양쪽을 유지하고 관측 가능한 게임 상태·후속 효과의 검출력을 보존한다. 이 문제 때문에 저장 포맷을 바꾸거나 비교 전체를 삭제할 근거는 없다.

### A91-DBG-02 · Major · 신규 캠페인과 구판 저장의 해시 혼용

[충돌 복구](../../apps/aihack-desktop/tests/audit54.mjs#L99)와 [빈 슬롯](../../apps/aihack-desktop/tests/audit55.mjs#L165)·[대체 슬롯](../../apps/aihack-desktop/tests/audit55.mjs#L195)이 새 수동 캠페인 1턴의 해시를 구판 local-turn1과 같다고 간주한다. 이 때문에 보호 동작을 확인하기 전에 실패한다.

|구분|바이트|SHA-256|
|---|---:|---|
|구판 local-turn1|1,950,170|`44394052fd1706ad7186d17c9e406530faa935ec97492e542c36c9e899649735`|
|신규 quick·alternate|1,950,391|`e70df759983df29e2efb33a0af68800bae2e78b19ff240cefda1e0c39924dc76`|

두 신규 슬롯 모두 유일한 JSON 차이는 [GP-13](../gameplay/GP-13.md#L38)의 journal이다. [캠페인 생성](../../crates/aihack-runtime/src/adapter/field/journal.rs#L370)에서 conduct.known이 true로 시작하고 meals·kills는 0이다. 구판의 과거 이력 미상과 구분된다. 기존 파일 해시와 외부 변경 검사를 보존하고 새 저장 결과만 별도 기준으로 고정한 대조 시험에서 conflict-reload 두 건, one-empty, empty-alternate가 모두 통과했다. one-empty의 최초 대조는 CDP 연결 기한을 초과해 별도 루프백으로 재확인했다. 원본 테스트 실패는 남아 있다. 해시 일괄 치환 대신 구판 불변성·신규 기록 의미·외부 변경 보호를 각각 검증한다.

[GP-9의 자동 획득 세 경로](../../apps/aihack-desktop/tests/gp9.mjs#L228)도 이전 단계의 저장 전체 해시에 고정되어 있다. [감사 80](audit_report_80.md#L42) 증거 ZIP의 4턴 저장과 현재 3개 저장의 JSON을 대조했다. 달라진 값은 journal 추가 및 [GP-14](../gameplay/GP-14.md)의 world.abilities 추가뿐이다. 구판 `00e24dcf…`에서 현행 `20f54a6c…`로 바뀌었다. 직접 입력·명령 목록·버튼 모두 4턴, RNG 4회, 가방에 해당 물품 1개, 발밑 0개로 일치했다. 사용자가 초점을 옮길 때 3턴에서 정지하는 검사도 통과했다.

**원본 7건 실패와 별도 대조 7건 성공을 분리한다.** 새로 패키징한 Desktop에서 새 저장의 두 해시와 감사용 모듈 경로만 구분한 사본으로 7건 모두 통과했다. 자동 획득 설정 복원과 중복 진행 방지까지 실행됐다. 관측값을 그대로 새 정답으로 승인하지 않는다. 현행 계약에서 독립 생성한 기대 저장, 구판 불변 해시, 세 경로 간 동등성, 후속 재개 검사를 함께 유지한다. 전체 해시는 의도된 형식 변경을 구별할 수 있도록 생성 정책을 명시한다.

### A91-DBG-03 · Major · 전체 대상 Clippy 실패

[GP-7 검사](../../tests/gp7.rs#L205)의 `&[two.clone()]`이 `clippy::cloned_ref_to_slice_refs`로 거부됐다. CI는 테스트도 경고를 오류로 처리한다. `std::slice::from_ref(&two)`처럼 복제 없이 빌린 한 원소 슬라이스를 사용하고 낡은 선택 거절 단언을 보존한다. 전체 대상으로 나머지 경고도 확인한다.

### A91-DBG-04 · Major · 내장 콘텐츠 레지스트리 계약 불일치

[레지스트리 검사](../../crates/aihack-content/tests/registry.rs#L11)는 기존 130개 아이템의 해시를 기대한다. [생성기](../../crates/aihack-content/build.rs#L14)와 [실행 시 로더](../../crates/aihack-content/src/schema.rs#L209)는 GP-11·14 정의도 읽는다. 공개 열거 결과를 별도 정렬 맵에 넣고 [정규화 규칙](../../crates/aihack-content/src/schema.rs#L919)에 따라 JSON과 FNV-1a를 독립 계산했다. 몬스터 95개와 레벨 정의 2개는 그대로 두었다.

|진단용 맵|아이템|계산한 해시|
|---|---:|---|
|현행 전체|133|`8204764a18a63214` · 실제 결과와 일치|
|[GP-14 추가분](../../crates/aihack-content/src/data/items_gp14.toml)만 제외|132|`9522d7d47d174a8e`|
|[GP-11 추가분](../../crates/aihack-content/src/data/items_gp11.toml)까지 제외|130|`ff431c962a7c5861` · 기존 기대값과 일치|

이 세 항목의 추가만으로 차이가 설명된다. 현행 목록과 신규 ID 3개의 반영을 검사하고 구판 호환 검증은 유지한다. 이 해시 차이만으로 저장·리플레이의 규칙 해시를 변경할 근거는 없다.

### A91-REL-01 · Major · 정식 후보에 GP 변경분 미포함

- `python -B scripts/check_candidate.py --commit (git rev-parse HEAD)`가 종료 코드 1로 깨끗한 체크아웃을 요구했다. [후보 검사](../../scripts/check_candidate.py#L76)와 [패키지 식별자](../../scripts/package_products.py#L70)의 정상 거절이다.
- 기존 로컬 산출물 `target/v04/P10/aihack-0.4.0-eec04391f8bb0f8b`의 source.zip에는 미추적 154개가 전부 없다. 예를 들어 Classic의 directory.rs·motion.rs, 공통 adapter/field/journal.rs와 tests/gp14.rs가 빠진다. 12월 14일 기존 커밋의 결과이므로 패키저가 해당 커밋의 파일을 잃어버린 사례로 분류하지 않는다.
- 최소한 구현·시험·필수 자료의 추적 여부를 확인하고 승인된 절차에 따라 새 커밋으로 고정해야 한다. 같은 SHA에서 Windows·Linux 품질 검사와 Windows 제품 CI, 로컬 실창·P9·제품 ZIP·소스·체크섬을 연결한 증거가 아직 없다. 다른 SHA에서 기록한 성공이나 미리보기 결과로 대체할 수 없다.

### A91-REL-02 · Major · 변경 고지 기간 만료

[수정 고지](../../MODIFICATIONS.md#L3)는 2026-12-14까지다. `python -B scripts/check_candidate.py --date 2026-12-17` 결과는 종료 코드 1, `Candidate outside modification period`였다. 17일은 검사일이고 새 후보의 커밋 날짜는 미확정이다. [미리보기](../../scripts/package_products.py#L72)는 14일을 고정 사용하므로 이 문제를 검출하지 못한다.

실제 변경 범위와 예정 후보일을 기준으로 Notice ID·기간·경로별 표, RELEASE-METADATA, 소유자 문서의 참조, 패키저·번들 검사기·R8·검사 기대값을 동기화한다. 날짜와 후보 SHA 검증은 유지한다. 기간 마지막 날 성공과 다음 날 거절을 모두 확인한다. 기존 승인 이력과 별개의 후보별 검토 내용은 [후보 기록](../V04_RELEASE_CANDIDATE.md)에 따라 남긴다.

## 5. Pass 3 · 저장 보호와 배포 무결성

- 저장 충돌 복구에서는 양 슬롯 각각에서 외부 2턴 파일의 SHA-256 `6cf123a8…`을 유지하고 새 세션에서 명시적으로 불러온 뒤 3턴 저장을 확인했다. P9의 잘못된 입력 거절, Desktop Rust의 출처·권한·요청 큐·복원 검사도 통과했다. 이 범위에서 새로운 보호 우회나 저장 손상을 확인하지 못했다.
- [R8](../../scripts/r8_checkpoint.sh)은 내부 R7 호출을 포함해 저장소 모드에서 PASS다. 저장소 치환 전 필드와 현행 고지 검사이며 미래 커밋 날짜의 승인을 뜻하지 않는다. 패키지 계약 8건, `cargo deny --offline check licenses bans sources`는 통과했다. cargo-audit 0.22.1이 2026-12-11 로컬 DB `9af89d8dc`의 1,641건을 이용해 루트 310개 및 Desktop 433개 의존성을 검사하고 각각 0으로 종료했다. 이후 권고와 법적 적합성을 보증하지 않는다.
- [미리보기 생성기](../../scripts/package_products.py)로 별도 빌드했다. `target/v04/P10/aihack-0.4.0-preview-WORKTREE-cd5ef53`의 세 ZIP은 외부 체크섬, CRC, 메타데이터와 제품별 내부 체크섬, 빌드 EXE 동일성을 확인했다. 소스 669개 항목에 고정한 변경 파일 244개가 모두 정확히 포함됐다. 식별자는 `WORKTREE-cd5ef530fa3503f9c3f7a6d2a535b06eb4c3beb0d6a15bd1f7c41699e588d8e2`다. 감사 보고서 생성 전의 입력이다.
- [단독 실행 검사](../../scripts/check_portable.py)에서 EXE만 분리해 별도 CWD, PATH=System32로 실행했다. Classic 1턴 저장 → Desktop 2턴 저장·재시작 → Classic 3턴 재저장을 확인했다. [WebView2 실패 시험](../../scripts/check_webview_failure.py)의 모의 누락·손상·설정 오류에서는 오프라인 안내, 종료 코드 1과 새 저장 미생성을 확인했다. 실제 런타임 제거·복구나 새 VM 시험은 포함하지 않는다.

|대상|기존 정식 형식 ZIP|이번 P9 실행 파일|별도 빌드 미리보기 ZIP|
|---|---|---|---|
|Classic|0eefd3d4…|519b8054…|a399a711…|
|Desktop|896c1c48…|ef9ac607…|a84b41a8…|
|Headless|제품 ZIP 대상 외|3ceab65c…|제품 ZIP 대상 외|

표는 EXE SHA-256 앞 8자리다. Classic 제품은 정적 CRT 빌드다. 빌드 간 해시 차이만으로 기능 차이를 추정하지 않았다. P9·일반 E2E와 미리보기 ZIP의 검증 대상을 섞어 동일 후보 통과로 집계하지 않는다.

## 6. 실행 결과와 재현

|검사|현재 결과|
|---|---|
|루트 및 Desktop fmt, Desktop Rust·Clippy, 프런트엔드 타입 검사 및 빌드|PASS · Rust 5건|
|루트 Clippy 전체 대상|FAIL · GP-7 1건, keep-going 재확인|
|워크스페이스 전체 대상|FAIL · 129개 실행 대상에서 887건 중 884 통과, 3 실패, 무시 0|
|일반 Desktop E2E|FAIL · 108건 중 101 통과, 7 실패, 건너뜀 0|
|P9 실제 교환, 별도 제품 ZIP 단독 실행|각각 PASS|
|새 Desktop의 GP-14 [시정 6건](../../apps/aihack-desktop/tests/gp14-audit89.mjs)|PASS · 표식 누락, Sit·Wait, 안장 3상태|
|별도 진단용 사본|Rust 2건·Desktop 7건 통과. 원본 점수에 합산하지 않음|
|공식 SHA 및 날짜 사전 검사|각각 종료 코드 1|

일반 E2E는 첫 실행 중 기본 프로필 경로에서 지연이 발생해 중단하고 [지원되는 격리 루프백](../../apps/aihack-desktop/tests/host.mjs#L93)으로 처음부터 다시 실행했다. 첫 실행의 a60-wand는 재실행에서 통과했다. 완료된 실행만 집계했다. Rust는 첫 실패 뒤 미실행 대상을 확인하기 위해 `--no-fail-fast`를 적용했다. 미리보기와 비교용 사본은 정식 회귀의 통과 근거로 사용하지 않았다. 전체 Rust 재실행은 RUST_TEST_THREADS=3, CARGO_BUILD_JOBS=3으로 제한했다.

```powershell
# 저장소 루트. 새 출력 위치와 이미 빌드한 세 release EXE 사용
$a = "$PWD/target/v04/integration/recheck-$([guid]::NewGuid())"
New-Item -ItemType Directory -Path "$a/gp13" | Out-Null
$env:GP13_CAPTURE = "$a/gp13"
$env:CARGO_TARGET_DIR = "$PWD/target/v04-p1"
$env:CARGO_PROFILE_TEST_DEBUG = "0"
$env:CARGO_PROFILE_TEST_INCREMENTAL = "false"
$opt = @("--config","profile.test.package.aihack-runtime.opt-level=1","--config","profile.test.package.aihack-core.opt-level=1")
# AIHACK_A60_DIR와 AIHACK_A61_DIR이 없는 셸에서 실행
cargo test --locked @opt --workspace --all-targets --no-fail-fast
cargo clippy --workspace --all-targets --locked --keep-going -j 2 -- -D warnings
./scripts/check-p9.ps1
$env:CARGO_TARGET_DIR = "$PWD/target/v04-desktop"
$env:AIHACK_TEST_CDP = 'loopback'
npm.cmd --prefix apps/aihack-desktop run test:e2e
python -B scripts/test_products.py
python -B scripts/check_candidate.py --date 2026-12-17
python -B scripts/check_candidate.py --commit (git rev-parse HEAD)
```

이번 미리보기는 `python -B scripts/package_products.py --preview --engine target/v04/integration/audit91/engine --desktop target/v04/integration/audit91/desktop`로 만들었다. 단독 재검사는 `python -B scripts/check_portable.py target/v04/P10/aihack-0.4.0-preview-WORKTREE-cd5ef53 --engine target/v04-p1`이다. 기존 출력은 보관하고 새 후보에는 해당 후보의 경로를 사용한다.

## 7. 충돌·수용 위험·미확정 사항

- 단계별 기능 PASS와 통합 HOLD는 판정 범위가 다르다. 독립 대조에서 동작이 정상인 경우에도 원본 필수 검사가 실패하면 배포 준비 완료로 판정하지 않는다. 과거 증거와 현행 출력의 차이를 숨기지 않는다.
- [날짜 회귀](../../tests/license_compliance.rs#L267)는 현재 HEAD의 12월 14일을 사용한다. 새 후보 사전 검사와 결과가 다른 이유다. 세 가지 ZIP의 버전 문자열만으로 내용 동일성을 판단하지 않는다.
- 승인된 비차단 범위는 실물 키보드 후속 등 기존 사용자 결정에 따른다. 새 기능 사양 결정을 요구할 증거는 발견하지 않았다. 새 후보 SHA·날짜, 해당 CI와 후보별 원문 검토 및 게시 승인은 미확정이다. 0.4.0은 프로젝트의 현행 표기다. 버전 변경과 배포 여부는 결정하지 않았다.

## 8. 재감사 조건과 최종 판정

1. **A91-DBG-01~04**. 일반 CI 환경에서 원본 실패를 먼저 재현한다. 콘텐츠 레지스트리, 기존 저장과 신규 생성, 자동 획득 3경로, 중단·외부 변경 보호·저장 재개를 보존한다. 전체 Rust·Clippy·Desktop E2E가 원본 명령으로 통과하고 GP-14 별도 검사도 연결돼야 한다.
2. **A91-DOC-01 및 A91-REL-02**. 현행 원장, 고지 범위, ID와 검사를 정리한다. 구판과 새 후보에 대한 날짜 양성·음성 대조를 남긴다.
3. **A91-REL-01**. 버전 관리 대상 누락을 점검하고 승인받은 절차로 고정한 깨끗한 동일 SHA의 세 CI, 양 OS 검증 번들, Windows 제품·대응 소스와 해시, 로컬 실창·P9·단독 실행을 확인한다. 후보별 검토와 독립 재감사를 마치기 전 게시를 보류한다.

**단계별 완료 유지 · 내부 미리보기 시험 가능 · 전체 통합 HOLD · 외부 릴리즈 NO-GO.** 기존 12월 14일 ZIP과 이번 미리보기 모두 GP 통합 정식 배포물로 권고하지 않는다.

## 9. 증거 보존

감사 실행 경로는 `target/v04/integration/audit91`이다. 로컬 보존 ZIP `../../.antigravity/archive/20261217-eec04391f8bb-Integration-Audit91/evidence.zip` 95개 항목의 재개봉·CRC·원본 바이트 대조를 마쳤다. ZIP SHA-256은 `46385a1da23f1f3cc011fa2f98da44e46f550968111493d5ea02f359359c92c9`다. 브라우저 프로필·실행 파일·대형 빌드 디렉터리는 넣지 않았다.

- `before.txt`, `baseline.json`, `proof.log`, `stats.log`에 입력과 비교 결과가 있다. stats의 전체 로그 단순 합계 885통과에는 v04_p7 자식 검사 1건이 포함된다. 최상위 129개 실행 기준 884통과를 사용한다.
- `workspace.log`는 최초 실패, `full.log`는 전체 실행이다. `rust_control.py`·`control.rs`·`rust_control2.log`는 직렬화 대조다. Windows 빌드의 LIB에 Cargo 캐시의 windows_x86_64_msvc 0.52.6·0.53.1 lib 폴더를 추가한 뒤 성공했다. `registry.rs`는 같은 테스트 빌드의 aihack_content·serde_json rlib로 독립 컴파일했다. `registry.log`, `clippy-all.log`에 추가 증거가 있다.
- `loopback.log`는 완료한 원본 E2E이고 `e2e.log`는 중단본이다. `journal_control.py`, `gp9_control.py`, `compare.log`, `gp9diff.log`, `zip-control.log`에 진단 절차와 결과가 있다. `p9.log`와 p9/inputs.csv, `preview.log`, `verify-preview.log`, `portable.log`, `gp14.log`에서 빌드별 결과를 분리해 확인할 수 있다.

## 10. Coder Handoff

```text
docs/audit/audit_report_91.md를 현행 spec·로드맵·실제 코드·증거와 대조하고 필요한 시정을 진행하세요.
GP-1~14 PASS와 A50 종결을 유지하고, 기본 환경에서 Rust 복원 2건·콘텐츠 해시 1건·Desktop 저장 해시 7건·GP-7 Clippy 오류를 먼저 재현하세요.
구판 보호·상태·재개 검사를 보존하고 신규 저장과 133개 아이템 해시의 독립 근거를 남기세요. 해시 일괄 교체나 검사 완화는 피하세요.
현행 원장과 후보 고지 기간을 동기화하고 전체 회귀·제품 검증을 다시 실행하세요. 승인된 동일 SHA 증거로 독립 재감사를 요청하고 게시 보류를 유지하세요.
```
