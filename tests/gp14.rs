use aihack_ai_contract::{
    CommandIntent as C, Direction as D, ItemKind as I, Pos, Role, TileKind as T,
};
use aihack_core::{
    domain::entity::EntityLocation as L,
    ids::{EntityId, LevelId},
};
use aihack_runtime::{save::SaveDataV1, GameClient, GameSession};
fn game(role: Role) -> GameSession {
    let mut g = GameSession::try_new(42).unwrap();
    assert!(g.submit(C::Wait).accepted);
    assert!(g.start_equipped(C::StartCampaign { role }, "").accepted);
    g
}
fn load(s: SaveDataV1) -> GameSession {
    GameSession::from_save_data(s).unwrap()
}
fn at(s: &mut SaveDataV1, level: LevelId, x: i16, y: i16) {
    s.world.current_level = level;
    assert!(s
        .world
        .entities
        .set_actor_location(s.world.player_id, level, Pos { x, y }));
}
fn give(s: &mut SaveDataV1, kind: I) -> EntityId {
    let w = &mut s.world;
    let item = w
        .entities
        .spawn_item(kind, L::Inventory { owner: w.player_id })
        .unwrap();
    let letter = w.inventory.add_existing_with_next_letter(item).unwrap();
    w.entities.set_item_letter(item, letter);
    item
}
fn restore(g: &GameSession) -> GameSession {
    let back =
        load(serde_json::from_slice(&serde_json::to_vec(&g.to_save_data()).unwrap()).unwrap());
    assert_eq!(back.observation(), g.observation());
    assert_eq!(back.revision(), g.revision());
    back
}
use aihack_ai_contract::EquipmentSlot as S;

use aihack_core::domain::{entity::Faction, monster::MonsterKind as M};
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

use aihack_core::action::{Ability as A, Interaction as H};
use aihack_core::ids::BranchId;
use aihack_runtime::adapter::{field::Pick, SessionAdapter};
fn act(x: A) -> C {
    C::Interact(H::Special(x))
}
fn reject(g: &mut GameSession, c: C) {
    let data = g.to_save_data();
    assert!(!g.submit(c).accepted, "{c:?}");
    assert!(data == g.to_save_data());
}
fn capture(name: &str, g: &GameSession) {
    if let Some(root) = std::env::var_os("GP14_CAPTURE") {
        let store = aihack_runtime::save::ArtifactStore::open(std::path::Path::new(&root)).unwrap();
        store
            .save_session(g, std::path::Path::new(&format!("{name}.json")))
            .unwrap();
    }
}
fn pick(g: &mut GameSession, page: &str, match_text: &str) -> String {
    let mut a = SessionAdapter::from(g.clone());
    let book = a.directory("ui");
    let rows = &book.pages.iter().find(|p| p.name == page).unwrap().rows;
    let row = rows
        .iter()
        .find(|r| r.label.contains(match_text) && r.token.is_some())
        .unwrap_or_else(|| {
            panic!(
                "{page} {match_text}: {:?}",
                rows.iter().map(|r| &r.label).collect::<Vec<_>>()
            )
        });
    let p = Pick {
        token: row.token.clone().unwrap(),
        amount: 1,
        letter: None,
    };
    let prev = g.turn();
    let mut replay = g.clone();
    let result = a.execute_directory("ui", std::slice::from_ref(&p)).unwrap();
    assert_eq!(result.done, 1, "{page} {}", result.message);
    assert!(a.execute_directory("ui", &[p]).is_err());
    let line = a.last_step().unwrap();
    let out = g.submit(line.command);
    assert_eq!(line.outcome, out);
    if let Some(root) = std::env::var_os("GP14_CAPTURE") {
        use aihack_runtime::save::{ArtifactStore, ReplayOrigin, ReplayStart};
        use std::sync::atomic::{AtomicUsize, Ordering};
        static CAPTURE: AtomicUsize = AtomicUsize::new(0);
        let dir = std::path::PathBuf::from(root).join("steps").join(format!(
            "{}-{}-{}",
            CAPTURE.fetch_add(1, Ordering::Relaxed),
            page,
            replay.revision().snapshot_hash.0
        ));
        let store = ArtifactStore::open(&dir).unwrap();
        let header = ReplayStart {
            replay_version: 2,
            seed: replay.seed(),
            origin: ReplayOrigin::Resume,
            start_hash: replay.revision().snapshot_hash,
        };
        store
            .save_session(&replay, std::path::Path::new("before.json"))
            .unwrap();
        store
            .write_replay(
                std::path::Path::new("actions.jsonl"),
                &header,
                std::slice::from_ref(line),
            )
            .unwrap();
        store
            .save_session(g, std::path::Path::new("after.json"))
            .unwrap();
    }
    assert_eq!(g.turn(), prev + 1);
    aihack_headless::run_replay_all(&mut replay, std::slice::from_ref(line)).unwrap();
    assert_eq!(replay.revision(), g.revision());
    assert_eq!(restore(g).world().abilities, g.world().abilities);
    println!(
        "{page} {} t={} draws={} {:?}",
        row.label,
        g.turn(),
        g.to_save_data().rng_state.draws,
        g.revision()
    );
    format!("{:?}", out.events)
}
fn blank() -> SaveDataV1 {
    game(Role::Knight).to_save_data()
}
fn pony(s: &SaveDataV1) -> EntityId {
    s.world
        .entities
        .alive_actor_at(s.world.current_level, Pos { x: 7, y: 3 })
        .unwrap()
}
fn move_pet(s: &mut SaveDataV1) {
    let id = pony(s);
    s.world
        .entities
        .set_actor_location(id, s.world.current_level, Pos { x: 3, y: 5 });
}
#[test]
fn jump_and_stop() {
    let mut s = blank();
    enemy(&mut s, M::Jackal, 9);
    let mut g = load(s);
    let before = g.observation().player.hunger;
    pick(&mut g, "Jump", "East to 10,4");
    assert_eq!(g.world().player_pos(), Pos { x: 10, y: 4 });
    assert_eq!(g.observation().player.hunger, before - 11);
    let mut s = blank();
    enemy(&mut s, M::Jackal, 10);
    reject(&mut load(s), act(A::Jump(D::East)));
    let mut s = blank();
    s.world.status_timers.stunned = 3;
    reject(&mut load(s), act(A::Jump(D::East)));
    let mut g = game(Role::Wizard);
    reject(&mut g, act(A::Jump(D::East)));
    let mut g = game(Role::Knight);
    capture("jump", &g);
    pick(&mut g, "Jump", "East to 10,4");
    capture("jump-after", &g);
}
#[test]
fn cat12_teleport() {
    let mut s = game(Role::Mage).to_save_data();
    let ring = give(&mut s, I::RingTeleportControl);
    let mut g = load(s);
    let target = act(A::Teleport(Some(Pos { x: 10, y: 4 })));
    reject(&mut g, target);
    step(&mut g, C::PutOn { item: ring });
    let mut s = g.to_save_data();
    s.world.mp = s.world.max_mp;
    let mut g = load(s);
    println!("mp {}", g.world().mp);
    reject(&mut g, act(A::Teleport(Some(Pos { x: 67, y: 5 }))));
    let mut off = g.clone();
    step(&mut off, C::TakeOff { slot: S::LeftRing });
    reject(&mut off, target);
    let mut blocked = g.to_save_data();
    let level = LevelId::new(BranchId::Sokoban, 1);
    let p = blocked.world.levels.stairs_up_pos(level).unwrap();
    at(&mut blocked, level, p.x, p.y);
    reject(&mut load(blocked), target);
    let mut low = g.to_save_data();
    low.world.mp = 4;
    reject(&mut load(low), target);
    let mp = g.world().mp;
    capture("teleport", &g);
    pick(&mut g, "Teleport", "Choose 10,4 ");
    assert_eq!(g.world().mp, mp - 5);
    assert_eq!(g.world().player_pos(), Pos { x: 10, y: 4 });
    capture("teleport-after", &g);
    let mut wizard = game(Role::Wizard);
    let before = wizard.world().player_pos();
    pick(&mut wizard, "Teleport", "Random");
    assert_ne!(wizard.world().player_pos(), before);
}
fn standing(tile: T) -> SaveDataV1 {
    let mut s = blank();
    let (level, p) = s
        .world
        .levels
        .levels
        .iter()
        .find_map(|l| {
            let m = &l.map;
            (1..m.height - 1)
                .flat_map(|y| (1..m.width - 1).map(move |x| Pos { x, y }))
                .find(|p| {
                    m.tile(*p).ok() == Some(tile)
                        && s.world.entities.alive_actor_at(l.id, *p).is_none()
                })
                .map(|p| (l.id, p))
        })
        .unwrap();
    at(&mut s, level, p.x, p.y);
    s
}
#[test]
fn wash() {
    let mut g = game(Role::Knight);
    reject(&mut g, act(A::Wipe));
    reject(&mut g, act(A::Sit));
    for tile in [T::Fountain, T::Sink] {
        let mut s = standing(tile);
        s.world
            .entities
            .actor_stats_mut(s.world.player_id)
            .unwrap()
            .hp = 10;
        let mut g = load(s);
        if tile == T::Fountain {
            capture("sit", &g);
        }
        pick(&mut g, "Sit", "Rest");
        assert_eq!(g.world().abilities.face, 5);
        assert_eq!(g.observation().player.blind_turns, 5);
        let mut s = g.to_save_data();
        s.world.status_timers.blind = 4;
        let mut blind = load(s);
        pick(&mut blind, "Wipe", "Clean");
        assert_eq!(blind.observation().player.blind_turns, 3);
        let mut folded = g.to_save_data();
        let mask = give(&mut folded, I::Blindfold);
        let mut folded = load(folded);
        step(
            &mut folded,
            C::Apply {
                item: mask,
                direction: None,
            },
        );
        step(&mut folded, act(A::Wipe));
        assert!(restore(&folded).observation().player.blindfolded);
        assert_eq!(folded.world().abilities.face, 0);
        let mut natural = g.clone();
        for _ in 0..5 {
            step(&mut natural, C::Wait);
        }
        assert_eq!(natural.world().abilities.face, 0);
        pick(&mut g, "Wipe", "Clean");
        assert_eq!(g.world().abilities.face, 0);
        if tile == T::Fountain {
            capture("sit-after", &g);
        }
    }
}
#[test]
fn saddle_shop_and_cat11() {
    let mut s = standing(T::Shop);
    s.world.gold = 250;
    let mut g = load(s);
    capture("shop", &g);
    let gold = g.world().gold;
    pick(&mut g, "Ride", "Order");
    capture("shop-after", &g);
    assert!(g.world().gold < gold);
    assert!(g
        .observation()
        .inventory
        .iter()
        .any(|i| i.kind == I::Saddle));
    let mut s = blank();
    let pet = pony(&s);
    let saddle = give(&mut s, I::Saddle);
    let ring = give(&mut s, I::RingConflict);
    let mount = act(A::Ride { pony: pet, saddle });
    let mut unpaid = s.clone();
    unpaid.world.entities.set_item_unpaid(saddle, true);
    unpaid
        .world
        .entities
        .set_item_unpaid_level(saddle, Some(s.world.current_level));
    reject(&mut load(unpaid), mount);
    let mut g = load(s);
    capture("ride", &g);
    pick(&mut g, "Ride", "Mount");
    assert_eq!(g.world().abilities.mount, Some((pet, saddle)));
    capture("mounted", &g);
    let mut invalid = g.to_save_data();
    invalid.world.abilities.mount = Some((pet, ring));
    assert!(GameSession::from_save_data(invalid).is_err());
    let mut conflict = g.clone();
    step(&mut conflict, C::PutOn { item: ring });
    assert!(conflict.world().has_conflict());
    assert!(conflict.world().abilities.mount.is_none());
    reject(&mut conflict, mount);
    assert_eq!(
        conflict.world().entities.get(pet).unwrap().faction(),
        Some(Faction::Pet)
    );
    let mut starving = conflict.to_save_data();
    starving.world.entities.set_actor_tameness(pet, 1);
    starving.world.entities.set_actor_pet_hunger(pet, 1);
    let mut wild = load(starving);
    while wild.turn() < 20 {
        step(&mut wild, C::Wait);
    }
    assert!(wild.world().has_conflict());
    assert_eq!(
        wild.world().entities.get(pet).unwrap().faction(),
        Some(Faction::Hostile)
    );
    step(&mut wild, C::RemoveRing);
    assert!(!wild.world().has_conflict());
    assert_eq!(
        restore(&wild).world().entities.get(pet).unwrap().faction(),
        Some(Faction::Hostile)
    );
    reject(&mut wild, mount);
    let mut dropped = g.clone();
    step(&mut dropped, C::Drop { item: saddle });
    assert!(dropped.world().abilities.mount.is_none());
    let pos = g.world().player_pos();
    step(&mut g, C::Move(D::East));
    assert_eq!(g.world().entities.actor_location(pet).unwrap().1, pos);
    assert_ne!(pos, g.world().player_pos());
    assert_eq!(restore(&g).world().abilities.mount, Some((pet, saddle)));
    pick(&mut g, "Ride", "Dismount");
    capture("ride-after", &g);
}
#[test]
fn cat16_22_form() {
    for mode in 0..3 {
        let mut s = blank();
        let amulet = give(&mut s, I::AmuletUnchanging);
        let potion = give(&mut s, I::PotionPolymorph);
        let mut g = load(s);
        if mode != 0 {
            step(&mut g, C::PutOn { item: amulet });
        }
        if mode == 2 {
            step(&mut g, C::TakeOff { slot: S::Amulet });
        }
        let gear = g.world().inventory.equipped_melee;
        reject(&mut g, act(A::Howl));
        step(&mut g, C::Quaff { item: potion });
        assert!(!g.world().inventory.contains(potion));
        assert_eq!(g.world().abilities.wolf, if mode == 1 { 0 } else { 10 });
        if mode == 1 {
            continue;
        }
        g = restore(&g);
        let mut death = g.to_save_data();
        death.world.poison_turns = 2;
        death
            .world
            .entities
            .actor_stats_mut(death.world.player_id)
            .unwrap()
            .hp = 1;
        let mut dying = load(death);
        step(&mut dying, C::Wait);
        assert!(!dying.world().player_alive());
        assert_eq!(dying.world().abilities.wolf, 0);
        let mut s = g.to_save_data();
        let id = enemy(&mut s, M::Ettin, 9);
        let mut howl = load(s);
        capture("howl", &howl);
        let hp = howl.world().entities.actor_stats(id).unwrap().hp;
        pick(&mut howl, "Monster", "Wolf");
        capture("howl-after", &howl);
        assert_eq!(howl.world().entities.actor_stats(id).unwrap().hp, hp - 4);
        let hp = g.observation().player.hp;
        for _ in 0..10 {
            step(&mut g, C::Wait);
        }
        assert_eq!(g.world().abilities.wolf, 0);
        assert_eq!(g.world().inventory.equipped_melee, gear);
        assert!(g.observation().player.hp >= hp);
        reject(&mut g, act(A::Howl));
    }
}
#[test]
fn cat24_effect_and_cat06() {
    let (g, _) = equip(I::RingColdResistance);
    let mut s = g.to_save_data();
    move_pet(&mut s);
    let id = enemy(&mut s, M::DemiLich, 11);
    let mut on = load(s.clone());
    let mut off = load(s);
    let hp = on.observation().player.hp;
    let a = step(&mut on, C::Wait);
    let b = step(&mut off, C::TakeOff { slot: S::LeftRing });
    println!("DemiLich cold on={a} off={b}");
    assert!(a.contains("resist the demilich") && b.contains("demilich breathes frost"));
    assert!(off.observation().player.hp < hp);
    assert_eq!(on.observation().player.hp, hp);
    assert!(restore(&on)
        .world()
        .entities
        .get(id)
        .unwrap()
        .is_alive_actor());
    for kind in [M::DemiLich, M::Skeleton, M::Jackal] {
        let mut s = blank();
        move_pet(&mut s);
        let id = enemy(&mut s, kind, 9);
        let mut g = load(s);
        if kind == M::Jackal {
            reject(&mut g, act(A::Turn(id)));
            continue;
        }
        let hp = g.world().entities.actor_stats(id).unwrap().hp;
        if kind == M::DemiLich {
            capture("turn", &g);
        }
        let text = pick(&mut g, "Turn", "Turn ");
        if kind == M::DemiLich {
            assert!(text.contains("resists your holy"));
            assert_eq!(g.world().entities.actor_stats(id).unwrap().hp, hp);
        } else {
            assert_eq!(g.world().entities.actor_stats(id).unwrap().hp, hp - 10);
        }
    }
}

#[test]
fn ride_stairs_hunger_and_death() {
    let mut s = blank();
    let pet = pony(&s);
    let saddle = give(&mut s, I::Saddle);
    let level = s.world.current_level;
    let stairs = s.world.levels.stairs_down_pos(level).unwrap();
    let near = D::ALL
        .into_iter()
        .map(|dir| stairs.offset(dir.delta()))
        .find(|p| {
            s.world.levels.get(level).unwrap().map.tile(*p).ok() == Some(T::Floor)
                && s.world.entities.alive_actor_at(level, *p).is_none()
        })
        .unwrap();
    let mut on_stairs = s.clone();
    at(&mut on_stairs, level, stairs.x, stairs.y);
    on_stairs
        .world
        .entities
        .set_actor_location(pet, level, near);
    let mut g = load(on_stairs);
    pick(&mut g, "Ride", "Mount");
    step(&mut g, C::Descend);
    assert!(g.world().abilities.mount.is_none());
    assert_eq!(
        g.world().entities.actor_location(pet).unwrap().0,
        g.world().current_level()
    );
    assert!(restore(&g).world().inventory.contains(saddle));
    let mut hungry = s.clone();
    hungry.world.entities.set_actor_tameness(pet, 1);
    hungry.world.entities.set_actor_pet_hunger(pet, 1);
    let mut g = load(hungry);
    pick(&mut g, "Ride", "Mount");
    for _ in 1..20 {
        step(&mut g, C::Wait);
    }
    assert_eq!(
        g.world().entities.get(pet).unwrap().faction(),
        Some(Faction::Hostile)
    );
    assert!(restore(&g).world().abilities.mount.is_none());
    reject(&mut g, act(A::Ride { pony: pet, saddle }));
    let mut g = load(s);
    pick(&mut g, "Ride", "Mount");
    let mut death = g.to_save_data();
    death.world.entities.actor_stats_mut(pet).unwrap().hp = 1;
    let enemy = enemy(&mut death, M::Ettin, 6);
    death
        .world
        .entities
        .set_actor_location(enemy, level, Pos { x: 6, y: 3 });
    death
        .world
        .entities
        .actor_stats_mut(enemy)
        .unwrap()
        .hit_bonus = 35;
    let mut g = load(death);
    for _ in 0..5 {
        if g.world().abilities.mount.is_none() {
            break;
        }
        step(&mut g, C::Wait);
    }
    assert!(!g.world().entities.get(pet).unwrap().is_alive_actor());
    assert!(restore(&g).world().abilities.mount.is_none());
}
#[test]
fn special_constraints() {
    let mut s = blank();
    let level = LevelId::main(3);
    at(&mut s, level, 12, 12);
    let mut g = load(s);
    let text = pick(&mut g, "Jump", "West to 10,12");
    assert!(text.contains("TrapTriggered"), "{text}");
    let mut g = game(Role::Knight);
    let mut a = SessionAdapter::from(g.clone());
    assert!(a.control("count/5/Wait").unwrap());
    let stale = a.progress().next.unwrap();
    let book = a.directory("ui");
    let row = book
        .pages
        .iter()
        .find(|p| p.name == "Jump")
        .unwrap()
        .rows
        .iter()
        .find(|r| r.label.starts_with("East "))
        .unwrap();
    a.execute_directory(
        "ui",
        &[Pick {
            token: row.token.clone().unwrap(),
            letter: None,
            amount: 1,
        }],
    )
    .unwrap();
    assert!(a.progress().next.is_none());
    assert!(a.control(&stale).is_err());
    let mut s = g.to_save_data();
    give(&mut s, I::PotionPolymorph);
    let saddle = give(&mut s, I::Saddle);
    g = load(s);
    assert!(g.world().carried_weight() > g.world().carrying_capacity());
    let pet = pony(&g.to_save_data());
    reject(&mut g, act(A::Ride { pony: pet, saddle }));
    let mut supplied = blank();
    let saddle = give(&mut supplied, I::Saddle);
    g = load(supplied);
    pick(&mut g, "Ride", "Mount");
    let mut mounted = g.to_save_data();
    let potion = give(&mut mounted, I::PotionPolymorph);
    g = load(mounted);
    step(&mut g, C::Quaff { item: potion });
    assert!(g.world().abilities.mount.is_none() && g.world().inventory.contains(saddle));
    let mut invalid = g.to_save_data();
    invalid.world.abilities.wolf = 11;
    assert!(GameSession::from_save_data(invalid).is_err());
    let mut invalid = g.to_save_data();
    invalid.world.abilities.face = 6;
    assert!(GameSession::from_save_data(invalid).is_err());
    let mut old = g.to_save_data();
    old.world.abilities = Default::default();
    let potion = give(&mut old, I::PotionPolymorph);
    let mut old = load(old);
    step(&mut old, C::Quaff { item: potion });
    assert_eq!(old.world().abilities.wolf, 0);
}

#[test]
fn no_duplicate_on_reentry() {
    let mut s = standing(T::StairsDown);
    let level = LevelId::main(6);
    let pos = s.world.levels.stairs_down_pos(level).unwrap();
    at(&mut s, level, pos.x, pos.y);
    for modern in [true, false] {
        let mut s = s.clone();
        s.world.abilities.modern = modern;
        let mut g = load(s);
        for _ in 0..2 {
            step(&mut g, C::Descend);
            g = restore(&g);
            assert_eq!(g.world().abilities.awakened, modern);
            let total = g
                .world()
                .entities
                .entities()
                .iter()
                .filter(|e| {
                    matches!(
                        e.actor(),
                        Some((
                            aihack_core::domain::entity::ActorKind::Monster(M::DemiLich),
                            ..
                        ))
                    )
                })
                .count();
            assert_eq!(total, usize::from(modern));
            step(&mut g, C::Ascend);
        }
    }
}
#[path = "gp14/audit89.rs"]
mod audit89;
