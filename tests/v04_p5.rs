use aihack_ai_contract::{
    BucStatus, CommandIntent as C, Direction as D, EntityId, EquipmentSlot, GameEvent,
    ItemKind as I, Pos, Role,
};
use aihack_core::domain::entity::EntityLocation;
use aihack_llm::service::LlmObservationView;
use aihack_runtime::{save::SaveDataV1, GameClient, GameSession};
use std::collections::{BTreeSet, HashMap};

fn start(role: Role, seed: u64) -> GameSession {
    let mut game = GameSession::try_new(seed).unwrap();
    assert!(game.submit(C::Wait).accepted);
    assert!(game.submit(C::StartCampaign { role }).accepted);
    game
}
fn give(s: &mut SaveDataV1, kind: I) -> EntityId {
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
    assert!(s.world.entities.set_item_letter(id, letter));
    id
}
fn reload(g: &GameSession) -> GameSession {
    // AttackProfile.name은 serde(skip)이다. 실제 저장 바이트와 공개 관측을 각각 대조한다.
    let bytes = serde_json::to_vec(&g.to_save_data()).unwrap();
    let restored = GameSession::from_save_data(serde_json::from_slice(&bytes).unwrap()).unwrap();
    assert!(serde_json::to_vec(&restored.to_save_data()).unwrap() == bytes);
    assert_eq!(restored.revision(), g.revision());
    assert_eq!(restored.observation(), g.observation());
    restored
}

#[test]
fn catalog_tracks_actual_generated_sources_and_registered_data() {
    let mut sources = HashMap::<I, BTreeSet<String>>::new();
    for role in Role::ALL {
        for seed in [42, 7, 1234, 0] {
            let g = start(role, seed);
            for e in g.world().entities.entities() {
                if let Some((k, data, location, _, _)) = e.item() {
                    assert_eq!(data.kind, k);
                    let source = match location {
                        EntityLocation::Inventory { owner } if owner == g.world().player_id() => {
                            format!("kit {role:?}")
                        }
                        EntityLocation::OnMap { level, .. } => format!(
                            "{:?} {}{}",
                            level.branch,
                            level.depth,
                            if e.item_unpaid() == Some(true) {
                                " shop"
                            } else {
                                ""
                            }
                        ),
                        EntityLocation::InContainer { .. } => "container".to_string(),
                        EntityLocation::Inventory { .. } => "monster".to_string(),
                        EntityLocation::Consumed => continue,
                    };
                    sources.entry(k).or_default().insert(source);
                }
            }
        }
    }
    assert_eq!(I::ALL.len(), 130);
    for &kind in I::ALL {
        let id = kind.toml_id();
        assert_eq!(aihack_content::item_kind_from_id(id).unwrap(), kind);
        let data = aihack_runtime::domain::item::try_item_data(kind).unwrap();
        let src = sources
            .get(&kind)
            .map(|s| s.iter().cloned().collect::<Vec<_>>().join(", "))
            .unwrap_or_default();
        println!(
            "CAT|{id}|{kind:?}|{:?}|{}|{src}",
            data.class,
            kind.requires_kind_identification()
        );
    }
}

#[test]
fn two_wands_share_only_kind_and_zap_does_not_publish_unknown_charges() {
    let mut s = start(Role::Knight, 42).to_save_data();
    let a = give(&mut s, I::WandFire);
    let b = give(&mut s, I::WandFire);
    let scroll = give(&mut s, I::ScrollIdentify);
    s.world.entities.set_item_charges(b, Some(2));
    let mut g = GameSession::from_save_data(s).unwrap();
    let o = g.observation();
    assert_eq!(
        o.inventory.iter().find(|i| i.item == a).unwrap().appearance,
        o.inventory.iter().find(|i| i.item == b).unwrap().appearance
    );
    assert!(g.submit(C::Identify { scroll, target: a }).accepted);
    let o = g.observation();
    let item = |id| o.inventory.iter().find(|i| i.item == id).unwrap();
    assert!(item(a).identified && item(b).identified);
    assert!(item(a).buc_known && item(a).enchant_known);
    assert!(!item(b).buc_known && !item(b).enchant_known);
    let raw = g.submit(C::Zap {
        item: b,
        direction: D::East,
    });
    assert!(raw.accepted);
    assert!(raw.events.iter().any(|e| matches!(
        e,
        GameEvent::WandZapped {
            charges_after: 1,
            ..
        }
    )));
    let g = reload(&g);
    assert_eq!(facts(&g, a).uses, Some(4));
    assert_eq!(facts(&g, b).uses, None);
    let view = LlmObservationView::from(&g.observation());
    assert_eq!(
        view.inventory.iter().find(|i| i.item == b).unwrap().uses,
        None
    );
    let llm = serde_json::to_string(&view).unwrap();
    assert!(!llm.contains("charges_after"), "unappraised charge leaked");
}

#[test]
fn unknown_empty_wand_does_not_disclose_charge_status_via_menu() {
    let mut s = start(Role::Knight, 42).to_save_data();
    let wand = give(&mut s, I::WandFire);
    let charged = GameSession::from_save_data(s.clone()).unwrap();
    s.world.entities.set_item_charges(wand, Some(0));
    let mut empty = GameSession::from_save_data(s).unwrap();
    let zap = C::Zap {
        item: wand,
        direction: D::East,
    };
    assert_eq!(
        empty.observation().legal_actions.contains(&zap),
        charged.observation().legal_actions.contains(&zap)
    );
    let before = empty.to_save_data();
    assert!(!empty.submit(zap).accepted);
    assert_eq!(empty.to_save_data(), before);
}

#[test]
fn suppressed_polymorph_does_not_discover_an_unknown_potion() {
    let mut s = start(Role::Knight, 42).to_save_data();
    let amulet = give(&mut s, I::AmuletUnchanging);
    let potion = give(&mut s, I::PotionPolymorph);
    s.world.entities.set_item_quantity(potion, 2);
    let mut g = GameSession::from_save_data(s).unwrap();
    assert!(g.submit(C::PutOn { item: amulet }).accepted);
    assert!(g.submit(C::Quaff { item: potion }).accepted);
    assert!(!g.world().is_item_identified(I::PotionPolymorph));
    assert_eq!(
        g.world().entities.get(potion).unwrap().item_quantity(),
        Some(1)
    );
    let mut g = reload(&g);
    assert!(
        g.submit(C::TakeOff {
            slot: EquipmentSlot::Amulet
        })
        .accepted
    );
    assert!(g.submit(C::Quaff { item: potion }).accepted);
    assert!(g.world().is_item_identified(I::PotionPolymorph));
}

#[test]
fn pickup_never_merges_differently_eroded_stacks() {
    let mut s = start(Role::Knight, 42).to_save_data();
    let rock = give(&mut s, I::Rock);
    let pos = s
        .world
        .entities
        .actor_location(s.world.player_id)
        .unwrap()
        .1;
    let floor = s
        .world
        .entities
        .spawn_item(
            I::Rock,
            EntityLocation::OnMap {
                level: s.world.current_level,
                pos,
            },
        )
        .unwrap();
    s.world.entities.set_item_erosion(floor, 2);
    let mut g = GameSession::from_save_data(s).unwrap();
    assert!(g.submit(C::Pickup).accepted);
    assert!(g.world().inventory.contains(floor));
    assert_eq!(
        g.world().entities.get(rock).unwrap().item_quantity(),
        Some(1)
    );
}

#[test]
fn splitting_a_projectile_preserves_the_physical_stack() {
    let mut s = start(Role::Knight, 42).to_save_data();
    let rock = give(&mut s, I::Rock);
    s.world.entities.set_item_quantity(rock, 2);
    s.world.entities.set_item_erosion(rock, 1);
    let mut g = GameSession::from_save_data(s).unwrap();
    let result = g.submit(C::Throw {
        item: rock,
        direction: D::East,
    });
    let thrown = result
        .events
        .iter()
        .find_map(|e| match e {
            GameEvent::ItemThrown { item, .. } => Some(*item),
            _ => None,
        })
        .unwrap();
    let g = reload(&g);
    assert_eq!(
        g.world().entities.get(thrown).unwrap().item_erosion(),
        Some(1)
    );
}

use aihack_ai_contract::{BranchId, ItemFacts, LevelId};
fn facts(g: &GameSession, id: EntityId) -> ItemFacts {
    g.observation()
        .inventory
        .into_iter()
        .find(|i| i.item == id)
        .unwrap()
        .facts
        .unwrap()
}

#[test]
fn known_zero_recharge_and_bag_roundtrip_preserve_individual_charges() {
    let mut s = start(Role::Knight, 42).to_save_data();
    let wand = give(&mut s, I::WandMagicMissile);
    let bag = give(&mut s, I::Sack);
    let charge = give(&mut s, I::ScrollCharging);
    s.world.entities.set_item_charges(wand, Some(0));
    s.world.entities.set_item_buc(wand, BucStatus::Cursed);
    let mut g = GameSession::from_save_data(s).unwrap();
    assert_eq!(facts(&g, wand).uses, None);
    assert!(g.submit(C::Read { item: charge }).accepted);
    assert_eq!(facts(&g, wand).uses, Some(3));
    assert_eq!(facts(&g, wand).buc, None);
    let scroll = |game: &GameSession| {
        let mut s = game.to_save_data();
        let id = give(&mut s, I::ScrollIdentify);
        (GameSession::from_save_data(s).unwrap(), id)
    };
    let (mut g, id) = scroll(&g);
    assert!(
        g.submit(C::Identify {
            scroll: id,
            target: wand
        })
        .accepted
    );
    assert_eq!(facts(&g, wand).buc, Some(BucStatus::Cursed));
    let zap = C::Zap {
        item: wand,
        direction: D::East,
    };
    assert!(g.submit(zap).accepted);
    let known = facts(&g, wand);
    assert_eq!(known.uses, Some(2));
    let llm = LlmObservationView::from(&g.observation());
    assert_eq!(
        llm.inventory.iter().find(|i| i.item == wand).unwrap().uses,
        Some(2)
    );
    assert!(
        g.submit(C::ContainerPut {
            container: bag,
            item: wand
        })
        .accepted
    );
    let mut g = reload(&g);
    assert_eq!(
        g.observation()
            .container_items
            .iter()
            .find(|i| i.item == wand)
            .unwrap()
            .facts
            .as_ref(),
        Some(&known)
    );
    assert!(
        g.submit(C::ContainerTake {
            container: bag,
            item: wand
        })
        .accepted
    );
    assert_eq!(facts(&g, wand), known);
    assert!(g.submit(C::Drop { item: wand }).accepted);
    let mut g = reload(&g);
    let obs = g.observation();
    assert_eq!(
        obs.visible_entities
            .iter()
            .find(|e| e.entity == wand)
            .unwrap()
            .facts
            .as_ref(),
        Some(&known)
    );
    assert!(g.submit(C::Pickup).accepted);
    for left in [1, 0] {
        assert!(g.submit(zap).accepted);
        assert_eq!(facts(&g, wand).uses, Some(left));
    }
    let mut g = reload(&g);
    assert!(!g.observation().legal_actions.contains(&zap));
    assert_eq!(facts(&g, wand).uses, Some(0));
    let before = g.to_save_data();
    assert!(!g.submit(zap).accepted);
    assert_eq!(before, g.to_save_data());
}

#[test]
fn cursed_equipment_refuses_replacement_and_erosion_changes_real_ac() {
    let mut s = start(Role::Knight, 42).to_save_data();
    let armor = give(&mut s, I::ArmorLeather);
    let replacement = give(&mut s, I::ArmorChainMail);
    let weapon = give(&mut s, I::Dagger);
    let sword = s.world.inventory.entries[0].item;
    for id in [armor, weapon] {
        s.world.entities.set_item_buc(id, BucStatus::Cursed);
    }
    s.world.entities.set_item_enchantment(armor, 2);
    let good = GameSession::from_save_data(s.clone()).unwrap();
    s.world.entities.set_item_erosion(armor, 1);
    let mut worn = GameSession::from_save_data(s).unwrap();
    let mut good = good;
    assert_eq!(facts(&worn, armor).bonus, None);
    for game in [&mut good, &mut worn] {
        assert!(game.submit(C::Wear { item: armor }).accepted);
        assert!(game.submit(C::Wield { item: weapon }).accepted);
    }
    assert_eq!(
        worn.observation().player.ac,
        good.observation().player.ac + 1
    );
    let mut worn = reload(&worn);
    let k = facts(&worn, armor);
    assert_eq!(
        (k.slot, k.bonus, k.buc, k.erosion),
        (
            Some(EquipmentSlot::Body),
            Some(2),
            Some(BucStatus::Cursed),
            1
        )
    );
    for cmd in [
        C::Wield { item: sword },
        C::Drop { item: weapon },
        C::Wear { item: replacement },
        C::TakeOff {
            slot: EquipmentSlot::Body,
        },
    ] {
        let before = worn.to_save_data();
        assert!(!worn.submit(cmd).accepted, "{cmd:?}");
        assert_eq!(before, worn.to_save_data());
    }
}

#[test]
fn combining_partial_knowledge_in_a_bag_does_not_grant_full_appraisal() {
    let mut s = start(Role::Knight, 42).to_save_data();
    let a = give(&mut s, I::Rock);
    let b = give(&mut s, I::Rock);
    let bag = give(&mut s, I::Sack);
    s.world.entities.set_item_buc_known(a, true);
    s.world.entities.set_item_enchant_known(b, true);
    s.world.entities.set_item_quantity(b, 3);
    let mut g = GameSession::from_save_data(s).unwrap();
    let weight = g.world().carried_weight();
    assert!(
        g.submit(C::ContainerPut {
            container: bag,
            item: b
        })
        .accepted
    );
    assert!(
        g.submit(C::ContainerTake {
            container: bag,
            item: b
        })
        .accepted
    );
    let g = reload(&g);
    let joined = facts(&g, a);
    assert_eq!((joined.quantity, joined.buc, joined.bonus), (4, None, None));
    assert_eq!(weight, g.world().carried_weight());
    assert!(!g.world().inventory.contains(b));
}

#[test]
fn unpaid_floor_price_matches_inventory_and_payment_after_return() {
    let mut s = start(Role::Knight, 42).to_save_data();
    let home = LevelId::new(BranchId::Mines, 1);
    let (id, pos) = s
        .world
        .entities
        .entities()
        .iter()
        .find_map(|e| {
            let (k, _, l, _, _) = e.item()?;
            let (level, pos) = l.map_position()?;
            (e.item_unpaid() == Some(true) && level == home && k == I::ScrollEnchantArmor)
                .then_some((e.id, pos))
        })
        .unwrap();
    s.world.gold = 1000;
    s.world.current_level = home;
    s.world
        .entities
        .set_actor_location(s.world.player_id, home, pos);
    let mut g = GameSession::from_save_data(s).unwrap();
    let obs = g.observation();
    let bill = obs
        .visible_entities
        .iter()
        .find(|e| e.entity == id)
        .unwrap()
        .facts
        .as_ref()
        .unwrap()
        .bill
        .clone()
        .unwrap();
    assert_eq!(bill.origin, home);
    assert!(g.submit(C::Pickup).accepted);
    let carried = facts(&g, id);
    assert_eq!(carried.bill, Some(bill.clone()));
    let total = bill.unit_price * u32::from(carried.quantity);
    assert_eq!(g.observation().player.current_shop_debt, total);
    let mut s = g.to_save_data();
    let other = LevelId::main(2);
    s.world.current_level = other;
    let at = s.world.levels.stairs_up_pos(other).unwrap();
    s.world
        .entities
        .set_actor_location(s.world.player_id, other, at);
    let g = GameSession::from_save_data(s).unwrap();
    assert_eq!(g.observation().player.current_shop_debt, 0);
    assert_eq!(facts(&g, id).bill, Some(bill.clone()));
    let llm = LlmObservationView::from(&g.observation());
    assert_eq!(
        llm.inventory.iter().find(|i| i.item == id).unwrap().bill,
        Some(bill)
    );
    let mut s = reload(&g).to_save_data();
    s.world.current_level = home;
    s.world
        .entities
        .set_actor_location(s.world.player_id, home, pos);
    let mut returned = GameSession::from_save_data(s).unwrap();
    assert!(returned.submit(C::Pay).accepted);
    let paid = reload(&returned);
    assert_eq!(paid.world().gold(), 1000 - total);
    assert_eq!(paid.observation().player.shop_debt, 0);
    assert_eq!(facts(&paid, id).bill, None);
}

#[test]
fn unknown_shop_kinds_do_not_escape_through_ai_or_debug() {
    use aihack_ai_contract::ActionIntent;
    use aihack_llm::{config::LlmRequestKind, service::LlmRequestInput};
    let mut s = start(Role::Knight, 42).to_save_data();
    let id = LevelId::main(2);
    let map = &s.world.levels.get(id).unwrap().map;
    let pos = (0..map.height)
        .flat_map(|y| (0..map.width).map(move |x| Pos { x, y }))
        .find(|&p| map.tile(p) == Ok(aihack_ai_contract::TileKind::Shop))
        .unwrap();
    s.world
        .entities
        .set_actor_location(s.world.player_id, id, pos);
    s.world.current_level = id;
    s.world.gold = 1000;
    let mut g = GameSession::from_save_data(s.clone()).unwrap();
    let obs = g.observation();
    let buy = C::Buy {
        kind: I::PotionCure,
    };
    assert!(obs.legal_actions.contains(&buy));
    let req = LlmRequestInput::from_observation(g.revision(), &obs, LlmRequestKind::Decision);
    assert!(!req
        .action_space
        .commands
        .contains(&ActionIntent::Command(buy)));
    assert!(
        !aihack_tui::tui::render_panels::debug_observation_lines(&obs)
            .join(" ")
            .contains("PotionCure")
    );
    assert!(g.submit(buy).accepted);
    assert!(!reload(&g).world().is_item_identified(I::PotionCure));
    s.world.identified_items.push(I::PotionCure);
    let known = GameSession::from_save_data(s).unwrap();
    assert!(known
        .observation()
        .action_space
        .commands
        .contains(&ActionIntent::Command(buy)));
}
