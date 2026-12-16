# 0.4.0 정식 후보 점검 · P10 HOLD

2026-12-13 KST · [감사 58](audit/audit_report_58.md) · [배포 설계](V04_P10_RELEASE.md)

감사 58 미리보기와 증거를 보존한다. A58-IMP-01의 단독 ZIP 상대 링크 누락과 A58-DBG-01의 치환 기호 실패를 먼저 재현한다. 각 제품에 실행·저장·복구·대응 소스 안내를 포함하고 실제 ZIP의 링크를 검사한다. 저장소 R8은 기호 검사를 유지하고 내보낸 소스는 외부에서 전달한 식별자와 날짜를 검증한다. 정식과 미리보기의 교차 입력, 잘못된 날짜·ID·중복과 링크 변이를 거절해야 한다. 빌드와 새 ZIP 재검증 후 아래 세 항목의 근거를 정식 후보에 연결한다.

[감사 59](audit/audit_report_59.md)에서 A58-IMP-01과 A58-DBG-01은 종결했다. 2026-12-13 사용자 지시로 0.4.0 후보를 커밋하고 원격 CI와 릴리즈 준비를 진행한다. 이전 8a7467b와 미리보기는 정식 산출물의 증거에서 제외한다. 양 OS CI는 전체 대상 테스트를 유지하고 배포 빌드에서는 워크스페이스 제품을 빌드한다. 동일 SHA의 검증 번들·제품 ZIP·소스·체크섬을 독립 대조하고 누락된 실환경 및 승인 근거를 분리한다. 게시 전에는 검증된 파일만 담은 초안으로 유지한다. 기존 태그·릴리즈는 변경하지 않는다. 당시 A50-CAT-01 별도 HOLD(감사 89에서 종결), A41-DBG-01과 실물 키보드 비차단 후속은 유지한다.

## A58-REL-03 · 의존성 기술 검토

기존 Desktop ZIP의 WebView2 Rust 바인딩 MIT 고지와 별개로 SDK 로더 고지를 점검했다. [바인딩 생성기](https://github.com/wravery/webview2-rs/blob/edc2caf886175ccaebe86078c9cfe1ae2a187328/crates/update-bindings/src/main.rs)의 SDK 1.0.3800.47에 해당하는 [Microsoft 공식 NuGet](https://www.nuget.org/packages/Microsoft.Web.WebView2/1.0.3800.47) 파일의 SHA-256은 `56c9f26bdd07916a2d1949fb58a5c7e434dfa1173577dca879206050c4e718db`다. build/native/x64/WebView2LoaderStatic.lib와 webview2-com-sys 0.39.1의 x64 파일이 같은 `89c6b872783b8f6c3cedbff618adb42082d455c615453ae10cfc753f1e8f25d8`이다. 감사 대상 ZIP에서 SDK LICENSE.txt와 NOTICE.txt 본문이 모두 누락됐다. 원문을 docs/licenses/webview2-sdk에 보존하고 Desktop 고지와 소스에 포함한다. 로더·원문이 바뀌면 재검토 전 생성을 거절한다. WebView2 런타임 및 설치 프로그램은 동봉하지 않는다.

## A58-IMP-01 및 A58-DBG-01 재현 기준

감사 ZIP 세 개의 원본 SHA-256과 감사 58 보존 ZIP 27건을 확인했다. 이전 사용자 ZIP은 둘 다 상대 링크 28개 중 24개가 없었고 이전 소스에서 R8은 커밋·날짜 기호 두 건을 거절했다. 사용자용 README는 저장소의 README와 별개다. 문서 링크 검사가 저장소 경로와 ZIP 내부 경로를 혼동하지 않도록 치환 전 템플릿은 docs/distribution/PRODUCT_README.md.in으로 관리하고 생성한 README에서 실제 링크 대상과 대소문자를 검사한다. 개발 문서는 대응 소스 ZIP의 이름과 내부 위치를 일반 텍스트로 안내한다.

## A58-REL-02 · 이전 실환경 감사의 재현 절차

새 VM 또는 새 PC에서 원본 시스템의 WebView2를 삭제하지 않고 시작한다. 별도의 신뢰된 경로로 받은 scripts/inspect_candidate.ps1과 SHA256SUMS 자체의 SHA-256, 승인된 커밋·날짜를 준비한다. 검사기는 Windows PowerShell 5.1과 .NET만 사용해 세 ZIP 해시와 메타데이터를 대조하고 [Microsoft의 설치 상태 조회 기준](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution)에 따라 두 레지스트리 위치를 읽는다. 앱이나 설치 프로그램을 자동 실행하지 않는다. 레지스트리 조회만으로 실제 기동 여부를 판정하지 않는다.

1. 아래 명령의 변수를 후보 기록에서 채운다. 인터넷을 끄고 Windows 빌드, 개발 도구 부재, 네트워크 상태와 설치 전 결과를 기록한다. 런타임이 이미 있으면 미설치 검사는 보류하고 적합한 새 이미지에서 진행한다.
2. 각 ZIP을 별도 위치에 풀어 EXE만 다른 빈 폴더로 복사한다. 별도 작업 폴더에서 PATH를 System32로 제한한다. Classic에서 Enter, 1, w, a, S로 1턴을 저장하고 종료한다. Desktop을 같은 --save-dir로 실행해 네이티브 오류·오프라인 안내와 종료 코드 1, 원본 저장 해시 불변을 확인한다.
3. 별도로 준비한 Microsoft Evergreen Standalone Installer x64의 출처·서명·SHA-256을 기록한다. 승인된 시험 장비에서 오프라인 설치 후 같은 검사를 반복한다. 동일 EXE의 Desktop에서 L → Quick save, 동쪽 한 칸, S, 정상 종료 후 재시작으로 2턴을 확인한다. Classic에서 L, 점, S로 3턴이 되는지 확인한다. 복구 검사는 별도 스냅샷의 손상 상태와 복구 전후도 기록한다.
4. 증거에 설치 전후 JSON, 화면·종료 코드, 각 단계의 저장 SHA-256, 앱 파일 목록, 실행 시각과 담당자를 남긴다. 6ea86be에서 해당 경계 검사를 마쳤다. 제품 로직 변경이 없는 후속 후보에는 아래 배포 범위를 적용한다.

~~~powershell
.\inspect_candidate.ps1 -Directory $dir -Identity $sha -CandidateDate $date -ManifestHash $hash | Set-Content before.json -Encoding UTF8
~~~

미리보기 실험은 -Preview와 전체 WORKTREE 식별자를 함께 지정한다. 정식 SHA로 대체할 수 없다.

## A58-REL-01 · 후보 고정과 양 OS 증거

1. 후보 예정일을 정한 뒤 루트에서 `python -B scripts/check_candidate.py --date YYYY-MM-DD`를 실행한다. 현재 2026-12-17까지다. 이후 날짜라면 MODIFICATIONS.md의 기간과 행별 변경일, Notice ID, RELEASE-METADATA, build.bat·build.sh, 양 OS의 verify_release_bundle, r8_checkpoint.sh, package_products.py의 NOTICE와 미리보기 기준일, license_compliance 및 release_bundle 계열 표본을 함께 갱신하고 변경 이력 날짜도 검토한다. 기존 소유자 승인 ID와 과거 감사문은 유지한다. 예정일 검사는 커밋을 만들지 않는다.
2. 승인된 깨끗한 체크아웃에서 `python -B scripts/check_candidate.py --commit <40자리 SHA>`로 HEAD와 커밋 날짜를 검사한다. 같은 SHA의 Windows와 Linux에서 기존 검증 번들을 각각 build.bat --release와 bash build.sh --release로 생성한다. 두 환경의 기존 output에 개인 파일을 두지 않는다.
3. CI는 각 소스 아카이브를 같은 커밋의 git archive와 대조하고 독립된 임시 폴더에 풀어 아래 소스 검사를 수행한다. Linux의 `--archive output/aihack-0.4.0-source.tar.gz` 또는 Windows의 `--archive output/aihack-0.4.0-source.zip`을 2번 명령에 추가하면 된다. Windows 제품 작업은 양 OS 작업과 병렬로 같은 SHA에서 두 제품 ZIP과 소스 ZIP·체크섬을 만든다. 출처가 다른 두 실행의 결과를 섞지 않는다.
4. 정식 재감사 자료에 SHA, Git 커밋 날짜, CI 실행 URL, OS별 verified 아티팩트와 windows-products 아티팩트, 내부·외부 SHA256SUMS, 후보 고지 검토 및 별도 장비 증거를 연결한다. GitHub Actions 실행과 독립 R8 판정, 사용자 게시 승인은 별도 단계다.

## A58-DBG-01 · 검증 대상별 명령

- Git 저장소는 `bash scripts/r8_checkpoint.sh`를 사용한다. 치환 전 commit과 candidate_date 기호가 각각 하나여야 한다.
- 정식 소스 ZIP 또는 tar.gz는 먼저 신뢰된 체크섬을 검증하고 새 폴더에 풀어 그 루트에서 `bash scripts/r8_checkpoint.sh --export <40자리 SHA> YYYY-MM-DD`를 실행한다. 날짜와 SHA는 검토자가 승인한 커밋 기록에서 가져온다.
- 미리보기는 별도로 기록한 전체 식별자와 날짜로 `bash scripts/r8_checkpoint.sh --preview WORKTREE-<64자리 해시> YYYY-MM-DD`를 사용한다. 미리보기와 정식 식별자는 서로 교환할 수 없다.
- Python 3.11 이상과 Bash가 필요하다. Windows에서 메타데이터만 확인할 때는 `python -B scripts/verify_export.py`에 같은 옵션을 준다. 기호를 수동으로 복원하지 않는다. 메타데이터 확인만으로 원본 파일 전체나 배포 권한을 인증할 수 없다.

## 후보별 고지 검토 기록

기술 검토 기준은 패키지 입력과 실제 동봉 본문의 대응이다. Classic의 Cargo 187건, Desktop의 Cargo 255건과 npm 10건을 기준으로 새 후보에서 다시 대조한다. npm은 비개발 의존성 집합이고 Cargo에는 빌드 의존성이 포함된다. Desktop의 MPL-2.0과 복수 라이선스, 로더 SDK 조건, 글꼴 고지 및 별도 소스 제공 범위는 검토자가 판단해 서명할 항목이다.

- 글꼴은 Cinzel 5.3.1의 Latin 600, IBM Plex Mono 5.3.2의 Latin 500, Inter 5.3.2의 Latin 400·600이다. 로컬 Vite 산출물의 WOFF·WOFF2 총 8개가 설치된 Fontsource 원본과 일치했다. 각 패키지의 OFL-1.1 본문과 저작권 표시를 확인한다.
- SDK 로더의 LICENSE와 NOTICE는 Microsoft 원본의 바이트를 보존한다. Desktop ZIP의 THIRD-PARTY-NOTICES.txt에서 두 본문을 확인한다. 설치 프로그램은 별도로 출처와 서명을 확인한다.
- 후보 날짜·커밋, 검토자, 검토일, 확인한 원문 해시, 미결 항목 및 보완 결과는 아직 미확정이다. 프로젝트 소유자의 기존 NGPL 방향 승인과 구분한다. 외부 게시 판단은 최종 재감사 뒤에 한다.

Windows 개발 장비의 Git Bash에서 python3는 WindowsApps 별칭으로 종료 코드 49를 반환하고 python은 3.14.3을 실행했다. Windows 후보 검사에는 Git 설치의 Bash를 사용하고, 내보내기 검사에서는 Python 3.11 이상으로 실제 실행되는 명령을 선택한다.

## 설치 등록이 남은 손상 상태 · 2026-12-13

후보 a3f0744의 격리된 Windows Server 2022 Desktop Experience 평가판에서 런타임이 없는 상태의 안내와 종료 1, 실제 오프라인 설치, 두 제품의 1→2→3턴 교환을 확인했다. WebView2 159.0.4402.55의 등록을 유지하고 VM에서 실행 파일만 일시 격리하면 안내 없이 종료 101이 발생했다. 원본과 3턴 저장은 보존했다. 이 후보의 게시를 보류한다.

Tauri 2.13.0은 Ready 이벤트에서 setup 콜백의 오류를 panic으로 처리한다. 기존 버전 조회 이전 실패와 구분해 실제 초기화 콜백의 실패 회귀를 추가한다. 콜백 내부에서 네이티브 안내 후 종료 1로 처리하고, 격리된 Windows에서 동일 손상·파일 복원·재시작·저장 해시를 확인한다. 게임 규칙은 유지한다.

## 2026-12-14 · 원격 실행기와 후보 날짜

첫 후보 GitHub 실행 49116637186에서 Windows UI 28건이 각각 90초 동안 격리 프로필의 포트를 얻지 못했다. 그 로그에는 설치 상태가 없어서 원인을 런타임 부재로 단정하지 않는다. Windows 호스팅 실행기에서 WebView2 등록과 실행 파일을 먼저 확인하고 없으면 Chocolatey의 webview2-runtime 159.0.4402.55로 준비하고 설치된 Microsoft 서명을 확인한다. 패키지의 x64 설치 파일 SHA-256은 실환경에서 확인한 00e9d4b9a1fc262393234092f4aa5ec565479caed2801d2df01634a7429674eb와 같다. 실제 창 하나가 기동하는지 먼저 확인하고 전체 검사를 실행한다. 6ea86be 개발 장비 일괄 검사에서 discovery가 14턴에서 멈췄고 단독 재실행은 통과했다. 입력 재전송 없이 각 단계의 실제 메뉴와 턴을 기다린다.

후보 날짜가 14일로 넘어가 고지 기간 및 ID와 검사를 동기화한다. 두 OS와 Desktop 작업을 병렬 실행하고 같은 SHA의 세 검사 결과가 모두 성공해야 게시 검토가 가능하다. 기존 VM의 실환경 검증은 6ea86be의 EXE 해시 기준이다. 후속 SHA에서 제품 소스와 EXE 동일성을 따로 대조한다. 기존 소유자 승인과 외부 게시 보류는 유지한다.

실행 49126180280의 Windows 러너는 WebView2 158.0.4370.61 설치를 확인한 후에도 포트 파일 대기에서 실패했다. 호스팅 환경은 매 실행마다 사용자 임시 폴더에 별도 프로필을 만들고 OS가 할당한 루프백 포트의 CDP 응답과 앱의 실제 창을 차례로 확인한다. 로컬 기본 포트 파일 검사와 첫 줄 종결 회귀는 유지한다. 공통 제품 코드나 런타임의 보안 설정을 바꾸지 않는다.

## 최종 배포 범위 · 2026-12-14 사용자 지시

Windows 11 x64 일반 소비자 환경의 게임 컴파일·실행과 릴리즈를 우선한다. 향후 다른 플랫폼도 명시한 일반 환경만 대상으로 삼는다. Linux는 기존 빌드 호환성만 유지한다. 별도 VM 반복 설치나 외부 런타임 자체의 복구를 매번 요구하지 않는다.

GitHub 실행 49128198976에서는 WebView2 158과 AIHack 창·프로필이 존재하고 창이 응답했지만 루프백 디버깅 연결이 실패했다. 로컬 Windows에서 같은 연결 방식의 E2E 31건은 성공했다. 원격 검사 실패 기록은 유지한다. 호스팅 CI에서는 실제 제품 ZIP을 열어 내부 해시와 빌드 EXE를 대조하고 고유 프로필과 정상 제목의 응답 창, 정상 종료를 요구한다. 오류 대화상자·기한 초과·비정상 종료는 실패다. 게임 키·화면 검사는 디버깅 연결이 가능한 로컬 Windows로 분리한다. 같은 SHA에서 npm run test:e2e, P9 양방향 교환과 ZIP 단독 실행 로그를 독립 감사에 연결한다. 세 CI 작업 및 독립 감사가 완료된 후보만 게시한다.
## 2026-12-17 · GP 통합 재감사 후보

[감사 91 시정](audit/audit_report_91_remediation.md) 범위는 0.4.0 후보 브랜치의 고정과 검증이다. 소유자 승인 ID는 유지하고 변경 고지 종료일을 17일로 한다. SHA별 원문·메타데이터·세 CI 및 산출물은 별도 기록으로 남긴다. 기존 태그·정식 릴리즈를 변경하지 않는다. 게시 여부는 독립 재감사 후 별도로 결정한다.
