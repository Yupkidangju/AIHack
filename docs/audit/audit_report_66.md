# AIHack 감사 66 · GP-3 명령·대상·방향 선택

2026-12-15 12:35 KST · Windows x64 · **GP-3 HOLD · GP-4 진입 보류**

같은 열쇠로 동쪽 문과 현재 위치의 상자를 조작할 수 있을 때 Classic 옆 패널에서 열쇠 이름만 클릭해도 상자가 잠기고 한 턴이 소비된다. 실제 Classic 릴리즈 실행 파일의 결과는 상자를 명시적으로 고른 저장과 바이트 단위로 일치했다. 이 한 건이 차단 사유다.

|ID|판정|영향|
|---|---|---|
|A66-IMP-01|Major · Needs Fix|Classic 옆 패널의 도구 선택이 대상을 임의 확정한다.|
|A66-DBG-01|Minor · Needs Fix|Desktop 모달을 연 채 화면을 좁히고 취소하면 초점이 BODY에 남는다.|

**검토 독립성** · 같은 세션에서 직전 GP-3 구현도 수행했다. 새 출력 폴더, 별도 판정기와 실창 입력으로 검증했다. 별도 감사자에 의한 독립 승인으로 집계할 수 없다. 이 감사 턴에서는 제품 소스·테스트·설정·구현 문서와 기존 보고서를 수정하지 않았다.

## 1. 범위와 입력

- [프로젝트 규칙](../../AGENTS.md), [감사 표준](../../AI_AUDIT_DOC_STANDARD.md) §3.1·6~9, [명세](../../spec.md#L17), [설계](../../designs.md#L15), [ADR-0048](../../DESIGN_DECISIONS.md), [로드맵](../GAMEPLAY_REWORK_ROADMAP.md#L73), [코더 인계](../CODER_HANDOFF_GAMEPLAY_REWORK.md), [GP-3 결과와 요청](../gameplay/GP-3.md), [세션](../V04_P7_SESSION.md), [Desktop](../V04_P8_DESKTOP.md)을 기준으로 했다.
- HEAD `eec04391f8bb0f8bc621acfed170a744b46eb6be` 위 변경·미추적 69개 및 실행 파일 3개. run1/inputs.json의 72개 해시와 GP3 보존 ZIP 172개 항목을 현재 파일과 대조했다. 불일치 0건. 실행 파일 SHA-256 앞 16자리는 Classic `1170dbb59bedbb47`, Desktop `7687947e6683dd24`, Headless `419590165d5aed5d`다.
- [엔진](../../crates/aihack-core/src/action.rs)의 44종과 [전이표](../gameplay/GP-3.md#L15)의 순서·명칭이 일치했다. 9개 대표 행동의 키·목록·행·클릭과 같은 저장에서 취소·재개·반복 및 잘못된 선택을 확인했다. 44종 각각의 전 진입점을 실측했다는 의미는 아니다.
- [감사 65](audit_report_65.md)의 GP-2 PASS와 A64-IMP-01·A64-DBG-01 종결을 유지한다. GP-1·2 관련 회귀를 재실행했다.

## 2. 제외 범위

GP-4 루팅 정책, GP-5~7, 전체 원작 대응, 외부 모델 연결, 배포·설치 및 전 제품 보안 감사는 제외했다. 실물 101/103키·NumLock 전환은 사용자 지시대로 미실시·비차단이다. 시드 42의 인위적 저장은 자연 획득 사례로 집계하지 않았다.

## 3. Pass 1 · 구현 적합성

### A66-IMP-01 · Classic 옆 패널에서 열쇠 대상 선택 생략

**Major · Needs Fix · Coder · IMP-001 / TEST-001**

- **기준** · [명세](../../spec.md#L17), [Apply 전이](../gameplay/GP-3.md#L47)와 [현재 칸 선택](../gameplay/GP-3.md#L85). 필수 선택 전에는 제출하지 않는다. 옆 패널이 기본 행동을 바로 제공하는 것은 허용돼도 열쇠 행에는 문과 상자 중 어느 대상인지 표시되지 않는다.
- **조건** · F, Mage 시드 42, Main 1 (13,5), 미리 저장한 `pairs/gp3.json`. 가방의 n skeleton key와 o chest, 동쪽 (14,5)의 닫힌 문이 동시에 있다. n의 공개 Apply 후보는 None과 East 두 개다. 140×60에서 지도를 호버하지 않은 채 오른쪽의 `n skeleton key BUC?`를 클릭한다. 화면 0기준 (98,30), 터미널 1기준 열 99·행 31이다.
- **기대** · 클릭 직후 직접 키 a → n처럼 방향과 현재 위치 선택을 기다린다. Esc까지 명령·턴·RNG·문·상자 변화가 없어야 한다.
- **실측** · [입력 변환](../../apps/aihack-tui/src/tui/input.rs#L148)은 감정 두루마리만 분기한다. [기본 도구 명령](../../apps/aihack-tui/src/tui/input.rs#L480)은 direction을 None으로 고정한다. None이 합법적이면 [행 클릭](../../apps/aihack-tui/src/tui/input.rs#L435)이 바로 제출한다. [직접 키](../../apps/aihack-tui/src/tui/play_menu.rs#L389)와 [i 메뉴](../../apps/aihack-tui/src/tui/play_menu.rs#L839)는 방향 후보를 먼저 확인한다. Desktop Pack과 직접 키도 두 행을 제시한다.

|같은 저장에서 시작|선택 결과|턴 / RNG 추출 수|저장 SHA-256 앞 16자리|
|---|---|---|---|
|Classic a → n, Desktop n 행 → a|선택 대기|0 / 0|미제출|
|Classic a → n → l → S|동쪽 문 잠금|1 / 1|6dc2404bf15d4b5d|
|Classic a → n → . → S|상자 잠금|1 / 1|7df56e370ed83e2f|
|Classic 옆 패널 n 클릭 → S|상자 잠금, 몬스터 이동까지 진행|1 / 1|7df56e370ed83e2f|

- **반례와 영향** · 문에서 떨어진 (8,4)의 현재 위치 단독 후보는 키와 클릭 모두 정상적으로 한 번 실행된다. 같은 패널의 i 감정 두루마리는 0턴으로 대상 선택을 유지한다. 문제가 생기는 조건은 현재 위치와 방향 후보가 함께 있는 도구다. 의도하지 않은 잠금과 턴 소모는 Esc로 되돌릴 수 없다.
- **시정 방향** · 옆 패널도 같은 도구의 모든 공개 Apply 후보를 검토한다. 방향 후보가 있으면 기존 ChooseItem 단계로 보내고, 방향이 필요 없는 도구의 기존 즉시 실행은 유지한다. 방향 전용·후보 없음도 포함해 세 진입점의 판단을 공유한다. 엔진의 None 의미나 저장 형식 변경은 필요 없다.
- **재감사** · 실제 패널 좌표 클릭 뒤 턴 0과 선택 목록을 먼저 검사한다. Esc·5·점·동쪽을 별도 초기 상태에서 적용한다. 점과 동쪽은 표의 각 대조 저장과 비교한다. 기존 [GP-3 회귀](../../tests/v04_p4/gp3.rs)는 i 안의 개별 행과 전체 목록을 다루며 이 패널을 누르지 않는다.

## 4. Pass 2 · 디버그와 품질

### A66-DBG-01 · 창을 좁힌 뒤 모달 취소 시 초점 소실

**Minor · Needs Fix · Coder · TEST-001**

- **기준** · [초점 복원](../../designs.md#L15)과 [반응형 화면](../../designs.md#L76). 취소 후 유효한 조작 위치로 돌아가야 한다.
- **재현** · Desktop 실창, 1200×800, Map 영역과 Pack이 함께 보일 때 n 행 클릭 → a → 방향 선택 중 800×600으로 축소 → Esc. 같은 크기에서 바로 취소하는 대조도 실시했다.
- **기대와 실제** · 넓은 창에서는 n 버튼으로 돌아왔다. 축소 후에는 Map과 canvas가 보이는데도 두 프레임 뒤 activeElement가 BODY였다. 두 경우 모두 game_view 전체와 요청 번호는 동일했다. 턴 소모나 게임 상태 변경은 없어 단독 차단 사유로 분류하지 않았다.
- **원인** · [Modal 종료](../../apps/aihack-desktop/src/Panels.tsx#L37)가 isConnected만 검사한다. [1023px 이하 규칙](../../apps/aihack-desktop/src/style.css#L913)은 이전 버튼을 DOM에 둔 채 패널을 숨긴다. 숨은 버튼의 focus가 실패해도 복귀 처리가 끝난다. [검색 종료](../../apps/aihack-desktop/src/main.tsx#L105)와 별도 경로다.
- **수정과 재감사** · 원래 버튼에 실제로 초점을 줄 수 없으면 현재 보이는 지도나 활성 탭으로 복귀시킨다. 기존 행이 보이면 행 복귀를 유지한다. 1024→1023 및 1200→800에서 Esc와 닫기 클릭, 취소 이후 키 반복 미제출과 새 입력을 확인한다. `probe.mjs`, `independent.log`의 wide cancel / narrow cancel과 `narrow.png` 참조.

### 통과 및 검증 한계

- 기존 Rust 9개 대상 111건과 WebView2 17건이 통과했다. Rust 자식 실행의 중복 출력은 제외했다. Node 집계는 부모 검사 한 건을 포함한다. 초기 구현 때 실패했던 가방 전환 직후 Esc와 resize-without-key, 빠른 문 개방, 5·NumPad5 보호, 장비 해제도 통과했다.
- 감정·침지·소원·시전·각인·도구·투척·완드와 기사 갑옷 해제의 9개 Classic 저장이 감사 중 새로 생성한 Desktop 결과와 일치했다. 위 두 반례는 통과한 테스트의 진입점과 화면 전환 조건을 바꾸어 발견했다.
- P9 제어 테스트 4건은 111건에 포함된다. P9 전체 실창 교환은 세 실행 파일이 동일해 기존 `exchange-c5109f84fb124b3a8a24770446cd687d`의 양방향 각 9개 체크포인트와 후속 재생 저장을 대조군에 다시 바이트 비교했다. 20개 모두 일치했다. 빌드, 전체 E2E 및 전체 P9 실행을 새로 반복하지 않았다.

## 5. Pass 3 · 보안과 공개 범위

**Verified · 이번 선택 경계에 신규 지적 없음.** [관측](../../crates/aihack-runtime/src/observation.rs#L1358), [후보 투영](../../crates/aihack-runtime/src/adapter/view.rs#L635), [세션 검증](../../crates/aihack-runtime/src/adapter/protocol.rs#L177), [Desktop 단계](../../apps/aihack-desktop/src/selection.ts)와 [입력](../../apps/aihack-desktop/src/main.tsx#L208)을 대조했다.

- 감사용 통제 저장에서 ScrollIdentify와 WandWishing의 종류 지식만 제거했다. Classic과 Desktop 모두 지정 감정 7→0, 소원 8→0이었다. 미확인 i는 DURAL FEN 외형으로 읽기 1회, p는 bone wand의 방향 8개를 제시했다. 취소는 미제출이고 원래 저장에서는 두 명시 선택이 복구됐다.
- 이전 세션과 이전 리비전의 ID를 새 헤더로 보내면 InvalidChoice, 같은 요청 재전송은 Duplicate였다. P7의 Stale, 복원 방향이 이동으로 재사용되지 않는 조건, 질문 취소, 숨은 문·미관측 생물의 공개 응답 동등성도 통과했다. A66-IMP-01은 허용된 두 행동 중 UI가 하나를 임의로 제출하는 결함이다.

## 6. 교차 판단

옆 패널의 기본 행동과 명시 대상 선택은 공존할 수 있다. 단독 도구 사용은 유지하고 복수 대상일 때만 추가 선택을 요구하면 된다. 두 결함 모두 공개 관측과 엔진 규칙을 그대로 두고 수정할 수 있다.

## 7. PASS 이전 조치

A66-IMP-01의 잘못된 즉시 실행을 제거하고 실제 옆 패널 클릭 회귀를 확보한다. A66-DBG-01은 같은 시정 단계에서 처리하거나 보류 사유와 담당을 명시한 Known Issue로 관리한다.

## 8. 수용 위험 및 잔여 범위

이번 감사에서 새로 수용 처리한 위험은 없다. GP-1 PASS 및 GP-2 PASS는 유지한다. 실기 검증 보류와 별도 감사자 검토 여부는 각각 독립적으로 표시한다.

## 9. 명세 확인

Needs Spec Clarification 없음. 숨겨진 호출 위치에서의 구체적인 대체 초점은 현재 보이는 화면의 조작 가능성을 기준으로 코더가 정하고 문서와 동기화한다.

## 10. 재현 자료와 재감사 체크리스트

공통 위치는 `target/v04/gameplay/GP-3/audit66/`이다. 새 실행에서는 별도 빈 폴더로 복사하고 체크 스크립트의 출력 경로를 해당 폴더로 바꾼다.

1. [GP-3 실행 환경](../gameplay/GP-3.md#L137)과 같은 Cargo 옵션을 적용하고 AIHACK_GP3_CAPTURE를 새 pairs 경로로 지정한다. cargo test --locked @opt -p aihack --test v04_p4 --test gp1 --test gp2 --test v04_p7 --test v04_p8 --test v04_p9 --test save_load --test save_validation --test audit60_remediation --no-fail-fast -- --nocapture 결과가 replay.log다.
2. Desktop 경로에서 AIHACK_GP3_COMPARE를 동일 pairs로 설정하고 별도 배치로 `node --test --test-concurrency=1 --test-name-pattern="gp3-|a60-door-next-frame|gp1-a62-resize-without-key" tests/gp3.mjs tests/gp3-boundaries.mjs tests/audit60.mjs tests/gp1.mjs`를 실행한다. web.log와 matched.txt를 참조한다.
3. check.ps1·check.rs는 Classic 프레임·이벤트와 단독 후보를 대조하고 unknown.json을 만든다. probe.mjs는 격리된 WebView2에서 미확인 저장, 두 폭의 취소와 동쪽 문을 대조한다. 실창 캡처는 `target/v04/P8/webview/gp3-audit66-extra/`에 있다.
4. pty2.rs는 [ConPTY 실행기](../../apps/aihack-tui/examples/p9_classic.rs)의 감사용 사본이다. 140×60, @는 SGR 좌클릭·해제다. p9-sandbox 파일이 있는 별도 폴더마다 pairs/gp3.json을 quick-save.json으로 복사한 뒤 `pty2.exe <Classic EXE> <폴더> load <입력> <이름>`으로 anlS, an.S, @S를 각각 실행했다. 처음 @ 뒤에 Esc까지 보낸 pty-side는 저장 대기 시간 초과로 판정에서 제외했다. pty-side2는 클릭 직후 S로 검사했다. 수정 후에는 @S의 저장 시간 초과를 성공으로 해석하지 말고 모달 표시를 확인하고 Esc나 명시 선택 후 저장한다.
5. oracles.py는 보존 결과에서 원래 두 결함이 나타나면 코드 1을 낸다. 이번에 두 ID 모두 검출했다. 수정 후에는 새 로그와 저장으로 위 긍정 조건까지 검증하고 원래 ID에 연결한다.
6. 로컬 보존본 `.antigravity/archive/20261215-eec04391f8bb-GP3-Audit66/evidence.zip`의 50개 항목을 원본과 대조했다. SHA-256은 `b4ca34d4dda6c501266682d4403853b8c1757273f2df343b7454c7a3addb0c38`이다.

## 11. 최종 판정

**HOLD** · 사용자가 대상을 선택하기 전에 실제 게임 상태가 바뀌는 A66-IMP-01이 남았다. GP-3 재감사 통과 전 GP-4에 착수하지 않는다. 이번 판정에는 배포 승인이 포함되지 않는다.

## 12. Coder Handoff

~~~text
docs/audit/audit_report_66.md를 spec.md, designs.md, docs/gameplay/GP-3.md 및 실제 코드와 대조하세요.
GP-3 범위에서 A66-IMP-01과 A66-DBG-01을 실패 회귀로 먼저 고정한 뒤 수정하세요.
Classic 옆 패널 열쇠 클릭에서 문·상자 선택 전 0턴을 지키고, Desktop에서 모달 중 창을 좁힌 뒤 취소하면 유효한 초점으로 복귀하도록 하세요.
단독 도구, 명시 선택·취소, 반복 입력, GP-1·2와 저장 호환을 검증하고 결과와 증거를 남겨 재감사를 요청하세요. GP-4는 보류합니다.
~~~
