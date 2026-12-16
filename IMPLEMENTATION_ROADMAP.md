# AIHack v0.4.0 실행 로드맵

> [감사 84](docs/audit/audit_report_84.md) GP-11 및 A83-IMP-01·A83-DBG-01 종결. [감사 86](docs/audit/audit_report_86.md) GP-12 종결 · A85-IMP-01·02 종결 · [감사 88](docs/audit/audit_report_88.md) GP-13 종결 · A87 네 건 종결, [GP-14](docs/gameplay/GP-14.md) 감사 90 종결 · GP-1~14 완료 · 통합 재감사 대기.

> 2026-12-15 · [GP-1~7](docs/GAMEPLAY_REWORK_ROADMAP.md)의 단계별 감사가 완료됐다. 후속 계획은 [GP-8~14 후속 로드맵](docs/GAMEPLAY_EXPANSION_ROADMAP.md)의 GP-8 잔여 이슈 → GP-9 F → GP-10 G → GP-11 E → GP-12 H → GP-13 J → GP-14 I 순이다. GP-12·14는 [A50-CAT-01 추적표](docs/gameplay/A50_CAT_01.csv)의 23종과 DemiLich를 인수한다. 감사 89로 공급 추적은 종결했고 감사 90에서 GP-14를 종결했다. 통합 재감사 전까지 배포는 보류한다. 아래 V04-P0~P10의 순서는 해당 버전에 한정한다.

2026-12-12 KST · [제품](spec.md) · [근거](docs/V04_BASELINE.md) · [행동표](docs/V04_BEHAVIOR.md) · [독립 감사](audit_roadmap.md). 유일한 실행 순서다. P0은 문서·검사 한정, [Audit 41](docs/audit/audit_report_41.md)에서 P1 PASS. [Audit 43](docs/audit/audit_report_43.md)에서 P2 PASS. [Audit 45](docs/audit/audit_report_45.md)에서 P3 PASS. [Audit 47](docs/audit/audit_report_47.md)에서 P4 PASS. [P5 아이템](docs/V04_P5_ITEMS.md) [재감사 49](docs/audit/audit_report_49.md)에서 P5 PASS. [P6 진행 검증](docs/V04_P6_PROGRESS.md)과 [공급원 대장](docs/V04_P6_CATALOG.md) 작성. [재감사 51](docs/audit/audit_report_51.md)에서 A50-DBG-01 종결, P6 PASS. [P7 공통 세션과 명령](docs/V04_P7_SESSION.md) 구현 후 [재감사 53](docs/audit/audit_report_53.md)에서 P7 PASS. [재감사 55](docs/audit/audit_report_55.md)에서 감사 54 세 건 종결. [재감사 56](docs/audit/audit_report_56.md)에서 A55-IMP-01 해소 및 P8 PASS. [감사 57](docs/audit/audit_report_57.md)에서 [P9 교환](docs/V04_P9_EXCHANGE.md) PASS. [P10 배포 자동화](docs/V04_P10_RELEASE.md) 구현. [감사 59](docs/audit/audit_report_59.md)에서 A58-IMP-01·DBG-01 종결. 정식 후보 준비, P10 HOLD. [정식 후보 점검](docs/V04_RELEASE_CANDIDATE.md)과 독립 재감사 전 게시 보류. 아래 P 번호는 모두 V04 단계다. 직전 단계의 해당 경계가 완료돼야 다음 통합에 진입한다. 예상과 다른 계약은 먼저 문서에서 조정한다.

|단계·인일|선행 조건과 영향 위치|작업 순서와 위험|완료 조건 및 검증|
|---|---|---|---|
| V04-P0 |3~5 · 인계서, 루트 문서, docs, tests/r8_documentation.rs|의존성 조사→보존→기준 분리→검사 동기화. 과거 판정 오인 방지|복원·링크·변이·빌드·출처 검사 기록 [P0](docs/V04_BASELINE.md)|
| V04-P1 |3~5 · P0와 착수 지시, apps/aihack-tui/src/tui/{mod,input,play_menu}.rs, tests/ui_input_mapping.rs|G02 재현→키 정규화→모달 우선순위→이동·방향→도움말. NumLock/중복 위험|아래 첫 단위, T(ui_input_mapping), 실제 TUI 확인 완료. A40-HW-01 실기표는 비차단 후속|
| V04-P2 |5~8 · P1, runtime/campaign_map.rs, core/domain, runtime/save.rs, tui/render_map.rs|G01·03→시작 분리→방/통로 표식→카메라·역변환→구 저장. 시드 연결성 보전|6분기 계단·문 연결, 80×24/축소/복구·클릭 일치, T(stage7_p13, save_load)와 G01·03|
| V04-P3 |5~9 · P2, runtime/observation.rs, vision, save, tui/labels.rs·render_panels.rs|G04·05→관측 시점 기억→감각·진영→로그 필터. 숨은 정보 유출 위험|미관측 변경 비노출, 재관측·로드 갱신, 동일 종 다른 진영. T(save_validation, stage7_p13)와 화면 대조|
| V04-P4 |6~10 · P3, core/action.rs, runtime, tui/play_menu.rs|43종·UI 대장→입력부터 실행 추적→선택 누락·취소·턴 수정|명령별 경로·거절 사유 기록, 9/10·64/65 경계, T(ui_input_mapping)와 실제 메뉴·마우스|
| V04-P5 |7~12 · P4, content, core, runtime/{observation,save}.rs, tui/input.rs|G06→종류/개체 지식→장비·효과→용기·채무→복구. 저장 손실 주의|130종 분류, 행동표 네 경계와 공개 상태 일치. T(audit37_remediation, save_load, save_validation)|
| V04-P6 |9~16 · P5, core·runtime·apps/aihack-headless, tests|분기·자원·몬스터·주문 연결→N 진행→막힘 수정→F 회귀|N 승천과 사망 갈래, 도달성 대장, 미도달 목표 HOLD. T(stage7_p13, audit37_remediation, causal_content, long_run)와 N 기록|
| V04-P7 |4~7 · P6, runtime/client.rs·session.rs, tui, 신규 apps/aihack-desktop/src-tauri|SessionAdapter·PublicView→Classic 전환→독립 workspace→Tauri v2.13 Commands·State→슬롯 잠금. 재진입·정보 노출 위험|W 및 [독립 빌드](BUILD_GUIDE.md), game_client_contract와 game_session_contract(runtime), T(save_validation), 중복·충돌·비공개 필드 거절과 명령 권한 검사|
| V04-P8 |8~13 · P7, apps/aihack-desktop|Vite·TypeScript·React→invoke·Canvas→A52-IMP-03 용기 안 동명 물건과 선택 연결→패널·키보드→WebView2 오류·접근성. 초점 누출 위험|D와 실제 WebView에서 G01~06, 입력·확대·새로고침·권한 거절·선택 AI 비활성 검증|
| V04-P9 |5~8 · P8, tests, Desktop e2e, runtime/save.rs|두 lock의 공통 규칙 확인→대조군 고정→양방향 교환→첫 불일치 수정|W+D, 양 UI 실입력·거절·복귀·리플레이·다음 RNG 결과 차이 0. 구버전 손상 거절|
| V04-P10 |4~7 · P9, Cargo·lock, build.bat/sh, scripts, .github, 고지·README|버전·출처→독립 빌드→ZIP→WebView2 설치/미설치·손상→동일 SHA CI. 숨은 DLL 위험|W+D+R, Classic 단일 EXE와 Desktop 앱 EXE 단독 검증, 두 ZIP·소스·체크섬·Windows x64와 기존 Linux 검증. 게시 별도|

경로 약칭 core/content/runtime은 crates/aihack-*이고 tui는 apps/aihack-tui/src/tui다. 각 단계의 증거는 docs/audit/의 신규 번호 보고서에 SHA·환경·명령·결과·실패 재현 위치를 남기고 원시 산출물은 target/v04/P번호/실행ID에 격리한다. 미해결 원본은 정리 전에 프로젝트 내 보존 경로와 해시를 보고서에 남긴다. P0은 색인 자체가 작업 기록이다.

- T는 각 이름마다 `cargo test --locked -p aihack --test 이름`, W는 `cargo test --workspace --all-targets --locked` 및 BUILD_GUIDE의 포맷·Clippy다. 기존 테스트가 새 동작을 검사하지 않으면 해당 단계에서 회귀를 추가한다.
- D는 P8의 [Desktop 빌드·타입·WebView 실경로](BUILD_GUIDE.md) 전체다. R은 P10에서 build.bat와 bash build.sh의 기존 검증 번들을 보존하고 별도 Windows Desktop 작업과 결합해 사용자 ZIP을 검증한다. D는 Windows에서 실행한다. P10의 로컬 미리보기와 동일 커밋의 정식 R 판정을 구분한다.
- Tauri v2.13 기준 8시간당 1인일로 총 59~100인일, P0 제외 56~95인일이다. 직전 P0 견적 대비 P7의 별도 전송·프로세스 관리 제거로 1인일 감소, P8의 UI 통신 단순화로 0~1인일 감소, P10의 WebView2 부재·DLL·독립 빌드 검증으로 1인일 증가를 예상한다. P7 분리와 P8 실기 결과로 재산정한다. 추가 OS와 장비·승인 대기는 제외한다.

## Audit 44 이관

A44-DBG-01 Minor의 [검사 결과와 잔여 한계](docs/V04_P9_EXCHANGE.md)를 P9 감사에서 확인한다. 정상 저장과 형식상 유효한 비공개 이벤트 참조 삽입, 중복·범위 오류, 이전 형식의 착지 증거 부재를 양방향 교환에서 대조한다. 외부 저장의 이력 무시 또는 발생 당시 검증 가능성, AI 전달 범위를 [ADR-0046](DESIGN_DECISIONS.md)에 따라 재평가한다.

## 이관 항목과 V04-P2

- A40-HW-01은 실기 후속이다. 101/103키 × NumLock 켬·끔에서 장치·터미널, 패드·숫자열·중앙 5의 전달 코드, 방향·직업·목록, 반복과 재입력 결과를 기록한다.
- A41-IMP-01은 P4에서 Right Press → Tab/BackTab → Right Repeat의 연속성과 직업 1 → Tab → 1 차단을 함께 시정·검증했다. Audit 46 Re-audit #1에서 Verified로 종결했다.
- A41-DBG-01 Minor는 P0 문서 검사 유지보수 때 처리한다. Audit 390, v0.3.0-rc.1 오허용과 v0.4.0 UNVERIFIED 오거부를 기존 변이·정상 인용과 함께 검사한다. 두 Minor 모두 P2 비차단이다.
- P2 순서는 생성 화면 기본값과 구형 명시 선택 → 생성기 방 경계 재사용과 공개 지형 표현 → 카메라·여백 클릭·축소 복귀 → V1/V4 교차 로드와 V3 회귀다. [작업 기록](docs/V04_BASELINE.md)을 따른다.

## V04-P1 구현 기준과 재현 순서

주의할 실제 분기는 tui/mod.rs 1824·2130·2160·2270과 play_menu.rs 170~209·542~558이다. app.menu가 먼저 PgUp/PgDn을 가로채므로 RunState나 keyboard_baseline만 바꾸면 방향 모달에서 빠진다. 일반 메뉴의 PlayMenu::key는 전체 entries를, click은 visible()을 읽는다. 페이지 밖 선택이 의도된 단축키인지 중복 키 오선택인지 P4에서 판정한다.

1. 새 임시 저장 경로의 seed 42 기사에서 l·오른쪽·6을 같은 초기 상태로 비교한다. 기존 dispatcher 입력과 결과 좌표·턴·반응을 먼저 기록하고 실패 회귀를 만든다.
2. [입력 계약](designs.md)대로 KeyEvent를 방향으로 변환한다. 화면마다 독립 키 표를 만들지 않는다. Playing 이동과 열기·던지기 방향 선택을 같은 변환에 연결하고 직업·목록·페이지·문자 입력은 먼저 소비한다.
3. 이동 성공·막힘·범프는 대응 문자키와 같은 intent·턴·월드·로그여야 한다. Esc와 미지원 키는 무턴, 길게 누른 키는 전환 직후 선택을 확정하지 않는다. 저장 복구 후 다음 행동을 비교한다.
4. T(ui_input_mapping), cargo test --locked -p aihack-tui, 실제 터미널과 101/103키 NumLock 양쪽 결과를 구분한다. Audit 41에 따라 실기 미실시는 비차단 후속이다. 엔진 방향 규칙·세이브 형식·기본 시작 변경은 이 단위에서 제외한다.
