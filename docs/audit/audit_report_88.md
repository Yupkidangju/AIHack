# AIHack 감사 88 · GP-13 독립 재감사 #1

2026-12-16 19:03 KST · Windows x64 · HEAD `eec04391f8bb0f8bc621acfed170a744b46eb6be` 위 감사 시작 작업본

**GP-13 PASS. [감사 87](audit_report_87.md)의 HOLD를 해제한다.** 기존 Major 1건과 Minor 3건을 종결한다. 신규 차단 항목은 없다. GP-14는 별도 착수 지시 후 진행 가능하다. 자연 공급 최종 판정과 릴리즈 승인은 별도다.

|원래 ID · 재감사 #1|판정|독립 근거|
|---|---|---|
|A87-IMP-01 · NH008|Major · Verified|Classic과 Desktop에서 name과 Call이 같은 편집 목록을 연다. name 미지원 표기가 사라졌고 Discoveries와 제외 항목은 유지됐다.|
|A87-IMP-02 · NH008|Minor · Verified|한글 끝 글자 타·파가 60·80·100열 Call·Inventory 12프레임 모두에서 잘림·중복 없이 구별됐다.|
|A87-IMP-03 · NH008|Minor · Verified|반대 상태를 별칭으로 붙인 장검도 실제 공개 상태만 검색됐다. 미상 완드의 편집·취소·재개 확인|
|A87-DBG-01 · NH004|Minor · Verified|미방문 메모는 두 화면에서 숨기고 저장 원본은 유지했다. 정상 방문한 두 분기의 메모는 329턴 재개 후 모두 표시됐다.|

## 1. 대상과 기준

[감사 87 §2·3·6](audit_report_87.md), [시정 계약](../gameplay/GP-13.md#L81), [spec](../../spec.md#L1050), [화면 기준](../../designs.md#L529), [명령 전환 규칙](../gameplay/GP-8_14_design.md#L113) 및 [로드맵](../GAMEPLAY_EXPANSION_ROADMAP.md#L62)을 기준으로 AGENTS.md §4·16과 AI_AUDIT_DOC_STANDARD.md §3.1·7~9·16을 적용했다.

감사 87 당시 기존 변경 17파일의 이전 해시를 before.zip 및 p6-before.rs와 대조했다. 검증 입력 해시 147개, 시정 증거 138파일, 감사 87 ZIP 136파일이 일치했다. 과거 실패 표본을 별도 폴더로 복사하고 현재 라이브러리에 원래 검사 코드를 다시 연결했다. 해시가 일치하는 Classic·Desktop·Headless Windows release 실행파일을 사용했다. 제품 소스·테스트·설정·구현 문서는 변경하지 않았다.

## 2. Pass 1 · 명령 진입과 공개 상태

**A87-IMP-01** · [공통 Call 등록](../../crates/aihack-runtime/src/adapter/field/journal.rs#L158)에 name이 명시적 별칭으로 들어갔다. [미지원 목록](../../crates/aihack-runtime/src/adapter/field.rs#L1361)에서 해당 항목만 빠졌다. 감사 87의 classic.rs와 rows.mjs에서 기존 Discoveries 오진입이 해소됐다. Desktop의 name과 Call 대화상자 전체 문구가 같았다. [정규 실창 회귀](../../apps/aihack-desktop/tests/gp13.mjs)는 대소문자 변형, 기존 Discoveries 진입과 shell 제외, 취소·편집·저장 재개까지 확인했다.

**A87-IMP-03** · [소지품 편집 행](../../crates/aihack-runtime/src/adapter/field/journal.rs#L167)에 공개 BUC 필드가 연결됐다. Classic·Desktop 모두 long sword와 long sword Uncursed가 같은 장검 a를 찾았다. 추가 Desktop 실창에서 그 장검에 Cursed라는 별칭을 붙여도 long sword Cursed는 0행, long sword Uncursed는 1행이었다. 빈 입력으로 삭제한 뒤 원래 표시가 돌아왔고 턴 0·RNG 추출 0을 유지했다.

미상 표본은 BUC?로 완드 f만 선택됐다. 편집 취소 후 이전 값 유지, 새 이름 확정 후 저장에서 원 개체명만 변경, 재개 후 새 이름 표시를 확인했다. 실제 미감정 종류가 공개되지 않았다. 펫과 외형 행은 상태 비해당이다.

## 3. Pass 2 · 폭과 복원 경계

**A87-IMP-02** · [Classic 분할 함수](../../apps/aihack-tui/src/tui/directory.rs#L6)는 자소와 표시 열을 기준으로 선택 표시와 이어 쓰기 기호까지 계산한다. 대상 행의 첫 줄은 제자리에 두고 [나머지는 목록 뒤](../../apps/aihack-tui/src/tui/directory.rs#L363)에 표시한다. 원래 두 12자 이름을 저장한 one.json·two.json으로 대조했다.

|Classic 24행 화면|감사 87 Inventory|감사 88 Inventory·Call|
|---|---|---|
|60열|구별 가능, 이어지는 글자 중복|두 이름을 각각 정확히 한 번 표시|
|80열|끝 글자 누락으로 동일 화면|타와 파가 각 이어지는 줄에 보임|
|100열|구별 가능|두 이름 온전하게 표시|

감사 87의 width.rs가 출력하는 alias_present는 공백만 제거하므로 줄바꿈과 `...`가 들어가면 false가 된다. 원본 프레임을 그대로 보존하고, verify.py에서 줄 구분과 표시 기호를 제거한 후 이름 전체와 각 글자의 등장 횟수를 확인했다. 실제 80×24 ConPTY의 ANSI에도 Inventory의 `...타`·`...파`와 Call의 끝 글자가 남았다. 두 표본 각각 편집 취소 전후 재저장 파일이 감사 87 원본과 바이트까지 일치했다.

**A87-DBG-01** · [known_level](../../crates/aihack-runtime/src/adapter/field.rs#L469)을 [Annotate](../../crates/aihack-runtime/src/adapter/field/journal.rs#L149)와 Overview가 공유한다. 감사 87의 levels.json 사본에서 Main 1은 탐험 97칸, Mines 1은 0칸이다. 두 UI 모두 Main 1 메모만 표시했다. 재저장한 unvisited.json은 원본과 동일하고 Mines 1의 기록도 보존했다.

[실제 방문 회귀](../../tests/v04_p6.rs#L361)는 새 기사로 Main 1에서 MainNote를 입력하고 200턴에 Mines 1에서 MinesNote를 입력했다. 329턴에 복원한 뒤 두 화면 모두에서 두 메모를 확인했다. 통제 저장의 숨김과 정상 진행의 표시를 별도로 검증했다.

## 4. Pass 3 · 개인 정보와 입력 분리

- 감사 87의 한글 메모·이름·추가 키가 있는 저장을 새 Headless로 2턴 진행하고, 개인 기록과 자동 획득 옵션이 없는 구판 형식 사본에서 전체 명령열을 재생했다. 양쪽 규칙 해시는 `32d3aa8de31b5b7e`, 명령 파일은 바이트 일치했다. 개인 문구는 표준 출력·오류·보고서·재생 파일에 없었고 구판 사본으로 이전되지 않았다.
- 별칭 추가와 삭제로 사전 리비전이 두 번 증가했다. 초기 추가 시험은 만료돼야 하는 actionId까지 같은 값으로 기대해 실패했다. 교정한 alias.mjs는 이전 ID가 모두 교체됐는지 먼저 구분하고 그 외 공개 view 전체가 동일한지 검증했다. 게임 행동과 개인 편집을 구별하는 결과다.
- 기록은 의도대로 개인 저장 파일에 평문으로 남는다. 새 비공개 정보 노출이나 저장 손상은 확인되지 않았다. 감사 86의 취소 단언은 변경되지 않았으며 종결을 유지한다. 신규 Accepted Risk는 없다.

## 5. 검증 결과·한계와 재현

- Rust 통합 **151/151**. reg.log 14개 대상 150건에 정상 분기 방문 1건을 더했다. 감사 87 원본으로 실행한 GP-13 회귀 5건은 기본 표본과 중복 집계하지 않았다. Desktop 타입 검사와 git diff --check도 종료 0이다.
- Desktop 640×480의 정규 GP-13, 감사 87 원본 rows, 미상 표본, 추가 반대 상태 별칭 대조를 확인했다. Classic은 화면 버퍼와 실제 80×24 ConPTY를 사용했다.
- **실행상 한계** · 첫 ConPTY 실행은 첫 표본의 저장 2개와 화면을 확보한 뒤 자식 프로세스 종료를 기다리다 시간 초과했다. 같은 실행파일·입력·제한 시간으로 새 폴더에서 두 표본 모두 정상 종료했다. 최초 원인은 미확정이다. 최초 로그와 재시도 로그를 모두 보존했다.
- 별도 release 재빌드·P6 전 구간·P9 전체 실창 교환·타 OS는 반복하지 않았다. 실물 키보드·마우스·NumLock·OS IME는 미실시·비차단이다.

[GP-13 시정 재현 절차](../gameplay/GP-13.md#L100)와 로드맵의 Cargo 옵션을 사용했다. 다음은 추가 대조용 명령이다. 기존 폴더와 겹치지 않는 이름을 지정한다.

~~~powershell
$a = 'target/v04/gameplay/GP-13/audit88'
$id = "repeat-$([guid]::NewGuid())"
python -X utf8 "$a/native.py" $id
python -X utf8 "$a/private.py" "$id-private"
$env:CARGO_TARGET_DIR = "$PWD/target/v04-desktop"
$env:AIHACK_TEST_BATCH = "gp13-$id"
node "$a/alias.mjs"
~~~

감사 폴더는 `target/v04/gameplay/GP-13/audit88/`이다. 원래 네 반례는 classic.log·width.log·rows.log·target.log·unknown.log와 expanded/에, 추가 대조는 native.log·native-retry.log·console-retry/·opposite.log·alias.log·privacy.log·verify.log에 있다. 화면은 `target/v04/P8/webview/gp13-audit88*`에 있다. 보존 ZIP `.antigravity/archive/20261216-eec04391f8bb-GP13-Audit88/evidence.zip` 141파일의 SHA-256은 `79d9a6ca0b474260c2c224e736569b602f959cdc0a412797a7ad7fb99666749e`다. 압축 검사와 원본 바이트 대조를 마쳤다.

## 6. 최종 판정 및 Coder Handoff

**GP-13 PASS · GP-1~13 통과 유지.** GP-14에서는 특수 능력 7개, CAT-06·11·12·16·22의 잔여 연동과 CAT-24 DemiLich를 검증한다. 아이템 N 23·F 23·연동 18의 기존 독립 판정은 유지한다. A50-CAT-01 전체 HOLD와 릴리즈 결정은 별도다.

~~~text
docs/audit/audit_report_88.md를 현행 spec·GP-13 계약·실제 코드와 대조하세요.
GP-13 PASS와 A87-IMP-01·02·03, A87-DBG-01 종결을 로드맵·기능표·인계서에 반영하세요.
GP-14는 별도 착수 지시 후 docs/gameplay/GP-14.md에 I 7행과 CAT-06·11·12·16·22의 연동, CAT-24 조우·효과·연동의 개별 기준을 먼저 정리하세요.
GP-1~13 및 기존 CAT 판정을 보존하고 새 증거와 전체 집계를 분리해 독립 감사를 요청하세요. 릴리즈는 별도 판정입니다.
~~~
