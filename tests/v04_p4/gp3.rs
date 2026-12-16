use super::*;

fn scenario() -> GameSession {
    let mut s = start(Role::Mage).to_save_data();
    for kind in [
        I::ScrollIdentify,
        I::PotionCure,
        I::WandFire,
        I::PotionWater,
        I::OilLamp,
        I::SkeletonKey,
        I::Chest,
        I::WandWishing,
    ] {
        give(&mut s, kind);
    }
    for kind in [I::ScrollIdentify, I::WandWishing] {
        if !s.world.identified_items.contains(&kind) {
            s.world.identified_items.push(kind);
        }
    }
    s.world.learned_spells = vec![LearnedSpell {
        spell: SpellKind::ForceBolt,
        learned_at_turn: 0,
    }];
    s.world.entities.set_actor_location(
        s.world.player_id,
        s.world.current_level,
        Pos { x: 13, y: 5 },
    );
    loaded(s)
}

#[test]
fn gp3_item_and_direct() {
    let g = scenario();
    let capture = std::env::var_os("AIHACK_GP3_CAPTURE").map(std::path::PathBuf::from);
    if let Some(dir) = &capture {
        std::fs::create_dir(dir).unwrap();
        std::fs::write(
            dir.join("gp3.json"),
            serde_json::to_vec(&g.to_save_data()).unwrap(),
        )
        .unwrap();
    }
    for (keys, expected) in [
        ("rik", "Identify"),
        ("vjl", "Dip"),
        ("zp1", "Wish"),
        ("Z1l", "Cast"),
        ("anl", "Apply"),
        ("Eae", "Engrave"),
        ("tab", "Throw"),
        ("zb1", "Zap"),
    ] {
        let after = check(g.clone(), "GP3", keys, expected);
        let mut direct = Play::new(g.clone());
        let intent = direct.keys(keys);
        if let Some(path) = &capture {
            capture_save(direct, path, expected, &after);
        }
        let mut catalog = Play::new(g.clone());
        catalog.click("[?] All");
        let mut chars = keys.chars();
        let verb = chars.next().unwrap();
        let label = format!("[{verb}] {expected}");
        let label = match expected {
            "Identify" => "[r] Read",
            "Wish" => "[z] Zap",
            _ => &label,
        };
        for _ in 0..4 {
            if catalog.screen().contains(label) {
                break;
            }
            catalog.click("[>] Next");
        }
        catalog.click(label);
        catalog.click(&format!("[{}]", chars.next().unwrap()));
        assert_eq!(catalog.0.revision(), g.revision());
        let final_key = if expected == "Zap" {
            "b"
        } else {
            chars.as_str()
        };
        assert_eq!(catalog.click(&format!("[{final_key}]")), intent);
        assert_eq!(catalog.0.observation(), after.observation());
        if expected != "Cast" {
            let source = keys.chars().nth(1).unwrap();
            let mut row = Play::new(g.clone());
            row.keys(if source > 'j' { "i>" } else { "i" });
            row.keys(&format!("{source}{verb}"));
            assert_eq!(row.0.revision().turn, 0);
            assert_eq!(row.keys(chars.as_str()), intent);
            assert_eq!(row.0.observation(), after.observation());
        }
    }
    let knight = start(Role::Knight);
    let worn = check(knight, "GP3", "eb", "Wear");
    let after = check(worn.clone(), "GP3", "x1", "TakeOff");
    let mut row = Play::new(worn.clone());
    row.keys("ib");
    assert_eq!(row.0.revision().turn, 1);
    assert!(matches!(
        row.click("[x] Take off"),
        U::Command(C::TakeOff { .. })
    ));
    assert_eq!(row.0.observation(), after.observation());
    if let Some(path) = &capture {
        capture_save(row, path, "TakeOff", &after);
    }
}

fn capture_save(mut play: Play, path: &std::path::Path, name: &str, expected: &GameSession) {
    let slot = path.join(name);
    std::fs::create_dir(&slot).unwrap();
    play.0 = play.0.with_save_directory(&slot).unwrap();
    assert_eq!(play.keys("S"), U::Save);
    let bytes = std::fs::read(slot.join("quick-save.json")).unwrap();
    assert!(
        bytes == serde_json::to_vec_pretty(&expected.to_save_data()).unwrap(),
        "{name}"
    );
    std::fs::write(path.join(format!("{name}.json")), bytes).unwrap();
}

#[test]
fn gp3_player_click_and_apply_here() {
    let g = scenario();
    let mut play = Play::new(g.clone());
    play.keys("an");
    let before = play.0.revision();
    assert_eq!(play.send(K::Char('5'), Kind::Press), None);
    assert_eq!(play.0.revision(), before);
    assert!(matches!(
        play.keys("."),
        U::Command(C::Apply {
            direction: None,
            ..
        })
    ));
    let mut p = Play::new(g.clone());
    assert!(matches!(p.click("@"), U::Command(C::Wait)));
    let mut expected = g;
    assert!(expected.submit(C::Wait).accepted);
    assert_eq!(p.0.revision(), expected.revision());
}

#[test]
fn gp3_cancel_and_return() {
    let g = scenario();
    for keys in ["ri", "vj", "zp", "Z1", "an", "Ea", "ta", "zb"] {
        let mut play = Play::new(g.clone());
        play.keys(keys);
        play.keys("^");
        assert_eq!(play.0.revision(), g.revision());
        assert_eq!(play.0.observation(), g.observation());
        assert_eq!(play.keys("."), U::Command(C::Wait));
        assert_eq!(play.0.revision().turn, 1);
    }
}

// 호버하지 않은 140×60 옆 패널에서 실제로 렌더링된 행을 누른다.
fn panel_click(play: &mut Play, label: &str) -> Option<U> {
    let mut term = Terminal::new(TestBackend::new(140, 60)).unwrap();
    term.draw(|f| render_frame(f, &mut play.0)).unwrap();
    let b = term.backend().buffer();
    let (column, row) = (0..60)
        .find_map(|y| {
            let line = (0..140).map(|x| b[(x, y)].symbol()).collect::<String>();
            line.find(label)
                .map(|i| (line[..i].chars().count() as u16, y))
        })
        .unwrap_or_else(|| panic!("missing {label}"));
    if label == "n skeleton key" {
        assert_eq!((column, row), (98, 30));
    }
    let event = Event::Mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column,
        row,
        modifiers: KeyModifiers::NONE,
    });
    let candidate = runtime_event_to_candidate(event, 140, 60, &mut play.0)?;
    assert!(!play.0.handle_candidate_owned(candidate).unwrap());
    println!("panel {column},{row} {candidate:?} {:?}", play.0.revision());
    Some(candidate)
}

#[test]
fn gp3_a66_panel_waits_for_an_explicit_target() {
    let game = scenario();
    let item = game
        .observation()
        .inventory
        .iter()
        .find(|i| i.letter.0 == 'n')
        .unwrap()
        .item;
    for choice in ['^', '.', 'l'] {
        let mut p = Play::new(game.clone());
        assert_eq!(
            panel_click(&mut p, "n skeleton key"),
            Some(U::ChooseItem { action: 'a', item })
        );
        assert_eq!(p.0.revision(), game.revision());
        let screen = p.screen();
        assert!(
            screen.contains("Here (chest / lock)") && screen.contains("East"),
            "{screen}"
        );
        assert_eq!(p.send(K::Char('5'), Kind::Press), None);
        assert_eq!(p.0.observation(), game.observation());
        p.keys(&choice.to_string());
        let mut expected = game.clone();
        if choice != '^' {
            assert!(
                expected
                    .submit(C::Apply {
                        item,
                        direction: (choice == 'l').then_some(D::East)
                    })
                    .accepted
            );
        }
        assert_eq!(p.0.revision(), expected.revision());
        assert_eq!(p.0.observation(), expected.observation());
    }
}
#[test]
fn gp3_a66_panel_single_direction_and_unavailable() {
    let mut data = scenario().to_save_data();
    data.world.entities.set_actor_location(
        data.world.player_id,
        data.world.current_level,
        Pos { x: 8, y: 4 },
    );
    let game = loaded(data);
    let mut panel = Play::new(game.clone());
    let mut direct = Play::new(game.clone());
    assert_eq!(
        panel_click(&mut panel, "n skeleton key"),
        Some(direct.keys("an"))
    );
    assert_eq!(panel.0.revision(), direct.0.revision());
    assert_eq!(panel.0.revision().turn, 1);
    let mut scroll = Play::new(game);
    assert!(matches!(
        panel_click(&mut scroll, "i identify scroll"),
        Some(U::ChooseIdentifyTarget(_))
    ));
    assert_eq!(scroll.0.revision().turn, 0);
    let mut data = start(Role::Knight).to_save_data();
    let (key, _) = give(&mut data, I::SkeletonKey);
    let mut unavailable = Play::new(loaded(data.clone()));
    assert_eq!(
        panel_click(&mut unavailable, "f skeleton key"),
        Some(U::Focus(aihack_tui::tui::UiPanel::Inspect))
    );
    assert_eq!(unavailable.0.revision().turn, 0);
    data.world.entities.set_actor_location(
        data.world.player_id,
        data.world.current_level,
        Pos { x: 13, y: 5 },
    );
    let mut direction = Play::new(loaded(data));
    assert_eq!(
        panel_click(&mut direction, "f skeleton key"),
        Some(U::ChooseItem {
            action: 'a',
            item: key
        })
    );
    assert!(!direction.screen().contains("Here (chest / lock)"));
    assert_eq!(direction.0.revision().turn, 0);
}
