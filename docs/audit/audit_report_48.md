# AIHack Audit 48 · V04-P5 아이템 지식·장비·거래

2026-12-13 10:48 KST · Windows x64 · Rust/Cargo 1.94.1 · **HOLD**

130종 등록과 분류, G06 장비 표시 및 기존 저장 회귀는 확인했다. 그러나 저주받은 장착 무기의 수량과 가방의 빈칸 유무에 따라 각각 장비 제한과 지식 공개 기준이 깨진다. 두 Major를 시정하고 재감사하기 전 P6 통합을 보류한다.

|ID|심각도·상태|영향|
|---|---|---|
|A48-IMP-01|Major · Needs Fix|두 자루 이상 묶인 저주 장착 창의 투척이 승인돼 수량·턴·RNG가 변경된다.|
|A48-IMP-02|Major · Needs Fix|52칸이 찬 가방에서는 미확인 개체 상태가 상점의 구매 후보를 바꾼다.|
|A48-IMP-03|Minor · Needs Fix|미결제 묶음 습득 기록이 단가를 합계처럼 표시한다. 원장 정산은 정상이다.|

## 1. 범위와 기준

대상은 `main`의 `8a7467b96a23288612d7a552e16cad0561d5e57a` 위 미커밋 작업본이다. 시작 시 변경·미추적 파일 78개의 SHA-256을 기록했다. [제품 계약](../../spec.md) 13·27행, [캠페인](../campaign_spec.md) 7·100행 및 Stage 7.6~7.7, [ADR-0047](../../DESIGN_DECISIONS.md), [표시 설계](../../designs.md) 48행 이후, [행동표](../V04_BEHAVIOR.md)의 P5 네 경계, [감사 계획](../../audit_roadmap.md) 16행, [아이템 원장](../V04_P5_ITEMS.md), [감사 47](audit_report_47.md), [감사 표준](../../AI_AUDIT_DOC_STANDARD.md)을 대조했다.

검토 경로는 아이템 정의와 열거형, AI 계약·LLM service, runtime의 observation·session·save·items·containers·dip·projectiles·shop·npc·tools, Classic의 input·play_menu·render_panels·effects 및 관련 회귀다. N은 정상 시작 후 실제 입력, F는 엔진 검증을 거친 통제 상태다. 세 발견 모두 F이며 자연 획득 빈도 또는 P5에서 처음 생긴 결함이라는 판단은 하지 않았다.

## 2. Pass 1 · 구현 준수

### A48-IMP-01 · 저주 장착 무기 투척의 수량별 차이

**예상** · [캠페인 규칙](../campaign_spec.md) 100행은 저주가 풀리기 전 장착 무기의 교체·버리기·투척을 거절한다. 거절하면 수량, 장비, 원시 이벤트, 턴 및 RNG가 보존돼야 한다.

**재현 F** · seed 42 기사에게 Spear를 지급하고 저주와 수량을 설정한 뒤 Wield와 저장 복귀를 거쳤다. 60×24 Windows ConPTY에서 각 저장 복사본을 L로 불러와 t → f → l → S → Q → y를 실행했다. 제출 전 두 표본 모두 가방 f, ID 228, Melee 장착, Cursed 확인, 1턴·RNG 1회다.

|표본|결과|저장 후 상태|
|---|---|---|
|저주 1자루|거절|1턴·RNG 1회, 장착 유지. 직접 제출 전후 저장 동일|
|저주 2자루|승인|2턴·RNG 2회, 1자루 장착 유지. 새 ID 229가 (13,4)에 착지|
|일반 1·2자루|각각 승인|직접 제출과 저장 복원 성공|

두 자루 표본의 TUI 해시는 `85ce46da3d8d5e37`에서 `5873ab7b0ef2a821`로 바뀌었다. 저주 Drop은 양쪽 모두 거절됐다. 같은 장비를 상점에 배치한 별도 대조에서 Sell은 한 자루일 때 거절되고 두 자루일 때 한 개가 팔려 4골드가 늘었다. 판매는 장착 수량 일부의 처분 정책을 함께 정할 인접 사례로 기록한다. 수량 복제를 관측한 것은 아니다.

**원인** · [projectiles.rs](../../crates/aihack-runtime/src/systems/projectiles.rs) 286~308행에서 단품은 [remove_inventory_item과 unequip_slot](../../crates/aihack-runtime/src/systems/items.rs) 검사를 거친다. 여러 개면 새 개체를 만들고 원래 수량만 줄여 장착 저주 검사를 통과하지 않고도 투척된다. [campaign_p5](../../tests/campaign_p5.rs) 266행의 단검과 [v04_p5](../../tests/v04_p5.rs) 210·337행의 돌 분할 및 저주 장비 검사는 이 조합을 다루지 않는다.

**시정·재감사** · P5 장비 담당은 분할 전 장착·저주 제한을 확인한다. 수량 1·2, 장착·미장착, 저주·해제 상태에서 Throw와 Drop을 비교한다. Sell의 부분 처분 정책도 명시한다. 거절은 저장 전체 불변, 승인 시 합산 수량·부식·지식·장비 유지 여부를 확인한다. 근거는 `equip-audit.log`, `verified-audit.log`, `throw-verified-*.ansi`다.

### A48-IMP-02 · 가방이 가득 차면 상점 목록이 개체의 미확인 상태를 드러낸다

**예상** · 종류만 알고 있는 물약의 BUC가 미상이라면 실제 BUC만 다른 두 세션에서 구매 시도 전 공개 정보가 같아야 한다. 실제 병합 가능 여부는 엔진이 판정한다.

**재현 F** · seed 42 기사, Main 2 상점, 1,000골드. PotionCure 종류는 알려 두고 가방 f 개체의 buc_known을 false로 설정했다. 실제 값만 Uncursed와 Cursed로 나눴다. 보석으로 나머지 칸을 채운 뒤 저장·복귀하고 i와 $ 화면을 대조했다.

|사용 칸|가방 표시|일반 개체의 상점|저주 개체의 상점|
|---|---|---|---|
|51/52|동일, BUC?|[3] Buy cure potion (90g)|같은 행 존재|
|52/52|동일, BUC?|같은 행 존재|해당 행 없음|

돌을 채운 별도 표본에서도 같은 차이가 났다. 52칸에서 직접 구매 시 일반은 병합 승인, 저주는 거절·저장 불변이었다. 이 표본의 AI 후보와 F9는 같았다. 본 건의 노출 경로는 구매 전 Classic 상점이다. 미식별 종류가 그대로 전송됐거나 저주 여부를 모든 상황에서 확정할 수 있다는 뜻은 아니다.

**원인** · [shop.rs](../../crates/aihack-runtime/src/systems/shop.rs) 60~96행의 can_buy_slot은 빈칸이 없으면 실제 BUC·강화·부식 등으로 병합 대상을 찾는다. [observation.rs](../../crates/aihack-runtime/src/observation.rs) 1060~1067행이 이 결과를 Buy 후보에 바로 반영한다. [상점 메뉴](../../apps/aihack-tui/src/tui/play_menu.rs)도 이 목록을 사용한다. 종류를 숨기는 AI 필터만으로는 해결되지 않는다.

**시정·재감사** · P5 상점 담당은 공개 지식으로 제시할 구매 시도와 실제 병합 판정을 분리한다. 51·52칸, 미확인·감정 완료, 실제 병합 가능·불가능을 비교한다. 미확인 쌍에서 목록과 단축키 순서까지 같고, 불가능한 구매는 금액·턴·RNG를 보존해야 한다. 근거는 `edges-audit.log`, `shop-audit.log`, `shop-true-*.txt`다.

### A48-IMP-03 · 미결제 묶음 습득 기록의 가격 단위

Mines 1의 미결제 ScrollEnchantArmor(ID 222)를 두 장으로 설정하고 주웠다. 가방에는 `2x … (unpaid 160g Mines:1)`, M에는 `(unpaid, 80 gold)`가 표시됐다. 80×24에서 뒤의 총채무가 잘려 금액을 구별하기 어렵다. 한 장 사용 후 채무 160, 한 장 원점포 반환 후 80, 결제 후 0이며 500골드에서 420골드가 남았다. 각 단계 저장 복귀가 성공했다.

[items.rs](../../crates/aihack-runtime/src/systems/items.rs) 117행과 [bill_tag](../../apps/aihack-tui/src/tui/input.rs) 508행은 수량을 곱한다. [session.rs](../../crates/aihack-runtime/src/session.rs) 801~830행은 단가만 출력한다. P5 표시 담당은 해당 묶음의 수량·합계 또는 단가임을 명시하고 기존 채무가 있는 상태에서도 1·2개 표본을 대조한다. 근거는 `shop-audit.log`다.

## 3. Pass 2 · 회귀와 증거

- [런타임 생성 검사](../../tests/v04_p5.rs)와 TOML·문서의 항목 ID, Rust 종류명, 외형 여부, 최초 생성 여부를 대조했다. 130종 일치, 외형 84·고정 46, 13직업 × 4시드의 생성 확인 G 99·별도 공급 경로로 기록된 R 7·미확인 U 24다. R과 U의 자연 획득과 130종별 효과 전수 플레이는 확인하지 않았다.
- N · G06 기사 Enter → 1 → w → a → i → a의 60×24 ConPTY에서 목록과 상세에 장검, weapon, +0, uncursed가 표시됐다. 단순 문자열 검색의 detail=false는 이전 제목의 첫 글자 I가 유지된 차분 출력이었다. 화면을 재구성한 `terminal-final.txt`에서 Item action을 확인했다. 코더 표본과 저장 바이트가 같았다.
- F · 종류가 알려진 화염 완드의 실제 잔량 0·1을 비교했다. 미감정 쌍의 i·상세·z·E·F9, AI 요약·후보는 동일했다. 0은 실행 시 무변경 거절, 1은 승인됐다. 감정 후에는 0과 1이 구분됐다. 두 개체 지식 분리, 충전·보관·회수, 부분 지식 병합, 변신 차단, 부식 AC, 미결제 변환과 점포별 결제 회귀도 통과했다.
- **자동 검사 341건 성공, 실패·무시 0건**. 신규 11건, Classic 55건, 루트 35개 대상 275건이다. 기존 campaign_p5의 수정본을 포함해 같은 작업본에서 실행했다. 두 Clippy, fmt, diff 성공. 추가 결함 재현은 합산하지 않았다.
- 초기 투척 보조 실험은 Esc로 종료 확인이 먼저 열려 저장되지 않았다. 그 결과는 제외하고 투척 직후 S를 먼저 보낸 `verified.rs`에서 화면과 저장을 대조했다.

## 4. Pass 3 · 공개 경계와 판정

미식별 Buy의 AI·F9 제외와 식별 후 복귀는 회귀에서 확인했다. A48-IMP-02는 플레이어가 구매 전에 알아낼 수 있는 정보에 관한 결함이다. 외부 모델은 호출하지 않았다. 교차 관점 충돌이나 신규 수용 위험은 없다. **P5 HOLD**의 차단 항목은 A48-IMP-01·02다. A48-IMP-03은 같은 시정 단위에서 보완을 권한다.

전체 workspace·장기 자연 승천·Linux·Desktop·배포는 제외했다. 실물 키보드는 사용자 지정 후속 비차단이다. A44-DBG-01은 P9, A41-DBG-01은 P0 유지보수로 남긴다.

## 5. 재현 및 보존

~~~powershell
$env:CARGO_TARGET_DIR = "$pwd/target/v04-p1"
cargo test --locked -p aihack --test v04_p5 -- --nocapture --test-threads=1
cargo test --locked -p aihack-tui
cargo test --locked --no-fail-fast -p aihack --test ai_api_schema --test audit35_remediation --test audit36_remediation --test audit37_remediation --test audit38_remediation --test audit44_remediation --test campaign_p4 --test campaign_p5 --test campaign_p6 --test campaign_p7 --test combat --test inventory --test items --test llm_transport --test llm_tui_integration --test ma2_headless_regression --test ma2_ui_selection --test nethack_367_compat --test projectiles --test replay --test save_load --test save_validation --test stage1_fixes --test stage2_p8 --test stage3_p9 --test stage4_p10 --test stage5_p11 --test stage6_p12 --test stage7_p13 --test ui_debug --test ui_effect_projection --test ui_input_mapping --test ui_layout --test v04_p4 --test r8_documentation
cargo clippy --locked -p aihack-tui -p aihack-runtime -p aihack-llm -p aihack-ai-contract --all-targets -- -D warnings
cargo clippy --locked -p aihack --test v04_p5 --test campaign_p5 -- -D warnings
cargo fmt --all -- --check
git diff --check
~~~

원시 자료는 `target/v04/P5/audit48-20261213/`에 있다. ConPTY 대상 debug EXE SHA-256은 `B4E053B53E7928AE9FECA394B371937971C0D96C9E6CC5A1AAF742FD68801240`이다. 로컬 보존본 `.antigravity/archive/20261213-8a7467b96a23-V04-Audit48/evidence.zip`의 38개 항목을 해시 대조했다. ZIP SHA-256은 `8426CE122CDF48263EC28A4DF3534EBF37F886EEDEA7D814755A13BF8BB471A6`이다.

독립 폴더마다 cursed-1.json, cursed-2.json, shop-Cursed.json, shop-Uncursed.json 중 하나를 quick-save.json으로 복사하고 실행 시 해당 폴더를 --save-dir로 지정한다. L 후 장비 표본은 t → f → l, 상점 표본은 i → Esc → $로 확인한다. 자동 대조는 보존본을 새 경로에 풀고 프로젝트 루트에서 해당 check.ps1에 equip, verified, shop, edges 순으로 각각 첫 인자, audit을 둘째 인자로 준다. 로컬 rlib 이름을 확인하고 terminal.rs 재실행 시 고정 출력 경로를 복사본으로 바꾼다.

## 6. Coder Handoff

~~~text
docs/audit/audit_report_48.md를 현행 문서·코드와 대조하세요. A48-IMP-01은 저주 장착 묶음 투척, A48-IMP-02는 가방 51/52칸의 미확인 상태별 구매 후보, A48-IMP-03은 미결제 묶음 가격 표기를 회귀로 고정하세요. 원본 표본을 보존하고 수정 전후의 키 입력·상태·저장 복구 결과를 기록하세요.
~~~
