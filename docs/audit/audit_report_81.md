# AIHack 감사 81 · GP-10 이동 접두와 자동 경로 독립 감사

2026-12-16 03:52 KST · Windows x64 · HEAD `eec04391f8bb0f8bc621acfed170a744b46eb6be` 위 감사 시작 작업본

**GP-10 HOLD · GP-11 착수 보류.** 방향을 기다리는 중 지도 칸을 클릭하면 Classic과 Desktop 모두 이미 선택한 이동 방식을 버리고 일반 이동을 실행한다. 자동 획득을 켠 새 기사로 `;n` 뒤 펫을 클릭하면 자리 교환과 장검 획득으로 2턴이 소모됐다.

|ID|심각도·판정|근거|
|---|---|---|
|A81-IMP-01 · NH115·116, 방향 접두 공통|Major · Needs Fix|비공격·교환 금지·줍기 억제와 제자리 행동이 클릭 경로에서 지켜지지 않는다.|
|A80-DBG-01 · 재감사 #1|Minor · Verified · 종결|GP-9·10에서 목표 턴 표시, 실제 초점 이탈, 후속 요청 순서를 연결했다. 이탈 뒤 stop 외 제출 0건.|

## 1. 대상과 범위

[감사 80](audit_report_80.md), [GP-10 실행 계약·구현 보고](../gameplay/GP-10.md), [G 8행](../gameplay/GP-8_14_scope.csv), [로드맵](../GAMEPLAY_EXPANSION_ROADMAP.md#L42), [spec](../../spec.md#L1024), [화면 계약](../../designs.md#L511), [ADR-0054](../../DESIGN_DECISIONS.md#L1198)를 실제 입력·공개 관측·실행·저장·재생과 대조했다. AGENTS.md §4·16, AI_AUDIT_DOC_STANDARD.md §3.1·7~9·13~14·16을 적용했다.

기존 변경 23파일의 원본을 before.zip 및 별도 decision-before.rs로 대조했다. 코더 입력 43개와 evidence.zip 82개가 현재 파일과 일치했다. 해당 해시의 Windows release 실행파일을 사용했다. 제품 코드·테스트·설정·구현 문서는 수정하지 않았다.

## 2. Pass 1 · A81-IMP-01 방향 선택 중 지도 클릭이 일반 이동으로 바뀜

**담당 Classic·Desktop 입력 처리 · GP-10 재감사 전 시정.** [GP-10 계약](../gameplay/GP-10.md#L7)은 유효하지 않은 입력 조합을 무턴으로 끝내며, `;n`은 공격·교환·밀기·획득을 금지하고 `;f`는 제자리를 유지한다. 방향을 마우스로 지정하는 방식의 지원 여부는 문서에서 `;t`만큼 명시적이지 않다. 클릭을 방향으로 받으면 해당 모드를 유지해야 하고, 미지원 조합으로 처리하면 같은 클릭을 소비해 무턴으로 끝내야 한다.

### 재현 A · 두 UI의 입력 대조

시드 42 기사 (8,4)에서 북서쪽 펫 (7,3), 동쪽 빈칸 (9,4)을 사용했다. Classic은 기본 장착 새 게임에서 80×24 TuiApp의 실제 입력 변환·실행 함수, Desktop은 감사 74 mix 사본을 매번 불러온 640×480 WebView2 실창이다.

|입력|Classic·Desktop에서 관찰한 결과|판정|
|---|---|---|
|`;n7`|위치 유지, 0턴|통과|
|`;n` → 북서 펫 클릭|영웅이 (7,3)으로 이동하고 펫과 교환, 1턴|실패|
|`;f` → 북서 펫 클릭|동일한 교환, 1턴|실패|
|`;f6` 또는 `;f` → 오른쪽 방향키|빈칸을 향해 제자리에서 한 번 시도, 1턴|통과|
|`;f` → 동쪽 클릭|영웅이 (9,4)로 이동, 1턴|실패|
|`;t` → 동쪽 클릭|위치 유지, 0턴. Desktop은 한 걸음 미리보기|통과|

Desktop의 키보드 대조는 각각 `flow:move/nopickup/NorthWest`와 `flow:move/fight/East`를 보냈다. 실패한 세 클릭은 일반 요청을 보냈고 `;t` 클릭은 `flow:preview/9,4`였다. 접두 없는 클릭은 정상적으로 이동했다. Classic에서도 실패한 입력은 EntityMoved를 남겼다. 근거는 pointer.log·extra.log 및 pointer.mjs·probe.rs다.

### 재현 B · 새 게임에서 실제 물품과 턴 검증

1. Desktop 새 기본 기사로 시작한다. # 사전 Drop에서 장검 a를 내려놓고 @를 켠 뒤 오른쪽으로 한 걸음 이동한다. 턴 2, (9,4), 가방 b~e, 펫과 장검은 (8,4)다.
2. `;n` 뒤 왼쪽 방향키를 누르면 occupied로 멈춘다. 턴과 위치는 같다.
3. 다시 `;n`을 누른다. `nopickup · direction or Esc`가 보이는 상태에서 바로 서쪽의 펫을 한 번 클릭한다. 추가 이동 입력 없이 결과를 기다린다.
4. 턴 3에서 펫과 자리를 바꾸고 턴 4에서 장검 211을 자동 획득했다. 추출 4회, 가방 b·c·d·e·a, 120/140이다. 저장 SHA-256 `00e24dcfed8919e03ceb84d2e42052435f49fd4efd68304b9c559d6fc4baf581`은 감사 79의 일반 이동 정상 기준과 일치한다.

이 시험에는 저장 편집이나 요청 추적 래퍼를 쓰지 않았다. pickup.mjs의 턴 2 단언에서 실패했다. 화면은 `target/v04/P8/webview/gp10-audit81-pickup/before.png`와 `after.png`다.

### 원인·시정 방향

- [Classic motion 인터셉터](../../apps/aihack-tui/src/tui/motion.rs#L21)는 여행 클릭 이외의 마우스 누름에서 입력을 지우고 false를 반환한다. [일반 지도 클릭](../../apps/aihack-tui/src/tui/input.rs#L359)이 같은 사건을 Move 또는 Wait로 해석한다.
- [Desktop pointerdown 처리](../../apps/aihack-desktop/src/main.tsx#L378)는 여행 이외의 접두 상태를 먼저 지운다. 뒤따른 [canvas 클릭](../../apps/aihack-desktop/src/Dungeon.tsx#L200)은 일반 move로 내려간다. [공통 실행기의 모드 판정](../../crates/aihack-runtime/src/adapter/flow/navigation.rs#L155)에 원 의도가 전달되지 않는다.
- **권고** · 단계 문서에 방향 대기 중 인접 칸·자기 칸·먼 칸 클릭의 의미를 고정한다. 인접 칸을 방향으로 허용하면 키보드와 같은 공통 실행기로 보내는 안을 권한다. 지원하지 않는 클릭은 무턴 취소로 소비한다. Desktop은 pointerdown과 뒤따르는 click의 중복 해석을 막고, Classic은 같은 누름이 일반 입력 처리까지 내려가지 않게 한다. 이미 실행 중인 자동 이동의 실제 중단과 접두 없는 일반 클릭은 보존한다.

## 3. Pass 2 · 진행·중단 및 회귀

|대상|독립 확인 결과|
|---|---|
|NH113 일반 이동|시드 42에서 5개 방향 입력의 어댑터와 직접 세션 결과·관측이 단계별 일치했다. GP-1 회귀 8건도 통과했다.|
|NH114·117 run·runquiet|바닥에 돌 1개를 둔 통제 표본에서 run은 세 걸음과 획득 1회에 4턴, quiet는 세 걸음만 3턴이다. 실창에서 첫 걸음과 두 번째 걸음 직후의 중단을 각각 확인했다.|
|NH118·119 rush·go|첫 방 갈림길에서 rush는 (9,4) 1턴에 정지했고 go는 직진을 계속했다. 열린 문 앞·닫힌 문·관심 물품을 구분했다.|
|NH084 travel|Classic ConPTY 좌표와 Desktop 지도 클릭 모두 (11,4), 턴 3·추출 3. 제안·취소는 무턴이며 복원 후 후속 제출이 없었다.|
|NH115·116|키보드, 공통 Step·Fight 및 재생 대조 통과. 지도 클릭은 §2의 차단 항목이다.|

**A80-DBG-01 종결** · [공통 초점 시험](../../apps/aihack-desktop/tests/motion-stop.mjs)은 렌더링 콜백에서 프레임으로 초점을 옮겨 신뢰된 blur를 발생시킨다. 독립 로그에서 GP-9 횟수 9턴, GP-10 run 1턴, quiet 누적 3턴에 각각 render → focus → blur → flow:stop 순서가 기록됐다. quiet에서 허용한 다음 행동 1회는 blur 전에 발행됐고, 세 대조 모두 신호 이후 추가 게임 행동은 0건이었다. GP-9 지연·저장·복구도 각각 3·6·9턴에서 멈췄다. 과거 실패 로그는 유지한다.

Classic의 미리보기 취소 전후 저장은 동일했다. Classic 좌표 이동·Desktop 지도 이동·나누어 이동 후 정지한 세 저장은 SHA-256 `6cff51e0afb07756538ac7ecfffa9f53a9e09d15c622aa860a3ff9aae20471d0`로 일치했다. Classic은 이후 제자리 행동으로 (11,4)에서 4턴이 됐다. 기존 Move 호환과 신규 단일 행동 재생은 확인한 범위에서 유지됐다.

## 4. Pass 3 · 공개 정보와 교차 영향

[공개 경로 계산](../../crates/aihack-runtime/src/adapter/flow/navigation.rs#L22), [후속 제출](../../crates/aihack-runtime/src/adapter/flow.rs#L408), [실제 충돌](../../crates/aihack-runtime/src/session.rs#L637)을 대조했다. [통제 회귀](../../tests/gp10.rs)에서 같은 기억의 실제 열린 문·닫힌 문의 미리보기 일치, 도중 펫 점유 또는 문 앞 정지, 알려진 함정·모서리 우회, 숨은 순간이동 함정에 의한 이탈 후 잔여 경로 폐기를 확인했다. 추가 비공개 정보 노출은 확인되지 않았다. §2의 쟁점은 공개 경로 계산 전에 사용자 의도가 소실되는 점이다.

## 5. 실행·증거·한계

- Rust 통합 시험 **103/103**. gp1 8, gp10 8, gp7 19, gp8 3, gp9 9, 문서 14, save_load 6, save_validation 13, v04_p7 14, v04_p9 4, v04_p6 5다. 자식 잠금 시험을 중복 합산하지 않았다.
- WebView2 정규 GP-10 3/3, GP-9 7/7, Classic ConPTY, Desktop 타입 검사, git diff --check 통과. 추가 실창 시험 pointer.mjs·pickup.mjs는 예상한 지점에서 각각 실패했다. Classic의 혼합 클릭은 Rust 이벤트 경로로 확인했다. 실제 ConPTY는 좌표·취소·저장과 제자리 행동에 사용했다.
- [GP-10 재현 명령](../gameplay/GP-10.md)과 로드맵 §3의 Cargo 프로필을 사용했다. 아래 추가 시험은 루트에서 실행한다. 보존한 probe.ps1은 산출물 경로가 고정돼 있어 새 폴더 사본에서 경로를 바꿔 실행한다.

~~~powershell
$src = 'target/v04/gameplay/GP-10/audit81'
$out = "target/v04/gameplay/GP-10/recheck-$([guid]::NewGuid())"
New-Item -ItemType Directory -Path $out | Out-Null
Copy-Item "$src/probe.rs" "$out/probe.rs"
(Get-Content "$src/probe.ps1" -Raw).Replace($src,$out) | Set-Content "$out/probe.ps1" -Encoding utf8
& "$pwd/$out/probe.ps1"
Get-Content "$out/extra.log"
$env:CARGO_TARGET_DIR = "$PWD/target/v04-desktop"
$env:AIHACK_TEST_BATCH = "gp10-recheck-$([guid]::NewGuid())"
node "$src/pointer.mjs"
node "$src/pickup.mjs"
~~~

증거는 `target/v04/gameplay/GP-10/audit81/` 및 `target/v04/P8/webview/gp10-audit81*`이다. 보존본 `.antigravity/archive/20261216-eec04391f8bb-GP10-Audit81/evidence.zip` 64파일, SHA-256 `12f0d7ed9751fcde03bcb98915ab89dc0286c1426cd03e8afe8d3e8edf9739f1`의 압축 검사와 원본 바이트 대조를 마쳤다.

별도 release 재빌드, P9 전체 양방향 실창 교환과 배포 감사는 제외했다. 실물 101/103키·NumLock·IME는 미실시·비차단이다. 새 Accepted Risk는 없다.

## 6. 최종 판정 및 재감사 조건

**GP-10 HOLD.** 기존 GP-1~9 PASS와 A50-CAT-01 별도 HOLD를 유지한다. GP-11은 독립 재감사 통과 후 별도 지시로 진행한다.

1. 두 UI에서 §2의 혼합 입력을 실패 회귀로 고정한다. `;n`·`;f` 뒤 보이는 펫 클릭 시 0턴, 교환·획득·추가 요청 없음이 필수다. `;f`의 빈칸 클릭은 위치를 유지하고 채택한 입력 정책과 비용이 일치해야 한다.
2. `;r/q/u/g` 방향 대기에도 같은 전달 규칙을 적용한다. 방향을 기다리는 중의 클릭과 실행 후 사용자 중단을 구분한다. 접두 없는 클릭, `;t` 무턴 미리보기·Enter 출발, 명시적 Esc 후 일반 입력을 보존한다.
3. 새 기사 장검 표본에서 위치·소유권·턴·추출·남은 예약과 양 UI의 결과를 확인한다. 변경된 입력 경로와 GP-9·10 중단 회귀를 재확인한다.

## 7. Coder Handoff

~~~text
docs/audit/audit_report_81.md를 현행 spec·GP-10 계약·실제 코드와 대조하세요.
A81-IMP-01은 Classic·Desktop에서 ;n 또는 ;f 뒤 지도 클릭이 일반 이동으로 실행됩니다.
먼저 펫·빈칸과 자동 획득 장검 표본을 실패 회귀로 확보하고 방향 대기 중 클릭의 의미를 문서에 확정하세요.
같은 클릭이 일반 Move·Wait로 다시 처리되지 않게 하세요. 다른 방향 접두, ;t, Esc, 일반 클릭 및 실제 사용자 중단도 대조하세요.
A80-DBG-01 종결을 유지하고 수정 전후 증거를 남겨 GP-10 재감사를 요청하세요. GP-11은 보류합니다.
~~~
