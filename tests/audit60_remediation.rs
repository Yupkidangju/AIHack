use aihack_ai_contract::{CommandIntent as C, Direction as D, Role};
use aihack_runtime::{adapter::SessionAdapter, GameClient, GameSession};
fn fresh(role: Role) -> GameSession {
    let mut g = GameSession::try_new(42).unwrap();
    step(&mut g, C::Wait);
    step(&mut g, C::StartCampaign { role });
    g
}
fn step(g: &mut GameSession, c: C) {
    let r = g.submit(c);
    assert!(r.accepted, "{c:?} {:?}", r.events);
}
fn public(g: &GameSession) -> serde_json::Value {
    serde_json::to_value(SessionAdapter::from(g.clone()).view("test")).unwrap()
}
fn restore(g: &GameSession) -> GameSession {
    GameSession::from_save_data(
        serde_json::from_slice(&serde_json::to_vec(&g.to_save_data()).unwrap()).unwrap(),
    )
    .unwrap()
}
// AttackProfile.name은 저장되지 않는다. 직렬화 전체와 공개 결과를 확인한 뒤 복원한 세션에서 계속한다.
fn resume_checked(g: &GameSession) -> GameSession {
    let next = restore(g);
    assert!(
        serde_json::to_vec(&next.to_save_data()).unwrap()
            == serde_json::to_vec(&g.to_save_data()).unwrap(),
        "save bytes changed at turn {}",
        g.turn()
    );
    assert_eq!(next.revision(), g.revision());
    assert_eq!(next.observation(), g.observation());
    assert_eq!(public(&next), public(g));
    next
}
fn heavy() -> GameSession {
    if let Some(dir) = std::env::var_os("AIHACK_A60_DIR") {
        return GameSession::from_save_data(
            serde_json::from_slice(
                &std::fs::read(std::path::PathBuf::from(dir).join("loot-save.json")).unwrap(),
            )
            .unwrap(),
        )
        .unwrap();
    }
    let mut g = fresh(Role::Knight);
    let bag = g.observation().inventory;
    step(&mut g, C::Wield { item: bag[0].item });
    for item in &bag[1..3] {
        step(&mut g, C::Wear { item: item.item });
    }
    let mut path = include_str!("fixtures/v04_p6/win.keys")
        .lines()
        .next()
        .unwrap()
        .split_whitespace()
        .nth(2)
        .unwrap()[6..]
        .chars();
    while let Some(k) = path.next() {
        let c = match k {
            'l' => C::Move(D::East),
            'j' => C::Move(D::South),
            'o' => {
                assert_eq!(path.next(), Some('l'));
                C::Open(D::East)
            }
            _ => unreachable!(),
        };
        step(&mut g, c)
    }
    for c in [
        C::Move(D::East),
        C::Move(D::East),
        C::Pickup,
        C::Move(D::East),
        C::Pickup,
    ] {
        step(&mut g, c)
    }
    assert!(public(&g)["log"]
        .as_array()
        .unwrap()
        .iter()
        .any(|s| s.as_str().unwrap().contains("160/140")));
    g
}
#[test]
fn overload_and_recovery() {
    let g = heavy();
    assert_eq!(g.turn(), 37);
    for mut x in [g.clone(), restore(&g)] {
        let v = public(&x);
        assert_eq!(v["inventory"].as_array().unwrap().len(), 5);
        assert!(v["blockedMoves"]["West"]
            .as_str()
            .unwrap_or_default()
            .contains("160/140"));
        let before = x.to_save_data();
        assert!(!x.submit(C::Move(D::West)).accepted);
        assert_eq!(before, x.to_save_data());
        let item = x.observation().inventory[4].item;
        step(&mut x, C::Quaff { item });
        assert_eq!(x.world().carried_weight(), 140);
        step(&mut x, C::Move(D::West));
        assert_eq!(x.turn(), 39);
    }
}
#[test]
fn corner_and_equipment() {
    let mut g = fresh(Role::Knight);
    for dir in [D::NorthWest, D::West, D::NorthWest] {
        step(&mut g, C::Move(dir))
    }
    let v = public(&g);
    assert!(v["blockedMoves"]["SouthEast"]
        .as_str()
        .unwrap_or_default()
        .contains("creature"));
    assert!(!v["blockedMoves"].to_string().contains("EntityId"));
    let item = g.observation().inventory[1].item;
    step(&mut g, C::Wear { item });
    assert!(public(&g)["actions"]
        .as_array()
        .unwrap()
        .iter()
        .any(|a| a["kind"] == "TakeOff" && a["letter"] == "b"));
}
#[test]
fn floor_choice_and_receipts() {
    let mut g = fresh(Role::Knight);
    let bag = g.observation().inventory;
    for i in [1, 0] {
        step(&mut g, C::Drop { item: bag[i].item });
    }
    let mut h = SessionAdapter::from(restore(&g));
    let v = h.view("test");
    let rows: Vec<_> = v.actions.iter().filter(|a| a.kind == "Pickup").collect();
    assert_eq!(rows.len(), 2);
    let id = &rows
        .iter()
        .find(|a| a.label.contains("leather armor"))
        .unwrap()
        .action_id;
    assert!(h.choose("test", id).unwrap().accepted);
    assert!(h.choose("test", id).is_none());
    assert!(h
        .observation()
        .inventory
        .iter()
        .any(|x| x.item == bag[1].item));
    assert!(!h
        .observation()
        .inventory
        .iter()
        .any(|x| x.item == bag[0].item));
    let log = h.view("test").log.join(" ");
    assert!(log.contains("long sword") && log.contains("leather armor"));
}
#[test]
fn prayer_clock() {
    let mut g = fresh(Role::Knight);
    step(&mut g, C::Pray);
    let v = public(&g);
    let hint = v["prayer"].as_str().unwrap_or_default();
    assert!(hint.contains("19") && hint.contains("99"));
    for _ in 0..19 {
        step(&mut g, C::Wait)
    }
    let v = public(&restore(&g));
    assert!(
        v["prayer"].as_str().unwrap().contains("80")
            && v["prayer"].as_str().unwrap().contains("risk")
    );
    step(&mut g, C::Pray);
    assert_eq!(g.turn(), 21);
    assert_eq!(g.observation().player.hp, 25)
}

// 이력 검사는 저장 사본의 지식을 조절한다. 자연 진행 경로와 구분한다.
#[test]
fn history_uses_the_old_appearance_after_consumption_and_identification() {
    use aihack_ai_contract::ItemKind;
    let mut data = fresh(Role::Knight).to_save_data();
    data.world
        .identified_items
        .retain(|&kind| kind != ItemKind::PotionHealing);
    let mut g = GameSession::from_save_data(data).unwrap();
    let item = g.observation().inventory[4].clone();
    let appearance = item.appearance.unwrap();
    step(&mut g, C::Quaff { item: item.item });
    let mut saved = g.to_save_data();
    assert!(!g
        .observation()
        .inventory
        .iter()
        .any(|i| i.item == item.item));
    if !saved
        .world
        .identified_items
        .contains(&ItemKind::PotionHealing)
    {
        saved.world.identified_items.push(ItemKind::PotionHealing);
    }
    let loaded = GameSession::from_save_data(saved.clone()).unwrap();
    let v = public(&restore(&loaded));
    let line = v["log"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|v| v.as_str())
        .find(|l| l.contains("consumed"))
        .unwrap();
    assert!(line.contains(&appearance) && line.contains("e ") && line.contains("x1"));
    assert!(!line.contains("healing potion"));
    let mut invalid = saved.clone();
    invalid
        .item_notes
        .insert(invalid.event_log.len(), "a fictitious".into());
    assert!(GameSession::from_save_data(invalid).is_err());
    saved.item_notes.clear();
    let legacy = public(&GameSession::from_save_data(saved).unwrap());
    assert!(legacy["log"].to_string().contains("consumed item"));
}
#[test]
fn throwing_and_picking_up_retains_letters_and_never_adds_an_unseen_coordinate() {
    let mut g = fresh(Role::Knight);
    let item = g.observation().inventory[0].item;
    step(&mut g, C::Drop { item });
    step(&mut g, C::Pickup);
    step(
        &mut g,
        C::Throw {
            item,
            direction: D::East,
        },
    );
    let v = public(&restore(&g));
    let log = v["log"].as_array().unwrap();
    for verb in ["drop", "pickup", "threw"] {
        assert!(
            log.iter().any(|l| l
                .as_str()
                .is_some_and(|s| s.contains(verb) && s.contains("a long sword x1"))),
            "{log:?}"
        );
    }
    let mut legacy = g.to_save_data();
    legacy.seen_landings.clear();
    let masked = public(&GameSession::from_save_data(legacy).unwrap());
    assert!(masked["log"].to_string().contains("threw a long sword x1"));
    assert!(!masked["log"].to_string().contains("(13,4)"));
}
#[test]
fn altar_risk_uses_visible_alignment_and_matches_the_engine() {
    use aihack_core::{campaign::Alignment, domain::tile::TileKind, ids::LevelId, position::Pos};
    for alignment in [Alignment::Lawful, Alignment::Chaotic] {
        let mut data = fresh(Role::Knight).to_save_data();
        let level = LevelId::main(3);
        let map = data.world.levels.map(level).unwrap();
        let pos = (0..map.height)
            .flat_map(|y| (0..map.width).map(move |x| Pos { x, y }))
            .find(|&p| matches!(map.tile(p), Ok(TileKind::Altar)))
            .unwrap();
        data.world
            .levels
            .get_mut(level)
            .unwrap()
            .set_altar_alignment(pos, alignment);
        data.world.current_level = level;
        data.world
            .entities
            .set_actor_location(data.world.player_id, level, pos);
        let mut g = GameSession::from_save_data(data).unwrap();
        let hostile = alignment == Alignment::Chaotic;
        let status = aihack_runtime::adapter::prayer_status(&g.observation());
        assert_eq!(status.contains("hostile"), hostile);
        let mut unknown = g.observation();
        for cell in &mut unknown.visible_tiles {
            cell.visible = false
        }
        assert!(!aihack_runtime::adapter::prayer_status(&unknown).contains("hostile"));
        step(&mut g, C::Pray);
        assert_eq!(g.observation().campaign.unwrap().god_anger > 0, hostile);
        let log = public(&restore(&g))["log"].to_string();
        assert!(
            log.contains(if hostile { "luck -2" } else { "luck +1" }),
            "{log}"
        );
    }
}
#[test]
fn classic_real_keys_in_a_compact_terminal() {
    use aihack_tui::tui::{
        render_frame, runtime_event_to_candidate, TuiApp, UiClock, UiRuntimeConfig,
    };
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    use ratatui::{backend::TestBackend, Terminal};
    use std::{
        sync::{
            atomic::{AtomicU64, Ordering},
            Arc,
        },
        time::Duration,
    };
    #[derive(Default)]
    struct Clock(AtomicU64);
    impl UiClock for Clock {
        fn now(&self) -> Duration {
            Duration::from_millis(self.0.load(Ordering::Relaxed))
        }
    }
    let clock = Arc::new(Clock::default());
    let start = |g| {
        TuiApp::new_with_llm_enabled_and_clock(g, UiRuntimeConfig::default(), false, clock.clone())
    };
    let send = |app: &mut TuiApp, keys: &str| {
        for ch in keys.chars() {
            clock.0.fetch_add(700, Ordering::Relaxed);
            app.release_transition_gesture_on_idle();
            app.release_transition_gesture_on_idle();
            let event = Event::Key(KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE));
            if let Some(cmd) = runtime_event_to_candidate(event, 80, 24, app) {
                assert!(!app.handle_candidate_owned(cmd).unwrap());
            }
        }
    };
    let render = |app: &mut TuiApp, width| {
        let height = if width == 136 { 42 } else { 24 };
        let mut term = Terminal::new(TestBackend::new(width, height)).unwrap();
        term.draw(|f| render_frame(f, app)).unwrap();
        let b = term.backend().buffer();
        (0..height)
            .map(|y| (0..width).map(|x| b[(x, y)].symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    };
    let mut app = start(heavy());
    send(&mut app, "p");
    send(&mut app, &".".repeat(19));
    let rev = app.revision();
    for width in [60, 80, 136] {
        let screen = render(&mut app, width);
        println!("{screen}");
        assert!(screen.contains("160/140 (+20): drop") && screen.contains("wrath risk: 80"));
        assert_eq!(app.revision(), rev);
    }
    send(&mut app, "p");
    assert_eq!(app.revision().turn, 58);
    assert_eq!(app.observation().player.hp, 20);
    let direct = app.revision();
    let mut menu_app = start(heavy());
    send(&mut menu_app, "p");
    send(&mut menu_app, &".".repeat(19));
    send(&mut menu_app, "?");
    let screen = render(&mut menu_app, 80);
    assert!(screen.matches("wrath risk: 80").count() >= 2, "{screen}");
    send(&mut menu_app, "p");
    assert_eq!(menu_app.revision(), direct);
    assert_eq!(app.observation(), menu_app.observation());
    let mut app = start(swords([0, 3], true));
    let screen = render(&mut app, 80);
    assert!(
        screen.contains("long sword x1 +0") && screen.contains("long sword x1 +3"),
        "{screen}"
    );
    send(&mut app, ",");
    let screen = render(&mut app, 80);
    assert!(
        screen.contains("Pickup long sword x1 +0") && screen.contains("Pickup long sword x1 +3"),
        "{screen}"
    );
    send(&mut app, "2");
    assert_eq!(
        app.observation()
            .inventory
            .last()
            .unwrap()
            .facts
            .as_ref()
            .unwrap()
            .bonus,
        Some(3)
    );
    let mut app = start(heavy());
    let before = app.revision();
    send(&mut app, "h");
    assert_eq!(app.revision(), before);
    assert!(render(&mut app, 60).contains("160/140 (+20): drop"));
    send(&mut app, "dah");
    assert_eq!(app.revision().turn, 39);
    let mut app = start(fresh(Role::Knight));
    send(&mut app, "7473");
    assert_eq!(app.revision().turn, 3);
    assert!(render(&mut app, 80).contains("Diagonal blocked by creature"));
    let mut app = start(fresh(Role::Knight));
    send(&mut app, "dbda");
    let screen = render(&mut app, 80);
    assert!(
        screen.contains("Underfoot: long sword x1") && screen.contains("leather armor x1"),
        "{screen}"
    );
    send(&mut app, ",2");
    assert_eq!(app.revision().turn, 3);
    assert!(render(&mut app, 80).contains("leather armor x1"));
    send(&mut app, "M");
    assert!(render(&mut app, 80).contains("drop a long sword"));
    let mut app = start(fresh(Role::Knight));
    send(&mut app, "pp");
    assert_eq!(app.revision().turn, 1);
    assert!(render(&mut app, 80).contains("wait 19"));
    send(&mut app, &".".repeat(19));
    assert!(render(&mut app, 80).contains("risk"));
    send(&mut app, "p");
    assert_eq!(app.observation().player.hp, 25);
    let mut app = start(fresh(Role::Mage));
    send(&mut app, "zb1");
    assert_eq!(app.revision().turn, 1);
    assert_eq!(
        app.observation().inventory[1].facts.as_ref().unwrap().uses,
        Some(2)
    );
}
#[test]
fn legacy_overload_uses_the_actual_legacy_limit() {
    let mut data: aihack_runtime::save::SaveDataV1 =
        serde_json::from_str(include_str!("fixtures/a42_registry_old_v1.json")).unwrap();
    let owner = data.world.player_id;
    for _ in 0..2 {
        let id = data
            .world
            .entities
            .spawn_item(
                aihack_ai_contract::ItemKind::FoodRation,
                aihack_core::domain::entity::EntityLocation::Inventory { owner },
            )
            .unwrap();
        let letter = data
            .world
            .inventory
            .add_existing_with_next_letter(id)
            .unwrap();
        data.world.entities.set_item_letter(id, letter);
    }
    let g = GameSession::from_save_data(data).unwrap();
    assert!(g.world().carried_weight() > g.world().carrying_capacity());
    let status = public(&g);
    assert!(
        status["overload"]
            .as_str()
            .unwrap_or_default()
            .contains("/80"),
        "{:?}",
        status["overload"]
    );
}

fn audit61_sample(file: &str) -> Option<GameSession> {
    let path = std::path::PathBuf::from(std::env::var_os("AIHACK_A61_DIR")?).join(file);
    Some(
        GameSession::from_save_data(serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap())
            .unwrap(),
    )
}
fn swords(bonuses: [i8; 2], known: bool) -> GameSession {
    use aihack_ai_contract::{ItemKind, Pos};
    use aihack_core::domain::entity::EntityLocation;
    let mut s = fresh(Role::Knight).to_save_data();
    for bonus in bonuses {
        let id = s
            .world
            .entities
            .spawn_item(
                ItemKind::LongSword,
                EntityLocation::OnMap {
                    level: s.world.current_level,
                    pos: Pos { x: 8, y: 4 },
                },
            )
            .unwrap();
        s.world.entities.set_item_enchantment(id, bonus);
        s.world.entities.set_item_buc_known(id, true);
        s.world.entities.set_item_enchant_known(id, known);
    }
    GameSession::from_save_data(s).unwrap()
}
#[test]
fn audit61_floor_facts() {
    let hidden = public(&swords([0, 3], false));
    let choices: Vec<_> = hidden["actions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["kind"] == "Pickup")
        .collect();
    assert_eq!(choices.len(), 2);
    assert_eq!(choices[0]["label"], choices[1]["label"]);
    assert!(!choices[0]["label"].as_str().unwrap().contains('+'));
    assert_eq!(hidden["underfoot"][0], hidden["underfoot"][1]);
    let mut data = fresh(Role::Knight).to_save_data();
    let pos = aihack_core::domain::entity::EntityLocation::OnMap {
        level: data.world.current_level,
        pos: aihack_ai_contract::Pos { x: 8, y: 4 },
    };
    let wand = data
        .world
        .entities
        .spawn_item(aihack_ai_contract::ItemKind::WandMagicMissile, pos)
        .unwrap();
    data.world.entities.set_item_charges(wand, Some(0));
    data.world.entities.set_item_enchant_known(wand, true);
    let sword = data
        .world
        .entities
        .spawn_item(aihack_ai_contract::ItemKind::LongSword, pos)
        .unwrap();
    data.world.entities.set_item_erosion(sword, 1);
    let labels = public(&GameSession::from_save_data(data).unwrap())["underfoot"].to_string();
    assert!(
        labels.contains("uses 0") && labels.contains("erosion 1"),
        "{labels}"
    );
    for (g, values) in [
        (
            audit61_sample("pair.json").unwrap_or_else(|| swords([0, 3], true)),
            [0, 3],
        ),
        (swords([3, 0], true), [3, 0]),
    ] {
        let v = SessionAdapter::from(restore(&g)).view("test");
        let rows: Vec<_> = v.actions.iter().filter(|a| a.kind == "Pickup").collect();
        assert_eq!(rows.len(), 2);
        println!(
            "floor {:?} / {:?}",
            v.underfoot,
            rows.iter().map(|a| &a.label).collect::<Vec<_>>()
        );
        for (i, n) in values.into_iter().enumerate() {
            assert!(v.underfoot[i].contains(&format!("{n:+}")));
            assert!(rows[i].label.contains(&v.underfoot[i]));
            let mut h = SessionAdapter::from(g.clone());
            assert!(h.choose("test", &rows[i].action_id).unwrap().accepted);
            assert_eq!(
                h.observation()
                    .inventory
                    .last()
                    .unwrap()
                    .facts
                    .as_ref()
                    .unwrap()
                    .bonus,
                Some(n)
            );
        }
    }
}
#[test]
fn audit61_buy() {
    use aihack_ai_contract::{ItemKind as I, Pos, TileKind};
    use aihack_core::ids::LevelId;
    let mut g = audit61_sample("shop.json").unwrap_or_else(|| {
        let mut s = fresh(Role::Knight).to_save_data();
        let id = LevelId::main(2);
        let m = s.world.levels.map(id).unwrap();
        let at = (0..m.height)
            .flat_map(|y| (0..m.width).map(move |x| Pos { x, y }))
            .find(|p| m.tile(*p) == Ok(TileKind::Shop))
            .unwrap();
        s.world
            .entities
            .set_actor_location(s.world.player_id, id, at);
        s.world.current_level = id;
        s.world.gold = 1000;
        GameSession::from_save_data(s).unwrap()
    });
    let mut lines = vec![];
    for (kind, gold, wt) in [
        (I::FoodRation, 955, 140),
        (I::FoodRation, 910, 160),
        (I::PotionCure, 820, 180),
    ] {
        step(&mut g, C::Buy { kind });
        let saved = g.to_save_data();
        assert_eq!(saved.world.gold, gold);
        assert_eq!(g.observation().campaign.unwrap().carried_weight, wt);
        g = resume_checked(&g);
        lines.push(
            SessionAdapter::from(g.clone())
                .view("test")
                .log
                .into_iter()
                .rev()
                .find(|l| l.contains("pickup"))
                .unwrap(),
        );
    }
    assert_eq!(g.turn(), 3);
    if let Some(old) = audit61_sample("shop-final.json") {
        let mut a = old.to_save_data();
        let mut b = g.to_save_data();
        a.item_notes.clear();
        b.item_notes.clear();
        assert_eq!(a, b);
    }
    println!("receipts {lines:?}");
    for (line, expected) in
        lines
            .iter()
            .zip(["d food ration x1", "d food ration x1", "f murky potion x1"])
    {
        assert!(line.contains(expected) && line.contains("+20 wt"));
    }
}
#[test]
fn audit61_prayer_effect() {
    for (luck, expected) in [(0, "luck +1"), (13, "luck unchanged")] {
        let mut data = fresh(Role::Knight).to_save_data();
        data.world.luck = luck;
        let mut g = GameSession::from_save_data(data).unwrap();
        step(&mut g, C::Pray);
        let log = public(&restore(&g))["log"].to_string();
        println!("prayer {log}");
        assert!(log.contains(expected));
    }
}

#[test]
fn audit61_prayer_save_and_rules() {
    let mut g = heavy();
    step(&mut g, C::Pray);
    let mut bad = g.to_save_data();
    let index = *bad.prayer_luck.keys().next().unwrap();
    bad.prayer_luck.insert(index, 4);
    assert!(GameSession::from_save_data(bad).is_err());
    for _ in 0..19 {
        step(&mut g, C::Wait)
    }
    for name in ["combined-0.json", "combined-1.json"] {
        if name == "combined-1.json" {
            step(&mut g, C::Pray);
            assert!(public(&g)["log"].to_string().contains("luck -1"));
        }
        let mut save = g.to_save_data();
        g = resume_checked(&g);
        if let Some(dir) = std::env::var_os("AIHACK_GP5_CAPTURE") {
            let path = std::path::Path::new(&dir).join(format!("heavy-{}.json", save.turn));
            serde_json::to_writer_pretty(std::fs::File::create_new(path).unwrap(), &save).unwrap();
        }
        save.prayer_luck.clear();
        if let Some(old) = audit61_sample(name) {
            assert_eq!(save, old.to_save_data());
            println!(
                "{name} matched world, events, turn {}, RNG {:?}",
                save.turn, save.rng_state
            );
        }
        let legacy = GameSession::from_save_data(save).unwrap();
        assert!(!public(&legacy)["log"].to_string().contains("luck "));
    }
}

#[test]
fn audit61_legacy_prayer_clamp() {
    let mut data: aihack_runtime::save::SaveDataV1 =
        serde_json::from_str(include_str!("fixtures/a42_registry_old_v1.json")).unwrap();
    data.world.luck = 8;
    let mut g = GameSession::from_save_data(data).unwrap();
    step(&mut g, C::Pray);
    assert!(public(&g)["log"].to_string().contains("luck -5"));
    assert_eq!(restore(&g).observation(), g.observation());
}
