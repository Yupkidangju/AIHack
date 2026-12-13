# 감사 48 시정 기록 · V04-P5

2026-12-13 KST · Windows x64 · main 8a7467b 위 미커밋 작업본 · [원본](audit_report_48.md) · [설계](../../DESIGN_DECISIONS.md) · [원장](../V04_P5_ITEMS.md) · [회귀](../../tests/v04_p4/audit48.rs)

세 건을 시정했다. 독립 재감사 전 P5 HOLD, P6 미착수. 모두 seed 42 기사 F 표본이다. 정상 플레이 발생 빈도와 실물 키보드는 판정하지 않았다.

## 수정 전과 후

1. **A48-IMP-01** — 수량이 2 이상이면 투척·판매가 장착 해제를 거치지 않았다. items의 저주 확인을 장착 해제와 부분 처분에 공유한다. 장착 중인 저주 묶음은 일부 판매도 거절한다. 원본 cursed-1·2에서 L → t → f → l → S → Q → y를 ConPTY 60×24로 비교했다. 수정 전 두 자루일 때 85ce46da3d8d5e37 → 5873ab7b0ef2a821, 턴과 RNG 호출 수가 각각 1 → 2, 착지 ID 229였다. 수정 후 한 자루와 두 자루 모두 저장 불변, ID 228과 Melee 유지, 턴 1과 RNG 1, 투척 이벤트 없음. df와 Main 2의 $ → > → f도 거절했다. 판매는 수정 전 1,000 → 1,004골드였다. 일반 장착과 저주 미장착 대조는 투척·버리기·판매 승인, 분할 시 부식 1·지식 유지, 판매 한 개당 4골드, 장착 상태에서는 남은 한 자루만 장착을 유지했다.
2. **A48-IMP-02** — 51칸에서는 두 미상 표본에 모두 구매 행이 있었고, 52칸에서는 저주 표본에서만 사라졌다. 기존 find_buy_stack은 실행에만 쓰고 후보는 관측의 수량·미결제·고유품·부식과 알려진 BUC·강화를 이용한다. 51·52칸에서 미상 쌍의 i·$ 전체 화면, 순서와 키, 명령·AI 후보가 일치했다. 51칸은 일반 병합과 저주 별도 칸 모두 910골드다. 52칸은 미상 양쪽에 [3] Buy cure potion (90g)이 보인다. $3으로 일반은 수량 2, 910골드, 턴·RNG 각 1이다. 저주는 수량 1, 1,000골드, 턴·RNG 각 0으로 저장 불변이다. 감정 완료된 52칸 저주 표본에서는 불가능한 행이 숨겨진다.
3. **A48-IMP-03** — 감사 shop.rs와 같이 Mines 1, ID 222를 배치했다. 기존 M은 두 장의 단가 80만 표시하고 누적액이 잘렸다. npc의 수량·합계 계산을 청구·반환·기록에서 공유했다. 80×24에서 한 장 80g, 두 장 160g이며 기존 빚 30g이면 각각 Shop debt 110g, 190g까지 보인다. 두 장은 쉼표 → rf → df → $P로 채무 160 → 160 → 80 → 0, 잔액 420, 턴 1~4, RNG 2·4·6·8이다. 기존 빚이 있으면 190 → 190 → 110 → 0, 잔액 390이다. 한 장은 사용 후 반환 없이 결제했다.

## 검증 및 보존

- 작업 시작 시 감사 입력 78개의 SHA-256 일치, 원본 ZIP 38개 CRC 정상. 원본 저장 4개와 보조 코드의 ZIP 일치를 확인하고 복사본으로 실행했다. 감사 원본과 시정 증거는 각각 .antigravity/archive/20261213-8a7467b96a23-V04-Audit48 및 같은 이름 뒤에 -fix가 붙은 디렉터리에 둔다.
- target/v04/P5/fix48의 red.log에서 세 보고 결함을 재현했다. 판매 최초 입력은 페이지 이동 누락으로 무효여서 red-sale.log로 분리했다. verified-red.log와 verified-green.log는 실제 투척의 전후 비교다. post.log 이후 누적액 잘림도 개선했다. green.log는 복사본과 생성 표본의 직렬화 일치 및 5건 통과를 기록한다. 키 입력을 직접 제출과 대조하고 각 단계에서 별도 폴더에 저장해 턴·RNG와 전체 JSON, L 복귀 후 관측·revision 및 다음 대기 결과를 대조했다.
- 최종 Classic 디버그 EXE SHA-256은 8F999FAC49715AFC9658CE17ECB987CA0E63DC76AFD143351F28C3848F7B0405다. ConPTY에서 52칸의 L → i → Esc → $ → 3과 습득 → M, 장착 투척도 실행했다. pty-final.log 및 pty-compare.log의 초기 상점 바이트 비교는 i 유무가 달랐다. L → S는 원본과 같고, i는 미기록 층의 explored·remembered를 초기화한다. 동일하게 i → Esc까지 거친 대조군과 비교한 matched-final.log를 사용한다. 단순 ANSI 부분 검색보다 저장 결과와 렌더링 전체 행을 우선한다.
- regression.log는 감사 파일 환경 변수 없이 11개 대상 112건 성공, 실패·무시 0건이다. 위 5건을 포함한다. runtime·TUI 전체 타깃과 v04_p4 Clippy 경고 오류화, 서식, diff 공백 검사 및 Classic 빌드 성공. 전체 워크스페이스와 Desktop은 범위 밖이다.

~~~powershell
$env:CARGO_TARGET_DIR = "$pwd/target/v04-p1"
$env:AIHACK_A48_SAMPLES = "$pwd/target/v04/P5/fix48"
cargo test --locked -p aihack --test v04_p4 audit48 -- --nocapture --test-threads=1
Remove-Item Env:AIHACK_A48_SAMPLES
cargo test --locked -j 3 --no-fail-fast -p aihack --test audit37_remediation --test campaign_p5 --test campaign_p6 --test stage1_fixes --test v04_p4 --test v04_p5 --test save_load --test save_validation --test projectiles --test items --test r8_documentation
~~~
