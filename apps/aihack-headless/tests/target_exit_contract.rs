use aihack_ai_contract::CommandIntent;
use aihack_runtime::{
    save::{ArtifactStore, ReplayLineV1},
    GameSession,
};
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

struct FixtureRoot(std::path::PathBuf);
impl FixtureRoot {
    fn new() -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "aihack-target-exit-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path.canonicalize().unwrap())
    }
    fn path(&self) -> &Path {
        &self.0
    }
}
impl Drop for FixtureRoot {
    fn drop(&mut self) {
        // 이 테스트가 새로 만든 정확한 임시 root만 정리한다.
        if self.0.parent() == std::env::temp_dir().canonicalize().ok().as_deref()
            && self.0.canonicalize().ok().as_ref() == Some(&self.0)
        {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
}

fn run(root: &Path, policy: &str, target: &str) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_aihack-headless"));
    command.current_dir(root).args([
        "--load",
        "start.json",
        "--policy",
        policy,
        "--turns",
        target,
        "--report",
        "result.json",
        "--save",
        "output.json",
        "--replay-out",
        "output.jsonl",
    ]);
    if policy == "replay-file" {
        command.args(["--replay-in", "input.jsonl"]);
    }
    command.output().unwrap()
}

#[test]
fn actual_cli_lower_equal_higher_targets_preserve_inputs_and_map_exit_codes() {
    let root = FixtureRoot::new();
    let runtime = root.path().join("runtime");
    let store = ArtifactStore::open(&runtime).unwrap();
    let mut session = GameSession::new_for_playing(42);
    for _ in 0..2 {
        assert!(session.submit(CommandIntent::Wait).accepted);
    }
    store
        .save_session(&session, Path::new("start.json"))
        .unwrap();
    let initial_hash = session.snapshot().stable_hash().0;
    let outcome = session.submit(CommandIntent::Wait);
    let line = ReplayLineV1 {
        turn_before: 2,
        command: CommandIntent::Wait,
        snapshot_hash_after: outcome.snapshot_hash.clone(),
        outcome,
    };
    store
        .append_replay_lines(Path::new("input.jsonl"), &[line])
        .unwrap();
    let save_before = fs::read(runtime.join("start.json")).unwrap();
    let replay_before = fs::read(runtime.join("input.jsonl")).unwrap();

    for policy in ["wait-v1", "survival-v1", "replay-file"] {
        for target in ["1", "2", "3"] {
            fs::write(runtime.join("output.json"), b"save sentinel").unwrap();
            fs::write(runtime.join("output.jsonl"), b"").unwrap();
            let output = run(root.path(), policy, target);
            let report: serde_json::Value =
                serde_json::from_slice(&fs::read(runtime.join("result.json")).unwrap()).unwrap();
            assert_eq!(fs::read(runtime.join("start.json")).unwrap(), save_before);
            assert_eq!(
                fs::read(runtime.join("input.jsonl")).unwrap(),
                replay_before
            );
            assert_eq!(
                output.status.code(),
                Some(if target == "1" { 2 } else { 0 }),
                "{policy} target={target}, stderr={}",
                String::from_utf8_lossy(&output.stderr)
            );
            if target == "1" {
                assert!(output.stdout.is_empty());
                assert!(String::from_utf8_lossy(&output.stderr)
                    .contains("target turn 1 is before loaded turn 2"));
                assert_eq!(report["error"]["TargetBeforeCurrent"]["turn"], 2);
                assert_eq!(report["accepted_turns"], 0);
                assert_eq!(report["submitted_commands"], 0);
                assert_eq!(report["final_hash"], initial_hash);
                assert_eq!(
                    fs::read(runtime.join("output.json")).unwrap(),
                    b"save sentinel"
                );
                assert!(fs::read(runtime.join("output.jsonl")).unwrap().is_empty());
            } else {
                assert!(output.stderr.is_empty());
                assert_eq!(report["accepted_turns"], if target == "2" { 0 } else { 1 });
                assert_eq!(
                    report["submitted_commands"],
                    if target == "2" { 0 } else { 1 }
                );
                let saved = store.load_session(Path::new("output.json")).unwrap();
                assert_eq!(saved.turn(), target.parse::<u64>().unwrap());
                if target == "2" {
                    assert_eq!(report["final_hash"], initial_hash);
                }
            }
        }
    }
}

#[test]
fn actual_cli_replay_progress_failure_remains_exit_one() {
    let root = FixtureRoot::new();
    let runtime = root.path().join("runtime");
    let store = ArtifactStore::open(&runtime).unwrap();
    let mut session = GameSession::new_for_playing(42);
    for _ in 0..2 {
        session.submit(CommandIntent::Wait);
    }
    store
        .save_session(&session, Path::new("start.json"))
        .unwrap();
    store.write_atomic(Path::new("input.jsonl"), b"").unwrap();
    let output = run(root.path(), "replay-file", "3");
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("replay ended before target"));
    assert!(!runtime.join("output.json").exists());
}

#[test]
fn equipped_header_restores_build_and_rejects_conflicts() {
    let root = FixtureRoot::new();
    let runtime = root.path().join("runtime");
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_aihack-headless"))
            .current_dir(root.path())
            .args(args)
            .output()
            .unwrap()
    };
    for (id, build) in [
        ("basic", vec!["--role", "knight"]),
        (
            "custom",
            vec!["--role", "scout", "--race", "elf", "--alignment", "neutral"],
        ),
    ] {
        let file = format!("{id}.jsonl");
        let mut args = vec![
            "--seed",
            "17",
            "--turns",
            "3",
            "--replay-out",
            &file,
            "--save",
            "goal.json",
        ];
        args.extend(build);
        let out = run(&args);
        assert!(out.status.success(), "{out:?}");
        let trace = fs::read_to_string(runtime.join(&file)).unwrap();
        assert!(trace.lines().next().unwrap().contains("equipped-v3"));
        assert!(!trace.contains("hero_name"));
        let replay = [
            "--policy",
            "replay-file",
            "--turns",
            "3",
            "--replay-in",
            &file,
            "--save",
            "actual.json",
        ];
        let out = run(&replay);
        assert!(out.status.success(), "{out:?}");
        assert_eq!(
            fs::read(runtime.join("goal.json")).unwrap(),
            fs::read(runtime.join("actual.json")).unwrap()
        );
        let mut conflict = replay.to_vec();
        conflict.extend(["--seed", "18"]);
        assert_eq!(run(&conflict).status.code(), Some(2));
        for field in ["replay_version", "start_hash"] {
            let (line, rest) = trace.split_once('\n').unwrap();
            let mut header: serde_json::Value = serde_json::from_str(line).unwrap();
            header[field] = if field == "replay_version" {
                99.into()
            } else {
                "123".into()
            };
            fs::write(runtime.join(&file), format!("{header}\n{rest}")).unwrap();
            assert_eq!(run(&replay).status.code(), Some(2));
        }
    }
    let out = run(&[
        "--load",
        "goal.json",
        "--turns",
        "4",
        "--replay-out",
        "resume.jsonl",
        "--save",
        "continued.json",
    ]);
    assert!(out.status.success(), "{out:?}");
    let replay = [
        "--policy",
        "replay-file",
        "--turns",
        "4",
        "--replay-in",
        "resume.jsonl",
        "--save",
        "resumed.json",
    ];
    assert_eq!(run(&replay).status.code(), Some(2));
    let mut args = replay.to_vec();
    args.extend(["--load", "goal.json"]);
    assert!(run(&args).status.success());
    assert_eq!(
        fs::read(runtime.join("continued.json")).unwrap(),
        fs::read(runtime.join("resumed.json")).unwrap()
    );
}

#[test]
fn audit71_preflight_preserves_inputs_and_all_outputs() {
    let root = FixtureRoot::new();
    let runtime = root.path().join("runtime");
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_aihack-headless"))
            .current_dir(root.path())
            .args(args)
            .output()
            .unwrap()
    };
    assert!(run(&[
        "--role",
        "knight",
        "--seed",
        "17",
        "--turns",
        "2",
        "--save",
        "hero",
        "--replay-out",
        "trace",
        "--report",
        "ok"
    ])
    .status
    .success());
    let hero = fs::read(runtime.join("hero")).unwrap();
    let trace = fs::read(runtime.join("trace")).unwrap();
    let mut misses = vec![];
    let mut cases = vec![
        "--load reports/long-run-17.json",
        "--load hero --report ./hero",
        "--load hero --replay-out hero",
        "--policy replay-file --replay-in reports/long-run-17.json",
        "--policy replay-file --replay-in trace --report ./trace",
        "--policy replay-file --replay-in trace --save trace --report out",
        "--role knight --seed 17 --save reports/long-run-17.json",
        "--role knight --seed 17 --replay-out reports/long-run-17.json",
        "--save out --report ./out --replay-out other",
        "--save out --replay-out out --report other",
        "--save other --replay-out out --report ./out",
        "--save out --report out/report",
    ];
    if cfg!(windows) {
        cases.extend([
            "--replay-out Ä --report ä",
            "--load hero --report ./HERO",
            "--save out --report OUT",
        ]);
    }
    for command in cases {
        let args: Vec<_> = command.split_whitespace().collect();
        let source = args.chunks_exact(2).find_map(|pair| match pair[0] {
            "--load" => Some((pair[1], &hero)),
            "--replay-in" => Some((pair[1], &trace)),
            _ => None,
        });
        // 2턴 저장보다 작은 목표와 재생 끝을 넘는 목표는 실패 보고서가 생기는 경계다.
        let targets: &[&str] = if args.contains(&"--load") {
            &["1", "3"]
        } else if args.contains(&"--replay-in") {
            &["2", "4"]
        } else {
            &["2"]
        };
        for &turns in targets {
            let case = FixtureRoot::new();
            let dir = case.path().join("runtime");
            fs::create_dir_all(dir.join("reports")).unwrap();
            if let Some((name, input)) = source {
                fs::write(dir.join(name), input).unwrap();
            }
            let output = Command::new(env!("CARGO_BIN_EXE_aihack-headless"))
                .current_dir(case.path())
                .args(&args)
                .args(["--turns", turns])
                .output()
                .unwrap();
            let intact = source
                .is_none_or(|(name, input)| fs::read(dir.join(name)).ok().as_ref() == Some(input));
            let no_extra = fs::read_dir(&dir).unwrap().count()
                + fs::read_dir(dir.join("reports")).unwrap().count()
                == 1 + usize::from(source.is_some());
            let rejected =
                String::from_utf8_lossy(&output.stderr).contains("require separate files");
            if output.status.code() != Some(2) || !rejected || !intact || !no_extra {
                misses.push(format!(
                    "{args:?} target {turns} exit {:?} original {intact} no_extra {no_extra}",
                    output.status.code()
                ));
            }
        }
    }
    assert!(run(&[
        "--load",
        "hero",
        "--save",
        "./hero",
        "--turns",
        "3",
        "--policy",
        "wait-v1",
        "--report",
        "continued"
    ])
    .status
    .success());
    assert_ne!(fs::read(runtime.join("hero")).unwrap(), hero);
    let fail = run(&[
        "--policy",
        "replay-file",
        "--replay-in",
        "trace",
        "--turns",
        "4",
        "--report",
        "failure",
    ]);
    assert_eq!(fail.status.code(), Some(1));
    assert!(runtime.join("failure").is_file());
    assert_eq!(fs::read(runtime.join("trace")).unwrap(), trace);
    assert!(misses.is_empty(), "{}", misses.join("\n"));
}
