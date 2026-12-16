# V04-P7 공통 세션과 Desktop 명령

2026-12-13 KST · Windows x64 · [ADR-0044](../DESIGN_DECISIONS.md) · [실행과 빌드](../BUILD_GUIDE.md) · [감사 기준](../audit_roadmap.md)

[재감사 51](audit/audit_report_51.md)에서 A50-DBG-01이 종결되어 P6를 통과했다. A50-CAT-01의 [23종과 DemiLich](V04_P6_CATALOG.md)는 별도 HOLD다. 실물 키보드는 비차단, A44-DBG-01은 P9 저장 신뢰 경계, A41-DBG-01은 P0 검사 유지보수에 남는다.

## 감사 52 시정 기준

[감사 52](audit/audit_report_52.md)의 HOLD는 [재감사 53](audit/audit_report_53.md)에서 종결했다. 복사한 표본에서 세 실패를 먼저 고정한 뒤 공통 어댑터와 슬롯을 시정한다. 호환 전이 규칙은 [명세](../spec.md)와 기존 Classic을 유지한다. Open·Kick·인벤토리 거절과 취소, 선택지 0개·1개 이상, MorePrompt를 구별하고 기존 선택의 오실행을 차단한다. Busy는 마지막으로 확인한 파일 버전을 바꾸지 않는다. 버전을 모르면 빈 슬롯에만 새로 쓰며 기존 파일은 명시적으로 불러오기 전까지 덮어쓰지 않는다. 잠금 해제와 중간 타 앱 쓰기를 나눠 세션·리비전·턴·RNG·원본 보존을 대조한다. 새 증거는 target/v04/P7/fix52에 분리한다. A52-IMP-03은 [P8](V04_P8_DESKTOP.md)에서 takeActionId로 연결했다.

[감사 52 시정 결과](audit/audit_report_52_remediation.md)를 별도로 기록했다. 아래 검증 집계는 최초 P7 구현 시점이다.

## 소유권

~~~text
Classic 키·클릭 → TuiClient → SessionAdapter → GameSession
                                  ↑
main → Tauri command → State → 한 칸 큐 → 전용 세션 스레드
                                     └→ Slots → ArtifactStore
Headless 정책·재생 → GameClient → GameSession
~~~

[공통 어댑터](../crates/aihack-runtime/src/adapter.rs)가 GameSession을 소유한다. [Classic](../apps/aihack-tui/src/tui/mod.rs)은 직접 어댑터를 사용한다. GameSession을 받던 생성자도 어댑터로 감싼다. [표시 계층](../crates/aihack-runtime/src/adapter/view.rs)의 지형·개체와 HUD를 실제 Classic 지도와 상태 패널에 사용한다. 아이템명·구매 표시·로그·F9 명령 설명도 공통 함수다. Classic 입력, 내부 진단, AI 어댑터는 Rust의 타입이 있는 관측과 명령을 계속 사용한다. 이 값과 GameClient의 snapshot_hash는 IPC 응답에 포함하지 않는다.

[Desktop](../apps/aihack-desktop/src-tauri/src/lib.rs)은 Rust 세션 한 개를 스레드에서 직렬 처리한다. 대기 한 건 외에 실행 중인 요청 하나가 있을 수 있다. 응답은 oneshot으로 전달한다. 창이 새로고침돼 응답 수신자가 없어져도 작업을 재실행하지 않는다. UI는 불확실한 결과를 game_view로 확인해야 한다.

## v1 호출

모든 명령에 별도 이름이 있다. invoke의 인자는 아래 최상위 JSON 객체다. 숫자 v는 1이며 시드·턴·리비전·요청 번호는 부호 및 불필요한 선행 0 없는 u64 십진 문자열이다. 타이틀은 view가 없다.

~~~json
{"v":1}
~~~

- game_view는 현재 sessionId, nextRequestId, revision, turn, 상태와 슬롯 정보를 돌려준다. 입력을 보내기 전에 호출한다.
- 변경 요청의 header는 v, sessionId, requestId, expectedRevision이다. 다음 예에서 대문자 자리표시자는 직전 응답 값으로 교체한다.

~~~json
{
  "header": {"v":1,"sessionId":"SESSION","requestId":"1","expectedRevision":"0"},
  "build": {"mode":"role","role":"Knight","seed":"42"}
}
~~~

|호출|header 이외 인자|성공 효과|
|---|---|---|
|game_new|build에 legacy와 seed, role과 seed·role, 또는 campaign과 seed·role·race·alignment|허용 조합으로 생성 후 교체|
|game_submit|actionId 및 choice 값 null|공개 선택을 다시 계산해 한 번 실행. 승인된 무턴 명령도 revision 증가|
|game_save|slotId 및 expectedVersion|동일 세션·revision으로 새 slotVersion 반환|
|game_load|slotId 및 expectedVersion|파일 전체 검증 후 세션 교체|
|game_close|없음. UI에서 확인한 뒤 호출|자동 저장 없이 타이틀로 교체|

복원된 질문의 view.prompt는 kind가 direction 또는 inventory이고 action은 원래 Open·Close·Kick 또는 Read·Drop 등의 이름이다. 방향 응답은 Open East처럼 표시한다. 양쪽 질문은 Cancel을 제공하며 MorePrompt는 Continue를 제공한다. 취소는 같은 세션에서 무턴 승인된다. 질문이 닫힌 ActionRejected도 새 revision과 view를 적용하고 이전 선택은 폐기한다. 선택이 거절될 때 오래된 actionId로 자동 재시도하지 않는다.

후보는 방향과 대상까지 확정된 한 행이다. v1에서 임의 ID·명령 JSON을 받지 않는다. actionId는 세션·revision·공개 순번으로 생성하며 클라이언트는 값을 해석하지 않는다. 선택지 문구는 표시 전용이다. 교체 성공은 새 세션 ID, 요청 번호 1, revision 0으로 시작한다. turnAdvanced는 해당 제출로 턴이 진행됐는지 나타낸다. 복구된 turn은 0이 아닐 수 있다.

[GP-3](gameplay/GP-3.md)에서 letter는 선택한 원본 문자다. 각인 도구도 여기에 포함하며 손가락은 문자가 없다. 선택 필드 targetKey는 감정·침지 대상 문자, 지형 0, 각인 문구 키 또는 주문 키다. Cast는 spell에 공개 이름을 함께 준다. 방향은 direction으로만 전달한다. 새 필드가 없는 후보는 기존 형식을 유지한다. 입력 단계는 저장하지 않는다.

[프로토콜](../crates/aihack-runtime/src/adapter/protocol.rs)은 버전·세션·번호를 확인한 뒤 현재 번호를 접수한다. Duplicate와 OutOfOrder는 번호를 유지하며 접수된 요청의 오래된 revision, 유효하지 않은 선택이나 빌드, 슬롯 오류는 번호만 소비한다. 단, 복원된 질문이 선택 거절로 닫히면 Playing 복귀에 맞춰 revision도 증가하고 새 view를 반환한다. 거절은 상세 엔진 오류를 노출하지 않는다. 응답의 status는 ok, rejected, error 중 하나다. 수신 전 실패는 invoke 오류이며 번호를 소비하지 않는다.

## 공개 정보와 저장

- 앱 자체 명령 여섯 개를 [빌드 명세](../apps/aihack-desktop/src-tauri/build.rs)에 등록하고 [로컬 main 권한](../apps/aihack-desktop/src-tauri/capabilities/main.json)과 Rust 발신 창·URL 검사, [CSP](../apps/aihack-desktop/src-tauri/tauri.conf.json)를 함께 적용한다. 원격 탐색과 임의 경로를 받지 않는다. 명령 인자는 JSON 객체만 허용하고 재직렬화 기준 4,096바이트를 넘기거나 미지 필드·타입 오류가 있으면 거절한다. 큐 포화는 Busy, 작업 스레드 단절은 Unavailable이다.
- PublicView에 원시 이벤트와 객체 번호를 싣지 않는다. Classic 사망 화면도 전투 사망 원인에 공격자의 내부 번호를 출력하지 않는다. 보이지 않는 생물은 적법한 감각이 있을 때만 물음표로, 미식별 물건은 외형으로 표시한다. 기억 지형은 관측값만 사용한다. 기존 저장에 포함된 과거 메시지 자체의 신뢰 한계는 A44-DBG-01과 같다.
- [Slots](../crates/aihack-runtime/src/save/slots.rs)의 quick과 alternate는 각각 quick-save.json, alternate-save.json으로만 매핑된다. 파일이 없을 때만 null을 기대값으로 쓴다. Desktop의 game_view가 돌려주는 version은 읽기 토큰이다. writeProtected가 참인 슬롯은 저장할 수 없다. Rust는 슬롯별 성공한 Save·Load 버전을 별도로 보존하며 재조회는 이를 변경하지 않는다. 잠금 중에는 error가 우선하며 해제 뒤 다시 조회한다. 토큰은 다음 기동에서 game_view로 다시 얻는다. 다른 앱이 파일을 바꿨다면 Conflict에서 중단하고 현재 슬롯을 재조회하거나 다른 슬롯을 사용한다. Classic의 S는 마지막 확인 버전에 저장하며 L은 명시적으로 최신 저장을 읽는다. 시작 시 Busy로 확인한 버전이 없다면 S는 빈 슬롯에만 생성한다. 실패한 L은 이전 확인 버전을 바꾸지 않는다. L로 기존 파일을 받아들이면 현재 진행이 교체된다. 손상된 파일은 덮어쓰지 않는다.
- 별도 잠금 파일의 OS 잠금을 얻은 뒤 기존 바이트·버전을 검사한다. 같은 디렉터리에서 검증된 임시본을 다시 읽고 원자 교체한다. 잠금은 파일 핸들이 닫힐 때 해제된다. 사용자가 직접 파일을 편집하거나 규약을 따르지 않는 옛 프로그램과 동시에 쓰는 경우까지 보호하지 않는다. Unix 권한과 Windows DACL의 보장 차이는 유지한다.

## 검증

- [루트 회귀](../tests/v04_p7.rs)에서 순서 역전, 중복, 낡은 revision·선택, 무턴 명령, 손상 파일, Classic과 Desktop Host의 충돌 및 복귀, 별도 프로세스의 실제 잠금 경쟁을 확인했다. 임시 저장의 원본 바이트와 현재 세션을 대조한다. 별도 프로세스 검사는 잠금 보유 중 다른 프로세스가 Busy를 받고 해제 후 저장할 수 있는지 확인한다.
- 공개 경계 F에서 보이지 않는 문 상태와 생물 위치를 바꾸고, 동일한 외형·지식을 유지한 채 미식별 반지의 실제 종류만 바꿔 직렬화 결과를 대조했다. N에서는 seed 42 기사로 기존 승천 경로 앞부분의 입력을 공통 선택에 대응시켰다. 78턴에 미관측이던 칸에서 109턴 ruby ring을 발견했다. 줍기 후까지 실제 종류는 공개되지 않았다. 착용 후 ring of protection·LeftRing이 나타났다. N 입력 준비는 [P6 경로](V04_P6_PROGRESS.md)를 재사용했다.
- 첫 검사에서 새 게임의 두 내부 전이가 누적돼 첫 무턴 명령 뒤 revision 3이 나왔다. 세션을 교체할 때 0으로 초기화해 1로 바로잡았다. Classic 사망 화면의 공격자 번호도 기존 692턴 경로로 실패를 확인하고 Killed in combat으로 고쳤다. p7.log와 death-red.log에 수정 전 증거, p7-final.log에 6건 통과가 있다.
- [Desktop 검사](../apps/aihack-desktop/src-tauri/src/tests.rs) 4건은 Tauri MockRuntime의 실제 invoke handler와 권한 명세를 사용한다. 타이틀 → 최대 시드 기사 → 대기 → 중복 → 저장 → 닫기 → 복구를 확인했다. 추가 창·원격 출처·경로·과대 요청·잘못된 타입과 범위·미지 필드 거절, 큐 포화 및 동시 동일 입력 한 번만 실행을 확인했다. 실제 렌더러에서 IPC를 구동하는 P8 검사와 구별한다.
- Windows 네이티브 시작은 임시 --save-dir과 분리된 WebView2 데이터 디렉터리에서 확인했다. 디버그 콘솔 프로세스의 WaitForInputIdle 호출은 사용할 수 없어 성공 근거에서 제외했다. 실제 창 제목 AIHack, 자식 WebView2 프로세스와 슬롯 잠금 파일 생성, 창 닫기 종료 코드 0을 확인했다. 프런트 게임 UI, 미설치 환경 안내·포터블 실행은 미검증이다.
- [그래프 검사](../scripts/check-p7.ps1)와 Classic·Headless 각각의 release 빌드를 실행했다. 두 제품에 Tauri·wry·testing이 유입되지 않았고 세 제품에서 네 공통 크레이트 경로와 버전이 같았다. Headless 기사 42의 1턴·2턴 저장은 감사 50 시정 전 release의 동일 입력 표본과, Classic release의 60×24 Enter → 1 → w → a → i → a → Esc → S 저장은 P5 표본과 바이트가 일치했다. P9의 상호 교환 전수 판정은 남아 있다.
- 첫 루트 실행의 외부 소비자 검사에서 오프라인 캐시의 pin-project-lite 0.2.17이 신규 의존성 해석에서 제외되어 컴파일 전에 실패했다. 0.2.19 캐시 보완 뒤 동일한 원본이 통과했다. [Cargo의 철회 버전 처리](https://doc.rust-lang.org/cargo/reference/resolver.html#yanked-versions)를 참고해 [런타임 소비자](../tests/public_mutation_boundary.rs)와 [세션 소비자](../tests/session_accessors.rs)가 루트 잠금 파일 사본에서 해석을 시작하도록 했다. 변경 허용·금지 판정은 유지했다. 제품 두 잠금 파일의 이 패키지 버전은 그대로다. [A46 시험기](../tests/v04_p4.rs)는 모든 인스턴스가 종료한 뒤 자체 임시 폴더의 잠금 파일 두 개도 정리한다.

### 재현 및 보존

루트 테스트와 Desktop의 잠금 파일을 각각 사용한다. 디스크 사용량과 장기 캠페인 실행 시간을 줄이기 위해 P7 재실행에서 테스트 디버그 심벌과 증분 컴파일을 끄고 두 엔진 패키지의 테스트 최적화 수준만 1로 조정했다. 저장 형식·테스트 조건·검사 대상은 같다.

~~~powershell
$env:CARGO_PROFILE_TEST_DEBUG = "0"
$env:CARGO_PROFILE_TEST_INCREMENTAL = "false"
cargo test --workspace --all-targets --locked --no-fail-fast -j 4 --config profile.test.package.aihack-runtime.opt-level=1 --config profile.test.package.aihack-core.opt-level=1
cargo test --locked -p aihack --test v04_p7 --test public_mutation_boundary --test r8_documentation
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --all -- --check
./scripts/check-p7.ps1
$m = 'apps/aihack-desktop/src-tauri/Cargo.toml'
cargo test --locked --manifest-path $m
cargo clippy --locked --manifest-path $m --all-targets -- -D warnings
cargo fmt --manifest-path $m --all -- --check
~~~

결과는 target/v04/P7에 있다. 코드 작성 중의 최초 컴파일·검사와 다시 실행한 결과를 구분한다. 최초 호스트 빌드의 아이콘 누락은 프로젝트 전용 아이콘으로 해결했다. 이전 산출물을 참조한 중간 컴파일, 잠긴 시험 실행파일로 인한 링크 실패와 초기 오프라인 오류는 최종 통과 근거에 포함하지 않았다. 전체 재실행을 시작한 뒤 보완한 사망 화면 및 임시 소비자 잠금 처리는 p7-final.log, fixture-locked.log 및 external-session.log로 다시 확인했다.

작업 전 감사 51 입력 95개가 일치했다. 감사 50·시정본·51 보관 ZIP과 네 키 파일, 이전 release 저장 표본은 별도 보존했다. P7 증거 ZIP과 SHA-256 목록은 .antigravity/archive/20261213-8a7467b96a23-V04-P7에 있다. 브라우저 프로필과 사용자 저장 디렉터리는 포함하지 않는다. Windows 로컬 검증이며 GitHub Actions 실행·Linux·실물 키보드·배포·릴리즈 판정은 제외한다.

### 실행 집계

- final-workspace.log의 112개 루트 검사 실행 단위에서 최종 result 행을 기준으로 675건 성공, 실패·무시 0건이다. 프로세스 간 잠금 검사 내부의 동일 테스트 1건을 이중 합산하지 않았다.
- 마지막 사망 표시 보완을 포함한 루트 표적 검사 6건 중 기존 실행과 겹치지 않는 1건을 추가했다. desktop-final.log의 독립 Desktop 4건을 더하면 고유 검사 680건이다. 외부 소비자와 문서의 재실행은 별도 합산하지 않았다.
- 두 작업공간 Clippy 경고 오류화, fmt, 그래프, git diff 공백 검사를 통과했다. Git의 기존 LF 변환 예고는 별도다. 검증 플랫폼은 Windows x64이며 다음 단계는 P7 독립 감사다.
