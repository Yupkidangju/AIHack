# AIHack Audit 54 · V04-P8 Desktop 독립 감사

2026-12-13 17:38 KST · Windows x64 · **P8 HOLD · P9 통합 보류**

같은 Rust 세션에서 WebView만 다시 불러오면 충돌로 보호한 다른 진행을 S 한 번으로 덮어쓸 수 있다. 반대로 일시적인 잠금만 있었던 빈 슬롯은 잠금 해제 후에도 저장할 수 없다. 두 현상은 같은 화면 상태 관리에서 비롯되지만 필요한 복구 정책이 다르다.

|ID|심각도·상태|관찰 결과|
|---|---|---|
|A54-DBG-01|Critical · Needs Fix|충돌 이후 WebView 새로고침 → S로 다른 진행의 2턴 저장이 현재 1턴 저장으로 대체됨|
|A54-DBG-02|Major · Needs Fix|Busy 이후 빈 quick 슬롯이 재조회 두 번 뒤에도 비활성 상태로 남음|
|A54-IMP-01|Minor · Known Issue|전체 명령 창의 Cursed 검색 결과에 Uncursed가 포함됨|
|A52-IMP-03|Minor · 해소|동명 내용물의 행과 실제 선택 ID가 일치함|

## 1. 대상과 범위

`main`의 `8a7467b96a23288612d7a552e16cad0561d5e57a` 위 미커밋 작업본이다. 시작 시 변경·미추적 파일 142개를 고정했다. [명세](../../spec.md), [화면 설계](../../designs.md), [감사 계획](../../audit_roadmap.md), [단계 계획](../../IMPLEMENTATION_ROADMAP.md), [빌드 기준](../../BUILD_GUIDE.md), [행동표](../V04_BEHAVIOR.md), [세션 계약](../V04_P7_SESSION.md), [P8 구현 기록](../V04_P8_DESKTOP.md), [감사 53](audit_report_53.md)을 대조했다.

검토 대상은 Desktop의 main·client·Panels·Dungeon·CSS, Tauri 진입점과 권한·테스트, 런타임의 화면 투영·명령·슬롯, P8 Rust 및 WebView2 검사와 Windows CI 정의다. 앱의 release EXE를 별도 프로필과 임시 저장 폴더로 실행했다. 사용자 저장이나 기존 브라우저를 사용하지 않았다. 앱 코드·테스트·기존 증거는 수정하지 않았다.

## 2. Pass 1 · 구현 준수

### A52-IMP-03 · 동명 내용물 선택 해소

[화면 투영](../../crates/aihack-runtime/src/adapter/view.rs#L589)은 용기와 물건을 내부에서 대조해 각 행의 takeActionId를 정한다. [목록](../../apps/aihack-desktop/src/Panels.tsx#L324)은 정렬·필터 후 현재 행의 ID로 실행한다. [Rust 회귀](../../tests/v04_p8.rs)와 [실제 창 검사](../../apps/aihack-desktop/tests/webview.mjs#L38)에서 동일한 f 자루의 돌을 대조했다. 감사 52 표본과 복원본의 SHA-256은 `EE7009AEEFE298E2D0314416158624715CFE79FE725A7412840B987D130F0447`로 같다. 원래 순서·상태 정렬·필터 × 두 물건 × Enter·클릭의 12건에서 모두 1턴·RNG 1회였다. 저장의 g는 저주 돌 229 또는 축복 돌 230이었다. 같은 돌을 꺼낸 여섯 파일씩 전체 해시가 일치했다. 반대편 돌은 자루에 남았다. 근거는 `choices.csv`와 `test-e2e.log`다. 이 결론은 해당 통제 표본(F)의 선택 정확도에 한정한다.

### A54-IMP-01 · 상태 검색 결과가 화면에 따라 달라짐

- **재현** · 원본을 복사해 230번 돌의 알려진 상태만 Blessed에서 Uncursed로 바꾼 F 표본을 WebView2에서 불러왔다. Pack, Actions, ? → Filter commands에서 각각 Cursed를 검색했다.
- **기대와 관측** · 같은 상태 검색은 저주받은 돌 하나만 남겨야 한다. Pack과 Actions는 한 행, ?는 Cursed와 Uncursed 두 행이었다. 두 번째 행을 클릭하면 가방에 Uncursed가 들어가고 자루에 Cursed가 남았다. 실제 행과 실행은 일치하므로 A52-IMP-03과 분리한다.
- **원인과 조치** · [Panels.tsx](../../apps/aihack-desktop/src/Panels.tsx#L303)는 상태 단어를 구분하고 [main.tsx](../../apps/aihack-desktop/src/main.tsx#L328)는 부분 문자열을 비교한다. 상태 검색 규칙을 공유하고 세 화면에서 Cursed·Uncursed를 교차 확인한다. 근거는 `pair.mjs`, `pair.log`, `pair.png`다. P8 수정 때 함께 처리하거나 후속으로 추적한다.

## 3. Pass 2 · 저장 신뢰성과 복구

### A54-DBG-01 · 새로고침으로 충돌 보호가 해제됨

1. A에서 시드 42 기사로 1턴 진행 후 S로 저장한다. B는 별도 release 프로필에서 시드 18446744073709551615로 2턴을 진행해 직접 저장했다. 두 저장은 모두 앱이 생성했다.
2. [기존 충돌 검사](../../apps/aihack-desktop/tests/webview.mjs#L247)처럼 A의 격리 슬롯을 외부에서 교체했다. 이번에는 B의 실제 저장 바이트를 사용했다. 동시 쓰기를 가정하지 않았다.
3. A에서 S를 누르면 충돌 안내가 나오고, Refresh session → S에서도 Quick save가 비활성이다. 여기까지는 정상이다. Esc로 닫고 프로세스를 유지한 채 WebView만 `page.reload()`로 다시 불러왔다.
4. A의 화면은 여전히 1턴이고 디스크에는 B의 2턴이 남아 있었다. 명시적 불러오기나 교체 확인 없이 S를 한 번 누르자 `Saved to quick slot.`이 표시되고 B의 내용이 사라졌다.

|시점|화면 턴|디스크 턴|quick-save.json SHA-256|
|---|---:|---:|---|
|A 최초 저장|1|1|`44394052fd1706ad7186d17c9e406530faa935ec97492e542c36c9e899649735`|
|충돌 거절 → 재조회 → WebView 재로딩 직후|1|2|`6cf123a8ad9aaed722def0dd622569a3b3dd98f42a0efb4961ed65183e73a267`|
|재로딩 후 S|1|1|`44394052fd1706ad7186d17c9e406530faa935ec97492e542c36c9e899649735`|

[main.tsx](../../apps/aihack-desktop/src/main.tsx#L72)의 held는 React가 다시 시작되면 비워진다. [client.ts](../../apps/aihack-desktop/src/client.ts#L153)가 [game_view](../../crates/aihack-runtime/src/adapter/protocol.rs#L208)로 최신 슬롯 버전을 받고 [S 경로](../../apps/aihack-desktop/src/main.tsx#L298)가 그 값을 그대로 제출한다. [저장층](../../crates/aihack-runtime/src/save/slots.rs#L131)은 제출 버전과 디스크가 일치하므로 쓰기를 허용한다. 파일을 조회한 사실과 사용자가 그 진행을 받아들인 사실이 섞였다. 기존 검사는 Refresh session 직후 바이트 보존에서 끝난다.

**시정·재감사** · 충돌 보호와 마지막으로 받아들인 버전을 WebView가 사라져도 유지되는 세션에서 슬롯별로 관리한다. 조회로만 보호를 해제하지 않는다. quick은 S, alternate는 저장 대화상자로 재현하고, 다른 슬롯에 보관하거나 명시적 Load를 하기 전까지 원본과 현재 진행을 모두 보존하는지 확인한다. 한 슬롯의 성공이 다른 슬롯 보호를 풀지 않아야 한다. 근거는 `compare.log`, `held.png`, `after-refresh.png`다.

### A54-DBG-02 · 빈 슬롯의 Busy가 영구적인 변경으로 처리됨

- 빈 폴더의 기사 1턴에서 별도 프로세스가 `quick-save.lock`에 OS 잠금을 얻은 동안 S를 눌렀다. 실제 Busy 안내와 저장 파일 부재를 확인한 뒤 잠금 프로세스를 정상 종료했다.
- Refresh session → S, 이어서 Refresh slots → S를 수행했다. 두 번 모두 Quick save가 Empty로 표시되면서 비활성이었다. 파일은 없고 화면은 1턴이었다. 안내는 변경된 저장을 불러오라고 하지만 빈 슬롯은 불러올 수도 없다. alternate는 사용 가능했다.
- [slotAction](../../apps/aihack-desktop/src/main.tsx#L185)은 [send](../../apps/aihack-desktop/src/client.ts#L190)의 실패를 모두 같은 값으로 받아 held에 넣는다. [버튼](../../apps/aihack-desktop/src/main.tsx#L398)과 단축키 양쪽에서 재시도가 막힌다. 근거는 `replay.log`, `unlocked.png`다.
- **시정·재감사** · Busy와 실제 Conflict, 결과 미확정을 구분한다. 잠금 해제 후 기존에 확인한 버전과 같거나 계속 빈 슬롯이면 사용자가 재시도할 수 있어야 한다. 잠금 중 다른 작성자가 저장했다면 A54-DBG-01의 보호가 유지돼야 한다. 일괄적으로 held를 초기화하면 두 요구가 충돌한다.

## 4. Pass 3 · 공개 정보와 권한

[main 권한](../../apps/aihack-desktop/src-tauri/capabilities/main.json), [CSP](../../apps/aihack-desktop/src-tauri/tauri.conf.json), [호스트](../../apps/aihack-desktop/src-tauri/src/lib.rs#L35)의 발신 창과 URL 검사, 입력 크기와 요청 경계를 검토했다. Desktop 5건에서 다른 창·출처, 미지 필드, 잘못된 슬롯 요청, 동시 입력 중복, 복원 선택 거절을 확인했다. 다른 창·출처는 Tauri MockRuntime 및 URL 검사로 확인했다. 실제 WebView2에서는 감정 전 ruby ring과 감정 후 ring of protection·LeftRing을 대조하고 이전 선택 ID 제출이 111턴에서 InvalidChoice로 거절되는지 검사했다. 검토한 범위에서 신규 정보 노출이나 권한 결함은 확인되지 않았다.

## 5. 검증 범위와 재실행

기존 검사 177건이 통과했다. 실패·무시 0건이다. 루트 표적 70건과 문서 14건, runtime·Classic 70건, 독립 Desktop 5건, release WebView2 18건을 합산했다. 잠금 자식 프로세스 출력과 재실행은 중복 계산하지 않았다. 별도 감사 탐침에서 재현한 위 세 결함은 이 집계와 구분한다.

- Node 24.22.1, npm 11.19.1, 프로젝트 고정 playwright-core와 격리된 WebView2를 사용했다. 별도 폴더에 프런트와 검사 입력을 복사해 `npm ci --offline --no-audit --no-fund`, `npm run typecheck`, `npm run build`를 실행했다. 기존 dist 11개와 이름·SHA-256이 일치했다.
- 실제 실행한 `target/v04-desktop/release/aihack-desktop.exe`의 SHA-256은 `0BFA021158EEE669B2E4C626ECB6A3A70CCC475AD6AC85586993874556849A18`이다. 구현 기록과 동일한 후보를 사용했다. 기존 P8 ZIP의 105개 항목이 현재 파일과 모두 일치했다. Tauri release 재빌드와 WebView2 부재 모의는 기존 빌드·종료 코드 1 기록을 재사용했다.
- Rust 루트·Desktop의 Clippy와 fmt, 그래프 검사, Git 공백 검사를 통과했다. 기존 LF 변환 예고가 있었다. P6 승천 2,135턴·15,470점·`8eb83194ee9e2b69`, 사망 692턴·214점·`b5f96ddfe3d3e8e8`을 유지했다.
- 실제 WebView2에서 G01~06 관련 생성·이동·방 및 복도·장비·기록, 지도 클릭·확대·조사, 축소 탭, AI 비활성, 포커스 복귀, 질문 복원, 지연·재조회, 감정 전후를 검사했다. 별도 640×480 화면에서 u64 최댓값 시드 생성과 저장을 확인했다.
- 추가 탐침의 첫 시도에서 타이틀 등 화면 준비 대기와 메뉴 입력에 시간 초과가 있었다. `probe.log`에 남겼다. 재시도에서는 New game 표시를 기다렸고 한 번의 창 연결 시간 초과 후 보조 실행기만 시작 대기 90초와 요소 대기 18초로 조정했다. 최초 실패는 제품 결함으로 집계하지 않았다. 기존 18건 검사 파일과 실행기는 원본 그대로 사용했다.
- 전체 루트 워크스페이스 테스트, 실제 런타임 미설치 PC, 전체 스크린 리더 평가, Linux·원격 CI·배포 및 P9 양방향 전체 교환은 제외했다. 실물 키보드·NumLock 검사는 사용자 지시에 따라 미실시·비차단이다.

### 재현 명령

~~~powershell
$env:CARGO_PROFILE_TEST_DEBUG = "0"
$env:CARGO_PROFILE_TEST_INCREMENTAL = "false"
$env:CARGO_TARGET_DIR = "$pwd/target/v04-p1"
cargo test --locked --config profile.test.package.aihack-runtime.opt-level=1 --config profile.test.package.aihack-core.opt-level=1 -p aihack --test audit44_remediation --test ui_layout --test ui_screens --test v04_p4 --test v04_p5 --test v04_p6 --test v04_p7 --test v04_p8 --test r8_documentation --no-fail-fast -- --nocapture
cargo test --locked -p aihack-tui -p aihack-runtime
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --all -- --check
git diff --check
./scripts/check-p7.ps1
$env:CARGO_TARGET_DIR = "$pwd/target/v04-desktop"
$m = 'apps/aihack-desktop/src-tauri/Cargo.toml'
cargo test --locked --manifest-path $m
cargo clippy --locked --manifest-path $m --all-targets -- -D warnings
cargo fmt --manifest-path $m --all -- --check
~~~

별도 재현 폴더에 이 감사의 ZIP을 풀고 하위 `apps/aihack-desktop`에 프로젝트의 package.json, package-lock.json, index.html, tsconfig.json, vite.config.ts, src, tests를 복사한다. `tests/fixtures/v04_p6/win.keys`도 프로젝트와 같은 상대 경로에 둔다. 복사본의 `apps/aihack-desktop/tests/`에 ZIP의 audit-host.mjs를 추가한다. 경로는 위 CARGO_TARGET_DIR의 절대값을 유지한다. 복사한 앱 폴더에서 npm 설치·타입·빌드 후 `npm run test:e2e`를 실행한다. 아래는 별도 재현 폴더 루트에서 순서대로 실행한다. Busy 검사는 Windows Python을 사용한다.

~~~powershell
node compare.mjs foreign-turn2.json conflict
node replay.mjs foreign-turn2.json busy
node pair.mjs
~~~

### 증거 보존

- 원시 자료는 `target/v04/P8/audit54/`, 독립 창의 화면과 임시 저장은 그 아래 `target/v04/P8/webview/`에 있다. 입력 목록 `inputs.csv`의 SHA-256은 `43A650840A47202A9F2D90408E1705FFD67C3F3E2AD20FBA7AB0EF86BB97C023`이다.
- 로컬 보존본 `.antigravity/archive/20261213-8a7467b96a23-V04-Audit54/evidence.zip`에 원본과 해시를 대조한 52개 항목을 담았다. ZIP SHA-256은 `1F12C4314A9ACE4921C61678FE3D78B1850CDC612113D989A78EE5ABC0D80506`이다. 두 시험 저장과 탐침, 로그, 화면을 포함하며 WebView 프로필·의존성·바이너리는 제외했다.

## 6. 판정과 재감사 조건

**P8 HOLD** · A54-DBG-01·02를 함께 수정하고 WebView2에서 재검증한 뒤 P9 통합에 진입한다. 조회와 쓰기 승인, 일시적인 잠금과 실제 외부 변경을 구별하면 두 시정 요구를 함께 충족할 수 있다. 추가 명세 결정이나 신규 수용 위험은 없다. A54-IMP-01은 비차단 추적한다. A50-CAT-01의 아이템 23종과 DemiLich 자연 공급은 별도 HOLD, A44-DBG-01은 P9, A41-DBG-01은 P0 유지보수에 남는다.

## 7. Coder Handoff

~~~text
docs/audit/audit_report_54.md를 현행 P7·P8 계약과 대조하세요. A54-DBG-01의 충돌 후 WebView 재로딩과 A54-DBG-02의 Busy 후 빈 슬롯 재시도를 실제 창에서 먼저 실패 회귀로 고정하세요. 조회와 덮어쓰기 승인을 분리하고 잠금 중 외부 변경이 있으면 원본과 현재 진행을 함께 보호하세요. 두 슬롯의 독립성과 명시적 Load 후 복구까지 검증하고 전후 증거를 보존하세요. A54-IMP-01의 상태 검색 규칙도 통일하세요. P9 통합은 재감사 통과 후 진행하세요.
~~~
