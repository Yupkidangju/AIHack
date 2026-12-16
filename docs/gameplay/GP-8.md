# GP-8 · 좁은 화면 기도 결과와 물품 상태 검색

2026-12-15 KST · Windows · eec04391f8bb0f8bc621acfed170a744b46eb6be 위 [감사 76](../audit/audit_report_76.md) 당시 작업본. 사용자의 GP-8 착수 지시를 적용한다. [로드맵](../GAMEPLAY_EXPANSION_ROADMAP.md)의 첫 두 결함만 대상이다. GP-1~7 통과와 기존 단일 명령·비공개 정보·저장·재생 경계를 유지한다. GP-9 이후 구현과 릴리즈 판정은 보류한다.

## 선행 정리

[감사 76](../audit/audit_report_76.md)에서 A75-IMP-01·DBG-01·DBG-02는 계획 수준으로 종결됐다. 공개 중량 판단, 한 행동씩 진행과 취소, 확정 행동 재생의 실제 검증은 해당 단계에 남는다. [CAT 원장](A50_CAT_01.csv)의 CAT-04와 CAT-16 검증 문구만 보완했다. [결정안 §7](GP-8_14_design.md)대로 가상 CSV 72개 경우를 독립 왕복했다. 두 행의 F만 가상 PASS로 설정해도 N은 HOLD, 연동은 미판정이었다. 실제 담당·상태·증거·감사번호·판정과 CAT-22의 부분 관찰은 변경하지 않았다. A50-CAT-01을 유지한다.

## 변경 전 기준과 순서

1. [A70-IMP-01](../audit/audit_report_70.md) · overlap 사본으로 기도 후 상태가 하나만 만료되고 가로 스크롤이 남는 경우를 고정한다. 고정 높이 메시지 구역에서 피드가 두 행보다 작아지는지 실제 DOM 문자 영역으로 측정한다. 640×480 → 1200×800 → 640×480 모두 기본 피드에서 운과 피해의 글자 전체가 보여야 한다. M 이력과 다른 로그, 지도·상태 목록의 초점, 과적·발밑·다음 턴 동작을 보존한다.
2. [A74-IMP-01](../audit/audit_report_74.md) · mix.json에서 일반 행동을 Page::add로 넘길 때 공개 상태가 빠진다. Drop을 대조군으로 Quaff e Blessed, Wield·Throw a Uncursed, Wear c BUC?를 Classic 80×24·60×24와 Desktop 640×480에서 재현한다. 일반 명령은 단일 행 필터·해제·취소·확정과 실제 대상, 턴·소유권·저장 재개를 확인한다.
3. 실패 회귀 확보 후 레이아웃과 공통 Rust 사전 투영만 필요한 범위에서 수정한다. 상태는 조작 대상의 공개 ItemFacts만 쓴다. Identify는 감정받는 물건, Dip은 담그는 물건, Throw·Zap·Apply는 사용하는 물건, Wish는 완드, 도구 각인은 도구, 탈착은 해당 슬롯의 장비가 대상이다. 방향·재료·용기·결과물은 대상의 상태를 대신하지 않는다. 손가락·이동·주문·구매 종류처럼 개별 물건이 없는 행은 비해당이다. 미상과 비해당을 구분한다.
4. 숨은 속성만 바꾼 공개 응답의 동등성과 기존 감사 73 회귀를 확인한다. 일괄 선택·반전·역순은 기존 복수 주제 Pickup·Drop·Put·Take·Tip·Settle에만 적용한다. 두 UI의 대표 동일 동작은 실제 저장으로 비교하고 독립 감사를 요청한다.

## 시정 결과 · 2026-12-16 KST

검증 디렉터리는 저장소 루트 기준 `target/v04/gameplay/GP-8/run1/`이다. 원본은 감사 70의 `GP-5/audit70/overlap/quick-save.json`과 감사 74의 `GP-7/audit74/cases/mix.json`이다. 두 경로의 공통 상위는 `target/v04/gameplay/`이다. [실창 회귀](../../apps/aihack-desktop/tests/gp8.mjs)의 fixtures/gp8-*.json.gz는 각각 풀었을 때 원본과 일치한다. 이들은 통제 저장에서 시작했고 이후 입력은 실제 UI를 통과했다. 자연 공급의 증거로 사용하지 않는다.

|항목|시정 전|시정 후|
|---|---|---|
|A70-IMP-01|web-red.log에서 640×480 최초·복귀 모두 피해 하단 451.55, 피드 끝 446. 넓은 창은 정상|web-final.log에서 가로 넘침 127px 유지. 피드 392.80~446에 운 394.36~411.36, 피해 412.55~429.55가 두 번 모두 들어왔다. 1200×800에서도 전부 표시됐다.|
|A74-IMP-01|classic-red.log 두 시험 실패. mix-red.log에서 Drop만 물약 일치, 일반 네 주제 누락|classic-final.log 3건과 web-final.log 2건 통과. Drop과 Quaff e 각 1, Wield a 1, Wear c 1, Throw a 8방향, Wait의 BUC? 0건. 불일치 Enter 무실행과 필터 초기화·취소 확인.|

- [화면](../../apps/aihack-desktop/src/style.css)의 좁은 레이아웃에서 상태 목록과 기도 결과가 공존할 때만 메시지 최소 높이를 100에서 124px로 늘렸다. [피드 위치](../../apps/aihack-desktop/src/main.tsx)는 소수 픽셀 반올림에 대비해 첫 기도 행 위로 2px 여유를 둔다. 상태 탐색 후 Esc로 지도 복귀, p 한 턴, HP 28→20, 운 −1과 신벌 7, 이력 M, 다른 로그와 재개를 확인했다. 화면 크기 변경 전후 공개 응답이 같았다.
- [공통 사전](../../crates/aihack-runtime/src/adapter/field.rs)의 action_subject가 명령의 개체 또는 장비 슬롯을 공개 소지품과 연결한다. 기존 item_row에서 검색용 BUC와 표시를 함께 구성한다. [Rust 회귀](../../tests/gp8.rs)는 상반된 재료·대상 상태, 손가락과 도구, 방향, 비해당, 미상 방패의 실제 저주만 바꾼 두 사전의 직렬화 일치를 확인한다. 기존 여섯 복수 주제, 선결제, 실행 규칙·저장 형식·재생 명령은 유지했다.
- Classic ConPTY 80×24에서 Wear 검색 취소 후 저장, Quaff e 확정과 새 프로세스 재개를 native.py와 classic1/에 남겼다. Desktop에서도 동일 물약 한 개만 소모했고 a~d와 장비를 유지했다. 양쪽 모두 턴 1, seed 42, RNG draws 2이며 재저장 SHA-256은 `1229e1fd335b1720bb3e92da3bba1de83721f6a84a241cedd5ab5591443c96a9`다. Desktop에서 다른 세 주제의 검색·취소와 대표 Quaff의 확정을 구분했다.
- 시험 보정 기록도 보존한다. web-red의 mix는 버튼으로 진입 후 취소 시 캔버스 초점을 가정해 멈췄다. 대화상자 종료와 상태 보존으로 고쳐 제품 수정 전 mix-red를 다시 확보했다. multi·multi2는 인접 대상이 없는 열쇠와 추가 물품 과적이 원인이어서 램프와 추가 전 이동을 사용했다. zero는 무선택 !가 필터에 남아 이를 지우는 입력을 추가했다. 이 세 종류의 시험 준비 오류는 제품 결함에 합산하지 않는다.

## 순증 추정

GP-8 담당, NH·CAT 신규 기능 배정 없음. 두 표본 재현 후 기존 사전·공개 사실·피드·테스트 호스트를 재사용하는 조건의 인일 추정이다. 별도 UI별 검색 구현과 저장 변경은 필요하지 않았다. 실측 시간과 독립 감사 공수는 제외한다.

|고유 작업|설계|Rust|Classic|Desktop|저장·재생 구현|시험|합계|
|---|---|---|---|---|---|---|---|
|A70 피드 영역|0.05~0.1|0|0|0.1~0.2|0|0.2~0.4|0.35~0.7|
|A74 대상 연결 및 공통 저장 비교|0.1~0.2|0.2~0.4|0|0|0|0.35~0.7|0.65~1.3|

합계 1~2인일. 53기능 기존 67~125인일과 별도 관리한다. 다음 UI나 사전 구조 변경 때 해당 경계만 다시 산정한다.

## 검증과 독립 감사 요청

- Windows에서 Classic·Headless release, Desktop typecheck 및 Tauri release 무번들 빌드 성공. lint.log의 Clippy, 변경 Rust 파일 rustfmt, Desktop 세 파일 Prettier, git diff --check 통과. Desktop 실창 시험용 빌드 이후 CSS 선언의 공백·줄바꿈만 Prettier에 맞췄다.
- reg.log는 루트 통합 시험 16개 타깃 185건 통과다. v04_p7의 내부 자식 시험은 중복 합산하지 않았다. GP-1·2·5·6·7·8, 감사 60, v04_p4·6·7·8·9, 저장 검증·복원, AI 스키마와 문서 검사를 포함한다. tui.log는 55건 통과다. 원본 mix를 지정한 classic-final과 기본 표본 및 문서를 검사한 final은 별도 재확인이며 총계에 더하지 않는다.
- WebView2 실창에서 web-final 2건, web-reg 11건 통과. 상점 과적 해소, 37→57→58, 기도 위험·다중 만료·Tab·클릭, 복수 선택·정렬·용기 대상을 포함한다. 화면·저장은 `target/v04/P8/webview/gp8-final/`와 `gp8-reg/`에 있다. 전체 플랫폼·릴리즈 검사는 범위 밖이다.

**재현** · 루트에서 PowerShell로 실행한다. Classic 실제 창 재현은 `target/v04-p1`에 빌드한 release aihack와 debug examples/p9_classic을 사용한다. native.py의 인자는 존재하지 않는 새 폴더명으로 바꾼다. Desktop은 기존 의존성이 설치된 상태에서 새 배치명을 사용한다.

```powershell
$env:AIHACK_GP8_MIX = "$PWD/target/v04/gameplay/GP-7/audit74/cases/mix.json"
cargo test --locked -p aihack --test gp8 --test r8_documentation
python -X utf8 target/v04/gameplay/GP-8/run1/axes.py
python -X utf8 target/v04/gameplay/GP-8/run1/native.py repeat1
$env:CARGO_TARGET_DIR = "$PWD/target/v04-desktop"
$env:AIHACK_TEST_BATCH = "gp8-repeat1"
Set-Location apps/aihack-desktop
npm run tauri build -- --no-bundle -- --locked
node --test --test-concurrency=1 tests/gp8.mjs
node --test --test-concurrency=1 --test-name-pattern="gp5-|gp7|gp4-shop-recovery" tests/gp5.mjs tests/gp7.mjs tests/gp4.mjs
```

**보존** · `.antigravity/archive/20261215-eec04391f8bb-GP8-run1/` 아래 before.zip은 착수 전 18개 파일, inputs.sha256은 현행 문서·코드·표본·실행파일과 원본 증거의 해시, evidence.zip은 시정본과 재현 로그·화면·저장 증거다. 계획 75 입력 25개는 변경 전 사본과 미변경 원본으로 대조했고 감사 76 ZIP의 SHA-256 및 CRC도 확인했다.

**독립 감사 요청** · A75-IMP-02의 판정 독립성, A70-IMP-01의 리사이즈 전후 문자 경계, A74-IMP-01의 대상별 상태 검색과 0건·취소·확정·재개를 원본의 별도 사본으로 확인해 주십시오. 자체 검증 완료, 독립 판정 대기. GP-1~7 기존 통과를 유지하고 GP-9 이후는 직전 단계의 독립 감사 통과와 해당 단계 착수 지시까지 보류한다.

## 감사 77 HOLD · A77-IMP-01 시정 계획

2026-12-16 KST · [감사 77](../audit/audit_report_77.md)에서 A74-IMP-01과 A75-IMP-02는 종결했다. A70-IMP-01은 직접 p만 확인됐고 사전 경로의 전체 종결은 보류한다. GP-9는 보류한다.

- [현행 명세](../../spec.md)와 [화면 기준](../../designs.md)의 두 행 가시성은 입력 방식에 관계없이 적용한다. Rust의 view.rs는 현재 턴의 기도 사건만 prayerLogIndex로 지정한다. protocol.rs는 사전 실행에 completed를 붙인다. Desktop client.ts가 만든 완료 안내가 main.tsx의 기도 위치 선정을 무효화하는지 같은 표본에서 대조한다.
- 수정 전 overlap 사본 세 개에서 p·Shift+Digit3·버튼으로 같은 기도를 실행한다. 640×480 → 1200×800 → 640×480과 경계 1024·1023에서 기본 피드의 실제 글자 영역, 공개 상태, M 이력과 저장 결과를 비교한다.
- 새 기도를 실행한 사전 응답만 완료 안내보다 결과를 우선하고 요약은 스크롤로 접근 가능하게 둔다. 저장·오류·다른 사전 명령의 안내는 계속 읽을 수 있어야 한다. 턴 1, HP 20, 시드 42·추출 2회, 세 저장의 동일성 및 재개, 후속 명령, 상태 탐색·취소를 검사한다. 엔진과 저장 형식은 유지한다.

### A77-IMP-01 수정 및 실창 결과

**실패 선행** · 기존 실행파일과 감사 70 overlap의 압축 해제 바이트를 GP-8 원본과 대조했다. [회귀](../../apps/aihack-desktop/tests/gp8.mjs)를 먼저 확장해 같은 사본에서 직접 p 성공, #·버튼 사전은 각각 문자 경계 단언 실패(종료 1)를 남겼다. 두 실패 모두 이력·저장·재개 확인 후 판정했다. 아래 좌표는 피드 상단부터의 거리가 아닌 화면 y좌표(px)다.

|화면|피드|수정 전 사전 운 / 피해|수정 후 사전 운 / 피해|수정 후 직접 p 운 / 피해|
|---|---|---|---|---|
|640×480 최초·복귀|392.80~446|352.36~369.36 / 370.55~387.55|394.36~411.36 / 412.55~429.55|394.36~411.36 / 412.55~429.55|
|1200×800|670.80~754|661.17~678.17 / 679.36~696.36|673.17~690.17 / 691.36~708.36|679.17~696.17 / 697.36~714.36|
|1024×480|370.80~434|341.17~358.17 / 359.36~376.36|373.17~390.17 / 391.36~408.36|373.17~390.17 / 391.36~408.36|
|1023×480|382.80~446|353.17~370.17 / 371.36~388.36|385.17~402.17 / 403.36~420.36|385.17~402.17 / 403.36~420.36|

**변경** · [클라이언트](../../apps/aihack-desktop/src/client.ts)는 사전 완료 응답이 턴을 소비하고 턴 번호가 바뀌며 그 응답에 공개 기도 위치가 있을 때만 안내와 함께 preferPrayer를 설정한다. 새 안내는 기본값 false로 교체한다. [피드](../../apps/aihack-desktop/src/main.tsx)는 이때 기존 직접 키와 같은 위치를 요청한다. 큰 창은 완료 요약 유무로 최대 스크롤이 달라져 6px 차이가 있으나 두 문장 모두 보인다. Rust·저장·사전 실행·기존 레이아웃은 그대로 뒀다.

**확인** · 640 → 1200 → 640 → 1024 → 1023 → 640의 여섯 화면에서 경로별 두 문장 전체를 측정했다. 수정 전 사전 두 경로는 각 1/12, 직접 키는 12/12였다. 수정 후 각 12/12로 수평 경계도 확인했다. 실제 휠로 사전 완료 요약을 읽고 M에서 두 결과를 확인했다. 저장 성공 안내와 재개 후 사전 Wait의 완료 안내도 피드 안에 표시됐다. 상태 탐색 중 공개 응답 불변, Esc 지도 복귀, 기도 한 번으로 HP 28→20, 턴 1, seed 42·draws 2를 확인했다. 수정 전후 세 경로의 재저장 6개는 바이트가 동일했다. SHA-256은 `f35ae9e8490251c161f93266c226808838fa500485d186d7220beed25ff8f718`이다.

**재현과 증거** · `target/v04/gameplay/GP-8/fix77/`에 수정 전 red.mjs·red.log, 수정 후 build.log·green.log·reg.log·rust.log 및 저장 대조 compare.py·compare.log를 보존했다. 수정 전후 모두 같은 문자 세로 범위와 로그·이력·저장 단언을 사용했다. 수정 후에는 좌우 범위와 실제 휠 접근 검사도 추가했다. `target/v04/P8/webview/gp8-fix77-{red,green,reg}/`에 화면과 재저장이 있다. `.antigravity/archive/20261216-eec04391f8bb-GP8-fix77/`의 before.zip·inputs.sha256·evidence.zip에 작업 전 사본과 검증 입력·결과를 분리했다.

- Windows typecheck, Tauri release 무번들 빌드, Prettier와 git diff --check 통과. 위 재현 명령의 배치명을 새로 지정하고 Desktop에서 `node --test --test-concurrency=1 tests/gp8.mjs` 4/4, `node --test --test-concurrency=2 tests/gp5.mjs tests/gp7.mjs` 10/10 통과. 기존 위험·과적·상태 Tab/클릭·반복·다중 만료·사전 필터 및 취소를 포함한다.
- 루트에서 위 AIHACK_GP8_MIX를 지정하고 `cargo test --locked -p aihack --test gp8 --test gp5 --test gp7 --test r8_documentation`을 기존 시험 프로필로 실행했다. 3+10+19+14건 통과. 저장과 문자 위치의 별도 검산은 루트에서 `python -X utf8 target/v04/gameplay/GP-8/fix77/compare.py`로 재현한다. 저장 성공과 다른 명령은 실창에서 검사했다. 저장 오류를 강제로 주입하지 않았다.

**GP-8 독립 재감사 요청** · [감사 77 §5](../audit/audit_report_77.md)의 세 기도 경로를 별도 사본에서 대조해 A77-IMP-01과 A70-IMP-01의 전체 종결 가능 여부를 판정해 주십시오. A74-IMP-01·A75-IMP-02는 종결 상태다. GP-8은 재감사 전까지 HOLD, GP-9는 보류한다.

**최종 판정** · [독립 재감사 78](../audit/audit_report_78.md) PASS. A77-IMP-01·A70-IMP-01 종결. A74-IMP-01·A75-IMP-02 종결 유지.
