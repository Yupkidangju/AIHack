# AIHack Audit 58 · V04-P10 배포 감사 및 릴리즈 판정

2026-12-13 22:09 KST · Windows x64 및 WSL Ubuntu · **정식 릴리즈 NO-GO · P10 HOLD**

현재 Windows 미리보기는 격리된 로컬 시험용으로 사용할 수 있다. 사용자 ZIP 두 개와 소스 ZIP이 감사 시작 당시 작업본에 대응하며 EXE 단독 실행과 저장 교환도 통과했다. 이 파일은 정식 커밋 산출물로 게시할 수 없다. 미리보기의 이름만 바꾸거나 정식 후보의 검증 근거로 대체하지 않는다.

|ID|판정|근거와 남은 조건|
|---|---|---|
|A58-REL-01|Major · HOLD|미커밋 WORKTREE 산출물이다. 깨끗한 0.4.0 커밋과 그 SHA의 Windows·Linux 정식 번들, CI 및 독립 R8 판정이 없다.|
|A58-REL-02|Major · HOLD|개발 도구 없는 새 Windows에서 EXE 단독 구동과 실제 WebView2 미설치·오프라인 설치·복구를 확인하지 않았다.|
|A58-REL-03|게시 전 확인 필요|고지 생성·일치는 검증했다. 신규 의존성·WebView2 SDK 로더·글꼴의 고지 검토와 별도 게시 승인이 남았다.|
|A58-IMP-01|Minor · Known Issue|제품 ZIP의 README가 함께 제공되지 않은 개발 문서를 가리킨다.|
|A58-DBG-01|Minor · Known Issue|소스 ZIP을 푼 뒤 저장소용 R8 검사를 실행하면 이미 치환된 두 메타데이터 필드 때문에 실패한다.|
|A57-DBG-01|Minor · 해소|포트 번호 일부만 도착하면 첫 줄이 끝날 때까지 다시 읽는다.|

## 1. 대상과 기준

[감사 57](audit_report_57.md), [로드맵](../../IMPLEMENTATION_ROADMAP.md#L17), [P10 검증 기준](../V04_P10_RELEASE.md), [감사 계획](../../audit_roadmap.md#L21), [빌드 안내](../../BUILD_GUIDE.md#L18), [승인 경계](../../PROJECT_OWNER_LICENSE_APPROVAL.md#L48)를 근거로 판정했다. [패키지 생성기](../../scripts/package_products.py), [고지 수집기](../../scripts/product_notices.py), [실행 검사](../../scripts/check_portable.py), [오류 검사](../../scripts/check_webview_failure.py), 양 OS 검증 스크립트와 워크플로, 세 ZIP 및 보존 기록을 검토했다.

- 기준은 main의 `8a7467b96a23288612d7a552e16cad0561d5e57a` 위 변경·미추적 194개 파일을 포함한 작업본이다. 이 HEAD의 이전 릴리즈 이력은 0.4.0 후보의 근거로 사용하지 않았다.
- 검증 대상 폴더는 `target/v04/P10/aihack-0.4.0-preview-WORKTREE-03029cf/`다. 식별자는 `WORKTREE-03029cf895c4df9d9f582953b0a1bb6c64e48711ff1451846f07550c093552b4`다. 최초 449d193 미리보기는 제외했다.
- 이 보고서를 추가하기 전에 소스 비교를 완료했다. 생성기는 신규 문서까지 포함하므로 보고서를 포함한 이후 작업본은 별도의 식별자를 갖는다. 기존 미리보기의 입력과 증거는 그대로 보존했다.

## 2. Pass 1 · 구현과 배포물

독립 스크립트 `review.py`에서 Git 관리·신규 입력을 읽고 참조 원본 트리를 제외해 미리보기 식별자를 다시 계산했다. 메타데이터의 커밋·날짜 치환을 적용한 뒤 소스 503개 파일에서 누락·추가·바이트 차이 0건이었다. 두 사용자 ZIP 각각에 9개 파일과 EXE 한 개가 있었고, EXE는 해당 빌드와 일치했다. 내부 및 외부 SHA256SUMS를 다시 계산했다.

|ZIP|SHA-256|
|---|---|
|Classic Windows x64|`26757166c212690bccfa5e3f1b48cc63dca6f088c82768d62748e85eaec1ebd4`|
|Desktop Windows x64|`a88deee2a7bafed99bf8becfecfd894a1a7e3d240c5dc6573dbbba9f84d0c6c9`|
|대응 소스|`32f13830c565016b570f9abb283fd281ce23aac26c4b304e618074e6f5390314`|

**A58-REL-01** · [정식 식별 검사](../../scripts/package_products.py#L70)를 현재 폴더에서 직접 호출하자 clean checkout 요구로 거절됐다. 작업본의 코드를 담은 정식 SHA가 없으므로 그 SHA에 대한 원격 CI 성공이나 정식 소스 일치를 확인할 수 없다. [변경 고지](../../MODIFICATIONS.md#L4)의 기간은 2026-12-13까지다. 후보 커밋 날짜가 이후라면 실제 변경 기간과 고지 ID, 메타데이터 및 검사를 함께 갱신하고 후보를 다시 고정한다.

**A58-IMP-01** · 사용자 ZIP을 단독으로 열면 README의 중복 제거한 상대 문서 경로 28개 중 24개가 없다. 예를 들어 P8 조작, P9 저장 교환, P10 검증 안내와 BUILD_GUIDE.md가 빠져 있다. 소스 ZIP에는 해당 문서가 있다. 사용자용 안내에 핵심 실행·저장·복구 방법과 소스 ZIP에서 문서를 찾는 방법을 명시하고, 단독 압축 해제 상태에서 링크를 검사할 것을 권고한다.

## 3. Pass 2 · 실제 실행과 재현

**A58-REL-02** · 배포 ZIP에서 꺼낸 실행 파일만 각각 별도 폴더에 놓고, 새 작업 폴더와 System32로 제한한 PATH를 사용했다. Classic 1턴 장착·저장 → Desktop 불러오기·이동·2턴 저장·정상 종료 → 새 Desktop 프로필 2턴 재개·종료 → Classic 3턴 재개를 통과했다. 직접 DLL 목록에서 별도 VCRUNTIME140.dll은 없었다. 미존재 경로와 잘못된 브라우저 파일을 주입한 두 시험에서 WebView2 설치·오프라인·Classic 안내, 종료 코드 1 및 새 저장 부재를 확인했다. 개발 장비의 실제 런타임은 유지했다. 깨끗한 실환경에서 설치·복구 후 재실행까지 확인해야 한다.

**A58-DBG-01** · WSL Ubuntu의 현재 저장소에서 R7·R8이 통과했다. 미리보기 소스 ZIP을 새 폴더에 풀면 R7은 통과하고 R8은 [저장소의 치환 기호 두 개](../../scripts/r8_checkpoint.sh#L180)를 요구해 실패했다. 임시 복사본에서 이 두 값만 치환 전으로 되돌리자 통과했고 원래 값을 복구했다. 소스 ZIP 자체는 변경하지 않았다. 압축을 푼 두 Cargo 매니페스트에서 오프라인 잠금 메타데이터 조회가 성공했고 프로젝트 패키지 9개 모두 0.4.0이었다. 이 결과를 소스 빌드 실패로 해석하지 않는다. 저장소용 검사는 유지하고 배포본의 실제 커밋·날짜를 확인하는 절차를 구분해 안내한다.

**A57-DBG-01** · 신규 경계 3건과 감사 57 원본 탐침을 다시 실행했다. 첫 읽기가 4, 410, CR로만 끝난 경우 모두 두 번째 읽기의 41022를 채택했다. 실제 Desktop 창 두 번도 정상 연결했다.

## 4. Pass 3 · 의존성과 승인

- 저장소에 보존된 RustSec DB `9af89d8dc6de67777f9d58b78106c8add835ea2b`에서 네트워크 갱신 없이 두 lock을 재검사했다. 해당 DB에서 루트 308개·Desktop 430개 의존성의 보고된 취약점과 경고는 각각 0건이었다. 정식 후보에서는 [CI의 갱신 검사](../../.github/workflows/ci.yml#L50)를 다시 수행한다.
- **A58-REL-03** · 고지를 오프라인으로 재생성해 ZIP의 본문과 바이트 대조했다. Classic Cargo 187개, Desktop Cargo 255개와 npm 10개가 일치했다. 이는 생성기 재현 결과다. [P10의 별도 검토 항목](../V04_P10_RELEASE.md#L29)에 대해 법적 적합성이나 게시 승인을 판정하지 않았다. 기존 소유자 기록은 라이선스 방향과 프로젝트 내부 계약을 승인한 범위에 한정된다.
- A50-CAT-01의 아이템 23종과 DemiLich 자연 공급은 별도 HOLD로 유지한다. 전체 자연 획득을 검증한 것으로 표시하지 않는다. A41-DBG-01과 사용자 지시로 미룬 실물 키보드·NumLock은 비차단 후속이다.

## 5. 독립 검사와 보존 자료

Rust 표적 46건, 패키지 검사 4건, 실행기 검사 3건으로 **53건 통과**했다. Windows에서 release_bundle 대상은 0건이며 Windows 전용 번들 검사 7건을 포함한다. 별도 실행한 ZIP 구동, 소스 대조, WSL 검사, 의존성 검사 결과는 위와 같다. Git 공백 검사는 기존 LF 변환 예고와 함께 통과했다.

~~~powershell
$env:CARGO_PROFILE_TEST_DEBUG = "0"
$env:CARGO_PROFILE_TEST_INCREMENTAL = "false"
$env:CARGO_TARGET_DIR = "$pwd/target/v04-p1"
python -B scripts/test_products.py
python -B scripts/check_portable.py target/v04/P10/aihack-0.4.0-preview-WORKTREE-03029cf --engine target/v04-p1
node --test apps/aihack-desktop/tests/endpoint.mjs
node target/v04/P9/audit57/partial.mjs
cargo test --locked --config profile.test.package.aihack-runtime.opt-level=1 --config profile.test.package.aihack-core.opt-level=1 -p aihack --test release_gate --test release_bundle_windows --test release_bundle --test license_compliance --test release_candidate --test dependency_duplicate_gate --test dependency_exception_gate --test r8_documentation --test v04_p9 --no-fail-fast
cargo audit --db target/v04/P10/advisory-db --no-fetch -f Cargo.lock --json
cargo audit --db target/v04/P10/advisory-db --no-fetch -f apps/aihack-desktop/src-tauri/Cargo.lock --json
~~~

구현 보존 ZIP 232개 항목이 현재 파일과 같았다. 목록 자체를 제외한 231건은 별도 해시 목록에도 일치했다. 전체 Windows Rust 689건, Desktop 검사 31건, Ubuntu WSL 99건, P9 양방향 교환과 빌드는 보존 로그를 대조했다. 전체 묶음을 독립 재실행한 수치에 합산하지 않았다.

독립 자료는 `target/v04/P10/audit58/`에 있다. `portable.log`, `review.log`, `wsl.log`를 분리했다. 로컬 보존본 `.antigravity/archive/20261213-8a7467b96a23-V04-Audit58/evidence.zip`의 27개 항목을 원본과 대조했다. Rust 로그의 홈 경로는 치환했다. ZIP SHA-256은 `44FE9BAD821F16F09CBC6773E078BB0B706D90A6C2344938DD744EADE2458ECB`다.

## 6. 최종 판정 및 Coder Handoff

**로컬 미리보기 시험 가능 · P10 종결 보류 · 정식 게시 불가**. 현 시점에서 필요한 것은 후보 고정과 미실시 검증이다. 관점 간 충돌이나 신규 수용 위험은 없다. 아래 조건을 충족한 최종 산출물로 재감사한다.

1. 고지 기간과 버전, 배포 안내를 최종 확인하고 승인된 깨끗한 커밋을 고정한다.
2. 같은 SHA에서 Windows·Linux 정식 검증 번들과 [Windows 제품 작업](../../.github/workflows/desktop.yml)을 통과하고 두 제품 ZIP·대응 소스·체크섬을 보존한다.
3. 새 Windows 환경에서 설치 전·오프라인 복구·설치 후 및 두 앱 저장 교환을 확인하고 고지 검토 기록을 남긴다.
4. 해당 커밋의 독립 R8·릴리즈 재감사를 통과한 뒤 별도 게시 승인을 받는다.

~~~text
docs/audit/audit_report_58.md 기준으로 P10 HOLD를 유지하세요. A58-REL-01~03의 동일 커밋·양 OS CI·깨끗한 Windows 환경·고지 확인 자료를 준비하세요. A58-IMP-01의 제품 안내와 A58-DBG-01의 저장소·배포본 검증 절차를 구분하고, 12월 13일 이후 후보라면 고지 기간과 ID를 동기화하세요. 기존 미리보기와 기록을 보존하고 정식 산출물로 재감사를 요청하세요. 커밋·태그·게시는 별도 지시에 따르세요.
~~~
