use aihack_ai_contract::{CommandIntent as C, Role};
use aihack_runtime::{GameClient, GameSession};

fn creation() -> GameSession {
    let mut game = GameSession::try_new(42).unwrap();
    assert!(game.submit(C::Wait).accepted);
    game
}

#[test]
fn display_name_survives_restore_without_changing_rules() {
    let mut game = creation();
    assert!(
        game.submit(C::StartCampaign { role: Role::Knight })
            .accepted
    );
    let mut file = serde_json::to_value(game.to_save_data()).unwrap();
    file["hero_name"] = "별빛".into();
    let back = GameSession::from_save_data(serde_json::from_value(file.clone()).unwrap()).unwrap();
    assert_eq!(game.observation(), back.observation());
    assert_eq!(game.revision(), back.revision());
    assert_eq!(
        serde_json::to_value(back.to_save_data()).unwrap()["hero_name"],
        "별빛"
    );
}
#[test]
fn invalid_name_is_not_silently_lost() {
    let mut game = creation();
    assert!(
        game.submit(C::StartCampaign { role: Role::Knight })
            .accepted
    );
    let mut file = serde_json::to_value(game.to_save_data()).unwrap();
    file["hero_name"] = "bad\nname".into();
    assert!(GameSession::from_save_data(serde_json::from_value(file).unwrap()).is_err());
}

use aihack_ai_contract::{Alignment, Direction, Race};
use aihack_runtime::creation::{normalize_name, starting_load};

#[test]
fn all_builds_keep_inventory_and_start_ready() {
    let mut count = 0;
    for role in Role::ALL {
        for race in Race::ALL {
            for alignment in Alignment::ALL {
                let mut g = creation();
                let cmd = C::StartCampaignWithBuild {
                    role,
                    race,
                    alignment,
                };
                let before = g.revision();
                let mut manual = g.clone();
                let result = g.start_equipped(cmd, "  별빛   42  ");
                if !role.is_valid_combo(race, alignment) {
                    assert!(!result.accepted);
                    assert_eq!(before, g.revision());
                    assert_eq!(g.hero_name(), None);
                    continue;
                }
                count += 1;
                assert!(result.accepted && !result.turn_advanced);
                assert_eq!(result.snapshot_hash, g.revision().snapshot_hash);
                assert_eq!(g.hero_name(), Some("별빛 42"));
                assert!(manual.submit(cmd).accepted);
                let obs = g.observation();
                let plain = manual.observation();
                let equipped: String = obs
                    .inventory
                    .iter()
                    .filter(|i| i.equipped_slot.is_some())
                    .map(|i| i.letter.0)
                    .collect();
                assert_eq!(
                    equipped,
                    match role {
                        Role::Knight => "abc",
                        Role::Rogue => "bc",
                        Role::Archeologist => "be",
                        Role::Valkyrie | Role::Scout | Role::Samurai => "ac",
                        Role::Mage | Role::Ranger => "ad",
                        _ => "ab",
                    },
                    "{role:?}"
                );
                assert_eq!(g.turn(), 0);
                assert_eq!(g.to_save_data().rng_state, manual.to_save_data().rng_state);
                assert_eq!(
                    aihack_runtime::creation::starting_ac(role),
                    Some(obs.player.ac)
                );
                assert_eq!(
                    obs.player.ac,
                    if matches!(role, Role::Knight | Role::Monk) {
                        8
                    } else {
                        9
                    }
                );
                assert_eq!(obs.campaign, plain.campaign);
                assert_eq!(obs.player.hunger, 900);
                assert_eq!(
                    starting_load(role, race),
                    Some((g.world().carried_weight(), g.world().carrying_capacity()))
                );
                assert_eq!(
                    g.world().inventory.entries,
                    manual.world().inventory.entries
                );
                assert_eq!(g.world().carried_weight(), manual.world().carried_weight());
                assert_eq!(g.event_log(), manual.event_log());
                assert!(plain.inventory.iter().all(|i| i.equipped_slot.is_none()));
                let back = GameSession::from_save_data(g.to_save_data()).unwrap();
                assert_eq!(back.observation(), obs);
                assert_eq!(back.hero_name(), Some("별빛 42"));
                assert!(g.submit(C::Move(Direction::East)).turn_advanced);
            }
        }
    }
    assert_eq!(count, 61);
}

#[test]
fn name_limits_and_isolation() {
    for bad in [
        "-",
        "bad/name",
        "bad\nname",
        "a\u{202e}x",
        "\u{301}",
        "1234567890123",
        "\u{001b}",
        "a\u{200d}b",
    ] {
        assert!(normalize_name(bad).is_err(), "{bad:?}");
    }
    assert_eq!(normalize_name("   "), Ok(None));
    assert!(normalize_name(&"별".repeat(12)).is_ok());
    let mut one = creation();
    let mut two = one.clone();
    let cmd = C::StartCampaign { role: Role::Knight };
    assert!(!one.start_equipped(cmd, "/").accepted);
    assert_eq!(one.revision(), two.revision());
    assert!(one.start_equipped(cmd, "별빛").accepted);
    assert!(two.start_equipped(cmd, "").accepted);
    assert_eq!(one.observation(), two.observation());
    assert_eq!(one.revision(), two.revision());
    let id = one.observation().inventory[0].item;
    for intent in [C::Wield { item: id }, C::Move(Direction::East), C::Wait] {
        let outcome = one.submit(intent);
        assert_eq!(outcome, two.submit(intent));
        assert!(outcome.accepted);
        assert_eq!(one.revision(), two.revision());
    }
    assert_eq!(one.turn(), 2);
    assert!(!serde_json::to_string(&one.observation())
        .unwrap()
        .contains("별빛"));
    assert!(!serde_json::to_string(&two.to_save_data())
        .unwrap()
        .contains("hero_name"));
}

#[test]
fn classic_edit_cancel_confirm_save_and_history() {
    use aihack_tui::tui::{render_frame, runtime_event_to_candidate, TuiApp, UiRuntimeConfig};
    use crossterm::event::{Event, KeyCode as K, KeyEvent, KeyModifiers};
    use ratatui::{backend::TestBackend, Terminal};
    let mut app = TuiApp::new(creation(), UiRuntimeConfig::default());
    let press = |app: &mut TuiApp, k| {
        let key = Event::Key(KeyEvent::new(k, KeyModifiers::NONE));
        if let Some(c) = runtime_event_to_candidate(key, 60, 24, app) {
            app.handle_candidate_owned(c).unwrap();
        }
    };
    let render = |app: &mut TuiApp| {
        let mut terminal = Terminal::new(TestBackend::new(60, 24)).unwrap();
        terminal.draw(|f| render_frame(f, app)).unwrap();
        terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect::<String>()
    };
    let before = app.revision();
    for k in [
        K::F(2),
        K::Char('r'),
        K::Char('a'),
        K::Char('1'),
        K::Tab,
        K::Esc,
        K::F(2),
        K::Char('별'),
        K::Char('빛'),
        K::Enter,
    ] {
        press(&mut app, k)
    }
    assert_eq!(before, app.revision());
    let screen = render(&mut app);
    assert!(
        screen.contains("120/140") && screen.contains("별 빛"),
        "{screen}"
    );
    std::thread::sleep(std::time::Duration::from_millis(650));
    app.release_transition_gesture_on_idle();
    app.release_transition_gesture_on_idle();
    press(&mut app, K::Enter);
    assert_eq!(app.observation().player.ac, 8);
    app.quick_save().unwrap();
    app.quick_load().unwrap();
    assert!(render(&mut app).contains("별 빛"));
    press(&mut app, K::Char('M'));
    let history = render(&mut app);
    assert!(
        history.contains("별 빛") && history.contains("Knight"),
        "{history}"
    );
}

#[test]
fn equipped_pickup_boundary_and_deliberate_unequip_restore() {
    use aihack_ai_contract::ItemKind;
    use aihack_core::domain::{entity::EntityLocation, item::EquipmentSlot};
    for (role, blocked) in [(Role::Knight, false), (Role::Barbarian, true)] {
        let mut g = creation();
        assert!(g.start_equipped(C::StartCampaign { role }, "별빛").accepted);
        let mut f = g.to_save_data();
        f.world
            .entities
            .spawn_item(
                ItemKind::FoodRation,
                EntityLocation::OnMap {
                    level: f.world.current_level,
                    pos: g.observation().player_pos,
                },
            )
            .unwrap();
        let mut g = GameSession::from_save_data(f).unwrap();
        assert!(g.submit(C::Pickup).turn_advanced);
        let before = g.revision();
        let east = C::Move(Direction::East);
        assert_eq!(g.submit(east).accepted, !blocked);
        if blocked {
            assert_eq!(g.revision(), before);
            let food = g
                .observation()
                .inventory
                .iter()
                .find(|i| i.kind == ItemKind::FoodRation)
                .unwrap()
                .item;
            assert!(g.submit(C::Drop { item: food }).turn_advanced);
            assert!(g.submit(east).turn_advanced);
        }
        assert!(
            g.submit(C::TakeOff {
                slot: EquipmentSlot::Body
            })
            .turn_advanced
        );
        let back = GameSession::from_save_data(g.to_save_data()).unwrap();
        assert_eq!(back.hero_name(), Some("별빛"));
        assert!(back
            .world()
            .inventory
            .equipped_in(EquipmentSlot::Body)
            .is_none());
        assert_eq!(back.revision(), g.revision());
    }
}

#[test]
fn audit71_selectors_rejected_on_start_and_load() {
    let cmd = C::StartCampaign { role: Role::Knight };
    let mut g = creation();
    assert_eq!(
        normalize_name("별 e\u{301} q\u{301}").unwrap().unwrap(),
        "별 é q\u{301}"
    );
    let mut valid = g.clone();
    assert!(valid.start_equipped(cmd, "별 é q\u{301}").accepted);
    for ch in [
        '\u{180b}',
        '\u{180c}',
        '\u{180d}',
        '\u{180f}',
        '\u{fe00}',
        '\u{fe0f}',
        '\u{e0100}',
        '\u{e01ef}',
    ] {
        let name = format!("A{ch}B");
        let before = g.to_save_data();
        let mut f = valid.to_save_data();
        f.hero_name = Some(name.clone());
        let restored = GameSession::from_save_data(f).is_ok();
        let started = g.start_equipped(cmd, &name).accepted;
        assert!(
            !restored && !started,
            "U+{:04X} restored={restored} started={started}",
            ch as u32
        );
        assert_eq!(before, g.to_save_data());
    }
}
