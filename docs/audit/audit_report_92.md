# AIHack 감사 92 · 통합 감사 91 독립 재감사 #1

2026-12-17 02:03 KST · Windows 11 x64 26300 · WebView2 159.0.4402.55 · 0.4.0

**기술 판정 PASS WITH KNOWN RISKS · 감사 91 HOLD 해제 · 검증한 CI 제품 세트에 한해 릴리즈 GO.** [감사 91](audit_report_91.md)의 Major 6건과 Minor 1건을 종결한다. 신규 차단 항목은 없다. 게시 여부는 소유자가 별도 결정한다. 이번 감사에서 병합·커밋·태그·게시를 수행하지 않았다.

## 1. 대상과 기준

- [후보 커밋](https://github.com/Yupkidangju/AIHack/commit/ade2ed5926de6347330e507b4ef69f18a7ca989a) `ade2ed5926de6347330e507b4ef69f18a7ca989a` · `codex/gp-integration-91`. 시작 시 및 증거 봉인 직전 작업 트리가 깨끗했다. 이 보고서는 검증 후 생성한 별도 기록이다.
- [시정 보고](audit_report_91_remediation.md), [spec](../../spec.md), [배포 범위](../V04_RELEASE_CANDIDATE.md), [품질 CI](../../.github/workflows/ci.yml), [제품 CI](../../.github/workflows/desktop.yml), [감사 표준](../../AI_AUDIT_DOC_STANDARD.md) §3.1·16·18과 AGENTS.md §4·16을 적용했다. 한 감사자의 독립 기술 판정이다. 다른 감사자와의 합의나 게시 권한을 추정하지 않는다.
- [최초 후보 실행](https://github.com/Yupkidangju/AIHack/actions/runs/49840883825)의 실패는 유지한다. 5441a3d → ade2ed5의 차이는 감사 91 로컬 전용 ZIP을 일반 경로 표기로 바꾼 한 줄과 시정 경위 추가다. 원 보고서 전문은 첫 커밋에 남아 있다. 최종 SHA에서 깨끗한 체크아웃의 문서 링크 검사가 통과했다.
- 감사 91 증거 ZIP 95개 및 코더 시정 ZIP 402개 항목의 SHA-256·CRC, 시정 입력 401개, 동일 후보의 명령 26개에 대한 로그 해시와 성공 상태를 대조했다. 수정 전 기준 244파일과 비교해 시정 과정에서 게임 런타임·세이브 형식 변경을 발견하지 못했다. GP-1~14 단계별 PASS와 A50-CAT-01 종결을 유지한다.

## 2. 원 지적별 판정 · Re-audit #1

|ID|심각도|판정|확인한 근거|
|---|---|---|---|
|A91-DBG-01|Major|Verified|구매·기도 기본 생성 및 구판 표본 복원, 실제 후속 행동|
|A91-DBG-02|Major|Verified|CI Desktop 원 실패 7건과 초점 중단 1건 통과, 변형 7건 거절|
|A91-DBG-03|Major|Verified|GP-7 낡은 토큰 거절 유지, 전체 대상 Clippy 성공|
|A91-DBG-04|Major|Verified|레지스트리 130·132·133개 단계별 독립 해시 검산|
|A91-DOC-01|Minor|Verified|현행 53행과 로드맵·spec·코더 지시 일치|
|A91-REL-01|Major|Verified|동일 SHA의 세 CI와 집계 작업, 두 OS 검증 번들·Windows 제품·소스·실행 확인|
|A91-REL-02|Major|Verified|17일 허용, 18일 거절, 이전 SHA 거절과 실제 내보내기 확인|

## 3. Pass 1 · 게임 동작과 저장

**복원과 후속 행동.** [구매·기도 검사](../../tests/audit60_remediation.rs)의 resume_checked는 직렬화에서 제외한 AttackProfile.name 때문에 발생한 오탐을 제거했다. 전체 저장 JSON 바이트, 리비전, 관측 및 공개 화면을 각각 동등 비교한다. 복원한 세션으로 다음 구매·기도를 실행한다. AIHACK_A60_DIR·AIHACK_A61_DIR이 없는 기본 경로 14건과 원래 표본 지정 경로 14건을 다시 실행해 모두 통과했다. 보유 금액·소지 무게·영수증 및 잘못된 운 변화 거절 단언을 유지했다.

**저장 세대 구분.** [새 저장 계약](../../apps/aihack-desktop/tests/save-contract.mjs)이 구판 원본 해시와 신규 필드만 더한 구조를 먼저 검사한다. [별도 Rust 입력](../../tests/candidate_saves.rs)으로 다시 생성한 시드 42 기사 저장과 감사 91에서 고정한 해시가 일치했다.

|정책|실측 바이트|SHA-256|
|---|---:|---|
|수동 F3 1턴 · journal 추가|1,950,391|`e70df759983df29e2efb33a0af68800bae2e78b19ff240cefda1e0c39924dc76`|
|기본 장비 4턴 · journal·world.abilities 추가|1,952,804|`20f54a6cab9ea66a41e51688bef4ea59f0f9293051d8cad7cae8e29ebb5fbae7`|

- CI Desktop으로 [양 슬롯 충돌](../../apps/aihack-desktop/tests/audit54.mjs), [빈 슬롯 2건](../../apps/aihack-desktop/tests/audit55.mjs), [자동 획득과 초점 중단](../../apps/aihack-desktop/tests/gp9.mjs)을 실행했다. 총 8/8 통과했다. 직접 입력·키보드 목록·버튼 3개 저장이 Rust 4턴 파일과 바이트 단위로 일치했다. 초점을 옮긴 대조군은 3턴에 멈췄다.
- 두 정책 각각 구판을 신규로 제출하거나 conduct.known을 false로 바꾸면 구조 검사가 거절했다. 장비 정책의 조우 전 awakened=true 역시 거절했다. 두 정상 JSON에 공백 1바이트만 추가하면 구조 비교 후 직렬화 해시에서 거절됐다. 정상 2개와 음성 대조 7개로 검출 범위를 구분했다.
- [GP-7](../../tests/gp7.rs)의 19건이 통과했고 기존 토큰 재사용 거절도 남아 있다. [레지스트리](../../crates/aihack-content/tests/registry.rs)는 몬스터 95·레벨 정의 2를 유지하며 FNV-1a를 별도 계산한다. 기존 130종 `ff431c962a7c5861`, GP-11 장비 포함 132종 `9522d7d47d174a8e`, GP-14 안장 포함 133종 `8204764a18a63214`를 검사한다. 감사 91 독립 계산과 일치했다.
- [기능 원장](../gameplay/GP-8_14_scope.csv) 53개 ID가 [조사표](../gameplay/GP-7_commands.csv) 129행의 대응 기능과 일치한다. GP-9~14 각 3·8·11·16·8·7행이 감사 80·82·84·86·88·90의 단계 판정을 참조한다. [A50 원장](../gameplay/A50_CAT_01.csv)은 24종 × 3축 PASS다. [로드맵](../GAMEPLAY_EXPANSION_ROADMAP.md), [핸드오프](../CODER_HANDOFF_GAMEPLAY_REWORK.md), [감사 계획](../../audit_roadmap.md), [구현 요약](../../IMPLEMENTATION_SUMMARY.md)에 감사 90 종결이 반영됐다.

## 4. Pass 2 · 검증 범위와 재현

|근거|결과|
|---|---|
|코더 원본 로그 재집계|워크스페이스 130개 대상 888/888, 일반 실창 108/108. 무시·건너뜀 0. 자식 필터 실행 중복 제외|
|동일 SHA의 별도 근거 재사용|Desktop Rust 5건, GP-14 기본 7경로·감사 89 시정 6경로, 648턴 재개, 로컬 P9·패키지·검사기|
|감사자가 직접 실행|Rust 원인 관련 35건, 구판 표본 14건, P9 대조군 4건, 전체 대상 Clippy, CI 실창 8건, 제품 ZIP 단독 실행, CI 실행 파일 간 P9|
|GitHub 직접 확인|[49843570700](https://github.com/Yupkidangju/AIHack/actions/runs/49843570700) · Windows·Ubuntu 품질 검사와 Windows 제품 검사, 최종 candidate 모두 success|

전체 회귀 수치는 같은 SHA의 실행 기록을 검산한 결과다. 재실행한 표본은 중복 가산하지 않았다. [Windows 제품 아티팩트](https://github.com/Yupkidangju/AIHack/actions/runs/49843570700/artifacts/17023981589)의 Classic과 Desktop, [Windows 검증 번들](https://github.com/Yupkidangju/AIHack/actions/runs/49843570700/artifacts/17024374078)의 Headless로 교환 시험을 구성했다. 시험기만 로컬 빌드다.

[P9 교환](../../apps/aihack-desktop/tests/exchange.mjs)은 Classic→Desktop→Classic과 역순 각 9지점, Headless 전체 재생과 재개가 일치했다. 비정상 6개는 파일과 현재 상태를 보존하며 거절했다. landing·terminal·v1·v3 정상 4개는 양 UI에서 재개됐다. [단독 실행](../../scripts/check_portable.py)은 별도 작업 폴더·System32 PATH에서 Classic 1턴 → Desktop 2턴·재실행 → Classic 3턴을 통과했다. WebView2 모의 누락·손상·설정 실패 시 안내·종료와 저장 미생성도 확인했다.

## 5. Pass 3 · 후보 식별과 배포 무결성

GitHub에서 후보 SHA의 push 실행 및 작업 4개와 아티팩트 3개의 ID·크기·SHA-256을 조회했다. 보관한 Actions 원본 ZIP 3개가 원격 digest와 일치했다. [Linux 검증 번들](https://github.com/Yupkidangju/AIHack/actions/runs/49843570700/artifacts/17023822421)과 Windows 검증 번들의 내부 8개씩을 검산했다. Windows 검증 번들의 소스 ZIP은 제품 소스와 바이트가 일치했다. Linux 소스와 대조한 674개 파일 중 619개는 줄바꿈만 달랐다. 기준 main 대비 변경 264개가 모두 포함됐고 정책상 제외되는 이전 포트 폴더는 없다.

**게시 검토 대상은 다음 CI 세트로 고정한다.** [제품 작업](https://github.com/Yupkidangju/AIHack/actions/runs/49843570700/job/153583362901)의 외부 아티팩트 SHA-256은 `e72e29c629177ced48c26e5c50628e2c8aff1584d102b594d4d4fb8bea7c12d7`이다.

|파일|SHA-256|
|---|---|
|aihack-0.4.0-classic-windows-x64.zip|`4127f640b177fdddf7e6b0da3074b577653cb00d690eb4cfdfc030c77d7991d8`|
|aihack-0.4.0-desktop-windows-x64.zip|`52f56973c35c8cadeb842331c97f8ff26cd1cb3d9b73de85f87f9a8dec2fd8e7`|
|aihack-0.4.0-source.zip|`26324b16e06dc35616cbcdcbdabbe4f80f40a73065c7c5be18f5f8065e32afd6`|
|SHA256SUMS|`456863048c6c9e33d09a79f4022094707d724a1438e3567c9780c7310b2c6464`|

- 로컬과 CI 제품 ZIP 내부에서 EXE와 해당 체크섬만 달랐다. 고지·안내·라이선스 파일은 일치했다. [고지](../../MODIFICATIONS.md) 종료일과 ID는 2026-12-17, AIHACK-MODIFICATIONS-2026-12-17-01이다. [소유자 기록](../../PROJECT_OWNER_LICENSE_APPROVAL.md)의 기존 승인 ID는 유지한다. 기술 검토 범위는 문서와 산출물의 정합성까지다.
- [후보 검사](../../scripts/check_candidate.py)가 17일과 현재 커밋을 허용하고 18일 및 이전 후보 SHA를 거절했다. [제품 검사기](../../scripts/inspect_candidate.ps1)에 정확한 manifest 해시를 주면 성공했고 한 글자를 바꾸면 Untrusted SHA256SUMS로 거절했다.
- **시간대 대조** · 로컬 기본 KST에서 CI ZIP을 직접 재검사하면 Git이 생성한 ZIP의 시각 필드가 달라 byte-identical 검사에서 거절됐다. Git 하위 프로세스의 TZ를 UTC로 맞춰 전체 ZIP SHA-256을 재현했고 공식 --archive 및 R8 --export도 성공했다. KST-9에서는 로컬 ZIP이 재현됐다. ZIP 해시 검사를 완화하지 않았다.

## 6. 재현 절차와 증거

감사 보고서가 추가되기 전의 깨끗한 후보 체크아웃에서 수행한다. 아래의 $a는 보존한 감사 실행 경로다. 새 실행은 별도 배치를 사용한다.

```powershell
$a = "$PWD/target/v04/integration/audit92"
$sha = "ade2ed5926de6347330e507b4ef69f18a7ca989a"
$env:CARGO_TARGET_DIR = "$PWD/target/v04-p1"
$env:CARGO_PROFILE_TEST_DEBUG = "0"
$env:CARGO_PROFILE_TEST_INCREMENTAL = "false"
$env:AIHACK_A60_DIR = $null
$env:AIHACK_A61_DIR = $null
$opt = @("--config","profile.test.package.aihack-runtime.opt-level=1","--config","profile.test.package.aihack-core.opt-level=1")
cargo test --locked @opt -p aihack --test audit60_remediation --test candidate_saves --test gp7 -p aihack-content --test registry --no-fail-fast
cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings
python -B scripts/check_candidate.py --date 2026-12-17
python -B scripts/check_candidate.py --date 2026-12-18
$env:TZ = "UTC"
python -B scripts/check_candidate.py --commit $sha --archive "$a/ci/aihack-0.4.0-source.zip"
$env:AIHACK_TEST_CDP = "loopback"
python -B scripts/check_portable.py "$a/ci" --engine target/v04-p1
$env:CARGO_TARGET_DIR = "$a/web"
$env:AIHACK_PROFILE = "release"
$env:AIHACK_TEST_BATCH = "recheck-" + [guid]::NewGuid()
node --test --test-concurrency=1 --test-name-pattern='conflict-reload|one-empty|empty-alternate|gp9-(pickup|keys|button|user-focus)' apps/aihack-desktop/tests/audit54.mjs apps/aihack-desktop/tests/audit55.mjs apps/aihack-desktop/tests/gp9.mjs
```

18일은 거절이 정상이다. P9는 새 AIHACK_P9_CAPTURE 폴더에 엔진 대상의 `cargo test --locked @opt -p aihack --test v04_p9 -- --nocapture`로 대조군을 만든다. AIHACK_P9_BIN과 CARGO_TARGET_DIR을 모두 `$a/web`으로 지정해 별도 배치에서 `node apps/aihack-desktop/tests/exchange.mjs`를 실행한다.

- 코더의 후보 검증서는 `target/v04/integration/fix91/ade2ed5926de6347330e507b4ef69f18a7ca989a/CANDIDATE_REVIEW.md`다. 원본 묶음은 같은 폴더의 ci 하위에 있다.
- 감사 92 보존본은 `.antigravity/archive/20261217-ade2ed5926de-Integration-Audit92/evidence.zip`이다. 57개 항목의 CRC와 바이트를 재검사했다. SHA-256은 `0f4e793e537d4e478fd9fd911dbb5525bf0f0168e69f48471654135985ab9b2e`다. github.json, products.py, bundles.py, proof.py, 원본 실패별 실행 로그 및 coder/ 재사용 근거를 구분했다. 외부 체크아웃에서 존재하지 않는 경로는 일반 텍스트로 표기한다.

## 7. 잔여 위험 및 최종 판정

- 배포 소스만 풀면 이전 포트 참고서를 가리키는 감사 35 및 CODER_HANDOFF_P7_TO_P13의 개발 문서 링크 2개가 열리지 않는다. 제외 정책과 충돌하는 개발 문서 참조이며 제품 안내 및 빌드 입력은 정상이다. 추후 문서 정리 시 저장소 전용 참조임을 표시할 수 있다. 현재 후보를 다시 만들 사유로 보지 않는다.
- 실물 101/103키·NumLock·IME는 사용자 결정대로 미검증 비차단 후속이다. 별도 VM 및 실제 WebView2 제거·복구는 이번에 수행하지 않았다. Linux 범위는 빌드 호환성이다.
- 미결 기술 차단과 신규 사양 질의는 없다. 후보·빌드·고지 범위가 달라지면 영향을 받는 검사와 해시를 새 SHA에 연결한다. 보고서 추가나 병합으로 만들어진 새 커밋에 이번 검증 결과를 자동 승계하지 않는다.

**독립 기술 재감사 PASS WITH KNOWN RISKS.** 위 세트는 0.4.0 정식 릴리즈에 사용할 수 있다. 게시 승인과 실행은 별도다.

## 8. Coder Handoff

```text
docs/audit/audit_report_92.md를 현행 계약·코드·CI 증거와 대조하세요.
감사 91의 7건은 종결됐습니다. 후보 ade2ed5926de6347330e507b4ef69f18a7ca989a와 CI 49843570700의 Windows 제품 ZIP 2개·대응 소스 ZIP·SHA256SUMS를 한 세트로 유지하세요.
후보나 산출물이 바뀌면 변경 범위와 동일 SHA 검증을 갱신하세요. 소유자 승인 전 병합·태그·게시는 보류하세요.
```
