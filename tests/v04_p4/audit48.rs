use super::*;
use aihack_ai_contract::{BranchId, BucStatus as B, EquipmentSlot};

// 감사 원본은 읽기만 한다. 원본이 없는 체크아웃에서는 같은 생성 절차를 사용한다.
fn sample(name: &str, generated: GameSession) -> GameSession {
    let Some(dir) = std::env::var_os("AIHACK_A48_SAMPLES") else {
        return generated;
    };
    let bytes = std::fs::read(std::path::PathBuf::from(dir).join(format!("{name}.json"))).unwrap();
    let saved = loaded(serde_json::from_slice(&bytes).unwrap());
    assert_eq!(saved.revision(), generated.revision());
    assert!(
        serde_json::to_vec(&saved.to_save_data()).unwrap()
            == serde_json::to_vec(&generated.to_save_data()).unwrap()
    );
    println!("sample {name} {:?}", saved.revision());
    saved
}

fn run(mut game: GameSession, keys: &str, cmd: C, accepted: bool) -> GameSession {
    let before = game.to_save_data();
    let mut p = Play::new(game.clone());
    assert_eq!(p.keys(keys), U::Command(cmd));
    let result = game.submit(cmd);
    let after = game.to_save_data();
    println!(
        "{keys} {cmd:?} accepted={} turn {}->{} rng {}->{} gold={} debt={} {:?}",
        result.accepted,
        before.turn,
        after.turn,
        before.rng_state.draws,
        after.rng_state.draws,
        after.world.gold,
        after.world.shop_debt,
        p.0.revision()
    );
    assert_eq!(p.0.revision(), game.revision());
    assert_eq!(result.accepted, accepted, "{keys}: {:?}", result.events);
    if !accepted {
        assert!(before == after)
    } else {
        assert_eq!(after.turn, before.turn + 1);
    }
    a46_persisted(p, &game);
    game
}
fn spear(n: u16) -> GameSession {
    let mut s = start(Role::Knight).to_save_data();
    let (id, key) = give(&mut s, I::Spear);
    assert_eq!(key, 'f');
    s.world.entities.set_item_buc(id, B::Cursed);
    s.world.entities.set_item_quantity(id, n);
    let mut g = loaded(s);
    assert!(g.submit(C::Wield { item: id }).accepted);
    sample(&format!("cursed-{n}"), g)
}
#[test]
fn cursed_throw_and_drop() {
    for n in [1, 2] {
        let g = spear(n);
        let item = EntityId(228);
        assert_eq!(g.world().inventory.equipped_melee, Some(item));
        run(g.clone(), "df", C::Drop { item }, false);
        run(
            g,
            "tfl",
            C::Throw {
                item,
                direction: D::East,
            },
            false,
        );
    }
}
#[test]
fn cursed_sale() {
    for n in [1, 2] {
        let mut s = at_tile(spear(n).to_save_data(), LevelId::main(2), T::Shop);
        s.world.gold = 1000;
        run(
            loaded(s),
            "$>f",
            C::Sell {
                item: EntityId(228),
            },
            false,
        );
    }
}
#[test]
fn released_or_unworn_spear() {
    for n in [1, 2] {
        for equipped in [false, true] {
            let mut s = spear(n).to_save_data();
            let item = EntityId(228);
            if equipped {
                s.world.entities.set_item_buc(item, B::Uncursed);
            } else {
                s.world.inventory.set_slot(EquipmentSlot::Melee, None);
            }
            s.world.entities.set_item_erosion(item, 1);
            let g = loaded(s);
            let state = |g: &GameSession, id| {
                let e = g.world().entities.get(id).unwrap();
                (
                    e.item_buc(),
                    e.item_buc_known(),
                    e.item_enchantment(),
                    e.item_enchant_known(),
                    e.item_erosion(),
                )
            };
            let original = state(&g, item);
            let drop = run(g.clone(), "df", C::Drop { item }, true);
            assert_eq!(drop.world().inventory.equipped_melee, None);
            assert_eq!(
                drop.world().entities.get(item).unwrap().item_quantity(),
                Some(n)
            );
            assert_eq!(state(&drop, item), original);
            let thrown = run(
                g.clone(),
                "tfl",
                C::Throw {
                    item,
                    direction: D::East,
                },
                true,
            );
            let landed = thrown
                .observation()
                .last_events
                .iter()
                .find_map(|e| {
                    if let GameEvent::ItemThrown { item, .. } = e {
                        Some(*item)
                    } else {
                        None
                    }
                })
                .unwrap();
            assert_eq!(state(&thrown, landed), original);
            assert_eq!(
                thrown.world().entities.get(landed).unwrap().item_quantity(),
                Some(1)
            );
            let sale = run(
                loaded(at_tile(g.to_save_data(), LevelId::main(2), T::Shop)),
                "$f",
                C::Sell { item },
                true,
            );
            assert_eq!(sale.world().gold(), g.world().gold() + 4);
            for after in [thrown, sale] {
                assert_eq!(
                    after.world().inventory.equipped_melee,
                    (equipped && n == 2).then_some(item)
                );
                assert_eq!(after.world().inventory.contains(item), n == 2);
                if n == 2 {
                    assert_eq!(state(&after, item), original);
                    assert_eq!(
                        after.world().entities.get(item).unwrap().item_quantity(),
                        Some(1)
                    );
                }
            }
        }
    }
}
fn shop(n: usize, b: B, known: bool) -> GameSession {
    let mut s = at_tile(
        start(Role::Knight).to_save_data(),
        LevelId::main(2),
        T::Shop,
    );
    s.world.gold = 1000;
    let (id, key) = give(&mut s, I::PotionCure);
    assert_eq!(key, 'f');
    s.world.identified_items.push(I::PotionCure);
    s.world.entities.set_item_buc(id, b);
    s.world.entities.set_item_buc_known(id, known);
    s.world.entities.set_item_enchant_known(id, known);
    while s.world.inventory.entries.len() < n {
        give(&mut s, I::GemDiamond);
    }
    let g = loaded(s);
    if n == 52 && !known {
        sample(&format!("shop-{b:?}"), g)
    } else {
        g
    }
}
#[test]
fn purchase_attempts() {
    for n in [51, 52] {
        for known in [false, true] {
            let mut views = Vec::new();
            for b in [B::Uncursed, B::Cursed] {
                let g = shop(n, b, known);
                let mut p = Play::new(g.clone());
                p.keys("i");
                let inv = p.screen();
                p.keys("^$");
                let menu = p.screen();
                println!(
                    "slots {n} known {known} {b:?} {:?}",
                    menu.lines().find(|l| l.contains("Buy cure potion"))
                );
                let possible = n == 51 || b == B::Uncursed;
                assert_eq!(
                    menu.contains("[3] Buy cure potion (90g)"),
                    possible || !known
                );
                let buy = C::Buy {
                    kind: I::PotionCure,
                };
                if possible || !known {
                    let end = run(g.clone(), "$3", buy, possible);
                    assert_eq!(end.world().gold(), if possible { 910 } else { 1000 });
                    let qty: u16 = end
                        .observation()
                        .inventory
                        .iter()
                        .filter(|i| i.kind == I::PotionCure)
                        .map(|i| i.quantity)
                        .sum();
                    assert_eq!(qty, 1 + u16::from(possible));
                    assert_eq!(
                        end.observation().inventory.len(),
                        n + usize::from(possible && b == B::Cursed)
                    );
                } else {
                    let mut direct = g.clone();
                    assert!(!direct.submit(buy).accepted);
                    assert!(direct.to_save_data() == g.to_save_data());
                }
                let obs = g.observation();
                views.push((inv, menu, obs.legal_actions, obs.action_space));
            }
            if !known {
                assert_eq!(views[0], views[1]);
            }
        }
    }
}

#[test]
fn unpaid_history() {
    for (n, prior) in [(2, 0), (1, 0), (2, 30), (1, 30)] {
        let mut s = start(Role::Knight).to_save_data();
        s.world.gold = 500;
        let home = LevelId::new(BranchId::Mines, 1);
        let (item, pos) = s
            .world
            .entities
            .entities()
            .iter()
            .find_map(|e| {
                let (k, _, l, _, _) = e.item()?;
                let (lev, p) = l.map_position()?;
                (e.item_unpaid() == Some(true) && lev == home && k == I::ScrollEnchantArmor)
                    .then_some((e.id, p))
            })
            .unwrap();
        assert_eq!(item, EntityId(222));
        s.world.entities.set_item_quantity(item, n);
        s.world.current_level = home;
        s.world
            .entities
            .set_actor_location(s.world.player_id, home, pos);
        if prior > 0 {
            s.world.shop_debt = prior;
            s.world.shop_debts = vec![(home, prior)];
        }
        let mut g = run(loaded(s), ",", C::Pickup, true);
        let amount = u32::from(n) * 80;
        assert_eq!(g.world().shop_debt, prior + amount);
        let mut p = Play::new(g.clone());
        p.keys("i");
        assert!(p.screen().contains(&format!("unpaid {amount}g Mines:1")));
        p.keys("^M");
        let history = p.screen();
        let row = history.lines().find(|l| l.contains("unpaid")).unwrap();
        println!("M {row}");
        assert!(row.contains(&format!("unpaid {n}x = {amount}g")));
        assert!(row.contains(&format!("Shop debt {}g", prior + amount)));
        g = run(g, "rf", C::Read { item }, true);
        assert_eq!(g.world().shop_debt, prior + amount);
        if n == 2 {
            assert_eq!(
                g.world().entities.get(item).unwrap().item_quantity(),
                Some(1)
            );
            g = run(g, "df", C::Drop { item }, true);
        }
        assert_eq!(g.world().shop_debt, prior + 80);
        let paid = run(g, "$P", C::Pay, true);
        assert_eq!(
            (paid.world().shop_debt, paid.world().gold()),
            (0, 420 - prior)
        );
    }
}
