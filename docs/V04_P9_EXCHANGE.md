# V04-P9 저장 교환과 동일 행동 검증

2026-12-13 KST · Windows x64 · [감사 56](audit/audit_report_56.md) P8 PASS · [실행 순서](../BUILD_GUIDE.md) · [저장 이력 결정](../DESIGN_DECISIONS.md)

## 판정 범위

제품의 저장 형식과 RNG는 유지한다. Classic과 Desktop의 기본 저장 폴더는 다르다. 교환할 때는 같은 절대 경로를 두 앱에 --save-dir로 지정하고 이전 앱을 닫은 다음 L로 명시적으로 불러온다. 저장을 옮기는 것만으로 쓰기 승인을 부여하지 않는다. A54의 외부 변경·잠금·검색과 A55의 두 슬롯 보호·시작 전 취소는 별도 실제 창 검사로 유지한다.

- [기준 세션](../tests/v04_p9.rs)은 seed 42, Knight, 기본 종족과 성향으로 시작한다. 엔진 단일 진행과 매 명령 직후 저장에서 복원한 세션의 명령 결과, 관측, SaveData를 대조한다. 거절을 포함한 리플레이의 accepted를 뒤집으면 시작 상태를 보존하며 실패해야 한다.
- [교환 실행기](../apps/aihack-desktop/tests/exchange.mjs)는 새 폴더에서 Classic → Desktop → Classic과 역순으로 각각 세 프로세스를 실행한다. 각 구간을 끝낼 때 종료하고 같은 quick-save.json을 다음 앱에서 읽는다. [Classic 입력기](../apps/aihack-tui/examples/p9_classic.rs)는 Windows ConPTY 80×24로 release EXE에 키를 보내고 화면 출력을 ANSI로 보존한다. Desktop은 실제 Tauri release EXE와 격리된 WebView2에서 키와 슬롯 버튼을 사용한다.
- 단계마다 저장 전체를 바이트 단위로 비교한다. 월드·장비·아이템 지식·탐험 기억·원시 이벤트·공개 참조·난수 상태와 64비트 수가 포함된다. Desktop은 game_view의 공개 지도·행동·소지품·로그·상태도 대조한다. 세션별 선택 토큰은 유일성을 확인하고 동일 행동의 순번으로 변환한다. Classic은 저장과 거절 안내·기록 화면을 검사한다. 두 UI의 글꼴·화소 일치는 판정 대상에서 제외한다.
- Headless release는 처음부터 전체 ReplayLineV1을 재생하고, 양방향의 8턴 파일에서 각각 다음 Wait를 실행한다. 세 결과 모두 9턴 대조군과 같은 파일이어야 한다. UI의 입력 원문은 실행기와 로그에 별도로 남기며 UI가 리플레이 파일을 자동 생성한다고 가정하지 않는다.

## 정상 진행 결과

|구간|실제 입력과 효과|턴|RNG draws|snapshot_hash|
|---|---|---:|---:|---|
|1|Enter, 1, w, Esc로 취소 후 w a 장착, S|1|1|c401b1925a78f90c|
|2|L, 동쪽 5회와 남쪽 1회. Classic l·j, Desktop 방향키. 각 이동 뒤 S|2~7|2~7|마지막 65a8d48b3a1847aa|
|2|K u 북동쪽 차기 거절 안내 후 S. Desktop은 거절 뒤 페이지 재로딩도 확인|7|7|65a8d48b3a1847aa|
|3|L, q e 회복 물약 소비, S|8|9|947a5ba944f3be0d|
|리플레이|Wait|9|10|c4b9af6fcde988df|

각 방향 9개 저장이 모두 일치했다. 시작점에는 차기 후보가 없어 시작점에서 엔진에 직접 거절을 요청한 탐색 결과는 UI 근거에서 제외했다. 정상 이동으로 (13,5)에 도착한 뒤 실제 선택 가능한 Kick NorthEast를 확인했다. ConPTY 예비 실행 중 종료 확인이 너무 빨라 시간 초과가 나서 Q와 y 간격을 늘렸고 프로세스 종료 상태까지 검사한다. 같은 바이트를 기록하는 거절 단계도 이전 파일을 다시 읽어 통과하지 않도록 S를 누르기 전후 파일 수정 시각을 대조한다.

## 저장 호환성과 A44-DBG-01

[감사 44](audit/audit_report_44.md)의 terminal-save.json과 landing-save.json을 읽어 복사본에만 변이를 적용했다. 환경 변수가 없을 때는 같은 정상 명령으로 표본을 재생성한다. 변이 검증은 강제 상태 검사로 분리한다.

|입력|두 제품의 결과|
|---|---|
|감사 42의 구형 V1, 감사 37 생성 절차로 만든 [8층 P12 V3](../tests/fixtures/v04_p9_p12_v3.json)|V1 복원 및 V3 → V4 메모리 변환 후 명시적으로 다시 저장한 결과가 엔진과 일치. V3는 합성 표본|
|정상 이동 기록, seen_landings 필드가 없는 이전 투척 기록|두 제품에서 복원 후 다시 저장한 바이트 일치. 기록에 비공개 이동과 미관측 착지 좌표가 없고 Desktop에 투척 사실만 표시|
|이동 참조 4 삽입, 투척 목격 참조 29 삽입|수정 전 Rust 두 회귀 실패. 수정 후 Rust 및 양 제품에서 거절|
|공개 인덱스 중복·범위 초과, 캠페인 V2, 마지막 바이트가 잘린 JSON|양 제품이 거절하고 디스크 원본 유지. Desktop의 세션·리비전·턴·공개 화면 불변|

[공통 로더](../crates/aihack-runtime/src/save.rs)는 비플레이어 이동 양 끝을 함께 탐험한 층이 하나도 없거나 목격했다고 기록한 착지가 최대 시야 거리 8을 넘으면 거절한다. 과거 이동 이벤트에 층 정보가 없고 매 순간의 시야를 저장하지 않는다. 같은 좌표를 다른 층에서 탐험했거나 여러 필드를 함께 편집한 경우 진위를 증명할 수 없다. 엔진이 작성한 미변경 로컬 저장만 이력 신뢰 대상이다. 외부 저장은 자동 AI 전송의 근거로 사용하지 않는다. 기존 audit44_remediation의 AI 요청 투영 검사도 유지한다.

## 실행기와 증거

- A56-DBG-01은 비차단으로 처리했다. 각 프로필의 EBWebView/DevToolsActivePort만 조회한다. 임시 하위 폴더 열거를 없앴다. 파일 부재와 불완전한 포트 기록은 기한 안에 다시 읽는다. 프로세스 종료, 기한 초과, 접근 오류는 실패한다. [결정적 경계 검사](../apps/aihack-desktop/tests/endpoint.mjs)와 실제 창 검사를 분리한다.
- 두 lock에서 aihack-runtime 하위 Windows normal/build 그래프의 패키지·버전 64행과 공통 엔진·난수·sha2 기능이 일치했다. 상위 앱에 따라 bitflags, memchr, proc-macro2, serde, serde_core, serde_json, syn, uuid, windows-sys의 활성 기능은 다르다. 제품 실행 결과로 별도 대조했다.
- 최초 Desktop 30건 중 29건 통과. A54·55 각 5건 통과. loot-original-Blessed-key에서 지도 포커스 복원과 Tab 입력 순서가 충돌했다. 로드 직후 canvas:focus를 기다린 뒤 기존 Tab 횟수·대상·실제 획득 결과 검사를 그대로 실행했다. 중간 실행에서 복원 질문 두 건도 지도 포커스를 기다리다 시간 초과가 났다. 질문은 기존 대화상자 대기를 유지하고 일반 로드에만 지도 포커스 대기를 적용했다.
- 증거는 target/v04/P9의 history-red.log, history-green.log, cross2.log, compat1.log, e2e.log 및 후속 실행 로그에 분리했다. 이전 감사 보고서와 저장 원본은 변경하지 않았다.

## 검증 내역

- 루트 `cargo test --workspace --all-targets --locked --no-fail-fast` 결과 상위 실행 114개, 687건 통과, 실패와 무시 0건. 슬롯 잠금 하위 프로세스의 1건은 중복 합산하지 않았다. test debug=0, incremental=false, aihack-runtime·aihack-core의 test opt-level=1, -j 4를 사용했다. 전체 실행 시작 시점에는 P9의 이력 회귀 2건이 포함됐다.
- 뒤에 추가한 대조군과 호환성 검사를 포함해 최종 v04_p9 4건, audit44_remediation 3건, r8_documentation 14건을 다시 실행했다. 원본 경로 없이 재생성한 표본도 통과했다. 전체 실행 후 추가된 ConPTY 예제는 별도 빌드하고 실제 교환에 사용했다.
- 두 workspace에서 fmt와 Clippy -D warnings 통과. Desktop Rust 5건 통과. Classic·Headless 개별 release, Desktop typecheck·Vite·Tauri no-bundle locked release 성공. 기존 node_modules를 보존하고 별도 경로에 같은 잠금 파일로 npm ci --offline을 실행했다. 격리 빌드의 산출물 11개가 release용 dist와 SHA-256까지 같았다.
- 최종 npm run test:e2e 30/30 통과. 실제 WebView2 28건은 일반 18건과 A54·55 각 5건이며 나머지 2건은 포트 파일 경계 검사다. [check-p9.ps1](../scripts/check-p9.ps1) 전체 실행도 성공했다. 교환 경로 두 개의 9턴 결과 SHA-256은 모두 `0b68680108732d10`으로 시작한다.
- target/v04/P9의 final-workspace.log, check-final.log, exchange-final.log, e2e-final.log와 inputs.json을 기준으로 한다. .antigravity/archive/20261213-8a7467b96a23-V04-P9/evidence.zip에 선행 실패와 최종 로그, 입력 해시, 시험 코드, 대조군·교환 저장, 화면과 ANSI를 보존한다. 브라우저 프로필과 EXE는 제외한다.
- 실물 키보드와 NumLock 조합은 비차단 미실시다. A50-CAT-01의 아이템 23종과 DemiLich는 별도 HOLD다. Linux·설치 환경·배포 검증은 이번 교환 검증에 포함하지 않았다. P9 판정은 독립 감사에 맡기고 P10은 착수하지 않았다.
