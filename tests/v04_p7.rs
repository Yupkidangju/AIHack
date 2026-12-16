use aihack_ai_contract::{CommandIntent as C, Role, RunState};
use aihack_runtime::{
    adapter::{protocol::*, SessionAdapter},
    save::{SlotError, SlotId, Slots},
    GameClient, GameSession,
};
use aihack_tui::tui::{TuiApp, UiCommandCandidate, UiRuntimeConfig};
use serde_json::json;
use std::{fs, path::PathBuf};
struct Folder(PathBuf);
impl Folder {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "aihack-p7-{}-{}",
            std::process::id(),
            std::thread::current().name().unwrap().replace(':', "_")
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn header(r: &Reply) -> Header {
    Header {
        v: 1,
        session_id: r.session_id.clone(),
        request_id: r.next_request_id.clone(),
        expected_revision: r.revision.clone(),
    }
}
fn view(h: &mut Host) -> Reply {
    h.handle(Request::View(View { v: 1 }))
}
fn start(h: &mut Host) -> Reply {
    let header = header(&view(h));
    let build = serde_json::from_value(
        json!({"mode":"campaign","role":"Knight","race":"Human","alignment":"Lawful","seed":"42"}),
    )
    .unwrap();
    let result = h.handle(Request::New(New { header, build }));
    assert_eq!(result.status, "ok");
    assert_eq!(result.revision, "0");
    assert_eq!(result.next_request_id, "1");
    result
}
fn submit(r: &Reply, label: &str) -> Submit {
    let action = r
        .view
        .as_ref()
        .unwrap()
        .actions
        .iter()
        .find(|a| a.label == label)
        .unwrap();
    Submit {
        header: header(r),
        action_id: action.action_id.clone(),
        choice: (),
    }
}
#[test]
fn request_order_rejection_and_no_turn_revision() {
    let dir = Folder::new();
    let mut h = Host::open(&dir.0).unwrap();
    let r = start(&mut h);
    let original = serde_json::to_value(&r.view).unwrap();
    let mut future = submit(&r, "Wait");
    future.header.request_id = "2".into();
    let err = h.handle(Request::Submit(future));
    assert_eq!(
        (err.error_code, err.next_request_id.as_str()),
        (Some("OutOfOrder"), "1")
    );
    let mut stale = submit(&r, "Wait");
    stale.header.expected_revision = "1".into();
    let err = h.handle(Request::Submit(stale));
    assert_eq!(
        (err.error_code, err.next_request_id.as_str()),
        (Some("Stale"), "2")
    );
    let r = view(&mut h);
    assert_eq!(serde_json::to_value(&r.view).unwrap(), original);
    let duplicate = submit(&r, "Inventory");
    let reply = h.handle(Request::Submit(submit(&r, "Inventory")));
    assert_eq!(
        (
            reply.turn.as_str(),
            reply.revision.as_str(),
            reply.turn_advanced
        ),
        ("0", "1", false)
    );
    let err = h.handle(Request::Submit(duplicate));
    assert_eq!(err.error_code, Some("Duplicate"));
    let mut wrong = submit(&reply, "Wait");
    wrong.action_id = submit(&r, "Wait").action_id;
    assert_eq!(
        h.handle(Request::Submit(wrong)).error_code,
        Some("InvalidChoice")
    );
    let r = view(&mut h);
    let ok = h.handle(Request::Submit(submit(&r, "Wait")));
    assert!(ok.turn_advanced);
    assert_eq!(ok.turn, "1");
    assert_eq!(ok.revision, "2");
}

fn game() -> GameSession {
    let mut g = GameSession::try_new(42).unwrap();
    assert!(g.submit(C::Wait).accepted);
    assert!(g.submit(C::StartCampaign { role: Role::Knight }).accepted);
    g
}

#[test]
fn classic_and_desktop_share_commands_and_slot_versions() {
    let dir = Folder::new();
    let mut classic = TuiApp::new(game(), UiRuntimeConfig::default())
        .with_save_directory(&dir.0)
        .unwrap();
    let mut host = Host::open(&dir.0).unwrap();
    classic.quick_save().unwrap();
    let snapshot = view(&mut host);
    let token = snapshot.slots.as_ref().unwrap()[0].version.clone();
    let load = host.handle(Request::Load(SlotRequest {
        header: header(&snapshot),
        slot_id: SlotId::Quick,
        expected_version: token.clone(),
    }));
    assert_eq!(load.status, "ok");
    let played = host.handle(Request::Submit(submit(&load, "Wait")));
    classic
        .handle_candidate_owned(UiCommandCandidate::Command(C::Wait))
        .unwrap();
    assert_eq!(
        serde_json::to_value(&played.view.as_ref().unwrap().map).unwrap(),
        serde_json::to_value(aihack_runtime::adapter::PublicMap::project(
            &classic.observation()
        ))
        .unwrap()
    );
    let saved = host.handle(Request::Save(SlotRequest {
        header: header(&played),
        slot_id: SlotId::Quick,
        expected_version: token.clone(),
    }));
    assert_eq!(saved.status, "ok");
    let expected = classic.revision();
    classic
        .handle_candidate_owned(UiCommandCandidate::Command(C::Wait))
        .unwrap();
    let path = dir.0.join("quick-save.json");
    let bytes = fs::read(&path).unwrap();
    assert!(classic.quick_save().is_err());
    assert!(fs::read(&path).unwrap() == bytes);
    classic.quick_load().unwrap();
    assert_eq!(expected, classic.revision());
    let old = host.handle(Request::Save(SlotRequest {
        header: header(&saved),
        slot_id: SlotId::Quick,
        expected_version: token,
    }));
    assert_eq!(old.error_code, Some("Conflict"));
    fs::write(&path, b"{broken").unwrap();
    let info = view(&mut host);
    for saving in [false, true] {
        let current = view(&mut host);
        let req = SlotRequest {
            header: header(&current),
            slot_id: SlotId::Quick,
            expected_version: info.slots.as_ref().unwrap()[0].version.clone(),
        };
        let err = host.handle(if saving {
            Request::Save(req)
        } else {
            Request::Load(req)
        });
        assert_eq!(err.error_code, Some("InvalidSave"));
        assert_eq!(err.session_id, played.session_id);
        assert_eq!(err.revision, played.revision);
        assert_eq!(fs::read(&path).unwrap(), b"{broken");
    }
}

#[test]
fn interprocess_slot_lock() {
    const CHILD: &str = "AIHACK_P7_CHILD_DIR";
    if let Some(path) = std::env::var_os(CHILD) {
        let slots = Slots::open(&PathBuf::from(path)).unwrap();
        assert_eq!(
            slots.save(SlotId::Quick, None, &game()),
            Err(SlotError::Busy)
        );
        return;
    }
    let dir = Folder::new();
    let slots = Slots::open(&dir.0).unwrap();
    let guard = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(dir.0.join("quick-save.lock"))
        .unwrap();
    guard.try_lock().unwrap();
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "interprocess_slot_lock"])
        .env(CHILD, &dir.0)
        .status()
        .unwrap();
    assert!(status.success());
    assert!(!dir.0.join("quick-save.json").exists());
    drop(guard);
    assert!(slots.save(SlotId::Quick, None, &game()).is_ok());
}

#[test]
fn hidden_door_and_unseen_actors_never_change_the_wire() {
    use aihack_ai_contract::{Direction, DoorState, Pos, TileKind};
    let mut base = game();
    for _ in 0..5 {
        assert!(base.submit(C::Move(Direction::East)).accepted);
    }
    assert!(base.submit(C::Move(Direction::South)).accepted);
    let mut s = base.to_save_data();
    s.world.status_timers.blind = 3;
    let id = s.world.current_level;
    let project = |s| {
        let session = SessionAdapter::from(GameSession::from_save_data(s).unwrap());
        serde_json::to_value((session.view("same"), session.directory("same"))).unwrap()
    };
    let left = project(s.clone());
    s.world
        .levels
        .map_mut(id)
        .unwrap()
        .set_tile(Pos { x: 14, y: 5 }, TileKind::Door(DoorState::Open))
        .unwrap();
    let actor = s
        .world
        .entities
        .entities()
        .iter()
        .find_map(|e| {
            let (_, _, level, pos, _, alive) = e.actor()?;
            (alive && level == id && pos.x > 40).then_some(e.id)
        })
        .unwrap();
    let map = s.world.levels.map(id).unwrap();
    let far = (1..map.height)
        .flat_map(|y| (45..map.width).map(move |x| Pos { x, y }))
        .find(|&p| {
            map.tile(p) == Ok(TileKind::Floor) && s.world.entities.alive_actor_at(id, p).is_none()
        })
        .unwrap();
    assert!(s.world.entities.set_actor_location(actor, id, far));
    assert_eq!(left, project(s));
    let text = left.to_string();
    for field in [
        "entityId",
        "rng",
        "seed",
        "snapshot",
        "legal_actions",
        "EntityId",
        "hiddenDoor",
        "quick-save.json",
    ] {
        assert!(!text.contains(field), "{field}");
    }
    assert_eq!(base.run_state(), RunState::Playing);
}

#[test]
fn visibility_and_identification_change_public_choices_only_when_earned() {
    use aihack_ai_contract::{Direction, ItemKind};
    let mut a = SessionAdapter::from(game());
    let mut keys = include_str!("fixtures/v04_p6/win.keys")
        .lines()
        .take(4)
        .map(|l| l.split_whitespace().nth(2).unwrap())
        .collect::<String>();
    keys.push_str("lllllll");
    let mut keys = keys.chars();
    let dir = |key| match key {
        'j' => Direction::South,
        'k' => Direction::North,
        'l' => Direction::East,
        'h' => Direction::West,
        _ => panic!("unexpected {key}"),
    };
    while let Some(key) = keys.next() {
        let c = match key {
            'w' | 'e' | 'q' => {
                let letter = keys.next().unwrap();
                let item = a
                    .observation()
                    .inventory
                    .iter()
                    .find(|i| i.letter.0 == letter)
                    .unwrap()
                    .item;
                match key {
                    'w' => C::Wield { item },
                    'e' => C::Wear { item },
                    _ => C::Quaff { item },
                }
            }
            ',' => C::Pickup,
            's' => C::Search,
            '>' => C::Descend,
            'o' => C::Open(dir(keys.next().unwrap())),
            _ => C::Move(dir(key)),
        };
        let label = aihack_runtime::adapter::action_label(&a.observation(), c).unwrap();
        let v = a.view("same");
        let entry = v
            .actions
            .iter()
            .find(|it| it.label == label)
            .unwrap_or_else(|| panic!("{key} {label} at {:?}", a.revision()));
        assert!(a.choose("same", &entry.action_id).unwrap().accepted);
        if a.revision().turn == 78 {
            assert!(!a.view("same").map.entities.iter().any(|e| e.pos.x == 40));
        }
    }
    assert_eq!(a.revision().turn, 109);
    let v = a.view("same");
    assert!(v
        .map
        .entities
        .iter()
        .any(|e| e.pos == v.map.player && e.name == "ruby ring"));
    assert!(a.submit(C::Pickup).accepted);
    let o = a.observation();
    let ring = o
        .inventory
        .iter()
        .find(|i| i.appearance.as_deref() == Some("ruby ring"))
        .unwrap();
    assert!(!ring.identified);
    let unid = a.view("same");
    let directory = serde_json::to_string(&a.directory("same")).unwrap();
    assert!(directory.contains("ruby ring"));
    assert!(!directory.contains(&format!("{:?}", ring.kind)));
    assert!(!directory.contains("EntityId"));
    let text = serde_json::to_string(&unid).unwrap();
    assert!(!text.contains(&format!("{:?}", ring.kind)));
    let mut masked = o.clone();
    let other = masked
        .inventory
        .iter_mut()
        .find(|i| i.item == ring.item)
        .unwrap();
    other.kind = if ring.kind == ItemKind::RingProtection {
        ItemKind::RingColdResistance
    } else {
        ItemKind::RingProtection
    };
    let wire = |o| {
        serde_json::to_value(aihack_runtime::adapter::PublicView::classic(
            o,
            RunState::Playing,
        ))
        .unwrap()
    };
    assert_eq!(wire(&masked), wire(&o));
    let put = unid
        .actions
        .iter()
        .find(|x| x.label.starts_with("Put on") && x.label.contains("ruby ring"))
        .unwrap();
    assert!(a.choose("same", &put.action_id).unwrap().accepted);
    let known = a.view("same");
    let worn = known
        .inventory
        .iter()
        .find(|i| i.letter == ring.letter.0)
        .unwrap();
    assert!(worn.identified && worn.equipped.is_some());
    assert_ne!(worn.name, "ruby ring");
    println!("N 109 ruby ring -> {} {:?}", worn.name, worn.equipped);
}

#[test]
fn combat_death_does_not_display_private_attacker_id() {
    use ratatui::{backend::TestBackend, Terminal};
    let mut session = game();
    for _ in 0..692 {
        assert!(session.submit(C::Wait).accepted);
    }
    let RunState::GameOver {
        cause: aihack_ai_contract::DeathCause::Combat { attacker },
        ..
    } = session.run_state()
    else {
        panic!("expected combat death")
    };
    let wire = serde_json::to_string(&SessionAdapter::from(session.clone()).view("end")).unwrap();
    assert!(!wire.contains("attacker") && !wire.contains("EntityId"));
    let mut app = TuiApp::new(session, UiRuntimeConfig::default());
    let mut term = Terminal::new(TestBackend::new(80, 24)).unwrap();
    term.draw(|frame| aihack_tui::tui::render_frame(frame, &mut app))
        .unwrap();
    let text = term
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(text.contains("GAME OVER") && text.contains("Killed in combat"));
    assert!(!text.contains(&format!("Killed by entity {}", attacker.0)));
}

#[path = "v04_p7/audit52.rs"]
mod audit52;

#[path = "v04_p7/audit54.rs"]
mod audit54;
