use std::path::{Path, PathBuf};

use aihack_ai_contract::{RunState, SnapshotHash};
use aihack_headless::{
    run_replay_all, run_replay_to_turn, run_to_turn_with_trace, HeadlessPolicy, HeadlessRunError,
};
use aihack_runtime::{
    save::{ArtifactStore, ReplayOrigin, ReplayStart},
    GameClient, GameSession,
};
use clap::Parser;
use serde::Serialize;

/// AIHack 결정론적 headless runner의 실행 인자다.
#[derive(Parser, Debug)]
struct Args {
    #[arg(
        long,
        value_parser = [
            "knight",
            "scout",
            "mage",
            "cleric",
            "valkyrie",
            "wizard",
            "rogue",
            "priest",
            "samurai",
            "barbarian",
            "ranger",
            "monk",
            "archeologist",
        ],
        conflicts_with = "load"
    )]
    role: Option<String>,
    #[arg(
        long,
        value_parser = ["human", "elf", "dwarf", "gnome", "orc"],
        conflicts_with = "load",
        requires = "role"
    )]
    race: Option<String>,
    #[arg(
        long,
        value_parser = ["lawful", "neutral", "chaotic"],
        conflicts_with = "load",
        requires = "role"
    )]
    alignment: Option<String>,
    #[arg(long)]
    seed: Option<u64>,
    #[arg(
        long,
        default_value_t = 1000,
        value_parser = clap::value_parser!(u64).range(1..=1_000_000)
    )]
    turns: u64,
    #[arg(long, default_value = "survival-v1")]
    policy: String,
    #[arg(long)]
    save: Option<PathBuf>,
    #[arg(long)]
    load: Option<PathBuf>,
    #[arg(long)]
    replay_out: Option<PathBuf>,
    #[arg(long)]
    replay_in: Option<PathBuf>,
    /// Verify every replay command including zero-turn actions at the end.
    #[arg(long, requires = "replay_in", conflicts_with = "turns")]
    replay_all: bool,
    #[arg(long)]
    report: Option<PathBuf>,
}

fn main() {
    let args = Args::parse();
    if args.replay_all && args.policy != "replay-file" {
        eprintln!("--replay-all requires --policy replay-file");
        std::process::exit(2)
    }
    if args.load.is_some() && args.seed.is_some() {
        eprintln!("cannot combine --load with --seed");
        std::process::exit(2);
    }
    let runtime_root = match runtime_root() {
        Ok(root) => root,
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(2);
        }
    };
    let artifact_store = match ArtifactStore::open(&runtime_root) {
        Ok(store) => store,
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(2);
        }
    };
    let save_path = resolve_runtime_arg(&artifact_store, args.save.as_deref());
    let load_path = resolve_runtime_arg(&artifact_store, args.load.as_deref());
    let replay_in_path = resolve_runtime_arg(&artifact_store, args.replay_in.as_deref());
    let replay_out_path = resolve_runtime_arg(&artifact_store, args.replay_out.as_deref());
    let report_path = resolve_runtime_arg(&artifact_store, args.report.as_deref());
    let (header, trace_in) = if let Some(path) = &replay_in_path {
        artifact_store.read_replay(path).unwrap_or_else(|e| {
            eprintln!("{e}");
            std::process::exit(2)
        })
    } else {
        (None, Vec::new())
    };
    let recorded = header.as_ref().and_then(|h| match h.origin {
        ReplayOrigin::EquippedV2(intent) | ReplayOrigin::EquippedV3(intent) => Some(intent),
        ReplayOrigin::Resume => None,
    });
    if let Some(h) = &header {
        if args.seed.is_some_and(|seed| seed != h.seed)
            || load_path.is_some() != matches!(h.origin, ReplayOrigin::Resume)
        {
            eprintln!("replay seed or resume source conflict");
            std::process::exit(2)
        }
    }
    let seed = header.as_ref().map(|h| h.seed).or(args.seed).unwrap_or(42);
    let mut session = if let Some(path) = &load_path {
        match artifact_store.load_session(path) {
            Ok(session) => session,
            Err(error) => {
                eprintln!("{error}");
                std::process::exit(2);
            }
        }
    } else {
        match if args.role.is_some() || recorded.is_some() {
            GameSession::try_new(seed)
        } else {
            GameSession::try_new_for_playing(seed)
        } {
            Ok(session) => session,
            Err(error) => {
                eprintln!("{error}");
                std::process::exit(2);
            }
        }
    };
    let requested = args.role.as_deref().map(|role| {
        use aihack_ai_contract::{Alignment, CommandIntent, Race, Role};
        let role = match role {
            "knight" => Role::Knight,
            "scout" => Role::Scout,
            "cleric" => Role::Cleric,
            "valkyrie" => Role::Valkyrie,
            "wizard" => Role::Wizard,
            "rogue" => Role::Rogue,
            "priest" => Role::Priest,
            "samurai" => Role::Samurai,
            "barbarian" => Role::Barbarian,
            "ranger" => Role::Ranger,
            "monk" => Role::Monk,
            "archeologist" => Role::Archeologist,
            _ => Role::Mage,
        };
        if args.race.is_some() || args.alignment.is_some() {
            let race = match args.race.as_deref() {
                Some("elf") => Race::Elf,
                Some("dwarf") => Race::Dwarf,
                Some("gnome") => Race::Gnome,
                Some("orc") => Race::Orc,
                _ => role.default_race(),
            };
            let alignment = match args.alignment.as_deref() {
                Some("lawful") => Alignment::Lawful,
                Some("neutral") => Alignment::Neutral,
                Some("chaotic") => Alignment::Chaotic,
                _ => role.default_alignment(),
            };
            CommandIntent::StartCampaignWithBuild {
                role,
                race,
                alignment,
            }
        } else {
            CommandIntent::StartCampaign { role }
        }
    });
    if recorded.is_some() && requested.is_some() && requested != recorded {
        eprintln!("replay build conflict");
        std::process::exit(2)
    }
    let mut origin = load_path.as_ref().map(|_| ReplayOrigin::Resume);
    if let Some(intent) = recorded.or(requested) {
        use aihack_ai_contract::CommandIntent;
        let manual = replay_in_path.is_some() && header.is_none();
        if !manual {
            origin = Some(
                header
                    .as_ref()
                    .map_or(ReplayOrigin::EquippedV3(intent), |h| h.origin.clone()),
            )
        }
        if !session.submit(CommandIntent::Wait).accepted
            || !(if manual {
                session.submit(intent)
            } else if matches!(origin, Some(ReplayOrigin::EquippedV2(_))) {
                session.start_equipped_v2(intent, "")
            } else {
                session.start_equipped(intent, "")
            })
            .accepted
        {
            eprintln!("campaign initialization was rejected (check role/race/alignment combo)");
            std::process::exit(2);
        }
    }
    let start = origin.map(|origin| ReplayStart {
        replay_version: 2,
        seed: session.seed(),
        origin,
        start_hash: session.revision().snapshot_hash,
    });
    if header.is_some() && header != start {
        eprintln!("replay start mismatch");
        std::process::exit(2)
    }
    let initial_turn = session.revision().turn;
    let report_path = report_path.or_else(|| {
        resolve_runtime_arg(
            &artifact_store,
            Some(Path::new(&format!(
                "reports/long-run-{}.json",
                session.observation().seed
            ))),
        )
    });
    // 저장·재생에서 실제 시드를 읽은 뒤 기본 보고서까지 포함한다.
    // 실패 보고서도 이 경계를 통과한 경우에만 기록할 수 있다.
    let paths = [
        ("--load", load_path.as_deref()),
        ("--save", save_path.as_deref()),
        ("--replay-in", replay_in_path.as_deref()),
        ("--replay-out", replay_out_path.as_deref()),
        ("--report", report_path.as_deref()),
    ];
    for (i, &(left, a)) in paths.iter().enumerate() {
        let Some(a) = a else { continue };
        for &(right, b) in &paths[i + 1..] {
            let Some(b) = b else { continue };
            if (left, right) == ("--load", "--save") {
                continue;
            }
            match artifact_store.paths_conflict(a, b) {
                Ok(false) => {}
                Ok(true) => {
                    eprintln!(
                        "{left} and {right} require separate files: {} and {}",
                        a.display(),
                        b.display()
                    );
                    std::process::exit(2)
                }
                Err(error) => {
                    eprintln!("{error}");
                    std::process::exit(2)
                }
            }
        }
    }
    let policy = match args.policy.as_str() {
        "wait-v1" => HeadlessPolicy::wait_v1(),
        "survival-v1" => HeadlessPolicy::survival_v1(),
        "replay-file" => HeadlessPolicy::ReplayFile,
        other => {
            eprintln!("unknown policy: {other}");
            std::process::exit(2);
        }
    };
    let (report, trace) = if policy == HeadlessPolicy::ReplayFile {
        if replay_in_path.is_none() {
            eprintln!("replay-file policy requires --replay-in");
            std::process::exit(2)
        }
        let trace = trace_in;
        let replay = if args.replay_all {
            run_replay_all(&mut session, &trace)
        } else {
            run_replay_to_turn(&mut session, args.turns, &trace)
        };
        match replay {
            Ok(report) => (report, trace),
            Err(error) => {
                write_failure_report(
                    &artifact_store,
                    report_path.as_deref(),
                    &session,
                    policy,
                    (!args.replay_all).then_some(args.turns),
                    initial_turn,
                    &error,
                );
                eprintln!("{error}");
                std::process::exit(runner_exit_code(&error));
            }
        }
    } else {
        if replay_in_path.is_some() {
            eprintln!("--replay-in requires --policy replay-file");
            std::process::exit(2);
        }
        match run_to_turn_with_trace(&mut session, args.turns, policy) {
            Ok(result) => result,
            Err(error) => {
                write_failure_report(
                    &artifact_store,
                    report_path.as_deref(),
                    &session,
                    policy,
                    Some(args.turns),
                    initial_turn,
                    &error,
                );
                eprintln!("{error}");
                std::process::exit(runner_exit_code(&error));
            }
        }
    };
    if let Some(path) = &replay_out_path {
        let result = match &start {
            Some(h) => artifact_store.write_replay(path, h, &trace),
            None => artifact_store.append_replay_lines(path, &trace),
        };
        if let Err(error) = result {
            eprintln!("{error}");
            std::process::exit(2);
        }
    }

    if let Some(path) = &save_path {
        if let Err(error) = artifact_store.save_session(&session, path) {
            eprintln!("{error}");
            std::process::exit(2);
        }
    }
    if let Some(path) = &report_path {
        if let Err(error) = write_report(&artifact_store, path, &report) {
            eprintln!("{error}");
            std::process::exit(2);
        }
    }

    if args.replay_all {
        println!("replay_end=all");
    }
    println!(
        "seed={} policy={} requested_turns={} accepted_turns={} submitted_commands={} final_state={:?} final_hash={}",
        report.seed,
        report.policy.id(),
        report.requested_turns,
        report.accepted_turns,
        report.submitted_commands,
        report.final_state,
        report.final_hash.0
    );
}

fn runtime_root() -> Result<PathBuf, String> {
    Ok(std::env::current_dir()
        .map_err(|error| error.to_string())?
        .join("runtime"))
}

fn runner_exit_code(error: &HeadlessRunError) -> i32 {
    match error {
        HeadlessRunError::TargetBeforeCurrent { .. } => 2,
        _ => 1,
    }
}

fn resolve_runtime_arg(store: &ArtifactStore, input: Option<&Path>) -> Option<PathBuf> {
    input.map(|path| match store.validate_path(path) {
        Ok(path) => path,
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(2);
        }
    })
}

fn write_report(store: &ArtifactStore, path: &Path, report: &impl Serialize) -> Result<(), String> {
    let body = serde_json::to_string_pretty(report).map_err(|error| error.to_string())?;
    store
        .write_atomic(path, body.as_bytes())
        .map_err(|error| error.to_string())
}

#[derive(Serialize)]
struct FailureReport<'a> {
    seed: u64,
    policy: &'static str,
    requested_turns: Option<u64>,
    accepted_turns: u64,
    submitted_commands: u64,
    final_state: RunState,
    final_hash: SnapshotHash,
    error: &'a HeadlessRunError,
}

fn write_failure_report(
    store: &ArtifactStore,
    path: Option<&Path>,
    session: &GameSession,
    policy: HeadlessPolicy,
    requested_turns: Option<u64>,
    initial_turn: u64,
    error: &HeadlessRunError,
) {
    let Some(path) = path else { return };
    let report = FailureReport {
        seed: session.observation().seed,
        policy: policy.id(),
        requested_turns,
        accepted_turns: session.revision().turn.saturating_sub(initial_turn),
        submitted_commands: error.submitted_commands(),
        final_state: session.run_state(),
        final_hash: session.revision().snapshot_hash,
        error,
    };
    if let Err(write_error) = write_report(store, path, &report) {
        eprintln!("{write_error}");
    }
}

#[cfg(test)]
mod tests {
    use super::Args;
    use clap::Parser;

    #[test]
    fn implicit_policy_is_survival_and_turn_bounds_are_closed() {
        let defaults = Args::try_parse_from(["aihack-headless"]).unwrap();
        assert_eq!(defaults.policy, "survival-v1");
        assert_eq!(defaults.turns, 1_000);

        for turns in ["1", "1000000"] {
            assert!(Args::try_parse_from(["aihack-headless", "--turns", turns]).is_ok());
        }
        for turns in ["0", "1000001"] {
            assert!(Args::try_parse_from(["aihack-headless", "--turns", turns]).is_err());
        }
    }
}
