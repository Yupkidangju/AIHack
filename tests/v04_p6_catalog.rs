use aihack_ai_contract::{CommandIntent as C, ItemKind, Role, SpellKind};
use aihack_core::domain::{entity::ActorKind, monster::MonsterKind};
use aihack_runtime::GameSession;
use std::collections::{BTreeSet, HashMap};
#[test]
fn catalog_sources() {
    let reg = aihack_content::registry().unwrap();
    let mut actors = HashMap::<MonsterKind, BTreeSet<String>>::new();
    let mut spells = HashMap::<SpellKind, BTreeSet<String>>::new();
    let mut items = HashMap::<ItemKind, BTreeSet<String>>::new();
    for role in Role::ALL {
        for seed in [42, 7, 1234, 0] {
            let mut g = GameSession::try_new(seed).unwrap();
            assert!(g.submit(C::Wait).accepted && g.submit(C::StartCampaign { role }).accepted);
            for e in g.world().entities.entities() {
                if let Some((ActorKind::Monster(m), _, level, _, _, true)) = e.actor() {
                    actors
                        .entry(m)
                        .or_default()
                        .insert(format!("{:?}{}", level.branch, level.depth));
                }
                if let Some((k, data, loc, _, _)) = e.item() {
                    let source = loc
                        .map_position()
                        .map(|(level, _)| format!("{:?}{}", level.branch, level.depth))
                        .unwrap_or_else(|| format!("{role:?}"));
                    items.entry(k).or_default().insert(source.clone());
                    if let Some(sp) = data.spellbook_spell {
                        spells.entry(sp).or_default().insert(source);
                    }
                }
            }
        }
    }
    assert_eq!(MonsterKind::ALL.len(), 95);
    for &m in MonsterKind::ALL {
        assert_eq!(
            aihack_content::monster_kind_from_id(m.toml_id()).unwrap(),
            m
        );
        let depths = (1..=6)
            .filter(|&depth| {
                aihack_content::weighted_monster_kinds_for_depth(depth, reg)
                    .iter()
                    .any(|(kind, _)| *kind == m)
            })
            .collect::<Vec<_>>();
        println!(
            "MON|{}|{m:?}|{:?}|{:?}|{:?}",
            m.toml_id(),
            actors.get(&m).cloned().unwrap_or_default(),
            depths,
            m.evolved_form()
        );
    }
    assert_eq!(spells.len(), 28);
    for &sp in SpellKind::ALL {
        let book = spells.get(&sp).unwrap();
        let roles = Role::ALL
            .into_iter()
            .filter(|r| r.knows_spell(sp))
            .collect::<Vec<_>>();
        println!(
            "SPELL|{sp:?}|{:?}|{}|{}|{:?}|{roles:?}|{book:?}",
            sp.school(),
            sp.mana_cost(),
            sp.is_directional(),
            sp.toml_key()
        );
    }
    for &kind in ItemKind::ALL {
        println!(
            "ITEM|{kind:?}|{:?}",
            items.get(&kind).cloned().unwrap_or_default()
        );
    }
}

// F 대조군. 표적·완드와 위치는 같고 표적의 마법 저항만 다르다.
#[test]
fn magic_resistance_changes_the_hit_not_the_charge_cost() {
    use aihack_core::{
        domain::{entity::EntityLocation, status::Resistances, tile::TileKind},
        position::Direction,
    };
    let mut game = GameSession::try_new(42).unwrap();
    assert!(game.submit(C::Wait).accepted);
    assert!(
        game.submit(C::StartCampaign { role: Role::Knight })
            .accepted
    );
    let mut s = game.to_save_data();
    let level = s.world.current_level;
    let origin = game.observation().player_pos;
    let (dir, pos) = Direction::ALL
        .into_iter()
        .find_map(|dir| {
            let p = origin.offset(dir.delta());
            (s.world.levels.map(level).unwrap().tile(p) == Ok(TileKind::Floor)
                && s.world.entities.alive_actor_at(level, p).is_none())
            .then_some((dir, p))
        })
        .unwrap();
    let target = s
        .world
        .entities
        .entities()
        .iter()
        .find(|e| {
            matches!(
                e.actor_kind(),
                Some(ActorKind::Monster(MonsterKind::Jackal))
            )
        })
        .unwrap()
        .id;
    s.world.entities.set_actor_location(target, level, pos);
    let wand = s
        .world
        .entities
        .spawn_item(
            ItemKind::WandDeath,
            EntityLocation::Inventory {
                owner: s.world.player_id,
            },
        )
        .unwrap();
    let letter = s
        .world
        .inventory
        .add_existing_with_next_letter(wand)
        .unwrap();
    s.world.entities.set_item_letter(wand, letter);
    let initial = s.world.entities.item_charges(wand).unwrap();
    for resistant in [false, true] {
        let mut data = s.clone();
        if resistant {
            data.world
                .entities
                .actor_stats_mut(target)
                .unwrap()
                .resistances
                .insert(Resistances::MAGIC_RESISTANCE);
        }
        let mut g = GameSession::from_save_data(data).unwrap();
        let out = g.submit(C::Zap {
            item: wand,
            direction: dir,
        });
        assert!(out.accepted && out.turn_advanced);
        let restored = GameSession::from_save_data(
            serde_json::from_slice(&serde_json::to_vec(&g.to_save_data()).unwrap()).unwrap(),
        )
        .unwrap();
        assert_eq!(restored.observation(), g.observation());
        assert_eq!(
            restored.world().entities.item_charges(wand),
            Some(initial - 1)
        );
        assert_eq!(
            restored
                .world()
                .entities
                .get(target)
                .unwrap()
                .is_alive_actor(),
            resistant,
            "{:?}",
            out.events
        );
        println!(
            "resist={resistant} target={target:?} use {initial}->{} {:?}",
            initial - 1,
            out.events
        );
    }
}
