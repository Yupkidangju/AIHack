# AIHack 감사 61 · 게임플레이 감사 60 재감사 #1

2026-12-14 17:44 KST · Windows x64 · **HOLD · 수정본 배포 권고 보류**

[감사 60](audit_report_60.md)의 과적 복구와 대각선·선택 단계 문제는 해소됐다. 물품 선택·이력과 기도 위험 안내에는 남은 문제가 있다. 특히 Classic에서 과적 경고와 기도 위험이 겹치면 신벌 위험이 기본 화면에서 사라진다. **이번 판정은 게시 후 수정 작업본에 적용한다.** 기존 0.4.0 배포본에 대한 이전 판정은 유지한다.

## 1. 감사 범위와 근거

- 기준은 `eec04391f8bb0f8bc621acfed170a744b46eb6be` 위의 미커밋 변경이다. 시작 시 변경·미추적 35개 파일을 고정했다. [시정 기록](audit_report_60_remediation.md)에 연결된 입력 40개와 시정 보존 ZIP 163개 항목을 각각 현재 파일과 해시 대조했다. 새로 실행한 release EXE SHA-256 앞 16자리는 Classic `721648deed2d6e64`, Desktop `3e247cfcbd501d2d`다.
- [프로젝트 규칙](../../AGENTS.md), [감사 표준](../../AI_AUDIT_DOC_STANDARD.md) §3.1·6·9·16~17, [명세](../../spec.md), [설계](../../designs.md), [ADR-0048](../../DESIGN_DECISIONS.md), [구현 요약](../../IMPLEMENTATION_SUMMARY.md), [README](../../README.md), [변경 이력](../../CHANGELOG.md), [명령 기준](../V04_P4_COMMANDS.md), [Desktop 기준](../V04_P8_DESKTOP.md), [저장 교환](../V04_P9_EXCHANGE.md), [빌드 안내](../../BUILD_GUIDE.md) 및 [감사 계획](../../audit_roadmap.md)을 대조했다.
- 파일 범위는 runtime의 관측·조언·선택·세션·상점·아이템·저장, core 명령·저장, AI 계약과 LLM 명령 변환, Classic 입력·메뉴·렌더러, Desktop main·client·Panels·스타일·package.json 및 관련 회귀다. 감사용 탐침은 target 아래에만 만들었다.

## 2. 제외 범위와 미확인 사항

전체 워크스페이스, 원격 CI, 신규 배포 패키지, 실제 외부 모델 호출은 재실행하지 않았다. P9는 Rust 회귀를 재실행하고 양방향 전체 교환은 동일 입력의 시정 로그를 대조했다. 별도 칸반·환경 예제는 이번 판단에 사용하지 않았다. 물리 101/103키와 NumLock 조합은 사용자 지시대로 미실시·비차단이다. 키 입력은 실제 WebView2 창과 ConPTY로 검증했다. 추가로 만든 장검·상점 표본은 엔진 검증을 통과하는 통제 상태(F)이며 자연 발생 빈도는 판단하지 않는다.

## 3. Pass 1 · 구현 준수

|원래 ID · Re-audit #1|상태|변경 경로와 독립 확인|
|---|---|---|
|A60-IMP-01 · Major|Verified|[공통 조언](../../crates/aihack-runtime/src/adapter/advice.rs)과 두 UI. 140/140 이동, 160/140에서 초과량·회복 행동 표시, 차단 시 상태 보존, 물약 소비와 장검 내려놓기 후 39턴 재이동을 확인했다.|
|A60-IMP-02 · Major|Verified|[입력 단계](../../apps/aihack-desktop/src/main.tsx#L215)와 [장비 슬롯 연결](../../crates/aihack-runtime/src/adapter/view.rs#L560). 7 → 4 → 7 → 3에서 동쪽 생물 안내와 3턴 유지, 2로 4턴 진입. Mage b만 8방향, 남서·북동 키와 클릭, 실제 두 지팡이 사용 횟수, 갑옷 행 해제, 문 개방 직후 입력이 통과했다.|
|A60-IMP-03 · Major|Needs Fix|발밑과 포인터 분리, 장검·가죽 갑옷 개별 획득, 취소·이전 ID 거절, 마법 화살 지팡이 이름과 소비·투척 기록은 통과했다. 아래 A61-IMP-01과 A61-DBG-01이 남았다.|
|A60-IMP-04 · Major|Needs Fix|일반 상태에서 19/99와 0/80, 즉시 재시도 무턴, 두 번째 기도 HP 25·분노 1과 제단 구분은 통과했다. 과적 동시 상태에서 A61-IMP-02가 남았다. 효과 표시도 A61-IMP-03으로 추적한다.|

위 결과의 검사명은 [Rust 9건](../../tests/audit60_remediation.rs)과 [WebView2 7건](../../apps/aihack-desktop/tests/audit60.mjs)에서 확인할 수 있다. 공통 실행 명령과 보존 자료는 10절에 있다.

### A61-IMP-01 · 감정된 동명 장검을 줍기 전에 구분할 수 없음

- **Pass 1 · Implementation · Major · Needs Fix · Coder** — 공개된 수치를 선택 문구로 옮기는 과정에서 정보가 빠진다. A60-IMP-03과 연결된다.
- **근거·실제** — `pair.json`은 같은 칸에 수량 1·Uncursed인 장검 +0과 +3을 둔 F 표본이다. 공개 지도에는 bonus 0과 3이 있다. [floor_label](../../crates/aihack-runtime/src/adapter/view.rs#L60)은 수량·BUC·미결제 금액만 추가한다. Desktop 발밑과 쉼표 목록, Classic 80×24의 두 선택이 모두 `Pickup long sword x1 Uncursed`로 표시됐다. 두 ID는 달랐고 1번은 +0, 2번은 +3을 획득했다. `extra.log`, `boundaries.log`, `pair.png`, `pty-pair/pair.ansi`에 남겼다.
- **기대·영향** — 이미 감정한 차이는 행동 전에 구별할 수 있어야 한다. 현재는 번호만으로 어느 장검을 집을지 알 수 없어 턴과 무게를 소모한 뒤에야 알 수 있다. ID 오실행은 관측되지 않았다.
- **수정·재감사** — 두 UI의 발밑·선택 행이 공개 ItemFacts의 알려진 +0·강화·잔량·부식 등 식별에 필요한 정보를 공유하게 한다. 동일 이름과 동일 BUC에서 순서 교체, 숫자·클릭, 취소, 재로드를 대조한다. 미감정 수치만 다른 대조군은 표시가 같아야 한다.

### A61-IMP-02 · 과적 중 Classic 기본 화면에서 기도 위험 경고가 사라짐

- **Pass 1 · Implementation · Major · Needs Fix · Coder** — [Classic 명령 제목](../../apps/aihack-tui/src/tui/mod.rs#L1770)이 overload와 prayer 중 하나만 고른다. A60-IMP-04의 상태 조합 누락이다.
- **재현** — 감사 60의 원래 `loot-save.json` 복사본을 L로 연다. 37턴 160/140에서 p → 점 19회 → S → p → S를 실행한다. 실제 80×24 ConPTY의 두 저장과 동일 상태를 렌더링한 60×24·80×24·136×42 TestBackend를 대조했다.
- **기대·실제·영향** — 57턴에 명령 대기 0, 신앙 대기 80이다. 공통 공개 응답에는 `Pray: ready · wrath risk: 80 turns, anger 0`이 있지만 세 해상도 모두 기본 화면에 과적만 표시됐다. 별도 명령 목록에서는 위험을 조회할 수 있다. 직접 p는 즉시 실행돼 58턴에 신벌 7 피해, HP 27→20, 분노 1이 됐다. 비과적 대조군에서는 같은 위험 80이 표시됐다. `combined.log`, `screen-heavy-19-80.txt`, `screen-regular-19-80.txt`, `pty-combined.log` 참조.
- **수정·재감사** — 과적 정보와 실행 가능한 위험 명령의 경고가 동시에 보이도록 배치한다. 세 크기·직접 키·목록에서 확인하고 표시만으로 턴·RNG가 변하지 않는지 검증한다. 신벌 판정이나 확인 입력 정책을 변경할 필요는 없다.

### A61-IMP-03 · 첫 기도의 실제 효과 안내 부족

- **Pass 1 · Implementation · Minor · Needs Fix · Coder** — 시드 42 기사로 Desktop 명령 목록에서 첫 기도를 실행했다. 공개 luck은 0→1이지만 기본 화면과 최근 기록에서 확인되는 결과는 대기 설정과 위험 안내뿐이다. Classic 기본 화면도 운을 표시하지 않는다. `boundaries.log`, `first-prayer.png`, `combined.log` 참조.
- **기대·영향·후속** — 원래 제보자가 기도 효과를 알아볼 수 있도록 이미 공개된 실제 변화를 알려야 한다. [PrayerOffered 문구](../../crates/aihack-runtime/src/adapter/view.rs#L37)와 상태 표시를 대조해 첫 기도·운 상한·신벌·제단의 실제 변화만 검증한다. 이 건은 단독으로 통과를 차단하지 않는다.

## 4. Pass 2 · 실행 품질과 기록 정합성

### A61-DBG-01 · 상점 매입 이력이 이전 묶음 수량을 획득량으로 기록함

- **Pass 2 · Debug · Major · Needs Fix · Coder** — A60-IMP-03의 공통 획득 이력이 구매 경로에서 다른 의미로 기록된다. [상점 구매](../../crates/aihack-runtime/src/systems/shop.rs#L109)는 기존 묶음에 하나를 더하거나 새 개체를 만든다. [기록 생성](../../crates/aihack-runtime/src/session.rs#L191)은 구매를 별도로 구분하지 않고 변경 전 개체를 찾는다.
- **재현** — 시드 42 기사, Main 2 상점, 금액 1000의 통제 저장 `shop.json`에서 식량 두 번과 보유하지 않은 미감정 물약 한 번을 실제 명령 창으로 매입했다. `extra.log`, `boundaries.log`, `purchases.png`, `shop-final.json` 참조.
- **기대·실제** — 식량은 1→2→3이며 매회 금화 45와 무게 +20에 해당하는 1개를 샀다. 첫 메시지는 x1, 두 번째는 `+ pickup d food ration x2 (+20 wt, 160/140, 20 over)`다. 새 물약은 변경 전 개체가 없어 `+ pickup f`만 남고 별도 Bought 줄에 공개 외형과 금액이 표시된다. 실제 수량은 맞지만 두 번째 구매가 잘못 기록되며 저장과 화면 재로딩 뒤에도 유지된다.
- **수정·재감사** — 구매 시 발생한 수량과 공개 외형, 결과 문자를 거래 결과에서 확보한다. 합산 전 보유량과 획득량을 분리한다. 새 개체·기존 묶음 1개·2개 이상·미감정 구매를 검사하고 정상 줍기·용기 꺼내기·청구액·이전 저장 복원도 재확인한다.

### 호환성

Classic release 80×24에서 37턴 과적 표본의 h → S 후 파일은 원본과 SHA-256이 같았다. 이어서 q → e → h → S는 39턴에 도달했다. 7 → 4 → 7 → 3의 거절과 2의 성공도 실제 입력으로 대조했다. 변경된 P6 입력기는 발밑 다중 대상에서만 첫 항목 선택을 추가한다. 기존 키 파일은 그대로이며 2,135턴 승천과 692턴 사망의 규칙 해시는 각각 `8eb83194ee9e2b69`, `b5f96ddfe3d3e8e8`을 유지했다. 새 PickupItem을 포함한 리플레이의 구 엔진 재생과 구 엔진 재저장 시 item_notes 보존은 지원 범위 밖이다.

## 5. Pass 3 · 공개 정보·저장 경계

[저장 검증](../../crates/aihack-runtime/src/save.rs#L626)의 공개 인덱스 소속·사건 종류·길이·제어문자 조건과 [관측 투영](../../crates/aihack-runtime/src/session.rs#L566)의 상대 인덱스를 대조했다. 통제 표본의 제어문자 삽입과 공개 범위 밖 참조는 거절됐다. 기존 미감정 소비·이후 감정과 보이지 않은 투척 착지, 이전 설명 없는 저장, AI 계약 검사가 통과했다. 화면이 `murky potion`만 표시한 상태에서 실제 종류를 노출하지 않았다. [새 대상 선택](../../crates/aihack-runtime/src/systems/items.rs#L85)은 플레이어의 층·칸을 검증하고 제한된 AI 후보에서는 제외한다. 검사 범위에서 새 보안 차단 사항은 확인되지 않았다. 외부 편집 이력의 진위는 ADR-0046의 제한을 유지한다.

## 6. 교차 관점 충돌

공개된 강화 정보만 사용하면 발밑 구분과 미감정 보호를 함께 충족한다. 과적 안내와 기도 경고는 배치 문제다. 두 요구를 동시에 충족할 수 있어 미해결 계약 충돌은 없다.

## 7. 통과 전 필수 시정

A61-IMP-01, A61-IMP-02, A61-DBG-01 세 건을 먼저 고정한다. 기존 회귀가 사물 종류가 다른 한 쌍, 과적과 기도를 분리한 상태, 일반 획득만으로 이 조합을 검출하지 못했다. 동일한 검사 횟수를 늘리기보다 새로 확인한 상태 조합과 구매 전후 수량을 검증해야 한다.

## 8. 수용 위험과 후속

신규 Accepted Risk는 없다. A61-IMP-03은 비차단 후속이다. A50-CAT-01은 별도 HOLD이며 실물 키보드 미실시는 차단 근거에 포함하지 않는다.

## 9. 명세 확인 필요

A60-SPEC-01 개인 이름, A60-SPEC-02 직업별 지급·자동 장착, A60-SPEC-03 원작 명령 확장은 Needs Spec Clarification으로 유지한다. [시정 범위](audit_report_60_remediation.md)에 따라 이번 판정에서 분리했다.

## 10. 재현 명령과 증거

기존 검사 **128건 통과**. 루트 12개 대상 111건, P6 5건, Desktop Rust 5건, 실제 WebView2 7건이다. 잠금 자식 프로세스, 추가 감사 탐침, 문서 재실행은 합산하지 않았다. 타입 검사와 git diff --check도 통과했다. 기존 LF 변환 예고가 있었다.

~~~powershell
$env:CARGO_PROFILE_TEST_DEBUG = "0"
$env:CARGO_PROFILE_TEST_INCREMENTAL = "false"
$env:CARGO_TARGET_DIR = "$pwd/target/v04-p1"
$env:AIHACK_A60_DIR = "$pwd/target/v04/audit60"
cargo test --locked --config profile.test.package.aihack-runtime.opt-level=1 --config profile.test.package.aihack-core.opt-level=1 -p aihack --test audit60_remediation --test audit44_remediation --test v04_p4 --test v04_p5 --test v04_p7 --test v04_p8 --test v04_p9 --test save_validation --test save_load --test ui_screens --test ai_api_schema --test r8_documentation --no-fail-fast -- --nocapture
cargo test --locked --config profile.test.package.aihack-runtime.opt-level=1 --config profile.test.package.aihack-core.opt-level=1 -p aihack --test v04_p6 -- --nocapture
$env:CARGO_TARGET_DIR = "$pwd/target/v04-desktop"
cargo test --locked --manifest-path apps/aihack-desktop/src-tauri/Cargo.toml
Push-Location apps/aihack-desktop
npm run typecheck
node --test --test-concurrency=1 tests/audit60.mjs
Pop-Location
~~~

- 원시 근거는 `target/v04/audit61/`, 화면은 `target/v04/P8/webview/audit61/` 및 `audit61-boundaries/`다. 보호한 감사 60의 과적 저장 SHA-256은 `2CF63C049E2099632774E0897856B63E7D911CCA9227AD17E14776857F6419BF`다.
- 보존 ZIP `.antigravity/archive/20261214-eec04391f8bb-V04-Audit61/evidence.zip`의 69개 항목을 원본과 해시 대조했다. ZIP SHA-256은 `B08087C9BB49BDAAE10D2D3EA5026E259D871EF847148E959ADBF9F2F45EB0C1`이다. 제품 코드, 기존 시험 코드·설정·문서 및 과거 증거는 수정하지 않았다.
- 재현 시 새 시험 폴더에 pair.json과 shop.json을 복사한다. 루트에서 위 Desktop 대상 경로를 유지하고 `node target/v04/audit61/boundaries.mjs <새 시험 폴더>`로 실행한다. 이 탐침은 관측 기록용이며 종료 코드가 결함 해소를 의미하지 않는다. Classic 결합 사례는 원본 복사본을 quick-save.json으로 둔 별도 폴더에서 3절의 키를 입력한다.

## 11. 최종 판정

**HOLD** · A60-IMP-01·02는 종결하고 A60-IMP-03·04는 재시정 후 위 세 차단 경로를 재감사한다. 정상 저장이나 수량 자체가 손상됐다는 근거는 없다.

## 12. Coder Handoff

~~~text
docs/audit/audit_report_61.md를 읽고 각 지적을 spec.md, designs.md, ADR-0048, 감사 60 시정 기록 및 실제 코드와 대조하세요. A61-IMP-01의 감정된 동명 장비 구분, A61-IMP-02의 Classic 과적 중 기도 위험, A61-DBG-01의 구매 획득 이력을 실패 회귀로 먼저 고정하고 필요한 부분을 수정하세요. 계약 변경은 문서에 먼저 반영하세요. A61-IMP-03은 별도 추적하고 미감정 은닉·기존 저장·턴·RNG를 유지한 전후 증거와 검증 결과를 남겨 재감사를 요청하세요.
~~~
