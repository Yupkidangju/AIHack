use aihack_ai_contract::{BucStatus as B, CommandIntent as C, Role};
use aihack_runtime::{GameClient, GameSession};
use aihack_tui::tui::{render_frame, runtime_event_to_candidate, TuiApp, UiRuntimeConfig};
use crossterm::event::{Event, KeyCode as K, KeyEvent, KeyModifiers as M};
use ratatui::{backend::TestBackend, Terminal};

fn mix() -> GameSession {
    if let Some(path) = std::env::var_os("AIHACK_GP8_MIX") {
        return GameSession::from_save_data(
            serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap(),
        )
        .unwrap();
    }
    let mut g = GameSession::try_new(42).unwrap();
    assert!(g.submit(C::Wait).accepted);
    assert!(
        g.start_equipped(C::StartCampaign { role: Role::Knight }, "별빛 42")
            .accepted
    );
    let mut s = g.to_save_data();
    for (index, buc) in [(2, B::Cursed), (3, B::Cursed), (4, B::Blessed)] {
        let id = s.world.inventory.entries[index].item;
        s.world.entities.set_item_buc(id, buc);
        s.world.entities.set_item_buc_known(id, index != 2);
    }
    GameSession::from_save_data(s).unwrap()
}
fn type_keys(app: &mut TuiApp, width: u16, keys: &str) {
    for k in keys.chars() {
        let code = match k {
            '\n' => K::Enter,
            '^' => K::Esc,
            '_' => K::Backspace,
            _ => K::Char(k),
        };
        let input =
            runtime_event_to_candidate(Event::Key(KeyEvent::new(code, M::NONE)), width, 24, app);
        assert!(input.is_none(), "{input:?}");
    }
}
fn screen(app: &mut TuiApp, width: u16) -> String {
    let mut term = Terminal::new(TestBackend::new(width, 24)).unwrap();
    term.draw(|frame| render_frame(frame, app)).unwrap();
    term.backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol())
        .collect()
}
#[test]
fn classic_status_search_and_cancel() {
    let g = mix();
    let mut missing = vec![];
    for width in [80, 60] {
        for (page, filter, expected) in [
            ("drop", "blessed", "healing potion"),
            ("quaff", "bLesSed heal", "healing potion"),
            ("wield", "uncursed", "long sword"),
            ("wear", "buc?", "shield"),
            ("throw", "uncursed long", "long sword"),
            ("wait", "buc?", "No matches"),
        ] {
            let mut app = TuiApp::new(g.clone(), UiRuntimeConfig::default());
            type_keys(&mut app, width, &format!("#{page}\n{filter}"));
            let output = screen(&mut app, width);
            println!(
                "{width} {page} filter={filter} match={}",
                output.contains(expected)
            );
            if !output.contains(expected) {
                missing.push((page, width))
            }
            if page == "wait" {
                // 선택이 없으면 !도 필터 문자로 처리된다.
                type_keys(&mut app, width, "\n!_");
                assert_eq!(g.revision(), app.revision());
                assert!(screen(&mut app, width).contains("No matches"));
            }
            type_keys(&mut app, width, &"_".repeat(filter.len()));
            assert!(!screen(&mut app, width).contains("No matches"));
            type_keys(&mut app, width, "^");
            assert_eq!(g.revision(), app.revision());
            assert_eq!(g.observation(), app.observation());
        }
    }
    assert!(missing.is_empty(), "missing: {missing:?}");
}
#[test]
fn classic_filtered_quaff_matches_direct_and_restores() {
    let mut expected = mix();
    let mut app = TuiApp::new(expected.clone(), UiRuntimeConfig::default());
    let item = expected.observation().inventory[4].item;
    type_keys(&mut app, 60, "#quaff\nblessed heal\n!");
    assert!(expected.submit(C::Quaff { item }).turn_advanced);
    assert_eq!(app.revision(), expected.revision());
    assert_eq!(app.observation(), expected.observation());
    app.quick_save().unwrap();
    app.quick_load().unwrap();
    assert_eq!(app.revision(), expected.revision());
    assert_eq!(app.observation(), expected.observation());
}

#[test]
fn public_subjects_are_distinct_from_reagents_directions_and_non_items() {
    use aihack_ai_contract::ItemKind as I;
    use aihack_core::domain::entity::EntityLocation;
    let start = mix();
    let initial = start.directory("public", 0);
    let moves = initial.pages.iter().find(|p| p.name == "Move").unwrap();
    assert!(!moves.rows.is_empty() && moves.rows.iter().all(|r| r.buc.is_none()));
    let mut s = start.to_save_data();
    for (kind, buc) in [
        (I::ScrollIdentify, B::Blessed),
        (I::PotionWater, B::Cursed),
        (I::WandWishing, B::Uncursed),
        (I::OilLamp, B::Blessed),
    ] {
        let item = s
            .world
            .entities
            .spawn_item(
                kind,
                EntityLocation::Inventory {
                    owner: s.world.player_id,
                },
            )
            .unwrap();
        let letter = s
            .world
            .inventory
            .add_existing_with_next_letter(item)
            .unwrap();
        s.world.entities.set_item_letter(item, letter);
        s.world.entities.set_item_buc(item, buc);
        s.world.entities.set_item_buc_known(item, true);
        if !s.world.identified_items.contains(&kind) {
            s.world.identified_items.push(kind)
        }
    }
    let g = GameSession::from_save_data(s.clone()).unwrap();
    let directory = g.directory("public", 0);
    for (page, prefix, buc) in [
        ("Identify", "Identify c ", Some("BUC?")),
        ("Dip", "Dip a long sword in g ", Some("Uncursed")),
        ("Wear", "Wear c ", Some("BUC?")),
        ("TakeOff", "Take off shield", Some("BUC?")),
        ("Read", "Read f ", Some("Blessed")),
        ("Wish", "Wish h", Some("Uncursed")),
        ("Apply", "Apply i ", Some("Blessed")),
        ("Engrave", "Engrave", None),
        ("Throw", "Throw a ", Some("Uncursed")),
        ("Wait", "Wait", None),
    ] {
        let p = directory.pages.iter().find(|p| p.name == page).unwrap();
        let candidates: Vec<_> = p
            .rows
            .iter()
            .filter(|r| {
                r.label.starts_with(prefix) && (page != "Engrave" || r.label.contains("fingers"))
            })
            .collect();
        assert!(
            !candidates.is_empty(),
            "{page} {prefix} {:?}",
            p.rows.iter().map(|r| &r.label).take(10).collect::<Vec<_>>()
        );
        assert!(candidates.iter().all(|r| r.buc == buc), "{page}");
        assert!(!p.bulk);
    }
    let engrave = directory
        .pages
        .iter()
        .find(|p| p.name == "Engrave")
        .unwrap();
    assert!(engrave
        .rows
        .iter()
        .any(|row| row.label.contains("with a ") && row.buc == Some("Uncursed")));
    let shield = s.world.inventory.entries[2].item;
    s.world.entities.set_item_buc(shield, B::Blessed);
    let changed = GameSession::from_save_data(s).unwrap();
    assert!(
        serde_json::to_vec(&directory).unwrap()
            == serde_json::to_vec(&changed.directory("public", 0)).unwrap()
    );
}
