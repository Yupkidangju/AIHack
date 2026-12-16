use super::*;
use aihack_ai_contract::{EquipmentSlot as S, GameEvent as E};
use aihack_core::action::DipTarget;
use aihack_core::domain::{entity::Faction, monster::MonsterKind as M, status::Resistances};
fn enemy(s: &mut SaveDataV1, m: M, x: i16) -> EntityId {
    let template = aihack_runtime::domain::monster::try_monster_template(m).unwrap();
    let pos = Pos { x, y: 4 };
    let id = s
        .world
        .entities
        .spawn_monster_with_faction(m, template, Faction::Hostile, pos)
        .unwrap();
    s.world
        .entities
        .set_actor_location(id, s.world.current_level, pos);
    id
}
fn step(g: &mut GameSession, c: C) -> String {
    let out = g.submit(c);
    assert!(out.accepted && out.turn_advanced, "{c:?} {:?}", out.events);
    format!("{:?}", out.events)
}
fn equip(kind: I) -> (GameSession, EntityId) {
    let mut s = game(Role::Knight).to_save_data();
    let id = give(&mut s, kind);
    let mut g = load(s);
    step(&mut g, C::PutOn { item: id });
    (restore(&g), id)
}

#[test]
fn timed_and_mixed() {
    for kind in [
        I::PotionBlindness,
        I::PotionConfusion,
        I::PotionHallucination,
        I::PotionLevitation,
    ] {
        let mut s = game(Role::Knight).to_save_data();
        let id = if kind == I::PotionHallucination {
            let speed = give(&mut s, I::PotionSpeed);
            let confusion = give(&mut s, I::PotionConfusion);
            let mut g = load(s);
            step(
                &mut g,
                C::Dip {
                    item: speed,
                    target: DipTarget::Item(confusion),
                },
            );
            let o = g.observation();
            assert!(!o.player.hallucinating);
            assert!(o
                .inventory
                .iter()
                .all(|i| !matches!(i.kind, I::PotionSpeed | I::PotionConfusion)));
            s = g.to_save_data();
            o.inventory.iter().find(|i| i.kind == kind).unwrap().item
        } else {
            give(&mut s, kind)
        };
        let mut g = load(s);
        let duration = |g: &GameSession| {
            let p = g.observation().player;
            match kind {
                I::PotionBlindness => p.blind_turns,
                I::PotionConfusion => p.confused_turns,
                I::PotionLevitation => p.levitation_turns,
                _ => p.hallucination_turns,
            }
        };
        assert_eq!(duration(&g), 0);
        step(&mut g, C::Quaff { item: id });
        assert!(!g.world().inventory.contains(id));
        g = restore(&g);
        let n = duration(&g);
        println!("{kind:?} duration {n}");
        assert!(n > 0);
        if kind == I::PotionBlindness {
            assert!(g
                .observation()
                .visible_tiles
                .iter()
                .all(|t| !t.visible || t.pos == g.observation().player_pos));
        }
        for _ in 0..n {
            step(&mut g, C::Wait);
        }
        assert_eq!(duration(&g), 0);
        assert!(!restore(&g).observation().player.hallucinating);
    }
}
#[test]
fn breath_resistance() {
    for (ring, monster, tag) in [
        (I::RingColdResistance, M::WhiteDragon, "frost"),
        (I::RingShockResistance, M::BlueDragon, "lightning"),
    ] {
        let (g, _) = equip(ring);
        let mut s = g.to_save_data();
        let id = enemy(&mut s, monster, 11);
        s.world.entities.actor_stats_mut(id).unwrap().hit_bonus = 35;
        let mut on = load(s.clone());
        let mut off = load(s);
        let a = step(&mut on, C::Wait);
        let b = step(&mut off, C::TakeOff { slot: S::LeftRing });
        println!("{ring:?} on={a} off={b}");
        assert!(a.contains(&format!("resist the dragon's {tag}")));
        assert!(b.contains(&format!("breathes {tag}")));
        assert!(on.observation().player.hp > off.observation().player.hp);
    }
}
#[test]
fn sleep_and_poison() {
    let (g, _) = equip(I::RingSleepResistance);
    for active in [true, false] {
        let mut s = g.to_save_data();
        at(&mut s, LevelId::main(1), 4, 12);
        let mut g = load(s);
        if !active {
            step(&mut g, C::RemoveRing);
        }
        let text = step(&mut g, C::Step(D::West));
        assert_eq!(text.contains("resist the sleeping gas"), active);
        assert_eq!(g.observation().player.paralysis_turns > 0, !active);
    }
    let (mut g, _) = equip(I::AmuletPoisonResistance);
    assert!(g.observation().player.poison_resistant);
    let mut s = g.to_save_data();
    let ring = give(&mut s, I::RingPoisonResistance);
    g = load(s);
    step(&mut g, C::PutOn { item: ring });
    step(&mut g, C::TakeOff { slot: S::Amulet });
    assert!(g
        .world()
        .effective_player_resistances()
        .contains(Resistances::POISON));
    step(&mut g, C::RemoveRing);
    assert!(!restore(&g).observation().player.poison_resistant);
}
#[test]
fn invisibility_and_sight() {
    let (g, _) = equip(I::RingInvisibility);
    let mut s = g.to_save_data();
    let foe = enemy(&mut s, M::Jackal, 12);
    let mut g = load(s);
    assert!(!aihack_runtime::systems::vision::monster_has_line_of_sight_to_player(g.world(), foe));
    step(&mut g, C::RemoveRing);
    assert!(aihack_runtime::systems::vision::monster_has_line_of_sight_to_player(g.world(), foe));
    let (g, _) = equip(I::RingSeeInvisible);
    for x in [11, 63] {
        let mut s = g.to_save_data();
        let id = enemy(&mut s, M::Jackal, x);
        s.world.entities.set_actor_invisible(id, true);
        let mut g = load(s);
        let seen = |g: &GameSession| {
            g.observation()
                .visible_entities
                .iter()
                .any(|e| e.entity == id)
        };
        assert_eq!(seen(&g), x == 11);
        step(&mut g, C::RemoveRing);
        assert!(!seen(&g));
    }
}
#[test]
fn conflict() {
    let (g, _) = equip(I::RingConflict);
    let mut s = g.to_save_data();
    let pet = s
        .world
        .entities
        .alive_actor_at(s.world.current_level, Pos { x: 7, y: 3 })
        .unwrap();
    s.world
        .entities
        .set_actor_location(pet, s.world.current_level, Pos { x: 3, y: 5 });
    let id = enemy(&mut s, M::Jackal, 9);
    let other = enemy(&mut s, M::Jackal, 10);
    let mut on = load(s.clone());
    let mut off = load(s.clone());
    for (g, c, target) in [
        (&mut on, C::Wait, other),
        (&mut off, C::RemoveRing, s.world.player_id),
    ] {
        let out = g.submit(c);
        println!("conflict {:?}", out.events);
        assert!(out.events.iter().any(|e|matches!(e,E::AttackResolved{attacker,defender,..} if *attacker==id&&*defender==target)));
    }
}
#[test]
fn levitation_and_breathing() {
    let (g, _) = equip(I::RingLevitation);
    let mut s = g.to_save_data();
    let potion = give(&mut s, I::PotionLevitation);
    let mut g = load(s);
    step(&mut g, C::Quaff { item: potion });
    let n = g.observation().player.levitation_turns;
    assert!(n > 0);
    for _ in 0..n {
        step(&mut g, C::Wait);
    }
    assert!(g.world().is_levitating());
    step(&mut g, C::RemoveRing);
    assert!(!g.world().is_levitating());
    let (g, _) = equip(I::AmuletMagicalBreathing);
    for (wear, float, expected) in [
        (true, false, "breathe effortlessly"),
        (false, false, "drown"),
        (true, true, "float safely"),
    ] {
        let mut s = g.to_save_data();
        at(&mut s, LevelId::main(3), 10, 16);
        if float {
            s.world.status_timers.levitation = 5;
        }
        let mut g = load(s);
        if !wear {
            step(&mut g, C::TakeOff { slot: S::Amulet });
        }
        let text = step(&mut g, C::Step(D::South));
        println!("water {text}");
        assert!(text.contains(expected));
    }
}
#[test]
fn scrolls_and_teleport_control() {
    let (g, _) = equip(I::RingTeleportControl);
    let mut s = g.to_save_data();
    let id = give(&mut s, I::ScrollLevelTeleport);
    for active in [true, false] {
        let mut g = load(s.clone());
        if !active {
            step(&mut g, C::RemoveRing);
        }
        let prev = g.observation().current_level;
        let text = step(&mut g, C::Read { item: id });
        assert_eq!(text.contains("control your level teleport"), active);
        assert_ne!(g.observation().current_level, prev);
        assert!(!restore(&g).world().inventory.contains(id));
    }
    let mut s = game(Role::Knight).to_save_data();
    let id = give(&mut s, I::ScrollMagicMapping);
    let mut g = load(s);
    let n = g.observation().visible_tiles.len();
    step(&mut g, C::Read { item: id });
    let o = restore(&g).observation();
    assert!(o.visible_tiles.len() > n);
    assert!(!o.visible_entities.iter().any(|e| e.pos.x > 50));
    assert!(!g.world().inventory.contains(id));
}
#[test]
fn growth_and_transient_form() {
    let mut s = game(Role::Knight).to_save_data();
    let id = give(&mut s, I::PotionGainLevel);
    s.world.entities.set_item_quantity(id, 10);
    let mut g = load(s);
    for _ in 0..9 {
        step(&mut g, C::Quaff { item: id });
    }
    let prev = g.observation();
    assert_eq!(prev.campaign.as_ref().unwrap().level, 10);
    step(&mut g, C::Quaff { item: id });
    let after = restore(&g).observation();
    assert_eq!(after.campaign.unwrap().level, 10);
    assert!(after.player.max_hp > prev.player.max_hp);
    for mode in 0..3 {
        let mut s = game(Role::Knight).to_save_data();
        let amulet = give(&mut s, I::AmuletUnchanging);
        let item = give(&mut s, I::PotionPolymorph);
        let mut g = load(s);
        if mode != 0 {
            step(&mut g, C::PutOn { item: amulet });
        }
        if mode == 2 {
            step(&mut g, C::TakeOff { slot: S::Amulet });
        }
        let mut s = g.to_save_data();
        s.world
            .entities
            .actor_stats_mut(s.world.player_id)
            .unwrap()
            .hp = 10;
        let mut g = restore(&load(s));
        let text = step(&mut g, C::Quaff { item });
        assert!(!g.world().inventory.contains(item));
        assert_eq!(text.contains("unchanged"), mode == 1);
        assert_eq!(restore(&g).observation().player.hp > 10, mode != 1);
    }
}
