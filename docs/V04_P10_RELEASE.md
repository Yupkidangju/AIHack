# V04-P10 배포 준비와 검증

2026-12-13 KST · [감사 57](audit/audit_report_57.md) P9 PASS · [로드맵](../IMPLEMENTATION_ROADMAP.md)

A57-DBG-01의 숫자 접두 회귀를 먼저 재현한 뒤 첫 줄이 완성된 포트만 허용한다. 제품 규칙과 저장 신뢰 경계는 유지한다. Cargo·Desktop·메타데이터·변경 ID·검증 표본을 0.4.0으로 맞추고, 기존 양 OS 검증 번들과 분리해 Windows x64 두 사용자 ZIP, 대응 소스, SHA256SUMS, 의존성 고지를 준비한다. 독립 빌드, 손상 거절, 최소 PATH 및 외부 작업 폴더에서 실행·저장·복원, WebView2 오류와 기존 W+D+R을 대조한다.

정식 후보는 깨끗한 동일 Git 커밋과 후보 날짜를 요구한다. 현재 미커밋 작업본은 별도 미리보기로만 검사하고 원본 HEAD의 공식 산출물로 표시하지 않는다. 커밋·태그·게시·기존 릴리즈 교체는 제외한다. 깨끗한 장비와 원격 CI에서 확인하지 못한 조건은 보류한다. A50-CAT-01 별도 HOLD와 실물 키보드 비차단 후속을 유지한다.

WSL에서 Windows CRLF 메타데이터와 변경 기간을 읽을 때 Linux 번들 검사 6건이 실패했다. 키와 날짜를 해석할 때만 줄 끝 CR을 한 개 허용하고 원본 비교와 중복·잘못된 날짜 검사는 유지한다. CRLF 성공 회귀를 별도로 추가한다.

기본 MSVC Classic에 VCRUNTIME140.dll 직접 의존이 확인됐다. 사용자 ZIP의 Classic에만 x86_64-pc-windows-msvc와 crt-static을 지정하고 PE 의존성·EXE 단독 실행으로 재검증한다. 기존 검증 번들의 빌드 계약은 유지한다.

같은 CRLF 작업본에서 R7 시나리오 ID 10건이 잘못 거절됐다. R7의 필드와 R8의 manifest·변경 기록 파싱에서도 줄 끝 CR 한 개만 제거하고 고정 입력과 손상 회귀를 다시 대조한다.

## 감사 58 후속 · 정식 후보 HOLD

[제품 안내 및 검증 절차](V04_RELEASE_CANDIDATE.md)에 따라 제품 ZIP에는 전용 README를 넣는다. 저장소 R8과 내보낸 소스 R8은 서로 다른 명령이다. 기존 03029cf는 감사 당시의 미리보기로 보존한다. A57-DBG-01은 종결됐다.

## 현재 배포 범위

[최종 배포 범위](V04_RELEASE_CANDIDATE.md)를 우선한다. 일반 Windows 11 x64를 대상으로 호스팅 작업은 컴파일·패키지·기동과 종료를, 로컬 Windows는 실제 플레이와 교환을 담당한다.

## 후보를 만드는 방법

루트에서 Windows x64 MSVC Rust 1.94.1, Python 3.11 이상, Node 24, npm, WebView2를 사용한다. 최초 또는 새 CI 체크아웃에서는 apps/aihack-desktop에서 npm ci를 실행한다. P9 교환과 기존 build.bat 및 build.sh 검증을 유지한다. [CI](../.github/workflows/ci.yml)는 양 OS quality와 병렬로 같은 커밋의 [Windows 제품 작업](../.github/workflows/desktop.yml)을 호출한다. 검증을 마친 파일만 CI artifact에 보존하며 태그와 GitHub Release는 생성하지 않는다.

~~~powershell
python -B scripts/test_products.py
python -B scripts/package_products.py --preview
# 마지막 출력 경로를 그대로 사용한다.
python -B scripts/check_portable.py <생성된-디렉터리>
~~~

- [제품 생성기](../scripts/package_products.py)는 기존 결과를 교체하지 않는다. 기본 엔진 target과 apps/aihack-desktop/src-tauri/target을 쓴다. 이 세션에서는 생성기에 --engine target/v04-p1 --desktop target/v04-desktop, 실행 검사에 --engine target/v04-p1을 지정했다.
- 정식 후보는 --preview 없이 실행한다. 깨끗한 Git 상태, CI의 HEAD와 GITHUB_SHA 일치, commit 날짜가 MODIFICATIONS.md의 변경 기간 안에 있어야 한다. 이후 날짜의 커밋은 실제 기간과 변경 ID, 관련 검사 기준을 함께 갱신해 재검증한다. 공식 소스는 동일 commit의 git archive와 바이트 비교한다. 로컬 미리보기는 git ls-files의 관리 파일과 무시되지 않은 신규 파일을 사용한다. RELEASE-METADATA의 WORKTREE 식별자는 메타데이터 치환 전 경로·파일 SHA-256 목록의 해시이며 Git 커밋으로 사용할 수 없다. 두 모드 모두 빌드 전후 식별자를 대조한다.
- target/v04/P10에 Classic, Desktop, source ZIP과 외부 SHA256SUMS를 새로 생성한다. 사용자 ZIP은 해당 EXE 한 개, 제품별 README, LICENSE, NOTICE, MODIFICATIONS.md, PROJECT_OWNER_LICENSE_APPROVAL.md, RELEASE-METADATA, THIRD-PARTY-NOTICES.txt, 내부 SHA256SUMS로 구성된다. Headless는 검증 번들에 남긴다. 게시 시 대응 소스와 고지 및 체크섬을 함께 제공해야 한다.
- [고지 수집기](../scripts/product_notices.py)는 각 Windows 제품의 normal/build Cargo 트리와 Desktop npm lock의 비개발 패키지에서 버전·표시 라이선스·출처·본문을 모은다. 누락 본문은 [Dropbox BSD](https://github.com/dropbox/rust-alloc-no-stdlib/blob/0a81fd6928ea3b33c8cd484aa4575d50ffb98012/LICENSE), [webview2-rs MIT](https://github.com/wravery/webview2-rs/blob/edc2caf886175ccaebe86078c9cfe1ae2a187328/LICENSE), [Mozilla MPL 2.0](https://www.mozilla.org/MPL/2.0/) 사본으로 보충했다. 기존 소유자 승인 원문과 LICENSE는 유지한다. 신규 의존성, WebView2 SDK 로더와 폰트 고지의 적절성은 외부 배포 전에 검토해야 한다. 자동 수집만으로 법률 검토나 배포 승인을 대신하지 않는다.

## 실행과 감사 경계

- [실행 검사](../scripts/check_portable.py)는 두 ZIP의 체크섬과 대응 소스의 고지, EXE 종류와 직접 DLL 의존성을 검사한다. 별도 임시 폴더에 EXE만 각각 놓고 PATH를 System32로 줄인다. Classic 새 게임·장착·저장 → [Desktop](../apps/aihack-desktop/tests/portable.mjs) 로드·이동·저장·창 닫기 → 새 프로필로 다시 로드·종료 → Classic 재개를 확인한다. 검사 도구 자체는 Node와 Python 등 개발 환경을 사용한다.
- [네이티브 오류 검사](../scripts/check_webview_failure.py)는 [Microsoft의 프로세스별 런타임 경로 설정](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/webview2-idl)을 이용해 실제 앱을 없는 폴더 및 잘못된 브라우저 파일로 시작한다. 오프라인 설치 방법·Classic 대체 안내, 확인 후 종료 코드 1, 새 저장이 없음을 검사한다. PC의 기존 WebView2 설치는 건드리지 않는다.
- A57-DBG-01은 [감사 57](audit/audit_report_57.md)의 4와 410 입력이 그대로 반환되던 실패를 고정했다. 첫 줄의 LF 또는 CRLF 이후만 유효한 번호를 채택한다. 두 접두와 CR 단독은 두 번째 읽기에서 41022로 확정됐다. 종료·권한 오류·기한 검사와 A54·A55 회귀를 유지한다.
- WSL Ubuntu에서 기존 Linux 번들·메타데이터 회귀, R7·R8, release Classic PTY와 Headless 저장·재시작을 검사했다. Windows 기본 Classic에 있던 VCRUNTIME140.dll 직접 의존이 [정적 CRT 빌드](https://doc.rust-lang.org/reference/linkage.html#static-and-dynamic-c-runtimes)에서 사라졌다. Desktop은 OS의 UCRT와 WebView2가 필요하다.
- 로그와 해시는 target/v04/P10 아래에 둔다. 미커밋 상태의 사전 검증, 손상 경로 재현, 설치된 개발 PC 실행은 정식 후보 검사와 구분한다. 동일 커밋의 양 OS 정식 번들·원격 CI, 새 Windows 환경과 실제 WebView2 미설치 및 복구, 독립 감사, 배포 승인은 보류한다. A50-CAT-01의 아이템 23종과 DemiLich는 별도 HOLD, A41-DBG-01과 실물 키보드 검증은 비차단 후속이다.

## 의존성 재검증

첫 미리보기(WORKTREE-449d193)는 재배포 대상에서 제외한다. 양 lock의 serde_json 1.0.149에서 RUSTSEC-2026-0649·0650·0659가 보고됐다. [RustSec 수정 기준](https://rustsec.org/advisories/RUSTSEC-2026-0650.html)에 맞춰 1.0.157로 올린다. rustix·tokio 경고와 철회된 pin-project-lite도 양쪽에서 같이 해소한다. 같은 잠금 파일로 audit, 저장·리플레이, 실제 제품 빌드와 ZIP 실행을 다시 대조한다.

양 lock의 serde_json 1.0.157, rustix 1.1.6, tokio 1.53.4, pin-project-lite 0.2.19를 적용했다. Cargo metadata에서 windows-sys 0.60.2와 0.53 계열 플랫폼 패키지가 빠져 중복 제품군이 24개에서 15개로 줄었다. 기존 버전 집합의 부분집합임을 확인하고 예산 상한과 검토일을 동기화한다.

변이 검사가 이전 상한 24에서 하나 줄인 23을 고정해 놓아 새 집합에서는 축소를 검출하지 못했다. 실제 중복 수에서 하나를 뺀 상한으로 바꿨다. 두 lock은 같은 RustSec DB 9af89d8dc6de67777f9d58b78106c8add835ea2b로 재검사해 취약점과 경고가 사라졌고 루트 cargo deny도 통과했다.

## 로컬 확인 기록

- Windows의 업데이트 후 P9 교환은 양방향 각 9개 저장을 일치시켰다. 감사 57의 원래 대조군 10개와도 바이트가 같았다. 9턴 결과는 양쪽 모두 SHA-256 `0b68680108732d10e7b09353f8e89160f14731313cfc36f1081f150dd8c52f33`이다. 손상·미지원·이력 변이 6종을 거절하고 정상·구형 4종은 다시 저장했다.
- WSL Ubuntu 최종 12개 테스트 대상 99건과 R7·R8이 통과했다. Classic과 Headless의 재시작 저장이 업데이트 전과 일치했다. Windows용 패키지 검사 4건은 잘못된 CI SHA, 미커밋 정식 후보, 변경 고지와 메타데이터 오류, 파일을 바꿔 체크섬까지 다시 만든 경우를 포함한다.
- 구현 근거는 target/v04/P10의 exchange.log, linux-final-confirmed.log, linux-smoke-patched.log, audit-root-fixed.log, audit-desktop-fixed.log, pkg-final.log에 있다. 최종 ZIP과 실행 판정은 같은 폴더의 pack2.log, portable2.log, w-verified.log, e2e-fixed.log 및 검증 기록을 함께 확인한다. 보존 위치는 .antigravity/archive/20261213-8a7467b96a23-V04-P10이다. 최초 시도와 중간 실패는 재현용으로 분리한다.
