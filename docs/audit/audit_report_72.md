# AIHack 감사 72 · GP-6 시작 경험 재감사 #1

2026-12-15 18:13 KST · Windows x64 · **GP-6 PASS · GP-7 명령 대응 조사 진입 가능**

[감사 71](audit_report_71.md)의 Critical 1건과 Minor 2건을 종결한다. 같은 사본에서 기본 보고서와 입력이 겹칠 때 종료 코드 2, 원본 해시 불변, 별도 출력 미생성을 확인했다. 정상적인 동일 저장 갱신과 분리한 보고서 작성도 유지됐다.

|원래 ID|심각도·상태|재감사 결론|
|---|---|---|
|A71-DBG-01 · Re-audit #1|Critical · Verified|실행 시드의 기본 보고서와 명시 경로, 재생·저장 출력 간 충돌을 쓰기 전에 거절했다.|
|A71-IMP-01 · Re-audit #1|Minor · Verified|숨은 변형 선택자가 생성과 복원에서 거절됐다. 정상 결합 문자와 기존 원본은 유지됐다.|
|A71-IMP-02 · Re-audit #1|Minor · Verified|Desktop 슬롯의 이름과 직업이 저장 직후·재조회·재로드 후에 일치했다. 오류 슬롯에는 검증되지 않은 정보가 없었다.|

## 1. 감사 범위와 입력

- [프로젝트 규칙](../../AGENTS.md), [감사 표준](../../AI_AUDIT_DOC_STANDARD.md) §3.1·6~9·16, [명세](../../spec.md#L993), [화면 설계](../../designs.md#L470), [실행 안내](../../BUILD_GUIDE.md), [로드맵](../GAMEPLAY_REWORK_ROADMAP.md#L103), [인계서](../CODER_HANDOFF_GAMEPLAY_REWORK.md), [GP-6 §10](../gameplay/GP-6.md#L226), [시정 보고서](audit_report_71_remediation.md)를 실제 코드와 대조했다.
- HEAD `eec04391f8bb0f8bc621acfed170a744b46eb6be` 위 미커밋 115개 입력에서 시작했다. 시정 매니페스트 65개, 시정 ZIP 44개 항목과 감사 71 ZIP 89개 항목을 현 파일과 대조했다. 불일치 0건이다.
- 실제 실행 파일의 SHA-256 앞 16자리는 Classic `e9de1da1c563ded3`, Desktop `7510ff703ae6c405`, Headless `ef6d6f9b1268c8e0`이다. 기존 사용자 슬롯과 감사 원본은 읽기만 하고 새 감사 폴더·임시 프로필에서 사본을 실행했다. 제품 코드·테스트·설정·구현 문서는 변경하지 않았다.

## 2. 제외 범위

실물 키보드와 물리 IME는 사용자 결정대로 미실시·비차단이다. 다른 OS, 모든 장치와 입력기의 조합, 전 워크스페이스·전체 E2E·원격 CI와 배포는 이번 범위 밖이다. GP-7 조사나 누락 기능 구현은 수행하지 않았다.

## 3. Pass 1 · 구현 적합성

### A71-IMP-01 · 숨은 변형 선택자 종결

- **변경** · [공통 이름 검증](../../crates/aihack-runtime/src/creation.rs#L7)이 U+180B~U+180D와 U+180F를 거절한다. [저장 검증](../../crates/aihack-runtime/src/save.rs)도 같은 검증 결과와 저장 문자열이 같아야 통과한다.
- **대조** · 이전에는 A와 B 사이의 U+180B가 저장됐다. 감사 71의 Rust 탐침에서는 이제 InvalidName이 반환됐다. [생성·복원 회귀](../../tests/gp6.rs)는 위 네 값과 U+FE00·FE0F·E0100·E01EF에서 생성 거절 및 기존 저장 불변을 확인했다. 분해된 한글·악센트의 NFC 합성과 합성되지 않는 정상 결합 부호는 통과했다.
- **실행** · 실제 Desktop에서 잘못된 이름으로 새 판이 열리지 않았고 세션·리비전·턴·슬롯과 파일 부재가 유지됐다. 같은 이름이 들어간 이전 형식 사본은 Headless 재저장도 코드 2로 거절했고 원본은 그대로였다. 근거는 extra.log, rust.log, web.log, cli-second.log, preserve.log다.

### A71-IMP-02 · 재개 목록 직업 표시 종결

- **변경** · [슬롯 메타데이터](../../crates/aihack-runtime/src/save/slots.rs#L118)는 한 번 검증한 같은 저장에서 이름과 직업을 읽는다. [응답 갱신](../../apps/aihack-desktop/src/client.ts#L224)과 [버튼](../../apps/aihack-desktop/src/main.tsx#L604)은 존재하는 값만 사용한다.
- **실행** · 감사 71의 slots.mjs를 현재 Desktop에서 다시 실행했다. 기존 `Quick save · 별빛 42`가 `Quick save · 별빛 42 · Knight`로 표시됐다. 잘못된 이름의 Alternate는 역할과 이름을 표시하지 않았고 읽기 실패 후에도 바이트가 같았다.
- **인접 조건** · [실창 검사](../../apps/aihack-desktop/tests/gp6.mjs)에서 같은 이름 별빛의 Knight·Scout를 두 슬롯에 저장했다. 저장 직후, 새로고침, Quick 불러오기 후 모두 구별됐다. 이름 없는 V3 캠페인은 Knight만, Legacy·잘못된 이름은 둘 다 생략됐다. 보호 상태가 유지됐다. 근거는 slots.log, web.log, slots.png, a71-same-name.png, a71-legacy.png다.

### D1~D3 · 기존 판정 유지

[직업 지급표](../gameplay/GP-6_kits.csv)와 [조합표](../gameplay/GP-6_builds.csv)를 check.rs·validate.py로 다시 대조했다. 195조합 중 61개 생성, 134개 거절이다. 13직업·77행·수량 합계 83개·34종, 장비 슬롯·AC·무게·상한이 일치했다. 0턴·추가 RNG 0을 유지했다. 식량 한 개를 더한 통제 표본에서 48개는 이동했고 13개는 과적으로 차단됐다. 감사 71의 matrix.json과 전체 바이트가 같았다.

## 4. Pass 2 · A71-DBG-01 원본 보존 종결

[Headless 실행기](../../apps/aihack-headless/src/main.rs#L214)가 불러온 세션의 시드까지 반영해 보고서 경로를 정한다. 실행 정책과 성공·실패 보고서 작성 전에 [공통 경로 비교](../../crates/aihack-runtime/src/save.rs#L95)를 호출한다. 로드·저장 쌍의 명시적 재저장만 예외로 두고 재생 입력·출력·보고서와의 충돌은 검사한다.

### 감사 71 입력 재현

R은 격리된 runtime 안의 `reports/long-run-42.json`이다. 이전 감사의 hero.json 및 normal.jsonl 원본 사본을 사용했다. 코드 2인 경우 작성 대상 하나만 확인하지 않고 다른 파일 생성·변경까지 대조했다.

|조건|감사 71|현재 release|
|---|---|---|
|재생 입력 R, 기본 보고서|0, 1,066→181바이트|2, 1,066바이트·해시 불변|
|저장 입력 R, 기본 보고서|0, 1,949,900→177바이트|2, 1,949,900바이트·해시 불변|
|재생 출력 R, 기본 보고서|0, 보고서로 교체|2, R 미생성|
|재생 입력과 저장 출력 R, 별도 보고서|0, 1,066→1,950,847바이트|2, 원본 유지·별도 보고서 없음|
|재생 입력 R, 별도 보고서|0, 입력 유지|0, 입력 유지·정상 보고서 생성|

### 독립 경계 대조

- pairs.py가 실제 실행 파일에 18개 조건을 적용했다. 충돌 14개 모두 코드 2였고 폴더 내 파일명과 SHA-256 비교 결과가 실행 전후 같았다. 3턴 기록에 목표 2·3·4를 각각 넣고 기본 보고서 충돌 시 정상 완료와 실행 실패보다 사전 거절이 우선함을 확인했다.
- 명시 출력 간 중복, 대소문자·점 경로, résumé와 RÉSUMÉ, 아직 없는 파일과 하위 경로, 입력과 다른 종류의 출력 충돌도 거절됐다. 추가 preserve.py로 하드 링크와 기존 보고서 보존을 확인했다.
- 분리한 정상 보고서는 코드 0, 기록 부족 실패 보고서는 코드 1이었다. 둘 다 입력이 유지되고 해당 보고서만 추가됐다. 같은 저장을 명시적으로 갱신하면 코드 0·3턴이었다. 서로 다른 저장·재생·보고서 출력은 세 파일 모두 생성됐다. 파일과 디렉터리를 뒤섞은 로드·저장도 코드 2로 거절됐다.
- [CLI 회귀](../../apps/aihack-headless/tests/target_exit_contract.rs)와 별도 cli-second.py에서 기본·상세 생성 및 재개 재생의 정상 결과가 같았다. 다른 생성 방식·시드·직업·버전·시작 해시·잘못된 재개 원본은 거절됐다. 정상 재개 JSONL에는 시험용 영웅 이름이 들어가지 않았다.

## 5. Pass 3 · 이름 공개와 파일 경계

실제 슬롯에서 확인되지 않은 이름·직업의 노출과 원본 자동 갱신은 발견되지 않았다. 이름만 다른 캠페인의 규칙 해시·관측 동등성과 과거 저장 거부 조건을 확인했다. 현재 검사는 프로세스가 경로를 평가하는 시점의 파일 상태를 대상으로 했다. 실행 도중 다른 프로세스가 경로를 교체하는 상황에 대해 추가 잠금 보장을 주장하지 않는다.

## 6. 교차 판단

이름과 직업을 표시하는 정보는 슬롯 쓰기 권한과 독립적으로 유지됐다. 입력 파일 보호는 정상 재생, 별도 실패 보고, 의도적 동일 저장 갱신과 양립했다. 이번 세 지적 사이에 남은 충돌은 없다.

## 7. PASS 이전 조치

미결 Critical·Major 0건. 감사 71의 세 지적을 모두 종결한다.

## 8. 수용 위험 및 남은 한계

신규 Accepted Risk 없음. 현재 볼륨에서는 검사 폴더에 Windows 8.3 단축명이 부여되지 않아 해당 별칭은 미확인이다. 이전 GP-1~5 통과와 [A68-IMP-01](audit_report_68.md) 및 [A70-IMP-01](audit_report_70.md)의 비차단 추적을 유지한다.

## 9. 명세 확인

GP-6 D1~D5에 추가 결정 사항은 없다. 감사 60의 A60-SPEC-01·02에 관한 승인안 이행을 확인했다. GP-7의 기능 채택 여부는 별도 제품 결정이다.

## 10. 검증 명령과 보존 자료

- 루트 Rust 8개 대상 67건, TUI·Headless 69건, 실제 WebView2 10건 통과. rust.log, clients.log, web.log를 기준으로 잠금 자식 중복 및 별도 탐침·교환을 합산하지 않았다. git diff --check 통과. 기존 줄바꿈 예고는 유지된다.
- 수동 호환 P6의 승천 2,135턴·`8eb83194ee9e2b69`, 사망 692턴·`b5f96ddfe3d3e8e8`을 확인했다. 시드 42 기사 별빛 42의 양 UI 독립 생성 및 양방향 재저장 네 결과 모두 1,949,900바이트, SHA-256 `ae9fdff96e8e2870659d107773ccdcac063542e9612839f04ce9c5aba39ed3e4`였다.
- [P9 검사](../../scripts/check-p9.ps1)를 최종 빌드로 실행했다. 두 방향 각각 9개 체크포인트와 재개 후 Wait를 바이트 비교했다. landing·terminal·V1·V3의 양 UI 복원과 6개 손상·미지원 표본의 원본 보존 거절이 일치했다. 위치는 `target/v04/P9/exchange-955a14bb13df4a1b83b7d19729ce7a20`이다.
- 신규 근거는 `target/v04/gameplay/GP-6/audit72/`다. commands.txt는 루트에서 각각 실행한 명령이다. collision.py는 감사 71 입력 사본을 cli-isolated/runtime에서 읽었다. 최초 cli.py는 명명 저장이 만들어지기 전에 실행돼 표본 부재로 중단됐다. 생성 완료 후 출력 폴더만 분리한 cli-second.py로 전체 재실행했다. 제품 실패로 집계하지 않았다.
- pairs.py·proof.json, preserve.py·preserve.log, collision.log, reload.log, check.rs·matrix.json, slots.mjs·slots.log와 `target/v04/P8/webview/gp6-audit72*`를 참조한다. verify.py는 최초 실패 조건과 정상 대조군, 해시, 61조합 및 P9 결과를 재검산해 코드 0으로 종료했다. 재현 시 각 실행에 새 빈 폴더와 배치명을 사용한다.
- 보존본 `.antigravity/archive/20261215-eec04391f8bb-GP6-Audit72/evidence.zip`의 106개 항목을 원본과 비교했다. SHA-256은 `f6d789ab314504b004d370aef2d59e719aa8aa30624474570bbb6554f5b5b068`이다.

## 11. 최종 판정

**GP-6 PASS.** A71-DBG-01, A71-IMP-01, A71-IMP-02를 종결한다. [GP-7 명령 대응과 누락 검토](../GAMEPLAY_REWORK_ROADMAP.md#L117)에 진입할 수 있다. 배포 승인과 누락 기능 일괄 채택은 이번 판정에 포함하지 않는다.

## 12. Coder Handoff

~~~text
docs/audit/audit_report_72.md를 현행 계약과 실제 코드에 대조하고 GP-6 PASS와 감사 71 세 건 종결을 로드맵에 반영하세요.
docs/GAMEPLAY_REWORK_ROADMAP.md와 docs/CODER_HANDOFF_GAMEPLAY_REWORK.md에 따라 GP-7 조사부터 진행하세요. docs/gameplay/GP-7.md와 대응표에 NetHack 3.6.7 공식 가이드와 명령 등록 소스의 근거를 남기세요.
기본·확장 명령, 별칭·접두·반복·수량, 숫자패드와 조건부 명령을 현행 엔진 및 양 UI 전용 동작과 양방향 대조하세요. 원본 분모·분류 합계·제외 근거와 차이를 검증하고, 누락별 영향·우선순위·채택 제안을 제출하세요. 기능 구현은 채택 결정 이후 진행합니다.
~~~
