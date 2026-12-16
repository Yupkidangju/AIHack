use aihack_core::{
    action::{CommandIntent as C, GearAction as G, ItemTask as Task},
    campaign::{Role, SkillCategory},
    domain::{
        entity::{EntityLocation as L, Faction},
        item::{BucStatus as B, EquipmentSlot as S, ItemKind as I},
        monster::MonsterKind as M,
    },
    ids::EntityId,
    position::{Direction as D, Pos},
};
use aihack_runtime::{
    adapter::{field::Pick, SessionAdapter as A},
    save::SaveDataV1,
    GameClient, GameSession,
};
fn start() -> SaveDataV1 {
    let mut g = GameSession::try_new(42).unwrap();
    assert!(g.submit(C::Wait).accepted);
    assert!(
        g.start_equipped(C::StartCampaign { role: Role::Knight }, "")
            .accepted
    );
    g.to_save_data()
}
fn give(s: &mut SaveDataV1, kind: I) -> EntityId {
    let id = s
        .world
        .entities
        .spawn_item(
            kind,
            L::Inventory {
                owner: s.world.player_id,
            },
        )
        .unwrap();
    let letter = s.world.inventory.add_existing_with_next_letter(id).unwrap();
    s.world.entities.set_item_letter(id, letter);
    id
}
fn spawn(s: &mut SaveDataV1, kind: M, x: i16) -> EntityId {
    let stats = aihack_runtime::domain::monster::try_monster_template_from_registry(
        kind,
        aihack_content::registry().unwrap(),
    )
    .unwrap();
    let pos = Pos { x, y: 4 };
    let id = s
        .world
        .entities
        .spawn_monster_with_faction(kind, stats, Faction::Hostile, pos)
        .unwrap();
    s.world
        .entities
        .set_actor_location(id, s.world.current_level, pos);
    id
}
fn load(s: SaveDataV1) -> GameSession {
    GameSession::from_save_data(s).unwrap()
}
fn restore(g: &GameSession) -> GameSession {
    let r = load(serde_json::from_slice(&serde_json::to_vec(&g.to_save_data()).unwrap()).unwrap());
    assert_eq!(r.revision(), g.revision());
    assert_eq!(r.observation(), g.observation());
    r
}
fn submit(g: &mut GameSession, c: C, cost: u64) {
    let t = g.turn();
    let out = g.submit(c);
    assert!(out.accepted, "{c:?} {:?}", out.events);
    assert_eq!(g.turn(), t + cost, "{c:?}");
}
fn reject(g: &mut GameSession, c: C) {
    let old = g.to_save_data();
    assert!(!g.submit(c).accepted, "{c:?}");
    assert!(old == g.to_save_data(), "changed state on {c:?}");
}
fn choose(a: &mut A, page: &str, needle: &str) {
    let book = a.directory("gp11");
    let p = book.pages.iter().find(|p| p.name == page).unwrap();
    let row = p
        .rows
        .iter()
        .find(|r| r.label.contains(needle))
        .unwrap_or_else(|| {
            panic!(
                "{page} {needle} {:?}",
                p.rows.iter().map(|r| &r.label).collect::<Vec<_>>()
            )
        });
    let info = a
        .execute_directory(
            "gp11",
            &[Pick {
                token: row.token.clone().unwrap(),
                amount: 1,
                letter: None,
            }],
        )
        .unwrap();
    assert_eq!(info.done, 1, "{}", info.message);
}
#[test]
fn cat17_hand_conflict_and_curse() {
    let mut s = start();
    let id = give(&mut s, I::TwoHandedSword);
    let shield = s.world.inventory.equipped_shield.unwrap();
    let mut g = load(s);
    reject(&mut g, C::Wield { item: id });
    submit(&mut g, C::Gear(G::Secondary(Some(id))), 0);
    reject(&mut g, C::Gear(G::Swap));
    submit(&mut g, C::TakeOff { slot: S::Shield }, 1);
    submit(&mut g, C::Gear(G::Swap), 1);
    assert_eq!(g.world().inventory.equipped_melee, Some(id));
    reject(&mut g, C::Wear { item: shield });
    let mut s = restore(&g).to_save_data();
    s.world.entities.set_item_buc(id, B::Cursed);
    let mut g = load(s);
    for cmd in [
        C::Gear(G::Swap),
        C::Gear(G::Unwield),
        C::Drop { item: id },
        C::Throw {
            item: id,
            direction: D::East,
        },
    ] {
        reject(&mut g, cmd)
    }
}
#[test]
fn cat18_hammer_swap_practice_and_enhance() {
    let mut s = start();
    let id = give(&mut s, I::WarHammer);
    let old = s.world.inventory.equipped_melee;
    let mut g = load(s);
    submit(&mut g, C::Gear(G::Secondary(Some(id))), 0);
    let mut g = restore(&g);
    submit(&mut g, C::Gear(G::Swap), 1);
    assert_eq!(
        (
            g.world().inventory.equipped_melee,
            g.world().inventory.secondary
        ),
        (Some(id), old)
    );
    let mut s = g.to_save_data();
    spawn(&mut s, M::Jackal, 9);
    let mut g = load(s);
    let skill = SkillCategory::Blunt;
    let before = g.to_save_data().world.skill_practice;
    submit(&mut g, C::Move(D::East), 1);
    let mut after = g.to_save_data();
    println!("hammer {before:?} -> {:?}", after.world.skill_practice);
    assert!(after.world.skill_practice.get(skill.key()) > before.get(skill.key()));
    reject(&mut g, C::Enhance { skill });
    after.world.skill_practice.insert(skill.key().into(), 1000);
    let mut g = load(after);
    let current = g.to_save_data().world.weapon_skills;
    submit(&mut g, C::Enhance { skill }, 1);
    assert!(g.to_save_data().world.weapon_skills.get(skill.key()) > current.get(skill.key()));
    restore(&g);
}
#[test]
fn cat19_reflection_and_cat20_magic_resistance() {
    for (kind, slot, enemy, x) in [
        (I::ArmorShieldReflection, S::Shield, M::Medusa, 10),
        (I::ArmorCloakMagicResistance, S::Cloak, M::Wight, 9),
    ] {
        let mut s = start();
        let id = give(&mut s, kind);
        let mut g = load(s);
        let effect = |g: &GameSession| {
            if slot == S::Shield {
                g.world().has_reflection()
            } else {
                g.world().has_magic_resistance()
            }
        };
        assert!(!effect(&g));
        let base = g.observation().player.ac;
        submit(&mut g, C::Wear { item: id }, 1);
        let mut g = restore(&g);
        assert!(effect(&g));
        assert!(g.observation().player.ac < base);
        let mut s = g.to_save_data();
        let monster = spawn(&mut s, enemy, x);
        s.world.entities.actor_stats_mut(monster).unwrap().hit_bonus = 40;
        let mut active = load(s.clone());
        let mut off = load(s);
        submit(&mut active, C::Wait, 1);
        submit(&mut off, C::TakeOff { slot }, 1);
        let log = |g: &GameSession| format!("{:?}", g.observation().last_events);
        println!("{kind:?} active {} off {}", log(&active), log(&off));
        if slot == S::Shield {
            assert!(!active
                .world()
                .entities
                .get(monster)
                .unwrap()
                .is_alive_actor());
            assert!(off.world().entities.get(monster).unwrap().is_alive_actor());
        } else {
            assert!(log(&active).contains("wards off"));
            assert!(!log(&off).contains("wards off"));
        }
        submit(&mut g, C::TakeOff { slot }, 1);
        assert!(!effect(&restore(&g)));
    }
}
#[test]
fn hand_choice_and_cursed_ring() {
    let mut s = start();
    let a = give(&mut s, I::RingProtection);
    let b = give(&mut s, I::RingProtection);
    let c = give(&mut s, I::RingProtection);
    s.world.entities.set_item_buc(a, B::Cursed);
    let mut g = load(s);
    submit(
        &mut g,
        C::Gear(G::Ring {
            item: a,
            right: true,
        }),
        1,
    );
    submit(&mut g, C::PutOn { item: b }, 1);
    assert_eq!(g.world().inventory.equipped_ring, Some(b));
    reject(&mut g, C::RemoveRing);
    reject(
        &mut g,
        C::Gear(G::Ring {
            item: c,
            right: true,
        }),
    );
    submit(&mut g, C::TakeOff { slot: S::LeftRing }, 1);
    assert_eq!(restore(&g).world().inventory.equipped_right_ring, Some(a));
}
#[test]
fn quiver_ownership_and_replay() {
    let mut s = start();
    let id = give(&mut s, I::Rock);
    s.world.entities.set_item_quantity(id, 3);
    let mut g = load(s.clone());
    let fire = C::Gear(G::Fire {
        item: id,
        direction: D::East,
    });
    reject(&mut g, fire);
    let mut a = A::from(g.clone());
    let mut trace = vec![];
    for c in [
        C::Gear(G::Quiver(Some(id))),
        C::Manage {
            task: Task::Letter('Z'),
            item: id,
            amount: 3,
        },
        fire,
        fire,
        fire,
    ] {
        assert!(a.submit(c).accepted, "{c:?}");
        trace.push(a.last_step().unwrap().clone());
    }
    aihack_headless::run_replay_to_turn(&mut g, 3, &trace).unwrap();
    assert_eq!(g.observation(), a.observation());
    assert!(g.world().inventory.quiver.is_none());
    assert!(!g.world().inventory.contains(id));
    restore(&g);
    let mut g = load(s.clone());
    submit(&mut g, C::Gear(G::Quiver(Some(id))), 0);
    let mut g = restore(&g);
    submit(
        &mut g,
        C::Manage {
            item: id,
            task: Task::Split,
            amount: 1,
        },
        0,
    );
    assert_eq!(g.world().inventory.quiver, Some(id));
    submit(&mut g, C::Drop { item: id }, 1);
    assert!(restore(&g).world().inventory.quiver.is_none());
    s.world.inventory.quiver = Some(id);
    s.world.inventory.secondary = Some(id);
    assert!(GameSession::from_save_data(s.clone()).is_err());
    s.world.inventory.secondary = None;
    s.world.inventory.quiver = s.world.inventory.equipped_melee;
    assert!(GameSession::from_save_data(s).is_err());
}
#[test]
fn sequential_removal_and_cancel() {
    let mut s = start();
    let cloak = give(&mut s, I::ArmorCloakMagicResistance);
    let mut g = load(s);
    submit(&mut g, C::Wear { item: cloak }, 1);
    reject(&mut g, C::TakeOff { slot: S::Body });
    let mut a = A::from(g.clone());
    choose(&mut a, "Takeoffall", "Remove");
    let n = a.progress().next.unwrap();
    a.interrupt();
    assert!(a.control(&n).is_err());
    assert_eq!(a.revision().turn, 2);
    let mut a = A::from(g);
    choose(&mut a, "Takeoffall", "Remove");
    for _ in 0..2 {
        let n = a.progress().next.unwrap();
        assert!(a.control(&n).unwrap())
    }
    assert_eq!(a.revision().turn, 4);
    assert!(a.progress().next.is_none());
    assert!(
        a.observation()
            .inventory
            .iter()
            .filter(|i| i.equipped_slot.is_some())
            .count()
            == 1
    );
}

#[test]
fn dual_requires_free_hands_and_skips_dead_target() {
    let mut s = start();
    let off = give(&mut s, I::WarHammer);
    let mut g = load(s);
    submit(&mut g, C::Gear(G::Secondary(Some(off))), 0);
    reject(&mut g, C::Gear(G::Dual));
    let shield = g.world().inventory.equipped_shield.unwrap();
    submit(&mut g, C::TakeOff { slot: S::Shield }, 1);
    let mut setup = g.to_save_data();
    let enemy = spawn(&mut setup, M::Ettin, 9);
    setup.world.entities.actor_stats_mut(enemy).unwrap().ac = 20;
    for hp in [1, 90] {
        let mut s = setup.clone();
        let victim = s.world.entities.actor_stats_mut(enemy).unwrap();
        victim.max_hp = 90;
        victim.hp = hp;
        let mut single = load(s.clone());
        let mut dual = load(s);
        let initial = dual.to_save_data().rng_state;
        submit(&mut dual, C::Gear(G::Dual), 0);
        assert_eq!(dual.to_save_data().rng_state, initial);
        reject(&mut dual, C::Wear { item: shield });
        reject(&mut dual, C::Drop { item: off });
        let mut dual = restore(&dual);
        let action = C::Fight(D::East);
        let one = single.submit(action);
        let two = dual.submit(action);
        let hits=two.events.iter().filter(|e|matches!(e,aihack_core::event::GameEvent::AttackResolved{attacker,..} if *attacker==dual.world().player_id)).count();
        println!(
            "dual hp={hp} count={hits} single={} dual={}",
            single.to_save_data().rng_state.draws,
            dual.to_save_data().rng_state.draws
        );
        assert!(one.accepted && two.accepted);
        assert_eq!(hits, if hp == 1 { 1 } else { 2 });
        if hp == 1 {
            assert_eq!(
                single.to_save_data().rng_state,
                dual.to_save_data().rng_state
            )
        } else {
            assert!(dual
                .to_save_data()
                .world
                .skill_practice
                .contains_key("blunt"))
        }
        assert_eq!(single.turn(), dual.turn());
    }
}
fn shop() -> SaveDataV1 {
    let mut s = start();
    let level = aihack_core::ids::LevelId::main(2);
    s.world.current_level = level;
    let map = s.world.levels.map(level).unwrap();
    let pos = (0..map.height)
        .flat_map(|y| (0..map.width).map(move |x| Pos { x, y }))
        .find(|&p| map.tile(p) == Ok(aihack_ai_contract::TileKind::Shop))
        .unwrap();
    s.world
        .entities
        .set_actor_location(s.world.player_id, level, pos);
    s.world.gold = 400;
    s
}
#[test]
fn purchase_ready_fire_restore() {
    let mut g = load(shop());
    let before = g.observation().player.gold;
    for kind in [I::RuneBow, I::RuneArrow, I::RuneArrow] {
        assert!(g.observation().legal_actions.contains(&C::Buy { kind }));
        submit(&mut g, C::Buy { kind }, 1)
    }
    let o = g.observation();
    let key = |kind| o.inventory.iter().find(|i| i.kind == kind).unwrap().item;
    let bow = key(I::RuneBow);
    let arrow = key(I::RuneArrow);
    assert_eq!(
        g.world().entities.get(arrow).unwrap().item_quantity(),
        Some(2)
    );
    assert!(o.player.gold < before);
    submit(&mut g, C::Gear(G::Quiver(Some(arrow))), 0);
    let fire = C::Gear(G::Fire {
        item: arrow,
        direction: D::East,
    });
    reject(&mut g, fire);
    reject(&mut g, C::Wield { item: bow });
    submit(&mut g, C::TakeOff { slot: S::Shield }, 1);
    submit(&mut g, C::Wield { item: bow }, 1);
    let mut g = restore(&g);
    submit(&mut g, fire, 1);
    assert_eq!(g.world().inventory.quiver, Some(arrow));
    assert_eq!(
        g.world().entities.get(arrow).unwrap().item_quantity(),
        Some(1)
    );
    let mut g = restore(&g);
    submit(&mut g, fire, 1);
    assert!(g.world().inventory.quiver.is_none());
    reject(&mut g, fire);
    restore(&g);
}
#[test]
fn quiver_transfer_merge_and_debt() {
    let mut s = start();
    let bag = give(&mut s, I::Sack);
    let first = give(&mut s, I::Rock);
    let second = give(&mut s, I::Rock);
    s.world.entities.set_item_quantity(first, 3);
    let mut g = load(s.clone());
    submit(&mut g, C::Gear(G::Quiver(Some(first))), 0);
    submit(
        &mut g,
        C::Manage {
            task: Task::Merge,
            item: second,
            amount: 1,
        },
        0,
    );
    assert_eq!(g.world().inventory.quiver, Some(first));
    submit(
        &mut g,
        C::Manage {
            task: Task::Put(bag),
            item: first,
            amount: 1,
        },
        1,
    );
    assert_eq!(restore(&g).world().inventory.quiver, Some(first));
    submit(
        &mut g,
        C::Manage {
            task: Task::Put(bag),
            item: first,
            amount: 3,
        },
        1,
    );
    assert!(restore(&g).world().inventory.quiver.is_none());
    let mut g = load(s.clone());
    submit(&mut g, C::Gear(G::Quiver(Some(second))), 0);
    submit(
        &mut g,
        C::Manage {
            task: Task::Merge,
            item: second,
            amount: 1,
        },
        0,
    );
    assert!(restore(&g).world().inventory.quiver.is_none());
    s.world.entities.set_item_unpaid(first, true);
    s.world
        .entities
        .set_item_unpaid_level(first, Some(s.world.current_level));
    let mut g = load(s);
    reject(&mut g, C::Gear(G::Quiver(Some(first))));
}
fn equipment_session() -> GameSession {
    // 감사 83의 원본 dual.jsonl은 equipped-v2에서 기록한 규칙 해시를 갖는다.
    let mut g = GameSession::try_new(42).unwrap();
    assert!(g.submit(C::Wait).accepted);
    assert!(
        g.start_equipped_v2(C::StartCampaign { role: Role::Knight }, "")
            .accepted
    );
    let mut s = g.to_save_data();
    // 통제 사본은 장착·순차 해제를 분리하기 위해 시작 물품을 그대로 둔다.
    for kind in [
        I::WarHammer,
        I::RuneBow,
        I::RuneArrow,
        I::ArmorShieldReflection,
        I::ArmorCloakMagicResistance,
        I::RingProtection,
    ] {
        let id = give(&mut s, kind);
        if kind == I::RuneArrow {
            s.world.entities.set_item_quantity(id, 2);
        }
    }
    load(s)
}
#[test]
fn equipment_fixture() {
    let base = equipment_session();
    if let Some(dir) = std::env::var_os("AIHACK_GP11_CAPTURE") {
        let path = std::path::PathBuf::from(dir);
        std::fs::create_dir(&path).unwrap();
        for (name, data) in [
            ("equipment", base.to_save_data()),
            ("shop", shop()),
            ("fresh", start()),
        ] {
            std::fs::write(
                path.join(format!("{name}.json")),
                serde_json::to_vec(&data).unwrap(),
            )
            .unwrap();
        }
    }
    let mut a = A::from(base);
    choose(&mut a, "Secondary", "war hammer");
    choose(&mut a, "Swap", "war hammer");
    choose(&mut a, "Quiver", "rune arrow");
    choose(&mut a, "TakeOff", "shield");
    choose(&mut a, "Wield", "rune bow");
    choose(&mut a, "Fire", "East");
    assert_eq!(a.revision().turn, 4);
}

#[test]
fn layers_restore_and_curse_stop() {
    let mut s = start();
    let cloak = give(&mut s, I::ArmorCloakMagicResistance);
    let mail = give(&mut s, I::ArmorChainMail);
    let mut g = load(s);
    let original = g.world().inventory.equipped_body.unwrap();
    submit(&mut g, C::Wear { item: cloak }, 1);
    reject(&mut g, C::Wear { item: mail });
    reject(&mut g, C::Drop { item: original });
    let ac = g.observation().player.ac;
    let mut a = A::from(g.clone());
    choose(&mut a, "Dress", "chain");
    assert_eq!(a.observation().player.ac, ac + 1);
    let mut commands = vec![a.last_step().unwrap().clone()];
    let second = a.progress().next.unwrap();
    assert!(a.control(&second).unwrap());
    commands.push(a.last_step().unwrap().clone());
    assert!(a.control(&second).is_err());
    assert!(a
        .observation()
        .inventory
        .iter()
        .any(|i| i.item == mail && i.equipped_slot == Some(S::Body)));
    let body_ac = a.observation().player.ac;
    assert!(a.control(&a.progress().next.unwrap()).unwrap());
    commands.push(a.last_step().unwrap().clone());
    assert_eq!(a.observation().player.ac, body_ac - 1);
    assert!(a.progress().next.is_none());
    let mut replay = g.clone();
    aihack_headless::run_replay_to_turn(&mut replay, 4, &commands).unwrap();
    assert_eq!(replay.observation(), a.observation());
    let mut s = g.to_save_data();
    let shield = s.world.inventory.equipped_shield.unwrap();
    s.world.entities.set_item_buc(shield, B::Cursed);
    let mut a = A::from(load(s));
    choose(&mut a, "Takeoffall", "Remove");
    let n = a.progress().next.unwrap();
    assert!(!a.control(&n).unwrap());
    assert_eq!(a.revision().turn, 2);
    assert!(a.progress().next.is_none());
    assert!(a
        .observation()
        .inventory
        .iter()
        .any(|i| i.item == original && i.equipped_slot == Some(S::Body)));
}
#[test]
fn dual_denies_invalid_pairs_and_preserves_public_candidates() {
    let mut s = start();
    let off = give(&mut s, I::WarHammer);
    let mut g = load(s);
    submit(&mut g, C::TakeOff { slot: S::Shield }, 1);
    submit(&mut g, C::Gear(G::Secondary(Some(off))), 0);
    let mut s = g.to_save_data();
    s.world.entities.set_item_buc_known(off, false);
    let a = load(s.clone());
    s.world.entities.set_item_buc(off, B::Cursed);
    let mut b = load(s.clone());
    assert!(
        serde_json::to_vec(&a.directory("x", 0)).unwrap()
            == serde_json::to_vec(&b.directory("x", 0)).unwrap()
    );
    reject(&mut b, C::Gear(G::Dual));
    s.world.inventory.secondary = None;
    s.world.inventory.dual = true;
    assert!(GameSession::from_save_data(s).is_err());
    let mut g = a;
    submit(&mut g, C::Gear(G::Dual), 0);
    let mut s = g.to_save_data();
    let shield = s.world.inventory.entries[2].item;
    s.world.inventory.equipped_shield = Some(shield);
    assert!(GameSession::from_save_data(s).is_err());
    submit(&mut g, C::Gear(G::Dual), 0);
    submit(&mut g, C::Gear(G::Unwield), 1);
    assert!(restore(&g).world().inventory.equipped_melee.is_none());
}
#[test]
fn interrupted_removal_takes_damage_only_after_first_step() {
    let mut s = start();
    let shield = s.world.inventory.equipped_shield.unwrap();
    let enemy = spawn(&mut s, M::Ettin, 9);
    s.world.entities.actor_stats_mut(enemy).unwrap().hit_bonus = 40;
    let g = load(s);
    let ac = g.observation().player.ac;
    let mut a = A::from(g.clone());
    choose(&mut a, "Takeoffall", "Remove");
    let mut manual = g;
    submit(&mut manual, C::TakeOff { slot: S::Shield }, 1);
    assert!(a.progress().next.is_none());
    assert_eq!(a.observation(), manual.observation());
    assert!(a.observation().player.ac > ac);
    assert!(a
        .observation()
        .inventory
        .iter()
        .any(|i| i.item == shield && i.equipped_slot.is_none()));
    assert!(a.observation().last_events.iter().any(|e|matches!(e,aihack_core::event::GameEvent::AttackResolved{defense,..} if *defense==20-a.observation().player.ac)));
}
#[test]
fn partial_payment_reserves_only_the_paid_stack() {
    let mut s = shop();
    let level = s.world.current_level;
    let (_, pos) = s.world.entities.actor_location(s.world.player_id).unwrap();
    let id = s
        .world
        .entities
        .spawn_item(I::RuneArrow, L::OnMap { level, pos })
        .unwrap();
    s.world.entities.set_item_quantity(id, 3);
    s.world.entities.set_item_unpaid(id, true);
    s.world.entities.set_item_unpaid_level(id, Some(level));
    let mut g = load(s);
    submit(&mut g, C::PickupItem { item: id }, 1);
    let debt = g.world().shop_debt;
    assert!(debt > 0);
    reject(&mut g, C::Gear(G::Quiver(Some(id))));
    submit(
        &mut g,
        C::Manage {
            task: Task::Settle,
            item: id,
            amount: 1,
        },
        1,
    );
    let o = g.observation();
    let paid = o
        .inventory
        .iter()
        .find(|i| i.kind == I::RuneArrow && !i.unpaid)
        .unwrap()
        .item;
    submit(&mut g, C::Gear(G::Quiver(Some(paid))), 0);
    assert_eq!(restore(&g).world().shop_debt, debt / 3 * 2);
    reject(&mut g, C::Gear(G::Quiver(Some(id))));
    assert_eq!(g.world().inventory.quiver, Some(paid));
}

#[test]
fn legacy_conflict_is_not_a_new_loadout() {
    let mut s = start();
    let old = give(&mut s, I::Quarterstaff);
    let spare = s.world.inventory.equipped_melee.unwrap();
    s.world.inventory.equipped_melee = Some(old);
    let mut g = load(s.clone());
    assert_eq!(restore(&g).world().inventory.equipped_melee, Some(old));
    reject(&mut g, C::Gear(G::Secondary(Some(spare))));
    submit(&mut g, C::TakeOff { slot: S::Shield }, 1);
    submit(&mut g, C::Gear(G::Secondary(Some(spare))), 0);
    restore(&g);
    let bow = give(&mut s, I::RuneBow);
    s.world.inventory.equipped_melee = Some(bow);
    assert!(GameSession::from_save_data(s).is_err());
}

#[test]
fn classic_shop_extension_respects_visible_page() {
    use aihack_tui::tui::{runtime_event_to_candidate, TuiApp, UiRuntimeConfig};
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    for (key, kind) in [('+', I::RuneBow), ('-', I::RuneArrow)] {
        let mut a = TuiApp::new(load(shop()), UiRuntimeConfig::default());
        for k in ['$', key, '>', key] {
            if let Some(c) = runtime_event_to_candidate(
                Event::Key(KeyEvent::new(KeyCode::Char(k), KeyModifiers::NONE)),
                80,
                24,
                &mut a,
            ) {
                a.handle_candidate_owned(c).unwrap();
            }
        }
        assert_eq!(a.revision().turn, 1);
        assert!(a.observation().inventory.iter().any(|i| i.kind == kind));
    }
}

#[path = "gp11/audit83.rs"]
mod audit83;
