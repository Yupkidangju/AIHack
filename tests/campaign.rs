use aihack_core::action::CommandIntent as C;
use aihack_core::campaign::{CampaignState, Role};
use aihack_core::ids::EntityId;
use aihack_runtime::GameSession;

fn start(seed: u64, role: Role) -> GameSession {
    let mut session = GameSession::try_new(seed).unwrap();
    assert!(session.submit(C::Wait).accepted);
    let outcome = session.submit(C::StartCampaign { role });
    assert!(outcome.accepted, "{:?}", outcome.events);
    assert!(!outcome.turn_advanced);
    session
}

#[test]
fn selected_role_bootstraps_real_campaign_and_v2_save() {
    for role in [Role::Knight, Role::Scout, Role::Mage, Role::Cleric] {
        let session = start(42, role);
        assert_eq!(session.world().campaign.unwrap().role, role);
        assert_eq!(session.observation().player.max_hp, role.base_hp());
        assert_eq!(session.world().levels.len(), 24);
        let save = session.to_save_data();
        assert_eq!(
            save.schema_version,
            aihack_core::save::SAVE_SCHEMA_VERSION_V4
        );
        let restored = GameSession::from_save_data(save).unwrap();
        assert_eq!(
            session.snapshot().stable_hash(),
            restored.snapshot().stable_hash()
        );
    }
}

#[test]
fn roles_and_level_thresholds_are_bounded_and_distinct() {
    assert!(Role::Knight.base_hp() > Role::Cleric.base_hp());
    assert!(Role::Cleric.base_hp() > Role::Scout.base_hp());
    assert!(Role::Scout.base_hp() > Role::Mage.base_hp());
    assert!(Role::Scout.base_hit() > Role::Knight.base_hit());
    assert_eq!(Role::Cleric.base_hp(), 24);
    assert_eq!(Role::Cleric.base_hit(), 3);
    assert_eq!(Role::Cleric.base_damage(), 1);
    for (xp, level) in [(0, 1), (19, 1), (20, 2), (179, 9), (180, 10)] {
        let mut state = CampaignState::new(Role::Knight, EntityId(1));
        state.xp = xp;
        assert_eq!(state.level(), level);
    }
}

#[test]
fn quest_amulet_has_no_consumable_or_equipment_effect() {
    let data = aihack_content::item_data_from_registry(
        aihack_core::domain::item::ItemKind::AmuletAscension,
        aihack_content::registry().unwrap(),
    )
    .unwrap();
    assert_eq!(data.glyph, '"');
    assert!(data.attack_profile.is_none() && data.consumable_effect.is_none());
    assert!(data.wand_effect.is_none() && data.max_charges.is_none());
}

#[test]
fn player_kills_produce_xp_and_growth_is_consumed_by_actor_stats() {
    use aihack_core::{domain::entity::ActorKind, position::Direction};
    let mut session = start(42, Role::Knight);
    let monsters: Vec<_> = session
        .world()
        .entities
        .entities()
        .iter()
        .filter(|e| matches!(e.actor_kind(), Some(ActorKind::Monster(_))))
        .take(2)
        .map(|e| e.id)
        .collect();
    for id in monsters {
        let mut save = session.to_save_data();
        let (level, pos) = save.world.entities.actor_location(id).unwrap();
        save.world.current_level = level;
        save.world.entities.set_actor_location(
            save.world.player_id,
            level,
            aihack_core::position::Pos {
                x: pos.x - 1,
                y: pos.y,
            },
        );
        save.world.entities.actor_stats_mut(id).unwrap().hp = 1;
        session = GameSession::from_save_data(save).unwrap();
        for _ in 0..20 {
            if !session.world().entities.get(id).unwrap().is_alive_actor() {
                break;
            }
            assert!(session.submit(C::Move(Direction::East)).accepted);
        }
        assert!(!session.world().entities.get(id).unwrap().is_alive_actor());
    }
    let campaign = session.world().campaign.unwrap();
    assert_eq!(campaign.level(), 2);
    let stats = session
        .world()
        .entities
        .actor_stats(session.world().player_id)
        .unwrap();
    assert_eq!(stats.max_hp, 33);
    assert_eq!(stats.hit_bonus, 5);
    assert_eq!(stats.damage_bonus, 3);
    GameSession::from_save_data(session.to_save_data()).unwrap();
    let target = session
        .world()
        .entities
        .entities()
        .iter()
        .find(|entity| {
            matches!(entity.actor_kind(), Some(ActorKind::Monster(_))) && entity.is_alive_actor()
        })
        .unwrap()
        .id;
    let mut high = session.to_save_data();
    let (level, pos) = high.world.entities.actor_location(target).unwrap();
    high.world.current_level = level;
    high.world.entities.set_actor_location(
        high.world.player_id,
        level,
        aihack_core::position::Pos {
            x: pos.x - 1,
            y: pos.y,
        },
    );
    let mut low = high.clone();
    low.world.campaign.as_mut().unwrap().xp = 0;
    let stats = low
        .world
        .entities
        .actor_stats_mut(low.world.player_id)
        .unwrap();
    stats.max_hp = 28;
    stats.hp = stats.hp.min(28);
    stats.hit_bonus = 4;
    stats.damage_bonus = 2;
    low.world.max_mp = Role::Knight.base_mp();
    low.world.mp = low.world.mp.min(low.world.max_mp);
    let mut high = GameSession::from_save_data(high).unwrap();
    let mut low = GameSession::from_save_data(low).unwrap();
    let attack_roll = |outcome: aihack_core::turn::TurnOutcome| {
        outcome
            .events
            .into_iter()
            .find_map(|event| {
                if let aihack_core::event::GameEvent::AttackResolved { attack_roll, .. } = event {
                    Some(attack_roll)
                } else {
                    None
                }
            })
            .unwrap()
    };
    assert_eq!(
        attack_roll(high.submit(C::Move(Direction::East))),
        attack_roll(low.submit(C::Move(Direction::East))) + 1
    );
}

#[test]
fn forged_campaign_growth_and_goal_identity_are_rejected() {
    let session = start(42, Role::Knight);
    let mut save = session.to_save_data();
    save.world.campaign.as_mut().unwrap().xp = 181;
    assert!(GameSession::from_save_data(save).is_err());
    let mut save = session.to_save_data();
    save.world.campaign.as_mut().unwrap().amulet = save.world.player_id;
    assert!(GameSession::from_save_data(save).is_err());
}

#[test]
fn early_ascension_and_forged_victory_are_rejected() {
    let mut session = start(42, Role::Knight);
    let before = session.snapshot().stable_hash();
    assert!(!session.submit(C::Ascend).accepted);
    assert_eq!(session.snapshot().stable_hash(), before);
    let mut save = session.to_save_data();
    save.run_state = aihack_core::run_state::RunState::Victory { final_score: 10000 };
    assert!(GameSession::from_save_data(save).is_err());
}

fn route(
    session: &GameSession,
    target: aihack_core::position::Pos,
) -> Vec<aihack_core::position::Direction> {
    use aihack_core::{
        domain::{entity::ActorKind, monster::MonsterKind, tile::TileKind},
        position::Direction,
    };
    use std::collections::{HashMap, VecDeque};
    let origin = session.world().player_pos();
    let mut seen = HashMap::new();
    let mut queue = VecDeque::from([origin]);
    seen.insert(origin, None);
    while let Some(pos) = queue.pop_front() {
        if pos == target {
            break;
        }
        for dir in [
            Direction::North,
            Direction::East,
            Direction::South,
            Direction::West,
        ] {
            let next = pos.offset(dir.delta());
            let floating_eye_blocking = next != target
                && session
                    .world()
                    .entities()
                    .alive_hostile_at(session.world().current_level(), next)
                    .and_then(|id| session.world().entities().get(id))
                    .is_some_and(|e| {
                        e.actor_kind() == Some(ActorKind::Monster(MonsterKind::FloatingEye))
                    });
            if !floating_eye_blocking
                && matches!(
                    session.world().current_map().tile(next),
                    Ok(TileKind::Floor
                        | TileKind::Shop
                        | TileKind::Altar
                        | TileKind::Fountain
                        | TileKind::DryFountain
                        | TileKind::Sink
                        | TileKind::StairsUp
                        | TileKind::StairsDown
                        | TileKind::MagicPortal
                        | TileKind::Door(_)
                        | TileKind::HiddenDoor
                        | TileKind::Trap(_)
                        | TileKind::HiddenTrap(_))
                )
                && !seen.contains_key(&next)
            {
                seen.insert(next, Some((pos, dir)));
                queue.push_back(next);
            }
        }
    }
    assert!(seen.contains_key(&target), "target must be reachable");
    let mut path = Vec::new();
    let mut pos = target;
    while let Some((prev, dir)) = seen[&pos] {
        path.push(dir);
        pos = prev;
    }
    path.reverse();
    path
}

fn walk(session: &mut GameSession, target: aihack_core::position::Pos) {
    use aihack_core::{
        campaign::SpellKind,
        domain::{
            entity::ActorKind,
            item::ItemKind,
            monster::MonsterKind,
            tile::{DoorState, TileKind},
        },
        position::Direction,
    };
    'walk_step: for _ in 0..2000 {
        let observation = session.observation();
        assert!(
            session.world().player_alive(),
            "player died at {:?} pos={:?} turn={} hp={}/{} pois={} cause={:?}",
            session.world().current_level(),
            observation.player_pos,
            session.turn(),
            observation.player.hp,
            observation.player.max_hp,
            observation.player.poison_turns,
            session.world().last_death_cause
        );
        if observation.player.paralysis_turns > 0 {
            assert!(session.submit(C::Wait).accepted);
            continue;
        }
        if session.world().player_pos() == target {
            return;
        }
        if observation.player.hunger < 180 {
            if let Some(ration) = observation
                .inventory
                .iter()
                .find(|i| matches!(i.kind, ItemKind::FoodRation | ItemKind::FoodLembasWafer))
            {
                assert!(session.submit(C::Eat { item: ration.item }).accepted);
                continue;
            }
        }
        if observation.player.poison_turns > 0 {
            if let Some(cure) = observation
                .inventory
                .iter()
                .find(|i| i.kind == ItemKind::PotionCure)
            {
                assert!(session.submit(C::Quaff { item: cure.item }).accepted);
                continue;
            }
            if session.world().campaign.map(|c| c.role) == Some(Role::Cleric) {
                let heal_cmd = C::Cast {
                    spell: SpellKind::Heal,
                    direction: None,
                };
                if observation.legal_actions.contains(&heal_cmd) {
                    assert!(session.submit(heal_cmd).accepted);
                    continue;
                }
            }
        }
        let healing = observation.inventory.iter().find(|i| {
            matches!(
                i.kind,
                ItemKind::PotionHealing
                    | ItemKind::PotionExtraHealing
                    | ItemKind::PotionFullHealing
                    | ItemKind::PotionCure
            )
        });
        if session.world().carried_weight() > session.world().carrying_capacity() {
            if let Some(item) = healing {
                assert!(session.submit(C::Quaff { item: item.item }).accepted);
                continue;
            }
            let item = observation
                .inventory
                .iter()
                .find(|i| {
                    matches!(
                        i.kind,
                        ItemKind::Rock | ItemKind::FoodRation | ItemKind::FoodLembasWafer
                    )
                })
                .or_else(|| {
                    observation
                        .inventory
                        .iter()
                        .find(|i| i.kind != ItemKind::AmuletAscension && i.equipped_slot.is_none())
                })
                .unwrap();
            assert!(session.submit(C::Drop { item: item.item }).accepted);
            continue;
        }
        let needs_heal = observation.player.hp * 4 < observation.player.max_hp * 3
            || (observation.player.hp < observation.player.max_hp && observation.player.hp <= 22);
        if needs_heal {
            for heal_spell in [SpellKind::ExtraHealing, SpellKind::Heal] {
                let heal_cmd = C::Cast {
                    spell: heal_spell,
                    direction: None,
                };
                if observation.legal_actions.contains(&heal_cmd) {
                    assert!(session.submit(heal_cmd).accepted);
                    continue 'walk_step;
                }
            }
            if let Some(item) = healing {
                assert!(session.submit(C::Quaff { item: item.item }).accepted);
                continue 'walk_step;
            }
        }
        let has_spent_attack_wand = observation.inventory.iter().any(|i| {
            matches!(i.kind, ItemKind::WandMagicMissile | ItemKind::WandFire)
                && session
                    .world()
                    .entities()
                    .get(i.item)
                    .and_then(|e| e.item())
                    .and_then(|(_, _, _, _, ch)| ch)
                    == Some(0)
        });
        if has_spent_attack_wand {
            if let Some(charge_scroll) = observation
                .inventory
                .iter()
                .find(|i| i.kind == ItemKind::ScrollCharging)
            {
                assert!(
                    session
                        .submit(C::Read {
                            item: charge_scroll.item
                        })
                        .accepted
                );
                continue 'walk_step;
            }
        }
        let mut fought = false;
        for dir in Direction::ALL {
            let adj = session.world().player_pos().offset(dir.delta());
            let Some(monster_id) = session
                .world()
                .entities()
                .alive_hostile_at(session.world().current_level(), adj)
            else {
                continue;
            };
            let is_floating_eye = session.world().entities().get(monster_id).is_some_and(|e| {
                e.actor_kind() == Some(ActorKind::Monster(MonsterKind::FloatingEye))
            });
            if is_floating_eye || !observation.legal_actions.contains(&C::Move(dir)) {
                continue;
            }
            let bolt_cmd = C::Cast {
                spell: SpellKind::ForceBolt,
                direction: Some(dir),
            };
            if observation.legal_actions.contains(&bolt_cmd) {
                assert!(session.submit(bolt_cmd).accepted);
                fought = true;
                break;
            }
            if let Some(wand_cmd) = observation
                .inventory
                .iter()
                .filter(|i| matches!(i.kind, ItemKind::WandMagicMissile | ItemKind::WandFire))
                .filter(|i| {
                    session
                        .world()
                        .entities()
                        .get(i.item)
                        .and_then(|e| e.item())
                        .and_then(|(_, _, _, _, ch)| ch)
                        .unwrap_or(0)
                        > 0
                })
                .map(|i| C::Zap {
                    item: i.item,
                    direction: dir,
                })
                .find(|cmd| observation.legal_actions.contains(cmd))
            {
                assert!(session.submit(wand_cmd).accepted);
                fought = true;
                break;
            }
            assert!(session.submit(C::Move(dir)).accepted);
            fought = true;
            break;
        }
        if !fought {
            'ranged: for dir in Direction::ALL {
                let delta = dir.delta();
                for step in 2..=5_i16 {
                    let probe_pos = aihack_core::position::Pos {
                        x: observation.player_pos.x + delta.dx * step,
                        y: observation.player_pos.y + delta.dy * step,
                    };
                    if let Some(target_id) = session
                        .world()
                        .entities()
                        .alive_hostile_at(session.world().current_level(), probe_pos)
                    {
                        let is_floating_eye =
                            session.world().entities().get(target_id).is_some_and(|e| {
                                e.actor_kind() == Some(ActorKind::Monster(MonsterKind::FloatingEye))
                            });
                        if !is_floating_eye {
                            let bolt_cmd = C::Cast {
                                spell: SpellKind::ForceBolt,
                                direction: Some(dir),
                            };
                            if observation.legal_actions.contains(&bolt_cmd) {
                                assert!(session.submit(bolt_cmd).accepted);
                                fought = true;
                                break 'ranged;
                            }
                            if let Some(wand_cmd) = observation
                                .inventory
                                .iter()
                                .filter(|i| {
                                    matches!(
                                        i.kind,
                                        ItemKind::WandMagicMissile | ItemKind::WandFire
                                    )
                                })
                                .filter(|i| {
                                    session
                                        .world()
                                        .entities()
                                        .get(i.item)
                                        .and_then(|e| e.item())
                                        .and_then(|(_, _, _, _, ch)| ch)
                                        .unwrap_or(0)
                                        > 0
                                })
                                .map(|i| C::Zap {
                                    item: i.item,
                                    direction: dir,
                                })
                                .find(|cmd| observation.legal_actions.contains(cmd))
                            {
                                assert!(session.submit(wand_cmd).accepted);
                                fought = true;
                                break 'ranged;
                            }
                        }
                        break;
                    }
                    if !matches!(
                        session.world().current_map().tile(probe_pos),
                        Ok(TileKind::Floor
                            | TileKind::Door(DoorState::Open)
                            | TileKind::Fountain
                            | TileKind::DryFountain
                            | TileKind::Sink
                            | TileKind::StairsUp
                            | TileKind::StairsDown
                            | TileKind::Shop
                            | TileKind::Altar
                            | TileKind::MagicPortal
                            | TileKind::Water
                            | TileKind::Lava
                            | TileKind::Trap(_)
                            | TileKind::HiddenTrap(_))
                    ) {
                        break;
                    }
                }
            }
        }
        if fought {
            continue;
        }
        let dir = route(session, target)[0];
        let next = session.world().player_pos().offset(dir.delta());
        let outcome = match session.world().current_map().tile(next) {
            Ok(TileKind::HiddenDoor) => session.submit(C::Search),
            Ok(TileKind::Door(DoorState::Closed)) => session.submit(C::Open(dir)),
            Ok(TileKind::Door(DoorState::Locked)) => session.submit(C::Kick(dir)),
            _ => session.submit(C::Move(dir)),
        };
        assert!(outcome.accepted, "{:?}", outcome.events);
    }
    panic!("route did not progress");
}

fn tour(seed: u64, role: Role) -> GameSession {
    use aihack_core::{
        domain::{entity::EntityLocation, item::ItemKind},
        ids::{BranchId, LevelId},
        run_state::RunState,
    };
    let mut session = start(seed, role);
    if let Some(weapon) = session
        .observation()
        .inventory
        .iter()
        .find(|i| i.item_class == Some(aihack_core::domain::item::ItemClass::Weapon))
        .map(|i| i.item)
    {
        assert!(session.submit(C::Wield { item: weapon }).accepted);
    }
    let starter_armor: Vec<_> = session
        .observation()
        .inventory
        .iter()
        .filter(|i| i.item_class == Some(aihack_core::domain::item::ItemClass::Armor))
        .map(|i| i.item)
        .collect();
    for armor in starter_armor {
        assert!(session.submit(C::Wear { item: armor }).accepted);
    }
    for depth in 1..=6 {
        assert_eq!(session.world().current_level(), LevelId::main(depth));
        if depth == 3 {
            let short_sword_pos = session
                .world()
                .entities()
                .entities()
                .iter()
                .find_map(|entity| {
                    let (kind, _, location, _, _) = entity.item()?;
                    match location {
                        EntityLocation::OnMap { level, pos }
                            if level == LevelId::main(3) && kind == ItemKind::ShortSword =>
                        {
                            Some((entity.id, pos))
                        }
                        _ => None,
                    }
                });
            if let Some((sword_id, sword_pos)) = short_sword_pos {
                walk(&mut session, sword_pos);
                assert!(session.submit(C::Pickup).accepted);
                assert!(session.submit(C::Wield { item: sword_id }).accepted);
                let main3_up = session
                    .world()
                    .levels
                    .stairs_up_pos(LevelId::main(3))
                    .unwrap();
                walk(&mut session, main3_up);
            }
            assert!(session
                .observation()
                .legal_actions
                .contains(&C::EnterBranch));
            assert!(session.submit(C::EnterBranch).accepted);
            let mines = LevelId {
                branch: BranchId::Mines,
                depth: 1,
            };
            assert_eq!(session.world().current_level(), mines);
            let mines_potions: Vec<_> = session
                .world()
                .entities
                .entities()
                .iter()
                .filter_map(|entity| {
                    let (kind, _, location, _, _) = entity.item()?;
                    match location {
                        EntityLocation::OnMap { level, pos }
                            if level == mines
                                && matches!(
                                    kind,
                                    ItemKind::PotionHealing | ItemKind::PotionCure
                                ) =>
                        {
                            Some(pos)
                        }
                        _ => None,
                    }
                })
                .collect();
            for pos in mines_potions {
                walk(&mut session, pos);
                assert!(session.submit(C::Pickup).accepted);
            }
            let down = session.world().levels.stairs_down_pos(mines).unwrap();
            walk(&mut session, down);
            assert!(session.submit(C::Descend).accepted);
            assert!(session.submit(C::Ascend).accepted);
            let up = session.world().levels.stairs_up_pos(mines).unwrap();
            walk(&mut session, up);
            assert!(session.submit(C::Ascend).accepted);
        }
        let pickups: Vec<_> = session
            .world()
            .entities
            .entities()
            .iter()
            .filter_map(|entity| {
                let (kind, _, location, _, _) = entity.item()?;
                match location {
                    EntityLocation::OnMap { level, pos }
                        if level == session.world().current_level()
                            && matches!(
                                kind,
                                ItemKind::PotionHealing
                                    | ItemKind::PotionExtraHealing
                                    | ItemKind::PotionFullHealing
                                    | ItemKind::PotionCure
                                    | ItemKind::FoodRation
                            ) =>
                    {
                        Some(pos)
                    }
                    _ => None,
                }
            })
            .collect();
        for pos in pickups {
            walk(&mut session, pos);
            if session.observation().legal_actions.contains(&C::Pickup)
                && session.world().inventory.entries.len() < 48
            {
                assert!(session.submit(C::Pickup).accepted);
            }
        }
        if depth == 4 {
            if let Some((ring_id, ring_pos)) = session
                .world()
                .entities()
                .entities()
                .iter()
                .find_map(|entity| {
                    let (kind, _, location, _, _) = entity.item()?;
                    match location {
                        EntityLocation::OnMap { level, pos }
                            if level == LevelId::main(4)
                                && kind == ItemKind::RingFireResistance =>
                        {
                            Some((entity.id, pos))
                        }
                        _ => None,
                    }
                })
            {
                walk(&mut session, ring_pos);
                assert!(session.submit(C::Pickup).accepted);
                assert!(session.submit(C::PutOn { item: ring_id }).accepted);
            }
        }
        if depth < 6 {
            let pos = session
                .world()
                .levels
                .stairs_down_pos(LevelId::main(depth))
                .unwrap();
            walk(&mut session, pos);
            assert!(session.submit(C::Descend).accepted);
        }
    }
    let main6_down = session
        .world()
        .levels
        .stairs_down_pos(LevelId::main(6))
        .unwrap();
    walk(&mut session, main6_down);
    assert!(session.submit(C::Descend).accepted);
    for gdepth in 1..=4 {
        let gid = LevelId::new(BranchId::Gehennom, gdepth);
        assert_eq!(session.world().current_level(), gid);
        let pickups: Vec<_> = session
            .world()
            .entities
            .entities()
            .iter()
            .filter_map(|entity| {
                let (kind, _, location, _, _) = entity.item()?;
                match location {
                    EntityLocation::OnMap { level, pos }
                        if level == gid
                            && matches!(
                                kind,
                                ItemKind::PotionHealing
                                    | ItemKind::PotionExtraHealing
                                    | ItemKind::PotionFullHealing
                                    | ItemKind::PotionCure
                                    | ItemKind::FoodRation
                            ) =>
                    {
                        Some(pos)
                    }
                    _ => None,
                }
            })
            .collect();
        for pos in pickups {
            walk(&mut session, pos);
            if session.observation().legal_actions.contains(&C::Pickup)
                && session.world().inventory.entries.len() < 48
            {
                assert!(session.submit(C::Pickup).accepted);
            }
        }
        if gdepth < 4 {
            let pos = session.world().levels.stairs_down_pos(gid).unwrap();
            walk(&mut session, pos);
            assert!(session.submit(C::Descend).accepted);
        }
    }
    let amulet = session.world().campaign.unwrap().amulet;
    let EntityLocation::OnMap { pos, .. } = session
        .world()
        .entities
        .get(amulet)
        .unwrap()
        .item()
        .unwrap()
        .2
    else {
        panic!()
    };
    walk(&mut session, pos);
    assert!(session.submit(C::Pickup).accepted);
    assert!(session.observation().campaign.unwrap().has_amulet);
    assert!(session.submit(C::Drop { item: amulet }).accepted);
    assert!(!session.observation().campaign.unwrap().has_amulet);
    assert!(session.submit(C::Pickup).accepted);
    // 실제 목표 획득 지점에서 재실행한 것과 같은 deserialize 경계를 통과한다.
    let save = session.to_save_data();
    let encoded = serde_json::to_string(&save).unwrap();
    let mut restored =
        GameSession::from_save_data(serde_json::from_str(&encoded).unwrap()).unwrap();
    assert_eq!(session.submit(C::Wait), restored.submit(C::Wait));
    session = restored;
    for gdepth in (1..=4).rev() {
        let gid = LevelId::new(BranchId::Gehennom, gdepth);
        let up = session.world().levels.stairs_up_pos(gid).unwrap();
        walk(&mut session, up);
        assert!(session.submit(C::Ascend).accepted);
    }
    for depth in (1..=6).rev() {
        let up = session
            .world()
            .levels
            .stairs_up_pos(LevelId::main(depth))
            .unwrap();
        walk(&mut session, up);
        let outcome = session.submit(C::Ascend);
        assert!(outcome.accepted, "{:?}", outcome.events);
    }
    for pdepth in 1..=4 {
        let pid = LevelId::new(BranchId::Planes, pdepth);
        assert_eq!(session.world().current_level(), pid);
        let pickups: Vec<_> = session
            .world()
            .entities
            .entities()
            .iter()
            .filter_map(|entity| {
                let (kind, _, location, _, _) = entity.item()?;
                match location {
                    EntityLocation::OnMap { level, pos }
                        if level == pid
                            && matches!(
                                kind,
                                ItemKind::PotionHealing
                                    | ItemKind::PotionExtraHealing
                                    | ItemKind::PotionFullHealing
                                    | ItemKind::FoodRation
                            ) =>
                    {
                        Some(pos)
                    }
                    _ => None,
                }
            })
            .collect();
        for pos in pickups {
            walk(&mut session, pos);
            if session.observation().legal_actions.contains(&C::Pickup)
                && session.world().inventory.entries.len() < 48
            {
                assert!(session.submit(C::Pickup).accepted);
            }
        }
        let portal_pos = (0..21)
            .flat_map(|y| (0..80).map(move |x| aihack_core::position::Pos { x, y }))
            .find(|&p| {
                session.world().current_map().tile(p).ok()
                    == Some(aihack_core::domain::tile::TileKind::MagicPortal)
            })
            .expect("MagicPortal must exist on elemental planes 1..4");
        walk(&mut session, portal_pos);
        assert!(session
            .observation()
            .legal_actions
            .contains(&C::EnterBranch));
        assert!(session.submit(C::EnterBranch).accepted);
    }
    let planes5 = LevelId::new(BranchId::Planes, 5);
    assert_eq!(session.world().current_level(), planes5);
    let player_align = session.world().campaign.unwrap().alignment;
    let goal_altar = session
        .world()
        .ascension_altars
        .iter()
        .copied()
        .find(|&(lvl, altar_pos)| {
            lvl == planes5
                && session
                    .world()
                    .levels
                    .get(lvl)
                    .and_then(|l| l.altar_alignment(altar_pos))
                    == Some(player_align)
        })
        .expect("Astral Plane has co-aligned high altar");
    walk(&mut session, goal_altar.1);
    let offer_cmd = C::Offer { item: amulet };
    assert!(session.observation().legal_actions.contains(&offer_cmd));
    let mut checkpoint = session.clone();
    let outcome = session.submit(offer_cmd);
    assert!(outcome.accepted, "{:?}", outcome.events);
    let line = aihack_core::save::ReplayLineV1 {
        turn_before: checkpoint.turn(),
        command: offer_cmd,
        snapshot_hash_after: outcome.snapshot_hash.clone(),
        outcome: outcome.clone(),
    };
    aihack_headless::run_replay_to_turn(&mut checkpoint, session.turn(), &[line]).unwrap();
    assert_eq!(
        checkpoint.snapshot().stable_hash(),
        session.snapshot().stable_hash()
    );
    assert!(matches!(session.run_state(), RunState::Victory { .. }));
    assert!(session.observation().campaign.unwrap().has_amulet);
    let before = session.snapshot().stable_hash();
    assert!(!session.submit(C::Ascend).accepted);
    assert_eq!(before, session.snapshot().stable_hash());
    let turn = session.turn();
    let error = aihack_headless::run_to_turn(
        &mut session,
        turn + 1,
        aihack_headless::HeadlessPolicy::wait_v1(),
    )
    .unwrap_err();
    assert!(matches!(
        error,
        aihack_headless::HeadlessRunError::VictoryBeforeTarget {
            submitted_commands: 0,
            ..
        }
    ));
    assert_eq!(before, session.snapshot().stable_hash());
    GameSession::from_save_data(session.to_save_data()).unwrap();
    session
}

#[test]
fn actual_command_tour_reaches_amulet_and_ascension_without_fixture_mutation() {
    for (seed, role) in [
        (42, Role::Knight),
        (7, Role::Scout),
        (1234, Role::Mage),
        (99, Role::Cleric),
    ] {
        tour(seed, role);
    }
}

#[test]
fn generator_is_repeatable_seed_sensitive_and_every_floor_is_connected() {
    let a = start(42, Role::Knight);
    let b = start(42, Role::Knight);
    let c = start(7, Role::Knight);
    assert_eq!(a.snapshot().stable_hash(), b.snapshot().stable_hash());
    assert_ne!(a.world().levels, c.world().levels);
    for seed in [42, 7, 1234] {
        let session = start(seed, Role::Knight);
        for level in &session.world().levels.levels {
            let up = session.world().levels.stairs_up_pos(level.id).unwrap();
            let mut save = session.to_save_data();
            save.world.current_level = level.id;
            save.world
                .entities
                .set_actor_location(save.world.player_id, level.id, up);
            let probe = GameSession::from_save_data(save).unwrap();
            for y in 0..level.map.height {
                for x in 0..level.map.width {
                    let pos = aihack_core::position::Pos { x, y };
                    if !matches!(
                        level.map.tile(pos).unwrap(),
                        aihack_core::domain::tile::TileKind::Wall
                            | aihack_core::domain::tile::TileKind::Boulder
                            | aihack_core::domain::tile::TileKind::Water
                            | aihack_core::domain::tile::TileKind::Lava
                    ) {
                        route(&probe, pos);
                    }
                }
            }
        }
    }
}

fn click_ui(app: &mut aihack_tui::tui::TuiApp, label: &str, width: u16, height: u16) {
    use aihack_tui::tui::{render_frame, runtime_event_to_candidate};
    use crossterm::event::{Event, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
    let mut terminal =
        ratatui::Terminal::new(ratatui::backend::TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| render_frame(frame, app)).unwrap();
    let buffer = terminal.backend().buffer();
    let (x, y) = (0..height)
        .find_map(|y| {
            let line: String = (0..width).map(|x| buffer[(x, y)].symbol()).collect();
            line.find(label)
                .map(|byte| (line[..byte].chars().count() as u16, y))
        })
        .unwrap_or_else(|| panic!("missing CTA {label}"));
    let candidate = runtime_event_to_candidate(
        Event::Mouse(MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: x,
            row: y,
            modifiers: KeyModifiers::NONE,
        }),
        width,
        height,
        app,
    )
    .unwrap();
    assert!(!app.handle_candidate_owned(candidate).unwrap());
}

#[test]
fn actual_ui_role_buttons_and_victory_restart_work_at_minimum_size() {
    use aihack_tui::tui::{TuiApp, UiRuntimeConfig};
    for (label, role) in [
        ("[1] Knight", Role::Knight),
        ("[2] Scout", Role::Scout),
        ("[3] Mage", Role::Mage),
        ("[4] Cleric", Role::Cleric),
    ] {
        let mut app = TuiApp::new(
            GameSession::try_new(42).unwrap(),
            UiRuntimeConfig::default(),
        );
        click_ui(&mut app, "Press Enter to Start", 60, 24);
        click_ui(&mut app, label, 60, 24);
        assert_eq!(app.observation().campaign.unwrap().role, role);
        let lines = aihack_tui::tui::render_panels::status_lines(&app.observation());
        let expected_cap = format!("/{}", role.base_attributes().carrying_capacity());
        assert!(lines.iter().any(|line| line.contains(&expected_cap)));
    }
    let victory = tour(42, Role::Knight);
    assert_eq!(
        victory.snapshot().stable_hash(),
        tour(42, Role::Knight).snapshot().stable_hash()
    );
    let mut app = TuiApp::new(victory, UiRuntimeConfig::default());
    click_ui(&mut app, "[N] New Run", 60, 24);
    assert_eq!(app.run_state(), aihack_core::run_state::RunState::Title);
    assert!(app.observation().campaign.is_none());
    assert_eq!(app.observation().seed, 43);
}

#[test]
fn creation_keyboard_roles_are_press_only_and_out_of_phase_start_is_rejected() {
    use aihack_tui::tui::{runtime_event_to_candidate, TuiApp, UiRuntimeConfig};
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
    for (key, role) in [
        ('1', Role::Knight),
        ('2', Role::Scout),
        ('3', Role::Mage),
        ('4', Role::Cleric),
    ] {
        let mut session = GameSession::try_new(42).unwrap();
        session.submit(C::Wait);
        let mut app = TuiApp::new(session, UiRuntimeConfig::default());
        let repeat =
            KeyEvent::new_with_kind(KeyCode::Char(key), KeyModifiers::NONE, KeyEventKind::Repeat);
        assert!(runtime_event_to_candidate(Event::Key(repeat), 80, 24, &mut app).is_none());
        let press = KeyEvent::new(KeyCode::Char(key), KeyModifiers::NONE);
        let candidate = runtime_event_to_candidate(Event::Key(press), 80, 24, &mut app).unwrap();
        app.handle_candidate_owned(candidate).unwrap();
        assert_eq!(app.observation().campaign.unwrap().role, role);
    }
    let mut session = start(42, Role::Knight);
    let before = session.snapshot().stable_hash();
    assert!(
        !session
            .submit(C::StartCampaign { role: Role::Mage })
            .accepted
    );
    assert_eq!(before, session.snapshot().stable_hash());
}

#[test]
fn campaign_rejects_schema_topology_goal_and_growth_tampering_without_panics() {
    let session = start(42, Role::Knight);
    let original = session.to_save_data();
    let mut bad = original.clone();
    bad.schema_version = 1;
    assert!(GameSession::from_save_data(bad).is_err());
    let mut bad = original.clone();
    bad.world.campaign = None;
    assert!(GameSession::from_save_data(bad).is_err());
    let mut bad = original.clone();
    bad.world.levels.levels.pop();
    assert!(GameSession::from_save_data(bad).is_err());
    let mut bad = original.clone();
    bad.world
        .entities
        .actor_stats_mut(bad.world.player_id)
        .unwrap()
        .hit_bonus += 1;
    assert!(GameSession::from_save_data(bad).is_err());
    let mut bad = original.clone();
    bad.world.entities.set_item_location(
        bad.world.campaign.unwrap().amulet,
        aihack_core::domain::entity::EntityLocation::Consumed,
    );
    assert!(GameSession::from_save_data(bad).is_err());
    let mut bad = original;
    bad.turn = u64::MAX;
    bad.run_state = aihack_core::run_state::RunState::Victory { final_score: 0 };
    assert!(
        std::panic::catch_unwind(|| GameSession::from_save_data(bad))
            .unwrap()
            .is_err()
    );
}

#[test]
fn campaign_teleport_uses_generated_landing_and_remains_loadable() {
    use aihack_core::domain::{entity::EntityLocation, item::ItemKind};
    let mut save = start(42, Role::Knight).to_save_data();
    let item = save
        .world
        .entities
        .spawn_item(
            ItemKind::ScrollLevelTeleport,
            EntityLocation::Inventory {
                owner: save.world.player_id,
            },
        )
        .unwrap();
    let letter = save
        .world
        .inventory
        .add_existing_with_next_letter(item)
        .unwrap();
    save.world.entities.set_item_letter(item, letter);
    let mut session = GameSession::from_save_data(save).unwrap();
    let from = session.world().current_level();
    assert!(session.submit(C::Read { item }).accepted);
    let landed = session.world().current_level();
    assert_ne!(landed, from);
    assert_eq!(landed.branch, from.branch);
    assert_eq!(
        session.world().player_pos(),
        session.world().levels.stairs_up_pos(landed).unwrap()
    );
    GameSession::from_save_data(session.to_save_data()).unwrap();
}

#[test]
fn all_13_roles_and_valid_races_start_distinct_unencumbered_and_preserve_legacy() {
    use aihack_core::domain::item::{BucStatus, ItemKind};
    use std::collections::BTreeSet;

    let mut seen_kits: BTreeSet<Vec<(u16, u16, u8)>> = BTreeSet::new();
    for role in Role::ALL {
        let default_session = start(42, role);
        let default_obs = default_session.observation();
        assert_eq!(default_obs.player.ac, 10, "{role:?} must start AC 10");
        assert_eq!(default_obs.player.gold, 50, "{role:?} must start 50 gold");
        assert!(
            default_obs
                .inventory
                .iter()
                .all(|i| i.equipped_slot.is_none() && i.buc_known && i.enchant_known),
            "{role:?} starter items must be unequipped with known BUC/enchant"
        );
        if role == Role::Priest {
            assert!(
                default_obs
                    .inventory
                    .iter()
                    .any(|i| i.kind == ItemKind::PotionWater && i.buc == BucStatus::Blessed),
                "Priest must start with blessed holy water"
            );
        }
        let kit_sig: Vec<(u16, u16, u8)> = default_obs
            .inventory
            .iter()
            .map(|i| {
                let buc_code = match i.buc {
                    BucStatus::Blessed => 0,
                    BucStatus::Uncursed => 1,
                    BucStatus::Cursed => 2,
                };
                (i.kind as u16, i.quantity, buc_code)
            })
            .collect();
        assert!(
            seen_kits.insert(kit_sig),
            "{role:?} must have a unique starting kit distinct from all other roles"
        );

        for &race in role.allowed_races() {
            let alignment = role.default_alignment();
            let mut session = GameSession::try_new(42).unwrap();
            assert!(session.submit(C::Wait).accepted);
            let started = session.submit(C::StartCampaignWithBuild {
                role,
                race,
                alignment,
            });
            assert!(
                started.accepted,
                "{role:?}/{race:?}/{alignment:?}: {:?}",
                started.events
            );
            let carried = session.world().carried_weight();
            let capacity = session.world().carrying_capacity();
            assert!(
                carried <= capacity,
                "{role:?} ({race:?}) starts overburdened: {carried}/{capacity}"
            );
            let first_move = session
                .observation()
                .legal_actions
                .into_iter()
                .find(|cmd| matches!(cmd, C::Move(_)))
                .unwrap_or_else(|| {
                    panic!("{role:?} ({race:?}) has no legal Turn-0 Move ({carried}/{capacity})")
                });
            let moved = session.submit(first_move);
            assert!(
                moved.accepted,
                "{role:?} ({race:?}) Turn-0 Move failed: {:?}",
                moved.events
            );
            GameSession::from_save_data(session.to_save_data()).unwrap();
        }
    }
    assert_eq!(seen_kits.len(), 13);

    // Legacy 2-floor Adventurer initial_world() must remain completely unchanged.
    let legacy = GameSession::try_new_for_playing(42).unwrap();
    let legacy_obs = legacy.observation();
    assert!(legacy_obs.campaign.is_none());
    assert_eq!(legacy_obs.player.gold, 0);
    assert_eq!(legacy.world().carrying_capacity(), 80);
    let legacy_kinds: Vec<ItemKind> = legacy_obs.inventory.iter().map(|i| i.kind).collect();
    assert_eq!(
        legacy_kinds,
        vec![
            ItemKind::Dagger,
            ItemKind::FoodRation,
            ItemKind::WandMagicMissile,
            ItemKind::ScrollReveal,
            ItemKind::Rock,
        ]
    );
}
