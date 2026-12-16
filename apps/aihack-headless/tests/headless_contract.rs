use aihack_ai_contract::CommandIntent;
use aihack_headless::{run_to_turn, HeadlessPolicy};
use aihack_runtime::{save::ReplayLineV1, GameSession};
use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT_FIXTURE_ID: AtomicU64 = AtomicU64::new(1);
type SaveMutator = Box<dyn FnOnce(&mut serde_json::Value)>;

fn fixture_root(label: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "aihack-headless-{label}-{}-{}",
        std::process::id(),
        NEXT_FIXTURE_ID.fetch_add(1, Ordering::Relaxed)
    ))
}

fn replay_fixture() -> String {
    let mut session = GameSession::new_for_playing(42);
    let command = CommandIntent::Wait;
    let outcome = session.submit(command);
    serde_json::to_string(&ReplayLineV1 {
        turn_before: 0,
        command,
        snapshot_hash_after: outcome.snapshot_hash.clone(),
        outcome,
    })
    .unwrap()
        + "\n"
}

fn run_headless_with_malformed_save(
    root: &std::path::Path,
    name: &str,
    mutator: impl FnOnce(&mut serde_json::Value),
) -> std::process::Output {
    fs::create_dir_all(root.join("runtime/saves")).unwrap();
    let mut value = serde_json::to_value(GameSession::new_for_playing(42).to_save_data()).unwrap();
    mutator(&mut value);
    fs::write(
        root.join("runtime/saves").join(name),
        serde_json::to_vec_pretty(&value).unwrap(),
    )
    .unwrap();
    Command::new(env!("CARGO_BIN_EXE_aihack-headless"))
        .args([
            "--load",
            &format!("saves/{name}"),
            "--turns",
            "1",
            "--policy",
            "wait-v1",
        ])
        .current_dir(root)
        .output()
        .unwrap()
}

#[test]
fn headless_package_runs_through_the_game_client_contract() {
    let mut session = GameSession::new_for_playing(42);

    let report = run_to_turn(&mut session, 1, HeadlessPolicy::wait_v1()).unwrap();

    assert_eq!(report.accepted_turns, 1);
    assert_eq!(report.final_hash.0, "3dd4fe7b6a4fd6fe");
}

#[test]
fn headless_help_uses_current_product_description() {
    let output = Command::new(env!("CARGO_BIN_EXE_aihack-headless"))
        .arg("--help")
        .output()
        .unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();

    assert!(output.status.success());
    assert!(stdout.contains("결정론적 headless runner"));
    assert!(!stdout.contains("v0.1.0"));
    assert!(!stdout.contains("Phase"));
}

#[test]
fn replay_input_and_curdir_output_alias_are_rejected_without_mutating_input() {
    let root = fixture_root("curdir-alias");
    fs::create_dir_all(root.join("runtime/replays")).unwrap();
    let replay = root.join("runtime/replays/run.jsonl");
    fs::write(&replay, replay_fixture()).unwrap();
    let before = fs::read(&replay).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_aihack-headless"))
        .args([
            "--seed",
            "42",
            "--turns",
            "1",
            "--policy",
            "replay-file",
            "--replay-in",
            "replays/run.jsonl",
            "--replay-out",
            "./replays/run.jsonl",
        ])
        .current_dir(&root)
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(fs::read(&replay).unwrap(), before);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn production_headless_rejects_consumer_unsafe_malformed_saves_before_running() {
    let root = fixture_root("malformed-consumer");
    let cases: [(&str, SaveMutator); 8] = [
        (
            "unequipped-ac.json",
            Box::new(|value| {
                value["world"]["entities"]["entities"][0]["payload"]["Actor"]["stats"]["ac"] =
                    serde_json::json!(-1);
            }),
        ),
        (
            "max-turn.json",
            Box::new(|value| value["turn"] = serde_json::json!(u64::MAX)),
        ),
        (
            "max-kills.json",
            Box::new(|value| value["world"]["kill_count"] = serde_json::json!(u32::MAX)),
        ),
        (
            "forged-item.json",
            Box::new(|value| {
                value["world"]["entities"]["entities"][4]["payload"]["Item"]["data"]
                    ["base_price"] = serde_json::json!(u32::MAX);
            }),
        ),
        (
            "allocator-exhausted.json",
            Box::new(|value| {
                value["world"]["entities"]["next_id"] = serde_json::json!(u32::MAX);
            }),
        ),
        (
            "allocator-headroom-gap.json",
            Box::new(|value| {
                value["world"]["entities"]["next_id"] = serde_json::json!(u32::MAX - 1);
            }),
        ),
        (
            "level-depth-max.json",
            Box::new(|value| {
                value["world"]["levels"]["levels"][0]["id"]["depth"] = serde_json::json!(i16::MAX);
                value["world"]["current_level"]["depth"] = serde_json::json!(i16::MAX);
                value["world"]["entities"]["entities"][0]["payload"]["Actor"]["location"]
                    ["OnMap"]["level"]["depth"] = serde_json::json!(i16::MAX);
            }),
        ),
        (
            "wand-charge-shape.json",
            Box::new(|value| {
                let wand = value["world"]["entities"]["entities"]
                    .as_array_mut()
                    .unwrap()
                    .iter_mut()
                    .find(|entity| {
                        entity["payload"]["Item"]["kind"] == serde_json::json!("WandMagicMissile")
                    })
                    .unwrap();
                wand["payload"]["Item"]["charges"] = serde_json::Value::Null;
            }),
        ),
    ];

    for (name, mutator) in cases {
        let output = run_headless_with_malformed_save(&root, name, mutator);
        assert_eq!(
            output.status.code(),
            Some(2),
            "{name} stdout={} stderr={}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
    fs::remove_dir_all(root).unwrap();
}

#[cfg(windows)]
#[test]
fn replay_input_and_case_variant_output_are_rejected_without_mutating_input() {
    let root = fixture_root("case-alias");
    fs::create_dir_all(root.join("runtime/replays")).unwrap();
    let replay = root.join("runtime/replays/run.jsonl");
    fs::write(&replay, replay_fixture()).unwrap();
    let before = fs::read(&replay).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_aihack-headless"))
        .args([
            "--seed",
            "42",
            "--turns",
            "1",
            "--policy",
            "replay-file",
            "--replay-in",
            "replays/run.jsonl",
            "--replay-out",
            "REPLAYS/RUN.JSONL",
        ])
        .current_dir(&root)
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(fs::read(&replay).unwrap(), before);
    fs::remove_dir_all(root).unwrap();
}

#[cfg(windows)]
#[test]
fn replay_windows_name_aliases_are_rejected_without_mutating_input() {
    for alias in [
        "replays/run.jsonl.",
        "replays/run.jsonl..",
        "replays/run.jsonl ",
        "replays/CON",
        "replays/con.trace",
        "replays/COM1.jsonl",
        "replays/LPT9",
        "replays/CONIN$",
    ] {
        let root = fixture_root("windows-name-alias");
        fs::create_dir_all(root.join("runtime/replays")).unwrap();
        let replay = root.join("runtime/replays/run.jsonl");
        fs::write(&replay, replay_fixture()).unwrap();
        let before = fs::read(&replay).unwrap();

        let output = Command::new(env!("CARGO_BIN_EXE_aihack-headless"))
            .args([
                "--seed",
                "42",
                "--turns",
                "1",
                "--policy",
                "replay-file",
                "--replay-in",
                "replays/run.jsonl",
                "--replay-out",
                alias,
            ])
            .current_dir(&root)
            .output()
            .unwrap();

        assert_eq!(
            output.status.code(),
            Some(2),
            "alias={alias} stdout={} stderr={}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(fs::read(&replay).unwrap(), before, "alias={alias}");
        fs::remove_dir_all(root).unwrap();
    }
}

#[test]
fn headless_cli_cleric_role_creates_campaign_save_and_report() {
    let root = fixture_root("cleric-role");
    fs::create_dir_all(root.join("runtime/saves")).unwrap();
    fs::create_dir_all(root.join("runtime/reports")).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_aihack-headless"))
        .args([
            "--seed",
            "42",
            "--role",
            "cleric",
            "--turns",
            "5",
            "--policy",
            "wait-v1",
            "--save",
            "saves/cleric.json",
            "--report",
            "reports/cleric.json",
        ])
        .current_dir(&root)
        .output()
        .unwrap();

    assert_eq!(
        output.status.code(),
        Some(0),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let save_bytes = fs::read(root.join("runtime/saves/cleric.json")).unwrap();
    let save: aihack_runtime::save::SaveDataV1 = serde_json::from_slice(&save_bytes).unwrap();
    assert_eq!(
        save.schema_version,
        aihack_runtime::save::SAVE_SCHEMA_VERSION_V4
    );
    assert_eq!(
        save.world.campaign.unwrap().role,
        aihack_ai_contract::Role::Cleric
    );
    let restored = GameSession::from_save_data(save).unwrap();
    assert_eq!(restored.turn(), 5);
    let report: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join("runtime/reports/cleric.json")).unwrap())
            .unwrap();
    assert_eq!(report["accepted_turns"], 5);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn replay_all_validates_zero_turn_tail_and_preserves_input_on_error() {
    let root = fixture_root("verified-end");
    let dir = root.join("runtime");
    fs::create_dir_all(&dir).unwrap();
    let mut game = GameSession::try_new_for_playing(42).unwrap();
    let mut lines = Vec::new();
    for command in [CommandIntent::Wait, CommandIntent::ShowInventory] {
        let turn_before = game.turn();
        let outcome = game.submit(command);
        assert!(outcome.accepted);
        lines.push(ReplayLineV1 {
            turn_before,
            command,
            snapshot_hash_after: outcome.snapshot_hash.clone(),
            outcome,
        });
    }
    assert_eq!(game.turn(), 1);
    let run = |options: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_aihack-headless"))
            .current_dir(&root)
            .args([
                "--policy",
                "replay-file",
                "--replay-in",
                "trace.jsonl",
                "--save",
                "end.json",
                "--report",
                "out.json",
            ])
            .args(options)
            .output()
            .unwrap()
    };
    let write = |lines: &[ReplayLineV1]| {
        let data = lines
            .iter()
            .map(|l| serde_json::to_string(l).unwrap() + "\n")
            .collect::<String>();
        fs::write(dir.join("trace.jsonl"), &data).unwrap();
        data
    };
    let report = || {
        serde_json::from_slice::<serde_json::Value>(&fs::read(dir.join("out.json")).unwrap())
            .unwrap()
    };
    write(&lines);
    assert!(run(&["--turns", "1"]).status.success());
    assert_eq!(report()["submitted_commands"], 1);
    let ok = run(&["--replay-all"]);
    assert!(
        ok.status.success(),
        "{}",
        String::from_utf8_lossy(&ok.stderr)
    );
    assert_eq!(report()["submitted_commands"], 2);
    let saved = fs::read(dir.join("end.json")).unwrap();
    lines[1].snapshot_hash_after.0 = "bad-tail".into();
    let original = write(&lines);
    assert_eq!(run(&["--replay-all"]).status.code(), Some(1));
    assert_eq!(report()["error"]["ReplayMismatch"]["line"], 2);
    assert_eq!(
        report()["error"]["ReplayMismatch"]["field"],
        "snapshot_hash_after"
    );
    assert_eq!(
        run(&["--turns", "1", "--replay-all"]).status.code(),
        Some(2)
    );
    assert_eq!(fs::read(dir.join("end.json")).unwrap(), saved);
    assert_eq!(
        fs::read_to_string(dir.join("trace.jsonl")).unwrap(),
        original
    );
    fs::remove_dir_all(root).unwrap();
}
