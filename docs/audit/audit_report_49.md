# AIHack Audit 49 · V04-P5 재감사

2026-12-13 12:30 KST · Windows x64 · Rust/Cargo 1.94.1 · **P5 PASS · P6 통합 진입 가능**

[감사 48](audit_report_48.md)의 두 Major와 한 Minor를 종결한다. 원본 표본과 인접 조건에서 신규 차단 결함을 발견하지 않았다. 이 판정은 P5 범위에 한정한다.

|기존 ID · Re-audit #1|판정|독립 대조 결과|
|---|---|---|
|A48-IMP-01 · Major|Verified · 종결|저주 장착품 1·2자루 모두 투척·버리기·판매 거절. 저주 해제 후 정상 분할|
|A48-IMP-02 · Major|Verified · 종결|미확인 상태만 다른 표본의 구매 후보와 순서 일치. 실제 병합 가능 여부는 제출 시 판정|
|A48-IMP-03 · Minor|Verified · 종결|습득 수량·합계·점포 채무가 구분되고 다른 점포 채무와 저장 복구 결과가 일치|

## 1. 범위와 기준

`main`의 `8a7467b96a23288612d7a552e16cad0561d5e57a` 위 미커밋 작업본이다. 감사 시작 시 변경·미추적 82개 파일을 해시로 고정했다. [감사 표준](../../AI_AUDIT_DOC_STANDARD.md) §16, [제품 계약](../../spec.md) 27행, [설계](../../designs.md) 50행, [ADR-0047](../../DESIGN_DECISIONS.md), [시정 기록](audit_report_48_remediation.md), [회귀 코드](../../tests/v04_p4/audit48.rs)와 실제 소비 경로를 대조했다.

감사 48 보존 ZIP의 SHA-256과 네 저장 파일의 원시 자료 일치를 확인했다. 별도 실행 경로로 추출한 후 각 표본의 revision과 생성 절차에 따른 저장 JSON을 대조했다. 모두 seed 42 기사의 위치·물건을 통제한 F 표본이다. 실제 ConPTY 입력은 이 표본을 불러온 뒤의 동작을 검증한다.

## 2. Pass 1 · 구현 준수

### A48-IMP-01 · 수량과 저주 제한

[items.rs](../../crates/aihack-runtime/src/systems/items.rs) 1398행 이후의 check_detachable을 장착 해제, [투척 분할](../../crates/aihack-runtime/src/systems/projectiles.rs) 286~288행과 [판매](../../crates/aihack-runtime/src/systems/shop.rs) 208행에서 공유한다.

- 60×24 Windows ConPTY에서 cursed-1·2 각각 L → t → f → l → S → Q → y를 실행했다. 두 경우 모두 거절 안내가 나왔고 투척 이벤트가 없었다. ID 228과 Melee, 최초 수량, 1턴, RNG 1회가 유지됐고 다시 쓴 저장 파일도 각각 원본과 바이트 단위로 일치했다.
- 두 자루 표본의 해시는 이전 감사에서 `85ce46da3d8d5e37` → `5873ab7b0ef2a821`로 변경됐다. 현재는 `85ce46da3d8d5e37`을 유지한다. df와 상점의 $ → > → f도 1·2자루 모두 무변경 거절됐다.
- 상태를 직접 해제한 회귀 외에 저주 해제 두루마리를 실제로 읽고 저장·복귀했다. 투척 후 3턴, 한 자루가 원래 ID로 장착된 채 남았다. 일반 장착과 저주 미장착 상태에서 분할·수량·부식·지식 및 판매액 대조도 통과했다.

### A48-IMP-02 · 구매 전 지식과 실행 결과

[관측 생성](../../crates/aihack-runtime/src/observation.rs) 1070~1077행은 [shop.rs](../../crates/aihack-runtime/src/systems/shop.rs) 61~103행의 can_attempt_buy로 공개 후보를 정한다. 실제 호환성은 구매 시 find_buy_stack에서 판정한다.

- 51·52칸에서 미확인 일반·저주 물약 쌍의 가방, 상점, 명령 순서와 AI 후보가 같았다. 52칸에서는 60열과 80열 모두 크기별로 두 상점 화면의 SHA-256이 일치했다. 감정 완료된 52칸 저주 물약에는 구매 행이 나타나지 않았다.
- 보존 상점 표본은 80×24 ConPTY에서 L → $ → 3 → S → Q → y로 대조했다. 양쪽 모두 구매 전 3번 행이 있었다. 일반은 910골드·수량 2·1턴·RNG 1회, 저주는 1,000골드·수량 1·0턴·RNG 0회였다. 각각 직접 제출한 세션의 관측과 저장 JSON이 일치했다. 저주 표본의 저장은 입력 전과 바이트도 같았다.
- 강화값만 0과 +1로 바꾼 추가 표본에서도 미확인일 때는 두 행이 같고, 확인 후에는 병합 불가 행이 제외됐다. 수량 99에서는 두 값 모두 구매 후보가 없고 직접 제출도 저장 불변으로 거절됐다.

### A48-IMP-03 · 묶음 가격과 점포별 정산

[npc.rs](../../crates/aihack-runtime/src/systems/npc.rs) 100행 이후의 unpaid_stack_price를 습득 청구·반환과 [세션 기록](../../crates/aihack-runtime/src/session.rs) 800~832행에서 공유한다. 1장 80g·2장 160g과 기존 빚 0g·30g의 네 조합을 확인했다. 두 장 중 한 장을 읽어도 채무는 유지되고 남은 한 장 반환으로 80g만 차감됐다.

다른 점포의 채무 25g을 추가한 대조에서는 60×24 M 첫 행에 `Pickup (unpaid 2x = 160g) Shop debt 190g (total 215g)`가 보였다. 각 단계에서 저장·복귀 후 관측과 해시를 비교했다.

|단계|Mines 1 채무|총채무|보유 금화|
|---|---:|---:|---:|
|두 장 습득|190|215|500|
|한 장 사용|190|215|500|
|한 장 원점포 반환|110|135|500|
|원점포 결제|0|25|390|

## 3. Pass 2·3 · 회귀와 제한

**고유 자동 검사 167건 성공, 실패·무시 0건**이다. 루트 11개 대상 112건과 TUI 55건을 실행했다. 원본 지정 5건은 루트와 중복돼 별도 합산하지 않았다. 두 Clippy, fmt, diff 검사도 통과했다. Git은 npc.rs에 다음 체크아웃 시 줄바꿈 변환 경고를 냈다.

최초 추가 실험은 마지막 문구 변경 전의 캐시를 연결해 60열에서 누적 채무가 잘렸다(`neighbor-audit.log`). 소스 시각과 연결 라이브러리를 확인하고 이번 TUI 검사에서 재빌드된 라이브러리로 같은 실험을 실행해 개선을 확인했다(`neighbor-current.log`, `multi-60.txt`). ConPTY에는 시정 기록과 해시가 같은 기본 개발 EXE를 사용했다. 상점 거절 문구는 차분 전송돼 단순 문자열 검색이 실패했으나 커서 위치를 반영한 화면에는 `Action rejected. No turn spent.`가 확인됐다.

미확인 속성에 따른 구매 전 화면 노출이 재현되지 않았고 거절된 처분·구매에서 수량, 금액, RNG 변경도 없었다. 외부 모델 호출, 전체 workspace, 장기 자연 진행, Linux, Desktop 및 배포는 제외했다. 실물 키보드는 사용자 지정 비차단 후속이다. A44-DBG-01은 P9, A41-DBG-01은 P0 유지보수에 남긴다.

## 4. 증거와 재현

원시 자료는 `target/v04/P5/audit49-20261213/`에 있다. ConPTY 대상 `target/debug/aihack.exe`의 SHA-256은 `8F999FAC49715AFC9658CE17ECB987CA0E63DC76AFD143351F28C3848F7B0405`다. 로컬 보존본 `.antigravity/archive/20261213-8a7467b96a23-V04-Audit49/evidence.zip`의 37개 항목을 해시 대조했다. ZIP SHA-256은 `2F9E1F75A60B900A6723899D4EB30F194824CD6AD596427CD528215E25656C9A`다.

재현 시 새 폴더에 감사 49 보존본을 풀고 감사 48의 네 JSON을 복사한다. 각 JSON의 확장자를 뺀 이름으로 하위 폴더를 만들고, 예를 들어 `cursed-2.json`은 `cursed-2/quick-save.json`으로도 복사한다. [시정 기록](audit_report_48_remediation.md)의 테스트 명령에서 AIHACK_A48_SAMPLES를 새 폴더로 지정한다. 이어서 같은 CARGO_TARGET_DIR에서 아래 명령을 실행한다.

~~~powershell
cargo test --locked -p aihack-tui
cargo clippy --locked -p aihack-tui -p aihack-runtime --all-targets -- -D warnings
cargo clippy --locked -p aihack --test v04_p4 -- -D warnings
cargo fmt --all -- --check
git diff --check
~~~

프로젝트 루트에서 새 폴더의 current.ps1에 neighbor, shop, equip, throw, shoppty를 각각 전달한다. 스크립트는 해당 빌드의 로컬 rlib 이름에 의존한다. 이전 캐시의 run.ps1은 최초 차이를 보존하기 위한 기록이다.

## 5. Coder Handoff

~~~text
docs/audit/audit_report_49.md를 현행 계약·코드와 대조하세요. A48-IMP-01·02·03 종결과 P5 PASS를 구현 로드맵 및 현황에 반영하세요. P6 진입이 가능하며 기존 감사 기록과 저장 표본은 보존하세요.
~~~
