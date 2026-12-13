use std::{
    fs,
    path::{Path, PathBuf},
};

fn project_file(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .unwrap_or_else(|error| panic!("{path} 읽기 실패: {error}"))
}

const HISTORY: &str = "<!-- V03-HISTORY -->";

fn history(path: &str) -> String {
    project_file(path)
        .split_once(HISTORY)
        .expect("역사 구분 누락")
        .1
        .to_owned()
}

const V04_STATUS: &str = "R8/R9 [Audit 32](%docs/audit/audit_report_32.md) · v0.3.0 [Audit 39](%docs/audit/audit_report_39.md) 8e3e7eb Windows CONDITIONAL PASS · v0.4.0 UNVERIFIED · publication HOLD";

fn conflicts_with_baseline(line: &str) -> bool {
    let normalized = line.to_lowercase().replace(['`', '*'], "");
    let lower = normalized.split_whitespace().collect::<Vec<_>>().join(" ");
    let audit = lower.contains("audit ") || lower.contains("audit_report_");
    if declares_current_authority(line)
        || (audit
            && [
                "현재 감사 기준",
                "현행 감사 기준",
                "현재 기준은",
                "current baseline",
                "for all versions",
                "모든 버전",
            ]
            .iter()
            .any(|phrase| lower.contains(phrase)))
    {
        return true;
    }

    let verdict = [
        "pass",
        "통과",
        "合格",
        "通过",
        "通過",
        "verified",
        "승인 완료",
    ]
    .iter()
    .any(|word| lower.contains(word));
    if !verdict {
        return false;
    }
    let mut commits = lower
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|token| {
            (7..=40).contains(&token.len()) && token.bytes().all(|b| b.is_ascii_hexdigit())
        });
    let first = commits.next();
    let head = lower
        .split(|c: char| !c.is_ascii_alphanumeric())
        .any(|word| word == "head");
    if head || lower.contains("0.4.0") {
        return true;
    }
    // 별도 역사 인용도 버전·대상 SHA·플랫폼·조건부 판정이 모두 맞아야 한다.
    if audit || first.is_some() || lower.contains("conditional pass") {
        let tag = "8e3e7eb4534a1fcc62319dafe91a3eaab51a28dd";
        return !(lower.contains("audit 39")
            && !lower.contains("audit 32")
            && lower.contains("v0.3.0")
            && first.is_some_and(|sha| tag.starts_with(sha))
            && commits.next().is_none()
            && lower.contains("windows conditional pass"));
    }
    false
}

fn valid_baseline(active: &str, prefix: &str) -> bool {
    let status = V04_STATUS.replace('%', prefix);
    let roadmap = format!("[V04-P0~P10]({prefix}IMPLEMENTATION_ROADMAP.md)");
    active.lines().filter(|line| *line == status).count() == 1
        && active.contains(&roadmap)
        && !active
            .lines()
            .filter(|line| *line != status)
            .any(conflicts_with_baseline)
}

#[test]
fn v04_scopes_evidence_and_rejects_stale_claims() {
    for path in [
        "spec.md",
        "docs/campaign_spec.md",
        "DESIGN_DECISIONS.md",
        "designs.md",
        "audit_roadmap.md",
        "IMPLEMENTATION_SUMMARY.md",
        "GAP_CLOSURE_ROADMAP.md",
        "BUILD_GUIDE.md",
        "docs/compatibility/README.md",
        "README.md",
        "CHANGELOG.md",
    ] {
        let document = project_file(path);
        assert_eq!(document.matches(HISTORY).count(), 1, "{path}");
        let active = document.split_once(HISTORY).unwrap().0;
        let prefix = "../".repeat(path.matches('/').count());
        assert!(valid_baseline(active, &prefix), "{path}");
    }
    let readme = project_file("README.md");
    let active = readme.split_once(HISTORY).unwrap().0;
    for language in ["한국어", "English", "日本語", "繁體中文", "简体中文"] {
        let heading = format!("## {language}\n");
        let section = active.replace("\r\n", "\n");
        let body = section
            .split_once(&heading)
            .unwrap()
            .1
            .split("\n## ")
            .next()
            .unwrap();
        for term in ["Enter", "24", "runtime/tui/quick-save.json", "Desktop"] {
            assert!(body.contains(term), "{language} {term}");
        }
    }
    for bad in [
        active.replace("audit_report_39", "audit_report_32"),
        active.replace("8e3e7eb Windows CONDITIONAL PASS", "HEAD PASS"),
        active.replace("UNVERIFIED", "PASS"),
        active.replace("IMPLEMENTATION_ROADMAP.md", "tasks/plan.md"),
        format!("{active}\n현재 권위는 report 32이다."),
        format!("{active}\nThe current authority is report 39."),
        format!("{active}\n当前权威是 report 32。"),
        format!("{active}\nv0.4.0 전체 통과"),
        format!("{active}\nHEAD PASS"),
    ] {
        assert!(!valid_baseline(&bad, ""));
    }
    let implementation = project_file("IMPLEMENTATION_ROADMAP.md");
    let audit = project_file("audit_roadmap.md");
    let audit = audit.split_once(HISTORY).unwrap().0;
    for phase in 0..=10 {
        let id = format!("V04-P{phase}");
        assert_eq!(implementation.matches(&format!("| {id} |")).count(), 1);
        assert_eq!(audit.matches(&format!("|{id}|")).count(), 1);
    }
}

#[test]
fn v04_rejects_unscoped_authority_and_wrong_commit_verdicts() {
    let active = format!(
        "{}\n[V04-P0~P10](IMPLEMENTATION_ROADMAP.md)",
        V04_STATUS.replace('%', "")
    );
    let invalid = [
        "현재 감사 기준은 Audit 32입니다.",
        "Audit 39 is the current baseline for all versions.",
        "8a7467b Windows CONDITIONAL PASS",
        "Audit 39 · v0.3.0 · 8a7467b Windows CONDITIONAL PASS",
        "Audit 39 · v0.3.1 · 8e3e7eb Windows CONDITIONAL PASS",
        "Audit 39 · v0.3.0 · 8e3e7eb Windows PASS",
    ];
    let missed: Vec<_> = invalid
        .into_iter()
        .filter(|line| valid_baseline(&format!("{line}\n{active}"), ""))
        .collect();
    assert!(
        missed.is_empty(),
        "accepted invalid declarations: {missed:?}"
    );
    for history in [
        "R8/R9 기록은 Audit 32에 보존했다.",
        "Audit 39 · v0.3.0 · 8e3e7eb Windows CONDITIONAL PASS",
    ] {
        assert!(valid_baseline(&format!("{history}\n{active}"), ""));
    }
}

#[test]
fn v04_desktop_contract_separates_tauri_from_superseded_transport() {
    let decisions = project_file("DESIGN_DECISIONS.md");
    let (active, old) = decisions.split_once("<!-- V04-SUPERSEDED -->").unwrap();
    assert!(old.contains("## ADR-0043") && old.contains("Electron") && old.contains("JSON Lines"));
    for term in [
        "ADR-0044",
        "GameClient",
        "PublicView",
        "AppManifest::commands",
        "State<DesktopState>",
    ] {
        assert!(active.contains(term), "{term}");
    }
    let current = |body: &str| {
        let lower = body.to_lowercase();
        body.contains("Tauri v2.13")
            && !["electron", "preload", "stdio", "aihack-bridge", "rust 자식"]
                .iter()
                .any(|old| lower.contains(old))
    };
    assert!(current(active));
    assert!(!current(&format!("{active}\nElectron main + stdio")));
    assert!(!current(&active.replace("Tauri v2.13", "Tauri v1")));
    for path in [
        "spec.md",
        "designs.md",
        "README.md",
        "IMPLEMENTATION_SUMMARY.md",
        "IMPLEMENTATION_ROADMAP.md",
        "audit_roadmap.md",
        "BUILD_GUIDE.md",
        "docs/V04_BEHAVIOR.md",
        "docs/V04_BASELINE.md",
    ] {
        let document = project_file(path);
        let body = document.split(HISTORY).next().unwrap();
        assert!(current(body), "{path}");
        if path == "BUILD_GUIDE.md" {
            for term in [
                "WebView2",
                "미설치",
                "독립 Cargo workspace",
                "aihack-tui",
                "aihack-headless",
            ] {
                assert!(body.contains(term), "{term}");
            }
        }
    }
}

fn markdown_section<'a>(document: &'a str, heading: &str, next_heading: &str) -> &'a str {
    let start = document
        .find(heading)
        .unwrap_or_else(|| panic!("section 시작 누락: {heading}"));
    let remainder = &document[start..];
    let end = remainder
        .find(next_heading)
        .unwrap_or_else(|| panic!("section 종료 누락: {next_heading}"));
    &remainder[..end]
}

fn gap_row<'a>(roadmap: &'a str, gap_id: &str) -> &'a str {
    roadmap
        .lines()
        .find(|line| line.starts_with(&format!("| {gap_id} |")))
        .unwrap_or_else(|| panic!("gap row 누락: {gap_id}"))
}

fn report_numbers(line: &str) -> Vec<u32> {
    let lower = line.to_ascii_lowercase();
    let mut numbers = Vec::new();
    for prefix in ["audit_report_", "report "] {
        let mut remainder = lower.as_str();
        while let Some(index) = remainder.find(prefix) {
            remainder = &remainder[index + prefix.len()..];
            let digits: String = remainder
                .chars()
                .take_while(|character| character.is_ascii_digit())
                .collect();
            if let Ok(number) = digits.parse::<u32>() {
                numbers.push(number);
            }
        }
    }
    numbers.sort_unstable();
    numbers.dedup();
    numbers
}

fn declares_current_authority(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    let english = lower.find("current authority").is_some_and(|index| {
        let remainder = lower[index + "current authority".len()..].trim_start();
        remainder.starts_with("is ")
            || remainder.starts_with('`')
            || remainder.starts_with(':')
            || remainder.starts_with('는')
    });
    let korean = ["현재 권위", "현재 authority"].iter().any(|phrase| {
        line.find(phrase).is_some_and(|index| {
            let remainder = line[index + phrase.len()..].trim_start();
            ["는", "이며", "이다", "다"]
                .iter()
                .any(|suffix| remainder.starts_with(suffix))
        })
    });
    english
        || korean
        || line.contains("現在の権威は")
        || line.contains("目前權威")
        || line.contains("当前权威")
}

fn reopens_predecessor_work(line: &str, current_report: u32) -> bool {
    if !report_numbers(line)
        .into_iter()
        .any(|report| report < current_report)
    {
        return false;
    }

    let lower = line.to_ascii_lowercase();
    if [
        "no longer",
        "not pending",
        "아니다",
        "않는다",
        "금지",
        "역사적 상태",
        "historical state",
        "もはや",
        "不再",
    ]
    .iter()
    .any(|marker| lower.contains(&marker.to_ascii_lowercase()))
    {
        return false;
    }
    let future_or_pending = [
        "다음 단계",
        "시정 중",
        "진행 중",
        "next step",
        "in progress",
        "pending",
        "次のステップ",
        "進行中",
        "待ち",
        "下一步",
        "进行中",
        "待驗證",
        "待验证",
    ]
    .iter()
    .any(|marker| lower.contains(&marker.to_ascii_lowercase()));
    let work = [
        "구현",
        "시정",
        "검증",
        "독립 재감사",
        "implementation",
        "remediation",
        "verification",
        "independent",
        "local gate",
        "same-sha",
        "ci",
        "bundle",
        "実装",
        "検証",
        "實作",
        "實施",
        "驗證",
        "实施",
        "验证",
    ]
    .iter()
    .any(|marker| lower.contains(&marker.to_ascii_lowercase()));

    future_or_pending && work
}

fn validate_current_authority(
    section: &str,
    current_marker: &str,
    stale_markers: &[&str],
) -> Result<(), String> {
    let count = section.matches(current_marker).count();
    if count != 1 {
        return Err(format!(
            "current authority marker must appear exactly once: marker={current_marker}, count={count}"
        ));
    }
    let current_report = report_numbers(current_marker)
        .into_iter()
        .next()
        .ok_or_else(|| format!("current marker report 번호 누락: {current_marker}"))?;
    for line in section.lines() {
        if declares_current_authority(line) {
            let declared_reports = report_numbers(line);
            if declared_reports.is_empty() {
                return Err(format!("current authority report 번호 누락: {line}"));
            }
            for report in declared_reports {
                if report != current_report {
                    return Err(format!(
                        "predecessor declared as current authority: report={report}, line={line}"
                    ));
                }
            }
        }
        if reopens_predecessor_work(line, current_report) {
            return Err(format!("completed predecessor work reopened: {line}"));
        }
    }
    for stale in stale_markers {
        if section.contains(stale) {
            return Err(format!("stale current authority remains: {stale}"));
        }
    }
    Ok(())
}

#[test]
fn r8_design_and_decision_docs_describe_the_ngpl_release_boundary() {
    let designs = history("designs.md");
    for phrase in [
        "현재 v0.3.0 구현",
        "R8 release contract",
        "## 14. R8 배포 표현 경계",
        "NGPL",
        "complete corresponding source",
    ] {
        assert!(designs.contains(phrase), "designs.md 누락: {phrase}");
    }

    let decisions = history("DESIGN_DECISIONS.md");
    assert!(decisions.contains("## ADR-0030:"));
    assert!(decisions.contains("whole-work NGPL"));

    let compatibility = history("docs/compatibility/README.md");
    assert!(compatibility.contains("NH367-C001..C010 engineering/provenance closed"));
    assert!(compatibility.contains("current authority `docs/audit/audit_report_32.md`"));
    assert!(compatibility.contains("report 31 lifecycle/FIN-F012 independently Closed"));
}

#[test]
fn compatibility_index_matches_all_ten_approved_records() {
    let index = history("docs/compatibility/README.md");
    let indexed_approved = index
        .lines()
        .filter(|line| line.starts_with("| NH367-C") && line.ends_with("| Approved |"))
        .count();
    assert_eq!(indexed_approved, 10, "compatibility index Approved count");

    for number in 1..=10 {
        let id = format!("NH367-C{number:03}");
        let record_name = index
            .lines()
            .find(|line| line.starts_with(&format!("| {id} |")))
            .and_then(|line| line.split('|').nth(3))
            .map(str::trim)
            .map(|name| name.trim_matches('`'))
            .unwrap_or_else(|| panic!("{id} index row 누락"));
        let record = project_file(&format!("docs/compatibility/{record_name}"));
        assert!(record.contains("provenance_status: Approved"), "{id}");
    }
}

#[test]
fn r8_documentation_self_check_is_current_without_rewriting_the_r0_audit() {
    let report = project_file("DOCUMENTATION_AUDIT_REPORT.md");
    assert!(report.contains("**R0 Documentation: PASS**"));
    assert!(report.contains("## 10. R8 문서 동기화 self-check (2026-07-20)"));
    assert!(report.contains("**R8 Documentation Self-check: PASS**"));
    assert!(report.contains("audit_report_21.md` 종결 상태"));
    assert!(report.contains("audit_report_23.md` 역사적 상태"));
    assert!(report.contains("audit_report_26.md` 역사적 최종 상태"));
    assert!(report.contains("audit_report_27.md` 역사적 predecessor 상태"));
    assert!(report.contains("audit_report_28.md` 역사적 predecessor 상태"));
    assert!(report.contains("audit_report_29.md` 역사적 technical predecessor 상태"));
    assert!(report.contains("audit_report_30.md` 역사적 technical predecessor 상태"));
    assert!(report.contains("audit_report_31.md` 역사적 independent closure"));
    assert!(report.contains("audit_report_32.md` 현재 상태"));

    for phrase in [
        "Cargo/README/CHANGELOG 0.3.0",
        "ADR-0030",
        "official LICENSE checksum",
        "complete corresponding source",
        "scripts/r8_checkpoint.sh",
        "scripts/r8_tui_core_flow.sh",
        "AI 구현 문서 표준 12개 항목",
    ] {
        assert!(
            report.contains(phrase),
            "R8 문서 self-check 근거 누락: {phrase}"
        );
    }

    let roadmap = history("audit_roadmap.md");
    for command in [
        "scripts/r8_tui_core_flow.sh",
        "scripts/r6_pty_matrix.sh",
        "scripts/r6_pending_exit_smoke.sh",
    ] {
        assert!(
            roadmap.contains(command),
            "R8 수동 검증 명령 누락: {command}"
        );
    }
}

#[test]
fn historical_r8_sections_preserve_report_32_and_reject_predecessors() {
    const CURRENT: &str = "docs/audit/audit_report_32.md";
    const STALE: &[&str] = &[
        "report 28 remediation `9725c378/32694375654` same-SHA verified",
        "문서 계약 동결 완료 / 구현·검증 진행 중",
    ];

    let readme = history("README.md");
    for (heading, next) in [
        ("### 현재 상태", "### v0.3.0 목표"),
        ("### Current status", "### v0.3.0 target"),
        ("### 現在の状態", "### 現在の実行"),
        ("### 目前狀態", "### 目前執行"),
        ("### 当前状态", "### 当前运行"),
    ] {
        validate_current_authority(markdown_section(&readme, heading, next), CURRENT, STALE)
            .unwrap_or_else(|error| panic!("README {heading}: {error}"));
    }
    let implementation_order = markdown_section(&readme, "### 구현 순서", "### 문서");
    assert!(implementation_order.contains("audit_report_32.md"));
    assert!(!implementation_order.contains("audit_report_26.md` 시정"));
    let document_links = markdown_section(&readme, "### 문서", "## English");
    assert!(document_links.contains("[Current re-audit](docs/audit/audit_report_32.md)"));
    assert!(
        document_links.contains("[current remediation](docs/audit/audit_report_32_remediation.md)")
    );

    let summary = history("IMPLEMENTATION_SUMMARY.md");
    for (heading, next) in [
        ("## 1. 현재 기준과 목표", "## 2. 전체 런타임 흐름"),
        ("## 10. 구현 시작 순서", "## 11. R9 콘텐츠 인과 폐쇄 Task"),
    ] {
        validate_current_authority(markdown_section(&summary, heading, next), CURRENT, STALE)
            .unwrap_or_else(|error| panic!("summary {heading}: {error}"));
    }
    let summary_r9 = &summary[summary.find("## 11. R9 콘텐츠 인과 폐쇄 Task").unwrap()..];
    validate_current_authority(summary_r9, CURRENT, STALE)
        .unwrap_or_else(|error| panic!("summary R9: {error}"));

    let spec = history("spec.md");
    validate_current_authority(
        markdown_section(
            &spec,
            "문서 상태: active implementation target",
            "## 2. 프로젝트 정체성",
        ),
        CURRENT,
        STALE,
    )
    .unwrap_or_else(|error| panic!("spec active header/rules: {error}"));

    let decisions = history("DESIGN_DECISIONS.md");
    validate_current_authority(
        markdown_section(&decisions, "## ADR-0042:", "## ADR-0041:"),
        CURRENT,
        STALE,
    )
    .unwrap();
    assert!(decisions.contains("Status: Superseded in active authority by ADR-0042"));

    let documentation = project_file("DOCUMENTATION_AUDIT_REPORT.md");
    let current_documentation = &documentation[documentation.find("### 10.19").unwrap()..];
    validate_current_authority(current_documentation, CURRENT, STALE).unwrap();

    let roadmap = history("audit_roadmap.md");
    let roadmap_current_start = roadmap.find("final multi-audit report 1").unwrap();
    let roadmap_current_end =
        roadmap_current_start + roadmap[roadmap_current_start..].find("```bash").unwrap();
    let roadmap_current = &roadmap[roadmap_current_start..roadmap_current_end];
    validate_current_authority(roadmap_current, CURRENT, STALE).unwrap();
    assert!(roadmap_current.contains("report 31 successor `8c042d48/32741917348`"));
    let roadmap_final = &roadmap[roadmap.find("현재 구현 판정:").unwrap()..];
    validate_current_authority(roadmap_final, CURRENT, STALE).unwrap();

    let guide = history("BUILD_GUIDE.md");
    let guide_current = &guide[guide.find("기존 report 21~29 계보").unwrap()..];
    validate_current_authority(guide_current, CURRENT, STALE).unwrap();

    let gaps = history("GAP_CLOSURE_ROADMAP.md");
    let gaps_current = &gaps[gaps.find("R0~R8 기존 remediation").unwrap()..];
    validate_current_authority(gaps_current, CURRENT, STALE).unwrap();

    let designs = history("designs.md");
    let designs_header = &designs[..designs.find("## 1. 경험 목표").unwrap()];
    validate_current_authority(designs_header, CURRENT, STALE).unwrap();
    assert!(designs_header
        .contains("report 31 lifecycle/FIN-F012 independently Closed with `8c042d48/32741917348`"));

    let compatibility = history("docs/compatibility/README.md");
    let compatibility_header = &compatibility[..compatibility.find("## 1. 목적").unwrap()];
    validate_current_authority(compatibility_header, CURRENT, STALE).unwrap();
    assert!(compatibility_header
        .contains("report 31 lifecycle/FIN-F012 independently Closed with `8c042d48/32741917348`"));

    let report_29_remediation = project_file("docs/audit/audit_report_29_remediation.md");
    let report_29_header = &report_29_remediation[..report_29_remediation
        .find("## 1. Finding 대조와 결정")
        .unwrap()];
    validate_current_authority(report_29_header, CURRENT, STALE).unwrap();
    assert!(report_29_header.contains("REPORT 31 lifecycle/FIN-F012 independently Closed"));

    let report_30_remediation = project_file("docs/audit/audit_report_30_remediation.md");
    let report_30_header = &report_30_remediation[..report_30_remediation
        .find("## 1. Finding 대조와 결정")
        .unwrap()];
    validate_current_authority(report_30_header, CURRENT, STALE).unwrap();
    assert!(report_30_header
        .contains("REPORT 31 implementation-summary lifecycle/FIN-F012 independently Closed"));

    let report_31_remediation = project_file("docs/audit/audit_report_31_remediation.md");
    let report_31_header = &report_31_remediation[..report_31_remediation
        .find("## 1. Finding 대조와 결정")
        .unwrap()];
    validate_current_authority(report_31_header, CURRENT, STALE).unwrap();
    assert!(report_31_header.contains("R29-DOC-F002 Re-audit #3 / FIN-F012 independently Closed"));

    let report_32_remediation = project_file("docs/audit/audit_report_32_remediation.md");
    let report_32_header = &report_32_remediation[..report_32_remediation
        .find("## 1. Finding 대조와 결정")
        .unwrap()];
    validate_current_authority(report_32_header, CURRENT, STALE).unwrap();
    assert!(report_32_header.contains("R32-DBG-F001·FIN-F015"));

    let valid = format!("현재 권위는 `{CURRENT}`다.");
    assert!(validate_current_authority(&valid, CURRENT, STALE).is_ok());
    for stale in STALE {
        let mutation = format!("{valid}\n{stale}");
        assert!(
            validate_current_authority(&mutation, CURRENT, STALE).is_err(),
            "stale authority mutation was accepted: {stale}"
        );
    }
    for stale_current in [
        "report 29가 현재 authority다.",
        "현재 권위는 `docs/audit/audit_report_30.md`다.",
        "The current authority is `docs/audit/audit_report_30.md`.",
        "現在の権威は `docs/audit/audit_report_30.md` です。",
        "目前權威是 `docs/audit/audit_report_30.md`。",
        "当前权威是 `docs/audit/audit_report_30.md`。",
        "현재 권위는 `docs/audit/audit_report_31.md`다.",
        "The current authority is `docs/audit/audit_report_31.md`.",
        "現在の権威は `docs/audit/audit_report_31.md` です。",
        "目前權威是 `docs/audit/audit_report_31.md`。",
        "当前权威是 `docs/audit/audit_report_31.md`。",
        "현재 권위는 미정이다.",
    ] {
        let mutation = format!("{valid}\n{stale_current}");
        assert!(
            validate_current_authority(&mutation, CURRENT, STALE).is_err(),
            "predecessor current mutation was accepted: {stale_current}"
        );
    }
    assert!(validate_current_authority(&valid.replace("32", "31"), CURRENT, STALE).is_err());
}

#[test]
fn historical_release_sections_reject_known_stale_statuses() {
    let summary = history("IMPLEMENTATION_SUMMARY.md");
    let baseline = markdown_section(&summary, "## 1. 현재 기준과 목표", "## 2. 전체 런타임 흐름");
    assert!(baseline.contains("report 23/24 finding"));
    assert!(baseline.contains("audit_report_32.md"));
    assert!(baseline.contains("partial evidence"));
    for stale in [
        "다음 release 범위는 아직 완료되지 않았다",
        "- Linux/Windows 원격 CI evidence",
        "- R6 독립 감사",
        "- NetHack 출처·호환성 trace",
        "report 20 문서 HOLD 시정의 독립 재감사",
        "report 20 active-state/false-green HOLD 시정 후 독립 재감사 대기",
    ] {
        assert!(
            !baseline.contains(stale),
            "summary stale 상태 잔존: {stale}"
        );
    }

    let gaps = history("GAP_CLOSURE_ROADMAP.md");
    let license = gap_row(&gaps, "G-LICENSE-001");
    assert!(license.contains("audit_report_21.md"));
    assert!(license.contains("2519bc8e0ede81c39f46b5778e62a41d4ca66901"));
    assert!(license.contains("32107862171"));
    assert!(license.ends_with("| Closed |"));

    let build = gap_row(&gaps, "G-BUILD-004");
    assert!(build.contains("2519bc8e0ede81c39f46b5778e62a41d4ca66901"));
    assert!(build.contains("32107862171"));
    assert!(build.ends_with("| Closed |"));

    let documentation = gap_row(&gaps, "G-DOC-001");
    assert!(documentation.contains("audit_report_21.md"));
    assert!(documentation.ends_with("| Closed |"));
    for verified in ["G-BUILD-006", "G-TEST-003", "G-DOC-004", "G-SEC-001"] {
        assert!(
            gap_row(&gaps, verified).ends_with("| Verified |"),
            "{verified} 현재 상태 불일치"
        );
    }
    for verified in ["G-CORE-004", "G-DOC-006", "G-SEC-003", "G-UI-002"] {
        assert!(
            gap_row(&gaps, verified).ends_with("| Verified |"),
            "{verified} 현재 상태 불일치"
        );
    }
    let final_gap = gap_row(&gaps, "G-FINAL-001");
    assert!(final_gap.contains("report 31"));
    assert!(final_gap.contains("report 32"));
    assert!(!final_gap.ends_with("| Closed |"));
    assert!(gap_row(&gaps, "G-DOC-009").ends_with("| Closed |"));
    assert!(gap_row(&gaps, "G-BUILD-007").ends_with("| Implemented |"));
    for active in [
        "G-CORE-005",
        "G-DATA-003",
        "G-DOC-007",
        "G-SEC-004",
        "G-UI-003",
        "G-CORE-006",
        "G-DOC-008",
    ] {
        let row = gap_row(&gaps, active);
        assert!(
            !row.ends_with("| Closed |"),
            "{active} 독립 closure 전 Closed 금지"
        );
    }
    for row in gaps.lines().filter(|line| line.starts_with("| G-")) {
        assert!(
            !row.contains("Closed /"),
            "compound closed 상태 금지: {row}"
        );
        assert!(
            !row.contains("Implemented /"),
            "compound implemented 상태 금지: {row}"
        );
    }

    let causal_report = project_file("docs/audit/audit_report_22.md");
    assert!(causal_report.contains("Initial Finding과 현재 시정 상태"));
    assert!(causal_report.contains("independent re-audit pending"));
    assert!(causal_report.contains("2026-10-31"));

    let guide = history("BUILD_GUIDE.md");
    let workspace_test = guide
        .lines()
        .find(|line| {
            line.starts_with("- [x]")
                && line.contains("cargo test --workspace --all-targets --locked`")
        })
        .expect("BUILD_GUIDE workspace test checklist 누락");
    assert!(workspace_test.contains("전체 PASS"));
    assert!(!workspace_test.contains("342 tests"));
    assert!(!workspace_test.contains("343 tests"));
}

#[test]
fn historical_r9_status_requires_field_only_pairs_and_new_ci() {
    let spec = history("spec.md");
    let r9 = markdown_section(&spec, "## 19. R9 후속 목표", "### 19.1 목표");
    assert!(r9.contains("9종 모두 동일 flow에서 대상 field/state만 neutralize"));
    assert!(r9.contains("SHA `ea7822a5`/Actions `32683076204`"));
    assert!(!r9.contains("gold/no-gold production pair와 독립 negative matrix를 시정 중"));
    assert!(!r9.contains("actual producer-removal matrix는 시정 중"));
}

#[test]
fn lifecycle_gate_rejects_predecessor_current_and_completed_work_reopen() {
    const CURRENT: &str = "docs/audit/audit_report_32.md";
    let valid = format!(
        "현재 권위는 `{CURRENT}`다.\nreport 31 successor `8c042d48/32741917348`는 independently Closed다."
    );
    assert!(validate_current_authority(&valid, CURRENT, &[]).is_ok());

    for mutation in [
        "report 29가 현재 authority이며 ADR-0039 시정 전이다.",
        "다음 단계는 `docs/audit/audit_report_30.md`의 ADR-0040 구현이다.",
        "report 30 local gate와 clean same-SHA 양 OS CI는 pending이다.",
        "다음 단계는 `docs/audit/audit_report_31.md` lifecycle 구현과 CI다.",
    ] {
        let mutated = format!("{valid}\n{mutation}");
        assert!(
            validate_current_authority(&mutated, CURRENT, &[]).is_err(),
            "generic lifecycle mutation was accepted: {mutation}"
        );
    }
}

#[test]
fn implementation_summary_does_not_reopen_completed_predecessor_work() {
    let summary = history("IMPLEMENTATION_SUMMARY.md");
    let implementation_order = markdown_section(
        &summary,
        "## 10. 구현 시작 순서",
        "## 11. R9 콘텐츠 인과 폐쇄 Task",
    );
    let r9 = &summary[summary.find("## 11. R9 콘텐츠 인과 폐쇄 Task").unwrap()..];

    assert!(implementation_order.contains("audit_report_32.md"));
    assert!(!implementation_order
        .contains("audit_report_27.md` 시정의 전체 local gate와 새 clean same-SHA 양 OS CI"));
    assert!(!implementation_order.contains("다음 단계는 `docs/audit/audit_report_28.md`"));
    assert!(!implementation_order.contains("다음 단계는 `docs/audit/audit_report_30.md`"));
    assert!(!implementation_order.contains("다음 단계는 `docs/audit/audit_report_31.md`"));
    assert!(!implementation_order.contains("ADR-0040 구현, 전체 local gate"));
    assert!(!r9.contains("새 CI와 독립 재감사 전에는 R9 최종 PASS"));
    assert!(!r9.contains("report 28 시정의 새 CI와 독립 재감사 전"));
    assert!(!r9.contains("report 29가 현재 authority"));
    assert!(r9.contains("Report 31은 R9/Report 29 기술 회귀"));
    assert!(r9.contains("audit_report_32.md"));
}

#[test]
fn sc_cause_contract_ids_map_to_code_and_tests() {
    let spec = history("spec.md");
    let roadmap = history("audit_roadmap.md");
    let summary = history("IMPLEMENTATION_SUMMARY.md");
    let causal_source = project_file("crates/aihack-runtime/src/causal.rs");
    let causal_tests = project_file("tests/causal_content.rs");
    let long_run_tests = project_file("tests/long_run.rs");

    for id in [
        "SC-CAUSE-01",
        "SC-CAUSE-02",
        "SC-CAUSE-03",
        "SC-CAUSE-04",
        "SC-CAUSE-05",
        "SC-CAUSE-06",
        "SC-CAUSE-07",
    ] {
        assert!(spec.contains(id), "spec ID 누락: {id}");
        assert!(
            roadmap
                .lines()
                .any(|line| line.starts_with(&format!("| {id} |"))),
            "audit roadmap 매핑 누락: {id}"
        );
        assert!(
            summary
                .lines()
                .any(|line| line.starts_with(&format!("| {id} |"))),
            "implementation summary 매핑 누락: {id}"
        );
    }

    for symbol in [
        "pub enum CausalWitness",
        "pub const REQUIRED_CAUSAL_WITNESSES",
        "pub struct CausalProjection",
        "pub struct CausalSummary",
        "pub struct CausalWitnessRecord",
        "pub fn observe_monster_speed_pair",
        "pub fn observe_monster_ai_pair",
        "pub fn observe_item_nutrition_pair",
        "pub fn observe_armor_defense_pair",
        "pub fn observe_monster_passive_pair",
        "pub fn observe_monster_difficulty_pair",
        "pub fn observe_prayer_luck_pair",
        "pub fn observe_gold_score_pair",
        "pub fn validate_required",
    ] {
        assert!(
            causal_source.contains(symbol),
            "causal source 책임 누락: {symbol}"
        );
    }
    for test_name in [
        "monster_speed_content_changes_actual_turn_movement",
        "monster_ai_content_changes_actual_turn_intent",
        "monster_passive_content_changes_player_status",
        "armor_content_bonus_changes_player_defense_state",
        "eating_food_changes_nutrition_hunger_and_item_lifecycle",
        "jackal_death_creates_an_edible_corpse_that_changes_hunger",
        "item_base_price_changes_actual_game_over_score",
        "prayer_created_luck_changes_the_next_attack_roll",
    ] {
        assert!(
            causal_tests.contains(&format!("fn {test_name}")),
            "causal content test 누락: {test_name}"
        );
        assert!(
            roadmap.contains(test_name),
            "audit roadmap test 매핑 누락: {test_name}"
        );
    }
    for test_name in [
        "causal_fixture_covers_every_required_witness_for_each_seed",
        "causal_witness_multiset_and_final_hash_are_stable_across_three_runs",
        "causal_validator_rejects_event_only_and_turn_only_changes",
        "causal_field_only_ab_loses_exactly_one_witness_and_preserves_other_records",
        "gold_score_witness_uses_a_paired_production_score",
    ] {
        assert!(
            long_run_tests.contains(&format!("fn {test_name}")),
            "long-run test 누락: {test_name}"
        );
        assert!(
            roadmap.contains(test_name),
            "audit roadmap test 매핑 누락: {test_name}"
        );
    }
}

fn collect_markdown_files(root: &Path, directory: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(directory).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if path.is_dir() {
            let relative = path.strip_prefix(root).unwrap();
            // 설치된 npm 패키지의 README는 프로젝트가 관리하는 문서가 아니다.
            if relative == Path::new("apps/aihack-desktop/node_modules") {
                continue;
            }
            if matches!(
                relative
                    .components()
                    .next()
                    .and_then(|part| part.as_os_str().to_str()),
                Some(".git" | ".archive" | "target" | "legacy_nethack_port_reference")
            ) {
                continue;
            }
            collect_markdown_files(root, &path, out);
        } else if path.extension().and_then(|extension| extension.to_str()) == Some("md") {
            out.push(path);
        }
    }
}

#[test]
fn active_markdown_relative_links_resolve_after_audit_report_relocation() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    collect_markdown_files(root, root, &mut files);
    let mut broken = Vec::new();

    for file in files {
        let content = fs::read_to_string(&file).unwrap();
        let mut check_target = |raw: &str| {
            let raw = raw.trim().trim_matches(['<', '>']);
            let target = raw.split('#').next().unwrap_or_default();
            if target.is_empty()
                || target.starts_with("http://")
                || target.starts_with("https://")
                || target.starts_with("mailto:")
            {
                return;
            }
            let resolved = file.parent().unwrap().join(target.replace("%20", " "));
            if !resolved.exists() {
                broken.push(format!(
                    "{} -> {target}",
                    file.strip_prefix(root).unwrap().display()
                ));
            }
        };
        for line in content.lines() {
            let mut remainder = line;
            while let Some(start) = remainder.find("](") {
                remainder = &remainder[start + 2..];
                let Some(end) = remainder.find(')') else {
                    break;
                };
                check_target(&remainder[..end]);
                remainder = &remainder[end + 1..];
            }
            let trimmed = line.trim();
            if trimmed.starts_with('[') {
                if let Some(separator) = trimmed.find("]:") {
                    if let Some(target) = trimmed[separator + 2..].split_whitespace().next() {
                        check_target(target);
                    }
                }
            }
        }
    }

    assert!(broken.is_empty(), "broken Markdown links: {broken:#?}");
}

#[test]
fn save_permission_contract_matches_platform_guarantees() {
    let spec = history("spec.md");
    let guide = history("BUILD_GUIDE.md");
    let decisions = history("DESIGN_DECISIONS.md");

    for document in [spec, guide, decisions] {
        assert!(document.contains("Unix"));
        assert!(document.contains("0600"));
        assert!(document.contains("Windows"));
        assert!(document.contains("parent directory DACL"));
        assert!(!document.contains("지원 OS 모두에서 owner-only"));
    }
}
