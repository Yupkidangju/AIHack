use super::*;
use aihack_ai_contract::{BucStatus as B, Pos};
use aihack_runtime::adapter::SessionAdapter;

fn sample() -> SaveDataV1 {
    start(Role::Knight).to_save_data()
}
fn floor(s: &mut SaveDataV1, kind: I) -> EntityId {
    s.world
        .entities
        .spawn_item(
            kind,
            EntityLocation::OnMap {
                level: s.world.current_level,
                pos: Pos { x: 8, y: 4 },
            },
        )
        .unwrap()
}
fn child(s: &mut SaveDataV1, container: EntityId, kind: I, qty: u16) -> EntityId {
    let id = s
        .world
        .entities
        .spawn_item(kind, EntityLocation::InContainer { container })
        .unwrap();
    s.world.entities.set_item_quantity(id, qty);
    assert!(s.world.entities.push_contained_item(container, id));
    id
}
fn capture(game: &GameSession, name: &str) {
    if let Some(root) = std::env::var_os("AIHACK_GP4_CAPTURE") {
        let mut file =
            std::fs::File::create_new(std::path::Path::new(&root).join(format!("{name}.json")))
                .unwrap();
        std::io::Write::write_all(
            &mut file,
            &serde_json::to_vec(&game.to_save_data()).unwrap(),
        )
        .unwrap();
    }
}
fn bags() -> (GameSession, EntityId, EntityId) {
    let mut s = sample();
    let first = floor(&mut s, I::Sack);
    let second = floor(&mut s, I::Sack);
    for (bag, status) in [(first, B::Cursed), (second, B::Blessed)] {
        s.world.entities.set_item_buc(bag, status);
        s.world.entities.set_item_buc_known(bag, true);
        child(&mut s, bag, I::Rock, 1);
    }
    let last = child(&mut s, second, I::Rock, 2);
    (loaded(s), second, last)
}
#[test]
fn gp4_floor_containers_keep_their_identity() {
    let (g, bag, last) = bags();
    capture(&g, "bags");
    let mut p = Play::new(g.clone());
    p.keys("C");
    let screen = p.screen();
    println!("{screen}");
    assert!(
        screen.contains("Cursed") && screen.contains("Blessed"),
        "{screen}"
    );
    assert_eq!(
        p.keys("22"),
        U::Command(C::ContainerTake {
            container: bag,
            item: last
        })
    );
    let mut expected = g.clone();
    assert!(
        expected
            .submit(C::ContainerTake {
                container: bag,
                item: last
            })
            .accepted
    );
    let mut h = SessionAdapter::from(g);
    let v = h.view("gp4");
    assert_ne!(v.contents[0].container, v.contents[1].container);
    let id = v.contents[2].take_action_id.as_ref().unwrap();
    assert!(h.choose("gp4", id).unwrap().accepted);
    assert_eq!(p.0.observation(), h.observation());
    assert_eq!(p.0.revision(), h.revision());
    pair(p, &expected, "bags-after");
    assert_eq!(h.observation().inventory.last().unwrap().quantity, 2);
    assert_eq!(h.observation().container_items.len(), 2);
    assert!(h.choose("gp4", id).is_none());
}
#[test]
fn gp4_action_rows_distinguish_equal_name_stacks() {
    let (g, _, _) = bags();
    let v = SessionAdapter::from(g).view("gp4");
    let rows: Vec<_> = v
        .actions
        .iter()
        .filter(|a| a.kind == "ContainerTake")
        .map(|a| &a.label)
        .collect();
    println!("{rows:?}");
    assert_ne!(rows[0], rows[1]);
    assert_ne!(rows[1], rows[2]);
    assert!(rows[2].contains("x2"));
}
#[test]
fn gp4_known_nested_weight_matches_capacity() {
    let mut s = sample();
    let bag = floor(&mut s, I::Sack);
    let inner = give(&mut s, I::Sack).0;
    child(&mut s, inner, I::Rock, 19);
    let mut g = loaded(s);
    let cmd = C::ContainerPut {
        container: bag,
        item: inner,
    };
    let offered = g.observation().legal_actions.contains(&cmd);
    let before = g.to_save_data();
    let result = g.submit(cmd);
    println!("offered={offered} {:?}", result.events);
    assert!(!result.accepted);
    assert_eq!(before, g.to_save_data());
    assert!(!offered);
}
#[test]
fn gp4_long_pile_click_number_and_last_id() {
    let mut s = sample();
    for _ in 0..36 {
        floor(&mut s, I::Rock);
    }
    let last = floor(&mut s, I::Dagger);
    let g = loaded(s);
    capture(&g, "pile");
    let mut adapter = SessionAdapter::from(g.clone());
    let v = adapter.view("gp4");
    let rows: Vec<_> = v.actions.iter().filter(|a| a.kind == "Pickup").collect();
    assert_eq!(rows.len(), 37);
    let id = &rows[36].action_id;
    assert!(adapter.choose("gp4", id).unwrap().accepted);
    assert!(adapter
        .observation()
        .inventory
        .iter()
        .any(|i| i.item == last));
    assert!(adapter.choose("gp4", &rows[0].action_id).is_none());
    for click in [false, true] {
        let mut p = Play::new(g.clone());
        p.keys(",>>>");
        assert_eq!(p.0.revision(), g.revision());
        assert!(p.screen().contains("[7] Pickup dagger"));
        p.keys("^");
        assert_eq!(p.0.observation(), g.observation());
        p.keys(",>>>");
        let u = if click {
            p.click("[7] Pickup")
        } else {
            p.keys("7")
        };
        assert_eq!(u, U::Command(C::PickupItem { item: last }));
        assert_eq!(p.0.observation(), adapter.observation());
        if click {
            let mut expected = g.clone();
            assert!(expected.submit(C::PickupItem { item: last }).accepted);
            pair(p, &expected, "pile-after");
        }
    }
}

#[test]
fn gp4_nested_hidden_contents_cannot_signal_capacity() {
    let mut views = Vec::new();
    for qty in [1, 17] {
        let mut s = sample();
        let bag = floor(&mut s, I::Sack);
        let inner = child(&mut s, bag, I::Sack, 1);
        child(&mut s, inner, I::Rock, qty);
        let sword = s.world.inventory.entries[0].item;
        let mut g = loaded(s);
        let cmd = C::ContainerPut {
            container: bag,
            item: sword,
        };
        let before = g.to_save_data();
        views.push(serde_json::to_value(SessionAdapter::from(g.clone()).view("same")).unwrap());
        println!(
            "nested qty={qty} offered={}",
            g.observation().legal_actions.contains(&cmd)
        );
        let out = g.submit(cmd);
        assert_eq!(out.accepted, qty == 1);
        if !out.accepted {
            assert_eq!(before, g.to_save_data());
        }
    }
    assert!(
        views[0] == views[1],
        "hidden nested weight changed the public view"
    );
}
#[test]
fn gp4_two_unappraised_sacks_have_distinct_public_positions() {
    let mut s = sample();
    for status in [B::Blessed, B::Cursed] {
        let bag = floor(&mut s, I::Sack);
        s.world.entities.set_item_buc(bag, status);
        child(&mut s, bag, I::Rock, 1);
    }
    let v = SessionAdapter::from(loaded(s)).view("test");
    for (index, row) in v.contents.iter().enumerate() {
        assert!(
            row.container.contains(&format!("floor #{}", index + 1)),
            "{}",
            row.container
        );
        assert!(!row.container.contains("Blessed") && !row.container.contains("Cursed"));
    }
}

fn pair(mut play: Play, expected: &GameSession, name: &str) {
    assert_eq!(play.0.revision(), expected.revision());
    assert_eq!(play.0.observation(), expected.observation());
    let bytes = serde_json::to_vec_pretty(&expected.to_save_data()).unwrap();
    let restored = loaded(serde_json::from_slice(&bytes).unwrap());
    assert_eq!(restored.observation(), expected.observation());
    if let Some(path) = std::env::var_os("AIHACK_GP4_CAPTURE") {
        let path = std::path::PathBuf::from(path);
        let slot = path.join(name);
        std::fs::create_dir(&slot).unwrap();
        play.0 = play.0.with_save_directory(&slot).unwrap();
        assert_eq!(play.keys("S"), U::Save);
        let actual = std::fs::read(slot.join("quick-save.json")).unwrap();
        assert!(bytes == actual);
        std::fs::write(path.join(format!("{name}.json")), actual).unwrap();
    }
}
#[test]
fn gp4_empty_then_single_and_public_facts() {
    let empty = loaded(sample());
    let mut p = Play::new(empty.clone());
    assert!(p.send(K::Char(','), Kind::Press).is_none());
    assert_eq!(empty.revision(), p.0.revision());
    let mut s = sample();
    let wand = floor(&mut s, I::WandFire);
    s.world.entities.set_item_charges(wand, Some(0));
    let before = SessionAdapter::from(loaded(s.clone())).view("gp4");
    assert!(!before.underfoot[0].contains("uses"));
    s.world.entities.set_item_enchant_known(wand, true);
    let mut g = loaded(s);
    let mut p = Play::new(g.clone());
    assert!(p.screen().contains("uses 0"));
    assert_eq!(p.keys(","), U::Command(C::Pickup));
    assert!(g.submit(C::Pickup).accepted);
    assert_eq!(
        g.observation()
            .inventory
            .last()
            .unwrap()
            .facts
            .as_ref()
            .unwrap()
            .uses,
        Some(0)
    );
    pair(p, &g, "single");
}

#[test]
fn gp4_full_pack_keeps_hidden_merge_rules_private() {
    for in_bag in [false, true] {
        let mut views = vec![];
        for compatible in [true, false] {
            let mut s = sample();
            while s.world.inventory.entries.len() < 52 {
                give(&mut s, I::GemDiamond);
            }
            let existing = s.world.inventory.entries[3].item;
            let (incoming, cmd) = if in_bag {
                let bag = floor(&mut s, I::Sack);
                let item = child(&mut s, bag, I::FoodRation, 2);
                (
                    item,
                    C::ContainerTake {
                        container: bag,
                        item,
                    },
                )
            } else {
                let item = floor(&mut s, I::FoodRation);
                s.world.entities.set_item_quantity(item, 2);
                (item, C::Pickup)
            };
            if !compatible {
                s.world.entities.set_item_buc(incoming, B::Cursed);
            }
            let mut g = loaded(s);
            let before = g.to_save_data();
            assert!(g.observation().legal_actions.contains(&cmd));
            views.push(serde_json::to_value(SessionAdapter::from(g.clone()).view("gp4")).unwrap());
            let mut p = Play::new(g.clone());
            assert_eq!(p.keys(if in_bag { "C11" } else { "," }), U::Command(cmd));
            let out = g.submit(cmd);
            assert_eq!(out.accepted, compatible);
            assert_eq!(p.0.observation(), g.observation());
            assert_eq!(p.0.revision(), g.revision());
            assert_eq!(g.world().inventory.entries.len(), 52);
            if compatible {
                assert_eq!(
                    g.world().entities.get(existing).unwrap().item_quantity(),
                    Some(3)
                );
                assert_eq!(
                    g.world().entities.get(incoming).unwrap().item().unwrap().2,
                    EntityLocation::Consumed
                );
                assert_eq!(
                    g.world().carried_weight(),
                    loaded(before).world().carried_weight() + 40
                );
                assert!(SessionAdapter::from(g.clone())
                    .view("gp4")
                    .log
                    .join(" ")
                    .contains("pickup d food ration x2"));
            } else {
                assert_eq!(before, g.to_save_data());
            }
            println!(
                "full bag={in_bag} accepted={} turn={} draws={} weight={}",
                out.accepted,
                g.turn(),
                g.to_save_data().rng_state.draws,
                g.world().carried_weight()
            );
        }
        assert!(views[0] == views[1], "unappraised merge status leaked");
    }
}

#[test]
fn gp4_shop_return_payment_and_resume() {
    let mut s = sample();
    let home = LevelId::new(aihack_ai_contract::BranchId::Mines, 1);
    let (item, pos) = s
        .world
        .entities
        .entities()
        .iter()
        .find_map(|e| {
            let (kind, _, loc, _, _) = e.item()?;
            let (level, pos) = loc.map_position()?;
            (e.item_unpaid() == Some(true) && level == home && kind == I::ScrollEnchantArmor)
                .then_some((e.id, pos))
        })
        .unwrap();
    s.world.gold = 500;
    s.world.current_level = home;
    s.world
        .entities
        .set_actor_location(s.world.player_id, home, pos);
    s.world
        .entities
        .set_item_quantity(s.world.inventory.entries[3].item, 2);
    s.world.entities.set_item_quantity(item, 2);
    let mut g = loaded(s);
    assert_eq!(g.world().carried_weight(), 140);
    capture(&g, "shop");
    let mut p = Play::new(g.clone());
    for (keys, cmd, debt) in [
        (",", C::Pickup, 160),
        ("df", C::Drop { item }, 0),
        (",", C::Pickup, 160),
        ("$P", C::Pay, 0),
    ] {
        assert_eq!(p.keys(keys), U::Command(cmd));
        assert!(g.submit(cmd).accepted);
        assert_eq!(p.0.observation(), g.observation());
        assert_eq!(g.world().shop_debt, debt);
        let obs = g.observation();
        let row = obs.inventory.iter().find(|i| i.item == item);
        if keys == "df" {
            assert!(row.is_none());
            assert!(
                SessionAdapter::from(g.clone()).view("gp4").underfoot[0].contains("unpaid 160g")
            );
        } else {
            let f = row.unwrap().facts.as_ref().unwrap();
            assert_eq!(f.quantity, 2);
            assert_eq!(
                f.bill.as_ref().map(|b| (b.origin, b.unit_price)),
                (debt > 0).then_some((home, 80))
            );
        }
        println!(
            "shop {keys} turn {} draws {} wt {} debt {} gold {} {:?}",
            g.turn(),
            g.to_save_data().rng_state.draws,
            g.world().carried_weight(),
            debt,
            g.world().gold(),
            obs.player_pos
        );
        if g.turn() == 1 {
            assert!(g.world().carried_weight() > 140);
            let before = g.to_save_data();
            assert!(!g.submit(C::Move(D::West)).accepted);
            assert_eq!(g.to_save_data(), before);
            assert!(p.send(K::Char('h'), Kind::Press).is_none());
            assert_eq!(p.0.revision(), g.revision());
            pair(p, &g, "shop-after");
            g = loaded(serde_json::from_slice(&serde_json::to_vec(&before).unwrap()).unwrap());
            p = Play::new(g.clone());
        }
    }
    assert_eq!(g.world().gold(), 340);
    let quaff = p.keys("qe");
    let U::Command(cmd) = quaff else { panic!() };
    assert!(g.submit(cmd).accepted);
    assert!(g.world().carried_weight() <= 140);
    let (key, cmd) = [
        ("h", C::Move(D::West)),
        ("l", C::Move(D::East)),
        ("k", C::Move(D::North)),
        ("j", C::Move(D::South)),
    ]
    .into_iter()
    .find(|(_, cmd)| {
        let mut other = g.clone();
        other.submit(*cmd).accepted && other.observation().player_pos != pos
    })
    .unwrap();
    assert_eq!(p.keys(key), U::Command(cmd));
    assert!(g.submit(cmd).accepted);
    println!(
        "resume qe{key} turn {} draws {} weight {} pos {:?}",
        g.turn(),
        g.to_save_data().rng_state.draws,
        g.world().carried_weight(),
        g.observation().player_pos
    );
    pair(p, &g, "shop-end");
    let mut resumed = Play::new(loaded(
        serde_json::from_slice(&serde_json::to_vec(&g.to_save_data()).unwrap()).unwrap(),
    ));
    assert_eq!(resumed.keys("."), U::Command(C::Wait));
    assert!(g.submit(C::Wait).accepted);
    pair(resumed, &g, "shop-wait");
}

#[test]
fn gp4_pickup_replay_preserves_the_selected_object() {
    use aihack_runtime::save::ReplayLineV1;
    for multi in [false, true] {
        let mut s = sample();
        if multi {
            floor(&mut s, I::Rock);
        }
        let target = floor(&mut s, I::Dagger);
        let mut g = loaded(s.clone());
        let mut trace = vec![];
        let pickup = if multi {
            C::PickupItem { item: target }
        } else {
            C::Pickup
        };
        for command in [pickup, C::Wait] {
            let turn_before = g.turn();
            let outcome = g.submit(command);
            assert!(outcome.accepted);
            trace.push(ReplayLineV1 {
                turn_before,
                command,
                outcome,
                snapshot_hash_after: g.revision().snapshot_hash,
            });
        }
        let mut replay = loaded(s);
        let serialized = serde_json::to_vec(&trace).unwrap();
        let restored: Vec<ReplayLineV1> = serde_json::from_slice(&serialized).unwrap();
        aihack_headless::run_replay_to_turn(&mut replay, 2, &restored).unwrap();
        assert!(replay.world().inventory.contains(target));
        assert_eq!(replay.observation(), g.observation());
        assert_eq!(replay.to_save_data(), g.to_save_data());
        println!(
            "{pickup:?} replay turn {} {:?} {:?}",
            g.turn(),
            g.revision(),
            g.to_save_data().rng_state
        );
    }
}
