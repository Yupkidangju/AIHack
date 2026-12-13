use aihack::{
    core::{CommandIntent, Direction, GameSession, Pos},
    domain::tile::{DoorState, TileKind},
    systems::vision::{has_line_of_sight, visible_positions, DEFAULT_VISION_RADIUS},
};

#[test]
fn vision_respects_radius_8() {
    let session = GameSession::new_for_playing(42);
    let visible = visible_positions(session.world());

    assert!(visible
        .iter()
        .all(|pos| session.world().player_pos().chebyshev_distance(*pos) <= DEFAULT_VISION_RADIUS));
    assert!(!visible.contains(&Pos { x: 14, y: 14 }));
}

#[test]
fn vision_respects_door_blockers() {
    let mut session = GameSession::new_for_playing(42);
    aihack::testing::SessionBuilder::mutate(&mut session, |world| {
        world.saved().entities.clear_monsters()
    });
    aihack::testing::SessionBuilder::mutate(&mut session, |world| {
        world.set_player_pos(Pos { x: 9, y: 5 })
    });
    let behind_door = Pos { x: 11, y: 5 };

    assert!(!has_line_of_sight(
        session.world(),
        session.world().player_pos(),
        behind_door
    ));

    assert!(
        session
            .submit(CommandIntent::Open(Direction::East))
            .accepted
    );
    assert!(has_line_of_sight(
        session.world(),
        session.world().player_pos(),
        behind_door
    ));
}

#[test]
fn wall_blocks_los_but_wall_tile_can_be_seen() {
    let mut session = GameSession::new_for_playing(42);
    aihack::testing::SessionBuilder::mutate(&mut session, |world| {
        world.saved().entities.clear_monsters()
    });
    aihack::testing::SessionBuilder::mutate(&mut session, |world| {
        world.set_player_pos(Pos { x: 11, y: 5 })
    });
    let wall = Pos { x: 12, y: 5 };
    let behind_wall = Pos { x: 13, y: 5 };

    assert!(has_line_of_sight(
        session.world(),
        session.world().player_pos(),
        wall
    ));
    assert!(!has_line_of_sight(
        session.world(),
        session.world().player_pos(),
        behind_wall
    ));
}

#[test]
fn observation_contains_visible_tiles() {
    let session = GameSession::new_for_playing(42);
    let observation = session.observation();

    assert_eq!(observation.schema_version, 1);
    assert_eq!(observation.seed, 42);
    assert_eq!(observation.turn, 0);
    assert_eq!(observation.player_pos, Pos { x: 5, y: 5 });
    assert!(observation.visible_tiles.iter().any(|tile| {
        tile.pos == Pos { x: 5, y: 5 }
            && tile.rel.dx == 0
            && tile.rel.dy == 0
            && tile.visible
            && tile.tile == TileKind::Floor
    }));
}

#[test]
fn observation_legal_actions_include_wait_move_and_door_actions() {
    let mut session = GameSession::new_for_playing(42);
    aihack::testing::SessionBuilder::mutate(&mut session, |world| {
        world.saved().entities.clear_monsters()
    });
    let observation = session.observation();
    assert!(observation.legal_actions.contains(&CommandIntent::Wait));
    assert!(observation
        .legal_actions
        .contains(&CommandIntent::Move(Direction::East)));

    aihack::testing::SessionBuilder::mutate(&mut session, |world| {
        world.set_player_pos(Pos { x: 9, y: 5 })
    });
    let closed = session.observation();
    assert!(closed
        .legal_actions
        .contains(&CommandIntent::Open(Direction::East)));

    aihack::testing::SessionBuilder::mutate(&mut session, |world| {
        world
            .current_map_mut()
            .set_tile(Pos { x: 10, y: 5 }, TileKind::Door(DoorState::Open))
            .unwrap();
    });
    let open = session.observation();
    assert!(open
        .legal_actions
        .contains(&CommandIntent::Close(Direction::East)));
}

#[test]
fn p3_unseen_door_stays_at_last_observation_through_reload() {
    let mut game = GameSession::new_for_playing(42);
    let door = Pos { x: 10, y: 5 };
    aihack::testing::SessionBuilder::mutate(&mut game, |world| {
        world.saved().entities.clear_monsters()
    });
    assert!(game.submit(CommandIntent::Wait).accepted);
    let tile = |s: &GameSession| {
        s.observation()
            .visible_tiles
            .into_iter()
            .find(|t| t.pos == door)
            .unwrap()
    };
    assert!(tile(&game).visible);
    let mut save = game.to_save_data();
    let level = save.world.current_level;
    let player = save.world.player_id;
    save.world
        .entities
        .set_actor_location(player, level, Pos { x: 28, y: 10 });
    save.world
        .levels
        .get_mut(level)
        .unwrap()
        .map
        .set_tile(door, TileKind::Door(DoorState::Open))
        .unwrap();
    let away = GameSession::from_save_data(save).unwrap();
    assert!(!tile(&away).visible);
    assert_eq!(tile(&away).tile, TileKind::Door(DoorState::Closed));
    let mut back = away.to_save_data();
    back.world
        .entities
        .set_actor_location(player, level, Pos { x: 9, y: 5 });
    let mut game = GameSession::from_save_data(back).unwrap();
    assert!(game.submit(CommandIntent::Wait).accepted);
    assert_eq!(tile(&game).tile, TileKind::Door(DoorState::Open));
    let mut second = game.to_save_data();
    second
        .world
        .entities
        .set_actor_location(player, level, Pos { x: 28, y: 10 });
    assert_eq!(
        tile(&GameSession::from_save_data(second).unwrap()).tile,
        TileKind::Door(DoorState::Open)
    );
}

#[test]
fn p3_visible_motion_survives_but_unseen_motion_stays_in_replay_only() {
    use aihack_ai_contract::{GameEvent, Role};
    let mut legacy = GameSession::new_for_playing(42).to_save_data();
    let jackal = aihack::core::EntityId(2);
    legacy.world.entities.set_actor_location(
        jackal,
        legacy.world.current_level,
        Pos { x: 8, y: 5 },
    );
    let mut visible = GameSession::from_save_data(legacy).unwrap();
    assert!(visible.submit(CommandIntent::Wait).accepted);
    assert!(visible
        .observation()
        .last_events
        .iter()
        .any(|event| matches!(event, GameEvent::EntityMoved{entity,..} if *entity==jackal)));

    let mut game = GameSession::try_new(42).unwrap();
    for intent in [
        CommandIntent::Wait,
        CommandIntent::StartCampaign { role: Role::Knight },
        CommandIntent::Wait,
    ] {
        assert!(game.submit(intent).accepted);
    }
    let obs = game.observation();
    let hidden = game
        .event_log()
        .iter()
        .find(|event| matches!(event,GameEvent::EntityMoved{to,..} if to.x==64 && to.y==5))
        .unwrap();
    assert!(!obs.last_events.contains(hidden));
    assert!(obs
        .last_events
        .iter()
        .any(|e| matches!(e, GameEvent::Waited { .. })));
    let bytes = serde_json::to_vec(&game.to_save_data()).unwrap();
    let loaded = GameSession::from_save_data(serde_json::from_slice(&bytes).unwrap()).unwrap();
    assert_eq!(loaded.event_log(), game.event_log());
    assert_eq!(loaded.observation(), obs);
    let mut bad = game.to_save_data();
    bad.public_event_indices = vec![bad.event_log.len()];
    assert!(GameSession::from_save_data(bad).is_err());
}

#[test]
fn p3_memory_masks_details_until_reobserved_and_validates_save() {
    use aihack_core::{
        campaign::{Alignment, Role},
        domain::level::{Engraving, EngravingKind},
    };
    let mut game = GameSession::try_new(42).unwrap();
    game.submit(CommandIntent::Wait);
    game.submit(CommandIntent::StartCampaign { role: Role::Knight });
    let mut save = game.to_save_data();
    let level = save.world.levels.get_mut(save.world.current_level).unwrap();
    let pos = Pos { x: 9, y: 4 };
    level.engravings.push(Engraving {
        pos,
        text: "first".into(),
        kind: EngravingKind::Dust,
    });
    level.mark_explored(&[pos]);
    level.engravings[0].text = "second".into();
    save.world.status_timers.blind = 4;
    let blind = GameSession::from_save_data(save.clone()).unwrap();
    let remembered = blind
        .observation()
        .visible_tiles
        .into_iter()
        .find(|t| t.pos == pos)
        .unwrap();
    assert!(!remembered.visible);
    assert_eq!(remembered.engraving.as_deref(), Some("first"));
    let mut old = save.clone();
    old.world
        .levels
        .get_mut(old.world.current_level)
        .unwrap()
        .remembered
        .clear();
    assert!(!GameSession::from_save_data(old)
        .unwrap()
        .observation()
        .visible_tiles
        .iter()
        .any(|t| t.pos == pos));
    let level = save.world.levels.get_mut(save.world.current_level).unwrap();
    let cell = level.remembered.iter_mut().find(|t| t.pos == pos).unwrap();
    cell.tile = TileKind::HiddenDoor;
    assert!(GameSession::from_save_data(save).is_err());

    // 제단의 실제 정렬은 지형 지도만 획득할 때 갱신되지 않는다.
    let mut level = game
        .world()
        .levels
        .get(game.world().current_level())
        .unwrap()
        .clone();
    level.map.set_tile(pos, TileKind::Altar).unwrap();
    level.set_altar_alignment(pos, Alignment::Lawful);
    level.mark_explored(&[pos]);
    level.set_altar_alignment(pos, Alignment::Chaotic);
    level.mark_mapped(&[pos]);
    let known = |level: &aihack_core::domain::level::GameLevel| {
        level
            .remembered
            .iter()
            .find(|t| t.pos == pos)
            .unwrap()
            .altar_alignment
    };
    assert_eq!(known(&level), Some(Alignment::Lawful));
    level.mark_explored(&[pos]);
    assert_eq!(known(&level), Some(Alignment::Chaotic));
}
