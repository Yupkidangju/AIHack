use aihack_ai_contract::{CommandIntent as C, ItemKind as I, Role};
use aihack_core::{domain::entity::EntityLocation as L, ids::EntityId};
use aihack_runtime::{save::SaveDataV1, GameClient, GameSession};
use aihack_tui::tui::{runtime_event_to_candidate, TuiApp, UiRuntimeConfig};
use crossterm::event::{Event, KeyCode as K, KeyEvent, KeyModifiers as M};

fn start() -> GameSession {
    let mut g = GameSession::try_new(42).unwrap();
    assert!(g.submit(C::Wait).accepted);
    assert!(
        g.start_equipped(C::StartCampaign { role: Role::Knight }, "")
            .accepted
    );
    g
}
fn add(s: &mut SaveDataV1, kind: I, qty: u16, loc: L) -> EntityId {
    let id = s.world.entities.spawn_item(kind, loc).unwrap();
    s.world.entities.set_item_quantity(id, qty);
    match loc {
        L::Inventory { .. } => {
            let l = s.world.inventory.add_existing_with_next_letter(id).unwrap();
            s.world.entities.set_item_letter(id, l);
        }
        L::InContainer { container } => {
            assert!(s.world.entities.push_contained_item(container, id));
        }
        _ => {}
    }
    id
}
use aihack_core::action::ItemTask as T;
use aihack_runtime::adapter::{field::Page, SessionAdapter as A};
fn topic(a: &A, page: &str) -> Page {
    a.directory("ui")
        .pages
        .into_iter()
        .find(|p| p.name == page)
        .unwrap()
}
fn labels(a: &A, page: &str) -> String {
    topic(a, page)
        .rows
        .into_iter()
        .map(|r| r.label)
        .collect::<Vec<_>>()
        .join("\n")
}
fn spec(a: &A, page: &str, prefix: &str, text: &str) -> String {
    let p = topic(a, page);
    let r = p
        .rows
        .iter()
        .find(|r| r.label.starts_with(prefix))
        .unwrap_or_else(|| panic!("{prefix}: {}", labels(a, page)));
    format!("{}/{text}", r.editor.as_ref().unwrap().token)
}
fn edit(a: &mut A, page: &str, prefix: &str, text: &str) {
    let s = spec(a, page, prefix, text);
    let before = a.revision();
    let generation = a.generation();
    a.edit_journal("ui", &s).unwrap();
    assert_eq!(a.generation(), generation + 1);
    assert_eq!(a.revision(), before);
    assert!(a.edit_journal("ui", &s).is_err());
}
fn reload(a: &A, tag: &str) -> GameSession {
    use aihack_runtime::save::ArtifactStore;
    let root = std::env::var_os("GP13_CAPTURE")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("target/v04/gameplay/GP-13/tests"));
    let store = ArtifactStore::open(&root).unwrap();
    let file = std::path::Path::new(tag);
    a.save_to_store(&store, file).unwrap();
    let g = store.load_session(file).unwrap();
    assert_eq!(g.revision(), a.revision());
    assert_eq!(g.observation(), a.observation());
    g
}
#[test]
fn notes_and_names_are_private() {
    let g = start();
    let mut a = A::from(g.clone());
    let view = a.observation();
    for bad in ["a\nb", "x\u{fe0f}", "a/b", "가나다라마바사아자차카타파"] {
        let s = spec(&a, "Annotate", "Here", bad);
        assert!(a.edit_journal("ui", &s).is_err());
        assert_eq!(a.generation(), 0);
    }
    edit(&mut a, "Annotate", "Here", "  한  길 ");
    edit(&mut a, "Call", "Pet ", "별빛");
    edit(&mut a, "Call", "Item a ", "별빛");
    assert!(labels(&a, "Annotate").contains("한 길"));
    assert!(labels(&a, "Inventory").contains("named 별빛"));
    assert_eq!(a.observation(), view);
    let public = serde_json::to_string(&a.view("ui")).unwrap();
    assert!(!public.contains("별빛") && !public.contains("한 길"));
    let back = reload(&a, "named.json");
    assert_eq!(back.to_save_data().rng_state, g.to_save_data().rng_state);
    assert_eq!(back.event_log(), g.event_log());
    let mut a = A::from(back);
    assert_eq!(labels(&a, "Call").matches("별빛").count(), 2);
    assert!(labels(&a, "Nearby").contains("별빛"));
    assert!(labels(&a, "Overview").contains("한 길"));
    edit(&mut a, "Options", "Display", "");
    assert!(!labels(&a, "Nearby").contains("별빛"));
    assert!(!labels(&a, "Inventory").contains("별빛"));
    edit(&mut a, "Options", "Auto", "");
    assert!(a.progress().enabled);
    let mut b = A::from(reload(&a, "options.json"));
    assert!(b.progress().enabled);
    edit(&mut b, "Options", "Reset", "");
    assert!(!b.progress().enabled);
    assert!(labels(&b, "Inventory").contains("별빛"));
    edit(&mut b, "Annotate", "Here", "");
    assert!(!labels(&b, "Annotate").contains("한 길"));
}
#[test]
fn level_and_restore_validation() {
    let mut s = start().to_save_data();
    let main = s.world.current_level;
    let other = s
        .world
        .levels
        .levels
        .iter()
        .map(|l| l.id)
        .find(|id| id.depth == main.depth && *id != main)
        .unwrap();
    s.journal.notes.push((other, "기록".into()));
    let mut a = A::from(GameSession::from_save_data(s).unwrap());
    edit(&mut a, "Annotate", "Here", "계단");
    let mut s = reload(&a, "levels.json").to_save_data();
    assert!(s.journal.notes.contains(&(main, "계단".into())));
    assert!(s.journal.notes.contains(&(other, "기록".into())));
    s.journal.notes.push((main, "중복".into()));
    assert!(GameSession::from_save_data(s.clone()).is_err());
    s.journal.notes.clear();
    s.journal.objects.insert(u32::MAX, "거짓".into());
    assert!(GameSession::from_save_data(s).is_err());
}
#[test]
fn same_appearance_split_merge_and_consumption() {
    let mut s = start().to_save_data();
    let loc = L::Inventory {
        owner: s.world.player_id,
    };
    let first = add(&mut s, I::WandFire, 1, loc);
    add(&mut s, I::WandFire, 1, loc);
    let scroll = add(&mut s, I::ScrollIdentify, 1, loc);
    let stone = add(&mut s, I::Rock, 5, loc);
    let mut a = A::from(GameSession::from_save_data(s).unwrap());
    edit(&mut a, "Call", "Item f ", "첫째");
    edit(&mut a, "Call", "Item g ", "둘째");
    edit(&mut a, "Call", "Item h ", "소모");
    let app = a.observation().inventory[5].appearance.clone().unwrap();
    edit(&mut a, "Call", &format!("Appearance {app}"), "추측");
    assert_eq!(labels(&a, "Inventory").matches("called 추측").count(), 2);
    assert!(
        a.submit(C::Identify {
            scroll,
            target: first
        })
        .accepted
    );
    let list = labels(&a, "Inventory");
    assert!(list.contains("첫째") && list.contains("둘째") && !list.contains("추측"));
    assert!(!reload(&a, "identified.json")
        .to_save_data()
        .journal
        .objects
        .contains_key(&scroll.0));
    edit(&mut a, "Call", "Item i ", "원본");
    assert!(
        a.submit(C::Manage {
            task: T::Split,
            item: stone,
            amount: 2
        })
        .accepted
    );
    let split = a.observation().inventory.last().unwrap().clone();
    assert_eq!(labels(&a, "Inventory").matches("원본").count(), 1);
    edit(&mut a, "Call", &format!("Item {} ", split.letter.0), "분할");
    assert!(
        a.submit(C::Manage {
            task: T::Merge,
            item: split.item,
            amount: 2
        })
        .accepted
    );
    let s = reload(&a, "merge.json").to_save_data();
    assert_eq!(s.journal.objects[&stone.0], "원본");
    assert!(!s.journal.objects.contains_key(&split.item.0));
    assert!(!a.view("ui").log.join(" ").contains("소모"));
}
#[test]
fn public_product_information() {
    let a = A::from(start());
    let short = labels(&a, "Versionshort");
    assert_eq!(short, format!("AIHack {}", env!("CARGO_PKG_VERSION")));
    assert!(labels(&a, "Version").starts_with(&short));
    assert!(labels(&a, "History").contains("0.3.0"));
    for json in [
        include_str!("../apps/aihack-desktop/package.json"),
        include_str!("../apps/aihack-desktop/src-tauri/tauri.conf.json"),
    ] {
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(json).unwrap()["version"],
            env!("CARGO_PKG_VERSION")
        );
    }
    assert_eq!(a.generation(), 0);
}
fn keys(app: &mut TuiApp, s: &str) {
    for c in s.chars() {
        let code = match c {
            '\n' => K::Enter,
            '~' => K::Esc,
            _ => K::Char(c),
        };
        if let Some(cmd) =
            runtime_event_to_candidate(Event::Key(KeyEvent::new(code, M::NONE)), 80, 24, app)
        {
            app.handle_candidate_owned(cmd).unwrap();
        }
    }
}
fn frame(app: &mut TuiApp) -> String {
    use ratatui::{backend::TestBackend, Terminal};
    let mut term = Terminal::new(TestBackend::new(80, 24)).unwrap();
    term.draw(|f| aihack_tui::tui::render_frame(f, app))
        .unwrap();
    term.backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol())
        .collect::<String>()
        .replace(' ', "")
}
#[test]
fn classic_edit_cancel_reload() {
    let mut app = TuiApp::new(start(), UiRuntimeConfig::default());
    let before = app.revision();
    keys(&mut app, "#annotate\n\n취소~#annotate\n");
    assert!(!frame(&mut app).contains("취소"));
    keys(&mut app, "\n동쪽 위험\n#call\nitem a\n명검\n");
    app.quick_save().unwrap();
    app.quick_load().unwrap();
    keys(&mut app, "#annotate\n");
    let f = frame(&mut app);
    assert!(f.contains("동쪽위험"), "{f}");
    keys(&mut app, "~#inventory\n");
    assert!(frame(&mut app).contains("명검"));
    assert_eq!(before, app.revision());
}
#[test]
fn legacy_and_replay_ignore_private_edits() {
    let mut data = serde_json::to_value(start().to_save_data()).unwrap();
    data.as_object_mut().unwrap().remove("journal");
    let old = GameSession::from_save_data(serde_json::from_value(data.clone()).unwrap()).unwrap();
    assert_eq!(serde_json::to_value(old.to_save_data()).unwrap(), data);
    let mut replay = old.clone();
    let mut a = A::from(old);
    let stale = spec(&a, "Annotate", "Here", "금지");
    assert!(a.edit_journal("other", &stale).is_err());
    edit(&mut a, "Annotate", "Here", "비공개");
    edit(&mut a, "Options", "Auto", "");
    assert!(a.last_step().is_none());
    let mut trace = vec![];
    for command in [C::Wait, C::Search] {
        assert!(a.submit(command).accepted);
        trace.push(a.last_step().unwrap().clone());
    }
    assert!(!serde_json::to_string(&trace).unwrap().contains("비공개"));
    aihack_headless::run_replay_all(&mut replay, &trace).unwrap();
    let actual = reload(&a, "replayed.json");
    assert_eq!(replay.observation(), actual.observation());
    assert_eq!(replay.revision(), actual.revision());
    assert_eq!(
        replay.to_save_data().rng_state,
        actual.to_save_data().rng_state
    );
    assert!(labels(&a, "Annotate").contains("비공개"));
    assert!(!labels(&A::from(replay), "Annotate").contains("비공개"));
}
#[test]
fn bindings_reject_collisions_and_restore() {
    let mut a = A::from(start());
    edit(&mut a, "Bindings", "Search", "[");
    for key in [
        "m", "M", "g", "5", "#", "Ctrl+x", "한", "[", "[[", ";", "Q", "@", "\u{1b}",
    ] {
        let s = spec(&a, "Bindings", "Wait", key);
        assert_eq!(a.edit_journal("ui", &s), Err("InvalidBinding"));
        assert_eq!(a.generation(), 1);
    }
    edit(&mut a, "Bindings", "Wait", "]");
    edit(&mut a, "Bindings", "Fire", "{");
    edit(&mut a, "Bindings", "Motion", "|");
    edit(&mut a, "Bindings", "Count", "}");
    let g = reload(&a, "keys.json");
    let mut b = A::from(g.clone());
    assert_eq!(b.shortcut('['), Some("s"));
    assert_eq!(b.shortcut(']'), Some("."));
    assert_eq!(b.shortcut('{'), Some("#Fire"));
    assert_eq!(b.shortcut('|'), Some(";"));
    assert_eq!(b.shortcut('}'), Some("&"));
    edit(&mut b, "Bindings", "Search", "");
    assert_eq!(b.shortcut('['), None);
    edit(&mut b, "Options", "Auto", "");
    edit(&mut b, "Bindings", "Reset", "");
    assert!(b.progress().shortcuts.is_empty() && b.progress().enabled);
    edit(&mut b, "Bindings", "Wait", "[");
    edit(&mut b, "Options", "Reset", "");
    assert!(b.progress().shortcuts.is_empty() && !b.progress().enabled);
    for (id, k) in [("Wait", '['), ("Search", '5'), ("Unknown", ']')] {
        let mut data = g.to_save_data();
        data.journal.bindings.insert(id.to_string(), k);
        assert!(A::from(GameSession::from_save_data(data).unwrap())
            .progress()
            .shortcuts
            .is_empty());
    }
    let mut app = TuiApp::new(g, UiRuntimeConfig::default());
    let prior = app.revision();
    for key in [
        KeyEvent::new(K::Char('['), M::CONTROL),
        KeyEvent::new_with_kind(
            K::Char('['),
            M::NONE,
            crossterm::event::KeyEventKind::Repeat,
        ),
    ] {
        assert!(runtime_event_to_candidate(Event::Key(key), 80, 24, &mut app).is_none());
    }
    keys(&mut app, "#call\n[~");
    assert_eq!(app.revision(), prior);
    keys(&mut app, "{");
    assert!(frame(&mut app).starts_with("Fire"));
    let mut app = TuiApp::new(reload(&a, "keys2.json"), UiRuntimeConfig::default());
    keys(&mut app, "[");
    let mut original = start();
    assert!(original.submit(C::Search).accepted);
    assert_eq!(app.revision(), original.revision());
}
#[test]
fn fasting_and_unknown_origin() {
    let mut data = start().to_save_data();
    let item = data.world.inventory.entries[3].item;
    for legacy in [false, true] {
        if legacy {
            data.journal.conduct = None;
        }
        let entry = GameSession::from_save_data(data.clone()).unwrap();
        let mut replay = entry.clone();
        let mut a = A::from(entry);
        let old = labels(&a, "Conduct");
        assert_eq!(old.contains("Past unknown"), legacy);
        assert!(
            !a.submit(C::Eat {
                item: EntityId(u32::MAX)
            })
            .accepted
        );
        assert_eq!(old, labels(&a, "Conduct"));
        assert!(a.submit(C::Eat { item }).accepted);
        let s = labels(&a, "Conduct");
        assert!(s.contains("Broken"), "{s}");
        assert_eq!(s.contains("past unknown"), legacy);
        let g = reload(&a, if legacy { "old-meal.json" } else { "meal.json" });
        aihack_headless::run_replay_all(&mut replay, std::slice::from_ref(a.last_step().unwrap()))
            .unwrap();
        assert_eq!(
            g.to_save_data().journal.conduct,
            replay.to_save_data().journal.conduct
        );
    }
    let mut data = start().to_save_data();
    let level = data.world.current_level;
    let item = add(
        &mut data,
        I::FoodRation,
        1,
        L::OnMap {
            level,
            pos: aihack_core::position::Pos { x: 8, y: 4 },
        },
    );
    let mut a = A::from(GameSession::from_save_data(data).unwrap());
    assert!(
        a.submit(C::Manage {
            task: T::EatHere,
            item,
            amount: 1
        })
        .accepted
    );
    assert!(labels(&a, "Conduct").contains("meals 1"));
}
#[test]
fn direct_and_prefixed_kill_with_count_stop() {
    use aihack_core::{
        domain::{entity::Faction, monster::MonsterKind},
        position::{Direction, Pos},
    };
    let mut data = start().to_save_data();
    let kind = MonsterKind::Ettin;
    let stats = aihack_runtime::domain::monster::try_monster_template_from_registry(
        kind,
        aihack_content::registry().unwrap(),
    )
    .unwrap();
    let pos = Pos { x: 9, y: 4 };
    let id = data
        .world
        .entities
        .spawn_monster_with_faction(kind, stats, Faction::Hostile, pos)
        .unwrap();
    data.world
        .entities
        .set_actor_location(id, data.world.current_level, pos);
    let enemy = data.world.entities.actor_stats_mut(id).unwrap();
    enemy.hp = 1;
    enemy.ac = 20;
    for counted in [false, true] {
        let mut a = A::from(GameSession::from_save_data(data.clone()).unwrap());
        if counted {
            assert!(!a.control("count/2/East").unwrap());
            assert!(a.last_step().is_none());
            assert!(labels(&a, "Conduct").contains("kills 0"));
            assert!(a.control("move/fight/East").unwrap());
        } else {
            assert!(a.submit(C::Fight(Direction::East)).accepted)
        }
        println!("counted={counted} {}", labels(&a, "Conduct"));
        assert!(
            labels(&a, "Conduct").contains("kills 1"),
            "{:?}",
            a.last_step()
        );
        let g = reload(
            &a,
            if counted {
                "counted.json"
            } else {
                "direct.json"
            },
        );
        assert_eq!(g.to_save_data().journal.conduct.unwrap().kills, 1);
    }
}
#[test]
fn counted_wait_does_not_credit_pet() {
    use aihack_core::{
        domain::{combat::DeathCause, entity::Faction, monster::MonsterKind},
        event::GameEvent,
        position::Pos,
    };
    let mut s = start().to_save_data();
    let kind = MonsterKind::Ettin;
    let stats = aihack_runtime::domain::monster::try_monster_template_from_registry(
        kind,
        aihack_content::registry().unwrap(),
    )
    .unwrap();
    let pos = Pos { x: 6, y: 3 };
    let id = s
        .world
        .entities
        .spawn_monster_with_faction(kind, stats, Faction::Hostile, pos)
        .unwrap();
    let level = s.world.current_level;
    s.world.entities.set_actor_location(id, level, pos);
    let pet = s
        .world
        .entities
        .alive_actor_at(level, Pos { x: 7, y: 3 })
        .unwrap();
    let enemy = s.world.entities.actor_stats_mut(id).unwrap();
    enemy.hp = 1;
    enemy.ac = 20;
    let mut a = A::from(GameSession::from_save_data(s).unwrap());
    assert!(a.control("count/2/Wait").unwrap());
    let events = &a.last_step().unwrap().outcome.events;
    assert!(events.iter().any(|e|matches!(e,GameEvent::EntityDied{entity,cause:DeathCause::Combat{attacker}} if *entity==id && *attacker==pet)),"{events:?}");
    assert!(labels(&a, "Conduct").contains("kills 0"));
}
#[test]
fn ongoing_poison_has_no_player_credit() {
    use aihack_core::{domain::combat::DeathCause, event::GameEvent};
    let mut data = start().to_save_data();
    data.world.poison_turns = 2;
    data.world
        .entities
        .actor_stats_mut(data.world.player_id)
        .unwrap()
        .hp = 1;
    let mut g = GameSession::from_save_data(data).unwrap();
    let out = g.submit(C::Wait);
    assert!(
        out.events.iter().any(|e| matches!(
            e,
            GameEvent::EntityDied {
                cause: DeathCause::Poison,
                ..
            }
        )),
        "{:?}",
        out.events
    );
    let c = g.to_save_data().journal.conduct.unwrap();
    assert_eq!((c.known, c.kills, c.meals), (true, 0, 0));
}
#[path = "gp13/audit87.rs"]
mod audit87;
