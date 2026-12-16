# AIHack 감사 87 · GP-13 기록과 설정 독립 감사

2026-12-16 17:44 KST · Windows x64 · HEAD `eec04391f8bb0f8bc621acfed170a744b46eb6be` 위 감사 시작 작업본

**GP-13 HOLD · GP-14 착수 보류.** 명명 기능인 Call은 동작한다. 그러나 양 UI에서 채택된 별칭 name을 정확히 입력하면 Discoveries가 열리고, 사전은 name을 미지원으로 표시한다. 한글 별칭 표시·상태 검색·미방문 층 메모 처리에도 보완점이 있다. 개인 기록의 양방향 저장과 재생 분리, 도전 기록, 추가 키의 대표 경로는 통과했다.

|ID|심각도·상태|확인 결과|
|---|---|---|
|A87-IMP-01 · NH008|Major · Needs Fix|양 UI의 name 진입이 모두 다른 주제로 연결된다. 기존 미지원 안내와도 충돌해 이번 단계를 차단한다.|
|A87-IMP-02 · NH008|Minor · Needs Fix|Classic 80열에서 마지막 글자만 다른 유효한 한글 별칭 두 개의 Inventory 화면이 동일하다.|
|A87-IMP-03 · NH008|Minor · Needs Fix|Call의 소지품 행에 표시된 Uncursed를 검색하면 결과가 사라진다.|
|A87-DBG-01 · NH004|Minor · Needs Fix|통제 저장에서 방문 기록이 없는 Mines 1 메모가 Annotate에 표시된다. Overview에서는 제외된다.|
|A86-DBG-01 · 재감사 #1|Minor · Verified · 종결|실제 view.log 배열과 내용·턴·리비전을 검사하며 네 가지 변이를 검출했다.|

## 1. 기준과 감사 범위

[감사 86](audit_report_86.md), [GP-13 실행 계약](../gameplay/GP-13.md), [기능표 J 8행](../gameplay/GP-8_14_scope.csv), [공통 도입 기준](../gameplay/GP-8_14_design.md#L109), [로드맵](../GAMEPLAY_EXPANSION_ROADMAP.md#L62), [spec](../../spec.md#L1048), [화면 기준](../../designs.md#L525), [ADR-0058](../../DESIGN_DECISIONS.md#L1215)을 실제 코드·실행파일과 대조했다. AGENTS.md §4·16과 AI_AUDIT_DOC_STANDARD.md §3.1·7~9·13~14·16을 적용했다.

기존 변경 26파일의 이전 해시와 시정 입력 133개, 코더 증거 ZIP 128파일, 감사 86 ZIP 139파일을 확인했다. 입력 목록과 해시가 일치하는 Windows release Classic·Desktop·Headless를 사용했다. 제품 코드·테스트·설정·기본 문서에는 손대지 않았다.

## 2. Pass 1 · 구현과 공개 입력

### A87-IMP-01 · name 검색이 Discoveries를 엶

**담당 공통 명령 사전·두 UI 검색 · GP-13 재감사 전 시정.** [GP-7 원장 NH008](../gameplay/GP-7_commands.csv#L9)은 call과 name을 한 처리기로 묶었다. [GP-8~14 명령 전환 기준](../gameplay/GP-8_14_design.md#L113)은 name을 Call의 별칭으로 함께 판정한다. [화면 계약](../../designs.md#L499)은 기능 도입과 함께 미지원·조건부 불가·사용 가능 상태를 구별하도록 한다.

- **재현** · 새 기사의 Classic 80×24 프레임과 Desktop 640×480의 기사 저장에서 # → name → Enter를 실행한다. 두 곳 모두 Discoveries가 열린다. Unavailable에는 `name · not supported`가 있고 Call을 직접 입력하면 물품과 펫을 편집할 수 있다.
- **원인** · [Call 등록](../../crates/aihack-runtime/src/adapter/field/journal.rs#L158)의 검색 키가 비어 있고 [고정 미지원 목록](../../crates/aihack-runtime/src/adapter/field.rs#L1351)에 name이 남았다. [Classic](../../apps/aihack-tui/src/tui/directory.rs#L67)과 [Desktop](../../apps/aihack-desktop/src/Directory.tsx#L40)은 정확한 이름·키가 없을 때 설명에도 검색어가 포함된 후보를 반환한다. Discoveries의 도움말이 먼저 일치한다.
- **영향** · 채택한 명령의 한 진입 경로 전체가 다른 기능을 열고, 명명 기능을 찾는 사용자에게 미지원이라고 안내한다. 명령 실행·조회가 잘못 연결된 문제로 판정한다. 해당 입력으로 턴이나 물품이 소모되지는 않았다.
- **시정과 종결** · 공통 등록에서 name을 Call의 명시적 별칭으로 연결하고 미지원 목록에서 해당 이름만 제거한다. # → call/name 및 대소문자 변형이 같은 편집 후보를 열어야 한다. 최초 이름·별칭 검색, 실제 편집과 Esc, 저장 후 재조회, Discoveries 자체 검색과 나머지 제외 명령을 대조한다.

증거는 name.txt, unsupported.txt, rows.log, directory-name.png, directory-Unavailable.png다. 기존 테스트는 Call을 직접 연다.

### A87-IMP-02 · Classic에서 한글 별칭 끝이 잘림

**담당 Classic 사전 표시.** 같은 시드 42 기사 장검 a에 각각 `가나다라마바사아자차카타`, `가나다라마바사아자차카파`를 붙여 두 저장으로 만들었다. 두 이름 모두 허용된 12자·24열이다. # Inventory에서 long sword로 좁혀 해당 행을 선택했다.

|Classic 화면|선택한 Inventory 행과 이어지는 설명|Call 대조|
|---|---|---|
|60×24|끝 글자까지 구별 가능|구별 가능|
|80×24|두 프레임이 바이트까지 동일. 공통 앞 11자만 보임|구별 가능|
|100×24|끝 글자까지 구별 가능|구별 가능|

실제 80×24 ConPTY에서도 첫 이름은 `가나다라마바사아자차카`까지만 보였다. 다시 저장한 파일은 원본과 같았다. 표시 경계의 결함이며 저장 데이터 손실은 없다.

[이어 쓰기 계산](../../apps/aihack-tui/src/tui/directory.rs#L352)은 문자 수를 사용하고 [실제 렌더러](../../apps/aihack-tui/src/tui/render_panels.rs#L66)는 터미널 열 수로 자른다. 표시 열과 자소 단위로 선택 행의 이어 쓰기를 계산하고 한글·영문 혼합, 개체명과 외형명 동시 표시, 60·80·100열에서 마지막 글자까지 확인한다. 근거는 width.log, one-inventory-80.txt, two-inventory-80.txt, full/wide.ansi와 full/wide-0.json이다.

### A87-IMP-03 · Call의 물품 상태 필터 누락

**담당 공통 편집 행.** 양 UI에서 # Call → `long sword`는 `Item a long sword x1 Weapon Uncursed +0 [Melee]` 한 행을 표시했다. `long sword Uncursed` 및 `Uncursed`는 0행이었다.

[편집 행 생성](../../crates/aihack-runtime/src/adapter/field/journal.rs#L83)은 일반 정보 행을 사용한다. [소지품 편집 대상](../../crates/aihack-runtime/src/adapter/field/journal.rs#L167)에 공개 상태 문구는 있으나 전용 상태 필드가 빠졌다. [Classic](../../apps/aihack-tui/src/tui/directory.rs#L55)과 [Desktop](../../apps/aihack-desktop/src/Directory.tsx#L65)은 상태 검색어를 해당 필드에만 대조한다.

[GP-8의 공개 상태 기준](../../designs.md#L503)을 소지품 편집 행에도 적용한다. 펫·외형·메모에 물품 상태를 임의 부여하지 않는다. 실제 공개 상태와 반대인 별칭을 붙여도 필터는 물품 상태만 사용해야 한다. 미상·0건·취소·편집 대상을 양 UI에서 비교한다. 증거는 call.txt, filter.txt, rows.log다.

## 3. Pass 2 · 복원과 검증 품질

### A87-DBG-01 · 미방문 층 메모의 표시 기준 불일치

**담당 저장 검증·사전 조회.** [NH004](../gameplay/GP-13.md#L11)는 미방문 층 비공개를 요구한다. [기존 분기 시험](../../tests/gp13.rs#L118)은 방문하지 않은 다른 분기 첫 층에 메모를 직접 추가하고 저장·복원 여부를 확인한다. 이번 독립 시험에서 생성한 cases/levels.json은 Main 1의 탐험·기억이 97칸, Mines 1은 둘 다 0칸이고 턴은 0이다.

- [Overview](../../crates/aihack-runtime/src/adapter/field.rs#L577)는 Main 1만 표시한다. [Annotate](../../crates/aihack-runtime/src/adapter/field/journal.rs#L149)는 두 UI에서 `Mines 1 · 기록`도 표시했다. [검증기](../../crates/aihack-runtime/src/adapter/field/journal.rs#L53)는 중복과 층의 존재만 검사한다.
- **한계** · 메모가 삽입된 통제 저장의 복원 경계다. 새 캠페인에서 정상 편집만으로 미방문 층을 선택하거나 메모 없이 숨은 지도를 알아내는 경로는 확인되지 않았다.
- **권고** · 실제 방문 여부의 공통 판단 기준을 정해 두 조회 화면에 적용한다. 일치하지 않는 기존 메모를 임의 삭제하지 않는다. 정상 방문한 같은 깊이의 다른 분기 왕복과 미방문 메모 사본을 따로 검증한다. rows.mjs의 최초 진단은 생략된 탐험 배열을 읽다 중단했고, 빈 배열로 처리한 후 실제 화면을 재검사했다.

### 감사 86 후속과 나머지 J 항목

|항목|독립 결과|
|---|---|
|A86-DBG-01|[취소 단언](../../apps/aihack-desktop/tests/gp12-audit85.mjs#L81)의 실제 코드를 추출했다. 정상 쌍만 통과하고 양쪽 배열 누락·한 줄 변경·턴 변경·리비전 변경을 모두 거절했다. 실창 10개 결과 저장이 GP-12 시정 기준과 일치한다. A85-IMP-01·02 종결 유지|
|NH004·008|한글 정규화, 중복 이름, 잘못된 문자·길이·토큰 거절, 두 미감정 외형의 공유 별칭과 개체명 분리, 감정·분할·합산·소멸 회귀 통과. 위 네 지적은 별도로 남긴다.|
|NH012 Conduct|새 판·구판의 과거 미상, 가방·발밑 식사, 직접·접두 처치와 펫·귀속 없는 독 피해 구분, 재생 후 기록 대조 통과|
|NH026·090·091|제품 연혁과 M 분리, 상세·단축 버전 및 패키지 정보 일치. 0.3.0 공개일은 [변경 이력의 태그 설명](../../CHANGELOG.md#L140)에 근거한다.|
|NH042·128|키 충돌·해제·초기화·잘못된 배정 복구, Search 실행과 Fire 사전 진입, 조합·Ctrl·반복 억제 및 판별 저장 대조 통과|

## 4. Pass 3 · 공개 범위와 재생

- Desktop의 한글 메모·장검 이름·펫 이름과 키가 있는 0턴 저장은 Classic 재저장과 바이트가 같았다. 메모 끝에 2만 추가한 Classic 저장은 Desktop에서 다시 열어 `동쪽 위험2`를 확인한 뒤 재저장해도 같았다. SHA-256 앞 12자는 각각 `e6a123394090`, `12d62df8bb34`다.
- 최종 Headless 실행파일에서 개인 기록이 있는 저장으로 2턴을 진행해 명령열을 내보냈다. journal과 자동 획득 설정을 제거한 구판 형식 사본에서 --replay-all로 재생했다. 두 결과의 규칙 해시는 `32d3aa8de31b5b7e`로 같고, 개인 문구·설정이 표준 출력·오류·보고서·재생 파일에 없었다. 두 명령열은 바이트까지 같았다. 원래 게임에는 기록이 보존됐고 구판 사본에는 이전되지 않았다.
- 개인 데이터는 게임 저장 파일과 감사 입력 사본에 평문으로 남는다. 사용한 이름은 시험용이다. A87-DBG-01은 사전 내부의 다른 층 표시 문제로 분류한다. AI 관측·M으로 개인 문구가 전달되는 현상은 시험 범위에서 발견하지 못했다. 신규 Accepted Risk는 없다.

## 5. 실행과 보존

Rust 통합 **204/204** 통과. GP-13 11건을 포함한 첫 묶음 145건과 headless_policy·v04_p4·v04_p7 59건이다. 자식 프로세스 1건은 중복 제외했다. Desktop GP-13 정규 1건 및 GP-12 취소 10건, Classic ConPTY 저장 교환, 타입 검사, git diff --check가 통과했다. 추가 화면 비교에서는 §2·3의 차이가 관찰됐다. 콘솔 비교 스크립트의 정상 종료는 자료 수집 성공을 뜻한다.

[GP-13 재현 절차](../gameplay/GP-13.md)를 따랐다. 독립 자료는 `target/v04/gameplay/GP-13/audit87/`에 있다. 변경 전 증거를 보존하고 새 배치와 폴더에서 재현한다.

~~~powershell
$a = 'target/v04/gameplay/GP-13/audit87'
$id = "gp13-$([guid]::NewGuid())"
$out = "target/v04/gameplay/GP-13/$id"
New-Item -ItemType Directory -Path $out | Out-Null
Copy-Item "$a/cases" $out -Recurse
Copy-Item "$a/classic.rs","$a/width.rs" $out
foreach ($n in 'tty','width') {
  (Get-Content "$a/$n.ps1" -Raw).Replace($a,$out) | Set-Content "$out/$n.ps1" -Encoding utf8
  & "$pwd/$out/$n.ps1"
}
$env:CARGO_TARGET_DIR = "$PWD/target/v04-desktop"
$env:AIHACK_TEST_BATCH = $id
node "$a/rows.mjs" "$PWD/$out"
~~~

부가 근거는 classic.log·width.log·rows.log, mutation.log, native.log·back.log, privacy.log와 verify.log다. 실창 화면·저장은 `target/v04/P8/webview/gp13-audit87*`에 있다. 보존본 `.antigravity/archive/20261216-eec04391f8bb-GP13-Audit87/evidence.zip` 136파일의 SHA-256은 `5a621d7a1b177f0936d50888dc93abc43896cbd98382ca00a83588d1356c0bb9`다. 압축 검사와 바이트 대조를 마쳤다.

별도 release 재빌드, P6 전체·P9 전체 양방향 실창 릴레이 및 다른 OS는 제외했다. 물리 키보드·마우스·NumLock·OS IME는 미실시·비차단이다.

## 6. 최종 판정과 Coder Handoff

**GP-13 HOLD.** A87-IMP-01이 차단 항목이다. 나머지 세 건은 같은 명명·조회 경로를 시정할 때 함께 보완하고, 이관하면 담당 단계와 검증 조건을 남긴다. GP-1~12 PASS, CAT 아이템 N 23·F 23·연동 18과 A50-CAT-01 별도 HOLD는 유지한다. GP-14는 독립 재감사 통과 후 진행한다.

~~~text
docs/audit/audit_report_87.md를 현행 spec·GP-13·GP-8_14_design.md와 실제 코드에 대조하세요.
A87-IMP-01은 양 UI의 name → Discoveries 오진입과 name 미지원 안내입니다. call과 동일한 편집 경로로 연결하세요.
Classic 80열의 한글 별칭 잘림, Call의 물품 상태 검색, 미방문 층 메모의 Annotate·Overview 표시 차이도 보고서의 대조군으로 확인하세요.
문서에 기준을 먼저 기록하고 실패·성공 회귀와 저장·재생·개인 정보 분리 증거를 남기세요. A86-DBG-01 종결을 유지하고 GP-13 재감사를 요청하세요. GP-14는 보류합니다.
~~~
