use aihack_runtime::{GameClient, GameSession};
use aihack_tui::tui::{compute_layout, render_map::MapWidget, render_panels, UiTheme, Viewport};
use aihack_tui::tui::{
    render_frame, runtime_event_to_candidate, TuiApp, UiClock, UiCommandCandidate as U,
    UiRuntimeConfig,
};
use crossterm::event::{
    Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};
use std::{
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
    time::Duration,
};

#[derive(Default)]
struct Clock(AtomicU64);
impl UiClock for Clock {
    fn now(&self) -> Duration {
        Duration::from_millis(self.0.load(Ordering::Relaxed))
    }
}
fn press(app: &mut TuiApp, clock: &Clock, key: KeyCode) -> U {
    clock.0.fetch_add(1000, Ordering::Relaxed);
    app.release_transition_gesture_on_idle();
    app.release_transition_gesture_on_idle();
    runtime_event_to_candidate(
        Event::Key(KeyEvent::new(key, KeyModifiers::NONE)),
        80,
        24,
        app,
    )
    .unwrap()
}
fn click_text(app: &mut TuiApp, text: &str) -> U {
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| render_frame(frame, app)).unwrap();
    let buffer = terminal.backend().buffer();
    for y in 0..24 {
        let line: String = (0..80).map(|x| buffer[(x, y)].symbol()).collect();
        if let Some(x) = line.find(text) {
            return runtime_event_to_candidate(
                Event::Mouse(MouseEvent {
                    kind: MouseEventKind::Down(MouseButton::Left),
                    column: line[..x].chars().count() as u16,
                    row: y,
                    modifiers: KeyModifiers::NONE,
                }),
                80,
                24,
                app,
            )
            .unwrap();
        }
    }
    panic!("rendered CTA missing: {text}");
}

fn timed_key(
    app: &mut TuiApp,
    clock: &Clock,
    idle_ms: u64,
    code: KeyCode,
    kind: KeyEventKind,
) -> Option<U> {
    for _ in 0..idle_ms / 50 {
        clock.0.fetch_add(50, Ordering::Relaxed);
        app.release_transition_gesture_on_idle();
    }
    let event = Event::Key(KeyEvent::new_with_kind(code, KeyModifiers::NONE, kind));
    let candidate = runtime_event_to_candidate(event, 80, 24, app);
    if let Some(command) = candidate {
        assert!(!app.handle_candidate_owned(command).unwrap());
    }
    candidate
}

fn start_with_keys(session: GameSession, keys: &[KeyCode]) -> (TuiApp, Arc<Clock>) {
    let clock = Arc::new(Clock::default());
    let mut app = TuiApp::new_with_llm_enabled_and_clock(
        session,
        UiRuntimeConfig::default(),
        false,
        clock.clone(),
    );
    for &code in keys {
        let result = timed_key(&mut app, &clock, 650, code, KeyEventKind::Press);
        if code == KeyCode::F(3) {
            assert!(result.is_none())
        } else {
            result.unwrap();
        }
    }
    (app, clock)
}

#[test]
fn role_repeat_cannot_start_movement_or_wait_after_idle() {
    use KeyEventKind::*;
    for role in ['1', '5'] {
        let key = KeyCode::Char(role);
        for delay in [0, 450, 650] {
            let (mut app, clock) =
                start_with_keys(GameSession::try_new(42).unwrap(), &[KeyCode::Enter, key]);
            let before = app.revision();
            assert_eq!(before.turn, 0);
            let result = timed_key(&mut app, &clock, delay, key, Repeat);
            assert_eq!(app.revision(), before, "role {role}, {delay}ms, {result:?}");
            assert_eq!(result, None);
        }
    }
}

#[test]
fn focus_and_synthetic_release_do_not_rearm_the_role_key() {
    use KeyEventKind::*;
    let key = KeyCode::Char('1');
    for kind in [Repeat, Press] {
        let (mut app, clock) =
            start_with_keys(GameSession::try_new(42).unwrap(), &[KeyCode::Enter, key]);
        let before = app.revision();
        assert_eq!(timed_key(&mut app, &clock, 0, key, Release), None);
        assert_eq!(
            timed_key(&mut app, &clock, 0, KeyCode::Tab, Press),
            Some(U::FocusNext)
        );
        assert_eq!(timed_key(&mut app, &clock, 0, key, kind), None);
        assert_eq!(app.revision(), before);
    }
}

#[test]
fn confirming_throw_does_not_start_walking() {
    use KeyEventKind::*;
    for key in [KeyCode::Right, KeyCode::Char('l')] {
        let (mut app, clock) = start_with_keys(
            GameSession::new_for_playing(42),
            &[KeyCode::Char('t'), KeyCode::Char('e'), key],
        );
        let thrown = app.revision();
        assert_eq!(thrown.turn, 1);
        assert_eq!(timed_key(&mut app, &clock, 650, key, Repeat), None);
        assert_eq!(app.revision(), thrown);
    }
}

#[test]
fn fresh_playing_press_allows_repeated_walk_and_wait() {
    use KeyEventKind::*;
    for key in [KeyCode::Right, KeyCode::Char('5')] {
        let role = if key == KeyCode::Char('5') { '5' } else { '1' };
        let (mut app, clock) = start_with_keys(
            GameSession::try_new(42).unwrap(),
            &[KeyCode::Enter, KeyCode::Char(role)],
        );
        let first = timed_key(&mut app, &clock, 650, key, Press).unwrap();
        assert_eq!(timed_key(&mut app, &clock, 650, key, Repeat), Some(first));
        assert_eq!(app.revision().turn, 2);
    }
}

#[test]
fn knight_east_keys_advance_the_same_world() {
    let mut results = Vec::new();
    for key in [KeyCode::Char('l'), KeyCode::Right, KeyCode::Char('6')] {
        let clock = Arc::new(Clock::default());
        let mut app = TuiApp::new_with_llm_enabled_and_clock(
            GameSession::try_new(42).unwrap(),
            UiRuntimeConfig::default(),
            false,
            clock.clone(),
        );
        for code in [KeyCode::Enter, KeyCode::Char('1')] {
            let candidate = press(&mut app, &clock, code);
            app.handle_candidate_owned(candidate).unwrap();
        }
        let before = app.observation().player_pos;
        let candidate = runtime_event_to_candidate(
            Event::Key(KeyEvent::new(key, KeyModifiers::NONE)),
            80,
            24,
            &mut app,
        );
        if let Some(command) = candidate {
            app.handle_candidate_owned(command).unwrap();
        }
        results.push((before, app.observation().player_pos, app.revision()));
    }
    assert_eq!(results[0].1.x, results[0].0.x + 1);
    assert!(results.iter().all(|r| *r == results[0]), "{results:?}");
}

#[test]
fn all_projectile_directions_use_the_selected_item_and_match_direct_submit() {
    use aihack_ai_contract::{CommandIntent as C, Direction};
    for (key, direction) in [
        ('h', Direction::West),
        ('j', Direction::South),
        ('k', Direction::North),
        ('l', Direction::East),
        ('y', Direction::NorthWest),
        ('u', Direction::NorthEast),
        ('b', Direction::SouthWest),
        ('n', Direction::SouthEast),
    ] {
        for (action, letter) in [('t', 'e'), ('z', 'c')] {
            let session = GameSession::new_for_playing(42);
            let mut expected = session.clone();
            let item = session
                .observation()
                .inventory
                .iter()
                .find(|i| i.letter.0 == letter)
                .unwrap()
                .item;
            let clock = Arc::new(Clock::default());
            let mut app = TuiApp::new_with_llm_enabled_and_clock(
                session,
                UiRuntimeConfig::default(),
                false,
                clock.clone(),
            );
            let before = app.revision();
            for key in [action, letter] {
                let candidate = press(&mut app, &clock, KeyCode::Char(key));
                assert!(!app.handle_candidate_owned(candidate).unwrap());
                assert_eq!(app.revision(), before);
            }
            let candidate = press(&mut app, &clock, KeyCode::Char(key));
            let intent = if action == 't' {
                C::Throw { item, direction }
            } else {
                C::Zap { item, direction }
            };
            assert_eq!(candidate, U::Command(intent));
            app.handle_candidate_owned(candidate).unwrap();
            expected.submit(intent);
            assert_eq!(app.revision(), expected.revision());
        }
    }
}

#[test]
fn mouse_starts_game_and_selects_last_inventory_item_then_drop() {
    let mut app = TuiApp::new(
        GameSession::try_new(42).unwrap(),
        UiRuntimeConfig::default(),
    );
    for text in [
        "Press Enter to Start",
        "[0] Legacy",
        "[i] Inventory",
        "[e] rock",
        "[d] Drop",
    ] {
        let candidate = click_text(&mut app, text);
        assert!(!app.handle_candidate_owned(candidate).unwrap());
    }
    assert_eq!(app.observation().turn, 1);
    assert!(!app
        .observation()
        .inventory
        .iter()
        .any(|i| i.letter.0 == 'e'));
}

#[test]
fn page_keys_select_directions_only_inside_direction_menus() {
    use aihack_ai_contract::{CommandIntent as C, Direction};
    let clock = Arc::new(Clock::default());
    let mut app = TuiApp::new_with_llm_enabled_and_clock(
        GameSession::new_for_playing(42),
        UiRuntimeConfig::default(),
        false,
        clock.clone(),
    );
    let before = app.revision();
    let mut send = |code| {
        let command = press(&mut app, &clock, code);
        app.handle_candidate_owned(command).unwrap();
        command
    };
    send(KeyCode::Char('?'));
    assert_eq!(send(KeyCode::PageDown), U::MenuPage(true));
    send(KeyCode::Esc);
    send(KeyCode::Char('t'));
    send(KeyCode::Char('e'));
    assert!(matches!(
        send(KeyCode::PageUp),
        U::Command(C::Throw {
            direction: Direction::NorthEast,
            ..
        })
    ));
    assert_eq!(app.revision().turn, before.turn + 1);
}

#[test]
fn cancelling_item_or_direction_selection_preserves_revision() {
    let clock = Arc::new(Clock::default());
    let mut app = TuiApp::new_with_llm_enabled_and_clock(
        GameSession::new_for_playing(42),
        UiRuntimeConfig::default(),
        false,
        clock.clone(),
    );
    let before = app.revision();
    for key in [
        KeyCode::Char('t'),
        KeyCode::Esc,
        KeyCode::Char('t'),
        KeyCode::Char('e'),
        KeyCode::Esc,
    ] {
        let c = press(&mut app, &clock, key);
        app.handle_candidate_owned(c).unwrap();
        assert_eq!(app.revision(), before);
    }
}

#[test]
fn durable_save_survives_two_app_lifetimes_and_rng_continuation() {
    use aihack_ai_contract::CommandIntent as C;
    let directory = tempfile::tempdir().unwrap();
    let mut expected = GameSession::new_for_playing(42);
    expected.submit(C::Wait);
    {
        let mut app = TuiApp::new(GameSession::new_for_playing(42), UiRuntimeConfig::default())
            .with_save_directory(directory.path())
            .unwrap();
        app.handle_candidate_owned(U::Command(C::Wait)).unwrap();
        app.quick_save().unwrap();
    }
    let mut restored = TuiApp::new(GameSession::try_new(7).unwrap(), UiRuntimeConfig::default())
        .with_save_directory(directory.path())
        .unwrap();
    restored.quick_load().unwrap();
    assert_eq!(restored.revision(), expected.revision());
    restored
        .handle_candidate_owned(U::Command(C::Wait))
        .unwrap();
    expected.submit(C::Wait);
    assert_eq!(restored.revision(), expected.revision());
}

#[test]
fn quaff_shortcut_never_exits_and_quit_requires_confirmation() {
    use aihack_tui::tui::{key_to_candidate, TuiApp, UiCommandCandidate, UiRuntimeConfig};
    let mut app = TuiApp::new(GameSession::new_for_playing(42), UiRuntimeConfig::default());
    let before = app.revision();
    let quaff = key_to_candidate('q', &app.observation()).unwrap();
    assert!(!app.handle_candidate_owned(quaff).unwrap());
    assert_eq!(before, app.revision());
    app.handle_candidate_owned(UiCommandCandidate::CloseOverlay)
        .unwrap();
    assert!(!app
        .handle_candidate_owned(UiCommandCandidate::Quit)
        .unwrap());
    assert_eq!(before, app.revision());
}

#[test]
fn visible_starting_monster_and_floor_item_reach_map_and_hover() {
    let session = GameSession::new_for_playing(42);
    let observation = session.observation();
    let area = Rect::new(0, 0, 40, 20);
    let viewport = Viewport::from_rect(
        aihack_ai_contract::Pos { x: 0, y: 0 },
        observation.player_pos,
        area,
    );
    let mut buffer = Buffer::empty(area);
    MapWidget {
        observation: &observation,
        viewport,
        labels: &[],
        theme: UiTheme::standard(),
    }
    .render(area, &mut buffer);
    assert_eq!(buffer[(6, 5)].symbol(), "d");
    assert_eq!(buffer[(8, 5)].symbol(), "!");
    let lines = render_panels::inspect_lines(
        &observation,
        Some(aihack_ai_contract::Pos { x: 8, y: 5 }),
        aihack_tui::tui::UiPanel::Inspect,
        &[],
    );
    assert!(lines.iter().any(|line| line.contains("potion")));
}

#[test]
fn undersized_terminal_can_exit_without_an_invisible_confirmation() {
    let mut app = TuiApp::new(GameSession::new_for_playing(42), UiRuntimeConfig::default());
    let candidate = runtime_event_to_candidate(
        Event::Key(KeyEvent::new(KeyCode::Char('Q'), KeyModifiers::NONE)),
        59,
        23,
        &mut app,
    )
    .unwrap();
    assert!(app.handle_candidate_owned(candidate).unwrap());
}

#[test]
fn full_inventory_contains_all_starting_items() {
    let observation = GameSession::new_for_playing(42).observation();
    let lines = render_panels::inventory_overlay_lines(&observation);
    for item in &observation.inventory {
        assert!(
            lines
                .iter()
                .any(|line| line.starts_with(&format!("{} ", item.letter.0))),
            "missing {}",
            item.letter.0
        );
    }
}

#[test]
fn minimum_log_shows_message_body_and_status_shows_hunger() {
    for (w, h) in [(60, 24), (80, 24), (120, 36)] {
        let layout = compute_layout(w, h);
        let mut buffer = Buffer::empty(layout.root);
        render_panels::TextPanel {
            title: "LOG",
            lines: vec!["! hit for 3".into()],
        }
        .render(layout.log, &mut buffer);
        let text: String = buffer.content.iter().map(|cell| cell.symbol()).collect();
        assert!(text.contains("! hit for 3"));
    }
    assert!(
        render_panels::status_lines(&GameSession::new_for_playing(42).observation())
            .iter()
            .any(|line| line.contains("food"))
    );
}

#[test]
fn p2_default_confirm_matches_knight_and_zero_keeps_legacy() {
    let start = |key| start_with_keys(GameSession::try_new(42).unwrap(), &[KeyCode::Enter, key]).0;
    let default = start(KeyCode::Enter);
    assert_eq!(default.revision(), start(KeyCode::Char('1')).revision());
    assert_eq!(
        default.observation().campaign.unwrap().role,
        aihack_ai_contract::Role::Knight
    );
    let legacy = start(KeyCode::Char('0'));
    assert!(legacy.observation().campaign.is_none());
    assert_eq!(legacy.revision().turn, 0);
}

#[test]
fn p2_camera_fits_map_and_ignores_padding_on_resize() {
    let (mut app, _) = start_with_keys(
        GameSession::try_new(42).unwrap(),
        &[KeyCode::Enter, KeyCode::Char('1')],
    );
    let before = app.revision();
    for (w, h) in [(80, 24), (160, 48), (50, 18), (60, 24), (80, 24)] {
        let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(w, h)).unwrap();
        term.draw(|frame| render_frame(frame, &mut app)).unwrap();
        let buffer = term.backend().buffer();
        if w < 60 {
            assert!(buffer
                .content()
                .iter()
                .map(|c| c.symbol())
                .collect::<String>()
                .contains("resize"));
            continue;
        }
        let layout = compute_layout(w, h);
        let camera = app.viewport_for_observation(layout);
        assert_eq!(camera.origin, aihack_ai_contract::Pos { x: 0, y: 0 });
        let player = app.observation().player_pos;
        let cell = camera.world_to_terminal(player, layout.map).unwrap();
        assert_eq!(buffer[cell].symbol(), "@");
        assert_eq!(
            camera.terminal_to_world(cell.0, cell.1, layout.map),
            Some(player)
        );
        if layout.map.width > 80 {
            assert_eq!(camera.terminal_to_world(0, 0, layout.map), None);
            assert_eq!(
                runtime_event_to_candidate(
                    Event::Mouse(MouseEvent {
                        kind: MouseEventKind::Down(MouseButton::Left),
                        column: 0,
                        row: 0,
                        modifiers: KeyModifiers::NONE
                    }),
                    w,
                    h,
                    &mut app
                ),
                None
            );
        }
        let right = Event::Mouse(MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: cell.0 + 1,
            row: cell.1,
            modifiers: KeyModifiers::NONE,
        });
        assert_eq!(
            runtime_event_to_candidate(right, w, h, &mut app),
            Some(U::Command(aihack_ai_contract::CommandIntent::Move(
                aihack_ai_contract::Direction::East
            )))
        );
        assert_eq!(app.revision(), before);
    }
}

#[test]
fn p2_map_and_inspection_share_room_corridor_and_masked_door_symbols() {
    use aihack_ai_contract::{DoorState, Pos, TileKind};
    use aihack_tui::tui::UiPanel;
    let (app, _) = start_with_keys(
        GameSession::try_new(42).unwrap(),
        &[KeyCode::Enter, KeyCode::Enter],
    );
    let mut obs = app.observation();
    // 표시 경계만 격리한다. 첫 방의 중심은 (8,4), x=25는 두 방 구역 사이에 있다.
    let template = obs.visible_tiles[0].clone();
    obs.visible_entities.clear();
    obs.visible_tiles.clear();
    for (x, y, kind) in [
        (9, 4, TileKind::Floor),
        (25, 4, TileKind::Floor),
        (26, 4, TileKind::Door(DoorState::Closed)),
        (27, 4, TileKind::Door(DoorState::Open)),
        (24, 3, TileKind::Wall),
        (25, 3, TileKind::HiddenDoor),
        (26, 3, TileKind::Wall),
        (23, 2, TileKind::Wall),
        (23, 3, TileKind::Wall),
        (23, 4, TileKind::Wall),
        (28, 4, TileKind::StairsDown),
        (29, 4, TileKind::StairsUp),
    ] {
        let pos = Pos { x, y };
        obs.visible_tiles.push(aihack_ai_contract::TileObservation {
            pos,
            rel: obs.player_pos.delta_to(pos),
            tile: kind,
            ..template.clone()
        });
    }
    let area = Rect::new(0, 0, 80, 21);
    let mut buf = Buffer::empty(area);
    MapWidget {
        observation: &obs,
        viewport: Viewport::for_observation(&obs, area),
        labels: &[],
        theme: UiTheme::standard(),
    }
    .render(area, &mut buf);
    for (x, y, symbol) in [
        (9, 4, "."),
        (25, 4, "#"),
        (26, 4, "+"),
        (27, 4, "/"),
        (25, 3, "-"),
        (23, 3, "|"),
        (28, 4, ">"),
        (29, 4, "<"),
        (30, 4, " "),
    ] {
        assert_eq!(buf[(x, y)].symbol(), symbol);
    }
    for (x, y, label) in [
        (9, 4, "floor"),
        (25, 4, "corridor"),
        (25, 3, "wall"),
        (30, 4, "unknown"),
    ] {
        let lines = render_panels::inspect_lines(&obs, Some(Pos { x, y }), UiPanel::Inspect, &[]);
        assert!(lines.contains(&format!("tile {label}")), "{lines:?}");
    }
    obs.player_pos = Pos { x: 78, y: 19 };
    let rect = Rect::new(4, 2, 40, 20);
    let camera = Viewport::for_observation(&obs, rect);
    assert_eq!(camera.origin, Pos { x: 40, y: 1 });
    assert_eq!(
        camera.world_to_terminal(obs.player_pos, rect),
        Some((42, 20))
    );
    assert_eq!(camera.terminal_to_world(42, 20, rect), Some(obs.player_pos));
    assert_eq!(camera.terminal_to_world(44, 20, rect), None);
}

#[test]
fn p2_knight_can_open_a_door_and_walk_into_the_rendered_corridor() {
    use aihack_ai_contract::Pos;
    let (mut app, clock) = start_with_keys(
        GameSession::try_new(42).unwrap(),
        &[KeyCode::Enter, KeyCode::Enter],
    );
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    let layout = compute_layout(80, 24);
    for (keys, turn, player_x, door) in [
        ("lllllj", 6, 13, "+"),
        ("ol", 7, 13, "/"),
        ("ll", 9, 15, "/"),
    ] {
        for ch in keys.chars() {
            let candidate = press(&mut app, &clock, KeyCode::Char(ch));
            app.handle_candidate_owned(candidate).unwrap();
        }
        let camera = app.viewport_for_observation(layout);
        assert_eq!(app.revision().turn, turn);
        assert_eq!(camera.player_pos, Pos { x: player_x, y: 5 });
        term.draw(|f| render_frame(f, &mut app)).unwrap();
        let cell = |x, y| camera.world_to_terminal(Pos { x, y }, layout.map).unwrap();
        let buf = term.backend().buffer();
        assert_eq!(buf[cell(player_x, 5)].symbol(), "@");
        let obs = app.observation();
        let door_pos = Pos { x: 14, y: 5 };
        assert_eq!(
            aihack_runtime::terrain::TerrainView::from_observation(&obs)
                .glyph(door_pos)
                .unwrap()
                .to_string(),
            door
        );
        if turn != 9 {
            assert_eq!(buf[cell(14, 5)].symbol(), door);
        } else {
            // 통과 직후 반려동물이 문 위로 따라온다. 지형과 실제 표시 우선순위를 함께 확인한다.
            assert!(obs
                .visible_entities
                .iter()
                .any(|entity| entity.pos == door_pos
                    && entity.kind
                        == aihack_ai_contract::EntityKind::Monster(
                            aihack_ai_contract::MonsterKind::Pony
                        )));
            assert_eq!(buf[cell(14, 5)].symbol(), "u");
            assert_eq!(buf[cell(16, 5)].symbol(), "#");
            assert_eq!(buf[cell(8, 4)].symbol(), "<");
        }
    }
}

#[test]
fn a42_rejected_creation_shortcuts_leave_selected_build_and_confirmation_unchanged() {
    use aihack_ai_contract::{Alignment, Race, Role};
    use KeyEventKind::*;
    let selected = |app: &mut TuiApp| {
        let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
        term.draw(|frame| render_frame(frame, app)).unwrap();
        (0..24)
            .map(|y| {
                (0..80)
                    .map(|x| term.backend().buffer()[(x, y)].symbol())
                    .collect::<String>()
            })
            .find(|line| line.contains("Selected:"))
            .unwrap()
    };
    for (kind, gap, mouse) in [
        (Release, 650, false),
        (Repeat, 650, true),
        (Press, 100, false),
    ] {
        let (mut game, clock) = start_with_keys(
            GameSession::try_new(42).unwrap(),
            &[KeyCode::Enter, KeyCode::Tab],
        );
        let before = selected(&mut game);
        assert!(before.contains("Neutral Human Scout"));
        assert_eq!(
            timed_key(&mut game, &clock, gap, KeyCode::Char('3'), kind),
            None
        );
        assert_eq!(selected(&mut game), before);
        let confirm = if mouse {
            click_text(&mut game, "Press Enter to confirm")
        } else {
            press(&mut game, &clock, KeyCode::Enter)
        };
        game.handle_candidate_owned(confirm).unwrap();
        let c = game.observation().campaign.unwrap();
        assert_eq!(
            (c.role, c.race, c.alignment),
            (Role::Scout, Some(Race::Human), Some(Alignment::Neutral))
        );
    }
    let (mut game, clock) = start_with_keys(
        GameSession::try_new(42).unwrap(),
        &[KeyCode::Enter, KeyCode::Tab, KeyCode::Char('r')],
    );
    let before = selected(&mut game);
    assert!(before.contains("Neutral Elf Scout"));
    assert_eq!(
        timed_key(&mut game, &clock, 100, KeyCode::Char('1'), Press),
        None
    );
    assert_eq!(selected(&mut game), before);
    timed_key(&mut game, &clock, 700, KeyCode::Char('3'), Press).unwrap();
    assert_eq!(game.observation().campaign.unwrap().role, Role::Mage);
}

#[test]
fn a42_v1_current_level_controls_camera_terrain_clicks_and_reload() {
    use aihack_ai_contract::{CommandIntent, Direction, Pos};
    use aihack_tui::tui::compute_layout;
    use U as UiCommandCandidate;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("quick-save.json");
    // Audit 42에서 구 빌드로 생성한 사용자 정의 콘텐츠 표본을 그대로 로드한다.
    let original = include_bytes!("../../../tests/fixtures/a42_registry_old_v1.json");
    std::fs::write(&path, original).unwrap();
    let fresh = || {
        let (client, clock) = start_with_keys(GameSession::try_new(42).unwrap(), &[]);
        (client.with_save_directory(dir.path()).unwrap(), clock)
    };
    let (mut game, clock) = fresh();
    timed_key(
        &mut game,
        &clock,
        650,
        KeyCode::Char('L'),
        KeyEventKind::Press,
    )
    .unwrap();
    let initial = game.revision();
    let pos = Pos { x: 40, y: 5 };
    assert_eq!(game.observation().player_pos, pos);
    for (w, h) in [(80, 24), (60, 24), (50, 18), (160, 48), (80, 24)] {
        let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(w, h)).unwrap();
        term.draw(|frame| render_frame(frame, &mut game)).unwrap();
        let buffer = term.backend().buffer();
        if w < 60 {
            assert!(buffer
                .content()
                .iter()
                .map(|c| c.symbol())
                .collect::<String>()
                .contains("resize"));
            continue;
        }
        let layout = compute_layout(w, h);
        let vp = game.viewport_for_observation(layout);
        let (x, y) = vp
            .world_to_terminal(pos, layout.map)
            .expect("loaded V1 player must be on screen");
        assert_eq!(vp.terminal_to_world(x, y, layout.map), Some(pos));
        assert_eq!(buffer[(x, y)].symbol(), "@");
        let players = (0..layout.map.height)
            .flat_map(|row| (0..layout.map.width).map(move |col| (col, row)))
            .filter(|&cell| buffer[cell].symbol() == "@")
            .count();
        assert_eq!(players, 1);
        assert_eq!(
            aihack_runtime::terrain::TerrainView::from_observation(&game.observation()).glyph(pos),
            Some('.')
        );
        let click = |game: &mut TuiApp, column| {
            runtime_event_to_candidate(
                Event::Mouse(MouseEvent {
                    column,
                    row: y,
                    kind: MouseEventKind::Down(MouseButton::Left),
                    modifiers: KeyModifiers::NONE,
                }),
                w,
                h,
                game,
            )
        };
        assert_eq!(
            click(&mut game, x - 1),
            Some(UiCommandCandidate::Command(CommandIntent::Move(
                Direction::West
            )))
        );
        if layout.map.width > 42 {
            assert_eq!(click(&mut game, x + 2), None);
        }
        assert_eq!(game.revision(), initial);
    }
    assert_eq!(std::fs::read(&path).unwrap(), original.as_slice());
    let (x, y) = game
        .viewport_for_observation(compute_layout(80, 24))
        .world_to_terminal(pos, compute_layout(80, 24).map)
        .unwrap();
    let west = runtime_event_to_candidate(
        Event::Mouse(MouseEvent {
            column: x - 1,
            row: y,
            kind: MouseEventKind::Down(MouseButton::Left),
            modifiers: KeyModifiers::NONE,
        }),
        80,
        24,
        &mut game,
    )
    .unwrap();
    game.handle_candidate_owned(west).unwrap();
    assert_eq!(game.observation().player_pos, Pos { x: 39, y: 5 });
    assert_eq!(game.revision().turn, 1);
    timed_key(
        &mut game,
        &clock,
        650,
        KeyCode::Char('S'),
        KeyEventKind::Press,
    )
    .unwrap();
    let (mut restored, second) = fresh();
    timed_key(
        &mut restored,
        &second,
        650,
        KeyCode::Char('L'),
        KeyEventKind::Press,
    )
    .unwrap();
    assert_eq!(restored.revision(), game.revision());
    assert_eq!(
        restored
            .viewport_for_observation(compute_layout(80, 24))
            .width,
        42
    );
}

#[test]
fn p3_wield_hides_unseen_motion_in_log_history_and_llm() {
    use aihack_ai_contract::GameEvent;
    let (mut app, clock) = start_with_keys(
        GameSession::try_new(42).unwrap(),
        &[
            KeyCode::Enter,
            KeyCode::F(3),
            KeyCode::Enter,
            KeyCode::Char('w'),
            KeyCode::Char('a'),
        ],
    );
    let obs = app.observation();
    let log = render_panels::log_lines(&obs, &[]);
    assert!(log[0].contains("equip"), "{log:?}");
    let llm = aihack_llm::service::LlmObservationView::from(&obs);
    assert!(!llm
        .last_events
        .iter()
        .any(|e| matches!(e,GameEvent::EntityMoved{to,..} if to.x==64 && to.y==5)));
    let walk = press(&mut app, &clock, KeyCode::Char('j'));
    app.handle_candidate_owned(walk).unwrap();
    assert!(render_panels::log_lines(&app.observation(), &[])[0].contains("You moved (8,5)"));
    let open = press(&mut app, &clock, KeyCode::Char('M'));
    app.handle_candidate_owned(open).unwrap();
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    term.draw(|f| render_frame(f, &mut app)).unwrap();
    let text = term
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|c| c.symbol())
        .collect::<String>();
    assert!(text.contains("equip") && !text.contains("64,5") && !text.contains("65,4"));
    assert!(text.contains("Creature moved (8,4)") && text.contains("You moved (8,5)"));
}

#[test]
fn p3_pet_is_not_hostile_and_labels_do_not_write_to_map_cells() {
    use aihack_tui::tui::labels::{collect_auto_labels, LabelKind};
    let (app, _) = start_with_keys(
        GameSession::try_new(42).unwrap(),
        &[KeyCode::Enter, KeyCode::Enter],
    );
    let mut obs = app.observation();
    let idx = obs
        .visible_entities
        .iter()
        .position(|e| e.faction == Some(aihack_ai_contract::Faction::Pet))
        .unwrap();
    let pos = obs.visible_entities[idx].pos;
    let labels = collect_auto_labels(&obs, 0);
    assert!(
        labels
            .iter()
            .any(|l| l.pos == pos && l.text.contains("pet")),
        "{labels:?}"
    );
    let area = Rect::new(0, 0, 80, 21);
    let render = |labels| {
        let mut buf = Buffer::empty(area);
        MapWidget {
            observation: &obs,
            viewport: Viewport::for_observation(&obs, area),
            labels,
            theme: UiTheme::standard(),
        }
        .render(area, &mut buf);
        buf
    };
    assert_eq!(render(&labels), render(&[]));
    obs.visible_entities[idx].faction = Some(aihack_ai_contract::Faction::Hostile);
    assert!(collect_auto_labels(&obs, 0)
        .iter()
        .any(|l| l.pos == pos && l.kind == LabelKind::HostileAdjacent));
}

#[test]
fn p5_hero_can_read_equipped_known_zero_in_list_actions_and_reload() {
    let (mut app, clock) = start_with_keys(
        GameSession::try_new(42).unwrap(),
        &[
            KeyCode::Enter,
            KeyCode::F(3),
            KeyCode::Char('1'),
            KeyCode::Char('w'),
            KeyCode::Char('a'),
        ],
    );
    let equipped = app.revision();
    assert_eq!(equipped.turn, 1);
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(60, 24)).unwrap();
    for key in ['i', 'a'] {
        let cmd = press(&mut app, &clock, KeyCode::Char(key));
        app.handle_candidate_owned(cmd).unwrap();
        term.draw(|frame| render_frame(frame, &mut app)).unwrap();
        let buf = term.backend().buffer();
        let lines = (0..24)
            .map(|y| (0..60).map(|x| buf[(x, y)].symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");
        if key == 'a' {
            assert!(
                lines.contains("Item action") && lines.contains("a x1 long sword"),
                "{lines}"
            );
        } else {
            assert!(
                lines.contains("[a] long sword (weapon) +0 uncursed"),
                "{lines}"
            );
        }
        assert!(
            lines.contains("long sword")
                && lines.contains("(weapon)")
                && lines.contains("+0")
                && lines.contains("uncursed"),
            "{lines}"
        );
        assert_eq!(app.revision(), equipped);
    }
    let cancel = press(&mut app, &clock, KeyCode::Esc);
    app.handle_candidate_owned(cancel).unwrap();
    app.quick_save().unwrap();
    app.quick_load().unwrap();
    assert_eq!(app.revision(), equipped);
    let labels = render_panels::inventory_overlay_lines(&app.observation());
    assert!(labels.iter().any(|line| line.contains("long sword")
        && line.contains("(weapon)")
        && line.contains("+0")));
}
