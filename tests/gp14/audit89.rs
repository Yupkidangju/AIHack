use super::*;
use aihack_core::domain::{entity::ActorKind, item::BucStatus as B};
use aihack_core::event::GameEvent;
fn sample(path: &str, make: impl FnOnce() -> SaveDataV1) -> SaveDataV1 {
    let Some(root) = std::env::var_os("A89_INPUT") else {
        return make();
    };
    serde_json::from_slice(&std::fs::read(std::path::PathBuf::from(root).join(path)).unwrap())
        .unwrap()
}
fn prior() -> SaveDataV1 {
    sample("natural/before.json", || {
        let mut s = blank();
        let l = LevelId::main(6);
        let p = s.world.levels.stairs_down_pos(l).unwrap();
        at(&mut s, l, p.x, p.y);
        s
    })
}
fn demis(g: &GameSession) -> Vec<EntityId> {
    g.world()
        .entities
        .entities()
        .iter()
        .filter(|e| matches!(e.actor(), Some((ActorKind::Monster(M::DemiLich), ..))))
        .map(|e| e.id)
        .collect()
}
fn enter() -> GameSession {
    let mut g = load(prior());
    step(&mut g, C::Descend);
    assert_eq!(demis(&g).len(), 1);
    if std::env::var_os("A89_INPUT").is_some() {
        assert!(g.to_save_data() == sample("natural/encounter.json", || unreachable!()))
    }
    restore(&g)
}
fn reenter(g: &mut GameSession) {
    step(g, C::Ascend);
    step(g, C::Descend);
    *g = restore(g);
}
#[test]
fn marker_is_required_and_consistent() {
    let original = enter().to_save_data();
    let mut missing = serde_json::to_value(&original).unwrap();
    missing["world"]["abilities"]
        .as_object_mut()
        .unwrap()
        .remove("awakened");
    let mut cleared = original.clone();
    cleared.world.abilities.awakened = false;
    let mut skip = prior();
    skip.world.abilities.awakened = true;
    let mut erased = original.clone();
    erased.world.abilities = Default::default();
    let mut repeated = original.clone();
    let marker = original
        .event_log
        .iter()
        .find(|e| matches!(e,GameEvent::Message{text,..} if text.contains("demilich awakens")))
        .unwrap();
    repeated.event_log.push(marker.clone());
    let mut orphan = prior();
    orphan.world.abilities.awakened = true;
    orphan.event_log.push(marker.clone());
    let mut failures = vec![];
    for (case, data) in [
        ("missing", serde_json::from_value(missing).ok()),
        ("cleared", Some(cleared)),
        ("premature", Some(skip)),
        ("erased", Some(erased)),
        ("duplicate", Some(repeated)),
        ("orphan", Some(orphan)),
    ] {
        if let Some(mut game) = data.and_then(|s| GameSession::from_save_data(s).ok()) {
            if case == "cleared" || case == "missing" {
                reenter(&mut game)
            }
            println!("unexpected load {case}, count={}", demis(&game).len());
            failures.push(case)
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}
#[test]
fn retry_legacy_and_dead() {
    let mut normal = enter();
    let id = demis(&normal)[0];
    reenter(&mut normal);
    assert_eq!(demis(&normal), vec![id]);
    let mut s = prior();
    s.world.status_timers.blind = 1;
    let mut retry = load(s);
    step(&mut retry, C::Descend);
    assert!(demis(&retry).is_empty() && !retry.world().abilities.awakened);
    retry = restore(&retry);
    reenter(&mut retry);
    assert_eq!(demis(&retry).len(), 1);
    let mut s = prior();
    s.world.abilities = Default::default();
    let raw = serde_json::to_value(&s).unwrap();
    assert!(raw["world"].get("abilities").is_none());
    let mut old = load(serde_json::from_value(raw).unwrap());
    step(&mut old, C::Descend);
    reenter(&mut old);
    assert!(demis(&old).is_empty());
    let mut dead = enter().to_save_data();
    assert!(dead.world.entities.set_alive(id, false));
    let mut dead = load(dead);
    reenter(&mut dead);
    assert_eq!(demis(&dead), vec![id]);
    assert!(!dead.world().entities.get(id).unwrap().is_alive_actor());
    assert!(dead.world().abilities.awakened);
    let mut changed = enter().to_save_data();
    let mut template = blank();
    let jackal = enemy(&mut template, M::Jackal, 10);
    assert!(changed.world.entities.polymorph_monster(
        id,
        M::Jackal,
        *template.world.entities.actor_stats(jackal).unwrap()
    ));
    let mut changed = load(changed);
    reenter(&mut changed);
    assert!(changed.world().abilities.awakened && demis(&changed).is_empty());
    println!("normal=1 retry=0->1 old=0 dead=0 live transformed=0 live");
}
fn sight(g: &GameSession) -> usize {
    g.observation()
        .visible_tiles
        .iter()
        .filter(|t| t.visible)
        .count()
}
fn log(g: &GameSession) -> String {
    SessionAdapter::from(g.clone()).view("a").log.join(" ")
}
#[test]
fn sight_overlap() {
    let s = sample("overlap.json", || {
        let mut s = standing(T::Fountain);
        s.world.status_timers.blind = 1;
        s
    });
    for (name, cmd, face) in [
        ("wait", C::Wait, 0),
        ("same", C::Wait, 1),
        ("sit", act(A::Sit), 0),
    ] {
        let mut data = s.clone();
        data.world.abilities.face = face;
        let mut g = load(data);
        let raw = step(&mut g, cmd);
        assert!(raw.contains("You can see again."));
        let back = restore(&g);
        let n = sight(&back);
        let text = log(&back);
        println!("{name}: {n} visible, {text}");
        assert_eq!(log(&g), text);
        assert_eq!(n == 1, name == "sit");
        assert_eq!(text.contains("You can see again."), n > 1);
        if name == "sit" {
            assert!(text.contains("Mud covers"));
            capture("after", &back);
            if std::env::var_os("A89_INPUT").is_some() {
                let mut prev = sample("after-sit.json", || unreachable!());
                let now = g.to_save_data();
                let recovery = prev.public_event_indices.pop().unwrap();
                assert!(
                    matches!(&prev.event_log[recovery],GameEvent::Message{text,..} if text=="You can see again.")
                );
                assert_eq!(&now.public_event_indices[1..], prev.public_event_indices);
                assert!(s
                    .public_event_indices
                    .contains(&now.public_event_indices[0]));
                prev.public_event_indices
                    .clone_from(&now.public_event_indices);
                assert!(now == prev);
            }
            let mut fresh = load(s.clone());
            pick(&mut fresh, "Sit", "Rest");
            assert_eq!(fresh.revision(), g.revision());
        }
    }
}
#[test]
fn saddle_subject() {
    let s = sample("saddle.json", || {
        let mut s = blank();
        let id = give(&mut s, I::Saddle);
        s.world.entities.set_item_buc(id, B::Blessed);
        s.world.entities.set_item_buc_known(id, true);
        s
    });
    let first = s
        .world
        .inventory
        .entries
        .iter()
        .map(|e| e.item)
        .find(|&id| s.world.entities.item_data(id).unwrap().kind == I::Saddle)
        .unwrap();
    for status in [Some(B::Uncursed), Some(B::Cursed), None] {
        let mut s = s.clone();
        let second = give(&mut s, I::Saddle);
        s.world
            .entities
            .set_item_buc(second, status.unwrap_or(B::Cursed));
        s.world
            .entities
            .set_item_buc_known(second, status.is_some());
        let g = load(s);
        let before = g.revision();
        let page = |g: &GameSession| {
            g.directory("a", 0)
                .pages
                .into_iter()
                .find(|p| p.name == "Ride")
                .unwrap()
        };
        let rows = page(&g).rows;
        let needle = status.map_or("BUC?".into(), |v| format!("{v:?}"));
        println!(
            "saddles {needle}: {:?}",
            rows.iter().map(|r| (&r.label, r.buc)).collect::<Vec<_>>()
        );
        assert_eq!(rows.len(), 2);
        for (i, (target, buc)) in [(first, "Blessed"), (second, &*needle)]
            .into_iter()
            .enumerate()
        {
            assert_eq!(rows[i].buc, Some(buc));
            assert!(rows[i].label.contains(buc));
            let mut chosen = g.clone();
            pick(&mut chosen, "Ride", buc);
            assert_eq!(restore(&chosen).world().abilities.mount.unwrap().1, target);
            assert!(page(&chosen).rows.iter().all(|r| r.buc.is_none()));
            if i == 1 {
                classic(&g, buc, &chosen);
                capture(&format!("chosen-{}", needle.trim_end_matches('?')), &chosen);
            }
        }
        assert_eq!(before, g.revision());
        capture(&format!("pair-{}", needle.trim_end_matches('?')), &g);
        if status.is_none() {
            let mut flip = g.to_save_data();
            flip.world.entities.set_item_buc(second, B::Uncursed);
            assert_eq!(
                serde_json::to_vec(&page(&g)).unwrap(),
                serde_json::to_vec(&page(&load(flip))).unwrap()
            );
        }
    }
    let shop = load(standing(T::Shop));
    assert!(shop
        .directory("a", 0)
        .pages
        .iter()
        .find(|p| p.name == "Ride")
        .unwrap()
        .rows
        .iter()
        .all(|r| r.buc.is_none()));
}
fn classic(g: &GameSession, needle: &str, expected: &GameSession) {
    use aihack_tui::tui::{render_frame, runtime_event_to_candidate, TuiApp, UiRuntimeConfig};
    use crossterm::event::{Event, KeyCode as K, KeyEvent, KeyModifiers};
    use ratatui::{backend::TestBackend, Terminal};
    let mut app = TuiApp::new(g.clone(), UiRuntimeConfig::default());
    let input = |app: &mut TuiApp, s: &str| {
        for c in s.chars() {
            let k = match c {
                '\n' => K::Enter,
                '~' => K::Esc,
                _ => K::Char(c),
            };
            assert!(runtime_event_to_candidate(
                Event::Key(KeyEvent::new(k, KeyModifiers::NONE)),
                80,
                24,
                app
            )
            .is_none());
        }
    };
    let frame = |app: &mut TuiApp| {
        let mut term = Terminal::new(TestBackend::new(80, 24)).unwrap();
        term.draw(|f| render_frame(f, app)).unwrap();
        term.backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect::<String>()
    };
    for other in ["Cursed", "Uncursed", "BUC?"] {
        if other != needle {
            input(&mut app, &format!("#ride\nsaddle {other}"));
            assert!(frame(&mut app).contains("No matches"));
            input(&mut app, "\n~");
        }
    }
    input(&mut app, "#ride\nsaddle blessed");
    assert!(frame(&mut app).contains("f saddle Blessed"));
    input(&mut app, "\n~");
    assert_eq!(app.revision(), g.revision());
    input(&mut app, &format!("#ride\nsaddle {needle}"));
    let display = frame(&mut app);
    assert!(display.contains("1/1") && display.contains(&format!("saddle {needle}")));
    input(&mut app, "\n!");
    app.quick_save().unwrap();
    app.quick_load().unwrap();
    assert!(app.observation().player.riding);
    assert_eq!(app.revision(), expected.revision());
    assert_eq!(app.observation(), expected.observation());
}
