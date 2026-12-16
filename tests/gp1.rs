use aihack_ai_contract::{CommandIntent as C, Direction as D, GameEvent, Pos, Role};
use aihack_core::ids::{BranchId, LevelId};
use aihack_runtime::{
    adapter::{move_block, SessionAdapter},
    save::SaveDataV1,
    GameClient, GameSession,
};

fn knight() -> SaveDataV1 {
    let mut g = GameSession::try_new(42).unwrap();
    for cmd in [C::Wait, C::StartCampaign { role: Role::Knight }] {
        assert!(g.submit(cmd).accepted);
    }
    g.to_save_data()
}
fn load(data: SaveDataV1) -> GameSession {
    GameSession::from_save_data(data).unwrap()
}
fn restore(g: &GameSession) -> GameSession {
    load(serde_json::from_slice(&serde_json::to_vec(&g.to_save_data()).unwrap()).unwrap())
}
fn at(s: &mut SaveDataV1, level: LevelId, x: i16, y: i16) {
    s.world.current_level = level;
    assert!(s
        .world
        .entities
        .set_actor_location(s.world.player_id, level, Pos { x, y }));
}
fn heavy(data: &mut SaveDataV1) {
    let food = data.world.inventory.entries[3].item;
    assert!(data.world.entities.set_item_quantity(food, 3));
}
fn enemy(data: &mut SaveDataV1, pos: Pos) {
    let level = data.world.current_level;
    let id = data.world.entities.hostile_monsters_on_level(level)[0];
    assert!(data.world.entities.set_actor_location(id, level, pos));
}
fn blocked(g: &GameSession, dir: D, key: char, why: &str) {
    let obs = g.observation();
    let msg = move_block(&obs, dir).unwrap();
    println!("{dir:?} {msg}");
    assert!(msg.contains(why), "{msg}");
    assert_eq!(
        SessionAdapter::from(g.clone()).view("gp").blocked_moves[&format!("{dir:?}")],
        msg
    );
    compare(g.to_save_data(), dir, key, false);
}

#[test]
fn overloaded_attack_has_a_corner_not_a_weight_limit() {
    let mut s = knight();
    heavy(&mut s);
    at(&mut s, LevelId::main(1), 41, 6);
    enemy(&mut s, Pos { x: 42, y: 5 });
    blocked(&load(s), D::NorthEast, 'u', "Diagonal blocked by wall East");
}
#[test]
fn visible_sokoban_pit_explains_the_block() {
    let mut s = knight();
    let level = LevelId::new(BranchId::Sokoban, 1);
    s.world.current_level = level;
    s.world
        .entities
        .set_actor_location(s.world.player_id, level, Pos { x: 41, y: 9 });
    blocked(&load(s), D::East, 'l', "pit");
}
#[test]
fn unseen_swap_never_identifies_the_pet() {
    let mut s = knight();
    s.world.status_timers.blind = 3;
    let mut g = load(s);
    assert!(g
        .observation()
        .visible_entities
        .iter()
        .all(|e| e.pos != Pos { x: 7, y: 3 }));
    assert!(g.submit(C::Move(D::NorthWest)).accepted);
    assert!(format!("{:?}", g.to_save_data().event_log).contains("pony"));
    let mut g = restore(&g);
    let log = SessionAdapter::from(g.clone()).view("gp").log.join(" ");
    println!("{log}");
    assert!(log.contains("swap") && !log.contains("pony"));
    assert!(g.submit(C::Wait).accepted);
    assert!(!format!("{:?}", g.observation().last_events).contains("pony"));
}
#[test]
fn hidden_wall_behind_boulder_is_checked_only_at_execution() {
    let mut s = knight();
    at(&mut s, LevelId::new(BranchId::Sokoban, 2), 37, 9);
    let g = load(s);
    let before = g.to_save_data();
    assert!(g.observation().legal_actions.contains(&C::Move(D::North)));
    compare(before, D::North, 'k', false);
}

// 한 저장에서 Classic 키·클릭과 Desktop actionId를 각각 시작한다.
fn compare(s: SaveDataV1, dir: D, key: char, accepted: bool) -> GameSession {
    use aihack_tui::tui::{compute_layout, runtime_event_to_candidate, TuiApp, UiRuntimeConfig};
    use crossterm::event::{
        Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
    };
    let mut engine = load(s);
    let mut desktop = SessionAdapter::from(engine.clone());
    let v = desktop.view("gp");
    let name = format!("{dir:?}");
    let action = v
        .actions
        .iter()
        .find(|a| a.kind == "Move" && a.direction == Some(dir));
    assert_eq!(action.is_none(), v.blocked_moves.contains_key(&name));
    let before = engine.to_save_data();
    for click in [false, true] {
        let mut app = TuiApp::new(engine.clone(), UiRuntimeConfig::default());
        let event = if click {
            let l = compute_layout(80, 24);
            let (column, row) = app
                .viewport_for_observation(l)
                .world_to_terminal(app.observation().player_pos.offset(dir.delta()), l.map)
                .unwrap();
            Event::Mouse(MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Left),
                column,
                row,
                modifiers: KeyModifiers::NONE,
            })
        } else {
            Event::Key(KeyEvent::new(KeyCode::Char(key), KeyModifiers::NONE))
        };
        if let Some(u) = runtime_event_to_candidate(event, 80, 24, &mut app) {
            assert!(!app.handle_candidate_owned(u).unwrap())
        }
        if !accepted {
            use ratatui::{backend::TestBackend, Terminal};
            let mut term = Terminal::new(TestBackend::new(80, 24)).unwrap();
            term.draw(|f| aihack_tui::tui::render_frame(f, &mut app))
                .unwrap();
            let buf = term.backend().buffer();
            let screen = (0..24)
                .map(|y| (0..80).map(|x| buf[(x, y)].symbol()).collect::<String>())
                .collect::<Vec<_>>()
                .join("\n");
            let expected = v
                .blocked_moves
                .get(&name)
                .map_or("Action rejected. No turn spent.", String::as_str);
            assert!(
                screen.contains(&expected.chars().take(80).collect::<String>()),
                "{expected}\n{screen}"
            );
        }
        if !click {
            let result = action.map(|a| desktop.choose("gp", &a.action_id).unwrap());
            assert_eq!(result.is_some_and(|r| r.accepted), accepted);
        }
        assert_eq!(app.revision(), desktop.revision());
        assert_eq!(app.observation(), desktop.observation());
    }
    let outcome = engine.submit(C::Move(dir));
    assert_eq!(outcome.accepted, accepted);
    if !accepted {
        assert_eq!(engine.to_save_data(), before)
    }
    assert_eq!(engine.observation(), desktop.observation());
    assert_eq!(engine.revision(), desktop.revision());
    let mut restored = restore(&engine);
    assert_eq!(restored.observation(), engine.observation());
    let mut control = engine.clone();
    assert_eq!(
        restored.submit(C::Wait).accepted,
        control.submit(C::Wait).accepted
    );
    assert_eq!(restored.revision(), control.revision());
    assert_eq!(restored.observation(), control.observation());
    assert!(
        serde_json::to_vec(&restored.to_save_data()).unwrap()
            == serde_json::to_vec(&control.to_save_data()).unwrap()
    );
    println!(
        "{dir:?} candidate={} accepted={accepted} turn={} pos={:?} RNG {}->{} {:?} {:?}",
        action.is_some(),
        engine.turn(),
        engine.observation().player_pos,
        before.rng_state.draws,
        engine.to_save_data().rng_state.draws,
        engine.revision(),
        desktop.view("gp").log
    );
    engine
}
#[test]
fn attack_swap_push_and_load() {
    for overloaded in [false, true] {
        let mut data = knight();
        if overloaded {
            heavy(&mut data)
        }
        let swap = compare(data.clone(), D::NorthWest, '7', !overloaded);
        if !overloaded {
            assert_eq!(swap.observation().player_pos, Pos { x: 7, y: 3 });
            assert!(format!("{:?}", swap.observation().last_events).contains("pony"));
        }
        let mut attack = data.clone();
        enemy(&mut attack, Pos { x: 9, y: 4 });
        let hit = compare(attack, D::East, 'l', true);
        assert_eq!(hit.observation().player_pos, Pos { x: 8, y: 4 });
        assert!(hit.observation().last_events.iter().any(|e|matches!(e,GameEvent::AttackResolved{attacker,..} if *attacker==data.world.player_id)));
        at(&mut data, LevelId::new(BranchId::Sokoban, 1), 36, 9);
        let push = compare(data, D::East, '6', !overloaded);
        assert_eq!(
            push.observation().player_pos.x,
            if overloaded { 36 } else { 37 }
        );
    }
}
#[test]
fn status_and_public_boundaries() {
    let mut s = knight();
    s.world.paralysis_turns = 1;
    let mut paralyzed = compare(s, D::East, 'l', false);
    assert!(move_block(&paralyzed.observation(), D::East)
        .unwrap()
        .contains("Paralyzed"));
    assert!(paralyzed.submit(C::Wait).accepted);
    assert!(paralyzed
        .observation()
        .legal_actions
        .contains(&C::Move(D::East)));
    let mut s = knight();
    s.world.status_timers.blind = 1;
    let blind = compare(s.clone(), D::NorthWest, '7', true);
    assert!(!format!("{:?}", blind.observation().last_events).contains("pony"));
    let wire = |s| serde_json::to_value(SessionAdapter::from(load(s)).view("gp")).unwrap();
    let before = wire(s.clone());
    enemy(&mut s, Pos { x: 9, y: 4 });
    assert_eq!(before, wire(s));
    for stunned in [false, true] {
        let mut s = knight();
        if stunned {
            s.world.status_timers.stunned = 3
        } else {
            s.world.status_timers.confused = 3
        }
        let g = compare(s, D::West, 'h', true);
        assert_eq!(g.observation().player_pos, Pos { x: 9, y: 3 });
        assert_eq!(g.to_save_data().rng_state.draws, 3);
    }
}
#[test]
fn all_directions_and_wait() {
    let s = knight();
    for (dir, key) in D::ALL
        .into_iter()
        .zip(['k', 'j', 'h', 'l', 'y', 'u', 'b', 'n'])
    {
        let g = compare(s.clone(), dir, key, true);
        assert_eq!(
            g.observation().player_pos,
            Pos { x: 8, y: 4 }.offset(dir.delta())
        );
    }
    let mut g = load(s);
    assert!(g.submit(C::Wait).accepted);
    assert_eq!(g.turn(), 1);
    assert_eq!(g.observation().player_pos, Pos { x: 8, y: 4 });
}

#[test]
fn closed_door_blind_rejection_and_confused_collision() {
    let mut s = knight();
    at(&mut s, LevelId::main(1), 13, 5);
    blocked(&load(s.clone()), D::East, 'l', "closed door");
    s.world.status_timers.blind = 3;
    let blind = compare(s, D::East, 'l', false);
    assert!(blind
        .observation()
        .legal_actions
        .contains(&C::Move(D::East)));
    let mut s = knight();
    at(&mut s, LevelId::main(1), 41, 6);
    s.world.status_timers.confused = 3;
    let bump = compare(s, D::West, 'h', true);
    assert_eq!(bump.observation().player_pos, Pos { x: 41, y: 6 });
    assert!(format!("{:?}", bump.observation().last_events).contains("bump into an obstacle"));
}
