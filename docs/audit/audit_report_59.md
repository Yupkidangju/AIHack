# AIHack Audit 59 · V04-P10 시정 재감사와 릴리즈 판정

2026-12-13 22:34 KST · Windows x64 및 WSL Ubuntu · **정식 릴리즈 NO-GO · P10 HOLD**

[감사 58](audit_report_58.md)의 제품 안내와 내보낸 소스 검사 결함은 모두 해소됐다. SDK와 글꼴 고지도 현재 미리보기에서 확인했다. 내부 시험은 가능하다. 정식 후보 커밋과 그 커밋에 대한 검증·승인이 남아 있어 현재 ZIP을 외부 배포용으로 사용할 수 없다.

|ID|재감사 판정|확인 결과|
|---|---|---|
|A58-IMP-01|Minor · 해소|기존 두 README의 누락 경로 24개 문제를 해소했다. 현재 각 사용자 ZIP의 로컬 링크 6개가 모두 유효하다.|
|A58-DBG-01|Minor · 해소|저장소와 추출 소스의 검사 모드가 분리됐다. WSL과 Git Bash에서 새 소스의 미리보기 검사를 통과했다.|
|A58-REL-01|Major · HOLD|0.4.0 작업본이 미커밋 상태다. 정식 후보 검사가 거절됐으며 이 작업본에 대응하는 동일 SHA 정식 번들·CI 및 독립 R8 판정은 없다.|
|A58-REL-02|Major · HOLD|개발 PC에서 EXE 단독 시험 및 WebView2 오류 모의는 통과했다. 개발 도구가 없는 실제 Windows 환경에서 미설치·오프라인 설치·손상 복구 검증이 남았다.|
|A58-REL-03|미리보기 기술 검증 통과 · 최종 확인 대기|신규 SDK 고지 포함과 의존성 고지 재생성을 확인했다. 정식 후보별 고지 검토 기록과 별도 게시 승인은 미확인이다.|

## 1. 대상과 판정 기준

[후보 계획](../V04_RELEASE_CANDIDATE.md), [P10 배포 기준](../V04_P10_RELEASE.md), [소유자 승인 경계](../../PROJECT_OWNER_LICENSE_APPROVAL.md#L48), [구현 로드맵](../../IMPLEMENTATION_ROADMAP.md#L17), [CI](../../.github/workflows/ci.yml), [Windows 제품 작업](../../.github/workflows/desktop.yml)을 대조했다. 시정 기록은 `target/v04/P10/fix58/REVIEW.md`이다. 시정 보존 ZIP 39개 항목이 현재 파일과 일치했다.

- main HEAD `8a7467b96a23288612d7a552e16cad0561d5e57a`의 Cargo 버전은 0.3.0이다. 0.4.0은 그 위에 놓인 작업본이다. 감사 시작 시 변경·미추적 파일 202개를 고정했다.
- 대상은 `target/v04/P10/aihack-0.4.0-preview-WORKTREE-5c11ac5/`이다. 03029cf는 감사 58의 과거 미리보기, dfb1cdf는 중간 실험이다. 최신 검증 ID는 `WORKTREE-5c11ac5e27e4d2164fa8b8f865e843b3405817473b796169695c85a384703691`이다.
- 보고서 추가 전에 Git 관리·신규 입력으로 ID를 독립 계산했다. `inputs.json`의 511개와 일치했고 커밋·날짜 치환을 적용한 뒤 소스 ZIP 전체와 바이트가 같았다. 신규 문서도 다음 미리보기의 입력에 포함되므로 이 결과는 위 식별자에 한정한다.

## 2. Pass 1 · 사용자 안내와 소스 검증

**A58-IMP-01** · [제품 안내 템플릿](../distribution/PRODUCT_README.md.in)과 두 ZIP의 실제 README를 비교했다. 각각 실행 파일명, 저장 위치, 공유 폴더·백업·복구와 대응 소스 파일명이 들어 있다. 로컬 링크는 ZIP의 최상위 파일 6개를 대소문자까지 정확히 가리켰다. 별도 소스를 풀어 읽도록 안내한 조작·교환·빌드·후보 문서 4개도 소스 ZIP에서 확인했다. 미치환 템플릿 기호가 없었다.

**A58-DBG-01** · [R8 검사](../../scripts/r8_checkpoint.sh#L180)와 [내보내기 검증기](../../scripts/verify_export.py)를 검토했다. WSL에서 저장소 기본 모드는 통과했다. 새 폴더에 푼 소스는 날짜나 ID를 수동으로 바꾸지 않고 WSL·Git Bash 모두 `--preview`에서 통과했다. 잘못된 날짜, 틀린 ID, 같은 미리보기에 대한 `--export`, 저장소 전용 기본 모드의 네 대조는 의도한 이유로 실패했다. 실제 커밋에 대한 정식 `--export` 성공은 아직 검증하지 않았다.

## 3. Pass 2 · 정식 후보와 실행 환경

**A58-REL-01** · [후보 검사](../../scripts/check_candidate.py)는 `--date 2026-12-13`에서 고지 기간만 승인했다. 2026-12-14는 기간 밖으로, 실제 HEAD를 넣은 `--commit`은 미커밋 상태로 각각 거절했다. `--date` 성공은 커밋 승인을 뜻하지 않는다. 실제 후보 커밋 날짜가 2026-12-13 이후라면 [후보 계획](../V04_RELEASE_CANDIDATE.md#L32)에 따라 기간·고지 ID와 관련 검사를 먼저 동기화한다. 기존 HEAD의 원격 실행 결과는 작업본의 근거로 사용할 수 없다.

**A58-REL-02** · Windows PowerShell 5.1에서 [검사기](../../scripts/inspect_candidate.ps1)에 미리보기 ID와 날짜, SHA256SUMS의 해시를 전달했다. 세 ZIP의 값이 일치했고 같은 ID를 정식 모드로 전달하면 거절됐다. 검사 환경에는 WebView2 159.0.4402.55가 설치돼 있었다. 별도로 [실행 검사](../../scripts/check_portable.py)를 수행해 최소 PATH와 독립 폴더에서 Classic 1턴 저장 → Desktop 2턴 저장·정상 종료 → 새 Desktop 프로필 2턴 재개·종료 → Classic 3턴 재개를 확인했다. 런타임 경로 부재·손상 모의 모두 오프라인 안내와 종료 코드 1, 새 저장 부재를 확인했다. 실제 미설치 PC에서 설치·복구하는 절차는 미실시다.

## 4. Pass 3 · 동일성, 고지와 승인

|산출물|독립 대조 SHA-256|
|---|---|
|SHA256SUMS 자체|`4aed72bb24eb78c33f34352c09d3e597234f60680bc855a4aacf5cd1ff9c0449`|
|Classic ZIP|`bc5ddd6a35a37630833b1142764a6d9def416233397de086a42ce764a5a9fa7c`|
|Desktop ZIP|`417adbf9a59c871778485c71ec0694ca6f3e5b5087d370b34c1790d66000feba`|
|소스 ZIP|`e6bcaa5a2685c095c2acf7f71f9953ef8d4a3705691756e8411d73b8f0789545`|

**A58-REL-03** · 두 제품 내부 체크섬과 EXE, 공통 원문, 메타데이터를 대조했다. [고지 생성기](../../scripts/product_notices.py)의 오프라인 결과와 동봉 본문이 같았다. Desktop SDK LICENSE·NOTICE 본문 및 Cinzel, IBM Plex Mono, Inter의 라이선스 본문을 확인했다. x64 정적 로더의 해시는 `89c6b872783b8f6c3cedbff618adb42082d455c615453ae10cfc753f1e8f25d8`이며 Vite 출력 글꼴 8개가 설치된 원본과 일치했다. 정식 후보의 고지 적합성·별도 소스 제공 범위 및 게시 승인에 관한 최종 판단은 이 기술 대조에 포함되지 않는다.

## 5. 실행 기록과 제한

표적 Rust 47건과 패키지 Python 8건 등 **55건 통과**. 위의 실제 ZIP 실행, WSL·Git Bash·PowerShell 검사와 의도된 음성 대조는 합산하지 않았다. Git 공백 검사도 통과했다. 이번 시정과 관련된 후보 검증과 산출물에 집중했다. 전체 게임 검사, 별도 release 재빌드, 원격 CI 및 정식 게시를 실행하지 않았다. 새 제품 차단 결함이나 관점 간 충돌은 발견하지 못했다.

~~~powershell
$env:CARGO_PROFILE_TEST_DEBUG = "0"
$env:CARGO_PROFILE_TEST_INCREMENTAL = "false"
$env:CARGO_TARGET_DIR = "$pwd/target/v04-p1"
python -B scripts/test_products.py
python -B scripts/check_candidate.py --date 2026-12-13
python -B scripts/check_candidate.py --date 2026-12-14
python -B scripts/check_candidate.py --commit (git rev-parse HEAD)
python -B scripts/check_portable.py target/v04/P10/aihack-0.4.0-preview-WORKTREE-5c11ac5 --engine target/v04-p1
cargo test --locked --config profile.test.package.aihack-runtime.opt-level=1 --config profile.test.package.aihack-core.opt-level=1 -p aihack --test build_contract --test release_gate --test license_compliance --test r8_documentation --test release_bundle_windows --no-fail-fast
~~~

자료는 `target/v04/P10/audit59/`의 verify.log, assets.txt, inspection.json, portable.log, wsl.log, git-bash.log, formal.log 및 날짜별 로그에 분리했다. 로컬 보존본 `.antigravity/archive/20261213-8a7467b96a23-V04-Audit59/evidence.zip`의 24개 항목을 원본과 대조했다. Rust 로그의 홈 경로는 치환했다. ZIP SHA-256은 `41214592C01FA449BC82D1EDAFBAD8BEA61E590FFB8A915471F4A0F13AAA4358`이다.

## 6. 최종 판정과 Coder Handoff

**내부 미리보기 시험 가능 · 정식 후보 준비 가능 · 외부 릴리즈 보류**. A50-CAT-01의 아이템 23종 및 DemiLich 자연 공급은 별도 HOLD다. A41-DBG-01과 사용자 지시로 미룬 실물 키보드·NumLock은 비차단 후속이다.

1. 후보 날짜와 고지를 정합하게 맞추고 승인된 깨끗한 0.4.0 커밋을 고정한다.
2. 해당 SHA의 Windows·Linux CI 및 정식 번들, Windows 두 제품과 소스 ZIP·체크섬을 함께 확보한다.
3. 새 Windows 환경의 실제 WebView2 설치·복구 및 저장 교환 기록과 정식 후보 고지 검토 기록을 연결한다.
4. 같은 SHA의 독립 R8·릴리즈 재감사를 통과한 뒤 별도 게시 승인을 받는다.

~~~text
docs/audit/audit_report_59.md 기준으로 A58-IMP-01과 A58-DBG-01은 종결하세요. A58-REL-01~03은 정식 후보 증거가 필요합니다. 날짜에 맞는 고지를 확인한 뒤 승인된 커밋의 동일 SHA 양 OS CI·제품 ZIP·소스·체크섬, 실제 Windows 설치·복구 및 고지 검토 기록을 준비하세요. 미리보기 재실행만으로 게시 판정을 바꾸지 않습니다. 커밋·푸시·태그·게시는 별도 지시에 따르세요.
~~~
