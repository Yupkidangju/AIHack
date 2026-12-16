use aihack_ai_contract::{CommandIntent as C, Direction as D, GameEvent, Role};
use aihack_runtime::{save::SaveDataV1, GameClient, GameSession};
fn knight() -> GameSession {
    let mut g = GameSession::try_new(42).unwrap();
    assert!(g.submit(C::Wait).accepted);
    assert!(g.submit(C::StartCampaign { role: Role::Knight }).accepted);
    g
}
fn original(name: &str) -> SaveDataV1 {
    if let Some(dir) = std::env::var_os("AIHACK_A44_DIR") {
        return serde_json::from_slice(
            &std::fs::read(std::path::PathBuf::from(dir).join(format!("{name}-save.json")))
                .unwrap(),
        )
        .unwrap();
    }
    let mut g = knight();
    let item = g.observation().inventory[0].item;
    let commands = if name == "terminal" {
        vec![C::Wield { item }, C::Move(D::South)]
    } else {
        let mut path = vec![C::Move(D::East); 5];
        path.extend([
            C::Move(D::South),
            C::Open(D::East),
            C::Throw {
                item,
                direction: D::East,
            },
        ]);
        path
    };
    for cmd in commands {
        assert!(g.submit(cmd).accepted);
    }
    g.to_save_data()
}

#[test]
fn private_movement_reference_is_rejected() {
    let mut s = original("terminal");
    let game = GameSession::from_save_data(s.clone()).unwrap();
    assert_eq!(game.revision().snapshot_hash.0, "dd068f4f2a03c6f8");
    assert!(matches!(s.event_log[4],GameEvent::EntityMoved{to,..} if to.x==64));
    assert!(!game.observation().last_events.contains(&s.event_log[4]));
    s.public_event_indices.insert(4, 4);
    assert!(
        GameSession::from_save_data(s).is_err(),
        "private movement exposed via index 4"
    );
}
#[test]
fn unobserved_landing_cannot_gain_impossible_witness() {
    let mut s = original("landing");
    s.seen_landings.clear();
    let g = GameSession::from_save_data(s.clone()).unwrap();
    assert!(matches!(s.event_log[29],GameEvent::ItemThrown{to,..} if to.x==30));
    assert!(!g.observation().last_events.contains(&s.event_log[29]));
    s.seen_landings.push(29);
    assert!(
        GameSession::from_save_data(s).is_err(),
        "distant landing exposed via index 29"
    );
}

use aihack_runtime::{
    adapter::SessionAdapter,
    save::{ArtifactStore, ReplayLineV1},
};
use std::{fs, path::Path};

fn checkpoint(dir: &Path, name: &str, g: &GameSession) {
    ArtifactStore::open(dir)
        .unwrap()
        .save_session(g, Path::new(&format!("{name}.json")))
        .unwrap();
    let view = SessionAdapter::from(g.clone()).view("control");
    fs::write(
        dir.join(format!("{name}.view")),
        serde_json::to_vec(&view).unwrap(),
    )
    .unwrap();
}

#[test]
fn uninterrupted_and_resumed_replay() {
    let dir = std::env::var_os("AIHACK_P9_CAPTURE").map(std::path::PathBuf::from);
    if let Some(path) = &dir {
        fs::create_dir(path.join("control")).unwrap();
    }
    let dir = dir.map(|p| p.join("control"));
    let mut g = knight();
    let item = |letter| {
        g.observation()
            .inventory
            .iter()
            .find(|i| i.letter.0 == letter)
            .unwrap()
            .item
    };
    let mut trace = vec![];
    let mut resumed = knight();
    for (i, command) in [
        C::Wield { item: item('a') },
        C::Move(D::East),
        C::Move(D::East),
        C::Move(D::East),
        C::Move(D::East),
        C::Move(D::East),
        C::Move(D::South),
        C::Kick(D::NorthEast),
        C::Quaff { item: item('e') },
        C::Wait,
    ]
    .into_iter()
    .enumerate()
    {
        let turn_before = g.revision().turn;
        let before = g.to_save_data();
        if i == 7 {
            assert!(SessionAdapter::from(g.clone())
                .view("check")
                .actions
                .iter()
                .any(|a| a.label == "Kick NorthEast"));
        }
        let outcome = g.submit(command);
        println!(
            "step={i} {command:?} accepted={} turn={} hash={:?} RNG={:?}",
            outcome.accepted,
            g.revision().turn,
            g.revision().snapshot_hash,
            g.to_save_data().rng_state
        );
        assert_eq!((outcome.accepted, outcome.turn_advanced), (i != 7, i != 7));
        if i == 7 {
            assert_eq!(before, g.to_save_data());
        }
        assert_eq!(resumed.submit(command), outcome);
        resumed = GameSession::from_save_data(resumed.to_save_data()).unwrap();
        assert_eq!(g.observation(), resumed.observation());
        assert_eq!(g.to_save_data(), resumed.to_save_data());
        trace.push(ReplayLineV1 {
            turn_before,
            command,
            outcome,
            snapshot_hash_after: g.revision().snapshot_hash,
        });
        if let Some(path) = &dir {
            checkpoint(path, &i.to_string(), &g);
        }
    }
    let mut replay = knight();
    aihack_headless::run_replay_to_turn(&mut replay, 9, &trace).unwrap();
    assert_eq!(g.to_save_data(), replay.to_save_data());
    if let Some(path) = &dir {
        let store = ArtifactStore::open(path).unwrap();
        store
            .append_replay_lines(Path::new("full.jsonl"), &trace)
            .unwrap();
        store
            .append_replay_lines(Path::new("tail.jsonl"), &trace[9..])
            .unwrap();
    }
    trace[7].outcome.accepted = true;
    let mut bad = knight();
    assert!(aihack_headless::run_replay_to_turn(&mut bad, 9, &trace).is_err());
    assert_eq!(bad.to_save_data(), knight().to_save_data());
}

#[test]
fn compatibility_cases() {
    let dir = std::env::var_os("AIHACK_P9_CAPTURE").map(std::path::PathBuf::from);
    if let Some(path) = &dir {
        fs::create_dir(path.join("cases")).unwrap();
    }
    let case = |name: &str, bytes: Vec<u8>, valid: bool| {
        let restored = serde_json::from_slice(&bytes)
            .ok()
            .and_then(|s| GameSession::from_save_data(s).ok());
        assert_eq!(restored.is_some(), valid, "{name}");
        if let Some(path) = &dir {
            let path = path.join("cases");
            fs::write(path.join(format!("{name}.input")), bytes).unwrap();
            if let Some(g) = restored {
                checkpoint(&path, name, &g);
            }
        }
    };
    case(
        "v1",
        include_bytes!("fixtures/a42_registry_old_v1.json").to_vec(),
        true,
    );
    // 감사 37의 P12 생성 절차로 만든 seed 42 Knight 8층 저장.
    case(
        "v3",
        include_bytes!("fixtures/v04_p9_p12_v3.json").to_vec(),
        true,
    );
    let mut landing = serde_json::to_value(original("landing")).unwrap();
    landing.as_object_mut().unwrap().remove("seen_landings");
    // 재생성한 입력도 당시 저장과 같이 사건 이름이 없는 형식으로 시험한다.
    landing.as_object_mut().unwrap().remove("item_notes");
    case("landing", serde_json::to_vec(&landing).unwrap(), true);
    for name in [
        "terminal",
        "private",
        "duplicate",
        "range",
        "v2",
        "distant",
        "truncated",
    ] {
        let mut s = original(if name == "distant" {
            "landing"
        } else {
            "terminal"
        });
        match name {
            "private" => s.public_event_indices.insert(4, 4),
            "duplicate" => s.public_event_indices.insert(0, 0),
            "range" => s.public_event_indices.push(s.event_log.len()),
            "v2" => s.schema_version = 2,
            "distant" => s.seen_landings = vec![29],
            _ => {}
        }
        let mut bytes = serde_json::to_vec(&s).unwrap();
        if name == "truncated" {
            bytes.pop();
        }
        case(name, bytes, name == "terminal");
    }
}
