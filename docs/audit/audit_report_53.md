# AIHack Audit 53 · V04-P7 공통 세션과 Desktop 명령 재감사

2026-12-13 16:25 KST · Windows x64 · Rust/Cargo 1.94.1 · **P7 PASS · P8 진입 가능**

[감사 52](audit_report_52.md)의 차단 사유 3건을 원본 표본과 수정된 실행 경로에서 재검증했다. 모두 해소됐다. 신규 차단 사항은 없다. 동명 물건의 화면 선택 문제는 P8에 남긴다.

|ID|심각도·판정|재감사 결과|
|---|---|---|
|A52-IMP-01|Major · 해소|질문이 닫히는 거절에서 이전 선택 ID 9개 모두 무효. 상태가 같은 거절에서는 리비전 유지|
|A52-IMP-02|Major · 해소|복원한 Open의 행동과 방향이 일치하고 대상 없는 Read도 턴 소모 없이 취소 가능|
|A52-DBG-01|Major · 해소|잠금 해제 뒤 같은 Classic에서 저장 재시도 성공. 외부 변경 시 충돌 처리와 양쪽 데이터 보존|
|A52-IMP-03|Minor · Known Issue · P8|같은 용기의 동명 물건과 선택 명령을 연결할 공개 정보가 여전히 부족함|

## 1. 대상과 범위

`main`의 `8a7467b96a23288612d7a552e16cad0561d5e57a` 위 미커밋 작업본을 기준으로 했다. 시작 시 변경·미추적 입력 123개를 해시로 고정했다. [시정 기록](audit_report_52_remediation.md), [세션 계약](../V04_P7_SESSION.md), [설계](../../designs.md), [감사 계획](../../audit_roadmap.md), [구현 계획](../../IMPLEMENTATION_ROADMAP.md)을 현재 구현과 대조했다. 판정은 이 작업본의 P7 범위에 적용한다.

감사 52 보존 ZIP의 SHA-256을 이전 보고서와 대조하고 `stale.json`, `open.json`, `empty.json`의 복사본을 직접 불러왔다. 동명 물건은 두 선택을 위해 각각 재생성한 저장의 SHA-256이 보존본 `loot0.json`과 모두 일치했다. 복원 질문과 동명 물건은 저장 검증을 통과하는 통제 표본(F)이다. 새 게임에서의 자연 발생 빈도는 확인하지 않았다. 제품 코드와 기존 증거는 수정하지 않았다.

## 2. Pass 1 · 명령과 질문 복원

### A52-IMP-01 · 거절 후 선택 ID 재사용

- [adapter.rs](../../crates/aihack-runtime/src/adapter.rs#L87)에서 수락 여부와 상태 변화를 함께 확인한다. [protocol.rs](../../crates/aihack-runtime/src/adapter/protocol.rs#L278)는 상태가 바뀐 거절에 현재 화면을 반환한다. [view.rs](../../crates/aihack-runtime/src/adapter/view.rs#L453)의 선택 ID가 새 리비전에 연결된다.
- `stale.json`을 Host로 Load하고 Open East를 제출했다. `ActionRejected`로 질문이 닫혔고 같은 세션에서 리비전만 0→1로 진행했다. 위치 (8,4)와 0턴을 유지했다. 응답 화면과 직후 조회 화면이 같고, 이전 선택 9개와 현재 선택 사이에 같은 ID가 없었다.
- 현재 요청 정보로 이전 ID를 보내면 `InvalidChoice`, 같은 요청을 반복하면 `Duplicate`, 새 요청에 이전 리비전을 넣으면 `Stale`이었다. 새 Wait만 1턴으로 진행했다. 성공한 Open과 취소한 Read에서도 같은 검사를 통과했다.
- 상태가 바뀌지 않는 일반 Kick NorthEast 거절은 리비전 0과 화면을 유지했다. [회귀 검사](../../tests/v04_p7/audit52.rs#L80)는 Open·Kick과 저주받은 물건 Drop 거절에서 질문 종료 외에 세계·RNG·이벤트가 변하지 않는지도 확인한다. 근거는 `verify.log`, `root.log`다.

### A52-IMP-02 · 복원 질문의 의미와 탈출 경로

- [observation.rs](../../crates/aihack-runtime/src/observation.rs#L677)와 [view.rs](../../crates/aihack-runtime/src/adapter/view.rs#L153)의 질문 종류·행동·선택 생성 경로를 확인했다. 방향 질문은 Open·Kick·Close를 구분하고 일반 선택 취소와 More 확인을 구분한다.
- `open.json`의 방향 질문에는 Open과 8방향 및 Cancel이 표시됐다. Open East 실행 후 플레이어는 (13,5)에 있고 (14,5)의 문이 열리며 1턴이 됐다. `empty.json`은 Read와 Cancel 한 개를 반환했다. 취소 직후 질문 없이 0턴을 유지하고 다음 Wait가 성공했다. 세 표본의 원본 저장 바이트는 그대로였다.
- Classic Esc와의 대응, Drop 선택과 More 확인은 루트 회귀로 점검했다. Desktop은 `restored_prompt_roundtrip_uses_current_actions_only`를 포함한 Tauri MockRuntime 명령 호출을 확인했다. 근거는 `verify.log`, `root.log`, `desktop.log`다.

## 3. Pass 2 · 저장 재시도와 충돌 보존

### A52-DBG-01 · 일시적인 잠금 해제 후 재시도

- [slots.rs](../../crates/aihack-runtime/src/save/slots.rs#L102)의 버전 기록과 [Classic](../../apps/aihack-tui/src/tui/mod.rs#L231)의 최신 저장 읽기 및 세션 교체 순서를 대조했다.
- 실제 Classic release를 60×24 ConPTY에서 시작했다. 타이틀까지 잠근 뒤 해제한 경우와 처음부터 잠그지 않은 경우 모두 Enter → 1 → . → S → Space → S에서 오류 없이 저장 파일이 생성됐다. 저장·로드 중 잠금은 각각 Busy로 거절되고 원본이 유지됐다. 해제 뒤 같은 세션의 S는 성공했다. 근거는 `lockpty.log`, `startup-*.ansi`, `control.log`다.
- [외부 변경 대조](../../tests/v04_p7/audit52.rs#L278)에서는 다른 작성자가 먼저 2턴을 저장하면 두 차례의 S가 모두 충돌로 거절됐다. 현재 1턴과 디스크의 2턴 바이트를 각각 보존하고 명시적 L로 2턴을 복원했다. 별도 슬롯 동시 쓰기는 한쪽 성공·다른 쪽 Busy였고 다른 슬롯의 토큰은 Conflict였다.
- 실제 Classic → Desktop Rust Host → 새 Classic으로 Wait → Move East → Wait를 교환했다. 직접 실행과 관찰값이 같고 RNG 추출 수는 1·2·3, 해시는 순서대로 `db0706a9b0932747`, `41c05466d30ebb49`, `3c1c1427fbe5ffca`였다. 마지막 Classic 저장 뒤 이전 버전의 쓰기는 파일을 보존하며 거절됐다. 근거는 `root.log`, `choices.log`, `exchange.log`, `exchange-*.ansi`다.

## 4. Pass 3 · 공개 정보와 P8 후속

미감정 잔여 사용 횟수 0·1의 공개 JSON은 같고 감정 후 구분됐다. `control.log`에서 확인했다.

**A52-IMP-03은 재현된다.** `loot0.json`에서 같은 자루의 저주받은 돌과 축복받은 돌은 공개 속성이 다르지만 명령 문구가 모두 `Take rock from f sack`이다. 각 ID는 올바른 물건을 꺼냈다. 화면이 문구나 배열 순서에 의존하면 정렬·필터 후 사용자가 고른 물건과 실제 명령이 달라질 수 있다. 근거는 `choices.log`다. P8에서 공개 항목과 현재 선택 ID를 명시적으로 연결하고 정렬·필터 전후 키보드 선택과 클릭으로 각각 의도한 속성의 돌을 얻는지 확인한다. 기존 이관 범위를 유지한다.

## 5. 판정과 재현

세 관점 간 충돌이나 새로 수용할 위험은 없다. P7 HOLD를 해제한다. A50-CAT-01의 자연 공급은 별도 HOLD, A44-DBG-01은 P9, A41-DBG-01은 P0 유지보수에 남는다. 물리 키보드·NumLock 실기 검사는 사용자 지시에 따라 미실시·비차단이다. 전체 워크스페이스 테스트, 실제 WebView2 게임 조작, P9 전체 교환, Linux·원격 CI·배포는 이번 재감사 범위 밖이다.

|독립 실행|통과|실패·무시|
|---|---:|---:|
|루트 10개 대상 · P7 13건과 문서 14건 포함|103|0|
|runtime·Classic|70|0|
|독립 Desktop|5|0|
|합계 · 잠금 자식 프로세스 중복 제외|178|0|

P6 시드 42 승천 2,135턴·15,470점·`8eb83194ee9e2b69`, 사망 692턴·214점·`b5f96ddfe3d3e8e8`을 유지했다. 의존성 그래프 검사, 양쪽 Clippy·fmt, Git 공백 검사를 통과했다. Git의 기존 LF 변환 예고가 있었다.

~~~powershell
$env:CARGO_PROFILE_TEST_DEBUG = "0"
$env:CARGO_PROFILE_TEST_INCREMENTAL = "false"
$env:CARGO_TARGET_DIR = "$pwd/target/v04-p1"
$env:AIHACK_A52_SAMPLES = "$pwd/target/v04/P7/audit53/samples"
cargo test --locked --config profile.test.package.aihack-runtime.opt-level=1 --config profile.test.package.aihack-core.opt-level=1 -p aihack --test v04_p7 --test ui_screens --test ui_runtime_smoke --test ui_debug --test audit35_remediation --test save_load --test save_validation --test v04_p4 --test v04_p6 --test r8_documentation --no-fail-fast -- --nocapture
Remove-Item Env:AIHACK_A52_SAMPLES
cargo test --locked -p aihack-tui -p aihack-runtime
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --all -- --check
git diff --check
$env:CARGO_TARGET_DIR = "$pwd/target/v04-desktop"
./scripts/check-p7.ps1
$m = 'apps/aihack-desktop/src-tauri/Cargo.toml'
cargo test --locked --manifest-path $m
cargo clippy --locked --manifest-path $m --all-targets -- -D warnings
cargo fmt --manifest-path $m --all -- --check
~~~

### 증거 보존

- 원시 자료는 `target/v04/P7/audit53/`에 있다. `inputs.csv` SHA-256은 `AA7CC028D88E441C996124C227B6BF636C866378490C3D4BC48A707624F525C6`, 실행한 Classic release는 `2C83EA39E113A78AA36EFCDC583226126A5C1163EFC52C914F3ABB39B3A95FFC`다.
- `.antigravity/archive/20261213-8a7467b96a23-V04-Audit53/evidence.zip`의 36개 항목을 원본과 해시 대조했다. ZIP SHA-256은 `C69BDF30AF03F3F17F6943058193AB0AE8122F3AB984BBA7747FDD4422BCC1A6`이다.
- 재현 시 새 폴더에 감사 53 ZIP을 풀고 감사 52 ZIP의 위 네 표본을 그 아래 `samples/`에 복사한다. 표본 환경 변수도 해당 경로로 맞춘다. 프로젝트 루트에서 복사본 `current.ps1`에 verify·control·choices를 각각 전달한다. `launch.ps1`과 `new-exchange.ps1`은 Classic release를 사용한다. 빌드가 달라지면 복사본의 고정 rlib 파일명과 실행 파일 경로를 먼저 대조한다.

## 6. Coder Handoff

~~~text
docs/audit/audit_report_53.md를 현행 P7 계약·코드와 대조하고 로드맵과 구현 요약에 P7 PASS를 반영한 뒤 P8에 진입하세요. 감사 52 원본과 시정 회귀를 보존하세요. P8에서 A52-IMP-03의 동명 물건과 선택 ID 연결 기준을 먼저 문서화하고 정렬·필터 전후 키보드와 클릭이 같은 물건을 선택하는지 검증하세요. A50-CAT-01 별도 HOLD와 실물 키보드 비차단 후속은 유지하세요.
~~~
