# GP-6 감사 71 시정 및 독립 재감사 요청

2026-12-15 KST · Windows x64 · [감사 71](audit_report_71.md) · [GP-6 §10](../gameplay/GP-6.md) · [명세](../../spec.md) · [화면 설계](../../designs.md)

**코더 판정은 시정 완료, 독립 재감사 대기다. GP-6 HOLD와 GP-7 보류를 유지한다.** D1~D3의 지급·자동 장착·한도를 변경하지 않았다. 최초 보고서와 감사 71의 원본·대조군은 그대로 두었다.

## A71-DBG-01 · Headless 입력과 출력 보존

[기존 실행기](../../apps/aihack-headless/src/main.rs)는 재생 입출력 한 쌍만 먼저 확인했다. 이후 확정된 시드로 만든 기본 보고서가 저장·재생 파일과 겹치면 개별 쓰기가 원자적이어도 마지막 보고서가 원본을 대체했다. 실패 처리도 같은 보고서 경로를 사용한다.

시드와 시작 해시 확인 후 실제 보고서 경로를 확정하고 실행 정책을 수행하기 전에 --load, --save, --replay-in, --replay-out, --report를 쌍별로 대조한다. [공통 저장소](../../crates/aihack-runtime/src/save.rs)의 정규화와 파일 식별자를 사용한다. 아직 생성되지 않은 경로의 Windows 대소문자·점 경로, 파일과 하위 경로의 충돌도 검사한다. 충돌은 코드 2로 종료한다. 출력·성공 보고서·실패 보고서 모두 기록하지 않는다. --load와 --save로 같은 저장을 명시적으로 갱신하는 기능은 유지한다. 실행 중 외부 프로세스가 경로를 바꾸는 상황에 대한 새로운 잠금 보장은 추가하지 않았다.

### 실제 실행 전후

감사 71의 collision.py와 hero.json, normal.jsonl을 **각각 새 폴더에 복사**했다. 출력이 처음부터 끝까지 없을 때도 관찰하도록 검사기의 읽기와 존재 표시만 보완했다. 아래 R은 시드 42의 reports/long-run-42.json이다.

|격리 시험|수정 전|시정 후|
|---|---|---|
|재생 입력 R, 보고서 생략|0, 1,066 → 181바이트|2, 원본 SHA-256 일치|
|저장 입력 R, 보고서 생략|0, 1,949,900 → 177바이트|2, 원본 SHA-256 일치|
|신규 재생 출력 R, 보고서 생략|0, 보고서가 최종 파일|2, R 없음|
|재생 입력과 저장 출력 R, 별도 보고서|0, 1,066 → 1,950,847바이트|2, 원본 유지, 별도 보고서 없음|
|입력 R, 별도 보고서만 지정|0, 원본 유지|0, 원본 유지|
|2턴 기록으로 4턴 요청, 보고서가 입력과 중복|1, 실패 보고서가 원본 대체|2, 실행 전 거절, 원본 유지|

[CLI 회귀](../../apps/aihack-headless/tests/target_exit_contract.rs)는 별도 시드 17로 기본·명시 보고서, 작은 목표·재생 조기 종료·정상 목표, 입출력·출력끼리의 충돌, 별칭, 원본 바이트와 추가 파일 부재를 확인한다. 같은 저장 재저장은 2→3턴 성공했다. 별도 보고서는 정상 실행 0, 재생 부족 1로 나뉘며 두 경우 모두 입력 해시가 같다. 추가 release 검사에서 기존 출력과 겹치는 경우와 하드 링크도 원본 그대로 거부했다. preserve.log에서 분리 대조의 False는 새 보고서까지 포함한 폴더 비교다. 보고서 내용과 종료 코드를 검사한 후 그 한 파일을 제외한 해시 사전이 같아야 시험이 통과한다.

근거는 collision-red.log, collision-green.log, redcli.log, clifinal.log, preserve.py, preserve.log 및 각 사본의 sha256.json이다.

## A71-IMP-01 · 숨은 변형 선택자

수정 전 U+180B가 포함된 이름은 [생성과 저장 복원](../../tests/gp6.rs) 양쪽에서 허용됐고 실제 WebView2에서도 세션이 교체됐다. 기존 검사는 일부 변형 선택자만 제외했다. [공통 이름 검사](../../crates/aihack-runtime/src/creation.rs)에서 U+180B~U+180D 및 U+180F를 추가로 거절한다. U+FE00~U+FE0F, U+E0100~U+E01EF와 결합 연결자 거절도 유지했다. 분해한 한글·악센트의 NFC 합성과 합성되지 않는 정상 결합 부호는 허용했다.

이전 개발판이 저장한 해당 선택자 포함 파일은 잘못된 이름으로 거부한다. 자동 삭제·이름 치환·재저장을 하지 않는다. Headless의 같은 파일 재저장 요청도 2로 종료하고 원본을 유지했다. Desktop에서 잘못된 이름은 생성·로드가 거절됐고 세션·리비전과 저장 원본이 유지됐다. 근거는 redname.log, redweb.log, extra.log, rust.log, preserve.log, web.log다.

## A71-IMP-02 · 불러오기 목록

수정 전 표시는 Quick save · 별빛 42였다. [슬롯 조회](../../crates/aihack-runtime/src/save/slots.rs)에서 유효한 캠페인의 직업을 이름과 같은 복원 결과에서 얻는다. [클라이언트](../../apps/aihack-desktop/src/client.ts)는 저장·로드 직후 응답의 캠페인 직업도 갱신한다. [슬롯 버튼](../../apps/aihack-desktop/src/main.tsx)은 존재하는 값만 표시한다. 쓰기 보호·승인 버전 정책은 유지했다.

[WebView2 회귀](../../apps/aihack-desktop/tests/gp6.mjs) 4건 통과. 640×480의 동명 별빛 Knight·Scout를 저장 직후와 창 재조회, 다시 로드한 뒤 구분했다. 이름 없는 V3은 Knight, V1 Legacy는 슬롯명만 표시했다. 잘못된 저장은 이름·직업을 보내지 않았고, 두 슬롯의 보호와 파일 바이트가 유지됐다. 근거는 redweb.log, web.log와 gp6-fix71-green의 gp6-saved-slot.png, a71-same-name.png, a71-legacy.png다.

## 호환성 및 재현

- 감사 71의 check.rs 사본으로 시드 42의 195개 조합을 다시 생성했다. 허용 61, 거절 134, 13직업 77행·83개·34종, 장착 슬롯·AC·소지 무게·한도가 일치했다. 시작 칸에 식량 한 개를 추가한 통제 시험은 48개 이동, 13개 과적 차단이었다. matrix.json SHA-256은 감사 원본과 동일한 9b56b93e4385548b185ad0df12f9d3489789c3cf91cd4b69bf871aa06737a57a다.
- 루트 8개 대상 64건(잠금 시험 자식 중복 제외), Headless 14건 통과. P6 승천 2,135턴 8eb83194ee9e2b69, 사망 692턴 b5f96ddfe3d3e8e8 유지. 정상 별빛 42 기사 저장의 SHA-256은 ae9fdff96e8e2870659d107773ccdcac063542e9612839f04ce9c5aba39ed3e4다.
- Windows Classic·Headless·Desktop release 빌드, TypeScript 타입 검사, 공통 런타임·Headless Clippy 경고 오류화 통과. 전체 CI·원격 배포·물리 IME·다른 OS 검증은 범위 밖이다.

- P9 실제 교환은 Classic → Desktop → Classic과 반대 순서 각각 9지점 일치. full·tail 모두 9턴 일치. landing·terminal·V1·V3 복원과 재저장, 손상·변이 6건 거절 및 원본 보존을 확인했다. p9.log와 target/v04/P9/exchange-db9565b896c040e4ad9e115af27f55cc 참조.

### 실행 방법

루트에서 [GP-6 §9](../gameplay/GP-6.md)의 출력 폴더와 Cargo 옵션을 사용한다. 새 배치명을 지정해 증거 충돌을 피한다.

~~~powershell
$env:CARGO_BUILD_JOBS="2"
$env:CARGO_TARGET_DIR="$pwd/target/v04-p1"
$env:CARGO_PROFILE_TEST_DEBUG="0"
$env:CARGO_PROFILE_TEST_INCREMENTAL="false"
$opt=@("--config","profile.test.package.aihack-runtime.opt-level=1","--config","profile.test.package.aihack-core.opt-level=1")
cargo test --locked @opt -p aihack-headless --no-fail-fast
cargo test --locked @opt -p aihack --test gp6 --test v04_p6 --test v04_p7 --test v04_p8 --test v04_p9 --test save_load --test save_validation --test r8_documentation --no-fail-fast -- --nocapture
cargo build --locked --release -p aihack-headless -p aihack-tui
$env:CARGO_TARGET_DIR="$pwd/target/v04-desktop"
$env:AIHACK_TEST_BATCH="gp6-fix71-"+[guid]::NewGuid().ToString("N")
Push-Location apps/aihack-desktop
npm run typecheck
npm run tauri build -- --no-bundle -- --locked
node --test tests/gp6.mjs
Pop-Location
./scripts/check-p9.ps1
~~~

증거는 target/v04/gameplay/GP-6/fix71, 화면은 target/v04/P8/webview/gp6-fix71-red 및 gp6-fix71-green에 있다. 보존본은 .antigravity/archive/20261215-eec04391f8bb-GP6-fix71/evidence.zip이다. 원래 감사 71의 ZIP SHA-256은 321cb34bf7f07f8c2df872b0fc09db883dc179c5de169aac6f465228cbec2689다.

추가 대조는 fix71과 같은 깊이의 새 빈 폴더에서 진행한다. preserve.py는 audit71/cli/runtime의 입력을 새 임시 폴더로 복사한다. collision.py는 새 폴더의 cli/runtime 아래에 감사 71의 hero.json과 normal.jsonl 사본만 둔 뒤 실행한다. 사용자 저장 경로를 지정하지 않는다. 조합 전수는 check.ps1의 첫 줄을 새 출력 위치로 바꾸고 check.rs와 함께 실행한 뒤 validate.py로 공개 표를 비교한다. 이 검사는 감사 스크립트 중 조합 대조 부분만 사용한다.

## 독립 재감사 요청

A71-DBG-01은 기본·명시·실패 보고서와 출력 간 충돌에서 코드 2와 원본 해시·새 파일 부재를 함께 확인한다. 같은 저장 갱신과 별도 보고서 대조를 포함한다. A71-IMP-01은 숨은 선택자 거절과 정상 결합 문자 보존을, A71-IMP-02는 동명 다른 직업·무명·Legacy·오류 슬롯의 즉시 갱신과 재조회를 확인한다. GP-6 최종 판정은 독립 감사에 맡긴다.
