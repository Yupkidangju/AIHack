use super::*;
use aihack_core::{
    action::Interaction as H,
    domain::{item::BucStatus as B, tile::TrapKind},
};
use aihack_runtime::adapter::{field::Pick, SessionAdapter};
fn ok(g: &mut GameSession, c: C) {
    let t = g.turn();
    let out = g.submit(c);
    assert!(out.accepted && out.turn_advanced, "{c:?} {:?}", out.events);
    assert_eq!(g.turn(), t + 1);
}
fn no(g: &mut GameSession, c: C) {
    let before = g.to_save_data();
    assert!(!g.submit(c).accepted, "{c:?}");
    assert!(before == g.to_save_data());
}
fn row(a: &mut SessionAdapter, name: &str, pattern: &str) -> Pick {
    let b = a.directory("h");
    let page = b.pages.iter().find(|p| p.name == name).unwrap();
    let r = page
        .rows
        .iter()
        .find(|r| r.label.contains(pattern) && r.token.is_some())
        .unwrap_or_else(|| {
            panic!(
                "{name} {pattern} {:?}",
                page.rows.iter().map(|r| &r.label).collect::<Vec<_>>()
            )
        });
    Pick {
        token: r.token.clone().unwrap(),
        amount: 1,
        letter: None,
    }
}
fn capture(name: &str, s: &SaveDataV1) {
    if let Some(dir) = std::env::var_os("GP12_H_CAPTURE") {
        let path = std::path::PathBuf::from(dir);
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(
            path.join(format!("{name}.json")),
            serde_json::to_vec(s).unwrap(),
        )
        .unwrap();
    }
}
#[test]
fn door_force_and_normal_key() {
    let mut s = door();
    let key = give(&mut s, I::SkeletonKey);
    let pick = give(&mut s, I::PickAxe);
    let mut g = load(s);
    let dir = D::East;
    let pos = Pos { x: 14, y: 5 };
    let force = C::Interact(H::ForceDoor {
        tool: pick,
        direction: dir,
    });
    no(&mut g, force);
    let lock = C::Apply {
        item: key,
        direction: Some(dir),
    };
    ok(&mut g, lock);
    let mut locked = g.to_save_data();
    capture("locked", &locked);
    let mut a = SessionAdapter::from(g.clone());
    let p = row(&mut a, "Force", "East");
    assert_eq!(
        a.execute_directory("h", std::slice::from_ref(&p))
            .unwrap()
            .done,
        1
    );
    assert!(a.execute_directory("h", &[p]).is_err());
    ok(&mut g, lock);
    ok(&mut g, C::Open(dir));
    assert_eq!(
        g.world().current_map().tile(pos),
        Ok(T::Door(DoorState::Open))
    );
    assert!(g
        .observation()
        .visible_tiles
        .iter()
        .any(|t| t.pos.x == 15 && t.pos.y == 5 && t.visible));
    ok(&mut g, C::Close(dir));
    assert!(!restore(&g)
        .observation()
        .visible_tiles
        .iter()
        .any(|t| t.pos.x == 15 && t.pos.y == 5 && t.visible));
    let mut normal = load(locked.clone());
    ok(&mut normal, force);
    println!("force normal {:?}", normal.observation().last_events);
    assert_eq!(
        normal.world().current_map().tile(pos),
        Ok(T::Door(DoorState::Open))
    );
    restore(&normal);
    locked.world.entities.set_item_buc(pick, B::Cursed);
    let mut failed = load(locked);
    ok(&mut failed, force);
    assert!(!restore(&failed).world().inventory.contains(pick));
    assert_eq!(
        failed.world().current_map().tile(pos),
        Ok(T::Door(DoorState::Locked))
    );
}
#[test]
fn disarm_visible_trap_and_search_stop() {
    let mut s = game(Role::Knight).to_save_data();
    at(&mut s, LevelId::main(1), 4, 12);
    let tool = give(&mut s, I::LockPick);
    let cmd = C::Interact(H::Untrap {
        tool,
        direction: D::West,
    });
    let mut g = load(s);
    no(&mut g, cmd);
    let mut a = SessionAdapter::from(g.clone());
    assert!(a
        .directory("h")
        .pages
        .iter()
        .find(|p| p.name == "Untrap")
        .unwrap()
        .rows
        .iter()
        .all(|r| r.token.is_none()));
    ok(&mut g, C::Search);
    assert!(a.control("count/4/Search").unwrap());
    assert!(a.progress().next.is_none());
    assert_eq!(a.observation(), g.observation());
    let mut s = g.to_save_data();
    capture("trap", &s);
    let pos = Pos { x: 3, y: 12 };
    ok(&mut g, cmd);
    assert_eq!(
        g.world().current_map().tile(pos),
        Ok(T::Disarmed(TrapKind::SleepingGas))
    );
    let mut g = restore(&g);
    no(&mut g, cmd);
    ok(&mut g, C::Step(D::West));
    assert_eq!(g.observation().player.paralysis_turns, 0);
    s.world.entities.set_item_buc(tool, B::Cursed);
    let mut fail = load(s);
    let hp = fail.observation().player.hp;
    ok(&mut fail, cmd);
    assert!(!fail.world().inventory.contains(tool));
    assert!(restore(&fail).observation().player.hp < hp);
}
#[test]
fn chest_hidden_risk_and_ownership() {
    let mut s = game(Role::Knight).to_save_data();
    let tool = give(&mut s, I::PickAxe);
    let lock = give(&mut s, I::LockPick);
    let first = give(&mut s, I::Chest);
    let chest = give(&mut s, I::Chest);
    for id in [first, chest] {
        s.world.entities.set_item_container_locked(id, true);
    }
    let untrap = C::Interact(H::Chest {
        tool: lock,
        chest,
        force: false,
    });
    let force = C::Interact(H::Chest {
        tool,
        chest,
        force: true,
    });
    let mut safe = load(s.clone());
    let public = |g: &GameSession| serde_json::to_vec(&g.directory("h", 0)).unwrap();
    s.world.entities.set_item_container_trapped(chest, true);
    let mut trapped = load(s.clone());
    assert!(public(&safe) == public(&trapped));
    ok(&mut safe, untrap);
    let hp = trapped.observation().player.hp;
    ok(&mut trapped, force);
    assert_eq!(
        trapped
            .world()
            .entities
            .get(chest)
            .unwrap()
            .item_container_locked(),
        Some(false)
    );
    assert_eq!(
        trapped
            .world()
            .entities
            .get(first)
            .unwrap()
            .item_container_locked(),
        Some(true)
    );
    assert!(restore(&trapped).observation().player.hp < hp);
    let mut disarmed = load(s.clone());
    ok(&mut disarmed, untrap);
    assert_eq!(
        disarmed
            .world()
            .entities
            .get(chest)
            .unwrap()
            .item_container_locked(),
        Some(true)
    );
    assert_eq!(
        disarmed
            .world()
            .entities
            .get(chest)
            .unwrap()
            .item_container_trapped(),
        Some(false)
    );
    s.world.entities.set_item_buc(lock, B::Cursed);
    let mut fail = load(s.clone());
    ok(&mut fail, untrap);
    assert!(!fail.world().inventory.contains(lock));
    assert!(restore(&fail).observation().player.hp < hp);
    s.world.entities.set_item_unpaid(chest, true);
    s.world
        .entities
        .set_item_unpaid_level(chest, Some(s.world.current_level));
    no(&mut load(s), force);
}
#[test]
fn rub_is_not_ignition() {
    let mut s = game(Role::Knight).to_save_data();
    let lamp = give(&mut s, I::OilLamp);
    let target = give(&mut s, I::RingConflict);
    s.world.entities.set_item_charges(lamp, Some(2));
    let mut g = load(s.clone());
    let rub = C::Interact(H::Rub { lamp, target });
    assert!(
        !g.observation()
            .inventory
            .iter()
            .find(|i| i.item == target)
            .unwrap()
            .identified
    );
    capture("lamp", &s);
    ok(
        &mut g,
        C::Apply {
            item: lamp,
            direction: None,
        },
    );
    no(&mut g, rub);
    let mut g = load(s.clone());
    ok(&mut g, rub);
    let mut g = restore(&g);
    assert!(
        g.observation()
            .inventory
            .iter()
            .find(|i| i.item == target)
            .unwrap()
            .identified
    );
    let e = g.world().entities.get(lamp).unwrap();
    assert_eq!(e.item().unwrap().4, Some(1));
    assert_eq!(e.item_tool_active(), Some(false));
    no(&mut g, rub);
    s.world.entities.set_item_charges(lamp, Some(0));
    no(&mut load(s), rub);
}
#[test]
fn chat_and_kick() {
    let mut s = game(Role::Knight).to_save_data();
    let dir = D::NorthWest;
    let mut pet = load(s.clone());
    ok(&mut pet, C::Chat(dir));
    assert!(format!("{:?}", pet.observation().last_events).contains("affectionately"));
    let mut blind = s.clone();
    blind.world.status_timers.blind = 2;
    no(&mut load(blind), C::Chat(dir));
    let pos = Pos { x: 9, y: 4 };
    let level = s.world.current_level;
    let item = s
        .world
        .entities
        .spawn_item(I::Rock, L::OnMap { level, pos })
        .unwrap();
    let command = C::Interact(H::KickItem {
        item,
        direction: D::East,
    });
    let mut g = load(s.clone());
    ok(&mut g, command);
    assert_eq!(
        restore(&g).world().entities.item_location(item),
        Some(L::OnMap {
            level,
            pos: Pos { x: 10, y: 4 }
        })
    );
    s.world.entities.set_item_unpaid(item, true);
    s.world.entities.set_item_unpaid_level(item, Some(level));
    no(&mut load(s), command);
    let mut s = game(Role::Knight).to_save_data();
    at(&mut s, level, 12, 4);
    let item = s
        .world
        .entities
        .spawn_item(
            I::Rock,
            L::OnMap {
                level,
                pos: Pos { x: 13, y: 4 },
            },
        )
        .unwrap();
    let mut g = load(s.clone());
    let hp = g.observation().player.hp;
    ok(
        &mut g,
        C::Interact(H::KickItem {
            item,
            direction: D::East,
        }),
    );
    assert_eq!(g.observation().player.hp, hp - 1);
    assert_eq!(
        g.world().entities.item_location(item),
        s.world.entities.item_location(item)
    );
    let line = SessionAdapter::from(restore(&g))
        .view("h")
        .log
        .into_iter()
        .find(|text| text.contains("Recoil"))
        .unwrap();
    assert!(
        line.contains("will not move") && line.contains("floor rock x1"),
        "{line}"
    );
}

#[test]
fn shopkeeper_hostility_and_amulet_poison() {
    use aihack_core::domain::entity::Faction;
    let mut s = game(Role::Knight).to_save_data();
    let level = LevelId::main(2);
    at(&mut s, level, 39, 3);
    let npc = s
        .world
        .entities
        .alive_actor_at(level, Pos { x: 40, y: 3 })
        .unwrap();
    assert_eq!(
        s.world.entities.get(npc).unwrap().faction(),
        Some(Faction::Shopkeeper)
    );
    let mut open = load(s.clone());
    ok(&mut open, C::Chat(D::East));
    assert!(s.world.entities.set_actor_faction(npc, Faction::Hostile));
    let mut hostile = load(s);
    assert!(!hostile
        .observation()
        .legal_actions
        .contains(&C::Chat(D::East)));
    no(&mut hostile, C::Chat(D::East));
    let mut s = game(Role::Knight).to_save_data();
    let amulet = give(&mut s, I::AmuletPoisonResistance);
    let chest = give(&mut s, I::Chest);
    let tool = give(&mut s, I::LockPick);
    s.world.entities.set_item_container_trapped(chest, true);
    s.world.entities.set_item_buc(tool, B::Cursed);
    for wear in [true, false] {
        let mut g = load(s.clone());
        ok(
            &mut g,
            if wear {
                C::PutOn { item: amulet }
            } else {
                C::Wait
            },
        );
        ok(
            &mut g,
            C::Interact(H::Chest {
                tool,
                chest,
                force: false,
            }),
        );
        assert_eq!(restore(&g).observation().player.poison_turns > 0, !wear);
    }
}

// 감사 85의 통제 저장은 선택적으로 읽고 평소에는 동일 경계의 새 월드를 만든다.
fn audit_input(name: &str, fallback: impl FnOnce() -> SaveDataV1) -> SaveDataV1 {
    if let Some(path) = std::env::var_os("GP12_A85_INPUT") {
        return serde_json::from_slice(
            &std::fs::read(std::path::PathBuf::from(path).join(format!("{name}.json"))).unwrap(),
        )
        .unwrap();
    }
    fallback()
}

fn replay_pick(start: &SaveDataV1, page: &str, needle: &str, case: &str) -> GameSession {
    let mut a = SessionAdapter::from(load(start.clone()));
    let pick = row(&mut a, page, needle);
    assert_eq!(a.execute_directory("h", &[pick]).unwrap().done, 1);
    let step = a.last_step().unwrap();
    let mut replay = load(start.clone());
    let trace = [aihack_runtime::save::ReplayLineV1 {
        turn_before: replay.turn(),
        command: step.command,
        snapshot_hash_after: step.outcome.snapshot_hash.clone(),
        outcome: step.outcome.clone(),
    }];
    aihack_headless::run_replay_all(&mut replay, &trace).unwrap();
    assert_eq!(replay.turn(), start.turn + 1);
    let back = restore(&replay);
    assert_eq!(
        SessionAdapter::from(back.clone()).view("h").log,
        a.view("h").log
    );
    capture(case, &back.to_save_data());
    if let Some(dir) = std::env::var_os("GP12_H_CAPTURE") {
        std::fs::write(
            std::path::PathBuf::from(dir).join(format!("{case}.trace.json")),
            serde_json::to_vec(&trace).unwrap(),
        )
        .unwrap();
    }
    back
}

#[test]
fn audit85_kick_stacks() {
    let s = audit_input("floor", || {
        let mut s = game(Role::Knight).to_save_data();
        let level = s.world.current_level;
        for (kind, q) in [(I::Rock, 3), (I::FoodRation, 2)] {
            let id = s
                .world
                .entities
                .spawn_item(
                    kind,
                    L::OnMap {
                        level,
                        pos: Pos { x: 9, y: 4 },
                    },
                )
                .unwrap();
            s.world.entities.set_item_quantity(id, q);
        }
        s
    });
    capture("floor", &s);
    for (name, needle, kind, q) in [
        ("rock", "rock x3", I::Rock, 3),
        ("food", "food ration x2", I::FoodRation, 2),
    ] {
        let g = replay_pick(&s, "Kick", needle, name);
        let e = &g.world().entities;
        let moved = e.items_at(s.world.current_level, Pos { x: 10, y: 4 });
        assert_eq!(moved.len(), 1);
        assert_eq!(e.item_data(moved[0]).unwrap().kind, kind);
        assert_eq!(e.get(moved[0]).unwrap().item_quantity(), Some(q));
        let save = g.to_save_data();
        if let Some(root) = std::env::var_os("GP12_A85_INPUT") {
            let old: SaveDataV1 = serde_json::from_slice(
                &std::fs::read(std::path::PathBuf::from(root).join(format!("{name}.json")))
                    .unwrap(),
            )
            .unwrap();
            let mut prior = save.clone();
            prior.item_notes.clear();
            assert!(load(old).to_save_data() == prior);
        }
        classic_keys(
            &s,
            &format!("#kick\n{needle}"),
            &g,
            Some(&format!("floor {needle}")),
            name,
        );
        let text = SessionAdapter::from(g)
            .view("h")
            .log
            .into_iter()
            .find(|x| x.contains("kick the stack"))
            .unwrap();
        println!("{name} {text}");
        assert_eq!(
            save.item_notes.values().last(),
            Some(&format!("floor {needle}"))
        );
        assert!(text.contains(&format!("floor {needle}")));
        assert!(!text.contains("10,") && !text.contains("EntityId"));
    }
}
#[test]
fn audit85_chest_tool_status() {
    for (page, file, kind) in [
        ("Force", "locked-chest", I::PickAxe),
        ("Untrap", "trap-chest", I::LockPick),
    ] {
        let mut s = audit_input(file, || {
            let mut s = game(Role::Knight).to_save_data();
            give(&mut s, kind);
            give(&mut s, I::Chest);
            s
        });
        let find = |k| {
            s.world
                .inventory
                .entries
                .iter()
                .rev()
                .map(|x| x.item)
                .find(|id| s.world.entities.item_data(*id).unwrap().kind == k)
                .unwrap()
        };
        let tool = find(kind);
        let pack = find(I::Chest);
        let level = s.world.current_level;
        let pos = load(s.clone()).observation().player_pos;
        let floor = s
            .world
            .entities
            .spawn_item(I::Chest, L::OnMap { level, pos })
            .unwrap();
        for chest in [pack, floor] {
            s.world.entities.set_item_container_locked(chest, true);
            s.world.entities.set_item_buc(chest, B::Uncursed);
            s.world.entities.set_item_buc_known(chest, true);
        }
        for (known, status) in [(true, "Blessed"), (false, "BUC?")] {
            s.world.entities.set_item_buc(tool, B::Blessed);
            s.world.entities.set_item_buc_known(tool, known);
            let book = |s: &SaveDataV1| load(s.clone()).directory("h", 0);
            let before = serde_json::to_vec(&book(&s)).unwrap();
            for id in [pack, floor] {
                s.world.entities.set_item_container_trapped(id, true);
            }
            let b = book(&s);
            assert!(before == serde_json::to_vec(&b).unwrap());
            let case = format!("{page}-{known}");
            capture(&case, &s);
            for (label, target) in [("Pack", pack), ("Floor", floor)] {
                let rows = &b.pages.iter().find(|p| p.name == page).unwrap().rows;
                let r = rows.iter().find(|r| r.label.starts_with(label)).unwrap();
                println!("{page} {} {:?}", r.label, r.buc);
                assert_eq!(r.buc, Some(status));
                let g = replay_pick(&s, page, label, &format!("{case}-{label}"));
                classic_keys(
                    &s,
                    &format!(
                        "#{}\n{} chest {}",
                        page.to_lowercase(),
                        label.to_lowercase(),
                        status.to_lowercase()
                    ),
                    &g,
                    None,
                    &format!("{case}-{label}"),
                );
                let mut direct = load(s.clone());
                ok(
                    &mut direct,
                    C::Interact(H::Chest {
                        tool,
                        chest: target,
                        force: page == "Force",
                    }),
                );
                assert!(
                    serde_json::to_vec(&g.to_save_data()).unwrap()
                        == serde_json::to_vec(&direct.to_save_data()).unwrap()
                );
                for id in [pack, floor] {
                    assert_eq!(
                        s.world.entities.item_location(id),
                        g.world().entities.item_location(id)
                    );
                }
            }
            for id in [pack, floor] {
                s.world.entities.set_item_container_trapped(id, false);
            }
        }
    }
}

fn classic_keys(
    start: &SaveDataV1,
    keys: &str,
    expected: &GameSession,
    history: Option<&str>,
    name: &str,
) {
    use aihack_tui::tui::{render_frame, runtime_event_to_candidate, TuiApp, UiRuntimeConfig};
    use crossterm::event::{Event, KeyCode as K, KeyEvent, KeyModifiers as M};
    use ratatui::{backend::TestBackend, Terminal};
    use std::sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    };
    struct Clock(AtomicU64);
    impl aihack_tui::tui::UiClock for Clock {
        fn now(&self) -> std::time::Duration {
            std::time::Duration::from_millis(self.0.load(Ordering::Relaxed))
        }
    }
    let clock = Arc::new(Clock(AtomicU64::new(0)));
    let mut app = TuiApp::new_with_llm_enabled_and_clock(
        load(start.clone()),
        UiRuntimeConfig::default(),
        false,
        clock.clone(),
    );
    let input = |app: &mut TuiApp, s: &str| {
        for c in s.chars() {
            let k = match c {
                '\n' => K::Enter,
                '^' => K::Esc,
                _ => K::Char(c),
            };
            assert!(
                runtime_event_to_candidate(Event::Key(KeyEvent::new(k, M::NONE)), 80, 24, app)
                    .is_none()
            );
        }
    };
    let frame = |app: &mut TuiApp| {
        let mut term = Terminal::new(TestBackend::new(80, 24)).unwrap();
        term.draw(|f| render_frame(f, app)).unwrap();
        term.backend()
            .buffer()
            .content
            .chunks(80)
            .map(|r| r.iter().map(|c| c.symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    };
    let mut frames = String::new();
    if history.is_none() {
        let page = keys.split_once('\n').unwrap().0;
        for status in [
            "uncursed",
            "cursed",
            if keys.ends_with("buc?") {
                "blessed"
            } else {
                "buc?"
            },
        ] {
            input(&mut app, &format!("{page}\nchest {status}"));
            let empty = frame(&mut app);
            assert!(empty.contains("No matches"), "{empty}");
            frames.push_str(&empty);
            frames.push('\n');
            input(&mut app, "\n^");
        }
    }
    input(&mut app, keys);
    let found = frame(&mut app);
    assert!(found.contains("1/1"), "{found}");
    frames.push_str(&found);
    frames.push('\n');
    input(&mut app, "\n^");
    assert_eq!(app.revision(), load(start.clone()).revision());
    input(&mut app, keys);
    input(&mut app, "\n!");
    assert_eq!(app.observation(), expected.observation());
    assert_eq!(app.revision(), expected.revision());
    app.quick_save().unwrap();
    app.quick_load().unwrap();
    assert_eq!(app.observation(), expected.observation());
    if let Some(needle) = history {
        clock.0.store(600, Ordering::Relaxed);
        app.release_transition_gesture_on_idle();
        app.release_transition_gesture_on_idle();
        let key = Event::Key(KeyEvent::new(K::Char('M'), M::SHIFT));
        let command = runtime_event_to_candidate(key, 80, 24, &mut app).unwrap();
        app.handle_candidate_owned(command).unwrap();
        let m = frame(&mut app);
        assert!(
            m.contains("Recent messages")
                && m.lines()
                    .any(|line| line.contains("[0]") && line.contains(needle)),
            "{m}"
        );
        frames.push_str(&m);
    }
    if let Some(dir) = std::env::var_os("GP12_H_CAPTURE") {
        std::fs::write(
            std::path::PathBuf::from(dir).join(format!("{name}.txt")),
            frames,
        )
        .unwrap();
    }
}
