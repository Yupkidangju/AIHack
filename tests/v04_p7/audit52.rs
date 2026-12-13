use super::*;
use aihack_ai_contract::{
    BucStatus, Direction, DirectionalAction as Dir, DoorState, InventoryAction as Inv, Pos,
    TileKind,
};
use aihack_runtime::save::{ArtifactStore, SaveDataV1};
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use std::path::Path;

fn restored(name: &str) -> GameSession {
    if let Some(dir) = std::env::var_os("AIHACK_A52_SAMPLES") {
        let bytes = fs::read(PathBuf::from(dir).join(format!("{name}.json"))).unwrap();
        return GameSession::from_save_data(serde_json::from_slice(&bytes).unwrap()).unwrap();
    }
    let mut s = game().to_save_data();
    s.run_state = match name {
        "empty" => RunState::AwaitingInventorySelection { action: Inv::Read },
        "stale" | "open" => RunState::AwaitingDirection { action: Dir::Open },
        _ => unreachable!(),
    };
    if name == "open" {
        s.world.entities.set_actor_location(
            s.world.player_id,
            s.world.current_level,
            Pos { x: 13, y: 5 },
        );
    }
    GameSession::from_save_data(s).unwrap()
}
fn load(g: &GameSession) -> (Folder, Host, Reply) {
    let dir = Folder::new();
    ArtifactStore::open(&dir.0)
        .unwrap()
        .save_session(g, Path::new("quick-save.json"))
        .unwrap();
    let mut host = Host::open(&dir.0).unwrap();
    let r = view(&mut host);
    let loaded = host.handle(Request::Load(SlotRequest {
        header: header(&r),
        slot_id: SlotId::Quick,
        expected_version: r.slots.unwrap()[0].version.clone(),
    }));
    assert_eq!(loaded.status, "ok");
    assert_eq!(loaded.revision, "0");
    (dir, host, loaded)
}
fn saved(host: &mut Host, dir: &Folder) -> SaveDataV1 {
    let info = view(host);
    let saved = host.handle(Request::Save(SlotRequest {
        header: header(&info),
        slot_id: SlotId::Alternate,
        expected_version: None,
    }));
    assert_eq!(saved.status, "ok");
    let bytes = fs::read(dir.0.join("alternate-save.json")).unwrap();
    let data: SaveDataV1 = serde_json::from_slice(&bytes).unwrap();
    let restored = GameSession::from_save_data(data.clone()).unwrap();
    assert!(
        serde_json::to_vec(&restored.to_save_data()).unwrap() == serde_json::to_vec(&data).unwrap()
    );
    data
}
fn classic_key(app: &mut TuiApp, key: KeyCode) {
    let c = aihack_tui::tui::runtime_event_to_candidate(
        Event::Key(KeyEvent::new(key, KeyModifiers::NONE)),
        80,
        24,
        app,
    )
    .unwrap();
    app.handle_candidate_owned(c).unwrap();
}
fn submit_id(host: &mut Host, r: &Reply, id: &str) -> Reply {
    host.handle(Request::Submit(Submit {
        header: header(r),
        action_id: id.to_owned(),
        choice: (),
    }))
}
fn rejected(g: GameSession, which: impl Fn(&str) -> bool) {
    let (dir, mut host, loaded) = load(&g);
    let source = dir.0.join("quick-save.json");
    let bytes = fs::read(&source).unwrap();
    let start = loaded.view.as_ref().unwrap();
    let choice = start.actions.iter().find(|a| which(&a.label)).unwrap();
    let r = submit_id(&mut host, &loaded, &choice.action_id);
    assert_eq!(r.error_code, Some("ActionRejected"));
    let now = view(&mut host);
    let retry = submit_id(&mut host, &now, &choice.action_id);
    println!(
        "{} rev {} -> {}, request {} -> {}, retry {} {:?}, turn {} -> {}",
        choice.label,
        loaded.revision,
        r.revision,
        loaded.next_request_id,
        now.next_request_id,
        retry.status,
        retry.error_code,
        loaded.turn,
        retry.turn
    );
    assert_eq!(retry.error_code, Some("InvalidChoice"));
    let duplicate = submit_id(&mut host, &now, &choice.action_id);
    assert_eq!(duplicate.error_code, Some("Duplicate"));
    assert_eq!(duplicate.next_request_id, "3");
    assert_eq!(now.next_request_id, "2");
    assert_eq!(retry.next_request_id, "3");
    assert_eq!(r.revision, "1");
    assert_eq!(
        serde_json::to_value(&r.view).unwrap(),
        serde_json::to_value(&now.view).unwrap()
    );
    assert!(now
        .view
        .as_ref()
        .unwrap()
        .actions
        .iter()
        .all(|a| a.action_id != choice.action_id));
    for v in [&r, &now, &retry] {
        assert_eq!(v.session_id, loaded.session_id);
        assert_eq!(v.revision, "1");
        assert_eq!(v.turn, loaded.turn);
        assert!(!v.turn_advanced);
    }
    let mut expected = g.to_save_data();
    expected.run_state = RunState::Playing;
    let data = saved(&mut host, &dir);
    assert_eq!(data.rng_state, expected.rng_state);
    assert!(serde_json::to_value(data).unwrap() == serde_json::to_value(expected).unwrap());
    assert!(fs::read(source).unwrap() == bytes);
}
#[test]
fn old_direction_id_never_becomes_movement() {
    for action in [Dir::Open, Dir::Kick] {
        let mut s = restored("stale").to_save_data();
        s.run_state = RunState::AwaitingDirection { action };
        rejected(GameSession::from_save_data(s).unwrap(), |label| {
            label.ends_with(" East")
        });
    }
}
#[test]
fn rejected_inventory_invalidates_prior_choices() {
    let mut g = game();
    let item = g.observation().inventory[0].item;
    assert!(g.submit(C::Wield { item }).accepted);
    let mut s = g.to_save_data();
    s.world.entities.set_item_buc(item, BucStatus::Cursed);
    s.run_state = RunState::AwaitingInventorySelection { action: Inv::Drop };
    rejected(GameSession::from_save_data(s).unwrap(), |label| {
        label.starts_with("Drop a ")
    });
}
#[test]
fn direction_prompt_describes_real_door() {
    let mut g = restored("open");
    let (dir, mut h, r) = load(&g);
    let v = r.view.as_ref().unwrap();
    let data = serde_json::to_value(v).unwrap();
    assert_eq!(data["prompt"]["action"], "Open");
    let door = Pos { x: 14, y: 5 };
    assert_eq!(
        g.world().current_map().tile(door).unwrap(),
        TileKind::Door(DoorState::Closed)
    );
    assert!(g.submit(C::Move(Direction::East)).accepted);
    let next = h.handle(Request::Submit(submit(&r, "Open East")));
    assert_eq!(
        (next.status, next.revision.as_str(), next.turn.as_str()),
        ("ok", "1", "1")
    );
    let updated = next.view.unwrap();
    assert_eq!(updated.map.player, v.map.player);
    assert_eq!(
        updated
            .map
            .tiles
            .iter()
            .find(|t| t.cell.pos == door)
            .unwrap()
            .cell
            .tile,
        TileKind::Door(DoorState::Open)
    );
    let result = saved(&mut h, &dir);
    assert!(
        serde_json::to_value(result).unwrap() == serde_json::to_value(g.to_save_data()).unwrap()
    );
}
#[test]
fn prompt_cancel_matches_classic_escape_even_without_targets() {
    for state in [
        RunState::AwaitingInventorySelection { action: Inv::Read },
        RunState::AwaitingInventorySelection { action: Inv::Drop },
        RunState::AwaitingDirection { action: Dir::Kick },
        RunState::AwaitingDirection { action: Dir::Close },
        RunState::MorePrompt,
    ] {
        let mut s = restored("empty").to_save_data();
        s.run_state = state;
        let mut g = GameSession::from_save_data(s).unwrap();
        let (dir, mut h, r) = load(&g);
        let original = fs::read(dir.0.join("quick-save.json")).unwrap();
        let v = r.view.as_ref().unwrap();
        let json = serde_json::to_value(v).unwrap();
        let label = if state == RunState::MorePrompt {
            "Continue"
        } else {
            "Cancel"
        };
        println!(
            "prompt {state:?} actions={} {:?}",
            v.actions.len(),
            json["prompt"]
        );
        match state {
            RunState::AwaitingDirection { action } => {
                assert_eq!(json["prompt"]["action"], format!("{action:?}"));
                assert!(v
                    .actions
                    .iter()
                    .any(|a| a.label == format!("{action:?} East")));
            }
            RunState::AwaitingInventorySelection { action } => {
                assert_eq!(json["prompt"]["action"], format!("{action:?}"));
                assert_eq!(v.actions.len() == 1, action == Inv::Read);
            }
            _ => assert!(!v.actions.iter().any(|a| a.label == "Cancel")),
        }
        let cmd = submit(&r, label);
        let mut app = TuiApp::new(g.clone(), UiRuntimeConfig::default());
        classic_key(
            &mut app,
            if state == RunState::MorePrompt {
                KeyCode::Enter
            } else {
                KeyCode::Esc
            },
        );
        let res = h.handle(Request::Submit(cmd));
        assert_eq!(res.session_id, r.session_id);
        assert_eq!(res.revision, "1");
        assert_eq!(res.next_request_id, "2");
        assert!(!res.turn_advanced);
        assert_eq!(res.turn, r.turn);
        assert!(g.submit(C::AcknowledgeMore).accepted);
        assert_eq!(app.revision(), g.revision());
        assert_eq!(app.run_state(), RunState::Playing);
        let data = saved(&mut h, &dir);
        assert_eq!(data.rng_state, g.to_save_data().rng_state);
        assert!(
            serde_json::to_value(data).unwrap() == serde_json::to_value(g.to_save_data()).unwrap()
        );
        let after = view(&mut h);
        let wait = h.handle(Request::Submit(submit(&after, "Wait")));
        assert!(wait.turn_advanced);
        assert_eq!(wait.turn, "1");
        assert!(fs::read(dir.0.join("quick-save.json")).unwrap() == original);
    }
}
fn lock(dir: &Folder) -> fs::File {
    let f = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.0.join("quick-save.lock"))
        .unwrap();
    f.try_lock().unwrap();
    f
}
fn app(dir: &Folder) -> TuiApp {
    TuiApp::new(game(), UiRuntimeConfig::default())
        .with_save_directory(&dir.0)
        .unwrap()
}
fn retry(at_start: bool, writer: bool) {
    let dir = Folder::new();
    let path = dir.0.join("quick-save.json");
    let mut guard = at_start.then(|| lock(&dir));
    let mut a = app(&dir);
    if !at_start {
        a.quick_save().unwrap();
        guard = Some(lock(&dir));
    }
    let original = fs::read(&path).ok();
    classic_key(&mut a, KeyCode::Char('.'));
    let live = a.revision();
    let obs = a.observation();
    let busy = if at_start {
        a.quick_save()
    } else {
        a.quick_load()
    };
    assert!(busy.unwrap_err().to_string().contains("Busy"));
    assert_eq!(fs::read(&path).ok(), original);
    drop(guard);
    if writer {
        let mut other = app(&dir);
        for _ in 0..2 {
            other
                .handle_candidate_owned(UiCommandCandidate::Command(C::Wait))
                .unwrap();
        }
        other.quick_save().unwrap();
    }
    let baseline = fs::read(&path).ok();
    let result = a.quick_save();
    println!("startup={at_start} writer={writer} retry={result:?} live={live:?}");
    assert_eq!(live, a.revision());
    assert_eq!(obs, a.observation());
    if writer {
        assert!(result.unwrap_err().to_string().contains("Conflict"));
        assert!(fs::read(&path).ok() == baseline);
        assert!(a.quick_save().unwrap_err().to_string().contains("Conflict"));
        assert_eq!(a.revision(), live);
        a.quick_load().unwrap();
        assert_eq!(a.revision().turn, 2);
        assert!(fs::read(&path).ok() == baseline);
    } else {
        result.unwrap();
        let saved = ArtifactStore::open(&dir.0)
            .unwrap()
            .load_session(Path::new("quick-save.json"))
            .unwrap();
        assert_eq!(saved.revision(), live);
        let mut reference = game();
        reference.submit(C::Wait);
        assert_eq!(
            saved.to_save_data().rng_state,
            reference.to_save_data().rng_state
        );
        assert!(
            serde_json::to_value(saved.to_save_data()).unwrap()
                == serde_json::to_value(reference.to_save_data()).unwrap()
        );
    }
}
#[test]
fn busy_start_recovers() {
    retry(true, false)
}
#[test]
fn busy_load_recovers() {
    retry(false, false)
}
#[test]
fn intervening_writer_is_not_implicitly_accepted() {
    retry(true, true);
    retry(false, true)
}
