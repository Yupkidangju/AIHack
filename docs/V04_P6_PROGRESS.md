# V04-P6 시스템 상호작용과 자연 진행

2026-12-13 KST · Windows x64 · main 8a7467b 위 개발판 · [행동표](V04_BEHAVIOR.md) · [공급원 대장](V04_P6_CATALOG.md) · [감사 계획](../audit_roadmap.md)

[감사 49](audit/audit_report_49.md)가 A48-IMP-01·02·03을 모두 종결해 P5를 통과했다. 작업 전 입력 82개와 감사 48·시정본·49 ZIP의 해시 및 CRC를 확인했다. 기존 감사·회귀 저장은 그대로 두고 target/v04/P6 아래에 별도 기록했다. P6는 자체 검증 후 독립 감사 대기다. 진행 필수 경로에서 수정이 필요한 막힘을 재현하지 못했다. 제품 규칙·콘텐츠 배치·저장 형식을 변경하지 않았다.

## 감사 50 후속

[감사 50](audit/audit_report_50.md)에서 승천·사망과 갈래 복구는 A50-IMP-01 Verified다. [A50-DBG-01의 상한 시드 시정](audit/audit_report_50_remediation.md) 후 [재감사 51](audit/audit_report_51.md)에서 P6를 통과했다. [공급원 대장](V04_P6_CATALOG.md)의 A50-CAT-01은 별도 미확인 항목으로 둔다. 아래는 최초 진행 검증 기록이다.

## 검증 방법

- **N** — [Classic 입력 검사](../tests/v04_p6.rs)가 새 seed 42에서 Enter → 1로 시작한다. 각 줄의 세 필드는 도착 턴, 도착 층, 입력 문자열이다. 80×24에서 Crossterm 키 이벤트를 runtime_event_to_candidate와 handle_candidate_owned에 전달했다. 입력 사이에 가상 시간 700ms와 유휴 폴링 2회를 둔다. 최초 first.log에서 폴링을 한 번만 넣어 생성 화면에서 멈췄다. P1 규칙과 [기존 검사](../tests/v04_p4.rs)에 맞춰 시험기만 고쳤다.
- **경로 작성** — [기존 투어](../tests/campaign.rs)의 길찾기와 별도 분기 탐색기에서 원시 지도·종류·이벤트를 조회했다. 이 과정은 준비 자료다. 고정된 키 재생은 새 게임부터 조작하며 숨은 상태에 따라 입력을 바꾸지 않는다. 판정용으로만 관측·개체·해시를 비교한다. 실제 사용자에 의한 맹검 탐색이나 OS 터미널 전체 재생을 뜻하지 않는다.
- **F** — 표적 위치, 지급품, 저항 등을 설정한 통제 회귀다. **A**는 Headless 정책/재생이다. 초기 생성 집계와 F·A를 N의 도달 증거에 합치지 않는다.
- **복귀** — 별도 임시 저장소를 사용했다. 본선은 102·1,022·1,405턴 및 승천 후, 사망 갈래는 종료 후 quick_save/quick_load로 공개 관측과 revision을 대조했다. 별도 갈래에서는 S로 갈림길을 저장하고 행동한 뒤 L로 돌아와 원래 상태를 대조했다. 종료 후 복원은 저장 API 검사이고 종료 화면에서 S 키 사용을 뜻하지 않는다.

## N · 본선과 갈림길

[본선](../tests/fixtures/v04_p6/win.keys)에서 Main 6층, Mines 2층, Gehennom 4층, Planes 5층을 지났다. 나머지 Sokoban 4층과 Quest 3층은 각 갈림길에서 진행했다. 합집합은 6개 분기 24층이다. 모든 보상을 한 번의 승천에 누적하지 않았다.

|경계|실행과 결과|
|---|---|
|시작·탐색|wa → eb → ec로 장비. 32턴 구덩이 발동, 101턴 s로 숨은 문 발견, 이어서 열기. 78·144·200·270턴 층 이동 후 같은 펫 ID와 진영 확인|
|Mines|Main 3 위층 계단에서 B로 200턴 진입. 267턴 XP 50·레벨 3, 270턴 Mines 2, 329턴 Main 3 복귀|
|시체와 영양|267턴에 S → 쉼표 → ff. 거대 거미 시체를 줍고 먹어 영양 633 → 696, 해당 개체 소지 종료. L 복귀|
|제단|같은 지점부터 [제단 경로](../tests/fixtures/v04_p6/gift.keys). Mines 1에서 주운 시체를 Main 3 제단에 Of로 바치고 쉼표로 획득. 398턴 Sunsword, BroadSword 기반, blessed +1. 고유품 이외의 일반 BroadSword 획득은 미확인|
|Sokoban|488턴 Main 4 아래 계단에서 [B와 밀기 경로](../tests/fixtures/v04_p6/soko.keys). 각 층의 구덩이를 바위로 메우고 686턴 4층, 752턴 반사 부적 획득, 1,008턴 Main 4 귀환. 고유품 아님을 확인|
|Quest|572턴 Main 5 아래 계단에서 [B와 귀환 경로](../tests/fixtures/v04_p6/quest.keys). 717턴 3층, 790턴 기사 고유품 획득, 1,004턴 Main 5 귀환. 두 갈래 모두 전리품이 가방에 남은 상태를 확인한 뒤 원래 저장을 읽었다|
|성장·주문|555턴 Heal 시전 이벤트. 572턴 별도 갈래에서 X2로 검 숙련 Basic 50 → Skilled 10, 복원 성공. 승천 본선은 승급을 요구하지 않았다|
|목표물|Main 6 아래로 644턴 Gehennom 1, 927턴 4층. 1,020~1,022턴 목표물 습득 → 버림 → 재습득 때 소유 플래그 참 → 거짓 → 참|
|귀환·추격|Main 4·2·1에서 1,405·1,524·1,584턴에 각각 불개미·트롤·미노타우로스 경고. 1,653턴 Planes 1에서 영양 25, 식량 사용 후 1,756턴 722. Planes 2·4의 1,756·1,969턴 마법사 추격 메시지. 각 원소 층의 포털에서 B|
|승천|2,076턴 Planes 5. 2,135턴 (60,4) 제단에서 Od. HP 64, MP 13, 영양 343, XP 180, 레벨 10, 점수 15,470. 해시 8eb83194ee9e2b69. 복귀 후 ASCENDED와 New Run 렌더링|
|사망|새 기사에서 점으로 대기. 680턴 시작 펫이 적대 진영으로 전환, 692턴 같은 ID 216의 공격으로 사망. [펫 허기·친밀도 규칙](../crates/aihack-runtime/src/systems/pets.rs)과 대조했다. 점수 214, 해시 b5f96ddfe3d3e8e8. 복귀 후 GAME OVER와 New Run 렌더링|
|감각·도구|별도 새 게임에서 Enter → m 수도승 ag로 눈가리개 장착·복원·해제, 현재 가시 칸 97 → 1 → 97. Enter → k 고고학자 ac → 점 → 복구 → ac로 등불 점화·소등, 연료 150 → 148. 어두운 방의 반경과 적외선은 별도 F 검사|

이 경로는 Mines 방문을 포함한다. Main 3에서 B 대신 아래 계단을 쓸 수 있는 분기 규칙과, Main 4·5에서 B 대신 >로 내려간 승천 기록을 구분한다. Mines 생략 승천은 별도 실행하지 않았다.

## F · 인과관계와 공급원

[신규 대조](../tests/v04_p6_catalog.rs)에서 동일한 인접 자칼과 죽음 완드를 설정하고 마법 저항만 다르게 했다. 북쪽으로 발사한 뒤 1턴과 사용량 3 → 2는 같았다. 저항 없음은 사망, 저항 있음은 생존과 반격으로 갈렸다. 각각 JSON 복원 후 관측과 생존, 사용량을 대조했다.

[행동·속도·패시브·시체](../tests/causal_content.rs), [상태·저항](../tests/stage2_p8.rs), [도구·함정](../tests/stage3_p9.rs), [종족 감각과 숙련](../tests/stage4_p10.rs), [펫과 상점](../tests/stage5_p11.rs), [마법서·방향 주문](../tests/stage6_p12.rs), [퍼즐·직업 유물·추격·제단](../tests/stage7_p13.rs) 및 감사 35·37을 재실행했다. 도감 전체의 개별 행동 성공을 의미하지 않는다.

[대장](V04_P6_CATALOG.md)에서 95종 중 표본 생성 45, 추가 초기 가중 후보 26, 변이 후보 20, 진화 3, 공급 미확인 1이다. 28종 마법서는 모두 생성 확인했다. P5 미확인 24종 중 BroadSword의 경로를 확인했다. **나머지 23종과 DemiLich의 자연 공급은 HOLD**다. 필수 진행과 별개로 남겨 두며, 배치 수·보상 확률·층 난이도에 영향을 주는 임의 공급 추가는 하지 않았다.

## A · 자동 정책의 첫 반복

현재 빌드의 [survival-v1](../apps/aihack-headless/src/lib.rs)은 seed 42 기사 1,000턴 중 이동 998회, 물약 1회, 음식 1회였다. 이동 목적지는 8개, 층 전환은 0회다. 첫 여섯 이동 후 7번째부터 (13,2)와 (13,3)을 오갔다. 남쪽과 서쪽 이동이 가능한 (13,2)에서 정책은 남쪽을 우선하고 다음 칸에서는 북쪽을 우선한다. 별도 Classic 입력 kklllll → jk → h로 (12,2)에 도달해 탈출 가능함을 확인했다. 자동 탐험 정책의 한계로 분류하고 기존 정책을 유지했다. 원실행과 replay-file은 모두 Playing, 3770b3628abf0f7e였다.

## 재현과 증거

루트에서 실행한다. 신규 7건, 기존 12개 대상 91건, 문서 14건으로 총 112건이 통과했고 실패·무시는 없다. 신규 테스트 Clippy, 전체 서식과 diff 공백 검사도 통과했다. diff 검사에서 기존 npc.rs의 LF 변환 예고가 출력됐다. 해당 파일은 P6 작업 전 해시를 유지했다. 전체 workspace, 실물 키보드, Linux, Desktop 및 배포는 범위 밖이다.

~~~powershell
$env:CARGO_TARGET_DIR = "$pwd/target/v04-p1"
cargo test --locked -p aihack --test v04_p6 --test v04_p6_catalog -- --nocapture
cargo test --locked -j 3 -p aihack --no-fail-fast --test stage7_p13 --test audit37_remediation --test causal_content --test long_run --test stage6_p12 --test stage5_p11 --test stage4_p10 --test stage3_p9 --test stage2_p8 --test audit35_remediation --test campaign_p7 --test v04_p5
cargo clippy --locked -p aihack --test v04_p6 --test v04_p6_catalog -- -D warnings
cargo test --locked -p aihack --test r8_documentation
cargo fmt --all -- --check
git diff --check
~~~

Headless는 cargo build --locked -p aihack-headless --bin aihack-headless 후 새 빈 폴더에서 실행한다. 이전 실행 폴더의 저장은 사용하지 않는다.

~~~powershell
& "$env:CARGO_TARGET_DIR/debug/aihack-headless.exe" --role knight --seed 42 --turns 1000 --policy survival-v1 --replay-out knight.jsonl --report knight-report.json
& "$env:CARGO_TARGET_DIR/debug/aihack-headless.exe" --role knight --seed 42 --turns 1000 --policy replay-file --replay-in knight.jsonl
~~~

원시 자료는 target/v04/P6, 보존본은 .antigravity/archive/20261213-8a7467b96a23-V04-P6/evidence.zip이다. reproduction.log는 신규 입력·공급원 재실행, wide.log는 기존 회귀, policy.log와 replay.log는 A 비교다. tour·side·gift 보조 코드와 로그는 경로 준비 과정이며 최종 재현은 저장소에 포함한 .keys 네 개만 사용한다.
