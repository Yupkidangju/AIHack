# AIHack 빌드와 검증

R8/R9 [Audit 32](docs/audit/audit_report_32.md) · v0.3.0 [Audit 39](docs/audit/audit_report_39.md) 8e3e7eb Windows CONDITIONAL PASS · v0.4.0 UNVERIFIED · publication HOLD

[P0 · 2026-12-12](docs/V04_BASELINE.md) · [V04-P0~P10](IMPLEMENTATION_ROADMAP.md)

Rust 1.94.1 고정은 rust-toolchain.toml을 따른다. 루트에서 아래 명령을 사용한다. 실제 저장은 [README](README.md) 참조.

~~~text
cargo run --locked -p aihack-tui --bin aihack -- --seed 42
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --all-targets --locked
~~~

현재 build.bat / bash build.sh는 기존 검증 번들용이다. 작업 트리와 output을 보호하고 깨끗한 후보에서만 배포 빌드를 수행한다. Unix 0600과 Windows parent directory DACL을 구분한다. [P0 검사](docs/V04_BASELINE.md)는 실제 배포 빌드를 포함하지 않는다.

**소스 압축을 푼 경우** [대상별 R8 및 후보 검증](docs/V04_RELEASE_CANDIDATE.md)을 먼저 읽는다. Git 저장소에서는 bash scripts/r8_checkpoint.sh, 정식 소스에서는 bash scripts/r8_checkpoint.sh --export SHA YYYY-MM-DD, 미리보기에서는 bash scripts/r8_checkpoint.sh --preview WORKTREE-ID YYYY-MM-DD를 사용한다. 정식 빌드 스크립트의 clean Git 조건은 유지한다.

현재 Windows 11 x64 소비자용 배포에 집중한다. 호스팅 Windows는 잠금 빌드, 패키지 해시와 소스, 실제 배포 EXE의 정상 창 기동·응답·종료를 확인한다. 디버깅 연결이 필요한 npm run test:e2e, scripts/check-p9.ps1, scripts/check_portable.py는 동일 SHA의 로컬 Windows에서 수행한다. GitHub 실행기의 디버그 포트 접근 가능 여부를 게임 설치 조건에 넣지 않는다.

[P10 실행 절차와 검사 경계](docs/V04_P10_RELEASE.md)를 따른다. Windows 루트에서 python -B scripts/test_products.py → python -B scripts/package_products.py --preview → python -B scripts/check_portable.py 생성경로 순으로 검증한다.

정식 후보는 동일 커밋의 Classic ZIP(콘텐츠 내장 aihack.exe), Desktop ZIP(WebView2 사용, UI 내장 앱 EXE 목표), 대응 소스 ZIP과 SHA256SUMS다. 각 사용자 ZIP에 LICENSE·NOTICE·MODIFICATIONS.md·승인 및 RELEASE-METADATA·의존성 고지를 포함한다. 기존 검증용 Headless는 별도 유지한다. [출처](PROVENANCE.md)와 NGPL complete corresponding source, 신규 lock·빌드 스크립트·의존성 조건을 점검한다. legacy_nethack_port_reference는 제외한다. 루트와 Desktop의 Cargo.lock을 각각 cargo audit과 cargo audit --no-fetch -f apps/aihack-desktop/src-tauri/Cargo.lock으로 검사한다. 0.4.0 및 2026-12-17 변경 ID와 날짜·소스 검사 표본을 함께 적용했다. 게시 자동 실행은 제외한다.

## P9 저장 교환 재현

Windows x64에서 같은 소스의 세 release EXE를 사용한다. 루트에서 CARGO_TARGET_DIR을 target/v04-p1의 절대 경로로 지정하고 `cargo build --locked --release -p aihack-tui`와 `cargo build --locked --release -p aihack-headless`를 각각 실행한다. 아래 Desktop 절차의 빌드 대상은 target/v04-desktop의 절대 경로로 지정한다. 로컬 WebView2 및 npm 의존성이 필요하다.

루트에서 `pwsh -NoProfile -File scripts/check-p9.ps1`을 실행한다. 별도 빌드 위치는 -EngineTarget과 -DesktopTarget으로 지정한다. 감사 44 원본을 비교하려면 AIHACK_A44_DIR을 target/v04/P3/audit44-20261213의 절대 경로로 지정한다. 생략하면 동일 명령으로 생성한다. 매 실행은 target/v04/P9/exchange-* 아래에 새 저장과 대조군을 만들고 target/v04/P8/webview의 같은 실행명 아래에 화면을 남긴다. [교환 기준과 결과](docs/V04_P9_EXCHANGE.md)를 참고한다. 기존 npm run test:e2e는 별도로 실행한다.

## Desktop 개발 기준 · Tauri v2.13

2026-12-12 KST 공식 배포 기록과 레지스트리 메타데이터를 대조했다. P7은 Rust tauri 2.13.0과 tauri-build 2.8.0을 [독립 잠금 파일](apps/aihack-desktop/src-tauri/Cargo.lock)에 고정했다. P8에서 아래 프런트 버전과 로컬 CLI 2.13.0을 [npm 잠금 파일](apps/aihack-desktop/package-lock.json)에 고정했다.

|대상|확인한 호환 조건|
|---|---|
|[tauri 2.13.0](https://v2.tauri.app/release/tauri/) · [Cargo 메타데이터](https://index.crates.io/ta/ur/tauri)|Rust 최소 1.92, tauri-build ^2.8.0, tauri-runtime 및 tauri-runtime-wry ~2.13.0. [tauri-build 2.8.0](https://index.crates.io/ta/ur/tauri-build)도 Rust 1.92. 프로젝트 1.94.1 MSVC는 선언 하한 충족|
|[API](https://registry.npmjs.org/@tauri-apps/api/2.13.0) · [CLI](https://registry.npmjs.org/@tauri-apps/cli/2.13.0)|@tauri-apps/api와 @tauri-apps/cli 모두 2.13.0. [공식 동기화 지침](https://v2.tauri.app/develop/updating-dependencies/)대로 Rust tauri와 API minor를 맞춘다|
|[Vite 8.4.2](https://registry.npmjs.org/vite/8.4.2) · [plugin-react 6.3.1](https://registry.npmjs.org/@vitejs/plugin-react/6.3.1)|Node ^20.19.0 또는 >=22.12.0, 플러그인의 Vite 범위 ^8.0.0. 로컬 Node 24.22.1, npm 11.19.1|
|[React DOM 19.3.1](https://registry.npmjs.org/react-dom/19.3.1) · [TypeScript 7.0.2](https://registry.npmjs.org/typescript/7.0.2)|React 19.3.1은 peer ^19.3.1 충족. TypeScript는 Node >=16.20.0. 타입 검사와 Vite 빌드에서 대조|

[Windows 준비 사항](https://v2.tauri.app/start/prerequisites/)에 따라 Desktop 빌드 머신은 MSVC C++ 도구와 Windows SDK, WebView2를 점검한다. Node와 npm은 프런트 빌드 때만 사용한다. 로컬 WebView2 등록 버전은 159.0.4402.55이며 초기화 성공 여부는 별도다.

### 독립 빌드 계약

- apps/aihack-desktop/src-tauri는 독립 Cargo workspace와 Cargo.lock을 둔다. 루트 workspace에서 Desktop을 exclude하고 Desktop이 기존 crates/aihack-runtime을 path로만 참조한다. testing 기능과 루트 테스트 패키지를 제품에 연결하지 않는다. 공통 크레이트·Classic·Headless에 Tauri 의존성이나 프런트 빌드 훅을 넣지 않는다.
- 기존 Rust CI는 Node·Tauri CLI와 Desktop 전용 시스템 라이브러리 없이 루트에서 cargo build -p aihack-tui --release --locked 및 cargo build -p aihack-headless --release --locked를 각각 실행한다. 각 cargo tree -p 패키지명 --locked -e features에서 Tauri·wry·testing 유입을 검사한다. 기존 Linux 작업도 유지한다.
- 별도 Windows Desktop 작업에서 P7은 cargo test --manifest-path apps/aihack-desktop/src-tauri/Cargo.toml --locked로 명령 계약을 확인한다. P8부터 apps/aihack-desktop에서 npm ci → npm run typecheck → npm run build → npm run tauri build -- --no-bundle -- --locked → npm run test:e2e를 도입한다. npm의 tauri 스크립트는 프로젝트 로컬 CLI를 사용한다. [Vite 설정](https://v2.tauri.app/start/frontend/vite/)에 따라 frontendDist는 ../dist로 둔다. P8의 실제 사용자 화면은 빌드한 로컬 자산만 사용한다.
- 두 lock과 package-lock.json을 추적한다. 같은 후보 SHA의 공통 crate 경로·버전·콘텐츠 해시와 규칙에 영향을 주는 feature·전이 버전을 대조한다. 루트 CI만으로 Desktop 검증을 대체하지 않는다.

### P8 Desktop 개발·실행

루트 PowerShell에서 실행한다. 별도 Desktop 빌드는 Node 24 및 npm, Windows MSVC 도구, WebView2를 사용한다. npm은 로컬 CLI를 설치한다. frontendDist는 ../dist다. 깨끗한 체크아웃에서 Desktop Cargo 검사 전에 반드시 프런트를 빌드한다. Classic과 Headless는 기존 루트 빌드를 그대로 쓴다.

~~~powershell
./scripts/check-p7.ps1
cargo build --release --locked -p aihack-tui
cargo build --release --locked -p aihack-headless
$env:CARGO_TARGET_DIR = "$pwd/target/v04-desktop"
Push-Location apps/aihack-desktop
npm ci
npm run typecheck
npm run build
npm run tauri build -- --no-bundle -- --locked
npm run test:e2e
Pop-Location
$m = 'apps/aihack-desktop/src-tauri/Cargo.toml'
cargo fmt --manifest-path $m --all -- --check
cargo test --locked --manifest-path $m
cargo clippy --locked --manifest-path $m --all-targets -- -D warnings
& "$env:CARGO_TARGET_DIR/release/aihack-desktop.exe" --save-dir "$pwd/target/p8-local"
~~~

Desktop의 저장 충돌·잠금 검사는 실제 WebView2와 Windows PowerShell의 별도 파일 잠금 프로세스를 사용한다. 기존 파일은 Desktop에서 먼저 불러온 뒤 같은 슬롯에 저장한다. 슬롯 조회만으로는 외부 변경을 덮어쓸 수 없다.

Desktop 기본 저장 경로는 앱의 로컬 데이터 폴더 아래 saves다. Classic과 교환하려면 두 앱에서 같은 --save-dir을 명시한다. quick-save.json과 alternate-save.json은 각각 고정 잠금 파일을 쓴다. 앱이 실행 중일 때 .lock 파일을 지우지 않는다. 종료 후 남아 있는 파일 자체는 잠금 상태가 아니다. [Desktop 조작과 검사](docs/V04_P8_DESKTOP.md), [P7 계약과 검증](docs/V04_P7_SESSION.md) 및 [Windows CI](.github/workflows/desktop.yml)를 참조한다.

### Windows 포터블 판정

릴리즈에서는 Vite 자산과 콘텐츠를 내장하고 단일 앱 EXE를 빈 디렉터리에 복사한다. WebView2 Evergreen이 설치된 깨끗한 Windows x64에서 별도 개발 도구·서버·동봉 DLL 없이 기동·저장·재실행·로드·종료를 확인한다. PE 의존성과 실제 파일 접근을 대조한다. WebView2 자체의 프로세스와 프로필 쓰기는 허용한다. 앱 폴더가 읽기 전용이면 쓰기 가능한 사용자 저장 위치를 사용한다. 추가 DLL 또는 VC 런타임이 필요하면 단독 실행 판정을 보류하고 필수 파일·전제 조건을 명시한다.

[Microsoft 배포 지침](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution)과 [Tauri Windows 배포 옵션](https://v2.tauri.app/distribute/windows-installer/)을 따른다. WebView 생성 전 Evergreen 설치 여부를 점검하고 실제 초기화 실패도 처리한다. 미설치·손상 환경에서는 웹 화면에 의존하지 않는 오류 안내와 [공식 설치 경로](https://developer.microsoft.com/en-us/microsoft-edge/webview2/)를 제공한다. 온라인은 Evergreen Bootstrapper, 오프라인은 사전 확보한 독립 설치 관리자를 안내하고 자동 설치하지 않는다. 설치기용 webviewInstallMode는 포터블 EXE에 적용된다고 가정하지 않는다. 런타임 없는 환경의 완전 자립형 배포는 범위 밖이다.

<!-- V03-HISTORY -->

<details>
<summary>이전 원문 · 당시 상태와 계획은 작성 시점에 한정</summary>

# AIHack Build Guide v2

> Archive chain
> - Latest: `.archive/BUILD_GUIDE_archive_260715.md`
> - Previous: first archive
>
> 과거 Phase 빌드 절차와 hash 이력은 아카이브에 있다. 이 문서는 현재 실행법과 v0.3.0 target build contract를 구분한다.

문서 상태: active build contract
작성일: 2026-07-15
관련 Task: R1-1..R1-3, R4-1..R4-2, R5-1..R5-2, R8-1

## 1. 현재 상태

멀티 감사 2 실행법: `cargo run -p aihack-tui --locked -- --seed 42 --save-dir runtime/tui`.
P1–P3는 생성 화면 1/2/3으로 시작한다(Enter는 legacy). Headless 예: `cargo run -p aihack-headless --locked -- --seed 42 --role knight --turns 10 --policy wait-v1`. `--role`과 `--load`는 함께 쓸 수 없다. 현재 P13 24층 campaign 저장은 wire schema 4(`SAVE_SCHEMA_VERSION_V4 = 4`), 레거시 2층(`campaign = None`) 저장은 wire schema 1(`SAVE_SCHEMA_VERSION_V1 = 1`)을 사용하며 구형 V1 reader는 V2+/캠페인 파일을 거부한다. 미수정 P8–P12 8층 campaign V3 파일은 원본을 덮어쓰지 않고 메모리에서 24층 V4로 업그레이드해 재개하며(다음 저장 시 V4 기록), V2/손상/절단 세이브는 거부한다.
`--save-dir` 생략 시에도 `runtime/tui`이며 현재 작업 디렉터리 기준이다. 기존 capability `ArtifactStore`의 경로/권한 검증을 유지하고 저장 파일은 프로세스 종료로 삭제하지 않는다. 테스트 기본 `TuiApp::new`만 격리된 임시 저장소를 사용한다. root regression은 실제 renderer/dispatcher를 호출하기 위해 기존 workspace 버전과 같은 ratatui 0.30/crossterm 0.29 dev-dependency를 직접 명시한다.

| 항목 | 현재 working tree | v0.3.0 target |
| --- | --- | --- |
| Rust | `rust-toolchain.toml` 1.94.1 고정 | `rust-toolchain.toml` 1.94.1 |
| package | 7개 library/app package와 root compatibility facade | workspace, release 0.3.0 |
| edition/MSRV | edition 2021, rust-version 1.94 | edition 2021, rust-version 1.94 |
| UI | ratatui 0.30.x + crossterm 0.29 단일 계열 | 같은 계열 유지 |
| binary 선택 | TUI default-run `aihack`, headless는 `-p aihack-headless --bin` | 같은 이름 + default-run aihack |
| CI technical baseline | report 30 technical successor `ed02dbff3911194e1c4aaaf9b989e5bd41c1b80a`, [run `32733235414`](https://github.com/Yupkidangju/AIHack/actions/runs/32733235414), Ubuntu/Windows 각 19 success step과 actual platform bundle success 및 Report 31 독립 API 검증 | Verified |
| CI historical closure | report 31 summary lifecycle/FIN-F012; successor `8c042d48/32741917348` clean same-SHA 양 OS actual success | Report 32 independent Closed |
| CI current remediation | report 32 R32-DBG-F001/FIN-F015; 2026-08-25 Notice ID/period, full local 453 tests와 candidate `57d8108a` clean Windows actual bundle PASS | final same-SHA Ubuntu/Linux·Windows evidence와 후속 독립 PASS 전 program HOLD |
| script | locked, artifact fail-fast | locked, artifact fail-fast |
| long run | default `survival-v1`, absolute target `1..=1,000,000`, 조기 GameOver nonzero | 같은 계약 유지 |

현재 `cargo run --locked -- --seed 42`는 TUI binary를 선택한다.

## 2. 사전 준비

현재 검증:

```bash
rustc --version
cargo --version
cargo metadata --locked --no-deps --format-version 1
```

v0.3.0 구현 후 기대:

```text
rustc 1.94.1 (...)
cargo 1.94.1 (...)
```

필수 도구:

- Rustup 또는 Rust 1.94.1 toolchain
- Cargo
- Git
- Python 3: 양 OS 공통 source archive raw-entry/type/extraction 및 `ExpectedCommit` identity validator
- Bash: Linux script 및 로컬 audit
- PowerShell 또는 cmd: Windows script
- Windows test의 실제 ConPTY harness용 dev-only `portable-pty 0.9.0`(runtime/release binary dependency 아님)
- 전체 GitHub workflow/composite action YAML을 구조 순회하는 dev-only `saphyr 0.0.12`(runtime/release binary dependency 아님)
- `rg`: 문서·경계 audit
- `cargo-audit 0.22.1`: RustSec dependency advisory gate
- `cargo-deny 0.19.4`: license, source, duplicate dependency gate
- `sha256sum`, `grep`: R7 runtime content integrity와 Blocked reference gate

local LLM은 core build와 test의 필수 조건이 아니다. LLM integration test는 loopback mock server를 사용하고 외부 네트워크를 사용하지 않는다.

R6 dependency는 `reqwest = { version = "0.13.4", default-features = false, features = ["blocking", "json"] }`로 고정한다. HTTP loopback만 허용하므로 TLS feature를 넣지 않는다. `ClientBuilder::no_proxy()`, connect timeout 500ms, narrative total timeout 2000ms, decision/soft-adjudication total timeout 1500ms를 config/helper의 단일 상수에서 사용한다. v0.3.0 built-in runtime locale은 English이며 provider Unicode output은 검증 후 그대로 표시한다.

`aihack-runtime`의 default feature는 비어 있다. root `aihack` compatibility test host만 `testing` feature를 활성화해 C010 depleted-death helper를 사용하며, release binary를 만드는 `apps/aihack-tui`와 `apps/aihack-headless`는 이 feature 및 low-level mutating system을 활성화하거나 import하지 않는다.

## 3. 현재 빠른 실행

TUI:

```bash
cargo run --locked -- --seed 42
```

Headless:

```bash
cargo run --locked -p aihack-headless --bin aihack-headless -- --seed 42 --turns 100
```

headless의 `--turns`는 absolute accepted-turn target이다. long-run 품질 증거에는 `survival-v1`과 report의 `accepted_turns`, `final_hash`를 함께 사용한다.

현재 기본 검증:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --all-targets --locked
cargo build --workspace --all-targets --locked
cargo build --workspace --release --locked
```

## 4. R1 toolchain과 dependency 고정 결과

### 4.1 `rust-toolchain.toml`

R1-1에서 적용·검증한 값:

```toml
[toolchain]
channel = "1.94.1"
profile = "minimal"
components = ["rustfmt", "clippy"]
```

### 4.2 root package release baseline

R8 라이선스 결정과 version 동기화 후 baseline:

```toml
[package]
name = "aihack"
version = "0.3.0"
edition = "2021"
rust-version = "1.94"
default-run = "aihack"
license = "NGPL"
publish = false

[dependencies]
ratatui = "0.30"
crossterm = "0.29"
```

- 다른 dependency version은 R1에서 기능 변경 없이 lockfile 결과를 검증했다.
- crossterm duplicate 0건을 local gate로 확인했다.
- 2026-07-20 프로젝트 소유자의 파생물 분류에 따라 모든 workspace package에 `license = "NGPL"`과 version 0.3.0을 같은 변경 단위로 적용한다.
- `publish = false`는 crates.io 개별 배포로 whole-work source/notice 의무가 분산되지 않도록 유지한다.

검증:

```bash
cargo update -p ratatui --precise 0.30.2
cargo metadata --locked --no-deps --format-version 1
cargo tree -d
cargo check --workspace --all-targets --locked
```

첫 번째 명령은 이미 R1 구현에서 lockfile을 의도적으로 갱신할 때 사용했다. 이후 감사 세션에서는 실행하지 않는다.

## 5. R1 build script 계약

### 5.1 Linux

`./build.sh [--release] [--test]`:

1. `set -euo pipefail`
2. `--test`이면 `cargo test --workspace --all-targets --locked`
3. release면 untracked file을 포함한 Git worktree가 clean인지 확인하고 아니면 중단
4. debug면 `cargo build --workspace --all-targets --locked`
5. release면 `cargo build --workspace --release --locked`
6. 기존 `output/` root가 symlink/reparse가 아닌 workspace 직계 real directory인지 확인
7. workspace 내부에 `mktemp`로 예측 불가능한 fresh staging root를 생성하고 두 binary와 필수 문서를 새 file로 복사
8. exact release commit과 `candidate_date`가 적힌 `RELEASE-METADATA`와 `git archive` source를 staging에 생성
9. binary, notice, source archive의 `SHA256SUMS`를 생성
10. `scripts/verify_release_bundle.sh`로 root no-follow, expected single-link, archive 필수 파일, commit/date expansion, modification period, metadata exactness, checksum과 legacy 제외를 확인
11. verifier PASS 뒤 staging directory를 `output/`에 rename 승격하고 검증된 이전 generated output만 정리
12. 하나라도 실패하면 exit code 1과 staging 정리, 모두 통과하면 정확한 binary 경로 출력

`cp ... || true`와 stderr 폐기는 금지한다.

### 5.2 Windows

`build.bat [--release] [--test]`은 `scripts/release_staging.ps1`의 GUID fresh root와 directory promotion으로 같은 계약을 수행하며 release source는 ZIP으로 생성한다. 기존 output junction은 stage 생성 전에 실패하고 기존 expected-name hard link는 직접 쓰지 않는다. 필수 artifact:

```text
output\aihack.exe
output\aihack-headless.exe
output\LICENSE
output\NOTICE
output\MODIFICATIONS.md
output\PROJECT_OWNER_LICENSE_APPROVAL.md
output\RELEASE-METADATA
output\SHA256SUMS
output\aihack-0.3.0-source.zip
```

copy 실패 뒤 성공 메시지를 출력하면 R1 실패다. `scripts/verify_release_bundle.ps1`은 Linux verifier와 같은 fail-closed 항목을 검사한다: output path component reparse 부재, 열린 handle의 `GetFileInformationByHandle` single-link, required/non-empty artifact, source archive 필수 record, blocked legacy/target/output path, metadata exact value와 중복 key, exact candidate date의 modification period 포함, archive/output approval·modification record의 LF-normalized exact equality, SHA256SUMS의 정확한 file set·중복·hash 재검증이다.

Windows negative fixture는 legacy include, metadata mismatch/duplicate, wrong hash, zero-size artifact, duplicate checksum record를 각각 nonzero로 고정한다. 정상 bundle만 exit 0이어야 하며 `build.bat --release`는 checksum 생성 직후 이 verifier를 반드시 호출한다.

CI는 Ubuntu에서 `./build.sh --release` + `scripts/verify_release_bundle.sh`, Windows에서 `cmd /c build.bat --release` + `scripts/verify_release_bundle.ps1`을 실행한다. 따라서 두 runner 모두 clean checkout의 동일 commit에서 실제 배포 bundle과 대응 source archive를 생성하고 동일한 negative contract를 검증한다. R7/R8 승인·문서 checkpoint의 canonical 명령은 두 OS 모두 `scripts/r7_checkpoint.sh`, `scripts/r8_checkpoint.sh`이며 Windows에서는 Git Bash로 실행한다. platform bundle gate는 R7/R8 checkpoint를 대체하지 않는다.

### 5.3 현재와 target artifact

| 모드 | Cargo artifact | 배포 staging |
| --- | --- | --- |
| current debug | `target/debug/aihack[.exe]` | `output/aihack[.exe]` |
| current headless | `target/debug/aihack-headless[.exe]` | `output/aihack-headless[.exe]` |
| target workspace TUI | `target/debug/aihack[.exe]` | 동일 |
| target workspace headless | `target/debug/aihack-headless[.exe]` | 동일 |
| release | `target/release/*` | `output/*` |
| release source | release commit `HEAD` | `output/aihack-0.3.0-source.tar.gz` 또는 `.zip` |
| release evidence | commit-bound metadata와 owner/modification scope | `output/RELEASE-METADATA`, `PROJECT_OWNER_LICENSE_APPROVAL.md`, `MODIFICATIONS.md`, `SHA256SUMS` |

사용자 CLI와 artifact 이름은 workspace 추출 뒤에도 바꾸지 않는다.

## 6. R1 CI 계약

생성 파일: `.github/workflows/ci.yml`

trigger:

- `push`
- `pull_request`

matrix:

- `ubuntu-latest`
- `windows-latest`

job 순서:

```text
checkout
-> install Rust from rust-toolchain.toml
-> cargo metadata --locked
-> cargo fmt --all -- --check
-> cargo clippy --workspace --all-targets --locked -- -D warnings
-> cargo test --workspace --all-targets --locked
-> cargo build --workspace --release --locked
-> cargo audit
-> cargo deny check licenses bans sources
-> assert Cargo.lock unchanged
```

Linux와 Windows에서 command 의미가 같아야 한다. OS별 shell 차이 때문에 lockfile 검사 구현은 달라도 결과는 동일해야 한다.

CI tool 설치는 `cargo install --locked cargo-audit --version 0.22.1`과 `cargo install --locked cargo-deny --version 0.19.4`로 고정한다. `deny.toml`은 crates.io만 허용하고 license allowlist와 crossterm duplicate deny를 정의한다. exception은 crate, version, 이유, owner, 만료일을 가져야 하며 최대 90일이다.

현재 license exception은 `dependency-exceptions.json`의 `DEP-EXC-0001` 하나이며 `winx 0.36.4`의 `Apache-2.0 WITH LLVM-exception`만 허용한다. capability filesystem의 Windows backend에 필요한 shipped dependency이며 owner는 Dependency owner / Release manager, 만료일은 2027-02-20이다. `winx` 또는 `cap-primitives`/`cap-std`/`cap-fs-ext`/`cap-tempfile` version 변경 시 만료일 전이라도 machine checker가 실패한다. 다른 crate에는 이 exception을 확장하지 않는다.

`cargo test --locked -p aihack --test dependency_exception_gate`는 ledger, TOML AST로 parse한 `deny.toml`, exact resolved graph trigger 집합, dependency path와 현재 UTC 날짜를 함께 대조한다. comment decoy, deny table crate swap, trigger key 삭제, invalid calendar date, 미래 approval, expiry, version/path drift는 각각 실패해야 하며, 이 gate와 cargo-deny 0.19.4가 함께 PASS해야 dependency license gate가 닫힌다. `tests/build_contract.rs`는 dev-only `saphyr`로 `.github/**/*.yml|yaml`의 모든 mapping node를 순회해 local/docker action을 제외한 원격 `uses` ref가 40자리 commit인지 검사한다.

`dependency-duplicate-budget.json`은 cargo metadata에서 둘 이상의 version이 해석되는 family를 정확히 기록한다. owner는 Dependency owner / Release manager, shipped scope는 workspace all-target resolved graph이며 platform target/proc-macro, ConPTY와 YAML parser dev dependency도 포함한다. 현재 review date는 2026-08-24이고 dependency/target/dev-tool 변경 trigger를 필수 metadata로 둔다. 현재 budget은 24개 family이며 새 family, version 추가/제거, metadata 누락 또는 budget 초과는 `dependency_duplicate_gate`를 실패시켜 dependency review 없이는 조용히 확장되지 않는다.

## 7. R4 headless contract

target 명령:

```bash
cargo run --locked --release -p aihack-headless --bin aihack-headless -- \
  --seed 42 \
  --turns 1000 \
  --policy survival-v1 \
  --report runtime/reports/seed-42.json
```

flag contract:

| flag | type/default | validation and effect |
| --- | --- | --- |
| `--seed` | u64, default 42 | `--load`와 동시 사용 금지 |
| `--turns` | u64, default 1000 | absolute target turn, 1..=1,000,000 |
| `--policy` | wait-v1, survival-v1, replay-file; default survival-v1 | replay-file은 `--replay-in`이 있어야 함 |
| `--save` | optional normalized relative path | 성공 종료 뒤 semantic/16 MiB budget을 통과한 SaveDataV1만 atomic replace; 실패 시 exit 2와 기존 파일 보존 |
| `--load` | optional relative path | SaveDataV1 load, seed 대신 save seed 사용 |
| `--replay-in` | optional relative path | replay-file policy의 CommandIntent JSONL source |
| `--replay-out` | optional relative path | 이번 invocation의 ReplayLineV1 JSONL 기록 |
| `--report` | optional relative path | 기본 `runtime/reports/long-run-<seed>.json` |

`--turns`는 현재 CLI와 같이 final target turn이다. 새 session의 turn 0에서 `--turns 1000`이면 1000번의 `turn_advanced=true`가 필요하다. load turn이 400이면 target 1000까지 600번을 수행하며 report의 `accepted_turns`는 600이다. load turn이 target보다 크면 exit code 2다.

R34-DBG-F001 시정 범위: `TargetBeforeCurrent`는 wait/survival/replay-file 모두 입력 오류(exit 2)로 매핑한다. 동일 target은 0턴 성공(exit 0), 더 높은 target은 실제 진행이 필요하며 다른 runner 실패는 exit 1을 유지한다. 낮은 target에서는 failure report의 accepted/submitted가 0이고 입력 save/replay 및 지정된 save/replay 출력은 변경하지 않는다. 검증은 `cargo test -p aihack-headless --test target_exit_contract --locked`의 실제 binary 회귀로 한정한다.

2026-09-05 표적 검증: 수정 전 wait-v1/target1에서 기대 exit2 대비 실제 exit1을 재현했다. 수정 후 위 명령은 2 tests PASS: turn2 저장에 wait/survival/replay 각각 target1/2/3의 9개 조합, stderr/failure report·입출력 파일 보존, 별도 replay 부족 exit1을 검사했다. 감사 원문과 gameplay PASS 판정은 보존하며 전체 workspace 감사·CI·번들 검증은 재실행하지 않았다.

path flag는 repository `runtime/`의 마지막 component를 no-follow로 연 directory capability root로 사용한다. `.` component는 제거하고 absolute path, `..` 탈출, root 자체 symlink/Windows junction과 root 밖 link를 거부하며 실제 read/write/rename도 이 root handle 기준으로 수행한다. save는 같은 directory에 신규 임시 파일을 만들고 regular-file·single-link handle 검증, write/sync, atomic replace 순서로 처리하며 실패 시 기존 save를 보존한다. Unix는 mode `0600`과 replace 후 parent directory fsync를 수행한다. Linux의 root `Dir`가 O_PATH일 수 있으므로 같은 capability 아래 `.`을 read-only directory file로 다시 열어 sync 가능한 descriptor를 사용한다. Windows는 parent directory DACL 상속과 file sync/atomic replace를 보장 범위로 두므로 owner-only 또는 전원 손실 metadata 보장이 필요한 실행은 별도 OS 정책이 필요하다. replay 기록도 bounded read 후 atomic rewrite하며 final symlink/multi-link 파일을 거부한다. `--replay-in`과 `--replay-out`은 normalized path, Windows case와 열린 file identity 중 하나라도 같으면 exit 2이며 input bytes를 바꾸지 않는다.

`--turns 1,000,000` 허용은 save 가능성 보장이 아니다. event history 또는 pretty JSON이 save 예산을 넘은 상태에서 `--save`를 요청하면 headless는 typed resource error로 exit 2하고 기존 destination을 보존한다. v0.3.0은 증거 보존을 위해 event history를 자동 압축·삭제하지 않는다.

필수 stdout 한 줄:

```text
seed=42 policy=survival-v1 requested_turns=1000 accepted_turns=1000 submitted_commands=1000 final_state=Playing final_hash=0123456789abcdef
```

필수 report schema:

```json
{
  "seed": 42,
  "policy": "survival-v1",
  "requested_turns": 1000,
  "accepted_turns": 1000,
  "submitted_commands": 1017,
  "final_state": "Playing",
  "final_hash": "0123456789abcdef"
}
```

`policy` 값은 CLI ID와 같은 `wait-v1`, `survival-v1`, `replay-file`이다. runner 실패 report는 위 공통 필드에 `error`를 추가하며, error에는 실패 turn과 `submitted_commands`가 포함된다.

exit code:

- 0: 최종 turn이 requested target에 도달함(동일 target 재개는 accepted_turns=0)
- 1: accepted action 탐색 실패, replay 부족 또는 조기 GameOver
- 2: CLI/policy/path/save/replay/report 입출력 오류

`accepted_turns <= submitted_commands <= accepted_turns * 16`이어야 한다. reject 후 다음 legal candidate를 시도하므로 submitted 값은 accepted보다 클 수 있다.

report write 실패를 stdout 성공으로 숨기지 않는다.

## 8. R5 workspace build

target members:

```text
crates/aihack-core
crates/aihack-content
crates/aihack-ai-contract
crates/aihack-llm
crates/aihack-runtime
apps/aihack-tui
apps/aihack-headless
```

root `aihack` package는 `publish = false` compatibility facade와 `tests/**` host로 남는다. workspace `default-members`는 `apps/aihack-tui`이고 `default-run = "aihack"`은 TUI app manifest가 소유한다. 따라서 root의 `cargo run --locked -- --seed 42`와 명시적 `cargo run --locked --bin aihack -- --seed 42`는 같은 binary를 선택한다. Headless는 default member가 아니므로 package selector `-p aihack-headless`를 함께 지정한다.

root 명령:

```bash
cargo check --workspace --all-targets --locked
cargo test --workspace --all-targets --locked
cargo build --workspace --release --locked
cargo run --locked --bin aihack -- --seed 42
cargo run --locked -p aihack-headless --bin aihack-headless -- --seed 42 --turns 1000 --policy survival-v1
```

dependency 경계:

```bash
cargo tree -p aihack-core
cargo tree -p aihack-content
cargo tree -p aihack-llm
```

`aihack-core` tree에 ratatui, crossterm, reqwest 또는 다른 HTTP client가 나타나면 실패다.

## 9. Local LLM 개발 실행

local LLM transport의 기본값은 disabled다. 아래처럼 provider를 활성화하면 TUI에서 `G` narrative, `A` suggestion, `J` soft judgment를 요청하고, suggestion은 `Y`로만 적용하며 `N` dismiss와 `R` retry를 사용할 수 있다.

```bash
AIHACK_LLM_ENABLED=true \
AIHACK_LLM_ENDPOINT=http://127.0.0.1:11434/v1 \
AIHACK_LLM_MODEL=local-model \
cargo run --locked --bin aihack -- --seed 42
```

접근성 수동 matrix는 다음 실행 플래그를 사용한다. 기본 최소 terminal 계약은 60x24다.

```bash
cargo run --locked --bin aihack -- --seed 42 --high-contrast --reduced-motion
```

R6 PTY 실행 증거와 fixture/실제-model 구분은 `docs/R6_MANUAL_MATRIX.md`에 기록한다.

감사 재현용 fixture와 PTY smoke는 외부 provider 없이 다음 명령으로 실행한다.

```bash
scripts/r6_pty_matrix.sh
scripts/r6_pending_exit_smoke.sh
```

첫 명령은 80x24 success, 60x24 timeout/down, 120x36 stale 흐름을 검사한다. 두 번째 명령은 pending request 중 Q 종료에서 alternate/raw terminal 복원이 worker grace wait보다 먼저 수행되고 전체 종료가 bounded인지 검사한다. Python 표준 라이브러리, tmux, 현재 debug TUI binary만 사용한다.

허용 환경변수:

| 이름 | 기본값 | 검사 |
| --- | --- | --- |
| AIHACK_LLM_ENABLED | false | true/false |
| AIHACK_LLM_ENDPOINT | http://127.0.0.1:11434/v1 | host가 127.0.0.1, localhost, [::1] 중 하나 |
| AIHACK_LLM_MODEL | empty | enabled=true면 1..=128자 |
| AIHACK_LLM_CONNECT_TIMEOUT_MS | 500 | 100..=5000 |
| AIHACK_LLM_NARRATIVE_TIMEOUT_MS | 2000 | 100..=10000 |
| AIHACK_LLM_DECISION_TIMEOUT_MS | 1500 | 100..=10000 |
| AIHACK_LLM_MAX_CHARS | 240 | 1..=240 |

API key는 기본 local flow에서 요구하지 않는다. endpoint URL에 credential을 넣지 않는다.

## 10. Clean-room 감사

기존 `target/`을 지우지 않고 별도 target을 사용한다.

```bash
CARGO_TARGET_DIR=/tmp/aihack-audit-target cargo check --workspace --all-targets --locked
CARGO_TARGET_DIR=/tmp/aihack-audit-target cargo test --workspace --all-targets --locked
CARGO_TARGET_DIR=/tmp/aihack-audit-target cargo build --workspace --release --locked
```

이 명령은 기존 `target/`과 분리된 clean-room target에서 현재 전체 workspace를 검사한다.

## 11. 런타임 산출물

```text
runtime/
  saves/
    *.json
  replays/
    *.jsonl
  reports/
    seed-*.json
  logs/
    aihack.log
```

- `runtime/`은 Git 추적 대상이 아니다.
- save/replay schema v1은 R8까지 유지한다.
- LLM prompt, response body, API credential은 save/replay/report에 기록하지 않는다.
- deterministic test는 고정 fixture path를 사용하고 사용자 runtime을 덮어쓰지 않는다.

## 12. 실패 진단 순서

1. 실패 명령을 그대로 한 번 재현
2. `rustc --version`, `cargo metadata --locked`, `cargo tree -d` 확인
3. 실패 test 하나만 `--exact --nocapture`로 실행
4. clean target에서 재실행
5. 첫 표적 수정이 실패하거나 version behavior가 의심될 때 공식 Rust/crate 문서 확인
6. 같은 실패를 세 번 반복하지 않고 오류, 변경, 남은 가설을 기록

## 13. 릴리즈 체크리스트

R7 engineering gate:

```bash
cargo test -p aihack --locked --test provenance_manifest
cargo test -p aihack --locked --test nethack_367_compat
cargo test -p aihack --locked --test golden_phase8_rules
scripts/r7_checkpoint.sh
! rg -n "legacy_nethack_port_reference" Cargo.toml crates apps src \
  --glob '*.toml' --glob '*.rs'
```

앞의 세 Cargo test PASS는 R7 engineering evidence다. `scripts/r7_checkpoint.sh`는 `PROVENANCE.md`의 모든 runtime record와 NH367 record 10개가 승인 근거를 갖춘 `Approved`인지 확인한다. `docs/provenance/*.sha256`과 checksum 대상 `crates/aihack-content/src/data/**/*.toml`은 Git checkout에서 LF로 고정하며 checkpoint는 외부 manifest fixture의 CRLF도 검증 전에 LF로 정규화한다. 따라서 Windows 실제 checkout과 CRLF 회귀 fixture가 모두 같은 checksum coverage·drift 판정을 가져야 한다. 2026-07-20 프로젝트 소유자의 approval authority/evidence 반영 후 이 checkpoint는 PASS해야 한다.

R7 validator는 script가 위치한 repository만 검사하며 inherited environment로 root를 바꿀 수 없다. root distribution license와 packaging은 R8 소유이므로 R7 결과만으로 외부 배포할 수 없다.

R8 fail-closed preflight:

```bash
cargo test -p aihack --locked --test release_gate
scripts/r8_checkpoint.sh
```

R8 checkpoint도 script-relative canonical repository만 검사한다. 승인된 완전 fixture는 PASS(exit 0), R7 approval·0.3.0 version·whole-work NGPL 또는 release metadata가 빠지면 HOLD(exit 1), LICENSE checksum·NOTICE/source packaging 계약·dependency version·archive chain이 손상되면 FAIL(exit 2)다. HOLD/FAIL에서는 release artifact를 게시하지 않는다.

Linux/Windows release verifier는 fresh staging 또는 승격된 `output/` root와 expected file의 link authority를 먼저 검사하고, top-level actual entry를 선언된 platform binary 2개, `LICENSE`, `NOTICE`, `MODIFICATIONS.md`, `PROJECT_OWNER_LICENSE_APPROVAL.md`, `RELEASE-METADATA`, platform source archive, `SHA256SUMS`의 exact set과 비교한다. extra file/directory, symbolic link, hard link 또는 Windows reparse point가 하나라도 있으면 checksum 내용과 무관하게 FAIL이다. build는 기존 output inode에 쓰지 않고 verifier PASS stage만 directory 단위로 승격한다.

- [x] R1~R7 engineering 단계 완료, R7은 license review가 이관된 `PASS WITH KNOWN RISKS`
- [x] R8 fail-closed preflight와 canonical-root 회귀 테스트
- [x] R8 런칭 전 SC-LICENSE-01과 distribution license 로컬 gate PASS
- [x] `cargo fmt --all -- --check`
- [x] `cargo clippy --workspace --all-targets --locked -- -D warnings`
- [x] `cargo test --workspace --all-targets --locked` — 전체 PASS (테스트 수는 회귀 추가에 따라 변동)
- [x] `cargo build --workspace --release --locked`
- [x] seed 42, 7, 1234 accepted turn 1000
- [x] save/load/replay v1 hash equality
- [x] provider disabled/timeout/stale에서 core hash 불변
- [x] provenance Unknown/Blocked runtime 자산 0건
- [x] Cargo/README/CHANGELOG 0.3.0 동기화
- [x] deterministic PTY core flow와 success/timeout/stale/down/pending-exit matrix PASS
- [x] Linux/Windows CI green — Actions run `32034295607`, commit `41a1b63f11a57a671b0f705883431dab24298b5a`
- [x] `cargo audit` vulnerability 0건
- [x] `cargo deny check licenses bans sources` PASS
- [x] 프로젝트 로컬 cargo-deny 0.19.4 `licenses`, `bans`, `sources` 실제 PASS — winx 0.36.4 한정 exception
- [x] report 20 문서 시정 독립 재감사 PASS — `audit_report_21.md`
- [x] report 23/24 시정 재감사와 same-SHA CI — `audit_report_24.md`, Actions `32107862171`
- [x] `docs/audit/audit_report_25.md` 시정 전체 gate·clean same-SHA CI — 부분 evidence `b732c42d`, Actions `32650404618`
- [x] `docs/audit/audit_report_26.md` malformed save/alias/producer/modal/release/date/P1 표적 회귀 GREEN
- [x] report 26 최종 verifier fix와 clean same-SHA Ubuntu/Windows actual bundle — `1e84a94`, Actions `32660514315`
- [x] `docs/audit/audit_report_27.md` allocator/registry/causal/archive/calendar/TUI/action 표적 회귀 GREEN
- [x] report 27 시정 전체 로컬 gate와 새 clean same-SHA Ubuntu/Windows actual bundle — `ea7822a5`, Actions `32683076204`
- [x] `docs/audit/audit_report_28.md` allocator/registry/equipment/TUI/archive/calendar 표적 회귀 GREEN
- [x] report 28 시정 전체 로컬 gate와 새 clean same-SHA Ubuntu/Windows actual bundle — `9725c378`, Actions `32694375654`
- [x] `docs/audit/audit_report_24.md` 시정 clean same-SHA Ubuntu/Windows CI — `2519bc8e0ede81c39f46b5778e62a41d4ca66901`, Actions `32107862171`

기존 report 21~29 계보는 historical/technical evidence로 보존한다. report 30 technical successor `ed02dbf/32733235414`의 전체 gate와 clean same-SHA 양 OS actual bundle 및 Report 31 public visibility 검증은 완료됐다.

Report 31 summary lifecycle/FIN-F012는 successor `8c042d48/32741917348`와 Report 32에서 independent Closed로 종결됐다.

현재 authority는 `docs/audit/audit_report_32.md`다. R32-DBG-F001/FIN-F015에 따라 final commit `%cs`가 `AIHACK-MODIFICATIONS-2026-12-06-01`의 `2025-05-20..2026-12-06` period 안인지 test와 양 verifier에서 확인한다. final same-SHA 양 OS evidence, 후속 독립 PASS와 별도 사용자 게시 승인이 모두 충족되기 전까지 외부 게시는 수행하지 않는다.

</details>

## GP-6 생성 및 재생 확인

두 Cargo.lock은 공통 이름 처리의 unicode-normalization, unicode-segmentation, unicode-width 버전을 일치시킨다. 런타임 버전 비교는 scripts/check-p9.ps1에 있다. 루트에서 cargo test --locked -p aihack --test gp6 및 cargo test --locked -p aihack-headless --test target_exit_contract를 실행한다. Desktop은 기존 빌드 후 apps/aihack-desktop에서 node --test tests/gp6.mjs로 확인한다.

아래 명령은 실행 위치의 runtime 안에 새 파일을 만든다. 빈 시험 폴더에서 빌드한 실행파일을 PATH로 찾아 실행한다.

~~~powershell
aihack-headless --role scout --race elf --alignment neutral --seed 17 --turns 3 --replay-out scout.jsonl --save scout.json
aihack-headless --policy replay-file --replay-in scout.jsonl --turns 3 --save played.json
~~~

시작 헤더가 있으면 원래 시드와 기본·상세 생성 명령을 읽는다. 재개 기록은 원래 --load 파일이 필요하다. 버전·시드·조합·시작 해시 충돌은 실행 전에 거부한다. 헤더가 없는 이전 기록은 당시 --role, --race, --alignment, --seed 또는 --load 조건을 다시 지정한다. UI에서 구판 캠페인 키를 재생할 때만 생성창에서 이름을 비운 채 F3를 한 번 누른다. 0은 별개의 2층 Legacy다.

### Headless 파일 분리

--report를 생략하면 실제로 복원하거나 재생하는 시드에 따라 `runtime/reports/long-run-<seed>.json`을 사용한다. 이 경로도 출력이다. --load, --save, --replay-in, --replay-out, --report는 서로 다른 파일을 지정한다. 명시적으로 같은 저장 파일을 --load와 --save에 지정하여 갱신할 수 있다. 원본을 남겨야 하면 --save에 다른 파일을 지정한다.

입력과 출력, 출력끼리 겹치거나 파일이 다른 경로의 상위 폴더여야 하면 실행 전에 코드 2로 종료한다. 이때는 실패 보고서도 남기지 않는다. 기본 경로가 입력과 겹치면 --report에 별도 파일을 지정한다. 정상적으로 분리한 실행에서 재생이 조기에 끝나는 등의 실패는 지정한 보고서에 기록된다.
