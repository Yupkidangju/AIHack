# GP-3 · 명령과 대상·방향 선택

2026-12-15 KST · Windows x64 · [단계 계약](../GAMEPLAY_REWORK_ROADMAP.md#L73) · [인계서](../CODER_HANDOFF_GAMEPLAY_REWORK.md) · [공통 세션](../V04_P7_SESSION.md)

## 인수와 목적

[재감사 65](../audit/audit_report_65.md)에서 GP-2 PASS와 A64-IMP-01·A64-DBG-01 종결을 확인했다. 침지는 [영향 수량](../../crates/aihack-runtime/src/systems/dip.rs)과 재료 한 개를 구분한다. [Apply](../../crates/aihack-runtime/src/session.rs)는 턴 진행 전에 직접 결과 메시지를 연결하며 저장은 대응 전이만 추가 허용한다. fix64 입력 70개와 감사 65 ZIP의 해시를 대조했다. HEAD eec04391f8bb0f8bc621acfed170a744b46eb6be 위 변경분·미추적 입력 및 실행 파일 64개를 target/v04/gameplay/GP-3/run1/before.zip에 보존했다. SHA-256은 08ed2a74d5f05fcedd4504fcd802ed94b270eda0e9cf20541570131aaa73f73e다.

같은 공개 행동을 선택한 경우 두 UI에서 실행 대상·비용·결과가 같아야 한다. 입력이 항목 하나로 좁혀진 뒤에도 필수 대상이나 방향 선택은 건너뛰지 않는다. 게임 규칙·저장 스키마·RNG·AI 후보 제한·직업과 장비 정책은 유지한다. GP-4의 루팅 정책 변경은 제외한다.

## 전체 명령 전이표 · 구현 전 대조 및 목표

[엔진 44종](../../crates/aihack-core/src/action.rs)을 한 번씩 분류했다. Classic은 [키](../../apps/aihack-tui/src/tui/input.rs)와 [메뉴](../../apps/aihack-tui/src/tui/play_menu.rs), Desktop은 [직접 키](../../apps/aihack-desktop/src/client.ts)와 [화면](../../apps/aihack-desktop/src/main.tsx) 기준이다. 화살표는 입력 단계다. C의 ?는 현재 명령군의 페이지 안에서 키·행 클릭으로 진입한다. D의 ? 및 Actions는 검색 가능한 완성 행동 행을 제공한다. 일반 Read·Zap에 지정 감정·소원 후보가 있으면 해당 선택을 거친다. 표의 ‘목록’은 이 경로이며, ‘행’은 가방에서 해당 물건을 선택한 뒤의 진입이다. 후보가 없는 경우에는 실행하지 않는다. 지도·생성·종료·복원 질문은 별도 화면이다.

|CommandIntent|Classic 직접 키·선택|Desktop 직접 키·선택|목록·개별 행·차이|
|---|---|---|---|
|StartCampaign|생성 → Enter 또는 1~9 등 직업 키|생성 → Enter·1~9 또는 Class → 시작|타이틀·생성 전용|
|StartCampaignWithBuild|생성 → 직업·종족·성향 → 확정|선택폼 → 시작|허용 조합, Desktop 저장 불가 확인 유지|
|EnterBranch|B|B|목록, 현재 분기|
|Wait|점·5·현재 칸|점·5·현재 칸|목록. 생성 화면 0은 별도 Legacy 시작|
|Quit|Q → 확인|Q → 타이틀 확인|두 UI의 종료는 엔진 사망 Quit과 구분|
|Move|방향·인접 클릭|방향·인접 클릭|C 지도, D 지도·목록. 복원 방향 질문은 이동과 구별|
|Search|s|s|목록·버튼|
|Kick|K → 방향|K → 방향|목록|
|Open|o → 방향|o → 방향|목록|
|Close|c → 방향|c → 방향|목록|
|Pickup|쉼표 → 복수면 번호|쉼표 → 복수면 번호|목록·발밑, 첫 대상|
|PickupItem|쉼표 → 추가 번호|쉼표 → 추가 번호|공개 Pickup 묶음, 추가 대상|
|Drop|d → 물건|d → 물건|목록·행|
|Throw|t → 물건 → 방향|t → 물건 → 방향|목록·행|
|ShowInventory|i → 문자 → 행동|i → Pack → 행|D 패널 열기는 로컬, 목록의 Inventory는 엔진 무턴 명령|
|Wield|w → 물건|w → 물건|목록·행|
|Wear|e → 물건|e → 물건|목록·행|
|PutOn|P → 장신구|P → 장신구|목록·행|
|RemoveRing|T|T|목록, 엔진의 해제 우선순위 유지|
|TakeOff|x → 칸 번호|x → 장착 문자|목록·행은 실제 점유 슬롯|
|Buy|$ → 상품 번호|목록 → 상품|구매 전 공개 이름·가격 사용|
|Sell|$ → 소지 문자|목록·행|동일 문자 결과|
|Quaff|q → 물약|q → 물약|목록·행|
|Eat|f → 음식|f → 음식|목록·행|
|Zap|z → 완드 → 방향|z → 완드 → 방향|목록·행, 소원 선택 별도|
|Read|r → 읽을 물건|r → 읽을 물건|목록·행. 감정 대상 후보가 있는 경우 다음 행 우선|
|Identify|r → 감정 두루마리 → 대상|r → 감정 두루마리 → 대상|목록·행. 미확인 두루마리로 종류를 추정하지 않음|
|Offer|O → 물건|O → 물건|목록·행|
|Cast|Z → 주문 → 필요 시 방향|Z → 주문 → 필요 시 방향|C 주문 목록, D Spells와 완성 명령 목록|
|Pray|p|p|목록·위험 표시, 불가 시 무턴|
|Apply|a → 도구 → 필요 시 방향 또는 현재 위치|a → 도구 → 필요 시 방향 또는 현재 위치|목록·행, 방향 없는 도구는 선택 시 확정|
|ContainerPut|C → 용기 → 물건|목록·넣을 물건 행|공개 용기·소지품 조합|
|ContainerTake|C → 용기 → 번호|C → 내용물 행|목록·현재 takeActionId|
|Dip|v → 원본 → 대상 문자 또는 0|v → 원본 → 대상 문자 또는 0|목록·행, 0은 허용된 지형|
|Engrave|E → 도구 또는 0 → 문구|E → 도구 또는 0 → 문구|목록·도구 행, 0은 손가락|
|Drink|g 또는 q → 0|g|목록, 물약 문자와 구분|
|Invoke|V → 유물|V → 유물|목록·행|
|Enhance|X → 기술|X → 기술|목록, 사용 가능 후보만 실행|
|Chat|m → 방향|목록 → 방향|현재 공개 상대|
|Pay|D 또는 $ → 지불|목록|Classic ? 안에서는 !|
|Wish|z → 확인한 소원 완드 → 선택|z → 확인한 소원 완드 → 선택|목록·행, 공개된 소원만|
|Descend|>|>|목록, C ? 안에서 D|
|Ascend|<|<|목록, C ? 안에서 U|
|AcknowledgeMore|더보기 확인·복원 질문 취소|Continue·Cancel|복원된 엔진 질문의 응답은 로컬 Esc와 구분|

### 화면에서만 처리하는 입력과 세션 조작

|작업|Classic|Desktop|전이·실행 경계|
|---|---|---|---|
|조사|지도 위 마우스 이동·먼 칸 클릭|I 또는 조사 버튼 → 방향·클릭 → Esc|관측 가능한 칸 설명만 변경|
|발밑 보기|발밑 안내와 획득 메뉴|Underfoot 영역|보기는 무턴. 획득을 선택하면 Pickup 절차|
|가방·행|i → 현재 페이지 문자·클릭 → 명령. 옆 패널은 표시된 기본 행동만|i 또는 Pack → 행 → 명령|왼쪽의 i는 ShowInventory. 행을 선택한 뒤 원본을 다시 묻지 않음|
|주문 탭|Z로 주문 목록|Spells → 실패율·완성된 시전 행|탭 열기는 조회. Z의 시전 절차와 구분|
|목록 탐색|? 또는 All, PgUp·PgDn·이전·다음·휠|? 또는 Commands·Actions, 검색·Tab|Classic 현재 페이지 안에서만 키가 유효. 방향 질문에서는 PgUp·PgDn이 대각선|
|검색·정렬|문자와 페이지 사용|Pack 정렬·Filter·Filter commands|검색 중 문자와 숫자는 입력창 전용. 패널 검색의 Enter는 첫 활성 행에 초점. 모달의 비어 있지 않은 검색 결과가 하나면 Enter로 해당 행 선택|
|초점·취소|Tab·BackTab, 로컬 메뉴 Esc|패널 선택, 모달 Esc, 패널 검색 Esc|모달은 호출 위치, 패널 검색은 지도 복귀. 누른 채 넘어간 키로 다음 단계 확정 금지|
|확대·축소|창 크기에 따른 지도 재배치|휠·+·−·배율 초기화|카메라만 변경|
|기록|M → 페이지|M 또는 History|당시 공개 이력 열람|
|안내|하단 조작 안내·?|Field guide·Map legend|조회와 행동 행을 구분|
|타이틀·종료|Q → 확인 → 종료|Q → 확인 → 타이틀|호스트 경계. 엔진 Quit과 별개|
|저장|S → 빠른 저장|S 또는 저장 버튼 → 슬롯 선택 필요 시 확인|저장 중 재입력 차단. 슬롯 보호·충돌 처리 유지|
|불러오기|L → 빠른 복원|L 또는 불러오기 → 슬롯 → 게임 중 확인|성공 시 이전 후보 폐기. 복원된 질문이 지도보다 우선|
|진단·선택 AI|F9 또는 ? 안의 F. 활성 구성에서 G·A·J, 응답별 Y·N·R|AI 탭은 비활성 안내|이 단계에서 모델 호출·제안 실행은 검증하지 않음|

위 표는 경로 조사다. 아래 실행 대조에서 명시한 조합만 실측했다. 전체 명령은 양 UI의 공통 엔진 계약을 분모로 삼았다. 원작 전체 대응표는 GP-7에서 다룬다.

## 추가 대조 기준 · 11:49 KST

현재 칸 클릭은 [Desktop 지도 계약](../V04_P8_DESKTOP.md)과 위 Wait 행대로 일반 Playing에서 두 UI 모두 대기 1회로 맞춘다. Classic 마우스 이동과 먼 칸 클릭은 조사로 남긴다. [방향 질문 계약](../../designs.md)에 따라 도구로 문과 상자를 함께 조작할 수 있을 때 현재 위치는 점으로만 고른다. 5·NumPad5는 대기·도구 실행 모두 금지한다. 입력 경로를 각각 실패 회귀로 먼저 확인한다.

## 작업 기준과 순서

1. 의심 경로를 먼저 실패 회귀로 확인한다. Desktop의 r은 Read만, z는 Zap만 모아 Classic의 감정·소원 분기와 다를 수 있다. v·a·E와 주문은 원본과 최종 대상이 섞이거나 같은 문자를 반복할 수 있다. Classic의 개별 물건과 전체 목록에서도 같은 경계를 확인한다.
2. 공개 후보 생성에서 이미 아는 대상 문자·선택 단서만 전달한다. 새 내부 상태는 UI에 한정한다. 레이블을 파싱하거나 원시 개체 번호로 명령을 조립하지 않는다. 시야·지식·실제 처리 판단은 Rust에 둔다.
3. Playing → 명령 → 원본 → 대상 또는 방향 → 현재 후보 하나 제출 → 최신 화면. 필요 없는 단계만 생략한다. 단계당 입력 하나, Enter는 초점 행, 검색 중 문자는 검색 전용이다. Esc는 제출 없이 닫고 유효한 호출 위치로 복귀한다. 이전 프레임·세션 선택은 폐기한다. GP-1의 숨은 지도, 탭, 반복 보호와 GP-2의 이력 계약을 보존한다.
4. 시드 42와 별도 통제 저장에서 같은 명령의 키·클릭·행과 대조군을 비교한다. 취소 전후 턴·RNG·리비전·요청, 실제 사용 대상·방향과 수량, 후속 저장·재개를 확인한다. 이전 ID·중복 요청 거절과 빠른 문 개방, GP-1·2 및 P6·P9를 영향 범위에서 검증한다. 결과와 제한을 이 문서에 추가한 후 독립 감사를 요청한다.

## 수정 전 재현과 선택 경로

추가 점검 기준 · 11:56 KST. gp1-a62-resize-without-key가 전체 실행에서 실패했고 단독 실행에서는 대기 직후 초점이 BUTTON이었다. 가방 전환의 예약된 초점 변경이 같은 프레임에서 처리한 검색 종료를 덮는지 검사한다. i → 검색 초점 → Esc 직후와 다음 프레임 모두 지도 초점과 미제출을 요구한다.

증거는 저장소 기준 `target/v04/gameplay/GP-3/run1/`에 있다. N은 통상 생성, F는 통제 저장이다. 2026-12-15 Windows x64, 0.4.0 개발판, 시드 42. 처음 실행한 red-desktop.log에는 타이틀에서 불필요하게 불러오기 확인을 기다린 검사 오류가 있다. 타이틀과 기존 세션을 구분한 red2.log를 판정에 사용했다. 제품 수정 전에 두 번 모두 같은 이전 Desktop 0775a7309d490503에서 실행했다. 아래 SHA-256은 앞 16자리다.

|경로|수정 전 관측|목표와 시정|
|---|---|---|
|Classic 개별 행|red-classic.log에서 E a e는 성공하고 i a E에서 E 누락|각인에 사용할 수 있는 물건만 E 표시. 동일 도구의 문구 선택으로 연결|
|Desktop r i / z p / Z 1|red2.log에서 각각 대상 없음, 소원 대신 Zap 방향 8개, 주문 방향 창 없음|원본 문자와 지정 후보를 함께 묶는다. 시전 가능한 주문 키는 공통 Rust에서 배정|
|Desktop v j l / E a e / a n l|마지막 입력 뒤 세 경우 모두 0턴. 원본 문자를 다시 찾거나 선택 종류가 섞임|대상·문구·방향을 구별한다. 원본을 다시 묻지 않음|
|Desktop t a b / z b 1 및 검색|직접 입력 뒤 완성 명령 검색에서 Enter가 실행되지 않음. 이름 정렬 뒤 검색 Enter로 b 행에 초점이 가지 않음|검색 결과에서만 선택. 가방에서는 초점을 옮겨 확인 기회 제공|
|Classic 현재 칸|classic2.log에서 @ 클릭은 Wait가 아님. 기존 분기는 Inspect|일반 플레이에서만 점의 공개 후보를 재사용. 호버·먼 칸·질문 입력은 유지|
|Desktop 도구 선택|here-red.log, 중간 빌드 fa761389a3ff6235에서 a n 5가 1턴 소비. 방향 없음에 Wait를 배정해 숫자 5도 일치|현재 위치 후보는 문자 점만 허용. 지도에서의 Wait와 분리|

[공통 Rust](../../crates/aihack-runtime/src/adapter/view.rs)에서 선택에 필요한 targetKey와 spell을 해당 후보에만 붙인다. 저장 필드·명령 요청·행동 ID 계산·관측 가능 조건을 유지했다. [Classic 메뉴](../../apps/aihack-tui/src/tui/play_menu.rs)와 [마우스 변환](../../apps/aihack-tui/src/tui/input.rs)은 현재 관측을 사용한다. [Desktop 단계](../../apps/aihack-desktop/src/selection.ts)에서 원본별 후보를 분류하고 [이벤트 처리](../../apps/aihack-desktop/src/main.tsx)에서 현재 단계의 키·클릭을 한 번만 처리한다. [키](../../apps/aihack-desktop/src/client.ts)와 [패널](../../apps/aihack-desktop/src/Panels.tsx)의 Z와 검색 동작을 동기화했다. 명령 후보가 한 개여도 물건·대상·주문·방향은 사용자가 고른다. 같은 소지 문자가 붙은 물건 행은 그 물건에 대한 명령 키를 받는다. 개별 물건에서 시작하는 가방 행과 Classic 옆 패널의 즉시 기본 행동은 별개다.

## 행동별 대조 기록

[Classic 입력 검사](../../tests/v04_p4/gp3.rs)는 [P4 공통 재생기](../../tests/v04_p4.rs)에서 80×24 프레임의 키와 마우스 좌표를 보낸다. 직접 입력, All → 페이지 → 명령 → 원본 → 마지막 행 클릭, i → 원본 → 명령 → 대상 키를 비교한다. 시전에는 물건 행이 없다. Classic S의 quick-save.json은 원본 세션에서 동일 의도를 한 번 실행한 직렬화와 바이트 단위로 비교한다. 선택 중인 각 접두 입력의 리비전, 최종 관측과 재개 후 Wait도 확인한다.

[WebView2 실창](../../apps/aihack-desktop/tests/gp3.mjs)은 [공통 F 표본](../../apps/aihack-desktop/tests/fixtures/gp3.json.gz)을 매번 Alternate에서 읽는다. 직접 키, ? → 완성 명령 검색 → Enter, Actions 또는 Spells의 검색 결과 클릭, 해당 Pack 행 → 명령 키 → 대상 클릭을 각각 새 세션에서 실행한다. 마지막에 Quick 저장 전체의 SHA-256을 비교한다. AIHACK_GP3_COMPARE를 설정해야 Classic과의 바이트 대조도 실행된다. [추가 경계](../../apps/aihack-desktop/tests/gp3-boundaries.mjs)에는 기사 장착·해제와 현재 위치가 포함된다.

F는 Main 1 (13,5)의 Human Mage다. 시작 소지품에 i~p와 Force Bolt를 추가했다. 과적 211/105로 지도 이동 결과를 추론하지 않는다. 시작 시 지도 초점, 턴과 RNG 추출 수는 각각 0이다. 아래 F의 각 행동은 마지막 선택에만 한 턴과 RNG 1회를 쓴다. N은 기본 Knight의 Main 1 (8,4)다. 표에서 기대는 선택한 의도이며 실제는 엔진 및 Classic의 결과다. Desktop 일치 여부는 실행 결과에서 별도 판정한다.

|ID·유형|입력과 기대|실제 변화·기록|규칙 해시|저장 SHA-256 앞 16자리|
|---|---|---|---|---|
|03-01 F|r i k → i로 k 감정|bamboo wand → wand of fire. i 소모, 16→15행|3991fbf872cc23f2|e96ad04fa389cfc4|
|03-02 F|v j l → j를 l에 침지|j 희석, l 물 한 개 소비, 16→15행|ec971cfd0f779c7a|88f6f2d0319d495b|
|03-03 F|z p 1 → 첫 소원|silver dragon scale mail 획득, 16→17행|d6015e2b395c16d4|b7fd7f5ca15656f4|
|03-04 F|Z 1 l → Force Bolt 동쪽|MP 14→10, 위치 유지|457c77bbe9b163aa|a6ef749eacf5fc48|
|03-05 F|a n l → 열쇠로 동쪽 문|Closed → Locked, n skeleton key x1|1b655a84364beb1f|6dc2404bf15d4b5d|
|03-06 F|E a e → 단검으로 각인|Elbereth, a dagger x1|303e57dbf5a572f4|1bbc3b93af7f4700|
|03-07 F|t a b → a 남서쪽 투척|(12,6) 착지, 16→15행|45ae207e310b2005|0789586055afd9c3|
|03-08 F|z b 1 → b 남서쪽 발사|SouthWest, b wand of magic missile x1|c3177d0252cc7d37|6a16d288d873c90a|
|03-09 N|e b → Classic x 1 / Desktop x b 또는 b 행 해제|Body의 b leather armor x1 착용 후 해제. 턴과 RNG 각각 0→1→2|bfb716adc94dd39d → eddd0607ec0b81f4|c2c7dfc1baad642d|

check1.log에서 F 8개 모두 직접 입력과 다른 진입점의 저장이 일치했다. 원본을 고른 뒤 Esc로 취소하면 조회 전체가 같고, 지도 또는 원래 가방 행에 초점이 복귀한다. b를 누른 채 두 번 입력해도 방향 8개가 남고 별도의 Numpad1로 한 번 실행된다. 여러 감정 후보를 검색한 뒤 Enter는 초점만 이동하며 Read i 클릭은 다시 대상을 묻는다. 같은 표본을 불러온 새 세션과 다음 리비전에서 낡은 선택만 현재 헤더에 넣으면 InvalidChoice가 반환된다. 성공한 요청 전체를 재전송하면 Duplicate이며 최종 1턴·관측·리비전은 유지됐다. 요청 거절과 로컬 취소의 요청 번호 규약은 구별한다.

## 재현 명령

저장소 루트에서 기존 의존성이 준비된 Windows PowerShell을 쓴다. GP-3 검사의 저장은 별도 폴더와 WebView2의 격리 프로필에만 둔다. 출력 폴더를 새로 만들고 기존 증거 위에 쓰지 않는다. 실행 파일을 사용하는 검사가 끝난 뒤 다시 빌드한다.

~~~powershell
$env:CARGO_TARGET_DIR="$pwd/target/v04-p1"
$env:CARGO_PROFILE_TEST_DEBUG='0'
$env:CARGO_PROFILE_TEST_INCREMENTAL='false'
$env:CARGO_BUILD_JOBS='3'
$env:AIHACK_A60_DIR="$pwd/target/v04/audit60"
$env:AIHACK_A61_DIR="$pwd/target/v04/fix61"
$env:AIHACK_A44_DIR="$pwd/target/v04/P3/audit44-20261213"
$env:AIHACK_A64_DIR="$pwd/target/v04/gameplay/GP-2/audit64"
$opt=@("--config","profile.test.package.aihack-runtime.opt-level=1","--config","profile.test.package.aihack-core.opt-level=1")
$batch='gp3-'+[guid]::NewGuid().ToString('N')
$root=(New-Item -ItemType Directory -Path "target/v04/gameplay/GP-3/$batch").FullName
$env:AIHACK_GP3_CAPTURE="$root/final-pairs"
cargo test --locked @opt -p aihack --test v04_p4 --test gp1 --test gp2 --test ui_input_mapping --test ui_runtime_smoke --test audit60_remediation --test v04_p7 --test v04_p8 --test save_validation --test r8_documentation --no-fail-fast -- --nocapture
if ($LASTEXITCODE) { throw "Classic pairs" }
Remove-Item Env:AIHACK_GP3_CAPTURE
cargo test --locked @opt -p aihack-tui --test ma2_play --test tui_contract
cargo build --locked --release -p aihack-tui -p aihack-headless
if ($LASTEXITCODE) { throw "Classic build" }
$env:CARGO_TARGET_DIR="$pwd/target/v04-desktop"
$env:AIHACK_GP3_COMPARE="$root/final-pairs"
$env:AIHACK_TEST_BATCH=$batch
Push-Location apps/aihack-desktop
try {
    npm run typecheck
    if ($LASTEXITCODE) { throw "TypeScript" }
    npm run tauri build -- --no-bundle -- --locked
    if ($LASTEXITCODE) { throw "Desktop build" }
    node --test --test-concurrency=1 tests/gp3.mjs tests/gp3-boundaries.mjs
    if ($LASTEXITCODE) { throw "WebView2" }
} finally { Pop-Location }
./scripts/check-p9.ps1
~~~

공통 검사 명령은 [인계서 5절](../CODER_HANDOFF_GAMEPLAY_REWORK.md)을 따른다. Desktop 전체 재실행은 위 환경에서 새 AIHACK_TEST_BATCH로 npm run test:e2e를 사용한다. CLI와 WebView2에는 공통 기준 저장 경로를 명시한다. AIHACK_GP3_COMPARE가 없으면 Desktop 내부 경로끼리만 비교한다.

## 검증 기록

- rust.log에서 15개 대상 156건이 통과했다. 자식 프로세스 한 건을 중복 합산하지 않았다. 시드 42 P6 승천 2,135턴·8eb83194ee9e2b69, 사망 692턴·b5f96ddfe3d3e8e8을 유지했다. 승천·사망 키열이나 기존 통과 테스트의 기대값은 변경하지 않았다.
- 현재 칸 수정 후 final-rust.log의 10개 대상 130건, final-tui.log의 45건, tauri.log의 Desktop Rust 5건이 통과했다. GP-1 8건, GP-2 25건, P7 14건, 복원 질문과 동시 제출을 포함한다. 위 집합끼리 중복되는 테스트는 별개 누계로 더하지 않는다. final-fmt.log 및 final-clippy.log는 cargo fmt --all -- --check, cargo clippy --locked @opt -p aihack --test v04_p4 -- -D warnings 성공 기록이다.
- 중간 빌드 전체 실행 webview.log에서 gp1-a62-resize-without-key 실패 후 단독 resize.log는 통과했으나 wait 시점에 초점은 BUTTON이었다. race-red.log는 WebView2에서 한 프레임 안에 합성 키와 검색 초점을 배치했다. Esc 직후 Dungeon map → 다음 프레임 BUTTON을 재현했다. i·C에서 예약하던 프레임 콜백을 없애고 탭 변경이 DOM에 반영될 때 초점을 옮겼다. 이미 열린 탭은 즉시 처리한다.

- 중간 Desktop fa761389a3ff6235의 npm run test:e2e 결과는 60/61이다. 유일 실패는 gp1.mjs의 245행에서 canvas:focus 대기 시간 초과다. 이 실행 후 추가한 세 가지 경계 검사는 중간 집계에 포함하지 않았다.
- 최종 Desktop 7687947e6683dd24에서 final-web.log 20/20과 final-focus.log 7/7이 통과했다. Node 집계에는 gp3-public-selection 부모 한 건이 있다. 이전 전체 검사의 나머지 무관 경로는 재사용했다. 최종판의 전체 E2E 일괄 통과로 표기하지 않는다. 재현 시 위 빌드와 저장 경로를 유지하고 다음 두 명령에 각각 새 AIHACK_TEST_BATCH를 쓴다.

~~~powershell
node --test --test-concurrency=1 --test-name-pattern="gp3-|a60-wand|a60-equipped|a60-door-next-frame|gp1-input-ownership|gp2-equipped-history" tests/audit60.mjs tests/gp1.mjs tests/gp2.mjs tests/gp3.mjs tests/gp3-boundaries.mjs
node --test --test-concurrency=1 --test-name-pattern="gp1-a62-" tests/gp1.mjs
~~~

|확인 범위|판정 근거|
|---|---|
|03-01~09|PASS. final-pairs 아래 Classic S와 직접 엔진 저장이 모두 일치했다. Desktop은 F 8개와 N 기사 갑옷 해제 모두 표의 SHA-256과 일치했다. 기사 x는 유일한 슬롯이어도 b를 기다렸다. 항목별 전체 해시는 final-web.log에 있다.|
|03-10 F 현재 위치|PASS. Classic @ 클릭은 Wait와 리비전 일치. Desktop 지도 중앙 클릭은 같은 위치에서 Wait 1회. 도구의 n 다음 Classic 5와 Desktop 5·Numpad5는 메뉴를 유지했다. 점을 선택하면 열쇠 행동 1회다.|
|03-11 N/F 초점|PASS. 합성 순서 고정 검사에서 두 프레임 모두 Dungeon map. 기존 WebView2 검사에서 1100px 대기 직후 Dungeon map, 800px 숨김 및 재확대 시 BODY. 종전 반복은 턴 1·요청 2·리비전 1을 유지했다. 640·1023·1024px 검색 후 초점과 숨겨진 지도 보호, 문을 연 직후 다음 입력도 통과했다.|
|03-12 F 거절·복원|PASS. 최종 실창에서 InvalidChoice·Duplicate 후 원래 1회 실행 이외의 변화 없음. P7의 Stale·무턴 갱신·저장 질문 취소와 Desktop Rust의 복원 질문 재계산도 통과했다.|

### 저장 교환 및 검사 범위

최종 p9.log와 target/v04/P9/exchange-c5109f84fb124b3a8a24770446cd687d에서 Classic → Desktop → Classic 및 역순 각각 9개 체크포인트와 마지막 Wait 재생을 확인했다. 9턴 규칙 해시는 c4b9af6fcde988df, RNG 추출 수는 10이다. landing·terminal·V1·V3의 열기와 다시 저장, distant·duplicate·private·range·truncated·V2의 원본 보존과 거절을 확인했다. 빌드 그래프 대조도 통과했다. PowerShell에서 Export-Csv의 NoTypeInformation은 불필요하다는 경고가 있었고 입력 CSV가 생성됐다.

최종 타입 검사와 Prettier, 문서 검사 14건과 git diff --check가 통과했다. Git은 일부 LF의 향후 CRLF 변환을 안내했다. 44종 대조는 action.rs의 CommandIntent 선언 순서와 표 첫 열을 비교했다. 역할·시드·장치의 모든 조합이나 44종 각각의 모든 진입점을 실기로 실행한 것은 아니다. 전체 워크스페이스와 원격 CI, 설치 패키지·배포는 이번 확인 범위에 들지 않는다. 101/103키 실물 및 NumLock 하드웨어는 사용자 결정대로 미실시·비차단이다.

## 변경 파일과 증거 범위

기준 HEAD에서 유지한 기존 미커밋 입력과 이번 변경을 구분했다. 작업 전과의 차이는 아래 25개이며 파일별 전체 경로와 해시는 inputs.json에 남긴다.

- 공통 Rust 2개 · crates/aihack-runtime/src/adapter.rs 및 adapter/view.rs
- Classic 4개 · apps/aihack-tui/src/tui의 input.rs·play_menu.rs, tests/v04_p4.rs와 v04_p4/gp3.rs
- Desktop 8개 · apps/aihack-desktop의 package.json, src의 client.ts·main.tsx·Panels.tsx·selection.ts, tests의 gp3.mjs·gp3-boundaries.mjs·fixtures/gp3.json.gz
- 문서 11개 · spec.md, designs.md, DESIGN_DECISIONS.md, IMPLEMENTATION_SUMMARY.md, README.md, CHANGELOG.md 및 docs의 V04_P7_SESSION.md, V04_P8_DESKTOP.md, GAMEPLAY_REWORK_ROADMAP.md, CODER_HANDOFF_GAMEPLAY_REWORK.md, gameplay/GP-3.md

최종 실행 파일은 Classic 1170dbb59bedbb47, Desktop 7687947e6683dd24, Headless 419590165d5aed5d이다. final-exe.csv에 전체 SHA-256을 기록했다. 화면은 target/v04/P8/webview/gp3-final의 gp3-identify.png 및 gp3-row-zap.png다. gp3-regression은 중간 실행, gp3-gp1-final은 마지막 창 크기 대조다. 프로젝트 로컬 보존본은 `.antigravity/archive/20261215-eec04391f8bb-GP3/evidence.zip`이다. 원래 감사보고서·코더 시정 원문과 이전 증거는 수정하지 않았다.

## 인계 · 2026-12-15 12:09 KST

**최초 GP-3 코더 검증 시점의 기록.** 이후 감사 66에서 아래 두 건이 발견됐다. GP-4는 독립 감사 PASS 이후 착수한다. 후속 지적이 있으면 해당 경로와 연결된 경계만 재시정한다. 별도 릴리즈 판정은 하지 않았다.

### 독립 감사 요청 · 다음 번호 66

~~~text
D:\rust\AIHack에서 AGENTS.md와 AI_AUDIT_DOC_STANDARD.md에 따라 GP-3만 독립 감사해 주세요. 제품 코드와 이전 감사 원문을 유지하세요.
docs/GAMEPLAY_REWORK_ROADMAP.md, docs/CODER_HANDOFF_GAMEPLAY_REWORK.md, docs/gameplay/GP-3.md 및 target/v04/gameplay/GP-3/run1/inputs.json을 현재 작업본·실행 파일과 대조하세요.
감사 65의 GP-2 PASS 및 A64 두 건 종결을 기준으로 44종 전이표와 9개 행동의 직접 키·목록·개별 행·클릭 결과를 확인하세요. 지정 감정과 미확인 두루마리, 소원과 일반 완드, 원본 문자와 방향, 도구 5 및 점, 현재 칸 클릭을 대조하세요.
검색·정렬 후 Enter, Esc 직후와 다음 프레임 초점, 축소·복귀와 반복, 빠른 문 개방, 과거 세션·리비전 ID와 중복 거절, 저장 복원 질문과 P9 양방향 재개를 독립 확인하세요. 실물 키보드는 미실시·비차단으로 유지하세요.
감사보고서 66에 판정·실제 확인 범위·증거와 복사 가능한 코더 인계문을 남겨 주세요. GP-4는 이번 범위에서 제외합니다.
~~~
## 감사 66 시정 · 2026-12-15

[감사 66](../audit/audit_report_66.md)에서 GP-3 HOLD. spec.md의 필수 선택 완료 전 미제출, designs.md의 취소 후 초점 복원과 ADR-0048의 현재 후보 기준을 적용한다. 기존 작업본의 관련 파일과 실행 파일은 target/v04/gameplay/GP-3/fix66/before.zip에 보존한다.

1. A66-IMP-01. Classic 옆 패널이 열쇠를 direction None으로 고정한다. 140×60 실제 행 클릭을 실패 회귀로 고정한다. 직접 키·i 행·패널이 같은 공개 Apply 후보를 사용하도록 한다. 혼합·방향 전용·현재 칸 단독·후보 없음과 감정 두루마리를 구분한다. Esc·5 미제출, 점과 동쪽의 명시 선택을 대조한다.
2. A66-DBG-01. Desktop Modal은 호출 요소의 DOM 연결만 검사한다. 같은 폭과 1024→1023, 1200→800에서 Esc와 닫기 클릭을 대조한다. 호출 행이 보이면 우선 복귀하고 실패하면 보이는 지도, 아니면 활성 탭으로 복구한다. 취소 후 종전 반복은 무효이고 새 키는 한 번만 실행해야 한다.
3. 기존 GP-1·2와 선택·저장 회귀를 확인한다. 규칙과 저장 형식은 유지한다. GP-4는 독립 재감사 통과 전 보류한다.
### 수정 전 결과

run1의 입력 72개를 원본 보존 시점 기준으로 대조했다. 감사 66 ZIP SHA-256은 b4ca34d4dda6c501266682d4403853b8c1757273f2df343b7454c7a3addb0c38이다. red2.log의 Classic (98,30) 클릭은 None을 제출해 1턴이 됐고 방향만 있는 열쇠도 선택 메뉴 없이 Inspect로 갔다. 후보가 전혀 없을 때는 기존 Inspect 초점 이동이 정상이라 첫 검사 기대값을 수정했다. ui-red.log와 ui-red-wait.log에서 넓은 대조군은 n, 축소 네 조합은 BODY였다. 통제 저장이 과적이므로 차단된 이동을 미제출로 오인하지 않도록 새 입력·반복 대조는 대기 Numpad5를 사용한다. spec.md의 필수 선택 규칙과 공개 후보 계약은 그대로 유지한다.
### 시정 결과

- [play_menu.rs](../../apps/aihack-tui/src/tui/play_menu.rs)의 apply_candidate는 선택된 개체 ID와 같은 공개 Apply만 검토한다. 방향이 하나라도 있으면 ChooseItem, 현재 위치만 있으면 그 명령, 후보가 없으면 명령 없음으로 처리한다. [옆 패널](../../apps/aihack-tui/src/tui/input.rs), 직접 a, i 개별 행과 [가방 문자 처리](../../apps/aihack-tui/src/tui/mod.rs)가 이를 공유한다. [검사](../../tests/v04_p4/gp3.rs)는 140×60 실제 렌더링 문자열로 행 좌표를 구해 마우스 입력을 전달한다. 방향 전용·단독·없음과 감정 대상 선택도 대조했다.
- [Panels.tsx](../../apps/aihack-desktop/src/Panels.tsx)는 모달 종료 후 호출 요소에 실제로 초점이 갔는지 확인한다. 실패하면 [main.tsx](../../apps/aihack-desktop/src/main.tsx)와 공유하는 visibleMap, 그다음 활성 화면 탭 순으로 복귀한다. 다음 프레임의 강제 재포커스나 키 재전송은 없다.
- Classic release F는 감사 66의 pairs/gp3.json 사본과 pty2.exe를 썼다. 140×60에서 @는 1기준 99열 31행 SGR 클릭, ^는 Esc다. 세 ANSI에서 Choose direction과 Here·East가 함께 보였다. @5^S는 0턴·RNG 0이고 무입력 S와 전체 바이트 일치(8719869fe8ef57d5). 원래 압축 공백 없는 입력 JSON은 저장 시 들여쓰기가 바뀌므로 파싱한 전체 내용도 비교했다. @.S는 상자(7df56e370ed83e2f), @lS는 동쪽 문(6dc2404bf15d4b5d)으로 각각 1턴·RNG 1이며 감사 66의 직접 키 대조 저장과 바이트 일치했다. 첫 @.S에서 저장 대기 시간이 초과되어 해당 실행은 판정에서 제외하고 같은 드라이버와 키로 새 폴더에 재시도했다. 재시도 중 빈 인자를 보낸 대조 실행도 제외했다. 변경 전후 증거는 red2.log, green.log, classic-compare.json, pty-cancel·pty-control·retry-east·retry-here에 있다.
- [실창 회귀](../../apps/aihack-desktop/tests/gp3-boundaries.mjs)는 시드 42 Mage 표본의 n 행 → a에서 열쇠 방향 선택을 열었다. 1200 유지 시 원래 n, 1024→1023과 1200→800은 canvas로 돌아왔다. Esc와 Dismiss 클릭을 각각 확인했다. 취소 전후 전체 game_view는 동일했다. 근거는 ui-red-wait.log와 ui-green.log다.
### 검증 기록 · 재감사 대기

- Windows x64 release Classic ef5791708fd46b24, Desktop 1301b0bed738bc0b. 엔진·저장 코드는 미변경이다. 기존 GP-1·GP-2 판정을 유지한다. reg.log에서 루트 11개 대상 128건(잠금 자식 제외), tui.log의 ma2_play 24건·tui_contract 21건, docs.log의 문서 14건 통과. fmt, Clippy(클래식 라이브러리와 v04_p4), TypeScript, Prettier와 git diff --check 통과. LF 변환 예고가 있었다.
- [Desktop 회귀](../../apps/aihack-desktop/tests/gp3-boundaries.mjs)의 최종판은 지도까지 숨겨진 경우 활성 Character 버튼 복귀를 확인했다. 지도 숨김 중과 취소 직후 Numpad5 반복은 전체 game_view 불변, Map 복귀 후 새 누름은 정확히 1턴·요청 1회 증가였다. web.log에서 WebView2 관련 Node 집계 22건 통과(부모 검사 포함). 9개 행동의 Classic·Desktop 결과 저장과 감사 66의 기준 저장 해시가 모두 일치했다(matched.txt). 기타 세션의 낡은 ID·중복 요청, 문 개방 직후 입력, GP-1 화면 축소 및 GP-2 장비 이력 회귀 포함.
- 재현은 위 GP-3 Cargo 환경에서 AIHACK_GP3_CAPTURE를 비어 있는 새 경로로 지정한다. 루트 대상은 v04_p4, gp1, gp2, v04_p7, v04_p8, v04_p9, save_load, save_validation, audit60_remediation, ui_input_mapping, ui_runtime_smoke다. 상세 입력은 gp3_a66 두 검사와 gp3-a66-cancel-after-resize를 참조한다. ConPTY는 감사 66 §10과 같은 pty2.exe를 사용하고 매번 별도 p9-sandbox 폴더를 만든다. WebView2는 위 새 저장 경로를 AIHACK_GP3_COMPARE로 지정하고 새 배치에서 다음을 실행한다.

~~~powershell
node --test --test-concurrency=1 --test-name-pattern="gp3-|a60-door-next-frame|gp1-a62-resize-without-key|gp1-a62-shrink|gp2-equipped-history|^journey$|^prompt-open$" tests/gp3.mjs tests/gp3-boundaries.mjs tests/audit60.mjs tests/gp1.mjs tests/gp2.mjs tests/webview.mjs
~~~

- 한계는 실물 키보드·전체 E2E·전체 워크스페이스·P9 전체 프로세스 교환·배포 미실시다. 소스와 표본은 target/v04/gameplay/GP-3/fix66, 화면은 target/v04/P8/webview/gp3-66-final, 보존본은 .antigravity/archive/20261215-eec04391f8bb-GP3-fix66/evidence.zip에 있다. 감사 원문과 기존 슬롯은 유지했다.

### 독립 재감사 요청

감사 66의 A66-IMP-01·A66-DBG-01 시정본을 별도 감사자 관점에서 확인해 주세요. Classic 실제 옆 패널 클릭 후 선택 전 0턴, 점·동쪽·5·Esc, 방향 단독·현재 위치 단독·후보 없음과 Desktop 창 축소 취소 후 초점·반복·새 입력을 대조해 주세요. 9개 저장과 GP-1·2 통과 근거를 확인하고 제품 코드 수정 없이 다음 번호 보고서와 인계문을 남겨 주세요. GP-4는 GP-3 재감사 통과까지 보류합니다.

