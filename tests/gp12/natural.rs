use super::*;
use aihack_core::action::{DipTarget, GearAction as G};
use aihack_runtime::save::{ArtifactStore, ReplayOrigin, ReplayStart};
use std::path::Path;
const CATALOG: [I; 23] = [
    I::ScrollLevelTeleport,
    I::PotionBlindness,
    I::PotionConfusion,
    I::PotionHallucination,
    I::PotionLevitation,
    I::RingColdResistance,
    I::RingShockResistance,
    I::RingSleepResistance,
    I::RingInvisibility,
    I::RingLevitation,
    I::RingConflict,
    I::RingTeleportControl,
    I::RingSeeInvisible,
    I::AmuletMagicalBreathing,
    I::AmuletPoisonResistance,
    I::AmuletUnchanging,
    I::TwoHandedSword,
    I::WarHammer,
    I::ArmorShieldReflection,
    I::ArmorCloakMagicResistance,
    I::PotionGainLevel,
    I::PotionPolymorph,
    I::ScrollMagicMapping,
];
fn order(a: &mut Play, index: usize) -> (I, EntityId, String) {
    let mut client = SessionAdapter::from(a.g.clone());
    let book = client.directory("natural");
    let page = book.pages.iter().find(|p| p.name == "Order").unwrap();
    assert_eq!(page.rows.len(), 22);
    let row = &page.rows[index];
    println!("order {index} {}", row.label);
    let token = row.token.clone().expect("order not available");
    let result = client
        .execute_directory(
            "natural",
            &[Pick {
                token,
                amount: 1,
                letter: None,
            }],
        )
        .unwrap();
    assert_eq!(result.done, 1);
    let line = client.last_step().unwrap();
    let C::Buy { kind } = line.command else {
        panic!()
    };
    let before = a.g.observation();
    a.play(line.command);
    assert_eq!(client.revision(), a.g.revision());
    let after = a.g.observation();
    let id = after
        .inventory
        .iter()
        .find(|i| i.kind == kind)
        .unwrap()
        .item;
    assert!(!before.inventory.iter().any(|i| i.item == id));
    assert!(after.player.gold < before.player.gold);
    assert_eq!(after.player.shop_debt, before.player.shop_debt);
    (kind, id, row.label.clone())
}
fn save(store: &Option<ArtifactStore>, name: &str, g: &GameSession) {
    if let Some(store) = store {
        let path = format!("{name}.json");
        store.save_session(g, Path::new(&path)).unwrap();
        let back = store.load_session(Path::new(&path)).unwrap();
        assert_eq!(g.revision(), back.revision());
        assert_eq!(g.observation(), back.observation());
        assert!(
            serde_json::to_vec(&g.to_save_data()).unwrap()
                == serde_json::to_vec(&back.to_save_data()).unwrap()
        );
    }
}
fn verify_counter(role: Role, base: &Play) -> GameSession {
    let mut replay = game(role);
    aihack_headless::run_replay_all(&mut replay, &base.trace).unwrap();
    assert!(replay.to_save_data() == base.g.to_save_data());
    replay
}
fn finish(
    store: &Option<ArtifactStore>,
    n: usize,
    role: Role,
    play: &Play,
    counter: &GameSession,
    prefix: usize,
) {
    let mut replay = counter.clone();
    if let Some(store) = store {
        let path = format!("cat{n:02}.jsonl");
        let header = ReplayStart {
            replay_version: 2,
            seed: 42,
            origin: ReplayOrigin::EquippedV3(C::StartCampaign { role }),
            start_hash: game(role).revision().snapshot_hash,
        };
        store
            .write_replay(Path::new(&path), &header, &play.trace)
            .unwrap();
        let (recovered, lines) = store.read_replay(Path::new(&path)).unwrap();
        assert_eq!(recovered, Some(header));
        assert_eq!(lines, play.trace);
    }
    aihack_headless::run_replay_all(&mut replay, &play.trace[prefix..]).unwrap();
    assert!(replay.to_save_data() == play.g.to_save_data());
    save(store, &format!("cat{n:02}-after"), &replay);
}
fn link(n: usize, a: &mut Play, id: EntityId) {
    use aihack_ai_contract::EquipmentSlot as S;
    let before = a.g.observation();
    match n {
        1 | 23 => {
            a.play(C::Read { item: id });
            if n == 1 {
                assert_ne!(before.current_level, a.g.observation().current_level)
            } else {
                assert!(a.g.observation().visible_tiles.len() > before.visible_tiles.len())
            }
        }
        2 | 3 | 4 | 5 | 21 => {
            if n == 4 {
                let scroll = before
                    .inventory
                    .iter()
                    .find(|i| i.kind == I::ScrollIdentify)
                    .unwrap()
                    .item;
                a.play(C::Identify { scroll, target: id });
                assert!(a
                    .g
                    .observation()
                    .inventory
                    .iter()
                    .any(|i| i.item == id && i.identified));
            }
            a.play(C::Quaff { item: id });
            let o = a.g.observation();
            match n {
                2 => assert!(o.player.blind_turns > 0),
                3 => assert!(o.player.confused_turns > 0),
                4 => assert!(o.player.hallucinating),
                5 => assert!(a.g.world().is_levitating()),
                _ => assert!(o.campaign.unwrap().level > before.campaign.unwrap().level),
            }
        }
        7..=10 | 13..=15 => {
            a.play(C::PutOn { item: id });
            let o = a.g.observation();
            let entry = o.inventory.iter().find(|i| i.item == id).unwrap();
            assert!(entry.identified);
            match n {
                7 => assert!(o.player.resistances != before.player.resistances),
                8 => assert!(o.player.resistances != before.player.resistances),
                9 => assert!(a.g.world().is_invisible()),
                10 => assert!(a.g.world().is_levitating()),
                13 => assert!(a.g.world().has_see_invisible()),
                14 => assert!(a
                    .g
                    .world()
                    .has_amulet_effect(aihack_core::domain::item::AmuletEffect::MagicalBreathing)),
                15 => assert!(o.player.poison_resistant),
                _ => unreachable!(),
            }
            a.play(C::TakeOff {
                slot: entry.equipped_slot.unwrap(),
            });
            assert!(a.g.world().inventory.slot_of(id).is_none());
            assert_eq!(
                a.g.observation().player.resistances,
                before.player.resistances
            );
            return;
        }
        17 | 18 => {
            let old = a.g.world().inventory.equipped_melee;
            a.play(C::Gear(G::Secondary(Some(id))));
            a.play(C::Gear(G::Swap));
            assert_eq!(a.g.world().inventory.equipped_melee, Some(id));
            a.play(C::Gear(G::Swap));
            assert_eq!(a.g.world().inventory.equipped_melee, old);
            return;
        }
        19 | 20 => {
            a.play(C::Wear { item: id });
            let shield = n == 19;
            if shield {
                assert!(a.g.world().has_reflection())
            } else {
                assert!(a.g.world().has_magic_resistance())
            }
            a.play(C::TakeOff {
                slot: if shield { S::Shield } else { S::Cloak },
            });
            assert!(a.g.world().inventory.slot_of(id).is_none());
            return;
        }
        6 | 11 | 12 | 16 | 22 => return,
        _ => unreachable!(),
    }
    assert!(!a.g.world().inventory.contains(id));
}
#[test]
fn all_natural() {
    let store = std::env::var_os("AIHACK_GP12_CAPTURE").map(|p| {
        let dir = std::path::PathBuf::from(p);
        std::fs::create_dir(&dir).unwrap();
        ArtifactStore::open(&dir).unwrap()
    });
    let base = shop_start(Role::Mage);
    let counter = verify_counter(Role::Mage, &base);
    save(&store, "mage-counter", &base.g);
    let mut seen = std::collections::BTreeSet::new();
    let mut ingredient = None;
    for index in 0..22 {
        let mut a = base.clone();
        let (kind, id, label) = order(&mut a, index);
        let n = CATALOG.iter().position(|k| *k == kind).unwrap() + 1;
        assert!(seen.insert(n));
        if n == 3 {
            ingredient = Some(label.clone());
        }
        save(&store, &format!("cat{n:02}"), &a.g);
        let s = a.g.observation();
        let i = s.inventory.iter().find(|i| i.item == id).unwrap();
        println!(
            "N CAT-{n:02} {kind:?} {label} letter {} weight {} gold {} debt {} turn {} draws {}",
            i.letter.0,
            a.g.world().carried_weight(),
            s.player.gold,
            s.player.shop_debt,
            s.turn,
            a.g.to_save_data().rng_state.draws
        );
        assert_eq!(i.quantity, 1);
        assert!(!i.unpaid);
        link(n, &mut a, id);
        finish(&store, n, Role::Mage, &a, &counter, base.trace.len());
    }
    assert_eq!(seen.len(), 22);
    assert!(!seen.contains(&4));
    let mut a = shop_start(Role::Monk);
    let counter = verify_counter(Role::Monk, &a);
    let prefix = a.trace.len();
    save(&store, "monk-counter", &a.g);
    let expected = ingredient.unwrap().split(" (").next().unwrap().to_owned();
    let page =
        a.g.directory("n", 0)
            .pages
            .into_iter()
            .find(|p| p.name == "Order")
            .unwrap();
    let index = page
        .rows
        .iter()
        .position(|r| r.label.starts_with(&expected))
        .unwrap();
    let (kind, confusion, _) = order(&mut a, index);
    assert_eq!(kind, I::PotionConfusion);
    save(&store, "ingredients", &a.g);
    let speed =
        a.g.observation()
            .inventory
            .iter()
            .find(|i| i.kind == I::PotionSpeed)
            .unwrap()
            .item;
    let mix = C::Dip {
        item: speed,
        target: DipTarget::Item(confusion),
    };
    assert!(a.g.observation().legal_actions.contains(&mix));
    a.play(mix);
    let o = a.g.observation();
    assert!(!o.player.hallucinating);
    assert!(!o
        .inventory
        .iter()
        .any(|i| matches!(i.kind, I::PotionSpeed | I::PotionConfusion)));
    let result = o
        .inventory
        .iter()
        .find(|i| i.kind == I::PotionHallucination)
        .unwrap();
    println!(
        "N CAT-04 Dip {:?} letter {} gold {} debt {} turn {} draws {}",
        result.appearance,
        result.letter.0,
        o.player.gold,
        o.player.shop_debt,
        o.turn,
        a.g.to_save_data().rng_state.draws
    );
    save(&store, "cat04", &a.g);
    link(4, &mut a, result.item);
    finish(&store, 4, Role::Monk, &a, &counter, prefix);
}
// 동일 상점에 실제로 도착한 한 판에서 각 주문을 독립 분기한다.
#[test]
fn gp14_orders() {
    use aihack_core::action::{Ability, Interaction};
    let store = std::env::var_os("GP14_CAPTURE")
        .map(|p| ArtifactStore::open(&std::path::PathBuf::from(p)).unwrap());
    let base = shop_start(Role::Mage);
    let buy = |p: &mut Play, needle: &str| {
        let client = SessionAdapter::from(p.g.clone());
        let b = client.directory("natural");
        let idx = b
            .pages
            .iter()
            .find(|p| p.name == "Order")
            .unwrap()
            .rows
            .iter()
            .position(|row| row.label.contains(needle))
            .unwrap();
        order(p, idx)
    };
    for (num, label) in [
        (6, "jade ring"),
        (11, "ivory ring"),
        (12, "sapphire ring"),
        (16, "hexagonal amulet"),
        (22, "smoky potion"),
    ] {
        let mut p = base.clone();
        let (kind, id, _) = buy(&mut p, label);
        assert_eq!(kind, CATALOG[num - 1]);
        if num == 22 {
            p.play(C::Quaff { item: id });
            assert_eq!(p.g.world().abilities.wolf, 10);
        } else {
            p.play(C::PutOn { item: id });
            match num {
                6 => assert!(p
                    .g
                    .world()
                    .effective_player_resistances()
                    .contains(aihack_core::domain::status::Resistances::COLD)),
                11 => assert!(p.g.world().has_conflict()),
                12 => {
                    let dest =
                        p.g.observation()
                            .visible_tiles
                            .iter()
                            .find(|t| {
                                t.visible
                                    && t.tile == aihack_ai_contract::TileKind::Floor
                                    && t.pos != p.g.world().player_pos()
                                    && p.g
                                        .world()
                                        .entities
                                        .alive_actor_at(p.g.world().current_level(), t.pos)
                                        .is_none()
                            })
                            .unwrap()
                            .pos;
                    p.play(C::Interact(Interaction::Special(Ability::Teleport(Some(
                        dest,
                    )))));
                    assert_eq!(p.g.world().player_pos(), dest);
                }
                16 => {
                    let (_, potion, _) = buy(&mut p, "smoky potion");
                    let mut removed = p.clone();
                    p.play(C::Quaff { item: potion });
                    assert_eq!(p.g.world().abilities.wolf, 0);
                    removed.play(C::TakeOff {
                        slot: aihack_ai_contract::EquipmentSlot::Amulet,
                    });
                    removed.play(C::Quaff { item: potion });
                    assert_eq!(removed.g.world().abilities.wolf, 10);
                    save(&store, "cat16-unblocked", &removed.g);
                }
                _ => unreachable!(),
            }
        }
        if matches!(num, 6 | 11) {
            paired_actor(num, &p, id, &store)
        }
        save(&store, &format!("cat{num:02}-linked"), &p.g);
        finish(&store, num, Role::Mage, &p, &base.g, base.trace.len());
        println!(
            "CAT-{num:02} {label} {:?} {:?}",
            p.g.revision(),
            p.g.world().abilities
        );
    }
    let mut p = base.clone();
    p.play(C::Buy { kind: I::Saddle });
    assert!(p
        .g
        .observation()
        .inventory
        .iter()
        .any(|i| i.kind == I::Saddle && !i.unpaid));
    save(&store, "saddle", &p.g);
}
// 상점에서 실제로 확보한 반지는 그대로 두고 연동 대상과 위치만 통제한다.
fn paired_actor(num: usize, p: &Play, id: EntityId, store: &Option<ArtifactStore>) {
    use aihack_ai_contract::EquipmentSlot;
    use aihack_core::{
        domain::{entity::Faction, monster::MonsterKind as M},
        ids::LevelId,
        position::Pos,
    };
    let mut g = p.g.clone();
    if num == 11 {
        assert!(
            g.submit(C::TakeOff {
                slot: EquipmentSlot::LeftRing
            })
            .accepted
        );
        assert!(g.submit(C::Buy { kind: I::Saddle }).accepted);
    }
    let mut s = g.to_save_data();
    let level = LevelId::main(1);
    s.world.current_level = level;
    s.world
        .entities
        .set_actor_location(s.world.player_id, level, Pos { x: 8, y: 4 });
    let (kind, faction, x) = if num == 6 {
        (M::DemiLich, Faction::Hostile, 11)
    } else {
        (M::Pony, Faction::Pet, 9)
    };
    let pos = Pos { x, y: 4 };
    let stats = aihack_runtime::domain::monster::try_monster_template(kind).unwrap();
    let target = s
        .world
        .entities
        .spawn_monster_with_faction(kind, stats, faction, pos)
        .unwrap();
    s.world.entities.set_actor_location(target, level, pos);
    if num == 11 {
        s.world.entities.set_actor_tameness(target, 5);
        s.world.entities.set_actor_pet_hunger(target, 100);
    }
    let mut on = GameSession::from_save_data(s).unwrap();
    assert!(on.world().inventory.contains(id));
    if num == 6 {
        let mut off = on.clone();
        let protected = on.submit(C::Wait);
        let hit = off.submit(C::TakeOff {
            slot: EquipmentSlot::LeftRing,
        });
        assert!(format!("{:?}", protected.events).contains("resist the demilich"));
        assert!(format!("{:?}", hit.events).contains("demilich breathes frost"));
        assert!(on.observation().player.hp > off.observation().player.hp);
        save(store, "cat06-resist", &on);
        save(store, "cat06-hit", &off);
    } else {
        let saddle = on
            .observation()
            .inventory
            .iter()
            .find(|i| i.kind == I::Saddle)
            .unwrap()
            .item;
        let mount = C::Interact(aihack_core::action::Interaction::Special(
            aihack_core::action::Ability::Ride {
                pony: target,
                saddle,
            },
        ));
        assert!(on.submit(mount).accepted);
        assert!(on.world().abilities.mount.is_some());
        assert!(on.submit(C::PutOn { item: id }).accepted);
        assert!(on.world().abilities.mount.is_none());
        assert!(on.world().has_conflict() && !on.submit(mount).accepted);
        save(store, "cat11-forced", &on);
    }
}
