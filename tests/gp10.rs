use aihack_ai_contract::{
    CommandIntent as C, Direction as D, DoorState, GameEvent, ItemKind as I, Pos, Role,
    TileKind as T,
};
use aihack_core::domain::{entity::EntityLocation, level::RememberedTile};
use aihack_runtime::{adapter::SessionAdapter as A, save::SaveDataV1, GameClient, GameSession};

fn knight() -> GameSession {
    let mut g = GameSession::try_new(42).unwrap();
    assert!(g.submit(C::Wait).accepted);
    assert!(
        g.start_equipped(C::StartCampaign { role: Role::Knight }, "")
            .accepted
    );
    g
}
fn p(x: i16) -> Pos {
    Pos { x, y: 4 }
}
fn set(s: &mut SaveDataV1, pos: Pos, t: T) {
    s.world
        .levels
        .map_mut(s.world.current_level)
        .unwrap()
        .set_tile(pos, t)
        .unwrap();
}
fn load(s: SaveDataV1) -> GameSession {
    GameSession::from_save_data(s).unwrap()
}
fn corridor() -> SaveDataV1 {
    knight().to_save_data()
}

fn play(s: &SaveDataV1, mode: &str) -> A {
    let mut a = A::from(load(s.clone()));
    let mut cmd = format!("move/{mode}/East");
    for _ in 0..10 {
        if a.observation().player_pos == p(11) {
            a.interrupt();
            return a;
        }
        a.control(&cmd).unwrap();
        println!(
            "{mode} {:?} {} {}",
            a.observation().player_pos,
            a.revision().turn,
            a.progress().message
        );
        let Some(token) = a.progress().next else {
            return a;
        };
        cmd = token;
    }
    panic!("loop")
}
#[test]
fn straight_junction_door_and_interest() {
    let s = corridor();
    for mode in ["run", "quiet", "go"] {
        assert_eq!(play(&s, mode).observation().player_pos, p(11), "{mode}");
    }
    let rush = play(&s, "rush");
    assert_eq!(rush.observation().player_pos, p(9));
    assert!(rush.progress().message.contains("junction"));
    let mut s = corridor();
    s.world.entities.set_actor_location(
        s.world.player_id,
        s.world.current_level,
        Pos { x: 13, y: 5 },
    );
    let q = Pos { x: 14, y: 5 };
    set(&mut s, q, T::Door(DoorState::Closed));
    assert!(!A::from(load(s.clone())).control("move/run/East").unwrap());
    set(&mut s, q, T::Door(DoorState::Open));
    assert!(!A::from(load(s.clone())).control("move/go/East").unwrap());
    let mut run = A::from(load(s));
    assert!(run.control("move/run/East").unwrap());
    assert_eq!(run.observation().player_pos, q);
}

#[test]
fn pickup_policy() {
    let mut s = corridor();
    s.auto_pickup = true;
    let rock = s
        .world
        .entities
        .spawn_item(
            I::Rock,
            EntityLocation::OnMap {
                level: s.world.current_level,
                pos: p(9),
            },
        )
        .unwrap();
    for (mode, x, turn, owned) in [
        ("run", 11, 4, true),
        ("quiet", 11, 3, false),
        ("rush", 9, 1, false),
        ("go", 9, 1, false),
        ("nopickup", 9, 1, false),
    ] {
        let a = play(&s, mode);
        assert_eq!(
            (a.observation().player_pos, a.revision().turn),
            (p(x), turn)
        );
        assert_eq!(
            a.observation().inventory.iter().any(|i| i.item == rock),
            owned
        );
    }
}
#[test]
fn targeted_step_and_fight() {
    let mut s = knight().to_save_data();
    let mut a = A::from(load(s.clone()));
    for name in ["nopickup", "fight", "run"] {
        assert!(!a.control(&format!("move/{name}/NorthWest")).unwrap());
    }
    assert_eq!(a.revision().turn, 0);
    let empty = a.control("move/fight/East").unwrap();
    assert!(empty);
    assert_eq!(a.observation().player_pos, p(8));
    assert_eq!(a.revision().turn, 1);
    let level = s.world.current_level;
    let enemy = s.world.entities.hostile_monsters_on_level(level)[0];
    s.world.entities.set_actor_location(enemy, level, p(9));
    let mut a = A::from(load(s.clone()));
    assert!(!a.control("move/nopickup/East").unwrap());
    assert!(!a.control("move/run/East").unwrap());
    assert_eq!(a.revision().turn, 0);
    assert!(a.control("move/fight/East").unwrap());
    let expected = load(s.clone()).submit(C::Move(D::East));
    assert_eq!(a.last_step().unwrap().outcome, expected);
    s.world.status_timers.blind = 3;
    let mut g = load(s);
    assert!(!g.submit(C::Step(D::East)).accepted);
    assert!(g
        .submit(C::Fight(D::East))
        .events
        .iter()
        .any(|e| matches!(e, GameEvent::AttackResolved { .. })));
    assert_eq!(g.observation().player_pos, p(8));
}
#[test]
fn public_memory_and_replay() {
    let mut s = corridor();
    let mut a = A::from(load(s.clone()));
    let before = a.revision();
    for target in ["8,4", "0,0", "7,3", "32000,0"] {
        assert!(!a.control(&format!("preview/{target}")).unwrap());
        assert!(a.progress().message.contains("No known route"));
        assert!(!a.control(&format!("move/travel/{target}")).unwrap());
    }
    assert_eq!(a.revision(), before);
    a.control("preview/11,4").unwrap();
    assert!(
        a.progress().message.contains("steps 3"),
        "{}",
        a.progress().message
    );
    let mut lines = vec![];
    for cmd in ["move/travel/11,4", "next-1", "next-2", "move/fight/East"] {
        assert!(a.control(cmd).unwrap(), "{cmd} {}", a.progress().message);
        lines.push(a.last_step().unwrap().clone());
    }
    assert_eq!(a.observation().player_pos, p(11));
    let mut replay = load(s.clone());
    let lines = serde_json::from_slice::<Vec<_>>(&serde_json::to_vec(&lines).unwrap()).unwrap();
    aihack_headless::run_replay_to_turn(&mut replay, 4, &lines).unwrap();
    assert_eq!(a.observation(), replay.observation());
    let back = load(replay.to_save_data());
    assert_eq!(back.observation(), replay.observation());
    let level = s.world.current_level;
    s.world
        .entities
        .set_actor_location(s.world.player_id, level, Pos { x: 13, y: 5 });
    s.world.status_timers.blind = 3;
    let q = Pos { x: 14, y: 5 };
    let memory = &mut s.world.levels.get_mut(level).unwrap().remembered;
    memory.retain(|m| m.pos != q);
    memory.push(RememberedTile {
        pos: q,
        tile: T::Door(DoorState::Open),
        engraving: None,
        altar_alignment: None,
    });
    memory.sort_by_key(|t| (t.pos.y, t.pos.x));
    let mut messages = vec![];
    for t in [T::Door(DoorState::Open), T::Door(DoorState::Closed)] {
        set(&mut s, q, t);
        let mut a = A::from(load(s.clone()));
        a.control("preview/14,5").unwrap();
        messages.push(a.progress().message);
    }
    assert_eq!(messages[0], messages[1]);
    assert!(messages[0].contains("steps 1"));
}

#[test]
fn classic_prefix() {
    use aihack_tui::tui::{runtime_event_to_candidate, TuiApp, UiRuntimeConfig};
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    fn keys(a: &mut TuiApp, s: &str) {
        for c in s.chars() {
            let code = match c {
                '!' => KeyCode::Esc,
                '/' => KeyCode::Enter,
                _ => KeyCode::Char(c),
            };
            let event = Event::Key(KeyEvent::new(code, KeyModifiers::NONE));
            if let Some(cmd) = runtime_event_to_candidate(event, 80, 24, a) {
                a.handle_candidate_owned(cmd).unwrap();
            }
        }
    }
    let mut a = TuiApp::new(knight(), UiRuntimeConfig::default());
    keys(&mut a, ";t11,4/!;r!;n>");
    assert_eq!(a.revision().turn, 0);
    keys(&mut a, ";t11,4//");
    assert!(a.advance_pending());
    assert!(a.advance_pending());
    assert!(!a.advance_pending());
    assert_eq!(a.observation().player_pos, p(11));
    keys(&mut a, ";f6");
    assert_eq!(a.observation().player_pos, p(11));
    assert_eq!(a.revision().turn, 4);
}

#[test]
fn stale_memory_and_unexpected_landing_stop_without_replanning() {
    let mut s = knight().to_save_data();
    let level = s.world.current_level;
    assert!(s
        .world
        .entities
        .set_actor_location(s.world.player_id, level, Pos { x: 8, y: 10 }));
    let goal = Pos { x: 14, y: 5 };
    let m = s
        .world
        .levels
        .get_mut(level)
        .unwrap()
        .remembered
        .iter_mut()
        .find(|m| m.pos == goal)
        .unwrap();
    m.tile = T::Door(DoorState::Open);
    for companion in [true, false] {
        let mut data = s.clone();
        if !companion {
            let pet = data
                .world
                .entities
                .alive_actor_at(level, Pos { x: 7, y: 3 })
                .unwrap();
            assert!(data
                .world
                .entities
                .set_actor_location(pet, level, Pos { x: 35, y: 3 }));
        }
        let mut a = A::from(load(data));
        assert!(a
            .observation()
            .visible_tiles
            .iter()
            .any(|t| t.pos == goal && !t.visible));
        a.control("preview/14,5").unwrap();
        println!("memory {}", a.progress().message);
        assert!(a.progress().message.contains("steps"));
        assert!(a.control("move/travel/14,5").unwrap());
        for _ in 0..16 {
            let Some(next) = a.progress().next else { break };
            a.control(&next).unwrap();
        }
        println!(
            "closed {:?} {}",
            a.observation().player_pos,
            a.progress().message
        );
        assert!(a.progress().next.is_none());
        if companion {
            assert!(a.progress().message.contains("occupied"));
        } else {
            assert_eq!(a.observation().player_pos, Pos { x: 13, y: 5 });
            assert!(a.progress().message.contains("door"));
        }
    }
    let mut s = knight().to_save_data();
    let level = aihack_core::ids::LevelId::main(3);
    s.world.current_level = level;
    assert!(s
        .world
        .entities
        .set_actor_location(s.world.player_id, level, Pos { x: 11, y: 12 }));
    let mut a = A::from(load(s));
    assert!(
        a.control("move/run/West").unwrap(),
        "{}",
        a.progress().message
    );
    println!(
        "teleport {:?} {}",
        a.observation().player_pos,
        a.progress().message
    );
    assert_ne!(a.observation().player_pos, Pos { x: 10, y: 12 });
    assert_eq!(a.revision().turn, 1);
    assert!(a.progress().next.is_none());
    assert!(a.progress().message.contains("danger"));
}

#[test]
fn classic_click_and_restore_abandon_the_path() {
    use aihack_tui::tui::{compute_layout, runtime_event_to_candidate, TuiApp, UiRuntimeConfig};
    use crossterm::event::{
        Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
    };
    let mut app = TuiApp::new(knight(), UiRuntimeConfig::default());
    let layout = compute_layout(80, 24);
    let (column, row) = app
        .viewport_for_observation(layout)
        .world_to_terminal(p(11), layout.map)
        .unwrap();
    for event in [
        Event::Key(KeyEvent::new(KeyCode::Char(';'), KeyModifiers::NONE)),
        Event::Key(KeyEvent::new(KeyCode::Char('t'), KeyModifiers::NONE)),
        Event::Mouse(MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column,
            row,
            modifiers: KeyModifiers::NONE,
        }),
        Event::Mouse(MouseEvent {
            kind: MouseEventKind::Up(MouseButton::Left),
            column,
            row,
            modifiers: KeyModifiers::NONE,
        }),
    ] {
        assert!(runtime_event_to_candidate(event, 80, 24, &mut app).is_none());
        assert_eq!(app.revision().turn, 0);
    }
    let key = |code| Event::Key(KeyEvent::new(code, KeyModifiers::NONE));
    assert!(runtime_event_to_candidate(key(KeyCode::Enter), 80, 24, &mut app).is_none());
    assert_eq!(app.observation().player_pos, p(9));
    let save = runtime_event_to_candidate(key(KeyCode::Char('S')), 80, 24, &mut app).unwrap();
    app.handle_candidate_owned(save).unwrap();
    assert!(!app.advance_pending());
    app.quick_load().unwrap();
    assert!(!app.advance_pending());
    assert_eq!(app.observation().player_pos, p(9));
}

#[test]
fn known_trap_and_diagonal_exit() {
    use aihack_core::domain::tile::TrapKind;
    let mut s = knight().to_save_data();
    let level = aihack_core::ids::LevelId::main(3);
    s.world.current_level = level;
    s.world
        .entities
        .set_actor_location(s.world.player_id, level, Pos { x: 11, y: 12 });
    set(&mut s, Pos { x: 10, y: 12 }, T::Trap(TrapKind::Teleport));
    let mut a = A::from(load(s));
    assert!(!a.control("move/run/West").unwrap());
    assert!(!a.control("move/travel/10,12").unwrap());
    assert_eq!(a.revision().turn, 0);
    let mut s = knight().to_save_data();
    s.world.entities.set_actor_location(
        s.world.player_id,
        s.world.current_level,
        Pos { x: 13, y: 4 },
    );
    set(&mut s, Pos { x: 14, y: 5 }, T::Door(DoorState::Open));
    let mut a = A::from(load(s));
    assert!(!a.control("move/run/SouthEast").unwrap());
    assert!(!a.control("move/fight/SouthEast").unwrap());
    assert!(!a.control("preview/14,5").unwrap());
    assert!(
        a.progress().message.contains("steps 2"),
        "{}",
        a.progress().message
    );
}

#[path = "gp10/pointer.rs"]
mod pointer;
