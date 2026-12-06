use std::collections::HashSet;

use aihack_content::item_unidentified_pool;
use aihack_core::{
    action::{CommandIntent as C, EngravingMethod},
    campaign::{LearnedSpell, Role, SpellKind},
    domain::{
        entity::{ActorKind, EntityLocation, Faction},
        item::{BucStatus, ItemKind},
        monster::MonsterKind,
        tile::TileKind,
    },
    event::GameEvent,
    ids::{BranchId, EntityId, LevelId},
    position::{Direction, Pos},
};
use aihack_runtime::{appearance::appearance_for_kind, save::SaveDataV1, GameSession};
use aihack_tui::tui::{input, labels::collect_auto_labels};

fn start_campaign(seed: u64, role: Role) -> GameSession {
    let mut session = GameSession::try_new(seed).unwrap();
    assert!(session.submit(C::Wait).accepted);
    let outcome = session.submit(C::StartCampaign { role });
    assert!(outcome.accepted, "{:?}", outcome.events);
    session
}

fn park_all_monsters_on(save: &mut SaveDataV1, dest: LevelId) {
    let dest_pos = save
        .world
        .levels
        .stairs_up_pos(dest)
        .or_else(|| save.world.levels.stairs_down_pos(dest))
        .unwrap_or(Pos { x: 2, y: 2 });
    let ids: Vec<EntityId> = save
        .world
        .entities
        .entities()
        .iter()
        .filter_map(|e| {
            let (ActorKind::Monster(_), _, _, _, _, true) = e.actor()? else {
                return None;
            };
            Some(e.id)
        })
        .collect();
    for id in ids {
        save.world.entities.set_actor_location(id, dest, dest_pos);
    }
}

fn find_actor_anywhere(save: &SaveDataV1, mk: MonsterKind) -> (EntityId, LevelId, Pos) {
    save.world
        .entities
        .entities()
        .iter()
        .find_map(|e| {
            let (ActorKind::Monster(kind), _, l, pos, _, true) = e.actor()? else {
                return None;
            };
            (kind == mk).then_some((e.id, l, pos))
        })
        .unwrap_or_else(|| panic!("actor {mk:?} not found in world"))
}

fn adjacent_floor(save: &SaveDataV1, level: LevelId, origin: Pos) -> Pos {
    let map = save.world.levels.map(level).unwrap();
    Direction::ALL
        .into_iter()
        .map(|d| origin.offset(d.delta()))
        .find(|&p| {
            map.tile(p).ok().is_some_and(|t| t.is_movement_passable())
                && save.world.entities.alive_actor_at(level, p).is_none()
        })
        .expect("adjacent passable floor required")
}

fn add_inventory_item(
    save: &mut SaveDataV1,
    kind: ItemKind,
    buc: BucStatus,
    enchant: i8,
    known: bool,
) -> EntityId {
    let owner = save.world.player_id;
    let id = save
        .world
        .entities
        .spawn_item(kind, EntityLocation::Inventory { owner })
        .unwrap();
    save.world.entities.set_item_buc(id, buc);
    save.world.entities.set_item_enchantment(id, enchant);
    save.world.entities.set_item_buc_known(id, known);
    save.world.entities.set_item_enchant_known(id, known);
    let letter = save
        .world
        .inventory
        .add_existing_with_next_letter(id)
        .unwrap();
    save.world.entities.set_item_letter(id, letter);
    id
}

fn clear_inventory(save: &mut SaveDataV1) {
    let ids: Vec<EntityId> = save
        .world
        .inventory
        .entries
        .iter()
        .map(|e| e.item)
        .collect();
    for id in ids {
        save.world.inventory.remove(id);
        save.world
            .entities
            .set_item_location(id, EntityLocation::Consumed);
    }
}

#[test]
fn a38_dbg_f010_turn0_starting_gear_identified_no_question_marks_across_all_roles() {
    for role in Role::ALL {
        let sess = start_campaign(42, role);
        let obs = sess.observation();
        assert!(
            !obs.inventory.is_empty(),
            "{role:?} must start with non-empty inventory"
        );
        for item in &obs.inventory {
            assert!(
                item.identified,
                "{role:?} turn-0 starting item {:?} must be identified",
                item.kind
            );
            assert!(
                item.appearance.is_none(),
                "{role:?} turn-0 starting item {:?} must not show randomized appearance",
                item.kind
            );
        }
        let ctas = input::inventory_panel_ctas(&obs);
        assert!(
            ctas.iter().all(|c| !c.label.ends_with(" ?")),
            "{role:?} turn-0 TUI inventory must not append ' ?': {:?}",
            ctas.iter().map(|c| &c.label).collect::<Vec<_>>()
        );
        let labels = collect_auto_labels(&obs, 0);
        assert!(
            labels.iter().all(|l| l.text != "[? item]"),
            "{role:?} turn-0 auto labels must not show '[? item]'"
        );
    }

    // Non-pooled dungeon loot has identified == true (no " ?"), while unknown BUC/enchant stays hidden.
    let mut save = start_campaign(42, Role::Knight).to_save_data();
    let dungeon_sword = add_inventory_item(
        &mut save,
        ItemKind::ShortSword,
        BucStatus::Blessed,
        2,
        false,
    );
    let dungeon_water = add_inventory_item(
        &mut save,
        ItemKind::PotionWater,
        BucStatus::Blessed,
        0,
        false,
    );
    let sess = GameSession::from_save_data(save).unwrap();
    let obs = sess.observation();
    let sword_obs = obs
        .inventory
        .iter()
        .find(|i| i.item == dungeon_sword)
        .unwrap();
    assert!(sword_obs.identified);
    assert!(!sword_obs.buc_known);
    assert!(!sword_obs.enchant_known);
    assert_eq!(sword_obs.buc, BucStatus::Uncursed);
    assert_eq!(sword_obs.enchantment, 0);
    let water_obs = obs
        .inventory
        .iter()
        .find(|i| i.item == dungeon_water)
        .unwrap();
    assert!(water_obs.identified);
    assert!(!water_obs.buc_known);
    assert_eq!(water_obs.buc, BucStatus::Uncursed);
    let ctas = input::inventory_panel_ctas(&obs);
    assert!(ctas.iter().all(|c| !c.label.ends_with(" ?")));
    assert!(collect_auto_labels(&obs, 0)
        .iter()
        .all(|l| l.text != "[? item]"));

    // Legacy mode also identifies non-pooled gear while keeping pooled potions unidentified.
    let legacy_obs = GameSession::new_for_playing(42).observation();
    for item in &legacy_obs.inventory {
        assert_eq!(
            item.identified,
            !item.kind.requires_kind_identification(),
            "legacy item {:?} identified mismatch",
            item.kind
        );
    }
}

#[test]
fn a38_dbg_f010_five_identify_paths_skip_plain_gear_and_prioritize_pooled_magic() {
    // 1) observation.rs Identify legals & 2) items.rs untargeted ScrollIdentify
    let mut save = start_campaign(42, Role::Cleric).to_save_data();
    park_all_monsters_on(&mut save, LevelId::main(6));
    let start_scroll = save
        .world
        .inventory
        .entries
        .iter()
        .find(|e| {
            save.world
                .entities
                .item_data(e.item)
                .is_some_and(|d| d.kind == ItemKind::ScrollIdentify)
        })
        .expect("Cleric starts with ScrollIdentify")
        .item;
    // Starting plain gear (Mace) must already be identified & appraised.
    let start_mace = save
        .world
        .inventory
        .entries
        .iter()
        .find(|e| {
            save.world
                .entities
                .item_data(e.item)
                .is_some_and(|d| d.kind == ItemKind::Mace)
        })
        .unwrap()
        .item;
    let artifact_amulet =
        add_inventory_item(&mut save, ItemKind::AmuletEsp, BucStatus::Uncursed, 0, true);
    save.world
        .entities
        .set_item_artifact_id(artifact_amulet, Some("eye_of_the_aethiopica".to_owned()));
    save.world
        .generated_artifacts
        .insert("eye_of_the_aethiopica".to_owned());
    let unappraised_sword = add_inventory_item(
        &mut save,
        ItemKind::ShortSword,
        BucStatus::Blessed,
        1,
        false,
    );
    let second_scroll = add_inventory_item(
        &mut save,
        ItemKind::ScrollIdentify,
        BucStatus::Uncursed,
        0,
        true,
    );
    let mystery_potion = add_inventory_item(
        &mut save,
        ItemKind::PotionSpeed,
        BucStatus::Uncursed,
        0,
        false,
    );

    let mut sess = GameSession::from_save_data(save).unwrap();
    let obs = sess.observation();
    let id_targets: Vec<EntityId> = obs
        .legal_actions
        .iter()
        .filter_map(|c| match *c {
            C::Identify { scroll, target } if scroll == start_scroll => Some(target),
            _ => None,
        })
        .collect();
    assert!(!id_targets.contains(&start_mace));
    assert!(!id_targets.contains(&artifact_amulet));
    assert_eq!(id_targets.first().copied(), Some(mystery_potion));
    assert!(id_targets.contains(&unappraised_sword));

    // Untargeted Read on ScrollIdentify must skip Mace, Artifact, and ShortSword to pick mystery_potion first.
    let read1 = sess.submit(C::Read { item: start_scroll });
    assert!(read1.accepted, "{:?}", read1.events);
    assert!(read1
        .events
        .iter()
        .any(|e| matches!(e, GameEvent::ItemIdentified { item, .. } if *item == mystery_potion)));
    assert!(sess.world().is_item_identified(ItemKind::PotionSpeed));

    // Once pooled magic items are identified, a second ScrollIdentify falls back to appraising ShortSword.
    let read2 = sess.submit(C::Read {
        item: second_scroll,
    });
    assert!(read2.accepted, "{:?}", read2.events);
    assert!(read2.events.iter().any(
        |e| matches!(e, GameEvent::ItemIdentified { item, .. } if *item == unappraised_sword)
    ));
    assert_eq!(
        sess.world()
            .entities()
            .get(unappraised_sword)
            .and_then(|e| e.item_buc_known()),
        Some(true)
    );

    // 3) spells.rs IdentifySpell
    let mut sp_save = start_campaign(42, Role::Wizard).to_save_data();
    park_all_monsters_on(&mut sp_save, LevelId::main(6));
    sp_save.world.learned_spells.push(LearnedSpell {
        spell: SpellKind::IdentifySpell,
        learned_at_turn: 0,
    });
    sp_save.world.mp = sp_save.world.max_mp;
    let sp_art = add_inventory_item(
        &mut sp_save,
        ItemKind::AmuletReflection,
        BucStatus::Uncursed,
        0,
        true,
    );
    sp_save
        .world
        .entities
        .set_item_artifact_id(sp_art, Some("magic_mirror_of_merlin".to_owned()));
    sp_save
        .world
        .generated_artifacts
        .insert("magic_mirror_of_merlin".to_owned());
    let _sp_sword = add_inventory_item(
        &mut sp_save,
        ItemKind::ShortSword,
        BucStatus::Uncursed,
        1,
        false,
    );
    let sp_ring = add_inventory_item(
        &mut sp_save,
        ItemKind::RingInvisibility,
        BucStatus::Uncursed,
        0,
        false,
    );
    let mut sp_sess = GameSession::from_save_data(sp_save).unwrap();
    let cast = sp_sess.submit(C::Cast {
        spell: SpellKind::IdentifySpell,
        direction: None,
    });
    assert!(cast.accepted, "{:?}", cast.events);
    assert!(sp_sess
        .world()
        .is_item_identified(ItemKind::RingInvisibility));
    assert!(cast
        .events
        .iter()
        .any(|e| matches!(e, GameEvent::ItemIdentified { item, .. } if *item == sp_ring)));

    // 4a) npc.rs Temple Priest donation prioritizes pooled magic over unappraised gear & heals when all known.
    let mut priest_save = start_campaign(42, Role::Knight).to_save_data();
    let (_, priest_level, priest_pos) =
        find_actor_anywhere(&priest_save, MonsterKind::TemplePriest);
    let stand = adjacent_floor(&priest_save, priest_level, priest_pos);
    priest_save.world.current_level = priest_level;
    priest_save
        .world
        .entities
        .set_actor_location(priest_save.world.player_id, priest_level, stand);
    priest_save.world.gold = 500;
    let _priest_sword = add_inventory_item(
        &mut priest_save,
        ItemKind::ShortSword,
        BucStatus::Uncursed,
        1,
        false,
    );
    let _priest_pot = add_inventory_item(
        &mut priest_save,
        ItemKind::PotionSpeed,
        BucStatus::Uncursed,
        0,
        false,
    );
    let mut priest_sess = GameSession::from_save_data(priest_save).unwrap();
    let donate = priest_sess.submit(C::Pay);
    assert!(donate.accepted, "{:?}", donate.events);
    assert!(priest_sess
        .world()
        .is_item_identified(ItemKind::PotionSpeed));

    // When only fully-known starting gear is held, priest heals instead of wasting identify on plain gear.
    let mut heal_save = start_campaign(42, Role::Knight).to_save_data();
    let (_, priest_level2, priest_pos2) =
        find_actor_anywhere(&heal_save, MonsterKind::TemplePriest);
    let stand2 = adjacent_floor(&heal_save, priest_level2, priest_pos2);
    heal_save.world.current_level = priest_level2;
    heal_save
        .world
        .entities
        .set_actor_location(heal_save.world.player_id, priest_level2, stand2);
    heal_save.world.gold = 500;
    let pid = heal_save.world.player_id;
    heal_save.world.entities.actor_stats_mut(pid).unwrap().hp = 5;
    let mut heal_sess = GameSession::from_save_data(heal_save).unwrap();
    let donate2 = heal_sess.submit(C::Pay);
    assert!(donate2.accepted, "{:?}", donate2.events);
    assert!(donate2
        .events
        .iter()
        .any(|e| matches!(e, GameEvent::EntityHealed { .. })));

    // 4b) npc.rs Oracle consultation prioritizes pooled magic over unappraised gear.
    let mut oracle_save = start_campaign(42, Role::Knight).to_save_data();
    let (_, oracle_level, oracle_pos) = find_actor_anywhere(&oracle_save, MonsterKind::Oracle);
    let o_stand = adjacent_floor(&oracle_save, oracle_level, oracle_pos);
    oracle_save.world.current_level = oracle_level;
    oracle_save.world.entities.set_actor_location(
        oracle_save.world.player_id,
        oracle_level,
        o_stand,
    );
    oracle_save.world.gold = 500;
    let _oracle_sword = add_inventory_item(
        &mut oracle_save,
        ItemKind::ShortSword,
        BucStatus::Uncursed,
        1,
        false,
    );
    let _oracle_ring = add_inventory_item(
        &mut oracle_save,
        ItemKind::RingConflict,
        BucStatus::Uncursed,
        0,
        false,
    );
    let mut oracle_sess = GameSession::from_save_data(oracle_save).unwrap();
    let consult = oracle_sess.submit(C::Pay);
    assert!(consult.accepted, "{:?}", consult.events);
    assert!(oracle_sess
        .world()
        .is_item_identified(ItemKind::RingConflict));

    // 5) terrain.rs Fountain water nymph prioritizes pooled magic over plain/unappraised gear.
    let mut hit_nymph = false;
    for seed in 1_u64..80 {
        let mut f_save = start_campaign(seed, Role::Knight).to_save_data();
        park_all_monsters_on(&mut f_save, LevelId::main(6));
        let (flevel, fpos) = f_save
            .world
            .levels
            .levels
            .iter()
            .find_map(|level| {
                for y in 0..level.map.height {
                    for x in 0..level.map.width {
                        let pos = Pos { x, y };
                        if level.map.tile(pos).ok() == Some(TileKind::Fountain) {
                            return Some((level.id, pos));
                        }
                    }
                }
                None
            })
            .expect("campaign must have at least one fountain tile");
        f_save.world.current_level = flevel;
        f_save
            .world
            .entities
            .set_actor_location(f_save.world.player_id, flevel, fpos);
        let _f_sword = add_inventory_item(
            &mut f_save,
            ItemKind::ShortSword,
            BucStatus::Uncursed,
            1,
            false,
        );
        let _f_pot = add_inventory_item(
            &mut f_save,
            ItemKind::PotionSpeed,
            BucStatus::Uncursed,
            0,
            false,
        );
        let mut f_sess = GameSession::from_save_data(f_save).unwrap();
        let drink = f_sess.submit(C::Drink);
        assert!(drink.accepted);
        if drink
            .events
            .iter()
            .any(|e| matches!(e, GameEvent::Message { text, .. } if text.contains("water nymph")))
        {
            assert!(
                f_sess.world().is_item_identified(ItemKind::PotionSpeed),
                "water nymph must prioritize unidentified pooled potion over plain/unappraised weapon"
            );
            hit_nymph = true;
            break;
        }
    }
    assert!(
        hit_nymph,
        "expected at least one seed to trigger fountain water nymph"
    );
}

#[test]
fn a38_dbg_f010_wand_fire_and_magic_missile_masked_then_auto_identified_on_zap() {
    assert!(ItemKind::WandFire.requires_kind_identification());
    assert!(ItemKind::WandMagicMissile.requires_kind_identification());
    assert_eq!(item_unidentified_pool(ItemKind::WandFire), Some("wand"));
    assert_eq!(
        item_unidentified_pool(ItemKind::WandMagicMissile),
        Some("wand")
    );

    // All 18 wands must map to 18 unique non-colliding appearances.
    let mut wand_apps = HashSet::new();
    let mut wand_count = 0usize;
    for &kind in ItemKind::ALL {
        if item_unidentified_pool(kind) == Some("wand") {
            wand_count += 1;
            let app = appearance_for_kind(42, kind).expect("wand appearance");
            assert!(wand_apps.insert(app), "duplicate wand appearance: {app}");
        }
    }
    assert_eq!(wand_count, 18);

    // Knight does not start with WandFire or WandMagicMissile -> both masked until zapped.
    let mut save = start_campaign(42, Role::Knight).to_save_data();
    park_all_monsters_on(&mut save, LevelId::main(6));
    let w_fire = add_inventory_item(&mut save, ItemKind::WandFire, BucStatus::Uncursed, 0, false);
    let w_mm = add_inventory_item(
        &mut save,
        ItemKind::WandMagicMissile,
        BucStatus::Uncursed,
        0,
        false,
    );
    let mut sess = GameSession::from_save_data(save).unwrap();
    let obs = sess.observation();

    let fire_obs = obs.inventory.iter().find(|i| i.item == w_fire).unwrap();
    assert!(!fire_obs.identified);
    assert_eq!(
        fire_obs.appearance.as_deref(),
        appearance_for_kind(42, ItemKind::WandFire)
    );
    assert_eq!(fire_obs.name, fire_obs.appearance);
    assert_ne!(fire_obs.name.as_deref(), Some("wand of fire"));
    // SEC-F002 preserved: unidentified WandFire cannot expose Engrave legal action.
    assert!(!obs.legal_actions.iter().any(|c| matches!(
        c,
        C::Engrave {
            method: EngravingMethod::Item(id),
            ..
        } if *id == w_fire
    )));

    let mm_obs = obs.inventory.iter().find(|i| i.item == w_mm).unwrap();
    assert!(!mm_obs.identified);
    assert_eq!(
        mm_obs.appearance.as_deref(),
        appearance_for_kind(42, ItemKind::WandMagicMissile)
    );
    assert_eq!(mm_obs.name, mm_obs.appearance);

    // Zapping WandFire auto-identifies it and enables Engrave.
    let zap_fire = sess.submit(C::Zap {
        item: w_fire,
        direction: Direction::East,
    });
    assert!(zap_fire.accepted, "{:?}", zap_fire.events);
    assert!(sess.world().is_item_identified(ItemKind::WandFire));
    let after_fire = sess.observation();
    let fire_after_obs = after_fire
        .inventory
        .iter()
        .find(|i| i.item == w_fire)
        .unwrap();
    assert!(fire_after_obs.identified);
    assert!(fire_after_obs.appearance.is_none());
    assert_eq!(fire_after_obs.name.as_deref(), Some("wand of fire"));
    assert!(after_fire.legal_actions.iter().any(|c| matches!(
        c,
        C::Engrave {
            method: EngravingMethod::Item(id),
            ..
        } if *id == w_fire
    )));

    // Zapping WandMagicMissile auto-identifies it too.
    let zap_mm = sess.submit(C::Zap {
        item: w_mm,
        direction: Direction::East,
    });
    assert!(zap_mm.accepted, "{:?}", zap_mm.events);
    assert!(sess.world().is_item_identified(ItemKind::WandMagicMissile));
    let after_mm = sess.observation();
    let mm_after_obs = after_mm.inventory.iter().find(|i| i.item == w_mm).unwrap();
    assert!(mm_after_obs.identified);
    assert!(mm_after_obs.appearance.is_none());
}

#[test]
fn a38_dbg_f010_quest_amulet_artifact_identified_without_appearance() {
    let mut save = start_campaign(42, Role::Knight).to_save_data();
    park_all_monsters_on(&mut save, LevelId::main(6));
    let main1 = LevelId::main(1);
    let ppos = save
        .world
        .entities
        .actor_location(save.world.player_id)
        .unwrap()
        .1;

    // Ensure AmuletEsp & AmuletReflection are NOT in identified_items.
    save.world
        .identified_items
        .retain(|k| !matches!(k, ItemKind::AmuletEsp | ItemKind::AmuletReflection));

    // Inventory quest artifact (AmuletEsp base)
    let inv_art = add_inventory_item(&mut save, ItemKind::AmuletEsp, BucStatus::Uncursed, 0, true);
    save.world
        .entities
        .set_item_artifact_id(inv_art, Some("eye_of_the_aethiopica".to_owned()));
    save.world
        .generated_artifacts
        .insert("eye_of_the_aethiopica".to_owned());

    // Relocate the naturally-spawned Knight quest artifact (AmuletReflection base) onto Main 1 floor.
    let floor_art = save
        .world
        .entities
        .entities()
        .iter()
        .find(|e| e.item_artifact_id() == Some("magic_mirror_of_merlin"))
        .expect("Knight campaign must spawn magic_mirror_of_merlin")
        .id;
    save.world.entities.set_item_location(
        floor_art,
        EntityLocation::OnMap {
            level: main1,
            pos: ppos,
        },
    );

    let sess = GameSession::from_save_data(save).unwrap();
    let obs = sess.observation();

    let inv_obs = obs.inventory.iter().find(|i| i.item == inv_art).unwrap();
    assert!(inv_obs.identified);
    assert!(inv_obs.appearance.is_none());
    assert_eq!(inv_obs.name.as_deref(), Some("Eye of the Aethiopica"));
    assert!(input::inventory_panel_ctas(&obs)
        .iter()
        .all(|c| !c.label.ends_with(" ?")));
    assert!(collect_auto_labels(&obs, 0)
        .iter()
        .all(|l| l.text != "[? item]"));

    let floor_obs = obs
        .visible_entities
        .iter()
        .find(|e| e.entity == floor_art)
        .unwrap();
    assert!(floor_obs.appearance.is_none());
    assert_eq!(floor_obs.name.as_deref(), Some("Magic Mirror of Merlin"));
}

#[test]
fn a38_sec_f005_scroll_level_teleport_shop_theft_and_sokoban_guard() {
    // 1) Leaving Main 2 via ScrollLevelTeleport while owing shop debt turns shopkeeper Hostile.
    let mut save = start_campaign(42, Role::Knight).to_save_data();
    let main2 = LevelId::main(2);
    let shopkeeper_id = save
        .world
        .entities
        .entities()
        .iter()
        .find_map(|e| {
            let (ActorKind::Monster(MonsterKind::Shopkeeper), _, l, _, _, true) = e.actor()? else {
                return None;
            };
            (l == main2).then_some(e.id)
        })
        .expect("Main 2 must have shopkeeper");
    let (unpaid_id, unpaid_pos) = save
        .world
        .entities
        .entities()
        .iter()
        .find_map(|e| {
            let (_, _, EntityLocation::OnMap { level, pos }, _, _) = e.item()? else {
                return None;
            };
            (level == main2 && e.item_unpaid() == Some(true)).then_some((e.id, pos))
        })
        .expect("Main 2 must have unpaid shop stock");
    save.world.current_level = main2;
    save.world
        .entities
        .set_actor_location(save.world.player_id, main2, unpaid_pos);
    let scroll = add_inventory_item(
        &mut save,
        ItemKind::ScrollLevelTeleport,
        BucStatus::Uncursed,
        0,
        true,
    );
    let mut sess = GameSession::from_save_data(save).unwrap();
    let pick = sess.submit(C::Pickup);
    assert!(pick.accepted, "{:?}", pick.events);
    assert!(sess.world().inventory().contains(unpaid_id));
    assert!(sess.observation().player.current_shop_debt > 0);
    assert_eq!(
        sess.observation().player.current_shop_debt,
        sess.observation().player.shop_debt
    );

    let tp = sess.submit(C::Read { item: scroll });
    assert!(tp.accepted, "{:?}", tp.events);
    assert_ne!(sess.world().current_level(), main2);
    assert!(tp
        .events
        .iter()
        .any(|e| matches!(e, GameEvent::LevelChanged { from, .. } if *from == main2)));
    assert!(tp.events.iter().any(|e| {
        matches!(e, GameEvent::Message { text, .. } if text.contains("Stop, thief!"))
    }));
    let sk_faction = sess
        .world()
        .entities()
        .get(shopkeeper_id)
        .and_then(|e| e.actor())
        .map(|(_, f, _, _, _, _)| f);
    assert_eq!(sk_faction, Some(Faction::Hostile));

    // 2) Reading ScrollLevelTeleport inside Sokoban is blocked and consumes the scroll without skipping floors.
    let mut sok_save = start_campaign(42, Role::Archeologist).to_save_data();
    let sok1 = LevelId::new(BranchId::Sokoban, 1);
    let sok1_pos = sok_save.world.levels.stairs_up_pos(sok1).unwrap();
    sok_save.world.current_level = sok1;
    sok_save
        .world
        .entities
        .set_actor_location(sok_save.world.player_id, sok1, sok1_pos);
    let sok_scroll = add_inventory_item(
        &mut sok_save,
        ItemKind::ScrollLevelTeleport,
        BucStatus::Uncursed,
        0,
        true,
    );
    let mut sok_sess = GameSession::from_save_data(sok_save).unwrap();
    let sok_tp = sok_sess.submit(C::Read { item: sok_scroll });
    assert!(sok_tp.accepted, "{:?}", sok_tp.events);
    assert_eq!(sok_sess.world().current_level(), sok1);
    assert!(!sok_sess.world().inventory().contains(sok_scroll));
    assert!(!sok_tp
        .events
        .iter()
        .any(|e| matches!(e, GameEvent::LevelChanged { .. })));
    assert!(sok_tp
        .events
        .iter()
        .any(|e| { matches!(e, GameEvent::Message { text, .. } if text.contains("Sokoban")) }));
}

#[test]
fn a38_sec_f005_turn_gt_0_potion_gain_level_requires_consumed_evidence() {
    // Negative: Turn >= 9 tampered SaveV4 with unconsumed PotionGainLevel + identified_items entry must be rejected.
    let mut forged = start_campaign(42, Role::Mage).to_save_data();
    forged.turn = 20;
    let ppos = forged
        .world
        .entities
        .actor_location(forged.world.player_id)
        .unwrap()
        .1;
    forged
        .world
        .entities
        .spawn_item(
            ItemKind::PotionGainLevel,
            EntityLocation::OnMap {
                level: LevelId::main(1),
                pos: ppos,
            },
        )
        .unwrap();
    if !forged
        .world
        .identified_items
        .contains(&ItemKind::PotionGainLevel)
    {
        forged
            .world
            .identified_items
            .push(ItemKind::PotionGainLevel);
    }
    let camp = forged.world.campaign.as_mut().unwrap();
    camp.xp = 180;
    let max_hp = camp.max_hp();
    let max_mp = camp.max_mp();
    let hit = camp.hit_bonus();
    let dmg = camp.damage_bonus();
    forged.world.max_mp = max_mp;
    forged.world.mp = max_mp;
    let stats = forged
        .world
        .entities
        .actor_stats_mut(forged.world.player_id)
        .unwrap();
    stats.max_hp = max_hp;
    stats.hp = max_hp;
    stats.hit_bonus = hit;
    stats.damage_bonus = dmg;
    assert!(
        GameSession::from_save_data(forged).is_err(),
        "unconsumed PotionGainLevel cannot unlock Turn>0 XP progression budget"
    );

    // Positive: Legitimately quaffed PotionGainLevel becomes Consumed and passes SaveV4 roundtrip.
    let mut legit_save = start_campaign(42, Role::Mage).to_save_data();
    park_all_monsters_on(&mut legit_save, LevelId::main(6));
    clear_inventory(&mut legit_save);
    let pot = add_inventory_item(
        &mut legit_save,
        ItemKind::PotionGainLevel,
        BucStatus::Uncursed,
        0,
        false,
    );
    let mut legit = GameSession::from_save_data(legit_save).unwrap();
    let quaff = legit.submit(C::Quaff { item: pot });
    assert!(quaff.accepted, "{:?}", quaff.events);
    assert_eq!(legit.world().campaign.unwrap().xp, 20);
    assert!(GameSession::from_save_data(legit.to_save_data()).is_ok());
}
