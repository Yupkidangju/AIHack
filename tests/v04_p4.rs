use aihack_ai_contract::{CommandIntent as C, Direction as D, EntityId, ItemKind as I, Role};
use aihack_core::domain::entity::EntityLocation;
use aihack_runtime::{save::SaveDataV1, GameClient, GameSession};
use aihack_tui::tui::{
    render_frame, runtime_event_to_candidate, TuiApp, UiClock, UiCommandCandidate as U,
    UiRuntimeConfig,
};
use crossterm::event::{
    Event, KeyCode as K, KeyEvent, KeyEventKind as Kind, KeyModifiers, MouseButton, MouseEvent,
    MouseEventKind,
};
use ratatui::{backend::TestBackend, Terminal};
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
struct Play(TuiApp, Arc<Clock>);
impl Play {
    fn new(s: GameSession) -> Self {
        let clock = Arc::new(Clock::default());
        Self(
            TuiApp::new_with_llm_enabled_and_clock(
                s,
                UiRuntimeConfig::default(),
                false,
                clock.clone(),
            ),
            clock,
        )
    }
    fn wait(&mut self) {
        self.1 .0.fetch_add(650, Ordering::Relaxed);
        self.0.release_transition_gesture_on_idle();
        self.0.release_transition_gesture_on_idle();
    }
    fn input(&mut self, event: Event) -> Option<U> {
        let c = runtime_event_to_candidate(event, 80, 24, &mut self.0)?;
        let exit = self.0.handle_candidate_owned(c).unwrap();
        assert_eq!(exit, c == U::ConfirmQuit);
        Some(c)
    }
    fn send(&mut self, k: K, kind: Kind) -> Option<U> {
        self.input(Event::Key(KeyEvent::new_with_kind(
            k,
            KeyModifiers::NONE,
            kind,
        )))
    }
    fn key(&mut self, k: K) -> U {
        self.wait();
        self.send(k, Kind::Press)
            .unwrap_or_else(|| panic!("missing {k:?}\n{}", self.screen()))
    }
    fn keys(&mut self, keys: &str) -> U {
        let mut last = None;
        for c in keys.chars() {
            last = Some(self.key(match c {
                '_' => K::Enter,
                '~' => K::Tab,
                '^' => K::Esc,
                _ => K::Char(c),
            }));
        }
        last.unwrap()
    }
    fn screen(&mut self) -> String {
        let mut term = Terminal::new(TestBackend::new(80, 24)).unwrap();
        term.draw(|frame| render_frame(frame, &mut self.0)).unwrap();
        let buf = term.backend().buffer();
        (0..24)
            .map(|y| (0..80).map(|x| buf[(x, y)].symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }
    fn click(&mut self, text: &str) -> U {
        let screen = self.screen();
        let (row, column) = screen
            .lines()
            .enumerate()
            .find_map(|(row, s)| s.find(text).map(|i| (row, s[..i].chars().count())))
            .unwrap_or_else(|| panic!("{text} not in {screen}"));
        self.input(Event::Mouse(MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: column as u16,
            row: row as u16,
            modifiers: KeyModifiers::NONE,
        }))
        .unwrap()
    }
}
fn start(role: Role) -> GameSession {
    let mut g = GameSession::try_new(42).unwrap();
    for c in [C::Wait, C::StartCampaign { role }] {
        assert!(g.submit(c).accepted);
    }
    g
}
fn give(s: &mut SaveDataV1, kind: I) -> (EntityId, char) {
    let id = s
        .world
        .entities
        .spawn_item(
            kind,
            EntityLocation::Inventory {
                owner: s.world.player_id,
            },
        )
        .unwrap();
    let letter = s.world.inventory.add_existing_with_next_letter(id).unwrap();
    s.world.entities.set_item_letter(id, letter);
    (id, letter.0)
}

#[test]
fn focus_preserves_movement_but_never_rearms_creation() {
    for focus in [K::Tab, K::BackTab] {
        let mut p = Play::new(GameSession::try_new(42).unwrap());
        p.keys("_1");
        p.send(focus, Kind::Press).unwrap();
        assert_eq!(p.send(K::Char('1'), Kind::Repeat), None);
        assert_eq!(p.send(K::Char('1'), Kind::Press), None);
        assert_eq!(p.0.revision().turn, 0);
        let east = p.key(K::Right);
        p.send(focus, Kind::Press).unwrap();
        assert_eq!(p.send(K::Right, Kind::Repeat), Some(east));
        assert_eq!(p.0.revision().turn, 2);
        p.send(K::Right, Kind::Release);
        assert_eq!(p.send(K::Right, Kind::Repeat), None);
    }
}

#[test]
fn quick_item_then_direction_does_not_require_three_quiet_windows() {
    let mut p = Play::new(GameSession::new_for_playing(42));
    let before = p.0.revision();
    for k in [K::Char('t'), K::Char('e'), K::PageUp] {
        p.1 .0.fetch_add(100, Ordering::Relaxed);
        assert!(p.send(k, Kind::Press).is_some(), "{k:?}");
    }
    assert_eq!(p.0.revision().turn, before.turn + 1);
    assert_eq!(p.send(K::PageUp, Kind::Repeat), None);
    assert!(
        p.screen().contains("threw"),
        "throw result hidden by missed counterattack"
    );
}

#[test]
fn hidden_inventory_key_cannot_execute_an_off_page_command() {
    let mut s = start(Role::Knight).to_save_data();
    for _ in 0..11 {
        give(&mut s, I::Rock);
    }
    let mut p = Play::new(GameSession::from_save_data(s).unwrap());
    let before = p.0.revision();
    p.keys("d");
    p.wait();
    assert_eq!(p.send(K::Char('k'), Kind::Press), None);
    assert_eq!(p.0.revision(), before);
    p.keys(">k");
    assert_eq!(p.0.revision().turn, 1);
}

fn bags() -> (GameSession, EntityId, EntityId) {
    let mut s = start(Role::Knight).to_save_data();
    let mut bag = EntityId(0);
    for _ in 0..11 {
        bag = give(&mut s, I::Sack).0;
    }
    let mut last = EntityId(0);
    for _ in 0..11 {
        last = s
            .world
            .entities
            .spawn_item(I::Rock, EntityLocation::InContainer { container: bag })
            .unwrap();
        assert!(s.world.entities.push_contained_item(bag, last));
    }
    (GameSession::from_save_data(s).unwrap(), bag, last)
}

#[test]
fn container_and_contents_are_reachable_after_nine_and_beyond_ai_cap() {
    let (game, bag, last) = bags();
    let expected = C::ContainerTake {
        container: bag,
        item: last,
    };
    let obs = game.observation();
    assert!(obs.legal_actions.contains(&expected));
    assert_eq!(obs.action_space.commands.len(), 64);
    assert_eq!(
        obs.action_space.commands[63],
        aihack_ai_contract::ActionIntent::Command(obs.legal_actions[63])
    );
    assert!(!obs
        .action_space
        .commands
        .contains(&aihack_ai_contract::ActionIntent::Command(
            obs.legal_actions[64]
        )));
    println!(
        "boundary: total={}, 64={:?}, 65={:?}, take={}",
        obs.legal_actions.len(),
        obs.legal_actions[63],
        obs.legal_actions[64],
        1 + obs
            .legal_actions
            .iter()
            .position(|c| *c == expected)
            .unwrap()
    );
    assert!(!obs
        .action_space
        .commands
        .contains(&aihack_ai_contract::ActionIntent::Command(expected)));
    for cmd in &obs.legal_actions[63..=64] {
        let C::ContainerPut { item, .. } = *cmd else {
            panic!("unexpected boundary {cmd:?}")
        };
        let letter = obs
            .inventory
            .iter()
            .find(|i| i.item == item)
            .unwrap()
            .letter
            .0;
        let mut boundary = Play::new(game.clone());
        boundary.keys("C1>");
        assert_eq!(boundary.keys(&letter.to_string()), U::Command(*cmd));
        assert_eq!(boundary.0.revision().turn, 1);
    }
    let mut p = Play::new(game.clone());
    p.keys("C");
    assert!(p.screen().contains("[0]"));
    assert!(p.screen().contains("Page 1/2"));
    p.click("[>] Next");
    assert_eq!(p.keys("1"), U::ChooseContainer(bag));
    assert!(p.screen().contains("[0] Take"));
    p.input(Event::Mouse(MouseEvent {
        kind: MouseEventKind::ScrollDown,
        column: 40,
        row: 12,
        modifiers: KeyModifiers::NONE,
    }))
    .unwrap();
    assert_eq!(p.0.revision(), game.revision());
    assert_eq!(p.click("[1] Take"), U::Command(expected));
    let mut control = game;
    assert!(control.submit(expected).accepted);
    assert_eq!(p.0.revision(), control.revision());
    assert!(p.0.observation().inventory.iter().any(|i| i.item == last));
}

use aihack_ai_contract::{
    GameEvent, LearnedSpell, LevelId, Pos, RunState, SkillCategory, SpellKind, TileKind as T,
};

fn at_tile(mut save: SaveDataV1, level: LevelId, tile: T) -> SaveDataV1 {
    let map = &save.world.levels.get(level).unwrap().map;
    let pos = (0..map.height)
        .flat_map(|y| (0..map.width).map(move |x| Pos { x, y }))
        .find(|&p| map.tile(p) == Ok(tile))
        .unwrap_or_else(|| panic!("missing {level:?} {tile:?}"));
    save.world.current_level = level;
    save.world
        .entities
        .set_actor_location(save.world.player_id, level, pos);
    save
}
fn legacy() -> GameSession {
    let mut game = GameSession::try_new(42).unwrap();
    for _ in 0..2 {
        assert!(game.submit(C::Wait).accepted);
    }
    game
}
fn loaded(s: SaveDataV1) -> GameSession {
    GameSession::from_save_data(s).unwrap()
}

// 실제 dispatcher가 만든 명령을 원본 세션 복제본에 정확히 한 번 적용해 비교한다.
fn check(mut game: GameSession, source: &str, seq: &str, expected: &str) -> GameSession {
    let mut p = Play::new(game.clone());
    let before = game.observation();
    let rev = game.revision();
    let mut last = None;
    for ch in seq.chars() {
        assert_eq!(p.0.revision(), rev, "premature execution {seq}");
        last = Some(p.keys(&ch.to_string()));
    }
    let Some(U::Command(intent)) = last else {
        panic!("{seq}: {last:?} expected {expected}\n{}", p.screen())
    };
    let name = format!("{intent:?}");
    assert_eq!(
        name.split([' ', '(']).next(),
        Some(expected),
        "{seq}: {intent:?}"
    );
    let result = if matches!(
        intent,
        C::StartCampaign { .. } | C::StartCampaignWithBuild { .. }
    ) {
        game.start_equipped(intent, "")
    } else {
        game.submit(intent)
    };
    assert!(result.accepted, "{seq} {intent:?}: {:?}", result.events);
    assert_eq!(game.revision(), p.0.revision(), "{seq}");
    assert_eq!(game.observation(), p.0.observation(), "{seq}");
    assert_eq!(
        p.0.revision().turn,
        rev.turn + u64::from(result.turn_advanced)
    );
    let screen = p.screen();
    assert!(!screen.contains("Action rejected"));
    let after = game.observation();
    let log = if intent == C::ShowInventory {
        assert!(screen.contains("INVENTORY"));
        p.keys("^");
        "INVENTORY"
    } else if intent == C::AcknowledgeMore {
        assert_eq!(p.0.run_state(), RunState::Playing);
        "Playing"
    } else {
        let log = screen.lines().nth(20).unwrap().trim();
        if intent == C::Search {
            assert!(log.contains("Search"), "{log}");
        }
        log
    };
    let reactions = result
        .events
        .iter()
        .filter(|e| match e {
            GameEvent::EntityMoved { entity, .. } => *entity != before.player.entity,
            GameEvent::AttackResolved { attacker, .. } => *attacker != before.player.entity,
            _ => false,
        })
        .count();
    assert_eq!(p.keys("S"), U::Save);
    assert!(p.0.storage_error().is_none());
    assert_eq!(p.keys("."), U::Command(C::Wait));
    assert_ne!(p.0.revision(), game.revision());
    assert_eq!(p.keys("L"), U::Load);
    assert!(p.0.storage_error().is_none());
    assert_eq!(game.observation(), p.0.observation());
    assert_eq!(game.revision(), p.0.revision());
    let state = game.revision();
    if game.run_state() == RunState::Playing {
        let mut next = game.clone();
        let wait = next.submit(C::Wait);
        assert!(wait.accepted);
        assert_eq!(p.keys("."), U::Command(C::Wait));
        assert_eq!(p.0.revision(), next.revision());
    }
    println!("P4|{expected}|{source}|{seq}|{intent:?}|{}→{}|{:?}→{:?}|HP {}→{} MP {}→{} Gold {}→{} items {}→{}|{reactions}|{log}|{:?}",rev.turn,state.turn,before.player_pos,after.player_pos,before.player.hp,after.player.hp,before.player.mp,after.player.mp,before.player.gold,after.player.gold,before.inventory.len(),after.inventory.len(),state.snapshot_hash);
    game
}

#[test]
fn start_move_and_modal_routes() {
    let mut creation = GameSession::try_new(42).unwrap();
    creation.submit(C::Wait);
    let knight = check(creation.clone(), "N", "_", "StartCampaign");
    check(creation, "N", "~_", "StartCampaignWithBuild");
    check(knight.clone(), "N", ".", "Wait");
    check(knight.clone(), "N", "s", "Search");
    check(knight.clone(), "N", "p", "Pray");
    check(knight.clone(), "N", "my", "Chat");
    check(knight.clone(), "N", "i", "ShowInventory");
    let mut door = knight;
    for _ in 0..5 {
        assert!(door.submit(C::Move(D::East)).accepted);
    }
    let door = check(door, "N", "j", "Move");
    let opened = check(door.clone(), "N", "ol", "Open");
    check(opened, "N", "cl", "Close");
    check(door, "N", "Kl", "Kick");
    let mut more = legacy().to_save_data();
    more.run_state = RunState::MorePrompt;
    check(loaded(more), "F", "_", "AcknowledgeMore");
}

#[test]
fn inventory_and_equipment_routes() {
    let knight = start(Role::Knight);
    check(knight.clone(), "N", "wa", "Wield");
    check(knight.clone(), "N", "da", "Drop");
    check(knight, "N", "tal", "Throw");
    check(legacy(), "N", "zcl", "Zap");
    let mut s = start(Role::Knight).to_save_data();
    let (_, armor) = give(&mut s, I::ArmorLeather);
    let (_, ring) = give(&mut s, I::RingProtection);
    let (_, food) = give(&mut s, I::FoodRation);
    let (_, heal) = give(&mut s, I::PotionHealing);
    let (_, read) = give(&mut s, I::ScrollReveal);
    let (_, lamp) = give(&mut s, I::OilLamp);
    let g = loaded(s);
    let worn = check(g.clone(), "F", &format!("e{armor}"), "Wear");
    check(worn, "F", "x1", "TakeOff");
    let ringed = check(g.clone(), "F", &format!("P{ring}"), "PutOn");
    check(ringed, "F", "T", "RemoveRing");
    check(g.clone(), "F", &format!("f{food}"), "Eat");
    check(g.clone(), "F", &format!("q{heal}"), "Quaff");
    check(g.clone(), "F", &format!("r{read}"), "Read");
    check(g, "F", &format!("a{lamp}"), "Apply");
}

#[test]
fn level_and_shop_routes() {
    let main = LevelId::main;
    let knight = start(Role::Knight).to_save_data();
    let down = check(
        loaded(at_tile(knight.clone(), main(1), T::StairsDown)),
        "F",
        ">",
        "Descend",
    );
    check(down, "F", "<", "Ascend");
    check(
        loaded(at_tile(knight.clone(), main(3), T::StairsUp)),
        "F",
        "B",
        "EnterBranch",
    );
    check(
        loaded(at_tile(knight.clone(), main(3), T::Altar)),
        "F",
        "Oa",
        "Offer",
    );
    let fountain = knight
        .world
        .levels
        .levels
        .iter()
        .find(|l| l.map.tiles().contains(&T::Fountain))
        .unwrap()
        .id;
    let g = loaded(at_tile(knight.clone(), fountain, T::Fountain));
    check(g.clone(), "F", "g", "Drink");
    check(g, "F", "va0", "Dip");
    let mut shop = at_tile(
        knight,
        LevelId::new(aihack_ai_contract::BranchId::Mines, 1),
        T::Shop,
    );
    shop.world.gold = 1000;
    let s = loaded(shop.clone());
    check(s.clone(), "F", "$1", "Buy");
    check(s, "F", "$a", "Sell");
    let level = shop.world.current_level;
    let pos = shop
        .world
        .entities
        .entities()
        .iter()
        .find_map(|e| match e.item()?.2 {
            EntityLocation::OnMap { level: l, pos }
                if l == level && e.item_unpaid() == Some(true) =>
            {
                Some(pos)
            }
            _ => None,
        })
        .unwrap();
    shop.world
        .entities
        .set_actor_location(shop.world.player_id, level, pos);
    let debt = check(loaded(shop), "F", ",", "Pickup");
    let mut large = at_tile(debt.to_save_data(), level, T::Shop);
    check(debt, "F", "D", "Pay");
    let sale = loop {
        let (id, letter) = give(&mut large, I::Rock);
        if letter == 'P' {
            break id;
        }
    };
    let mut p = Play::new(loaded(large));
    p.keys("$");
    assert!(p.screen().contains("[!] Pay shop debt"));
    let mut found = false;
    for _ in 0..6 {
        if p.screen().contains("[P] Sell") {
            found = true;
            break;
        }
        p.key(K::PageDown);
    }
    assert!(found);
    assert_eq!(p.keys("P"), U::Command(C::Sell { item: sale }));
    assert!(!p.0.observation().inventory.iter().any(|i| i.item == sale));
    assert!(p.0.observation().player.current_shop_debt > 0);
}

#[test]
fn magic_and_skill_routes() {
    let mut s = start(Role::Knight).to_save_data();
    let (_, letter) = give(&mut s, I::WandWishing);
    if !s.world.identified_items.contains(&I::WandWishing) {
        s.world.identified_items.push(I::WandWishing);
    }
    check(loaded(s), "F", &format!("z{letter}1"), "Wish");
    let mut s = start(Role::Mage).to_save_data();
    s.world.learned_spells = vec![LearnedSpell {
        spell: SpellKind::ForceBolt,
        learned_at_turn: 0,
    }];
    check(loaded(s), "F", "Z1l", "Cast");
    let mut s = start(Role::Knight).to_save_data();
    let (sun, letter) = give(&mut s, I::BroadSword);
    s.world
        .entities
        .set_item_artifact_id(sun, Some("sunsword".to_owned()));
    s.world.generated_artifacts.insert("sunsword".into());
    s.world
        .skill_practice
        .insert(SkillCategory::Sword.key().to_string(), 60);
    let g = loaded(s);
    check(g.clone(), "F", &format!("V{letter}"), "Invoke");
    check(g.clone(), "F", "X2", "Enhance");
    check(g, "F", "E0e", "Engrave");
    let mut s = start(Role::Knight).to_save_data();
    let (_, scroll) = give(&mut s, I::ScrollIdentify);
    let (_, item) = give(&mut s, I::PotionHealing);
    if !s.world.identified_items.contains(&I::ScrollIdentify) {
        s.world.identified_items.push(I::ScrollIdentify);
    }
    check(loaded(s), "F", &format!("r{scroll}{item}"), "Identify");
}

#[test]
fn container_roundtrip_and_quit_boundary() {
    let mut s = start(Role::Knight).to_save_data();
    give(&mut s, I::Sack);
    let game = check(loaded(s), "F", "C1a", "ContainerPut");
    check(game, "F", "C11", "ContainerTake");
    let mut control = legacy();
    let mut app = Play::new(control.clone());
    let before = app.0.revision();
    app.keys("Qn");
    assert_eq!(app.0.revision(), before);
    assert_eq!(app.keys("Qy"), U::ConfirmQuit);
    assert_eq!(app.0.revision(), before);
    let out = control.submit(C::Quit);
    assert!(
        out.accepted && !out.turn_advanced && matches!(out.next_state, RunState::GameOver { .. })
    );
    println!("P4|Quit|N|Qn Qy|ConfirmQuit / engine Quit|0→0|unchanged|unchanged|0|Quit this run?|client exit");
}

#[test]
fn rejection_and_empty_list_are_visible_without_consuming_a_turn() {
    let mut s = legacy().to_save_data();
    let level = s.world.current_level;
    s.world
        .entities
        .set_actor_location(s.world.player_id, level, Pos { x: 11, y: 5 });
    s.world
        .levels
        .get_mut(level)
        .unwrap()
        .map
        .set_tile(Pos { x: 12, y: 5 }, T::Wall)
        .unwrap();
    let mut p = Play::new(loaded(s));
    let before = p.0.revision();
    p.keys("Kl");
    let line = p.screen();
    assert!(line.contains("Action rejected. No turn spent."));
    assert!(!line.contains("NoDoor"));
    assert_eq!(p.0.revision(), before);
    p.keys("C");
    assert!(p.screen().contains("No available choices"));
    p.keys("^");
    assert_eq!(p.0.revision(), before);
}

#[test]
fn tenth_container_and_tenth_item_use_zero_without_wrapping_to_first() {
    let (mut game, _, _) = bags();
    let mut s = game.to_save_data();
    let bag = s
        .world
        .inventory
        .entries
        .iter()
        .filter(|e| s.world.entities.item_data(e.item).unwrap().kind == I::Sack)
        .nth(9)
        .unwrap()
        .item;
    let mut tenth = EntityId(0);
    for _ in 0..10 {
        tenth = s
            .world
            .entities
            .spawn_item(I::Rock, EntityLocation::InContainer { container: bag })
            .unwrap();
        s.world.entities.push_contained_item(bag, tenth);
    }
    game = loaded(s);
    let mut p = Play::new(game);
    assert_eq!(p.keys("C0"), U::ChooseContainer(bag));
    assert_eq!(
        p.keys("0"),
        U::Command(C::ContainerTake {
            container: bag,
            item: tenth
        })
    );
    assert_eq!(p.0.revision().turn, 1);
}

#[test]
fn command_catalog_click_and_keyboard_match_after_paging() {
    let game = start(Role::Knight);
    let mut p = Play::new(game.clone());
    let mut keyboard = Play::new(game);
    p.click("[?] All");
    keyboard.keys("?");
    let before = p.0.revision();
    let mut pages = 0;
    while !p.screen().contains("[w] Wield") {
        pages += 1;
        assert!(pages < 6);
        p.click("[>] Next");
        keyboard.key(K::PageDown);
    }
    assert_eq!(p.click("[w] Wield"), keyboard.keys("w"));
    assert_eq!(p.0.revision(), before);
    assert_eq!(p.click("[a]"), keyboard.keys("a"));
    assert_eq!(p.0.revision(), keyboard.0.revision());
    assert_eq!(p.0.revision().turn, 1);
}

#[test]
fn non_ready_skills_are_informational_and_do_not_dismiss_the_menu() {
    let mut p = Play::new(start(Role::Knight));
    p.keys("X");
    let screen = p.screen();
    assert!(screen.contains("Skills") && !screen.contains("[2] Sword"));
    p.wait();
    assert_eq!(p.send(K::Char('2'), Kind::Press), None);
    assert_eq!(p.screen(), screen);
}

#[test]
fn adjacent_confirm_press_does_not_quit_but_a_fresh_press_does() {
    let mut p = Play::new(legacy());
    p.keys("Q");
    assert_eq!(p.send(K::Char('y'), Kind::Press), None);
    assert_eq!(p.keys("y"), U::ConfirmQuit);
}

// 임시 저장은 각각 새 폴더에서 비교한다. JSON 복원 과정의 런타임 전용 필드는 제외한다.
fn a46_persisted(mut play: Play, control: &GameSession) {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "aihack-a46-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("quick-save.json");
    play.0 = play.0.with_save_directory(&dir).unwrap();
    play.0.quick_save().unwrap();
    let actual: SaveDataV1 = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    let expected = control.to_save_data();
    assert_eq!(actual.rng_state, expected.rng_state);
    assert_eq!(actual.turn, expected.turn);
    assert_eq!(
        serde_json::to_value(actual).unwrap(),
        serde_json::to_value(expected).unwrap()
    );
    let mut restored = Play::new(GameSession::try_new(7).unwrap());
    restored.0 = restored.0.with_save_directory(&dir).unwrap();
    assert_eq!(restored.keys("L"), U::Load);
    assert_eq!(restored.0.revision(), control.revision());
    assert_eq!(restored.0.observation(), control.observation());
    let mut next = control.clone();
    assert!(next.submit(C::Wait).accepted);
    assert_eq!(restored.keys("."), U::Command(C::Wait));
    assert_eq!(restored.0.revision(), next.revision());
    drop(restored);
    drop(play);
    std::fs::remove_file(path).unwrap();
    for name in ["quick-save.lock", "alternate-save.lock"] {
        std::fs::remove_file(dir.join(name)).unwrap();
    }
    std::fs::remove_dir(dir).unwrap();
}

fn a46_water(tile: T, depth: i16) {
    for potion in [false, true] {
        let mut save = at_tile(
            start(Role::Knight).to_save_data(),
            LevelId::main(depth),
            tile,
        );
        if potion {
            give(&mut save, I::Rock);
            assert_eq!(give(&mut save, I::PotionHealing).1, 'g');
        }
        let base = loaded(save);
        let g = base
            .observation()
            .inventory
            .iter()
            .find(|i| i.letter.0 == 'g')
            .map(|i| i.item);
        assert_eq!(g.is_some(), potion);
        let mut menu = Play::new(base.clone());
        menu.keys("q");
        let text = menu.screen();
        let water = text.lines().find(|l| l.contains("Drink from")).unwrap();
        assert!(water.contains("[0]") && !water.contains("[g]"), "{water}");
        assert_eq!(text.matches("[g]").count(), usize::from(potion));
        if !potion {
            menu.wait();
            assert_eq!(menu.send(K::Char('g'), Kind::Press), None);
            assert_eq!(menu.screen(), text);
            assert_eq!(menu.0.revision(), base.revision());
            a46_persisted(menu, &base);
        }
        for path in ["g", "q0", "click-0", "qg", "click-g"] {
            let intent = match path {
                "qg" | "click-g" => match g {
                    Some(item) => C::Quaff { item },
                    None => continue,
                },
                _ => C::Drink,
            };
            let mut play = Play::new(base.clone());
            let selected = match path {
                "click-0" | "click-g" => {
                    play.keys("q");
                    play.click(if path == "click-0" { "[0]" } else { "[g]" })
                }
                _ => play.keys(path),
            };
            assert_eq!(selected, U::Command(intent), "{path}");
            let mut control = base.clone();
            let result = control.submit(intent);
            assert!(result.accepted && result.turn_advanced);
            assert_eq!(play.0.revision().turn, 1);
            assert_eq!(play.0.revision(), control.revision());
            let obs = play.0.observation();
            assert_eq!(obs, control.observation());
            if let Some(id) = g {
                assert_eq!(
                    obs.inventory.iter().any(|i| i.item == id),
                    intent == C::Drink
                );
                assert_eq!(
                    result
                        .events
                        .iter()
                        .any(|e| matches!(e,GameEvent::ItemConsumed{item,..} if *item==id)),
                    intent != C::Drink
                );
            }
            println!(
                "A46 {tile:?} potion={potion} {path} {intent:?} gold={} items={} draws={} {:?}",
                obs.player.gold,
                obs.inventory.len(),
                control.to_save_data().rng_state.draws,
                control.revision()
            );
            a46_persisted(play, &control);
        }
    }
}

#[test]
fn a46_fountain_shortcuts_match_clicks() {
    a46_water(T::Fountain, 1);
}
#[test]
fn a46_sink_shortcuts_match_clicks() {
    a46_water(T::Sink, 2);
}

#[test]
fn a46_unavailable_direct_commands_explain_without_submitting() {
    let base = start(Role::Knight);
    for (ch, hint) in [
        (',', "Pickup"),
        ('B', "Branch"),
        ('>', "Descend"),
        ('<', "Ascend"),
        ('g', "Drink"),
        ('D', "Pay"),
        ('T', "Remove ring"),
    ] {
        let mut p = Play::new(base.clone());
        assert_eq!(p.send(K::Char(ch), Kind::Press), None);
        let screen = p.screen();
        let log = screen.lines().nth(20).unwrap();
        assert!(
            log.contains(hint) && log.contains("unavailable"),
            "{ch} {log}"
        );
        assert_eq!(p.0.revision(), base.revision());
        assert_eq!(p.0.observation(), base.observation());
        a46_persisted(p, &base);
    }
}

#[test]
fn a46_ignored_keys_and_blocked_presses_do_not_create_notices() {
    let mut p = Play::new(start(Role::Knight));
    let initial = p.screen();
    for (ch, kind) in [
        ('g', Kind::Release),
        ('g', Kind::Repeat),
        ('~', Kind::Press),
    ] {
        assert_eq!(p.send(K::Char(ch), kind), None);
        assert_eq!(p.screen(), initial);
    }
    p.keys("q");
    let menu = p.screen();
    p.wait();
    assert_eq!(p.send(K::Char('g'), Kind::Press), None);
    assert_eq!(p.screen(), menu);
    p.keys("^");
    let closed = p.screen();
    assert_eq!(p.send(K::Char('g'), Kind::Press), None);
    assert_eq!(p.screen(), closed);
    assert_eq!(p.0.revision().turn, 0);
}

#[path = "v04_p4/audit48.rs"]
mod audit48;
#[path = "v04_p4/gp3.rs"]
mod gp3;
#[path = "v04_p4/gp4.rs"]
mod gp4;
