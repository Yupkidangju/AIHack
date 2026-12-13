# 감사 54 시정 기록 · V04-P8

2026-12-13 KST · Windows x64 · [감사 원본](audit_report_54.md) · [공통 세션](../V04_P7_SESSION.md) · [Desktop](../V04_P8_DESKTOP.md) · [저장 결정](../../DESIGN_DECISIONS.md)

P8은 시정 후 독립 재감사 대기다. 재감사 통과 전 P9 통합은 보류한다. 감사 54에서 A52-IMP-03은 해소됐다. A50-CAT-01 별도 HOLD, A44-DBG-01은 P9, A41-DBG-01은 유지보수, 실물 키보드·NumLock은 비차단 후속이다.

## 원인과 변경

[기존 감사](audit_report_54.md)의 입력 142개와 ZIP 52항목을 대조했다. 원본 EXE의 SHA-256은 0bfa021158eee669b2e4c626ecb6a3a70ccc475ad6ac85586993874556849a18이다. 제품 변경 전 [실제 창 회귀](../../apps/aihack-desktop/tests/audit54.mjs) 4건 모두 실패했다. [Rust 호스트 검사](../../tests/v04_p7/audit54.rs)에서도 조회한 새 토큰으로 외부 파일에 덮어쓰기가 승인됐다. red.log와 host-red.log에 남겼다. 최초 테스트 작성 시 누락된 import로 인한 컴파일 실패는 결함 재현에 합산하지 않았다.

### A54-DBG-01 · 충돌 보호

이전에는 React의 held 배열이 재로딩 때 사라졌고 game_view에서 조회한 새 토큰이 쓰기 권한으로 사용됐다. [Rust 슬롯](../../crates/aihack-runtime/src/save/slots.rs)의 마지막 승인 버전과 실제 디스크 버전을 분리했다. [Desktop Host](../../crates/aihack-runtime/src/adapter/protocol.rs)는 승인 버전 없이 시작하며 기존 파일에 쓰려면 해당 슬롯을 명시적으로 불러와야 한다. Classic은 기존 시작 시점의 버전 확인 규칙을 유지한다.

- 조회는 읽기용 version과 writeProtected를 반환한다. 소유한 Rust 호스트에서 슬롯별로 성공한 Save·Load만 승인 기준을 갱신한다. 조회, WebView 재로딩, 다른 슬롯을 사용한 저장·불러오기는 보호 중인 파일을 승인하지 않는다.
- 쓰기 직전 같은 OS 잠금 아래 디스크와 요청의 버전, 해당 슬롯의 승인 버전을 대조한다. 화면 버튼을 우회해 최신 읽기 토큰을 직접 보내도 Conflict다. 파일 손상·경로·세션 검사와 원자 교체는 유지했다. 쓰기 보호는 파일 내용에 기반한다. 동일한 바이트로 복귀하면 기존 승인 버전과 같다.
- [화면](../../apps/aihack-desktop/src/main.tsx)의 S와 저장 대화상자는 같은 보호 값을 사용한다. 다른 슬롯에 현재 진행을 먼저 저장한 뒤 원본을 명시적으로 불러올 수 있다. 변경된 파일을 읽는 것만으로 자동 저장하지 않는다.

### A54-DBG-02 · 일시 잠금과 응답 지연

실패를 전부 영구적인 충돌로 기록하던 화면 배열을 제거했다. Busy는 쓰기 승인이나 변경 판정이 아니다. 잠금 해제 뒤 Refresh session 또는 Refresh slots로 다시 확인한다. 계속 빈 슬롯과 마지막 승인 버전이 그대로인 슬롯은 사용자가 다시 저장할 수 있다. 중간에 다른 파일이 기록됐다면 보호한다. 지연된 응답은 재조회 전까지 입력을 잠그고 명령을 재전송하지 않는다.

### A54-IMP-01 · 상태 단어

[공통 검색 함수](../../apps/aihack-desktop/src/Panels.tsx)를 Pack·Actions·전체 명령에 사용한다. Blessed, Cursed, Uncursed는 대소문자와 양끝 공백을 무시해 완전한 단어로 비교한다. 나머지 검색은 부분 일치를 유지한다. 중간 구현에서 return 직후 줄바꿈으로 검색 결과가 모두 비어 green.log에서 실패했다. 반환식을 고치고 boolean 반환형과 TypeScript 도달 불가 코드 검사를 추가했다.

## 실제 WebView2 대조

테스트 전용 임시 프로필과 폴더를 사용했다. 기존 감사의 foreign-turn2.json과 [압축 복사본](../../apps/aihack-desktop/tests/fixtures/foreign-turn2.json.gz)을 압축 해제한 바이트가 같다. 입력 A는 시드 42 기사 1턴, B는 시드 18446744073709551615의 별도 진행 2턴이다. 아래 해시는 저장 JSON의 SHA-256 앞 16자리다.

|경계|수정 전|수정 후|
|---|---|---|
|quick 충돌 → Refresh session → WebView 재로딩 → S|B 6cf123a8ad9aaed7가 A 44394052fd1706ad로 덮임|B 유지, 저장 비활성, A의 세션·리비전·턴·공개 관측 불변|
|alternate에서 동일 절차|재로딩 뒤 저장 버튼 재활성|재로딩 및 다른 슬롯 저장 후에도 보호|
|빈 quick에 외부 OS 잠금|잠금 해제·재조회 뒤에도 저장 실패|수동 재시도 후 A 저장, 1턴·RNG 1회|
|기존 파일이 잠금 중 그대로 유지|추가 대조|2턴·RNG 2회 저장, e8b42e67717caa6c|
|잠금 중 다른 내용 기록|추가 대조|재조회 후 B와 현재 진행 보존|
|저장 응답만 11.5초 지연|추가 대조|실제 요청 1회, 재조회 후 진행 유지. 다음 수동 저장 성공|
|상태 검색|Cursed로 전체 명령에서 두 돌 표시|세 화면에서 Cursed·Uncursed 각각 해당 돌 1개. Cursed 행 실행 후 가방 Cursed, 자루 Uncursed|

두 슬롯 모두 A를 반대 슬롯에 먼저 저장한 바이트가 최초 A와 일치했다. 보호한 B를 명시적으로 불러온 후 세션 ID 변경과 revision 0을 확인했다. 이후 한 번 대기하고 같은 슬롯에 저장하면 B의 3턴·RNG 3회, a13cd2cbe1a831이며 반대 슬롯의 A는 변하지 않았다. 외부 교체는 테스트가 복사본을 기록한 통제 조건이다. 잠금 검사는 별도 Windows PowerShell 프로세스가 실제 잠금을 보유한다. P9 전체 교환 검증은 수행하지 않았다.

## 재현

루트 PowerShell에서 실행한다. 기존 검사와 신규 창 검사를 한 번에 실행하며 다른 프로필 및 사용자 저장과 분리한다.

~~~powershell
$env:CARGO_TARGET_DIR = "$pwd/target/v04-p1"
$env:CARGO_PROFILE_TEST_DEBUG = "0"
$env:CARGO_PROFILE_TEST_INCREMENTAL = "false"
cargo test --locked --config profile.test.package.aihack-runtime.opt-level=1 --config profile.test.package.aihack-core.opt-level=1 -p aihack --test v04_p7 --test v04_p8 --test save_validation --test save_load --test ui_runtime_smoke --test v04_p6 --test r8_documentation
cargo test --locked -p aihack-tui -p aihack-runtime
$env:CARGO_TARGET_DIR = "$pwd/target/v04-desktop"
$env:AIHACK_TEST_BATCH = "a54-recheck"
Push-Location apps/aihack-desktop
npm ci
npm run typecheck
npm run build
npm run tauri build -- --no-bundle -- --locked
npm run test:e2e
cargo test --locked --manifest-path src-tauri/Cargo.toml
Pop-Location
~~~

AIHACK_TEST_BATCH에는 새 폴더명을 사용한다. 생략하면 자동으로 실행별 폴더를 만든다. target/v04/P8/fix54에 로그, target/v04/P8/webview/a54-red와 a54-final에 화면 및 시험 저장이 있다. .antigravity/archive/20261213-8a7467b96a23-V04-Audit54-fix에 프로필·실행파일·외부 의존성을 제외한 증거와 SHA-256 목록을 보존한다. 감사 원본은 기존 경로에 그대로 둔다.

## 최종 집계

수정한 release EXE SHA-256은 eade1510d29b0eb4148d3c037e83e451c8f2f35f02318f8e9957793aff1beeff다. webview-final.log에서 신규 5건과 기존 18건을 합친 실제 WebView2 23건이 통과했다. roots.log의 표적 48건, clients.log의 runtime·Classic 70건, Desktop 명령 5건, 문서 14건을 더해 고유 검사 160건이 성공했다. 잠금 자식 프로세스 출력과 중간 실행은 중복 집계하지 않았다. 시드 42 승천 2,135턴·15,470점·8eb83194ee9e2b69와 사망 692턴·214점·b5f96ddfe3d3e8e8을 유지했다.

프런트 타입 검사와 Vite 빌드, Tauri release·debug 빌드, Classic·Headless 개발 빌드, 두 작업공간 Clippy·fmt 및 그래프·공백 검사도 성공했다. 기존 LF 변환 예고는 있었다. 전체 루트 워크스페이스 테스트, Linux, 원격 CI 및 배포는 이번 범위에서 제외했다.
