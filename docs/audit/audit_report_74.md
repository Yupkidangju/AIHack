# AIHack 감사 74 · GP-7 명령 사전 재감사 #1

2026-12-15 20:49 KST · Windows x64 · **GP-7 PASS · 릴리즈 판정 별도**

[감사 73](audit_report_73.md)의 Major 3건을 종결한다. 원래 저주 검색으로 전부 버려진 5개는 이제 그대로 남는다. 같은 자루에 든 돌은 공개 상태로 구별되고, 부분 결제 후에는 결제한 물건만 사전에서 먹거나 봉헌할 수 있다. Classic과 Desktop의 최종 저장 11쌍과 중간 정산 저장 1쌍이 일치했다.

|ID|심각도·상태|판정 근거|
|---|---|---|
|A73-IMP-01 · Re-audit #1|Major · Verified|전체 미일치 시 0턴·장비 유지. 혼합 상태에서 실제 저주 식량만 버렸다.|
|A73-IMP-02 · Re-audit #1|Major · Verified|Take·Tip의 자식과 Put의 원본 상태를 용기 상태와 구분했다. 필터 변경 뒤에도 선택한 2개만 이동했다.|
|A73-IMP-03 · Re-audit #1|Major · Verified|미결제 가방·바닥 후보와 이전 토큰을 거절했다. 분리 결제한 한 개만 소비하고 원점포 채무가 유지됐다.|
|A74-IMP-01|Minor · Needs Fix · Known Issue|일부 일반 물품 명령에서 상태 검색으로 조건에 맞는 물건을 찾지 못한다.|

## 1. 대상과 범위

- [프로젝트 규칙](../../AGENTS.md), [감사 표준](../../AI_AUDIT_DOC_STANDARD.md) §3.1·6~9·16, [명세](../../spec.md), [화면 계약](../../designs.md#L480), [ADR-0050](../../DESIGN_DECISIONS.md), [로드맵](../GAMEPLAY_REWORK_ROADMAP.md#L117), [인계서](../CODER_HANDOFF_GAMEPLAY_REWORK.md), [GP-7 승인 범위](../gameplay/GP-7.md#L7), [구현 계약](../gameplay/GP-7_implementation.md)과 [시정 결과](audit_report_73_remediation.md)를 현재 코드·저장·실행 결과와 대조했다.
- HEAD `eec04391f8bb0f8bc621acfed170a744b46eb6be` 위 변경·미추적 138개로 시작했다. 시정 매니페스트 212개, GP7-fix73 ZIP 195개 항목, 감사 73 ZIP 156개 항목이 현 파일과 일치했다. 실행 파일 SHA-256 앞 16자리는 Classic `afe12bfad94acdd5`, Desktop `db1732c89b426202`, Headless `a0842288745a5746`이다.
- 별도 폴더에 원래 실패 표본을 복사하고 새 슬롯과 WebView2 프로필을 사용했다. 시정자의 재현 절차와 별도로 감사 73의 원래 Rust 탐침, 추가 Classic 프레임 및 Desktop 실창 조작으로 확인했다. 제품 소스·테스트·설정·구현 문서와 과거 감사 원문은 변경하지 않았다.

## 2. 제외 범위

원작 분모와 41개 채택 행의 연결은 감사 73 결과를 유지한다. 미채택 명령, 전 조합·직업·포트, 전체 워크스페이스·전체 E2E, 전체 P9 실창 교환, 외부 AI, 게시·배포는 이번 범위 밖이다. 물리 키보드·IME는 사용자 결정대로 미실시·비차단이다.

## 3. Pass 1 · 원래 지적별 재감사

### A73-IMP-01 · 상태 검색과 일괄 선택

[공통 행](../../crates/aihack-runtime/src/adapter/field.rs#L54)의 공개 상태를 [Classic](../../apps/aihack-tui/src/tui/directory.rs#L41)과 [Desktop](../../apps/aihack-desktop/src/Directory.tsx#L58)이 대소문자 무관 완전 일치로 비교한다. 다른 검색어는 부분 일치이며 여러 단어는 모두 충족해야 한다.

- **원본** · 시드 42 기사, 가방 a~e 모두 Uncursed, a·b·c 장착. 이전 # Drop → cursed → 전체 → 확정은 가방 0개·5턴이었다. 같은 입력에서 이번에는 0행이고 확정되지 않았다. Esc 후 양 UI 모두 가방 5개·장착 3개·턴 0·RNG 추출 0이다. 원본과 저장 SHA-256이 동일하다(`ae9fdff96e8e2870`).
- **혼합 F** · 대소문자 혼합과 food 조건, 역순·전체·반전·재반전 후 d 식량만 (8,4)에 놓였다. 상태가 미확인인 방패는 내부 값이 Cursed여도 검색에 섞이지 않았다. Blessed 물약을 선택하고 취소하면 정규화된 원본과 저장 전체가 일치했다.
- **근거** · classic.log, web1.log, verify.log의 drop·mixed·cancel. 잘못된 일괄 실행은 재현되지 않았다.

### A73-IMP-02 · 동명 내용물과 용기 상태

[공개 속성](../../crates/aihack-runtime/src/adapter/field.rs#L389)과 [Take·Tip·Put 구성](../../crates/aihack-runtime/src/adapter/field.rs#L769)이 물건과 용기의 공개 상태를 분리한다. [감사 73 전용 검사](../../tests/gp7/audit73.rs#L185)에서 비공개 BUC·보정·잔량만 변경한 사본은 직렬화된 사전이 동일했다.

|표본|실제 소유·수량·결과|턴 / RNG|
|---|---|---|
|원래 bags에서 Take|Blessed 돌만 f로 이동하고 Cursed 돌은 부모 안에 유지. 감사 73의 두 번째 대상 대조 저장과 일치|1 / 1|
|같은 bags에서 Tip|Cursed 돌만 바닥으로 이동하고 Blessed 돌은 부모 안에 유지|1 / 1|
|순서 반전·Blessed 자루|Cursed 3개 중 2개만 f로 이동. 자루에는 Cursed 1개와 Blessed 3개 유지|1 / 1|
|같은 자루에 Put|목적지의 Blessed로 원본이 검색되지 않았다. Uncursed 식량 d만 수납|1 / 1|

추가 실창 검사에서 Cursed 2개를 선택하고 필터를 Blessed로 바꿔 선택을 숨긴 뒤 역정렬·확정했다. 실제 획득 대상은 원래 Cursed 2개였고 Classic 부분 회수 저장과 전체 바이트가 일치했다. 별도 미일치 조건에서는 확정이 비활성화되고 Esc 전후 게임 상태가 같았다. 60×24 Classic 프레임에서 선택 행과 이어지는 용기 설명도 확인했다. 근거는 extra.log, adjacent.log, take_cursed.txt, put_uncursed.txt, verify.log다.

### A73-IMP-03 · 선결제 및 원점포 보존

[사전 전용 판정](../../crates/aihack-runtime/src/adapter/field.rs#L429)을 [가방 후보](../../crates/aihack-runtime/src/adapter/field.rs#L629)와 [실행 직전](../../crates/aihack-runtime/src/adapter/field.rs#L960)에 확인했다. 바닥 직접 처리의 [Manage](../../crates/aihack-runtime/src/session/manage.rs#L39) 검사도 유지됐다.

- **원래 F** · Mines 1에서 미결제 g 식량과 결제된 d 식량을 보유한다. # Eat 및 Main 3 제단 사본의 # Offer 모두 g를 제외했다. 취소 뒤 가방 7행, 2턴·RNG 4, 채무 125g·금화 500g이 유지됐다. 이전의 g 소멸·3턴 진행이 사라졌다.
- **부분 정산 F** · g 두 개 중 한 개만 45g에 결제했다. 금화 500→455, 채무 170→125, g 외상 1개와 h 결제 1개가 별도로 남았다. 중간 저장은 3턴·RNG 6이다. h를 먹으면 4턴·RNG 8, 같은 정산 사본을 제단으로 옮겨 h를 봉헌하면 4턴·RNG 6이다. 두 결과 모두 d 2개와 미결제 g 한 개, 원점포 Mines 1의 채무 125g이 유지됐다.
- **호환** · [선결제 회귀](../../tests/gp7/audit73.rs#L109)에서 기존 단일 명령의 소비와 잔여 채무 의미를 보존했다. 미결제 바닥과 이전에 발급한 유료 대상 토큰도 대조했다. 근거는 rust.log, extra.log, web1.log, web2.log, verify.log의 eat·offer·settle·paid다.

### A74-IMP-01 · 일반 명령의 상태 검색 누락

**Minor · Needs Fix · Known Issue · Coder · IMP-001**

- **기대** · 상태 단어는 사전에서 조작 대상의 공개 상태와 일치해야 한다. 같은 e 물약은 Drop과 Quaff에서 모두 Blessed로 찾을 수 있어야 한다.
- **재현** · cases/mix.json을 불러 # → Drop → Blessed, Esc 후 # → Quaff → Blessed를 비교한다. 무기 a로 Wield → Uncursed, 방패 c로 Wear → BUC?도 비교한다.
- **실제** · 640×480 Desktop 실창과 80×24 Classic 프레임에서 Drop은 e 한 행, Quaff는 검색 전 e 한 행에서 검색 뒤 0행이다. Wield와 Wear도 해당 상태로 찾을 수 없다. Classic에서 Uncursed 장검의 Throw도 같은 현상이다.
- **원인** · [기존 행동을 가져오는 분기](../../crates/aihack-runtime/src/adapter/field.rs#L640)가 [Page::add](../../crates/aihack-runtime/src/adapter/field.rs#L51)로 등록해 물건이 있어도 Row.buc가 없다. 두 화면은 상태 단어를 별도 필드와 비교하므로 결과가 사라진다.
- **등급** · 필터를 지우면 원래 행동을 선택할 수 있고, 확인한 경로에서 다른 물건의 자동 선택·실행이나 상태 변화는 없었다. 잘못된 전체 선택이 발생한 감사 73과 구별해 비차단으로 추적한다.
- **후속과 재검증** · 다음 사전 정비에서 대상이 명확한 일반 물품 명령도 기존 공개 ItemFacts를 연결한다. 여러 물건이 관련되면 기준 대상을 먼저 명시한다. 미확인·미해당을 구분하고 필터 제거·취소·원래 명령 동작을 확인한다. subjects.rs, subject.log, adjacent.mjs, adjacent.log 및 Drop.png·Quaff.png가 근거다.

## 4. Pass 2 · 실행 및 재개

- 실제 80×24 ConPTY와 640×480 WebView2에서 11개 최종 저장과 중간 정산 1개가 각각 일치했다. 다시 불러 저장한 결과, 장비 슬롯, 소유 관계, 자식 수량, 채무·금화, 턴·RNG를 함께 대조했다.
- 감사 73의 check.rs를 다시 연결했다. 독 피해 발생 시 두 행 중 한 행만 처리됐다. 오래된 토큰, 혼합 작업, 중복 및 두 번째 수량 초과는 실행 전 거절됐다. 문자 변경과 분리는 무턴이었다.
- GP7-01은 Classic 실제 Ctrl+P·Ctrl+L 후 저장과 원본이 동일했다. A68-IMP-01은 38·39개 경계와 숨은 내용 대조 회귀가 통과했다. 기존 종결과 GP-1~6의 통과 판정을 유지한다.

## 5. Pass 3 · 공개 정보 및 선택 경계

시정본은 공개 ItemFacts에 근거하며 용기 상태를 자식의 상태로 재사용하지 않는다. 확인한 미감정 대조·토큰·선결제 경로에서 추가 비공개 정보 노출이나 이전 토큰을 통한 실행은 관측되지 않았다. A74-IMP-01의 시정에도 표시 문구 파싱이나 내부 값의 직접 참조를 사용하지 않는다.

## 6. 교차 판단

사전의 선결제 정책과 기존 단일 Eat·Offer의 호환 정책은 별도로 동작했다. 원래 세 결함을 수정하면서 기존 저장이나 명령 의미를 바꾼 근거는 없었다.

## 7. PASS 이전 조치

미결 Critical·Major 0건. A74-IMP-01은 §3의 Known Issue로 추적한다.

## 8. 수용 위험과 한계

새 Accepted Risk는 없다. [A70-IMP-01](audit_report_70.md)의 좁은 화면 부분 잘림은 별도 비차단 후속으로 유지한다. 단계 통과를 전체 릴리즈 승인으로 확대하지 않는다.

## 9. 명세 확인

이번 세 시정의 판정을 보류할 명세 공백은 없다. 미채택 기능과 향후 버전·배포 범위는 별도 결정이다.

## 10. 검증 기록과 증거

- 신규 결과는 `target/v04/gameplay/GP-7/audit74/`에 있다. Rust 루트 14개 대상 177건(감사 73 전용 8건 포함), Classic·Headless 69건, Desktop 기존 GP-7 테스트 3건이 통과했다. 잠금 검사 자식과 별도 양 UI 재현은 중복 합산하지 않았다. git diff --check 통과. 기존 줄바꿈 예고가 있었다.
- commands.txt는 루트에서 각각 실행한 명령 기록이다. [시정 문서](audit_report_73_remediation.md#L71)의 준비 순서대로 prepare.py로 감사 73 입력 사본을 구성하고 AIHACK_A73_DIR에 새 cases 절대 경로를 지정했다. 같은 깊이의 새 폴더·배치명·격리 슬롯을 사용한다.
- repeat.py, cancel.py, follow.py, plus.py 및 web.mjs, plus.mjs의 결과를 verify.py로 대조했다. 별도 subjects.ps1·adjacent.mjs로 일반 행동을 대조했다. oracle.py는 이전 세 건의 긍정 조건을 모두 통과한 후 A74-IMP-01을 검출해 코드 1로 끝났다. 해당 결과를 전체 테스트 통과로 합산하지 않았다.
- 화면은 `target/v04/P8/webview/gp7-audit74*`에 있다. 로컬 보존본 `.antigravity/archive/20261215-eec04391f8bb-GP7-Audit74/evidence.zip`의 192개 항목을 원본과 대조했다. SHA-256은 `5542c910337d8807c57e4eeb2e4068c25de9549334b3b461dbbbe0f6623a88d3`다.

## 11. 최종 판정

**GP-7 PASS.** A73-IMP-01·02·03을 종결한다. GP-1~7의 승인된 재작업 범위가 단계별 감사를 통과했다. 릴리즈 판정은 별도 지시까지 보류한다.

## 12. Coder Handoff

~~~text
docs/audit/audit_report_74.md를 현행 계약 및 실제 코드와 대조하고 GP-7 PASS와 감사 73 세 건 종결을 로드맵에 반영하세요.
A74-IMP-01은 일반 물품 명령의 상태 검색 누락입니다. 다음 사전 정비 시 cases/mix.json으로 Quaff·Wield·Wear·Throw와 Drop을 대조하고 대상의 공개 상태만 연결하세요.
A70-IMP-01과 함께 비차단 후속으로 추적하고 GP7-01·A68-IMP-01 및 선결제·저장 호환 기준을 유지하세요. 릴리즈·배포 및 미채택 기능 구현은 별도 결정까지 보류하세요.
~~~
