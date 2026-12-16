use aihack_ai_contract::{CommandIntent as C, Direction as D, ItemKind as I, Pos, Role};
use aihack_core::domain::entity::EntityLocation as L;
use aihack_runtime::{
    adapter::{
        floor_items,
        flow::{pickup_decision, Decision},
        SessionAdapter as A,
    },
    GameClient, GameSession,
};

fn knight() -> GameSession {
    let mut g = GameSession::try_new(42).unwrap();
    assert!(g.submit(C::Wait).accepted);
    assert!(
        g.start_equipped(C::StartCampaign { role: Role::Knight }, "")
            .accepted
    );
    g
}
fn next(a: &mut A) {
    let id = a.progress().next.expect("expected next step");
    assert!(a.control(&id).unwrap());
    assert!(a.control(&id).is_err());
}
#[test]
fn manual_equivalence() {
    for (cmd, action, n) in [
        (C::Wait, "Wait", 10),
        (C::Move(D::East), "East", 3),
        (C::Search, "Search", 2),
    ] {
        let mut g = knight();
        let mut a = A::from(g.clone());
        for i in 1..=n {
            if i == 1 {
                assert!(a.control(&format!("count/{n}/{action}")).unwrap())
            } else {
                next(&mut a)
            }
            let expected = g.submit(cmd);
            println!(
                "{action} {i} {:?} {} {:?}",
                g.observation().player_pos,
                a.progress().message,
                expected.snapshot_hash
            );
            assert_eq!(expected, a.last_step().unwrap().outcome);
            assert_eq!(g.observation(), a.observation());
        }
        assert!(a.progress().next.is_none());
    }
}
#[test]
fn cancel_and_redo() {
    let mut a = A::from(knight());
    for bad in ["0", "100", "0001", "9999999999", "+1"] {
        assert!(a.control(&format!("count/{bad}/Wait")).is_err())
    }
    a.control("count/99/Wait").unwrap();
    next(&mut a);
    next(&mut a);
    let token = a.progress().next.unwrap();
    a.interrupt();
    assert!(a.control(&token).is_err());
    assert_eq!(a.revision().turn, 3);
    assert!(a.submit(C::Wait).accepted);
    assert!(a.control("redo").unwrap());
    assert!(!a.control("redo").unwrap());
    assert_eq!(a.revision().turn, 5);
    let mut a = A::from(knight());
    let item = a.observation().inventory[4].item;
    assert!(a.submit(C::Quaff { item }).accepted);
    assert!(!a.control("redo").unwrap());
    assert_eq!(a.revision().turn, 1);
}
fn stone() -> GameSession {
    let mut s = knight().to_save_data();
    s.world
        .entities
        .spawn_item(
            I::Rock,
            L::OnMap {
                level: s.world.current_level,
                pos: Pos { x: 9, y: 4 },
            },
        )
        .unwrap();
    GameSession::from_save_data(s).unwrap()
}
#[test]
fn auto_and_replay() {
    for enabled in [true, false] {
        let g = stone();
        let mut a = A::from(g.clone());
        if enabled {
            a.control("auto").unwrap();
        }
        let mut trace = Vec::new();
        assert!(a.submit(C::Move(D::East)).turn_advanced);
        trace.push(a.last_step().unwrap().clone());
        let o = a.observation();
        let e = floor_items(&o)
            .find(|e| e.kind == aihack_ai_contract::EntityKind::Item(I::Rock))
            .unwrap();
        println!(
            "stone {:?} {} {:?}",
            e,
            a.progress().message,
            o.campaign
                .as_ref()
                .map(|c| (c.carried_weight, c.carrying_capacity))
        );
        assert_eq!(pickup_decision(&o, e), Decision::Allow);
        let mut copy = o.clone();
        let c = copy.campaign.as_mut().unwrap();
        c.carrying_capacity = c.carried_weight + 10;
        assert_eq!(pickup_decision(&copy, e), Decision::Allow);
        copy.campaign.as_mut().unwrap().carrying_capacity -= 1;
        assert_eq!(pickup_decision(&copy, e), Decision::Skip);
        let mut unpaid = e.clone();
        unpaid.unpaid = true;
        assert_eq!(pickup_decision(&o, &unpaid), Decision::Skip);
        let mut pack = o.clone();
        pack.inventory.resize(51, o.inventory[0].clone());
        assert_eq!(pickup_decision(&pack, e), Decision::Allow);
        pack.inventory.push(o.inventory[1].clone());
        assert_eq!(pickup_decision(&pack, e), Decision::Unknown);
        if enabled {
            next(&mut a);
            trace.push(a.last_step().unwrap().clone());
            assert!(a.observation().inventory.iter().any(|i| i.kind == I::Rock));
        }
        assert!(a.progress().next.is_none());
        let mut save = g.to_save_data();
        save.auto_pickup = !enabled;
        let mut replay = GameSession::from_save_data(save).unwrap();
        aihack_headless::run_replay_to_turn(&mut replay, trace.len() as u64, &trace).unwrap();
        assert_eq!(replay.observation(), a.observation());
        assert_eq!(replay.to_save_data().auto_pickup, !enabled);
    }
}
#[test]
fn hidden_bags() {
    let mut seen = vec![];
    for n in [1, 17] {
        let mut g = knight();
        let sword = g.observation().inventory[0].item;
        g.submit(C::Drop { item: sword });
        let mut s = g.to_save_data();
        let loc = L::OnMap {
            level: s.world.current_level,
            pos: g.observation().player_pos,
        };
        let bag = s.world.entities.spawn_item(I::Sack, loc).unwrap();
        let mut parent = bag;
        for kind in [I::Sack, I::Rock] {
            let id = s
                .world
                .entities
                .spawn_item(kind, L::InContainer { container: parent })
                .unwrap();
            assert!(s.world.entities.push_contained_item(parent, id));
            parent = id;
        }
        s.world.entities.set_item_quantity(parent, n);
        if let Some(dir) = std::env::var_os("AIHACK_GP9_AUDIT") {
            assert_eq!(
                serde_json::to_vec(&s).unwrap(),
                std::fs::read(std::path::PathBuf::from(dir).join(format!("qty{n}.json"))).unwrap()
            );
        }
        let mut g = GameSession::from_save_data(s.clone()).unwrap();
        let o = g.observation();
        let e = floor_items(&o).find(|e| e.entity == bag).unwrap();
        assert_eq!(pickup_decision(&o, e), Decision::Unknown);
        assert!(g.submit(C::PickupItem { item: bag }).accepted);
        assert_eq!(g.world().carried_weight(), if n == 1 { 120 } else { 280 });
        assert_eq!(g.submit(C::Move(D::East)).accepted, n == 1);
        assert_eq!(g.to_save_data().rng_state.draws, if n == 1 { 3 } else { 2 });
        s.world.entities.set_item_location(
            bag,
            L::OnMap {
                level: s.world.current_level,
                pos: Pos { x: 9, y: 4 },
            },
        );
        let mut a = A::from(GameSession::from_save_data(s).unwrap());
        a.control("auto").unwrap();
        assert!(a.submit(C::Move(D::East)).accepted);
        assert!(a.progress().next.is_none());
        assert!(a.progress().message.contains("skipped"));
        seen.push((
            a.progress().message,
            serde_json::to_vec(&a.view("same")).unwrap(),
        ));
    }
    assert_eq!(seen[0], seen[1]);
}

#[test]
fn third_turn_danger_and_changed_capacity() {
    let mut s = knight().to_save_data();
    s.world.nutrition = 153;
    let mut a = A::from(GameSession::from_save_data(s).unwrap());
    assert!(a.control("count/10/Wait").unwrap());
    next(&mut a);
    next(&mut a);
    println!(
        "third turn {} {}",
        a.observation().player.hunger,
        a.progress().message
    );
    assert_eq!(a.revision().turn, 3);
    assert!(a.progress().next.is_none());
    let mut s = stone().to_save_data();
    let id = s
        .world
        .entities
        .spawn_item(
            I::Rock,
            L::OnMap {
                level: s.world.current_level,
                pos: Pos { x: 9, y: 4 },
            },
        )
        .unwrap();
    assert!(s.world.entities.set_item_quantity(id, 2));
    let mut a = A::from(GameSession::from_save_data(s).unwrap());
    a.control("auto").unwrap();
    a.control("count/3/East").unwrap();
    next(&mut a);
    assert!(a.progress().next.is_none(), "{}", a.progress().message);
    assert_eq!(a.revision().turn, 2);
    assert_eq!(a.observation().player_pos.x, 9);
    assert_eq!(floor_items(&a.observation()).count(), 1);
}
#[test]
fn classic_input_pause_and_restore() {
    use aihack_tui::tui::{runtime_event_to_candidate, TuiApp, UiRuntimeConfig};
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    fn input(app: &mut TuiApp, keys: &str) {
        for ch in keys.chars() {
            let key = match ch {
                '\n' => KeyCode::Enter,
                '!' => KeyCode::Esc,
                '_' => KeyCode::Backspace,
                _ => KeyCode::Char(ch),
            };
            if let Some(c) = runtime_event_to_candidate(
                Event::Key(KeyEvent::new(key, KeyModifiers::NONE)),
                80,
                24,
                app,
            ) {
                app.handle_candidate_owned(c).unwrap();
            }
        }
    }
    let mut a = TuiApp::new(knight(), UiRuntimeConfig::default());
    for keys in [
        "&1006",
        "&9999\n",
        "&\n",
        "&0\n",
        "&01\n",
        "&99\n!",
        "&1006__\n!",
        "&1006___\n!",
        "&999999999999999999999999999999999999\n",
    ] {
        let mut edit = TuiApp::new(knight(), UiRuntimeConfig::default());
        let before = edit.observation();
        input(&mut edit, keys);
        assert_eq!(edit.revision().turn, 0, "{keys:?}");
        assert_eq!(edit.observation(), before);
        assert!(!edit.advance_pending());
    }
    let mut fixed = TuiApp::new(knight(), UiRuntimeConfig::default());
    input(&mut fixed, "&1006___\n6");
    assert_eq!(fixed.observation().player_pos.x, 9);
    assert!(!fixed.advance_pending());
    input(&mut fixed, "&9999!6");
    assert_eq!(fixed.observation().player_pos.x, 10);
    input(&mut fixed, "&99\n.");
    assert!(fixed.advance_pending());
    input(&mut fixed, "!");
    assert!(!fixed.advance_pending());
    input(&mut a, "&3\n6");
    assert!(a.advance_pending());
    assert!(a.advance_pending());
    assert!(!a.advance_pending());
    assert_eq!(a.observation().player_pos.x, 11);
    input(&mut a, "&10\n.");
    a.advance_pending();
    a.advance_pending();
    input(&mut a, "!");
    assert!(!a.advance_pending());
    assert_eq!(a.revision().turn, 6);
    input(&mut a, "&10\n.");
    runtime_event_to_candidate(Event::FocusLost, 80, 24, &mut a);
    assert!(!a.advance_pending());
    assert_eq!(a.revision().turn, 7);
    input(&mut a, ".^");
    assert_eq!(a.revision().turn, 9);
    let mut a = TuiApp::new(stone(), UiRuntimeConfig::default());
    input(&mut a, "@6S");
    assert!(!a.advance_pending());
    a.quick_load().unwrap();
    assert!(!a.advance_pending());
    assert_eq!(a.revision().turn, 1);
    input(&mut a, "46");
    assert!(a.advance_pending());
    assert_eq!(a.revision().turn, 4);
}

#[test]
fn redo_follows_the_same_stack_once_after_relettering() {
    use aihack_core::action::ItemTask;
    let mut s = knight().to_save_data();
    let item = s.world.inventory.entries[4].item;
    assert!(s.world.entities.set_item_quantity(item, 2));
    let mut a = A::from(GameSession::from_save_data(s).unwrap());
    assert!(a.submit(C::Quaff { item }).accepted);
    let other = a.observation().inventory[3].item;
    assert!(
        a.submit(C::Manage {
            task: ItemTask::Letter('Z'),
            item,
            amount: 1
        })
        .accepted
    );
    assert!(
        a.submit(C::Manage {
            task: ItemTask::Letter('e'),
            item: other,
            amount: 1
        })
        .accepted
    );
    assert!(a.control("redo").unwrap());
    assert_eq!(a.last_step().unwrap().command, C::Quaff { item });
    assert!(!a.observation().inventory.iter().any(|i| i.item == item));
    assert!(a.observation().inventory.iter().any(|i| i.item == other));
    assert!(!a.control("redo").unwrap());
}

#[test]
fn count_directory_and_auto_use_separate_commits() {
    use aihack_runtime::adapter::field::Pick;
    let mut a = A::from(stone());
    a.control("auto").unwrap();
    let book = a.directory("play");
    let rows = &book.pages.iter().find(|p| p.name == "Move").unwrap().rows;
    let row = rows.iter().find(|r| r.label.ends_with(" East")).unwrap();
    let pick = Pick {
        token: row.token.clone().unwrap(),
        amount: 1,
        letter: None,
    };
    assert_eq!(a.execute_directory("play", &[pick]).unwrap().turns, 1);
    assert_eq!(a.last_step().unwrap().command, C::Move(D::East));
    next(&mut a);
    assert_eq!(a.revision().turn, 2);
    assert!(a.progress().next.is_none());
    let mut a = A::from(stone());
    a.control("auto").unwrap();
    a.control("count/3/East").unwrap();
    next(&mut a);
    next(&mut a);
    next(&mut a);
    assert_eq!(a.revision().turn, 4);
    assert_eq!(a.observation().player_pos.x, 11);
    assert!(a.progress().next.is_none());
}

#[test]
fn public_merge_and_help_boundaries() {
    use aihack_ai_contract::BucStatus;
    let mut a = A::from(stone());
    let read = |a: &A| {
        let book = a.directory("gp9");
        let unavailable = &book
            .pages
            .iter()
            .find(|p| p.name == "Unavailable")
            .unwrap()
            .rows;
        for name in ["Count", "Redo", "Autopickup"] {
            assert!(!unavailable
                .iter()
                .any(|r| r.label.starts_with(&format!("{} ·", name.to_lowercase()))));
            assert!(book
                .pages
                .iter()
                .any(|p| p.name == name && !p.rows.is_empty()));
        }
        book.pages
            .iter()
            .find(|p| p.name == "Autopickup")
            .unwrap()
            .rows[0]
            .label
            .clone()
    };
    assert!(read(&a).starts_with("OFF"));
    a.control("auto").unwrap();
    assert!(read(&a).starts_with("ON"));
    a.submit(C::Move(D::East));
    let mut o = a.observation();
    let mut e = floor_items(&o).next().unwrap().clone();
    // 공개 입력만 조립한 판정 시험. 실제 52개를 획득했다는 증거가 아니다.
    o.inventory.resize(52, o.inventory[0].clone());
    let f = e.facts.as_mut().unwrap();
    f.buc = Some(BucStatus::Uncursed);
    f.bonus = Some(0);
    let item = &mut o.inventory[51];
    item.kind = I::Rock;
    item.appearance = None;
    item.facts = Some(f.clone());
    assert_eq!(pickup_decision(&o, &e), Decision::Allow);
    o.inventory[51].facts.as_mut().unwrap().buc = None;
    assert_eq!(pickup_decision(&o, &e), Decision::Unknown);
    e.appearance = Some("unknown".into());
    o.inventory.pop();
    assert_eq!(pickup_decision(&o, &e), Decision::Unknown);
}
