use aihack_ai_contract::{
    CommandIntent as C, Direction as D, DoorState, GameEvent, Pos, Role, TileKind,
};
use aihack_llm::{config::LlmRequestKind, service::LlmRequestInput};
use aihack_runtime::{GameClient, GameSession};
use aihack_tui::tui::{
    render_frame, render_panels, runtime_event_to_candidate, TuiApp, UiRuntimeConfig,
};
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{backend::TestBackend, Terminal};

fn screen(game: &GameSession, key: KeyCode) -> String {
    let mut app = TuiApp::new(game.clone(), UiRuntimeConfig::default());
    let (w, h) = if key == KeyCode::F(9) {
        (160, 48)
    } else {
        (80, 24)
    };
    let cmd = runtime_event_to_candidate(
        Event::Key(KeyEvent::new(key, KeyModifiers::NONE)),
        w,
        h,
        &mut app,
    )
    .unwrap();
    app.handle_candidate_owned(cmd).unwrap();
    let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
    term.draw(|f| render_frame(f, &mut app)).unwrap();
    term.backend()
        .buffer()
        .content()
        .iter()
        .map(|c| c.symbol())
        .collect()
}

fn knight() -> GameSession {
    let mut game = GameSession::try_new(42).unwrap();
    for c in [C::Wait, C::StartCampaign { role: Role::Knight }]
        .into_iter()
        .chain([C::Move(D::East); 5])
        .chain([C::Move(D::South)])
    {
        assert!(game.submit(c).accepted);
    }
    assert_eq!(game.observation().player_pos, Pos { x: 13, y: 5 });
    game
}
fn reload(g: &GameSession) -> GameSession {
    GameSession::from_save_data(
        serde_json::from_slice(&serde_json::to_vec(&g.to_save_data()).unwrap()).unwrap(),
    )
    .unwrap()
}
fn blind_door(state: DoorState, blind: u8) -> GameSession {
    let mut s = knight().to_save_data();
    s.world.status_timers.blind = blind;
    s.world
        .levels
        .get_mut(s.world.current_level)
        .unwrap()
        .map
        .set_tile(Pos { x: 14, y: 5 }, TileKind::Door(state))
        .unwrap();
    GameSession::from_save_data(s).unwrap()
}
fn same_public_options(a: &GameSession, b: &GameSession) {
    let (left, right) = (a.observation(), b.observation());
    assert_eq!(left.visible_tiles, right.visible_tiles);
    let request = |g: &GameSession| {
        LlmRequestInput::from_observation(g.revision(), &g.observation(), LlmRequestKind::Decision)
    };
    let (l, r) = (request(a), request(b));
    assert_eq!(l.observation, r.observation);
    assert_eq!(left.legal_actions, right.legal_actions);
    for key in ['l', 'u', 'n'] {
        assert_eq!(
            aihack_tui::tui::key_to_candidate(key, &left),
            aihack_tui::tui::key_to_candidate(key, &right)
        );
    }
    assert_eq!(l.action_space, r.action_space);
    for key in [
        KeyCode::Char('o'),
        KeyCode::Char('c'),
        KeyCode::Char('K'),
        KeyCode::F(9),
    ] {
        assert_eq!(screen(a, key), screen(b, key), "{key:?}");
    }
}
fn assert_rule(game: &GameSession, c: C, accepted: bool) {
    let mut probe = game.clone();
    let before = probe.to_save_data();
    let result = probe.submit(c);
    assert_eq!(result.accepted, accepted, "{c:?}");
    assert_eq!(result.turn_advanced, accepted);
    if !accepted {
        assert_eq!(probe.to_save_data(), before);
    }
}

#[test]
fn wall_and_hidden_door_offer_the_same_guesses_until_discovery() {
    let make = |tile| {
        let mut s = GameSession::new_for_playing(42).to_save_data();
        let level = s.world.current_level;
        s.world
            .entities
            .set_actor_location(s.world.player_id, level, Pos { x: 11, y: 5 });
        s.world
            .levels
            .get_mut(level)
            .unwrap()
            .map
            .set_tile(Pos { x: 12, y: 5 }, tile)
            .unwrap();
        GameSession::from_save_data(s).unwrap()
    };
    let wall = make(TileKind::Wall);
    let mut secret = make(TileKind::HiddenDoor);
    same_public_options(&wall, &secret);
    assert!(screen(&secret, KeyCode::Char('K')).contains("[l] Try East"));
    assert_rule(&wall, C::Kick(D::East), false);
    assert_rule(&secret, C::Kick(D::East), true);
    assert!(secret.submit(C::Search).accepted);
    assert!(secret
        .observation()
        .legal_actions
        .contains(&C::Open(D::East)));
    assert!(!wall.observation().legal_actions.contains(&C::Open(D::East)));
}

#[test]
fn unseen_door_does_not_drive_directions_until_sight_returns() {
    let mut closed = reload(&blind_door(DoorState::Closed, 4));
    let mut open = reload(&blind_door(DoorState::Open, 4));
    same_public_options(&closed, &open);
    for (c, when_closed) in [
        (C::Move(D::East), false),
        (C::Open(D::East), true),
        (C::Close(D::East), false),
        (C::Kick(D::East), true),
    ] {
        assert!(closed.observation().legal_actions.contains(&c));
        assert_rule(&closed, c, when_closed);
        assert_rule(&open, c, !when_closed);
    }
    for _ in 0..4 {
        assert!(closed.submit(C::Wait).accepted);
        assert!(open.submit(C::Wait).accepted);
    }
    assert!(closed
        .observation()
        .legal_actions
        .contains(&C::Open(D::East)));
    assert!(!open.observation().legal_actions.contains(&C::Open(D::East)));
    assert!(open
        .observation()
        .legal_actions
        .contains(&C::Close(D::East)));
}

fn check_landing(g: &GameSession, to: Pos, visible: bool) {
    let o = g.observation();
    let req = LlmRequestInput::from_observation(g.revision(), &o, LlmRequestKind::Decision);
    let full = |e: &GameEvent| matches!(e,GameEvent::ItemThrown{to:p,..} if *p==to);
    assert!(g.event_log().iter().any(full));
    assert_eq!(req.observation.last_events.iter().any(full), visible);
    let text = format!("threw ({},{})", to.x, to.y);
    for output in [
        render_panels::log_lines(&o, &[]).join(" "),
        screen(g, KeyCode::Char('M')),
        screen(g, KeyCode::F(9)),
    ] {
        assert!(output.contains("threw"));
        assert_eq!(output.contains(&text), visible);
    }
}
#[test]
fn thrown_coordinates_require_sight_at_landing_even_after_reload() {
    for (door, blind, x, visible) in [
        (DoorState::Closed, 0, 13, true),
        (DoorState::Open, 0, 30, false),
        (DoorState::Closed, 1, 13, false),
        (DoorState::Open, 1, 30, false),
    ] {
        let mut g = blind_door(door, blind);
        let item = g
            .observation()
            .inventory
            .iter()
            .find(|i| i.letter.0 == 'a')
            .unwrap()
            .item;
        let raw = g.submit(C::Throw {
            item,
            direction: D::East,
        });
        let to = Pos { x, y: 5 };
        assert!(raw.accepted && raw.turn_advanced);
        assert!(raw
            .events
            .iter()
            .any(|e| matches!(e,GameEvent::ItemThrown{to:p,..} if *p==to)));
        check_landing(&g, to, visible);
        let restored = reload(&g);
        assert_eq!(g.revision(), restored.revision());
        check_landing(&restored, to, visible);
        if visible {
            let mut previous = restored.to_save_data();
            previous.seen_landings.clear();
            check_landing(&GameSession::from_save_data(previous).unwrap(), to, false);
            let mut invalid = restored.to_save_data();
            invalid.seen_landings = vec![invalid.event_log.len()];
            assert!(GameSession::from_save_data(invalid).is_err());
            let mut wrong_kind = restored.to_save_data();
            wrong_kind.seen_landings = vec![*wrong_kind
                .public_event_indices
                .iter()
                .find(|&&i| !matches!(wrong_kind.event_log[i], GameEvent::ItemThrown { .. }))
                .unwrap()];
            assert!(GameSession::from_save_data(wrong_kind).is_err());
        }
        let mut moved = restored.to_save_data();
        moved.world.entities.set_actor_location(
            moved.world.player_id,
            moved.world.current_level,
            if visible { Pos { x: 8, y: 4 } } else { to },
        );
        moved.world.status_timers.blind = if visible { 4 } else { 0 };
        check_landing(&GameSession::from_save_data(moved).unwrap(), to, visible);
    }
}
