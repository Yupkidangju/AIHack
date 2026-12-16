# AIHack 감사 73 · GP-7 명령 대응과 승인 범위 구현

2026-12-15 20:00 KST · Windows x64 · **GP-7 HOLD**

저주받지 않은 기사 시작 물품 5개가 전부 `cursed` 검색에 걸렸다. Classic과 Desktop에서 검색 결과 전체를 선택하고 확정하면 장착 중인 세 개까지 바닥에 내려놓고 5턴이 지났다. 동명 내용물의 공개 상태가 사전에서 사라지는 문제와 미결제 소비 경로도 재현했다.

|ID|심각도·상태|판정|
|---|---|---|
|A73-IMP-01|Major · Needs Fix|두 UI의 사전 필터가 Cursed에 Uncursed를 포함해 일괄 선택 대상이 잘못된다.|
|A73-IMP-02|Major · Needs Fix|같은 용기에 든 동명·동수량 물건이 이미 감정됐어도 Take·Tip에서 구분되지 않는다.|
|A73-IMP-03|Major · Needs Fix|선결제 안내와 달리 가방의 미결제 음식·제물이 새 사전에서 소비된다.|
|GP7-01 · Z|Verified|미배정 Ctrl+P와 Ctrl+L로 기도·이동이 실행되지 않았다.|
|A68-IMP-01 · Re-audit #1|Minor · Verified|돌 38개·39개 조건의 마법 가방 중첩 후보와 실행 결과가 일치했다.|

## 1. 범위와 기준

[프로젝트 규칙](../../AGENTS.md), [감사 표준](../../AI_AUDIT_DOC_STANDARD.md) §3.1·6~9·16, [명세](../../spec.md), [설계](../../designs.md#L60), [ADR-0050](../../DESIGN_DECISIONS.md), [로드맵](../GAMEPLAY_REWORK_ROADMAP.md#L117), [코더 인계서](../CODER_HANDOFF_GAMEPLAY_REWORK.md), [승인안](../gameplay/GP-7.md#L7), [구현 결과](../gameplay/GP-7_implementation.md), [41행 원장](../gameplay/GP-7_coverage.csv)과 코드를 대조했다. 승인된 순서는 Z → A → B → C → D다. E~J는 보류, K·W·X는 신규 도입 제외로 구분했다.

HEAD `eec04391f8bb0f8bc621acfed170a744b46eb6be` 위 미커밋 135개 파일에서 시작했다. 구현 매니페스트 92개, GP7-impl ZIP 54개 항목, [감사 72](audit_report_72.md) ZIP 106개 항목이 현 파일과 일치했다. GP7-study는 승인 전 기록이라 이후 수정된 문서와 코드는 조사 시점과 구별했다. 실제 실행 파일 SHA-256 앞 16자리는 Classic `e24efb621b5eba7d`, Desktop `b81b761fea2a61d5`, Headless `23c16bd915c1a305`다.

## 2. 제외 범위

원작의 모든 포트·확률·명령 변형이나 41행 전부를 각 UI 실창에서 실행한 것은 아니다. 기능별 의미와 비용은 승인 범위에서 표본 점검했다. 실물 키보드와 물리 IME는 미실시·비차단이다. 실제 AI 호출, 전체 E2E·워크스페이스 전수 검사, 다른 OS, 온라인 게시와 릴리즈 승인은 제외했다. 제품 코드·테스트·설정·구현 문서는 변경하지 않았다.

## 3. Pass 1 · 구현 적합성

### 원본 분모와 승인 범위

[공식 가이드 §4](https://www.nethack.org/v367/Guidebook.html#toc_4)와 [3.6.7 등록 소스](https://github.com/NetHack/NetHack/blob/NetHack-3.6.7_Released/src/cmd.c#L3355-L3548)의 고정 사본 해시를 확인했다. 감사용 catalog.py로 HTML 표제와 C 등록명·처리기를 다시 추출했다. [입력표](../gameplay/GP-7_inputs.csv), [명령표](../gameplay/GP-7_commands.csv), [묶음](../gameplay/GP-7_groups.csv), [역방향](../gameplay/GP-7_reverse.csv)을 비교했다.

- 가이드 표제 213개·기능 118개, 명명된 등록 113개·처리기 112개다. 미배정 21개도 포함했다. 기능 합집합 120개와 추가 입력 기능 9개로 총 129개다.
- 입력 참조 753행의 파일·행 범위와 기능ID를 대조했다. 승인 전 역방향 72행의 양방향 연결 82쌍이 일치했다. 현재 [명령 열거형](../../crates/aihack-core/src/action.rs#L82)은 기존 44종에 Manage가 추가돼 45종이다.
- 채택 41개(Z 1·A 6·B 21·C 8·D 5), 보류 53개, 제외 35개로 합계가 맞는다. 승인 원장의 사전 주제는 55개 주제 안에 모두 존재했다. 주제의 존재와 동작의 적합성은 아래와 같이 별도로 판정했다.

### A73-IMP-01 · 저주 상태 검색이 반대 상태까지 선택

**Major · Needs Fix · Coder · IMP-001 / TEST-001**

- **기대** · [C의 BUC 검색](../gameplay/GP-7_implementation.md#L23)과 [기존 상태 검색](../../apps/aihack-desktop/src/Panels.tsx#L300) 기준으로 Cursed와 Uncursed가 구분돼야 한다. 해당하는 물건이 없으면 전체 선택으로도 실행할 수 없어야 한다.
- **재현** · 시드 42 기사 0턴 사본 ctrl/quick-save.json. 알려진 시작 물건 5개 모두 Uncursed다. Classic 실제 ConPTY에서 # → drop → Enter → cursed → * → ! → S. Desktop 실창에서 Drop → cursed → Select listed → Confirm selection → S.
- **실제** · 양쪽 모두 a 장검·b 가죽 갑옷·c 방패·d 식량·e 물약이 선택됐다. 확정 후 가방 5→0, 턴과 RNG 추출 수 각각 0→5. 양 UI 결과 SHA-256이 `0bdd7ef3f4d21785`로 시작하며 전체 바이트가 같다. 검색만으로 실행된 것은 아니며 잘못 구성된 선택을 확정한 결과다.
- **원인** · [Classic](../../apps/aihack-tui/src/tui/directory.rs#L41)과 [Desktop](../../apps/aihack-desktop/src/Directory.tsx#L33)이 모든 단어에 부분 문자열 검색을 쓴다. 소문자 uncursed 안의 cursed도 일치한다.
- **시정·재감사** · BUC 단어는 두 UI에서 같은 완전 일치 규칙으로 검색한다. 일반 이름·별칭 검색은 유지한다. Cursed·Uncursed·Blessed·미상 혼합, 여러 검색어, 전체·반전·역순, 미일치와 취소를 검증한다. 특히 원래 5개 모두 미선택이고 게임 상태 불변이어야 한다.
- **증거** · edges.log, cursed-selected.png, pty-drop/drop.ansi, pty-drop/drop-0.json, edge-filter/dropped.json.

### A73-IMP-02 · 사전에서 용기 안의 공개 속성 누락

**Major · Needs Fix · Coder · IMP-001 / TEST-001**

- **기대** · [화면 계약](../../designs.md#L60)과 [D 묶음](../gameplay/GP-7_groups.csv)대로 용기뿐 아니라 선택할 내용물 자체의 알려진 차이를 확정 전에 구분할 수 있어야 한다.
- **재현** · F bags.json의 동일한 바닥 자루 #1에 같은 수량의 돌 두 행을 넣고 첫째는 Cursed, 둘째는 Blessed로 감정했다. Pack에서 상태를 확인한 뒤 #의 Take 및 Tip을 열고 Blessed를 검색한다.
- **실제** · Pack에는 상태가 다르게 보인다. 사전에서는 Take 두 행의 표시가 서로 같고 Tip도 마찬가지다. Blessed 검색은 양쪽 모두 0행이다. 각각 새 저장에서 첫 행과 둘째 행을 선택하면 실제로 f에 Cursed 또는 Blessed 돌이 들어간다. 두 결과는 각 엔진 대조군과 일치했다. 선택 토큰은 올바르지만 사용자가 대상의 차이를 알 수 없다.
- **원인** · [사전 구성](../../crates/aihack-runtime/src/adapter/field.rs#L684)은 [이름·수량 중심의 표시](../../crates/aihack-runtime/src/adapter/view.rs#L423)를 재사용하며 자식의 공개 facts를 붙이지 않는다. 기존 [Classic C](../../apps/aihack-tui/src/tui/play_menu.rs#L617)와 Desktop Pack에는 구별 경로가 있다.
- **시정·재감사** · Take·Tip과 같은 성격의 Put에서 원본과 대상의 공개 속성을 구분한다. 알려진 BUC·강화·잔량·부식과 수량, 용기 출처를 같은 행에서 확인한다. 순서 교체, 미감정 대조, 상태 필터 및 부분 수량을 검사한다. 판정에 숨은 속성이나 원시 ID를 사용하지 않는다.
- **증거** · extra.log, edges.log, Take.png, Tip.png, pty-take·pty-tip, edge-bag/pick-0.json·pick-1.json. 기존 GP-4의 용기 순번 및 묶음 수량 종결은 유지한다.

### A73-IMP-03 · 미결제 가방 물건의 선결제 기준 불일치

**Major · Needs Fix · Coder · IMP-001**

- **기준** · [D 구현 경계](../gameplay/GP-7_implementation.md#L24)와 [Eat 안내](../../crates/aihack-runtime/src/adapter/field.rs#L188)는 음식과 제물의 선결제를 요구한다. 기존 단일 명령의 비용·의미 보존도 함께 적용한다.
- **재현** · F, Mines 1 상점에서 외상 80g이 남은 상태에 미결제 식량을 추가하고 집었다. g 식량의 단가는 45g, 총채무 125g, 보유금 500g이다. 바닥에서는 해당 식량이 Eat에 없었다. 가방에 넣은 뒤 # → Eat → g를 확정했다. 별도 동일 상태 사본에서 위치를 Main 3 제단으로 설정해 Offer도 검사했다.
- **실제** · 새 사전이 유료분 d와 미결제 g를 구분할 청구 표시 없이 모두 제시한다. Eat와 Offer 각각 g가 사라지고 2→3턴, 채무 125g·금화 500g이 유지됐다. Desktop Eat 저장은 엔진 대조군과 바이트가 일치했다. 채무 소실이나 무료 취득은 관측되지 않았다.
- **원인** · [기존 후보 재사용](../../crates/aihack-runtime/src/adapter/field.rs#L520)으로 들어오는 가방 Eat·Offer는 출처 문구만 붙는다. 바닥에는 [미결제 제외](../../crates/aihack-runtime/src/adapter/field.rs#L582)와 [실행부 검증](../../crates/aihack-runtime/src/session/manage.rs#L39)이 있다. 기존 소지품 단일 명령과 신규 사전의 진입 조건을 분리하지 않았다.
- **시정·재감사** · 신규 사전의 가방·바닥에 같은 선결제 기준을 적용하고 실행 직전에도 해당 후보의 자격을 확인한다. 기존 단일 명령을 일괄 변경하지 않는다. 미결제 행은 소비 전 미제출 또는 거절, 분할 정산 후에는 결제한 분량만 선택 가능해야 한다. 원점포·수량·채무·금화·저장 재개를 비교한다.
- **증거** · check.rs, unpaid.json·unpaid-Eat.json·unpaid-Offer.json, extra.log, unpaid-eat.png, edge-filter/quick-save.json. 제단 쪽은 공통 사전에서 확인했고 실제 창 검증은 음식 경로에 수행했다.

## 4. Pass 2 · 실행 품질과 재생

- **GP7-01 종결** · 이전 조사에서 Ctrl+P·Ctrl+L이 기도·이동으로 실행됐다. [Classic 입력](../../apps/aihack-tui/src/tui/mod.rs#L2329) 수정 후 실제 80×24 ConPTY 사본에서 각각 0턴·RNG 0이고 두 저장 모두 원본과 같았다. Desktop도 두 키는 미제출, 새 p는 한 번만 실행됐다. 합성 Ctrl·Alt 검사도 통과했다.
- **A68-IMP-01 종결** · [감사 68](audit_report_68.md)의 38·39개 경계와 비공개 중첩 쌍을 재확인했다. 원래 39개 사본에서 Classic C → 2 → f와 Desktop의 해당 행 실행 결과가 모두 1턴·RNG 3·9 피해였다. 양쪽 저장 전체가 일치했다.
- 부분 줍기·분리·문자 변경·합산·버리기·보관·회수·쏟기와 재로드, 0턴 문자 변경 후 부분 버리기의 재생이 통과했다. 독립 표본에서 Split·Letter는 0턴·RNG 0, Z로 재배정 후 한 개 Drop은 1턴·RNG 1이며 기록도 Z와 x1이었다.
- 실제 상점의 같은 입력 사본으로 두 UI에서 미결제 두루마리 1개만 집어 1턴·RNG 2·채무 80g·금화 500g, Settle 뒤 2턴·RNG 4·채무 0·금화 420g을 확인했다. 두 시점 모두 저장이 일치했다. Desktop 37행 전체 선택·반전·필터·역순·숨은 선택 후 두 행을 실행해 35개가 남았다.
- 독립 검사에서 중복·작업 혼합·두 번째 수량 초과는 첫 실행 전 전체 저장 불변이었다. 과적이 새로 발생한 기존 회귀와 독 피해가 발생한 추가 표본에서 두 행 중 한 행만 완료됐다. 승인된 첫 행은 보존됐다.

## 5. Pass 3 · 공개 범위와 세션

[공통 사전](../../crates/aihack-runtime/src/adapter/field.rs#L763), [세션 요청](../../crates/aihack-runtime/src/adapter/protocol.rs#L330), [Tauri 제출](../../apps/aihack-desktop/src-tauri/src/lib.rs), [화면 입력](../../apps/aihack-desktop/src/main.tsx#L262), [Manage 실행](../../crates/aihack-runtime/src/session/manage.rs)을 대조했다. 확인한 경로에서 다른 세션·이전 리비전 토큰은 거절됐고 비공개 행동 원본은 행의 직렬화 대상에서 빠졌다. 중첩 내용만 다른 대조군과 공개 전후 회귀를 확인했다. 새로 확인한 문제는 공개해야 할 정보의 누락 및 자격 판정이다. 전 제품 보안 통과를 뜻하지 않는다.

## 6. 교차 판단

표시로 대상을 재구성하면 같은 이름의 다른 개체가 섞일 수 있다. 토큰과 현재 후보의 결합을 유지하고 공개 사실·검색 조건·선택 자격을 시정한다. 선결제 보완은 기존 단일 행동과 저장 재생의 의미를 유지하는 범위에서 진행한다.

## 7. PASS 이전 조치

A73-IMP-01·02·03을 실패 회귀로 고정하고 각각 재현·시정해야 한다. 수정 후 양쪽 클라이언트에서 선택 전 표시와 실제 저장을 함께 대조한다. 기존 회귀 통과만으로 세 지적을 닫지 않는다.

## 8. 수용 위험 및 기존 판정

신규 Accepted Risk는 없다. GP-1~6의 기존 판정은 유지한다. A70-IMP-01은 별도 비차단 후속이다. 원작 미채택 기능은 이번 판정의 결함 수에 포함하지 않았다.

## 9. 명세 확인

현행 사전의 선결제 안내와 실제 결과가 다르다. 소지품의 외상 소비까지 신규 사전에서 허용하는 방향으로 바꾸려면 계약·사용자 안내·남은 채무 처리와 승인 근거를 먼저 일치시킨다. 이번 보고서는 기존 단일 명령 정책의 변경을 요구하지 않는다.

## 10. 실행 근거와 재감사 방법

- `target/v04/gameplay/GP-7/audit73/`에 자료를 분리했다. 루트 Rust 15개 대상 174건, TUI·Headless 69건, 실제 WebView2 6개 고유 테스트 통과. 첫 이름 필터가 GP-7 파일의 공백 포함 테스트 이름을 선택하지 않아 파일 단위 표시를 집계에서 제외하고 gp7.mjs를 직접 재실행해 2건 모두 확인했다. 추가 탐침·교환과 잠금 자식은 중복 합산하지 않았다. git diff --check 통과.
- P6 수동 호환 승천 2,135턴·`8eb83194ee9e2b69`, 사망 692턴·`b5f96ddfe3d3e8e8`이 유지됐다. 최종판 P9 journey를 다시 실행해 양방향 각 9개 체크포인트와 다음 Wait를 제어 저장에 바이트 비교했다. 구형·손상 전체 실창 교환은 이번에 반복하지 않았다.
- commands.txt의 목적별 명령은 각각 새 빈 경로와 배치명에서 실행한다. catalog.py는 study1 고정 사본과 CSV를 대조한다. check.ps1·check.rs는 fresh/shop-0.json을 생성한 뒤 실행한다. 초기 감사 탐침의 GameClient 가져오기 누락을 감사 폴더에서만 바로잡았다. edges.mjs는 check.rs의 표본과 ctrl/quick-save.json을 사용한다. oracle.py는 기존 통과 경로 확인 후 세 지적을 검출해 코드 1을 반환했다. 수정 후에는 잘못된 선택이 없고 올바른 대상이 남는지까지 확인한다.
- 실창 화면은 `target/v04/P8/webview/gp7-audit73*`에 있다. `.antigravity/archive/20261215-eec04391f8bb-GP7-Audit73/evidence.zip`의 156개 항목을 원본과 대조했다. SHA-256은 `b32013145942c4d9ea0d3ae19a2d3a9336cb6c5d46dc8e5def58a99af7c9613e`이다.

## 11. 최종 판정

**GP-7 HOLD.** 대응표 분모와 채택 범위의 연결은 확인했다. 실제 명령 사전의 세 결함 때문에 구현 통과를 보류한다. 릴리즈 판정은 별도다.

## 12. Coder Handoff

~~~text
docs/audit/audit_report_73.md를 현행 명세·설계·GP-7 승인안 및 실제 코드와 대조하세요.
A73-IMP-01은 # Drop에서 cursed 검색이 Uncursed를 포함하는 문제, 02는 Take·Tip 동명 내용물의 공개 속성 누락, 03은 미결제 가방 음식·제물의 선결제 기준 불일치입니다.
각각 실패 회귀를 먼저 확보하고 양 UI의 선택 전 표시, 전체·반전·취소, 실제 소유·수량·턴·채무와 저장 재개를 확인하세요. 기존 단일 명령·숨은 정보 보호·GP7-01 및 A68-IMP-01 종결을 유지하세요.
GP-7 승인 범위만 시정한 뒤 결과와 검증 증거를 남기고 재감사를 요청하세요.
~~~
