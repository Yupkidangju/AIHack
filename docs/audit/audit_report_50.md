# AIHack Audit 50 · V04-P6 진행과 도달성

2026-12-13 13:26 KST · Windows x64 · Rust/Cargo 1.94.1 · **P6 HOLD**

seed 42의 승천과 사망, 분기 합산 24층, 저장 복귀를 확인했다. 별도 검사에서 유효한 상한 근처 시드가 마법서 배치 계산 중 오버플로를 일으켰다. Classic과 Headless 모두 새 캠페인을 시작하지 못했다. 이 Major를 시정하고 재감사하기 전 P7 통합을 보류한다.

|ID|판정|범위|
|---|---|---|
|A50-DBG-01|Major · Needs Fix|13직업별 시드 경계에서 공통 캠페인 생성 중 panic|
|A50-IMP-01|Verified|고정 키 승천·사망과 분기별 보상 및 귀환|
|A50-CAT-01|별도 HOLD 유지|아이템 23종과 DemiLich의 캠페인 자연 공급 미확인|

## 1. 대상과 증거 해석

`main`의 `8a7467b96a23288612d7a552e16cad0561d5e57a` 위 미커밋 파일 91개를 해시로 고정했다. [감사 49](audit_report_49.md) 시작 목록과 비교하면 P6 작업은 문서·검증 코드와 4개 입력 파일에 집중됐다. 이번 panic은 기존 생성기에서 발견했다. P6에서 새로 도입한 회귀로 단정하지 않는다.

[제품 계약](../../spec.md) 15~17행, [실행 계획](../../IMPLEMENTATION_ROADMAP.md) 13행, [감사 계획](../../audit_roadmap.md) 17행, [행동표](../V04_BEHAVIOR.md) P6, [진행 기록](../V04_P6_PROGRESS.md), [공급원 대장](../V04_P6_CATALOG.md), [감사 표준](../../AI_AUDIT_DOC_STANDARD.md)을 기준으로 삼았다.

N은 새 게임에서 고정 키만 전달한 Classic dispatcher·처리기 실행이다. 경로 작성에 내부 지도·상태를 참고했으며 재생 중에는 비공개 정보를 보고 다음 키를 선택하지 않았다. F는 위치·속성 등을 통제한 실험, A는 자동 정책이다. 전체 승천은 가상 시간의 키 이벤트로 확인했다. 실제 OS 터미널 검사는 아래 시작 경계에 한정한다.

## 2. Pass 1 · 진행 경로와 공급원

### A50-IMP-01 · N 재생 결과

[기존 경로 검사](../../tests/v04_p6.rs)와 별도 `paths.rs`를 실행했다. 별도 검사에서는 본선을 중간에 로드하지 않고 진행했다. 267·488·572턴에 S로 저장한 뒤 새 TuiApp에서 L로 각 갈래를 시작해 원래 관측과 revision이 같은지 확인했다. 입력 간격은 650ms와 idle 2회다. 세 갈래의 보상을 한 번의 승천에 누적하지 않았다.

|경계|독립 확인|
|---|---|
|첫 탐색과 성장|32턴 구덩이 피해 3, 101턴 Search로 닫힌 문 발견, 267턴 XP 50·레벨 3. 시체 섭취 갈래 영양 633 → 696, 검 숙련 승급과 복구 성공|
|제단 보상|397턴 시체 ID 230 봉헌 후 398턴 Sunsword 획득. 기반 종류 BroadSword, 일반품은 미확인|
|Sokoban|523·589·654·719턴에 각 층에서 통로 하나를 여는 구덩이 메움 확인. 752턴 일반 반사 부적 ID 116, 1,008턴 Main 4 귀환|
|Quest|790턴 기사 고유품 magic_mirror_of_merlin ID 135 획득, 1,004턴 Main 5 귀환|
|본선|555턴 Heal로 HP 19 회복. 1,020~1,022턴 목표물 ID 176 획득·버림·재획득. 추격 경고와 원소계 포털을 거쳐 2,076턴 Planes 5 도착|
|승천과 대조군|2,134턴 제단에서 S. 새 앱 L → O → Esc로 취소하면 Playing과 revision 유지. 양쪽에서 Od 실행 후 관측과 revision 일치. 2,135턴 승천, 점수 15,470, 해시 `8eb83194ee9e2b69`|
|사망|별도 새 기사 대기 경로. 680턴 펫 적대화, 692턴 같은 ID 216의 공격으로 사망. 점수 214, 해시 `b5f96ddfe3d3e8e8`. 복구 후 GAME OVER 확인|

본선·분기 합집합은 6개 분기 24층이다. 본선은 Mines를 방문했고 Sokoban과 Quest는 갈림길에서 따로 실행했다. Mines 생략 승천과 모든 직업의 승천은 확인하지 않았다. 공개 입력 시험에서 승천·사망을 막는 정지는 없었다.

### A50-CAT-01 · 공급원과 F 대조

[생성 검사](../../tests/v04_p6_catalog.rs)의 13직업 × 4시드 출력과 TOML 및 대장을 `catalog.py`로 대조했다. 몬스터 95종의 ID·분류·AI·속도·패시브, 주문 28종의 학파·MP·방향·선천 직업·공통 13층 마법서 출처에 불일치가 없었다. 몬스터는 초기 생성 45, 가중 후보 26, 6층 후보 20, 진화 3, 미확인 1이다. [완드 처리](../../crates/aihack-runtime/src/systems/projectiles.rs) 793·851행은 변이와 생성 모두 지역 깊이의 가중 후보를 조회한다. 후보라는 사실로 종별 자연 출현을 보증하지 않는다.

아이템 130종 중 초기 생성 99종이다. P5 미확인 24종에서 BroadSword의 고유품 경로만 추가 입증됐다. 나머지 23종과 깊이 8~20의 DemiLich는 [대장의 별도 HOLD](../V04_P6_CATALOG.md)를 유지한다. 미확인과 도달 불가능을 구분한다. 이들을 새로 배치하거나 난이도를 바꾸는 결정은 감사 범위에 포함하지 않았다.

F에서 인접 자칼의 마법 저항만 바꾸자 죽음 완드 3 → 2, 1턴은 동일하고 사망과 생존이 갈렸다. 대상의 상태·잔량·관측은 JSON 복원 후에도 일치했다. 기존 소코반 도보 차단·굴착 금지·보상 및 13직업 유물 회귀도 통과했다.

## 3. Pass 2 · 실행 안정성과 회귀

### A50-DBG-01 · 시드 상한에서 캠페인 생성 중 정수 오버플로

**기대** · [Classic](../../apps/aihack-tui/src/main.rs)과 [Headless](../../apps/aihack-headless/src/main.rs)는 u64 시드를 받는다. 허용한 시드로 새 게임을 시작하면 같은 입력에서 결정론적으로 초기화돼야 한다.

**실제** · 아래는 Windows debug 실행 결과다. Classic은 80×24 ConPTY에서 타이틀 Enter → 1을 전송했다. Headless는 기사로 1턴을 요청했다.

|기사 시드|Classic|Headless|
|---|---|---|
|18446744073709551590|COMMANDS 진입, Q → y 정상 종료 0|1턴 성공 0|
|18446744073709551591|생성 화면 후 COMMANDS 도달 전 종료 101|초기화 중 종료 101|
|18446744073709551615|별도 실행하지 않음|초기화 중 종료 101|

실패는 [bootstrap.rs](../../crates/aihack-runtime/src/bootstrap.rs) 1243행의 `attempt to add with overflow`다. [분기별 슬롯](../../crates/aihack-runtime/src/bootstrap.rs) 117~135행은 0~12다. 1241행에서 직업별 오프셋을 wrapping_add로 합치지만 1242~1244행은 나머지 연산 전에 일반 덧셈으로 최대 25를 더한다. 64비트에서 직업 순번 i를 0부터 셌을 때 `u64::MAX - 24 - 5*i`와 그 직전 값을 대조했다. 13직업 모두 직전 값은 Playing, 경계값은 panic이었다. `seedcase.rs`는 각 panic을 잡아 다음 직업을 점검한다. 실행 파일 두 개의 종료 코드는 별도 측정했다.

**영향과 시정** · 발생 범위는 상한 부근으로 좁지만 두 제품의 정상 CLI 입력으로 첫 턴 전에 프로세스가 종료된다. P6 생성기 담당은 마법서 두 권과 완드의 인덱스 산술을 일관되게 처리하고 기존 정상 시드의 배치·저장 호환을 보존한다. 기존 배포본이 상한에서 사용한 배치와의 호환을 고려해 산술 규칙을 정한다. 릴리스 모드의 결과는 이번에 검증하지 않았다.

**재감사** · 위 세 시드와 13직업 경계 쌍을 debug에서 재실행한다. 대표 경계에서 release와 배치·초기 해시·저장 복구를 비교하고, 일반 시드 42의 기존 승천 결과와 52개 생성 표본이 유지되는지 확인한다. HEAD SHA만으로 이번 작업본을 복원할 수 없으므로 입력 목록도 함께 사용한다.

### A · 자동 정책

별도 빈 작업 폴더에서 seed 42 기사 survival-v1과 replay-file을 실행했다. 두 실행 모두 1,000턴, Playing, `3770b3628abf0f7e`다. 실제 JSONL의 이동 998회, 물약 1회, 음식 1회, 층 이동 0회다. 7번째 이동부터 (13,2)와 (13,3)을 왕복했다. Classic의 다른 입력으로 (12,2)에 도달했으므로 이 반복은 정책 한계다. 자연 승천 증거는 위 N으로 판정했다.

## 4. Pass 3 · 입력·저장과 판정

변경된 제품 소스와 신규 외부 전송은 없었다. 기준 시드의 저장·복귀에서 진행 상태나 보상의 훼손을 발견하지 않았다. CLI 입력 처리 문제는 A50-DBG-01에 집계했다. 별도 교차 충돌과 신규 수용 위험은 없다. 전체 workspace, Linux, Desktop, 실물 키보드, 배포 검증은 제외했다. 실기는 비차단 후속이며 A44-DBG-01은 P9, A41-DBG-01은 P0 유지보수에 남는다.

## 5. 검증과 보존

[진행 기록](../V04_P6_PROGRESS.md)의 신규 7건·기존 91건·문서 14건, **총 112건 성공, 실패·무시 0건**이다. 신규 Clippy, fmt, diff 검사 성공. 기존 npc.rs의 LF 변환 예고가 있었다. 별도 상한 실패는 이 수에 포함되지 않는다.

~~~powershell
$env:CARGO_TARGET_DIR = "$pwd/target/v04-p1"
cargo test --locked -p aihack --test v04_p6 --test v04_p6_catalog -- --nocapture
cargo test --locked -j 3 -p aihack --no-fail-fast --test stage7_p13 --test audit37_remediation --test causal_content --test long_run --test stage6_p12 --test stage5_p11 --test stage4_p10 --test stage3_p9 --test stage2_p8 --test audit35_remediation --test campaign_p7 --test v04_p5 --test r8_documentation
cargo clippy --locked -p aihack --test v04_p6 --test v04_p6_catalog -- -D warnings
cargo fmt --all -- --check
git diff --check
# 새 임시 작업 폴더에서 실행
& "$env:CARGO_TARGET_DIR/debug/aihack-headless.exe" --role knight --seed 18446744073709551591 --turns 1 --policy survival-v1
~~~

원시 자료는 `target/v04/P6/audit50/`이다. 로컬 보존본 `.antigravity/archive/20261213-8a7467b96a23-V04-Audit50/evidence.zip`은 38개 파일을 원본과 해시 대조했다. ZIP SHA-256은 `D58F3395D340161009BD5CF884CFE5B2E9D17EE9E5F634A95450D0B74CDB9111`이다.

새 폴더에 풀고 프로젝트 루트에서 복사본 check.ps1에 paths, seedcase, start를 각각 첫 인자, audit을 둘째 인자로 전달한다. 당시 로컬 rlib 이름을 확인하고 보존한 keys와 프로젝트 fixtures가 같은지 확인한다. `paths-audit.log`, `victory.txt`, `seedcase-audit.log`, `start-audit.log`, `seed/summary.log`, `catalog.log`가 핵심 결과다.

## 6. Coder Handoff

~~~text
docs/audit/audit_report_50.md를 현재 계약 및 코드와 대조하세요. A50-DBG-01의 13직업 시드 경계 실패를 먼저 고정하고 분기 마법서·완드 배치 산술을 시정하세요. 정상 시드의 승천과 기존 저장 호환, 상한 시드의 debug·release 일치 여부를 확인하세요. A50-CAT-01의 미확인 공급원은 따로 추적하고 기존 감사 증거는 보존하세요.
~~~
