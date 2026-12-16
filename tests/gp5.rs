use aihack_ai_contract::{CommandIntent as C, EntityId, ItemKind as I, Pos, Role};
use aihack_core::domain::entity::EntityLocation;
use aihack_runtime::{adapter::SessionAdapter, save::SaveDataV1, GameClient, GameSession};
use aihack_tui::tui::{render_frame, TuiApp, UiRuntimeConfig};
use ratatui::{backend::TestBackend, Terminal};

fn sample() -> SaveDataV1 {
    let mut g = GameSession::try_new(42).unwrap();
    for c in [C::Wait, C::StartCampaign { role: Role::Knight }] {
        assert!(g.submit(c).accepted);
    }
    g.to_save_data()
}
fn load(s: SaveDataV1) -> GameSession {
    GameSession::from_save_data(s).unwrap()
}
fn step(g: &mut GameSession, c: C) {
    let result = g.submit(c);
    assert!(result.accepted, "{c:?} {:?}", result.events);
}
fn restore(g: &GameSession) -> GameSession {
    let bytes = serde_json::to_vec(&g.to_save_data()).unwrap();
    let restored = load(serde_json::from_slice(&bytes).unwrap());
    assert_eq!(restored.revision(), g.revision());
    assert_eq!(restored.observation(), g.observation());
    assert!(bytes == serde_json::to_vec(&restored.to_save_data()).unwrap());
    restored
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
    let l = s.world.inventory.add_existing_with_next_letter(id).unwrap();
    s.world.entities.set_item_letter(id, l);
    id
}
fn screen(g: &GameSession, w: u16) -> String {
    let mut app = TuiApp::new(g.clone(), UiRuntimeConfig::default());
    let mut t = Terminal::new(TestBackend::new(w, 24)).unwrap();
    t.draw(|f| render_frame(f, &mut app)).unwrap();
    let b = t.backend().buffer();
    let out = (0..24)
        .map(|y| (0..w).map(|x| b[(x, y)].symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(app.revision(), g.revision());
    println!("{out}");
    out
}
fn log(g: &GameSession) -> String {
    SessionAdapter::from(g.clone()).view("gp5").log.join(" | ")
}
fn capture(g: &GameSession, name: &str) {
    if let Some(dir) = std::env::var_os("AIHACK_GP5_CAPTURE") {
        let file =
            std::fs::File::create_new(std::path::Path::new(&dir).join(format!("{name}.json")))
                .unwrap();
        serde_json::to_writer_pretty(file, &g.to_save_data()).unwrap();
    }
}
fn burden() -> SaveDataV1 {
    let mut s = sample();
    s.world
        .entities
        .set_item_quantity(s.world.inventory.entries[3].item, 3);
    s.world
        .entities
        .spawn_item(
            I::LongSword,
            EntityLocation::OnMap {
                level: s.world.current_level,
                pos: Pos { x: 8, y: 4 },
            },
        )
        .unwrap();
    s.world.campaign.as_mut().unwrap().prayer_timeout = 80;
    s
}
#[test]
fn compact_hazards() {
    let mut s = burden();
    s.world.paralysis_turns = 2;
    s.world.poison_turns = 3;
    s.world.nutrition = 50;
    s.world.status_timers.confused = 4;
    let g = load(s);
    capture(&g, "danger");
    for w in [60, 80] {
        let text = screen(&g, w);
        assert!(text.contains("wait (.)"));
        assert!(text.contains("CONF:4"));
        assert!(text.contains("PAR:2") && text.contains("POIS:3") && text.contains("WEAK"));
    }
}
#[test]
fn floor_and_prayer() {
    let mut g = load(burden());
    capture(&g, "floor");
    for w in [60, 80] {
        let text = screen(&g, w);
        assert!(
            (text.contains("Floor: long sword x1") || text.contains("Underfoot: long sword x1"))
                && text.contains("wrath risk: 80")
                && text.contains("160/140 (+20)")
        );
    }
    step(&mut g, C::Pray);
    let text = screen(&g, 60);
    assert!(
        text.contains("Floor: long sword x1")
            && text.contains("7 damage")
            && text.contains("wrath risk: 179")
            && text.contains("160/140")
    );
    assert!(log(&restore(&g)).contains("luck -1"));
}
#[test]
fn anger_alone_is_not_a_zero_turn_wait() {
    let mut s = sample();
    s.world.campaign.as_mut().unwrap().god_anger = 1;
    let mut g = load(s);
    let warning = SessionAdapter::from(g.clone()).view("gp5").prayer;
    println!("{warning}");
    step(&mut g, C::Pray);
    assert!(log(&g).contains("luck -1"));
    assert!(
        warning.contains("risk") && warning.contains("anger 1") && !warning.contains("0 turns")
    );
}
#[test]
fn lasting_equipment_does_not_expire_with_a_timer() {
    let mut s = sample();
    let ring = give(&mut s, I::RingLevitation);
    let mut g = load(s);
    step(&mut g, C::PutOn { item: ring });
    let mut s = g.to_save_data();
    s.world.status_timers.levitation = 1;
    let mut g = load(s);
    step(&mut g, C::Wait);
    let g = restore(&g);
    assert!(g.world().is_levitating());
    println!("{}", log(&g));
    assert!(!log(&g).contains("float gently to the floor"));
}
#[test]
fn wrath_survives_multiple_expirations() {
    let mut s = burden();
    let t = &mut s.world.status_timers;
    t.blind = 1;
    t.confused = 1;
    t.stunned = 1;
    t.hallucinating = 1;
    t.fast = 1;
    t.levitation = 1;
    t.invisible = 1;
    s.world.hallucinating = true;
    let mut g = load(s);
    step(&mut g, C::Pray);
    let g = restore(&g);
    println!("{}", log(&g));
    assert!(log(&g).contains("damage") && log(&g).contains("luck -1"));
    let project = |game: &GameSession| {
        serde_json::to_value(SessionAdapter::from(game.clone()).view("gp5")).unwrap()
    };
    let result = project(&g);
    let index = result["prayerLogIndex"]
        .as_u64()
        .expect("missing current prayer position") as usize;
    assert!(result["log"][index].as_str().unwrap().contains("luck -1"));
    assert!(result["log"][index + 1]
        .as_str()
        .unwrap()
        .contains("damage"));
    let mut next = g;
    step(&mut next, C::Wait);
    assert!(project(&next).get("prayerLogIndex").is_none());
}

#[test]
fn danger_recovery_and_hunger_thresholds() {
    let mut s = burden();
    s.world.paralysis_turns = 2;
    s.world.poison_turns = 3;
    s.world.nutrition = 50;
    s.world.status_timers.confused = 4;
    let mut g = load(s);
    let initial = g.to_save_data();
    assert!(!g.submit(C::Pray).accepted);
    assert_eq!(g.to_save_data(), initial);
    for n in 1..=3 {
        step(&mut g, C::Wait);
        let p = g.observation().player;
        println!(
            "danger turn={n} hp={} poison={} paralysis={} confusion={} food={}",
            p.hp, p.poison_turns, p.paralysis_turns, p.confused_turns, p.hunger
        );
        assert_eq!(p.hp, 28 - i16::from(n));
        assert_eq!(p.poison_turns, 3 - n);
        assert_eq!(p.paralysis_turns, 2u8.saturating_sub(n));
        assert_eq!(g.observation().legal_actions.contains(&C::Pray), n >= 2);
        if n == 1 {
            capture(&g, "danger-1");
            let text = screen(&g, 60);
            assert!(
                text.contains("suffer from poison")
                    && text.contains("Floor: long sword x1")
                    && text.contains("PAR:1")
            );
            g = restore(&g);
        }
    }
    for (nutrition, label) in [
        (1002, "Satiated"),
        (151, "Hungry"),
        (51, "Weak"),
        (1, "Fainting"),
    ] {
        let mut s = sample();
        s.world.nutrition = nutrition;
        let mut g = load(s);
        step(&mut g, C::Wait);
        let v = SessionAdapter::from(g.clone()).view("gp5");
        assert!(v.hud.conditions.iter().any(|c| c.label == label));
        if nutrition == 1 {
            assert_eq!(g.observation().player.paralysis_turns, 1);
        }
    }
}
#[test]
fn timed_potion_cure_and_blindfold() {
    let mut s = sample();
    let blind = give(&mut s, I::PotionBlindness);
    let cure = give(&mut s, I::PotionCure);
    let mask = give(&mut s, I::Blindfold);
    let mut g = load(s);
    step(&mut g, C::Quaff { item: blind });
    assert_eq!(g.observation().player.blind_turns, 11);
    step(
        &mut g,
        C::Apply {
            item: mask,
            direction: None,
        },
    );
    let mut s = g.to_save_data();
    s.world.status_timers.blind = 1;
    let mut g = load(s);
    step(&mut g, C::Wait);
    assert!(g.observation().player.blindfolded);
    assert!(!log(&g).contains("see again"));
    step(
        &mut g,
        C::Apply {
            item: mask,
            direction: None,
        },
    );
    assert!(!g.observation().player.blindfolded);
    let mut s = g.to_save_data();
    s.world.poison_turns = 2;
    s.world.status_timers.confused = 3;
    s.world.status_timers.stunned = 4;
    s.world.hallucinating = true;
    s.world.status_timers.hallucinating = 5;
    let mut g = load(s);
    let effects = SessionAdapter::from(g.clone()).view("gp5").hud.conditions;
    for label in ["Poison 2", "Confused 3", "Stunned 4", "Hallucinating 5"] {
        assert!(effects.iter().any(|e| e.label == label));
    }
    step(&mut g, C::Quaff { item: cure });
    assert!(SessionAdapter::from(restore(&g))
        .view("gp5")
        .hud
        .conditions
        .is_empty());
}
#[test]
fn timed_and_equipped_effects() {
    for (kind, gear, label, message) in [
        (I::PotionSpeed, I::ArmorSpeedBoots, "Fast", "slowing down"),
        (
            I::PotionLevitation,
            I::RingLevitation,
            "Levitation",
            "gently to the floor",
        ),
        (
            I::PotionInvisibility,
            I::RingInvisibility,
            "Invisible",
            "returns to visibility",
        ),
    ] {
        let mut s = sample();
        let potion = give(&mut s, kind);
        let item = give(&mut s, gear);
        let mut g = load(s);
        step(&mut g, C::Quaff { item: potion });
        let active = |g: &GameSession| {
            SessionAdapter::from(g.clone())
                .view("gp5")
                .hud
                .conditions
                .into_iter()
                .map(|c| c.label)
                .collect::<Vec<_>>()
        };
        assert!(active(&g).contains(&format!("{label} 19")));
        let mut s = g.to_save_data();
        s.world.status_timers.fast = u8::from(kind == I::PotionSpeed);
        s.world.status_timers.invisible = u8::from(kind == I::PotionInvisibility);
        s.world.status_timers.levitation = u8::from(kind == I::PotionLevitation);
        let mut normal = load(s.clone());
        step(&mut normal, C::Wait);
        assert!(log(&normal).contains(message));
        let mut g = load(s);
        step(
            &mut g,
            if gear == I::ArmorSpeedBoots {
                C::Wear { item }
            } else {
                C::PutOn { item }
            },
        );
        assert!(active(&g).contains(&format!("{label} (equipped)")));
        assert!(!log(&restore(&g)).contains(message));
        assert!(format!("{:?}", g.to_save_data().event_log).contains(message));
        let slot = g.world().inventory.slot_of(item).unwrap();
        step(&mut g, C::TakeOff { slot });
        assert!(!active(&g).iter().any(|l| l.starts_with(label)));
    }
}

#[test]
fn shorter_duration_does_not_replace_longer_status() {
    let mut s = sample();
    let item = give(&mut s, I::PotionConfusion);
    s.world
        .entities
        .set_item_buc(item, aihack_ai_contract::BucStatus::Blessed);
    s.world.status_timers.confused = 16;
    let mut g = load(s);
    step(&mut g, C::Quaff { item });
    assert_eq!(restore(&g).observation().player.confused_turns, 15);
    assert!(screen(&g, 60).contains("CONF:15"));
}

#[test]
fn anger_overrides_aligned_altar_recovery() {
    let mut s = sample();
    let level = aihack_core::ids::LevelId::main(3);
    let map = s.world.levels.map(level).unwrap();
    let pos = (0..map.height)
        .flat_map(|y| (0..map.width).map(move |x| Pos { x, y }))
        .find(|&p| map.tile(p) == Ok(aihack_ai_contract::TileKind::Altar))
        .unwrap();
    s.world.current_level = level;
    s.world
        .entities
        .set_actor_location(s.world.player_id, level, pos);
    s.world
        .entities
        .actor_stats_mut(s.world.player_id)
        .unwrap()
        .hp = 20;
    s.world.mp = 1;
    let water = give(&mut s, I::PotionWater);
    for anger in [0, 1] {
        s.world.campaign.as_mut().unwrap().god_anger = anger;
        let mut g = load(s.clone());
        let hint = SessionAdapter::from(g.clone()).view("gp5").prayer;
        assert!(hint.contains("aligned altar"));
        assert_eq!(hint.contains("wrath risk"), anger > 0);
        step(&mut g, C::Pray);
        let p = restore(&g).observation().player;
        println!(
            "altar {hint} HP {} MP {} luck {} {}",
            p.hp,
            p.mp,
            p.luck,
            log(&g)
        );
        let blessed = g.world().entities.get(water).unwrap().item_buc()
            == Some(aihack_ai_contract::BucStatus::Blessed);
        assert_eq!(blessed, anger == 0);
        if anger == 0 {
            assert!(p.hp > 20);
            assert_eq!(p.mp, p.max_mp);
            assert_eq!(p.luck, 1);
        } else {
            assert!(p.hp < 20);
            assert_eq!(p.mp, 1);
            assert_eq!(p.luck, -1);
        }
    }
}
