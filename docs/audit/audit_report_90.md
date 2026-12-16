# AIHack 감사 90 · GP-14 독립 재감사 #1

2026-12-17 00:08 KST · Windows x64 · HEAD `eec04391f8bb0f8bc621acfed170a744b46eb6be` 위 감사 시작 작업본

**GP-14 PASS. [감사 89](audit_report_89.md)의 HOLD를 해제한다.** Major 2건과 Minor 1건을 종결한다. 신규 차단 항목은 없다. GP-1~14 단계별 감사가 모두 통과했다. A50-CAT-01 종결을 유지하며 통합 릴리즈 판정은 별도다.

|원래 ID · 재감사 #1|판정|독립 근거|
|---|---|---|
|A89-DBG-01|Major · Verified|표식 누락·모순 등 10개 손상 사본을 거절했다. 정상 재진입은 기존 240번 한 개체를 유지했다.|
|A89-IMP-01|Major · Verified|오염이 남은 Sit은 실제 시야 1칸과 회복 안내 없음, Wait 및 동시 만료는 14칸과 회복 안내가 일치했다.|
|A89-IMP-02|Minor · Verified|단일 Blessed 및 두 안장 중 Uncursed·Cursed·BUC? 선택이 원래 개체에 연결됐다. 취소·재개와 비용을 대조했다.|

## 1. 기준과 범위

[감사 89의 원 반례](audit_report_89.md), [GP-14 시정 계약](../gameplay/GP-14.md#L119), [spec](../../spec.md#L1051), [캠페인](../campaign_spec.md#L460), [화면 계약](../../designs.md#L530), [후속 로드맵](../GAMEPLAY_EXPANSION_ROADMAP.md#L70) 및 [CAT 원장](../gameplay/A50_CAT_01.csv)을 실제 변경과 대조했다. AGENTS.md §4·16과 AI_AUDIT_DOC_STANDARD.md §3.1·7~9·16에 따라 원 반례와 인접 조건을 다시 검증했다.

감사 89의 기존 변경 20파일을 착수 전 사본과 비교했다. 입력 해시 345개, 시정 증거 333파일과 감사 89 ZIP 444파일이 일치했다. 코더 입력 목록과 해시가 같은 Windows release Classic·Desktop·Headless를 사용했다. 제품 소스·시험·설정·기본 문서와 판정 원장은 변경하지 않았다.

## 2. Pass 1 · 시야와 안장 선택

### A89-IMP-01 · 오염과 실명 만료

[공통 시야 판정](../../crates/aihack-runtime/src/systems/vision.rs#L68)을 [실명 만료 처리](../../crates/aihack-runtime/src/session.rs#L1668)에도 적용했다. 감사 89의 overlap.json 사본에서 일반 실명 1턴이 남은 동일 조건으로 시작했다.

|12턴 상태|실제 관측 칸|공개 결과|
|---|---:|---|
|Wait로 일반 실명 만료|14|시야 회복 안내 유지|
|Sit으로 오염 5턴 발생|1|오염과 Wipe 안내만 보임. 잘못된 회복 안내 없음|
|오염 1턴과 일반 실명 동시 만료|14|오염 해소와 시야 회복 안내 유지|

Desktop 640×480 기본 피드·M·재개와 Classic 80×24 ConPTY 재개 M에서 Sit의 모순이 해소됐다. 기존 실명과 안대가 남은 상태에서 Wipe를 사용한 대조도 통과했다. 감사 89의 after-sit.json과 비교해 달라진 필드는 public_event_indices 하나다. 회복 사건 44번은 원시 사건에 유지되고 공개 목록에서 제외됐다. 월드·HP·턴·RNG·규칙 해시 `8cf657e10aaf16f2`는 동일했다. 구형 저장은 과거 기록 그대로 읽었다.

### A89-IMP-02 · Ride의 실제 사용 안장

[탑승 후보 등록](../../crates/aihack-runtime/src/adapter/field.rs#L1387)이 선택한 안장 ID의 공개 사실과 상태를 행에 연결한다. 감사 89의 단일 saddle.json에서 `saddle Blessed`가 0행에서 1행으로 바뀌었고 Desktop 확정 후 조랑말 216·안장 228이 저장됐다.

- 복수 안장은 f의 Blessed와 h의 Uncursed·Cursed·BUC?를 각각 대조했다. 불일치 검색 0행, f 선택 후 Esc 무변경, h 재선택·확정 후 1턴에 조랑말 216·안장 230을 확인했다.
- 세 상태 모두 Rust 기준 저장, Classic ConPTY와 Desktop 실창 저장이 바이트 단위로 일치했다. 재개 후 하마 명령을 확인했다. 미상 안장의 실제 저주만 바꾼 두 사전의 직렬화가 같았고 하마·상점 주문은 안장 상태 필터의 대상이 아니었다.

## 3. Pass 2 · A89-DBG-01 조우 복원과 재진입

[능력 묶음](../../crates/aihack-core/src/world.rs#L35)이 존재하면 modern·awakened를 요구한다. [조우 검증](../../crates/aihack-runtime/src/session/ability.rs#L295)은 원시 사건의 플레이어 게헨놈 진입과 같은 턴의 전용 안내를 확인한다. 안내 우선순위, 최대 1회, 표식과 기록의 양방향 일치를 검사한다. 현재 생존 수를 조우 근거로 쓰지 않아 사망·변이 뒤 중복 생성을 막는다.

|대조|결과|
|---|---|
|644턴 원본 저장에서 awakened만 제거|Desktop에서 손상 안내와 로드 거절. Headless 종료 2, 원본 보존|
|644턴 false 반전·643턴 조기 true|모두 거절. 중복 생성과 첫 조우 누락 방지|
|modern 누락·성공 후 묶음 전체 제거·첫 진입 전 awakened 누락|명시된 신규 묶음의 누락과 이력 모순을 거절|
|안내 우선순위 변경·중복·플레이어 진입 제거·턴 순서 변경|모두 거절. 기존 출력 파일과 입력 보존|
|정상 644턴 불러오기 → 상행 → 재진입|646턴에 기존 240번 한 개체. Desktop 저장이 감사 89 정상 재진입 결과와 일치|
|첫 진입 시 실명으로 배치 실패|0개체·표식 false. 재개 후 재진입에서 1개체|
|구판 또는 조우 후 사망·자칼 변이|구판은 미생성. 사망·변이는 표식 유지, 새 생존 개체 0|

시드 42 새 기사로 648턴까지 다시 실행했다. 643·644·645·647·648턴의 다섯 저장과 입력 파일 두 개가 감사 89 원본과 모두 일치했다. 마지막 퇴마 저항 후 규칙 해시는 `67e68d9685303b79`다. [시정 회귀](../../tests/gp14/audit89.rs)와 별도로 release Headless에서 정상 5개·손상 10개를 각각 불러와 입력과 기존 출력 보존을 검사했다.

## 4. Pass 3 · 한계와 원장

전용 조우 판정은 기존 원시 메시지의 문구·우선순위·이벤트 순서에 의존한다. 이 값을 바꿀 때는 과거 성공 기록과 구판 재생의 판독을 함께 검증해야 한다. 이번 검사는 저장 필드 간 일관성 확인이며 여러 필드를 일관되게 조작한 파일의 진위 인증은 범위 밖이다. 확인한 범위에서 비공개 상태 누출, 기존 저장 손상, 신규 Accepted Risk는 없다.

[감사 89 판정](audit_report_89.md)과 CAT-verdicts.csv를 현행 원장 24행의 ID·종류·축별 판정과 감사번호에 대조했다. N·F는 CAT-24 각 1건, 연동은 CAT-06·11·12·16·22·24의 6건만 추가됐다. **자연 획득·조우 N 24/24, 통제 효과 F 24/24, 연동 24/24, 합계 72/72 PASS.** 영향 없는 이전 64건을 다시 세거나 재판정하지 않았다.

## 5. 실행 증거

- Rust 통합 **145/145**. GP-14 13, v04_p6 7, AI API 4, GP-10 12, GP-11 23, GP-12 상호작용 17, GP-13 16, GP-5 10, GP-8 3, 문서 14, 재생 3, 저장 복원 6·검증 13, P9 4건이다.
- Desktop [시정 실창 시험](../../apps/aihack-desktop/tests/gp14-audit89.mjs) 6건, 감사 89 기반 추가 실창 대조 4건, Classic ConPTY 4건 통과. 세 능력 경계와 기존 특수 능력의 resume 기록 **29/29**가 Headless 전체 재생 후 원 저장과 일치했다. git diff --check 종료 0이다.
- [GP-14 시정 재현 절차](../gameplay/GP-14.md#L160)의 환경으로 감사 89 원본을 지정했다. 추가 실창 검사는 기존 edge.mjs에서 Sit 기대 저장을 새 공개 이력으로 변경하고, 누락 표식 거절과 정상 재진입을 분리했다. 감사 폴더는 `target/v04/gameplay/GP-14/audit90/`이다. target.log·natural.log·guard.log·web.log·edge.log·native.log·cursed.log·steps.log·verify.log에 각 결과를 남겼다.

~~~powershell
$a = 'target/v04/gameplay/GP-14/audit90'
$id = "recheck-$([guid]::NewGuid())"
python -X utf8 "$a/integrity.py" $id
$env:CARGO_TARGET_DIR = "$PWD/target/v04-desktop"
$env:AIHACK_TEST_BATCH = "gp14-$id"
node "$a/edge.mjs" "$PWD/$a"
~~~

추가 검사는 mkdtemp와 새 폴더명을 사용한다. 실창 화면은 `target/v04/P8/webview/gp14-audit90*`에 있다. 보존 ZIP `.antigravity/archive/20261217-eec04391f8bb-GP14-Audit90/evidence.zip` 325파일의 SHA-256은 `d0131a9dd4cb6c0e12b80679bf0002f3d685cb2ff800d8a0bb14ca43dd0c0876`이다. 압축 검사와 원본 바이트 대조를 마쳤다.

이번에는 별도 release 재빌드, 타 OS, P9 전체 양방향 실창 릴레이 및 배포 검증을 수행하지 않았다. 실물 키보드·마우스·NumLock·IME는 기존 지시대로 미실시·비차단이다.

## 6. 최종 판정과 Coder Handoff

**GP-14 PASS · GP-1~14 단계별 감사 완료 · A50-CAT-01 종결 유지.** 이번 판정은 GP-14 시정 범위에 한정한다. 통합·릴리즈 승인 여부는 별도 감사에서 판단한다.

~~~text
docs/audit/audit_report_90.md를 현행 GP-14 계약과 실제 코드에 대조하세요.
GP-14 PASS와 A89-DBG-01·A89-IMP-01·A89-IMP-02 종결을 로드맵·기능표·구현 현황·인계서에 반영하세요.
이전 감사와 실패 표본, A50-CAT-01의 72개 판정 및 감사번호를 유지하세요.
GP-1~14 단계별 통과와 통합·릴리즈 판정을 구분해 인계하고, 현재 판정만으로 게시하지 마세요.
~~~
