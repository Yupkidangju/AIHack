# AIHack 인터페이스 설계

R8/R9 [Audit 32](docs/audit/audit_report_32.md) · v0.3.0 [Audit 39](docs/audit/audit_report_39.md) 8e3e7eb Windows CONDITIONAL PASS · v0.4.0 UNVERIFIED · publication HOLD

[P0 · 2026-12-12](docs/V04_BASELINE.md) · [V04-P0~P10](IMPLEMENTATION_ROADMAP.md)

[게임플레이 시정](docs/audit/audit_report_60_remediation.md)에서 발밑 물건은 포인터 설명과 분리한다. 여러 대상은 자동 실행하지 않고 번호 또는 클릭으로 선택한다. Desktop은 지도 아래 발밑 목록, 메시지 머리의 기도 상태와 하단의 과적 경고를 표시한다. Classic은 짧은 화면에서도 명령 제목과 로그를 사용한다.

검색·조사·질문·모달에서 지도 조작으로 돌아올 때 이전 방향키의 반복은 버리고 새 누름부터 처리한다. 장비 해제는 실제 점유한 슬롯의 문자와 연결한다. 취소는 실행 없이 목록을 닫는다.

두 화면의 발밑과 줍기 목록은 같은 공개 수치 문구를 쓴다. Classic은 기도 상태를 명령 제목에 유지하고 과적 안내와 짧은 화면의 발밑 목록에 별도 행을 사용한다. 최근 기록에는 기도로 인한 운의 증감 또는 변화 없음을 표시한다. Classic 짧은 화면은 과적과 발밑이 겹치면 상태 패널 머리에 발밑을 두고 M에서 상세 상태를 확인한다. Desktop은 Map에서도 상태와 남은 턴을 읽을 수 있으며 긴 목록은 가로로 스크롤한다. 상태 행에서 좌우·Home·End·PageUp·PageDown은 가로 탐색이며 Esc는 지도 복귀, Tab 계열은 일반 초점 이동이다. 지도 복귀 후 새 키만 이동·대기에 사용한다. 기도 직후 기본 피드는 운 변화와 피해를 먼저 보여주고 다른 공개 결과는 스크롤로 접근한다.

물품 이동과 해제·판매·소멸 이력은 두 화면에서 같은 공개 설명을 쓴다. 문자 재사용과 이후 감정은 이전 문구에 영향을 주지 않는다. 부식은 대상 묶음과 재료의 수량을 각각 표시한다. 굴착·잠금·해제는 결과 메시지에 도구 문자·이름·수량을 표시한다. Classic M의 긴 물품 이력은 최소 60열에서 이어지는 행으로 읽고 기존 페이지 키로 넘긴다. 바닥 용기는 발밑 전체에서 1부터 센 floor #N과 공개 상태로 나타낸다. 긴 목록은 Classic 페이지 또는 Desktop 검색·클릭으로 선택하며 표시 순번으로 실행 대상을 추정하지 않는다.

[GP-3 선택](docs/gameplay/GP-3.md) 흐름은 명령 → 물건·주문 → 대상·방향·문구 → 실행이다. 각 단계는 필요한 경우만 표시한다. 가방 행은 원본을 고정하고 명령을 고른다. Desktop에서 Z는 시전할 주문을 고른다. Spells 탭에서는 실패율과 완성된 행동을 확인한다. 목록 검색 중 Enter는 확정할 수 있는 단일 검색 결과를 선택하며 여러 결과에서는 첫 활성 행에 초점을 둔다. 패널 검색 Enter는 정렬을 반영한 첫 활성 행에 초점을 둔다. Esc와 닫기 버튼은 먼저 호출 위치에 초점을 복원한다. Desktop에서 호출 행이 숨겨지거나 사라져 복원할 수 없으면 현재 보이는 지도, 지도가 숨겨졌으면 활성 화면 탭에 초점을 둔다. Classic 옆 패널에서도 방향 후보가 있는 도구는 대상을 먼저 선택한다. 가방으로의 초점 이동은 탭 변경이 화면에 반영될 때 끝낸다. 검색 종료 뒤 다음 프레임에 초점을 가져오지 않는다.

~~~text
Title -> CharacterCreation -> Playing <-> Inventory / Direction / More
  | Load                        | -> GameOver / Victory -> Title
  + Legacy ---------------------+
Classic TUI ----------------------> Rust SessionAdapter -> GameClient
Desktop Canvas + DOM -> invoke -> Tauri Commands -> State -> SessionAdapter
PublicView <- SessionAdapter <- GameSession (aihack-runtime)
~~~

[공통 경계](DESIGN_DECISIONS.md)와 [행동표](docs/V04_BEHAVIOR.md)를 따른다. 현재 시작법은 [README](README.md)에 있다. 생성 화면은 기사 선택을 기본으로 표시하며 직업 변경과 구형 2층 진입을 제공한다.

## P2 시작·맵 경계

직업을 바꾸지 않으면 기사로 시작한다. Enter와 확인 클릭은 동일하며 Tab은 다음 직업, 0과 [0] Legacy는 구형 시작이다. 생성 화면에서만 0을 해석한다. 타이틀 L로 두 형식을 계속 읽는다.

생성기가 쓰는 방 영역을 표시에도 재사용한다. 캠페인의 방 밖 연결 바닥은 #, 방 내부와 구형 바닥은 점, 벽은 공개 이웃으로 방향을 정한다. 문·계단·특수 지형은 우선 표시한다. 관측하지 않은 지형은 그리지 않는다. 카메라 중심을 맵 안으로 제한하고 더 큰 화면은 중앙 정렬한다. 양방향 좌표 변환은 같은 유효 영역을 쓰며 여백 입력을 무시한다. 60×24 미만에서는 기존 크기 안내를 표시하고 복구 시 세션·선택을 유지한다.

Audit 42 · 지도 유효 영역은 로드·이동한 현재 층의 실제 너비와 높이로 정한다. 관측 타일 범위나 기본 맵 크기로 추정하지 않는다. 생성 중 후보 계산은 선택값을 읽기만 하며 거부된 키는 직업·종족·성향과 다음 확인 대상을 바꾸지 않는다.

## P3 시야·기억·진영

실명·안대는 현재 칸, 캠페인의 무광원 암실은 거리 2, 나머지는 거리 8 이내의 차폐된 시야를 사용한다. 적외선·텔레파시의 개체 감지와 지형 공개는 분리한다. 미관측 상태는 마지막 공개 타일과 당시 각인·제단만 흐리게 표시한다. 마법 지도는 공개 지형만 갱신한다. 미상·펫·평화·상인·적대는 진영 데이터와 문자 설명으로 구분한다. 자동 라벨은 맵 셀에 쓰지 않고 조사 패널에서 제공한다. 한 줄 로그에는 본인 행동과 중요한 피격을 우선한다. M 기록·디버그·AI도 같은 공개 경계를 따른다.

### Audit 44 공개 경계

명령 후보는 실행을 보장하지 않는 공개 시도 목록이다. 보이는 벽과 발견 전 숨은 문은 같은 벽으로 취급하고 두 경우 모두 발차기를 시도할 수 있다. 보이지 않는 인접 칸에는 마지막 기억만으로 현재 상태를 단정하지 않는다. 맵 안의 미관측 방향은 이동·열기·닫기·발차기 시도를 동일하게 제시한다. 방향 도구와 대각선 경로에도 같은 경계를 적용한다. 마비 등 현재 플레이어의 제약은 유지한다. 엔진이 실제 지형으로 최종 승인·턴·효과를 결정한다.

투척은 물건이 착지한 시점에 직접 보였을 때만 좌표를 공개한다. 실명·안대는 발밑 착지라도 좌표 없이 투척 사실만 표시한다. 이후의 시야와 무관하게 LOG·M·F9·AI가 같은 결과를 받는다.

## P4 명령과 선택

Playing의 직접 키와 메뉴 안 단축키를 구분한다. 목록은 한 페이지 최대 10행이고 표시된 키와 클릭이 같은 후보를 가리킨다. 페이지 밖 키는 실행하지 않는다. 숫자 선택이 필요한 용기·내용물은 페이지마다 1~9, 0을 재사용한다. 물건 문자는 그대로 두고 지불 키와 판매 문자의 충돌을 피한다. 메뉴를 열거나 페이지를 넘기거나 Esc로 닫으면 턴을 쓰지 않는다. 선택할 수 없는 상태와 거절 결과는 내부 식별자·미관측 지형을 노출하지 않고 설명한다. Q 확인은 저장 없이 클라이언트를 종료한다. 엔진 Quit의 사망 처리와 구분한다.

A41-IMP-01에 따라 Tab과 BackTab은 이미 시작한 이동·대기 반복을 끊지 않으며 직전 직업·방향 선택 키의 전환 보호도 해제하지 않는다. 서로 다른 물건과 방향의 연속 입력은 허용하되 같은 키 반복과 Release는 화면을 넘겨 확정하지 않는다. 생성·종료 등에는 기존 전환 보호를 유지한다.

### Audit 46 · 음용 입력과 사용 불가 안내

일반 Playing에서 g는 현재 칸의 분수·싱크대 물 마시기다. q 메뉴에서 물 마시기 행은 0만 표시한다. 물약은 가방 문자를 유지하며 화면에 표시된 각 키와 해당 행 클릭은 같은 대상을 선택한다. g 물약이 없으면 메뉴 안 g는 아무 행동도 하지 않는다.

현재 후보가 없는 일반 Playing의 직접 명령은 독립 Press에서만 짧은 무턴 안내를 표시한다. 미지원 입력·모달·페이지 밖 항목·전환 차단·Release·Repeat에는 새 안내를 만들지 않는다. 이미 제출한 명령의 거절이나 빈 메뉴 안내와 구분하며 실제 맵·내부 식별자·원시 오류를 노출하지 않는다.

## P5 아이템 공개 표현

가방·선택·상세·바닥·용기에서 외형 또는 확인된 이름과 개별 공개 상태를 같이 사용한다. 착용 위치는 키와 이름 가까이에 표시한다. 60열에서 긴 이름에 부가 정보가 잘리면 물건을 선택해 상태를 확인할 수 있어야 한다. 미상 BUC와 알려진 uncursed를 구분하고 강화 가능한 장비는 알려진 0도 +0으로 표시한다. 충전량은 개체 감정 전 수치를 생략하며 0은 확인된 빈 상태로 표시한다. HUD와 클릭 행의 대응을 유지한다. 가방이 가득 찬 경우에도 미확인 BUC·강화만 다른 물건은 상점의 구매 행과 키 순서가 같다. 미결제 습득 기록은 수량·해당 합계와 점포 채무를 이름 앞에 표시한다.

## 입력과 표현

Playing과 방향 질문에서 ↑↓←→는 북남서동, 789/46/123은 yku/hl/bjn, NumLock off의 Home/PgUp/End/PgDn은 각각 북서/북동/남서/남동이다. 5는 Playing에서만 점 대기이며 방향 질문에서 확정하지 않는다. 패드와 숫자열을 구분하지 못하면 두 입력을 같은 숫자로 처리한다. 텍스트→모달·목록·직업 번호·페이지→방향 질문→일반 입력 순으로 한 곳에서만 소비한다. Esc는 선택 취소, 전환·확정은 Press만, 이동 반복은 Playing 안에서만 허용한다. Release 없이 반복되는 터미널도 검사한다.

A40-IMP-01 · Playing에서 이동·대기로 받아들인 같은 키의 Press만 해당 Repeat를 시작할 수 있다. 직업·방향 선택에 이어진 Repeat는 idle 시간과 관계없이 이동·대기로 처리하지 않는다. Tab·역방향 Tab은 포커스만 바꾸고 전환 보호를 해제하지 않는다. 합성 Release도 보호를 풀지 않는다. Press만 전달하는 터미널은 500ms 이상 조용하고 idle 2회 이상인 뒤 같은 키의 Press를 새 입력으로 본다. 이 조건 뒤에 도착한 자동 반복 Press와 실제 재입력은 이벤트만으로 구별할 수 없다. 서로 다른 빠른 비반복 명령의 기존 보호 정책은 유지한다.

방향 질문에는 RunState::AwaitingDirection과 PlayMenu의 방향·주문 방향 모달이 모두 포함된다. 모달 종류를 타입으로 구분해 방향 모달 안에서는 PgUp/PgDn을 대각선으로 먼저 처리하고 일반 목록에서는 페이지로만 처리한다. 모달 제목 문자열로 분기하지 않는다. Apply의 점(현재 칸)은 유지한다. 지원하지 않는 방향은 모달에 머물며 일반 이동으로 흘리지 않는다.

미탐험은 공백, 기억은 흐린 마지막 공개 지형, 현재는 방 점·통로 #·벽 - 또는 |·닫힌 문 +·열린 문 /, 숨은 문은 발견 전 벽이다. 플레이어→지각한 행위자→보이는 물건→지형 순으로 한 칸을 그린다. 겹친 정보와 펫/평화/적대/미상은 조사 패널에 문자로도 제공한다. 라벨은 맵 밖에 둔다. 감각만으로 보이지 않는 지형이나 현재 위치를 추론해 공개하지 않는다.

Classic은 80×24에서 HUD·맵·로그를 유지하고 좁아지면 플레이어 중심으로 잘라 패널을 전환한다. 표시 불가 시 크기 안내와 종료·복구만 허용한다. 지도 원점과 셀 크기로 화면 좌표를 역변환하고 여백 클릭을 무시한다. 리사이즈는 무턴이며 선택과 포커스를 유지한다.

Desktop에서 새 게임을 확정하기 직전 최신 슬롯을 조회한다. 숫자키·Enter·버튼·Legacy 모두 쓸 수 있는 슬롯이 없으면 저장 불가와 진행 손실을 고지한다. 기본 포커스는 취소다. 취소와 Esc는 생성 화면을 유지하며 기존 저장 선택과 저장 없이 시작은 별도 동작이다. 저장 창은 두 슬롯 보호와 일시적 잠금을 구분하고 실제 선택 가능한 경우에만 다른 슬롯을 안내한다. 조회와 취소로 기존 파일을 승인하거나 교체하지 않는다.

Desktop은 Tauri v2.13 + Rust + TypeScript + React + Vite, 중앙 Canvas 지도(기본 100%, 50~200%), 좌측 캐릭터·장비, 우측 가방 검색·정렬·명령·주문, 하단 메시지·선택 AI를 둔다. 1024 CSS px 미만에서는 보조 패널을 탭으로 전환한다. Filter의 Esc는 지도가 숨겨졌으면 Map을 먼저 표시하고 그린 뒤 canvas에 초점을 둔다. 지도와 Kit가 함께 보이면 현재 배치를 유지한다. 탭 변경이나 지도 숨김을 거친 키는 화면을 넓혀도 새로 눌러야 이동·대기가 가능하다. 조사 툴팁은 키보드로도 열고 닫으며 DOM에 현재 칸 설명과 중요 로그를 제공한다. Tab 순환·초점 표시·닫은 뒤 원위치·대비·동작 감소를 지원한다. 거절 사유와 재시도 가능 여부를 표시하고 저장 충돌·세션 오류는 확인 전 진행을 막는다.

복원된 방향·가방 질문은 원래 행동과 취소를 표시하며 대상이 없어도 취소할 수 있다. 질문이 닫힌 거절 응답은 새 화면으로 전환하고 이전 선택을 폐기한다. Classic에서 잠금 해제 후 저장을 재시도할 수 있고 L은 현재 진행을 교체한다고 안내한다. P8은 로컬 main 창에 영문 Classic 용어, 픽셀 아트와 고대비 색상, 키보드로 조작 가능한 DOM과 Canvas를 사용한다. 가방의 용기 내용물은 상태와 꺼내기 선택을 한 행에 표시한다. AI는 기본 비활성으로 외부 요청을 보내지 않는다. WebView2 시작 전에 실패하면 네이티브 대화상자에서 런타임 설치·복구 경로와 Classic 대안을 안내한다. 새로고침은 game_view로 세션과 포커스를 다시 구성하고 진행 중 명령은 재전송하지 않는다. 저장 버튼과 S는 같은 슬롯의 writeProtected를 사용한다. Busy는 잠금 해제 후 다시 조회하며 저장 충돌은 명시적 Load 또는 다른 슬롯으로 안내한다. Pack·Actions·전체 명령에서 BUC 상태 이름은 대소문자를 무시하고 단어로 검색한다. Canvas와 DOM은 PublicView만 렌더링한다.

<!-- V03-HISTORY -->

<details>
<summary>이전 원문 · 당시 상태와 계획은 작성 시점에 한정</summary>

# AIHack Design Specification v2

> Archive chain
> - Latest: `.archive/designs_archive_260715.md`
> - Previous: first archive
>
> Phase 2~20의 화면·TUI 설계 이력은 아카이브에 있다. 이 문서는 v0.3.0 target만 정의한다.

문서 상태: active implementation contract; current authority `docs/audit/audit_report_32.md`; PROGRAM/PUBLICATION HOLD
기술 증거: report 30 technical successor `ed02dbf/32733235414` clean same-SHA 양 OS actual bundle과 public visibility independent Verified
historical closure: report 31 lifecycle/FIN-F012 independently Closed with `8c042d48/32741917348`
현재 시정: report 32 R32-DBG-F001/FIN-F015 current-HEAD modification evidence와 final same-SHA 양 OS bundle
작성일: 2026-07-15
최근 동기화: 2026-08-25
기준: `spec.md`
관련 Task: R2-1, R5-2, R6-1..R6-3

## 1. 경험 목표

P1–P3: Creation에 1 Knight / 2 Scout / 3 Mage 클릭 버튼을 추가하며 Enter는 기존 Adventurer 호환 run이다. HUD는 role/level/XP/amulet, 명령 메뉴는 B branch를 제공한다. Victory는 ASCENDED/score/N New Run/Q Quit를 표시한다. 데이터·저장·성공 조건은 `docs/campaign_spec.md`를 따른다.

멀티 감사 2 시정에서는 지도에 visible item/actor glyph를 그린 뒤 player를 최상위로 그린다. 자동 라벨은 의미 glyph를 덮지 않는다. Playing q는 Quaff 선택, Q는 확인 후 종료이며 Esc는 열린 선택을 취소한다. 방향/아이템 선택은 UI-only, 실제 명령 제출 시에만 turn을 소비한다. inventory 전체 목록은 페이지를 제공하고 내부 item/닫기 CTA만 mouse로 실행한다. 60×24와 80×24의 1행 LOG는 제목 대신 최신 본문을 보여주며 일반 STATUS에 nutrition/hunger를 포함한다. 구체 구현과 검증은 `docs/multi_audit/2/remediation.md`에 기록한다.

사용자는 로컬 LLM이 없어도 완전한 deterministic 로그라이크를 플레이할 수 있어야 한다. LLM을 켜면 다음 세 가지 presentation 기능만 추가된다.

1. 최근 사건을 1~240자로 요약한 narrative
2. 현재 `ActionSpace` 안에서 하나를 고르는 suggestion
3. 사용자가 서술한 시도에 대한 effect 없는 soft verdict

LLM은 이동, 전투, HP, RNG, inventory, score, save, replay를 직접 변경하지 않는다. suggestion도 사용자가 명시적으로 승인한 뒤 기존 `CommandIntent` 경로로 들어간다.

## 2. 현재 구현과 R8 release contract

| 영역 | 현재 v0.3.0 구현 | R8 release contract |
| --- | --- | --- |
| Game flow | Title, character creation, play, game over | 같은 흐름 수동 확인 |
| TUI | ratatui/crossterm workspace app, fixed panels | release binary에서 layout·입력 확인 |
| Narrative | loopback provider, timeout/status 표시 | provider disabled/degraded flow 확인 |
| Suggestion | request/revision gate + explicit approval | stale/invalid에서 submit 0회 확인 |
| 판정 | presentation-only soft verdict | core/save/replay 영향 0 확인 |
| state read | `GameClient`의 Observation/ActionSpace만 사용 | workspace boundary test 유지 |
| error | 상태별 텍스트와 재시도 CTA | release TUI에서 비색상 상태 구분 |
| accessibility | reduced motion/high contrast와 텍스트 badge | 수동 matrix 5개 확인 |

## 3. 구조

```mermaid
flowchart LR
    K[Keyboard and Mouse] --> T[aihack-tui]
    T --> C[GameClient]
    C --> O[Observation and ActionSpace]
    C --> S[GameSession]
    S --> W[World Transaction]
    W --> H[Snapshot Hash]
    O --> V[Panels and Map]
    O --> L[Local LLM Adapter]
    L --> R[Narrative Suggestion Soft Verdict]
    R --> G[Revision Gate]
    G --> V
    G -->|approved legal action only| C
```

경계:

- `GameSession`은 UI node나 LLM request를 보관하지 않는다.
- TUI는 `Observation`, `ActionSpace`, `UiState`만 render한다.
- LLM adapter는 `SessionRevision { turn, snapshot_hash }`를 request/response에 복사한다.
- revision 불일치는 화면에 stale 상태로 표시하고 폐기한다.
- core event에서 UI effect를 투영할 수 있지만 UI effect가 core event를 만들지는 않는다.

## 4. 화면 흐름

```text
Title
  N or Enter
    -> CharacterCreation
         Enter
           -> Playing
                I -> Inventory overlay -> Esc -> Playing
                F9 -> Debug overlay -> F9 -> Playing
                G -> Narrative request -> Playing
                A -> Suggestion request -> SuggestionReady
                       Y -> current legal action submit -> Playing
                       N or Esc -> dismiss -> Playing
                J -> SoftJudgment input -> result -> Playing
                death -> GameOver
                          N -> Title
                          Q -> Exit
```

LLM 요청 중에도 core input은 block하지 않는다. 요청 뒤 turn이 진행되면 도착한 응답은 `Stale`이며 자동 표시나 실행을 하지 않는다.

TUI adapter의 명시적 presentation state는 다음과 같다. 이 state는 save/replay/snapshot에 들어가지 않는다.

```rust
pub enum UiOverlay {
    None,
    Inventory,
    StorageError { operation: StorageOperation },
}
```

- `Playing`에서 `I`는 `Inventory` overlay를 열고 turn/hash를 바꾸지 않는다.
- inventory letter는 현재 observation의 같은 letter item에 대한 typed command로만 변환한다. Esc는 overlay만 닫는다.
- persisted `AwaitingDirection`에서는 방향키가 concrete command, Esc가 non-turn cancel이다.
- persisted `AwaitingInventorySelection`에서는 item letter가 해당 action의 concrete command, Esc가 non-turn cancel이다.
- `MorePrompt`에서는 Esc를 포함한 첫 key가 `AcknowledgeMore`가 되며 Quit로 해석하지 않는다.
- blocking run state(`AwaitingDirection`, `AwaitingInventorySelection`, `MorePrompt`, `GameOver`)의 의미는 LLM result dismiss, F9, Tab/BackTab focus보다 먼저 결정한다. 따라서 `GameOver + N`은 항상 `NewRun`, `MorePrompt + Tab/BackTab/N`은 모두 `AcknowledgeMore`다.
- `CharacterCreation`의 Esc는 같은 seed의 Title session으로 돌아가며 process를 종료하지 않는다.
- Title의 `L`은 app이 소유한 quick-save store에서 load한다.
- save/load 실패는 process exit가 아니라 redacted `StorageError` overlay가 되며, 다음 Esc/정상 입력으로 복구한다.

## 5. Play 화면

### 5.1 120x36 이상

```text
┌ AIHack ─ Dungeon main:1 ─ Turn 0042 ─ Hash ab12cd34ef56ab78 ┐
│ Message / Narrative [LLM: Ready]                             │
├───────────────────────────────────────┬──────────────────────┤
│                                       │ Player               │
│               MAP                     │ HP 14/20  AC 3       │
│                                       │ Hunger Normal        │
│                                       ├──────────────────────┤
│                                       │ Inspect / Inventory  │
│                                       │                      │
├───────────────────────────────────────┴──────────────────────┤
│ [G] Narrative  [A] Suggest  [J] Judge  [I] Inventory  [F9] AI│
│ LLM result: none                                             │
└──────────────────────────────────────────────────────────────┘
```

높이 배분:

- header 1행
- message/narrative 3행
- map/HUD body: 남은 높이 - 7행
- CTA 1행
- LLM result 2행

폭 배분:

- terminal width 120 이상: map 70%, side panel 30%
- 80..119: map 65%, side panel 35%
- 60..79: 40x20 map과 최소 HUD를 나란히 두고 하단 영역을 log/command에 배정한다. 60x24에서 모든 panel은 1행 이상이며 겹치지 않는다. blocking prompt는 log 높이에 자르지 않고 root 중앙 modal에 최소 `title + 3 content rows`를 확보해 실제 action/item/`--More--` 안내를 모두 표시한다.
- 60 미만 또는 높이 24 미만: core status와 “terminal requires 60x24”만 표시하고 clean input loop 유지

### 5.2 정보 우선순위

1. blocking prompt와 GameOver
2. player HP와 immediate danger
3. core message
4. map
5. action hint
6. LLM status/result
7. debug information

LLM 패널이 core prompt나 HP를 가리지 않는다.

### 5.3 New run reset

`GameOver`에서 N을 누르면 `new_seed = previous_seed.wrapping_add(1)`로 `GameSession::new(new_seed)`를 만들고 Title로 이동한다. 다음 N 또는 Enter에서 CharacterCreation으로 이동한다. world, turn, RNG, event log, outstanding LLM request, LLM result, hover, focus, modal, debug overlay를 초기화한다. theme, reduced-motion, high-contrast 설정은 유지한다. 기존 save/replay 파일은 삭제하거나 덮어쓰지 않는다.

load 성공도 presentation transient 전체(outstanding/queued/validated LLM, result, soft input, hover, focus, inventory/error overlay, debug, labels/effect sequence)를 같은 reset 함수로 초기화한다. 늦게 도착한 이전 request ID는 새 outstanding request 존재 여부와 관계없이 응답 schema/현재 request 검증보다 먼저 `ignored` 집합에서 제거하고 표시·submit 없이 폐기한다.

## 6. CTA와 입력 계약

| ID | 표시 | 입력 | 활성 조건 | 결과 |
| --- | --- | --- | --- | --- |
| CTA-LLM-GENERATE | `[G] Narrative` | G | Playing, LLM enabled, outstanding narrative 없음 | `NarrativePending` |
| CTA-LLM-SUGGEST | `[A] Suggest` | A | Playing, ActionSpace 비어 있지 않음, outstanding suggestion 없음 | `SuggestionPending` |
| CTA-LLM-JUDGE | `[J] Judge` | J | Playing, LLM enabled | 최대 240자 입력 modal |
| CTA-LLM-APPLY | `[Y] Apply` | Y | current revision의 valid suggestion 존재 | normal `GameClient::submit` |
| CTA-LLM-DISMISS | `[N] Dismiss` | N 또는 Esc | suggestion/verdict/result 존재 | result만 제거 |
| CTA-LLM-RETRY | `[R] Retry` | R | Busy, Timeout 또는 Unavailable | 새 request ID로 같은 종류 재요청 |

규칙:

- 비활성 CTA는 dim 처리하되 이유를 footer에 텍스트로 표시한다.
- `Y`는 suggestion action을 현재 `ActionSpace`에서 다시 검증한다.
- `N`과 Esc는 core turn을 소비하지 않는다.
- narrative와 soft verdict는 apply CTA를 갖지 않는다.
- mouse click은 같은 CTA ID를 생성하며 별도 command path를 만들지 않는다.
- command/inspect panel의 clickable rectangle은 렌더에 사용한 동일 CTA label model에서 파생한다. content row와 label의 실제 열 범위만 활성화하며 title, panel border, blank, label 사이 공백, label 밖 열은 focus 또는 no-op이다.
- Pending에서 Dismiss는 request ID를 `ignored`로 표시하고 panel만 닫는다. blocking worker를 강제 종료하지 않으며 해당 kind는 응답 또는 deadline까지 재요청할 수 없다. ignored response는 표시·submit 없이 폐기한다.

## 7. LLM UI 상태

```rust
pub enum LlmUiStatus {
    Disabled,
    Connecting,
    Ready,
    Pending { kind: LlmRequestKind, request_id: String },
    Busy,
    Timeout { kind: LlmRequestKind },
    Unavailable,
    Invalid,
    Stale,
}
```

| 상태 | badge | 본문 | 허용 CTA |
| --- | --- | --- | --- |
| Disabled | `LLM: OFF` | `Local LLM disabled; core play is available.` | 설정 안내만 |
| Connecting | `LLM: ...` | `Connecting to 127.0.0.1.` | Dismiss |
| Ready | `LLM: READY` | 마지막 성공 시간 없음 | G, A, J |
| Pending | `LLM: WAIT` | 종류와 request ID 앞 8자 | Dismiss |
| Busy | `LLM: BUSY` | request queue 16개가 사용 중 | Retry, Dismiss |
| Timeout | `LLM: TIMEOUT` | connect 500ms, narrative 2000ms, decision/soft 1500ms 표시 | Retry, Dismiss |
| Unavailable | `LLM: DOWN` | 연결 거부/transport 분류만 표시 | Retry, Dismiss |
| Invalid | `LLM: INVALID` | 응답 schema 또는 legal action 불일치 | Dismiss |
| Stale | `LLM: STALE` | 요청 turn과 현재 turn 표시 | Dismiss |

에러 원문, prompt, response body, endpoint credential은 기본 화면에 출력하지 않는다. debug overlay에도 response 원문은 넣지 않는다.

## 8. LLM 결과 표현

### 8.1 Narrative

```text
Narrative · turn 42
The corridor falls quiet as the jackal retreats.
```

- 1..=240 Unicode scalar chars
- 최대 2행, 넘으면 `…`
- `session_revision` 일치 시에만 표시
- event log, save, replay에 저장하지 않음

### 8.2 Suggestion

```text
Suggestion · turn 42 · confidence 0.72
Move East — the tile is visible and unoccupied.
[Y] Apply  [N] Dismiss
```

- action은 `ActionIntent` typed value다.
- rationale은 1..=160자다.
- confidence는 0.0..=1.0 표시용이며 실행 권한을 높이지 않는다.
- stale/invalid이면 action text 대신 상태 메시지만 표시한다.

### 8.3 Soft verdict

```text
Soft judgment · Neutral · SOCIAL_UNCERTAIN
The attempt is plausible, but no core rule effect is applied.
[N] Dismiss
```

- verdict: Favorable, Neutral, Unfavorable
- reason_code: `[A-Z0-9_]{1,32}`
- message: 1..=240자
- effect, modifier, dice, state patch field를 포함하지 않는다.

## 9. 데이터 연결

| UI 값 | 유일한 source |
| --- | --- |
| turn, hash | `SessionRevision` |
| map, entities, inventory, HP | `Observation` |
| 활성 command와 CTA apply 검사 | `ActionSpace` |
| core message | `GameEvent::Message` projection |
| narrative/suggestion/verdict | `LlmPresentationState` |
| request status | `LlmUiStatus` |
| hover/focus/overlay와 Inspect CTA | `UiState`가 만든 단일 `InspectPresentation` |

UI가 `GameWorld`의 field를 직접 읽으면 R2/R5 실패다.

### 9.1 R9 콘텐츠 인과 구조

```text
embedded TOML
    |
    v
ContentRegistry --validate/project--> typed runtime data
    |                                      |
    v                                      v
world bootstrap ----player/monster action----> semantic state delta
    ^                                      |
    |                                      v
spawn/drop/corpse <----combat/death---- downstream legality/status/score
```

주요 콘텐츠는 위 구조에서 producer와 consumer를 모두 가져야 한다. 단순 표시용 projection은 world mutation 권한을 갖지 않지만, simulation content로 선언된 값은 명령 전후 snapshot의 위치, HP, AC, nutrition, gold, score, run state, entity lifecycle 중 하나를 바꿔야 한다. turn, event count, last event만 바뀐 경우는 인과 연결로 인정하지 않는다.

음식과 시체는 inventory selection을 거쳐 Eat 명령으로 소비되고 nutrition과 hunger state를 바꾼다. armor bonus와 monster behavior 값은 content registry에서 typed entity data로 전달되어야 한다. 가격은 후속 score/economy 계산에 사용한다. 상세 orphan register는 `docs/audit/audit_report_22.md`를 따른다.

## 10. 상태와 오류 처리

- terminal resize: 다음 frame에서 layout 재계산; core turn 불변
- provider disabled: LLM CTA 비활성, 게임 입력 유지
- connection refused: 1회 실패 후 자동 재시도 없음
- request queue full: Busy 표시, 새 요청 enqueue 없음
- timeout: 현재 요청 취소, Retry만 제공
- invalid JSON 또는 empty response: Invalid 표시, body 폐기
- stale response: Stale 표시 후 action 폐기
- rejected suggestion: current action space 재검증 결과 표시, submit 미호출
- invariant error: core error panel을 최상위로 표시하며 LLM 결과 숨김
- save/load error: typed error 요약과 경로만 표시하며 secret/path traversal detail 숨김
- TUI 저장: production `TuiApp`은 `--save-dir` (기본 `runtime/tui`)의 `ArtifactStore`와 relative `quick-save.json`을 소유한다. 테스트 기본 생성자만 임시 directory를 사용한다. renderer/input candidate에는 경로를 포함하지 않으며 no-follow·single-link·atomic replace를 유지한다.
- Inventory, storage error, soft judgment input과 core blocking state가 활성화된 동안 mouse는 underlying map/status/inspect/command/footer candidate를 만들지 않는다. 별도 modal CTA geometry가 없는 layer의 mouse click/hover는 명시적으로 무시한다.
- Inspect 영역은 `Inventory`, `Hover`, `Decision` presentation을 한 번 계산해 renderer와 hit-test가 공유한다. Inventory presentation에 표시된 CTA만 command candidate가 될 수 있고 hover/decision/soft-input presentation에서는 숨은 inventory candidate를 제공하지 않는다.

## 11. 접근성

- 색만으로 상태를 구분하지 않는다: OFF, WAIT, TIMEOUT, DOWN, INVALID, STALE 텍스트 사용
- high contrast에서 foreground/background contrast 목표 7:1
- reduced motion에서는 spinner 대신 `...` 고정 문자열 사용
- 모든 mouse CTA에 keyboard equivalent가 있다.
- focus 순서: map → HUD → inventory/inspect → LLM result → footer
- suggestion rationale와 verdict를 screen reader 친화적인 한 문장으로 유지한다.
- status 갱신은 core message를 덮어쓰지 않는다.
- LLM request CTA `G`/`A`/`J`와 retry `R`은 일반 Playing 화면의 독립 `Press` gesture에서만 enqueue 후보가 된다. Judge soft-input editor의 일반 문자와 Backspace, 안정된 Playing 이동/대기만 repeat-safe다. 나머지 state/overlay/selection/LLM/debug transition candidate는 dispatcher가 같은 논리 key 또는 새 state의 다른 transition/control candidate를 최소 500ms quiet window와 50ms event poll 2회 연속 idle이 모두 충족될 때까지 억제하고 억제 대상이 다시 오면 window/count를 초기화한다. Release는 후보를 만들지 않지만 ConPTY 합성 Release만으로 quarantine을 해제하지 않는다. 다른 논리 key의 repeat-safe candidate와 drain 확인 뒤 독립 입력은 허용한다. 이 계약은 Load, Inventory, MorePrompt, direction/inventory selection, GameOver, LLM, F9를 production dispatcher→handler의 state/revision과 실제 ConPTY repeated-byte 경계로 검증하며 physical key-hold 주장은 별도로 한정한다.
- F9 debug observation panel은 map 위에 그려지는 비모달 진단 panel이다. panel 바깥의 map mouse는 정상 동작하지만, 보이는 debug panel rect 안의 hover/click/down은 panel이 소비하며 가려진 map에 Move/Inspect/focus candidate를 전달하지 않는다. 실제 F9 `Press`→`ToggleDebug` candidate→handler는 UI flag만 바꾸고 handler return false와 core revision/hash 불변을 보장하며, 두 번째 Press는 원래 flag로 복원한다. F9 `Repeat`/`Release`는 후보를 만들지 않는다.

### 11.1 v0.3.0 locale 범위

- runtime TUI의 built-in screen, status, error와 deterministic fallback은 English 하나를 canonical locale로 사용한다.
- 한국어/영어/일본어/중국어 번체/중국어 간체 README는 문서 접근성을 위한 번역이며 runtime message catalog 완료를 주장하지 않는다.
- provider의 유효 Unicode narrative/verdict는 번역하지 않고 그대로 표시한다. 5-locale runtime은 key 기반 catalog와 locale별 snapshot matrix를 함께 도입하는 후속 versioned 기능이다.

## 12. 구현 제약

- render 함수는 `&Observation`, `&ActionSpace`, `&UiState`만 받는다.
- transport future/channel은 TUI app layer에 있고 core crate에 없다.
- 동시에 같은 종류의 outstanding request는 1개다.
- response queue 최대 16개; 초과 시 가장 오래된 presentation response를 버리고 core는 유지한다.
- 같은 CTA의 enqueue cooldown은 250ms이며 request key는 `Press` event만 소비한다.
- endpoint host는 `127.0.0.1`, `localhost`, `[::1]`만 기본 허용한다.
- user text 240자, narrative 240자, rationale 160자, reason code 32자 제한을 render 이전에 검사한다.
- prompt injection text는 command로 parse하지 않는다.
- LLM result에 ANSI escape/control character를 허용하지 않는다.
- terminal session guard는 alternate screen, raw mode, cursor, mouse capture 활성 상태를 각각 추적한다. setup/draw/read/restore 중 어느 단계가 실패해도 Drop에서 `Show`, `DisableMouseCapture`, raw disable, `LeaveAlternateScreen`을 가능한 항목 모두 best-effort 수행한다.
- app exit는 terminal을 먼저 복원하고 request sender를 닫은 뒤 worker 종료 확인을 최대 250ms 기다린다. 250ms 안에 확인이 없으면 JoinHandle을 drop하고 process exit를 계속한다.
- Windows CI는 dev-only `portable-pty 0.9.0`의 native `ConPtySystem`으로 실제 `aihack.exe`를 80x24 pseudoconsole에 실행해 Enter 1회씩 Title→Creation→Playing, `i` Inventory, Esc 복귀, 실제 mouse input과 Q clean exit를 검증한다. alternate screen과 cursor enter/leave는 byte stream으로, Windows crossterm mouse/raw 전환은 Console API lifecycle call matrix로 검증한다.
- in-process one-event/failure-injection unit harness는 ConPTY test와 별도로 setup/restore 각 단계 실패 후 후속 cleanup 시도를 검증한다. Windows Terminal application 자체의 GUI 동작은 ConPTY contract와 구분하며 자동 PASS 범위에 넣지 않는다.

## 13. 검증

자동:

```bash
cargo test --workspace --locked --test ui_layout
cargo test --workspace --locked --test ui_input_mapping
cargo test --workspace --locked --test ui_runtime_smoke
cargo test --workspace --locked --test llm_revision_gate
cargo test --workspace --locked --test llm_soft_adjudication
```

수동 matrix:

| terminal | theme | motion | provider | 기대 |
| --- | --- | --- | --- | --- |
| 120x36 | default | normal | disabled | core play와 OFF badge |
| 80x24 | high contrast | reduced | success | 모든 CTA 텍스트 판독 |
| 60x24 | default | reduced | timeout | TIMEOUT과 Retry |
| 59x23 | default | normal | any | 최소 크기 안내, clean exit |
| 120x36 | high contrast | reduced | stale | STALE, submit 0회 |

완료 조건:

- 위 자동 test 전부 PASS
- 다섯 수동 case 전부 PASS
- 모든 LLM failure case에서 snapshot hash 불변
- CTA ID, input, 활성 조건, 결과가 코드 test 이름과 일치

## 14. R8 배포 표현 경계

런타임 TUI는 라이선스 승인이나 “공식 NetHack” 상태를 암시하는 badge를 추가하지 않는다. 배포 정체성은 실행 화면이 아니라 release bundle과 문서에서 다음처럼 고정한다.

| 산출물 | 필수 내용 | 생성·검증 경로 |
| --- | --- | --- |
| `LICENSE` | 공식 NetHack 3.6.7 `dat/license`와 동일한 NGPL 원문 | `scripts/r8_checkpoint.sh` SHA-256 검증 |
| `NOTICE` | NetHack 원 저작권, AI-assisted semantic rewrite 파생·수정 사실, 변경 기간 | R8 필수 문구 검증 |
| `PROJECT_OWNER_LICENSE_APPROVAL.md` | project-owner 승인 ID, 범위와 배포 경계 | metadata owner ID와 archive/output record 대조 |
| `MODIFICATIONS.md` | modification notice ID, 변경 기간과 path scope | metadata modification ID와 archive/output record 대조 |
| binary | `aihack`, `aihack-headless` | clean worktree의 release build |
| complete corresponding source | 해당 binary를 만든 동일 commit의 path/type/exported-content complete tree | `build.sh`/`build.bat`의 `git archive`와 verifier의 `ExpectedCommit` 독립 재생성 byte equality |

`legacy_nethack_port_reference/`, `target/`, `output/`은 source archive에서 제외한다. release script는 untracked file을 포함해 worktree가 dirty하면 중단하고, workspace 내부의 새 random staging root에서 single-link file만 만든 뒤 verifier PASS 후 directory rename으로 `output/`을 승격한다. 기존 output root의 symlink/junction/reparse와 expected-name hard link는 외부 inode에 쓰지 않으며 verifier가 거부한다. 양 OS verifier는 공통 format-aware parser로 ZIP/TAR raw name, regular/directory type, link target 부재, file/directory prefix와 extraction 결과를 검사한다. absolute path, `.`/`..`, 빈 component, Windows 금지문자·control, trailing dot/space, classic·superscript device와 `CONIN$`/`CONOUT$`, Unicode normalization/casefold collision을 거부하며 excluded first component도 같은 canonical 규칙으로 차단한다. symlink/hardlink/device/FIFO는 허용하지 않는다. 검증된 archive를 임시 root에 추출해 exact manifest를 대조하고, 같은 `ExpectedCommit`에서 같은 format으로 새로 만든 `git archive`와 byte-identical하지 않으면 omission/substitution/safe extra/mode·type mutation을 모두 거부한다. metadata의 `candidate_date`와 modification period 시작/종료는 strict Gregorian `YYYY-MM-DD`, year `0001..9999`, `start <= candidate <= end`를 양 OS에서 동일하게 만족해야 한다. 이 packaging 계약의 로컬 PASS는 독립 R8 감사나 외부 게시 승인을 뜻하지 않는다.

</details>

## GP-6 시작 경험

생성 화면에서 직업·종족별 시작 중량과 여유를 표시한다. Classic F2와 Desktop 이름 입력은 조합·편집 중 게임 입력을 차단한다. 이름은 HUD·기록·재개·종료에 표시하고 무게·상태 경고를 보존한다. 공통 Rust 검증 → 표시 전용 세션 정보 → 선택 저장 필드와 로컬 UI로 전달한다. [사용자 승인 D1~D5와 세부 기준](docs/gameplay/GP-6.md)을 따른다.

GP-6 Desktop 슬롯은 검증한 캠페인의 이름과 직업을 표시한다. 무명 캠페인은 직업만 표시한다. Legacy·손상·잠금 슬롯에는 검증하지 못한 정보를 표시하지 않는다. 저장 직후의 갱신과 재조회가 같아야 하며 표시가 쓰기 권한을 바꾸지 않는다.

## GP-7 명령과 물품 선택

Classic과 Desktop은 Rust가 만든 공개 사전 → 대상·출처 선택 → 수량·복수 선택 → 확정 또는 취소 → 실제 결과와 지도 복귀를 공유한다. 대량 선택은 명시적 확인 전 실행하지 않는다. 공개 정보만 검색하고 정렬 전후 선택을 보존한다. [사용자 승인 범위](docs/gameplay/GP-7.md)를 적용한다.

명령 사전의 상태 단어는 대소문자를 무시해 Cursed·Uncursed·Blessed·BUC? 중 조작 대상의 공개 상태와 정확히 비교한다. 용기 상태는 출처나 목적지 설명에만 쓴다. 나머지 단어는 기존 부분 검색을 유지하고 여러 단어는 모두 일치해야 한다. 미결제 가방·발밑 음식과 제물은 사전의 Eat·Offer 후보에서 제외하고 확정 직전 다시 확인한다. 단일 명령의 기존 의미는 보존한다.

## GP-8~14 후속 인터페이스 기준 · 계획

[GP-8~14 후속 로드맵](docs/GAMEPLAY_EXPANSION_ROADMAP.md)의 세부 설계를 각 단계 구현 전에 여기에 반영한다.

~~~text
Classic 입력 ─┐                                ┌─ Classic 표시
              ├─ Rust 명령·대상 재검증 → 공개 투영 ┤
Desktop 입력 ─┘            ↓                   └─ Desktop 표시
                     저장·재생·중단 결과
~~~

GP-8은 좁은 화면과 검색 대상의 공개 상태를 먼저 대조한다. GP-9·10의 횟수·방향·자동 경로는 메뉴 번호와 분리하고 취소·정지 이유·지도 초점 복귀를 표시한다. GP-11·12의 장비·상호작용과 GP-13·14의 명명·특수 능력은 실제 소유·지식·시야를 기준으로 설명한다. 공급 검증용 내부 ID나 미관측 위치를 화면·검색 후보·AI 입력으로 보내지 않는다. 실패·중단 후 남은 명령을 묵시적으로 재실행하지 않는다. 키와 표시 상세는 미확정이다.

### 감사 75 반영 · 입력과 공개 경계 계획

- GP-8은 640×480 → 1200×800 → 640×480에서 운·피해 글자 하단을 실제로 측정한다. 일반 물품 검색은 조작 대상의 공개 상태만 사용한다. 단일 행동은 필터·해제·취소·확정, 캠페인의 Pickup·Drop·Put·Take·Tip·Settle은 전체·반전·역순까지 검사한다.
- GP-9~10의 [감사 75 구현 전 결정안](docs/gameplay/GP-8_14_design.md)은 단일 결과 표시 후 다음 발행 전에 입력을 받는다. 이미 실행한 횟수와 정지 이유를 구분한다. 키 해제는 누르고 움직이는 경우만 멈춘다. Esc·초점 상실·지도 비표시·응답 지연 시 잔여 입력을 재발행하지 않는다. 미관측 정보는 미리보기·안내·정지 이유로도 유출하지 않는다.
- 각 기능은 미지원·조건부 불가·사용 가능을 구분하고 관련 단축키와 화면 경로를 같은 변경에서 갱신한다. GP-13에서 외형명·동료명·메모가 실제 식별 지식이나 이전 사건을 바꾸지 않아야 한다. 개인 설정과 진단·버전 표시를 분리한다.

### GP-8 적용

좁은 창의 기도 결과는 상태 목록 스크롤바의 실측 높이와 무관하게 두 결과 행에 필요한 공간을 확보한다. 직접 p와 #·버튼 사전 Pray 모두 새 기도의 운·피해 문장을 먼저 보여 준다. 사전 완료 요약은 계속 접근할 수 있게 두고 뒤이은 저장·오류·다른 명령 안내를 가리지 않는다. 대상 물품의 공개 상태는 [GP-8 기준](docs/gameplay/GP-8.md)에 따라 일반 명령에서도 행과 연결한다. 미상은 BUC?, 비해당은 상태 없음으로 구분한다. 표시 문자·방향·보조물의 상태로 대상을 추론하지 않는다.

### GP-9 적용

지도에서 & 숫자 Enter 후 방향·대기·탐색, ^ 재실행, @ 자동 획득이다. [GP-9](docs/gameplay/GP-9.md)에 따라 진행 수와 중단 사유를 표시한다. 결과 그리기 → 취소·초점 확인 → 한 건 요청 순서로 처리한다.

횟수의 초과 자리도 Backspace로 지운다. 32자를 넘으면 Enter 거절이나 Esc 취소로 재입력한다. S는 입력 취소 후 저장한다. 사전 확정의 자동 초점 복귀는 제출 전에 마치고 이후 초점 이탈은 자동 실행을 취소한다.

### GP-10 적용

[GP-10](docs/gameplay/GP-10.md) 지도 접두 ; 뒤 r/q/u/g/n/f와 방향 또는 t와 지도 좌표를 입력한다. 선택 시 목적지·거리·첫 방향을 확인하고 Enter로 출발한다. Esc와 실제 초점 이탈은 남은 행동을 폐기한다.

[감사 81 시정 계약](docs/gameplay/GP-10.md)에 따라 클릭 시점의 접두를 유지한다. 인접 칸은 방향 키로, 자기 칸·먼 칸은 취소로 소비한다. 자동 이동을 시작한 클릭의 해제와 진행 중 새 누름을 구분한다. Esc 이후의 새 클릭은 일반 입력이다.

### GP-11 적용

두 UI의 # 사전에서 [장비 운용](docs/gameplay/GP-11.md)의 원 개체와 현재 부위·공개 상태를 대조한다. 슬롯 충돌·중단은 진행 수와 이유를 표시한다. 장비 변경은 확정된 단계만 표시한다.

### GP-12 적용

[GP-12](docs/gameplay/GP-12.md)의 상호작용은 Classic·Desktop 공통 사전에서 공개 지형·외형·방향·출처로 대상을 지정한다. 숨은 함정과 미확인 물품의 종류를 후보나 오류에서 밝히지 않는다. Esc·거절 시 기존 상태를 유지한다.
[GP-12 감사 85](docs/gameplay/GP-12.md) · Classic·Desktop의 M에는 물품 차기의 바닥 출처·공개 이름·수량과 이동 여부를 함께 표시한다. Force·Untrap은 상자의 위치와 이름을 검색하되 Blessed·Uncursed·Cursed·BUC?는 도구의 공개 상태에만 일치한다.
### GP-13 기록과 설정

[GP-13](docs/gameplay/GP-13.md)의 # 사전에서 공개 대상과 사용자 입력을 구별한다. 키보드와 클릭으로 편집하고 Enter로 확정하며 Esc로 취소한다. 조합 중 Enter와 지도 반복을 차단한다. 기본 조작과 초기화 진입은 항상 유지한다.
GP-13 Conduct는 과거 미상과 확인된 위반을 구분한다. Bindings는 지도에 추가할 문자와 명령을 표시하고 키만 초기화하는 경로를 제공한다. 복원 시 잘못된 추가 키는 폐기하고 기존 조작을 유지한다.
[GP-13 감사 87](docs/gameplay/GP-13.md) · Call과 name은 같은 편집 목록으로 연결한다. 상태 검색은 소지 개체에만 적용하고 Classic의 이어 쓰기는 실제 터미널 표시 열과 자소 경계로 계산한다. Annotate와 Overview는 같은 층 공개 조건을 사용한다.
## GP-14 특수 능력

[승인 범위와 실행 조건](docs/gameplay/GP-14.md)을 적용한다. 공통 사전의 7개 명령은 공개 행으로 선택하고 기존 지도 키·Esc·선택 만료를 유지한다. 안장·두 칸 승마, 일시적 늑대와 얼굴 오염은 저장 및 규칙 검증 대상이다. 기존 지역 생성표와 입력열을 보존하기 위해 새 장비 캠페인에 게헨놈 자동 조우 정책을 분리한다.
[GP-14 시정](docs/gameplay/GP-14.md) · 시야 제한이 남으면 기본 피드와 M에 회복 안내를 넣지 않는다. 탑승 행은 조랑말 위치·안장 문자·공개 상태를 표시하고 상태 검색에 연결한다. 하마와 주문은 제외한다.
