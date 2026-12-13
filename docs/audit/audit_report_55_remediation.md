# 감사 55 시정 기록 · V04-P8

2026-12-13 KST · Windows x64 · [감사 55 원본](audit_report_55.md) · [화면 계약](../../designs.md) · [P8 실행 안내](../V04_P8_DESKTOP.md)

A54-DBG-01·02와 A54-IMP-01은 재감사 55에서 종결했다. A55-IMP-01을 시정하고 독립 재감사를 기다린다. P8 HOLD, P9 통합 보류다. A50-CAT-01은 별도 HOLD, A44-DBG-01은 P9, A41-DBG-01은 P0 유지보수, 실물 키보드는 비차단 후속이다.

## 재현과 구현

기존 release EXE eade1510…beeff와 감사 54의 정상 저장 두 개를 격리된 새 WebView2 프로필에서 사용했다. [신규 회귀](../../apps/aihack-desktop/tests/audit55.mjs)의 첫 실행 red.log에서 Enter → 1, Begin adventure 클릭, 생성 도중 마지막 빈 슬롯에 저장이 생긴 뒤의 Legacy 클릭 모두 경고 없이 게임을 시작했다. 빈 quick에 저장하는 대조군만 성공했다.

- [화면](../../apps/aihack-desktop/src/main.tsx)은 숫자 직접 시작, Enter·폼 제출, 일반·구형 버튼 모두 같은 시작 함수를 호출한다. [클라이언트](../../apps/aihack-desktop/src/client.ts)의 game_view로 확정 직전의 슬롯 정보를 다시 읽는다. 생성 중 파일이 달라져도 최초 타이틀 조회에만 의존하지 않는다. 조회 실패 시 새 게임을 전송하지 않는다.
- 보호되지 않고 오류가 없는 슬롯이 하나도 없으면 진행 손실을 명시하고 game_new를 보류한다. Cancel이 기본 초점이다. Enter·Esc·클릭으로 취소할 수 있으며 생성값이 남는다. Load existing game은 불러올 슬롯을 선택한다. Play without saving을 명시적으로 선택할 때만 보류한 설정으로 새 게임을 시작한다.
- 저장 창에서는 모두 보호됐을 때 다른 슬롯을 사용하라는 안내를 제거했다. 현재 진행을 교체하는 Load의 손실 안내와 확인을 유지한다. 일시적인 잠금과 변경된 파일을 구분한다. 보호 상태는 Rust가 계속 관리하며 [슬롯 승인 규칙](audit_report_54_remediation.md), 저장 스키마, 명령 형식은 바꾸지 않았다. 시작 전 조회는 예약이 아니므로 플레이 도중 외부 변경이 발생하면 실제 저장 시점의 잠금·버전 검사가 우선한다.

## 실제 WebView2 대조

새 release EXE SHA-256은 e67a981dfede645a5c1a7d0e574fa6c1c1cfac038430d298a6f4036df35dd021이다. 두 압축 표본은 감사 54·55의 quick 1턴(44394052fd1706ad) 및 alternate 2턴(6cf123a8ad9aaed7)과 압축 해제 바이트가 같다.

|조건|결과|
|---|---|
|두 슬롯 보호, 키보드|1·Enter·0에서 경고를 먼저 확인했다. Esc와 기본 Cancel에서 Enter로 취소한 뒤 타이틀의 세션·요청 번호·리비전·슬롯 응답 전체가 동일했다. 경고에서 alternate만 불러오면 새 세션 2턴이 되고 quick 보호는 유지됐다. 다시 타이틀로 돌아가 새 게임을 시작하면 승인된 alternate만 저장 가능했다.|
|두 슬롯 보호, 클릭|Scout와 seed 1234를 선택하고 취소한 뒤 두 설정이 남았다. 저장 없이 시작을 선택해 Scout로 3턴 진행했다. S에서 두 슬롯이 비활성이고 진행 손실 안내가 보였다. WebView 재로딩·슬롯 재조회와 Load 취소 후에도 3턴 응답 전체 및 두 원본이 유지됐다.|
|빈 quick 또는 빈 alternate|다른 한쪽 파일만 둔 두 대조군에서 경고 없이 시작했다. 빈 슬롯에만 새 저장을 만들었고 1턴·RNG 1회·44394052fd1706ad가 일치했다. 이미 있던 파일은 불변이다.|
|생성 중 외부 변경|시작 시 비어 있던 quick을 외부에서 채운 뒤 Legacy 버튼을 눌렀다. 최신 상태로 경고가 나왔고 취소 후 두 저장의 바이트를 유지했다.|

## 재현

[빌드 안내](../../BUILD_GUIDE.md)의 개발 환경에서 실행한다. 새 테스트의 파일 복사는 앱이 시작하기 전에 별도 시험 폴더에서만 수행한다.

~~~powershell
$env:CARGO_TARGET_DIR = "$pwd/target/v04-desktop"
Push-Location apps/aihack-desktop
npm ci
npm run typecheck
npm run build
npm run tauri build -- --no-bundle -- --locked
node --test --test-concurrency=1 tests/audit55.mjs tests/audit54.mjs
Pop-Location
~~~

작업 전 감사 입력 147개와 감사 보존 ZIP 46개 항목을 대조했다. 원본은 target/v04/P8/audit55와 .antigravity/archive/20261213-8a7467b96a23-V04-Audit55에 있다. 시정 자료는 target/v04/P8/fix55, 화면은 target/v04/P8/webview 아래 a55-* 폴더, 보존본은 .antigravity/archive/20261213-8a7467b96a23-V04-Audit55-fix/evidence.zip이다. saved.csv는 새 회귀 5개 폴더의 최종 슬롯 10개를 개별 대조한 결과다. 사용자 저장 및 WebView 프로필은 보관본에 포함하지 않았다.

## 검사 집계와 제한

- red.log는 변경 전 3건 실패와 빈 슬롯 대조 1건 성공, green.log는 같은 조건 4건 성공이다. 이후 반대편 빈 슬롯과 Load 후 타이틀 복귀를 추가했다.
- final.log의 실제 WebView2 표적 20건 중 19건이 첫 실행에서 통과했다. quick 충돌 검사는 재로딩 직후 S 입력에 대한 대화상자 대기에서 시간 초과가 발생했다. 원본 B의 바이트는 유지됐고 같은 EXE의 변경 전 검사 단독 재실행은 성공했다(reload.log). 정확한 원인은 확인되지 않았다. 화면 준비 시점을 분명하게 하기 위해 기존 턴 확인에 canvas:focus 대기를 추가했다. S는 한 번만 입력하며 충돌·보호·원본 대조는 그대로다. 해당 검사의 이전 소스와 시간 초과 화면도 보존했다.
- 기존 Desktop Rust 명령 검사 5건과 문서 검사 14건, TypeScript, Vite, Tauri release·debug 빌드, Desktop Clippy·fmt, 변경한 프런트 파일의 Prettier와 그래프 및 git diff 공백 검사를 확인했다. 기존 LF 변환 예고가 있었다. Rust 제품 코드와 저장 계약은 변경하지 않았다. 이전 150건 전체, 루트 전체 테스트, Linux, 실물 장치, 원격 CI 및 배포는 이번 시정 범위에서 제외했다. A50-CAT-01의 23종과 DemiLich는 별도 HOLD, A44-DBG-01은 P9, A41-DBG-01은 유지보수, 실물 키보드는 비차단 후속이다.

최종 confirm.log에서 감사 54의 5건과 감사 55의 5건을 같은 release로 연속 실행해 10건 전부 통과했다. final.log에서 통과한 나머지 10건과 합쳐 실제 WebView2 고유 20건을 확인했다. 별도 저장·로드 승인이나 자동 덮어쓰기를 추가하지 않았다. P8은 독립 재감사까지 HOLD다.
