use super::*;
use aihack_ai_contract::{BucStatus as B, LevelId, Pos, TileKind};

fn fixture(name: &str) -> GameSession {
    if let Some(dir) = std::env::var_os("AIHACK_A73_DIR") {
        let path = std::path::PathBuf::from(dir).join(format!("{name}.json"));
        let data = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        return GameSession::from_save_data(data).unwrap();
    }
    let mut s = start().to_save_data();
    match name {
        "knight" => {}
        "bags" => {
            let container = floor(&mut s, I::Sack, 1);
            for status in [B::Cursed, B::Blessed] {
                let id = add(&mut s, I::Rock, 1, L::InContainer { container });
                s.world.entities.set_item_buc(id, status);
                s.world.entities.set_item_buc_known(id, true);
            }
        }
        "unpaid" | "split" => {
            let level = LevelId::new(aihack_ai_contract::BranchId::Mines, 1);
            let pos = s
                .world
                .entities
                .entities()
                .iter()
                .find_map(|e| {
                    let (k, _, location, ..) = e.item()?;
                    let (at, pos) = location.map_position()?;
                    (level == at && k == I::ScrollEnchantArmor && e.item_unpaid() == Some(true))
                        .then_some(pos)
                })
                .unwrap();
            s.world.current_level = level;
            s.world
                .entities
                .set_actor_location(s.world.player_id, level, pos);
            s.world.gold = 500;
            let item = add(
                &mut s,
                I::FoodRation,
                if name == "split" { 2 } else { 1 },
                L::OnMap { level, pos },
            );
            s.world.entities.set_item_unpaid(item, true);
            s.world.entities.set_item_unpaid_level(item, Some(level));
            let mut g = GameSession::from_save_data(s).unwrap();
            assert!(g.submit(C::PickupItem { item }).accepted);
            return g;
        }
        _ => unreachable!(),
    }
    GameSession::from_save_data(s).unwrap()
}
fn rows<'a>(book: &'a Book, name: &str) -> &'a [aihack_runtime::adapter::field::Row] {
    &book.pages.iter().find(|p| p.name == name).unwrap().rows
}
fn at_altar(mut s: SaveDataV1) -> GameSession {
    let level = LevelId::main(3);
    let map = s.world.levels.map(level).unwrap();
    let pos = (0..map.height)
        .flat_map(|y| (0..map.width).map(move |x| Pos { x, y }))
        .find(|p| map.tile(*p) == Ok(TileKind::Altar))
        .unwrap();
    s.world.current_level = level;
    s.world
        .entities
        .set_actor_location(s.world.player_id, level, pos);
    GameSession::from_save_data(s).unwrap()
}
fn keys(app: &mut TuiApp, s: &str) {
    for ch in s.chars() {
        let code = match ch {
            '\n' => K::Enter,
            '^' => K::Esc,
            _ => K::Char(ch),
        };
        if let Some(c) =
            runtime_event_to_candidate(Event::Key(KeyEvent::new(code, M::NONE)), 60, 24, app)
        {
            app.handle_candidate_owned(c).unwrap();
        }
    }
}
#[test]
fn cursed_select_all_never_drops_uncursed_gear() {
    let g = fixture("knight");
    let before = g.revision();
    let mut app = TuiApp::new(g.clone(), UiRuntimeConfig::default());
    keys(&mut app, "#drop\ncursed*!");
    assert_eq!(app.revision(), before);
    assert_eq!(app.observation().inventory, g.observation().inventory);
}
#[test]
fn take_and_tip_distinguish_identical_children() {
    let g = fixture("bags");
    let book = g.directory("test", 0);
    for name in ["Take", "Tip"] {
        let lines = rows(&book, name);
        assert_eq!(lines.len(), 2);
        assert_ne!(lines[0].label, lines[1].label, "{name}");
        for (i, status) in ["Cursed", "Blessed"].iter().enumerate() {
            assert!(lines[i].label.contains(status));
            assert!(lines[i].label.contains("floor #1"));
        }
    }
}
fn check_prepaid(name: &str) {
    let mut g = fixture("unpaid");
    if name == "Offer" {
        g = at_altar(g.to_save_data())
    }
    let obs = g.observation();
    let i = obs
        .inventory
        .iter()
        .find(|i| i.kind == I::FoodRation && i.unpaid)
        .unwrap();
    let item = i.item;
    let cmd = if name == "Eat" {
        C::Eat { item }
    } else {
        C::Offer { item }
    };
    assert!(obs.legal_actions.contains(&cmd));
    let mut control = g.clone();
    assert!(control.submit(cmd).turn_advanced);
    assert_eq!(control.world().shop_debt, g.world().shop_debt);
    let book = g.directory("s", 0);
    let labels = rows(&book, name)
        .iter()
        .map(|r| r.label.as_str())
        .collect::<Vec<_>>();
    assert!(labels.iter().any(|l| l.contains(" d ")));
    assert!(
        !labels
            .iter()
            .any(|l| l.contains(&format!(" {} ", i.letter.0))),
        "{name} {labels:?}"
    );
}
#[test]
fn prepaid_pack_eat_only() {
    check_prepaid("Eat")
}
#[test]
fn prepaid_pack_offer_only() {
    check_prepaid("Offer")
}

#[test]
fn mixed_status_search_limits_bulk_and_keeps_equipment() {
    let mut s = fixture("knight").to_save_data();
    let ids: Vec<_> = s.world.inventory.entries.iter().map(|e| e.item).collect();
    for (i, status) in [(2, B::Cursed), (3, B::Cursed), (4, B::Blessed)] {
        s.world.entities.set_item_buc(ids[i], status);
        s.world.entities.set_item_buc_known(ids[i], i != 2);
    }
    let g = GameSession::from_save_data(s).unwrap();
    for (query, removed) in [
        ("CuRsEd food", vec![3]),
        ("uncursed", vec![0, 1]),
        ("blessed pot", vec![4]),
        ("BUC?", vec![2]),
        ("uncursed cursed", vec![]),
    ] {
        let mut app = TuiApp::new(g.clone(), UiRuntimeConfig::default());
        keys(&mut app, &format!("#drop\n~{query}*@*!"));
        let after = app.observation();
        // 미감정 방패를 선택해도 실제 저주에 의한 해제 거절은 유지한다.
        let committed: Vec<_> = removed.into_iter().filter(|&idx| idx != 2).collect();
        assert_eq!(after.turn, committed.len() as u64, "{query}");
        for (i, entry) in g.observation().inventory.iter().enumerate() {
            let now = after.inventory.iter().find(|x| x.item == entry.item);
            if committed.contains(&i) {
                assert!(now.is_none())
            } else {
                assert_eq!(now, Some(entry), "{query}")
            }
        }
    }
}
#[test]
fn container_subject_is_separate_from_its_owner_and_hidden_facts() {
    let mut s = start().to_save_data();
    let bag = floor(&mut s, I::Sack, 1);
    s.world.entities.set_item_buc(bag, B::Blessed);
    s.world.entities.set_item_buc_known(bag, true);
    let loc = L::InContainer { container: bag };
    let rock = add(&mut s, I::Rock, 3, loc);
    let wand = add(&mut s, I::WandMagicMissile, 1, loc);
    let owner = s.world.player_id;
    let dagger = add(&mut s, I::Dagger, 1, L::Inventory { owner });
    let e = &mut s.world.entities;
    for id in [rock, dagger] {
        e.set_item_buc(id, B::Cursed);
        e.set_item_buc_known(id, true);
        e.set_item_enchant_known(id, true);
        e.set_item_enchantment(id, 2);
        e.set_item_erosion(id, 1);
    }
    e.set_item_enchant_known(wand, true);
    e.set_item_charges(wand, Some(2));
    let g = GameSession::from_save_data(s.clone()).unwrap();
    let book = g.directory("s", 0);
    for topic in ["Take", "Tip", "Put"] {
        let labels = rows(&book, topic);
        let r = labels
            .iter()
            .find(|r| {
                r.label
                    .contains(if topic == "Put" { "dagger" } else { "rock" })
            })
            .unwrap();
        assert_eq!(r.buc, Some("Cursed"));
        for text in ["Cursed", "+2", "erosion 1", "Blessed", "floor #1"] {
            assert!(r.label.contains(text), "{topic} {}", r.label)
        }
        if topic != "Put" {
            assert!(r.label.contains("x3"));
            assert!(labels.iter().any(|r| r.label.contains("uses 2")));
        }
        let mut app = TuiApp::new(g.clone(), UiRuntimeConfig::default());
        keys(&mut app, &format!("#{topic}\nblessed*!"));
        assert_eq!(app.revision(), g.revision());
    }
    for id in [rock, dagger, wand] {
        s.world.entities.set_item_buc_known(id, false);
        s.world.entities.set_item_enchant_known(id, false);
    }
    let masked = |data| {
        serde_json::to_vec(&GameSession::from_save_data(data).unwrap().directory("s", 0)).unwrap()
    };
    let original = masked(s.clone());
    for id in [rock, dagger] {
        s.world.entities.set_item_buc(id, B::Blessed);
        s.world.entities.set_item_enchantment(id, -1);
    }
    s.world.entities.set_item_charges(wand, Some(1));
    assert!(original == masked(s));
}
#[test]
fn only_paid_portion_is_available_and_debt_stays_at_origin() {
    let mut g = fixture("split");
    let obs = g.observation();
    let i = obs
        .inventory
        .iter()
        .find(|i| i.kind == I::FoodRation && i.unpaid)
        .unwrap();
    let item = i.item;
    let origin = g.world().current_level();
    let debt = g.world().shop_debt;
    let gold = g.world().gold;
    let price = i.facts.as_ref().unwrap().bill.as_ref().unwrap().unit_price;
    assert_eq!(price, 45);
    let dir = g.directory("s", 0);
    let pay = rows(&dir, "Settle")
        .iter()
        .find(|r| r.label.contains("food ration"))
        .unwrap();
    let pick = Pick {
        token: pay.token.clone().unwrap(),
        amount: 1,
        letter: None,
    };
    assert_eq!(g.execute_directory("s", 0, &[pick]).unwrap().done, 1);
    let paid = g.observation().inventory.last().unwrap().clone();
    assert!(!paid.unpaid);
    assert_eq!(paid.quantity, 1);
    for (page, mut actor) in [("Eat", restored(&g)), ("Offer", at_altar(g.to_save_data()))] {
        let dir = actor.directory("s", 1);
        let labels = rows(&dir, page);
        assert!(!labels
            .iter()
            .any(|r| r.label.contains(&format!(" {} ", i.letter.0))));
        let target = labels
            .iter()
            .find(|r| r.label.contains(&format!(" {} ", paid.letter.0)))
            .unwrap();
        let turn = actor.turn();
        let pick = Pick {
            token: target.token.clone().unwrap(),
            amount: 1,
            letter: None,
        };
        assert_eq!(actor.execute_directory("s", 1, &[pick]).unwrap().turns, 1);
        let after = restored(&actor);
        assert_eq!(after.turn(), turn + 1);
        assert_eq!(
            (after.world().gold, after.world().shop_debt),
            (gold - price, debt - price)
        );
        assert!(after.world().shop_debts.contains(&(origin, debt - price)));
        assert!(!after.world().inventory.contains(paid.item));
        let remaining = after.world().entities.get(item).unwrap();
        assert_eq!(remaining.item_quantity(), Some(1));
        assert_eq!(remaining.item_unpaid(), Some(true));
        assert_eq!(remaining.item_unpaid_level(), Some(origin));
    }
}

#[test]
fn unpaid_floor_stays_ineligible_and_a_paid_handle_cannot_be_reused() {
    let mut data = at_altar(start().to_save_data()).to_save_data();
    let level = data.world.current_level;
    let pos = data
        .world
        .entities
        .get(data.world.player_id)
        .unwrap()
        .actor()
        .unwrap()
        .3;
    let item = add(&mut data, I::FoodRation, 1, L::OnMap { level, pos });
    let paid = GameSession::from_save_data(data.clone())
        .unwrap()
        .directory("same", 0);
    data.world.entities.set_item_unpaid(item, true);
    data.world.entities.set_item_unpaid_level(
        item,
        Some(LevelId::new(aihack_ai_contract::BranchId::Mines, 1)),
    );
    let mut g = GameSession::from_save_data(data).unwrap();
    let before = g.to_save_data();
    for (name, task) in [("Eat", T::EatHere), ("Offer", T::OfferHere)] {
        let token = rows(&paid, name)
            .iter()
            .find(|r| r.label.contains("Floor"))
            .unwrap()
            .token
            .clone()
            .unwrap();
        let live = g.directory("same", 0);
        assert!(!rows(&live, name).iter().any(|r| r.label.contains("Floor")));
        assert!(g
            .execute_directory(
                "same",
                0,
                &[Pick {
                    token,
                    amount: 1,
                    letter: None
                }]
            )
            .is_err());
        assert!(
            !g.submit(C::Manage {
                task,
                item,
                amount: 1
            })
            .accepted
        );
        assert!(g.to_save_data() == before);
    }
}
