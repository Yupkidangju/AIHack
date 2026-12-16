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
fn floor(s: &mut SaveDataV1, kind: I, qty: u16) -> EntityId {
    add(
        s,
        kind,
        qty,
        L::OnMap {
            level: s.world.current_level,
            pos: aihack_ai_contract::Pos { x: 8, y: 4 },
        },
    )
}
#[test]
fn modifiers_never_act_as_letters() {
    for (m, k) in [
        (M::CONTROL, 'p'),
        (M::ALT, 'p'),
        (M::CONTROL, 'l'),
        (M::ALT, 'l'),
        (M::CONTROL, 'd'),
    ] {
        let mut app = TuiApp::new(start(), UiRuntimeConfig::default());
        let before = app.revision();
        let input =
            runtime_event_to_candidate(Event::Key(KeyEvent::new(K::Char(k), m)), 80, 24, &mut app);
        if let Some(c) = input {
            app.handle_candidate_owned(c).unwrap();
        }
        assert_eq!(app.revision(), before, "{m:?}+{k}: {input:?}");
        assert!(input.is_none());
    }
}
#[test]
fn magic_bag_boundary() {
    for count in [38, 39] {
        let mut s = start().to_save_data();
        let target = floor(&mut s, I::BagOfHolding, 1);
        add(&mut s, I::Rock, count, L::InContainer { container: target });
        let owner = s.world.player_id;
        let item = add(&mut s, I::BagOfHolding, 1, L::Inventory { owner });
        let mut g = GameSession::from_save_data(s).unwrap();
        let c = C::ContainerPut {
            container: target,
            item,
        };
        let visible = g.observation().legal_actions.contains(&c);
        let out = g.submit(c);
        assert!(out.turn_advanced);
        assert!(
            visible,
            "count {count}: missing candidate for accepted command"
        );
    }
}

use aihack_core::action::ItemTask as T;
use aihack_runtime::adapter::{
    field::{Book, Pick},
    SessionAdapter,
};
fn row(b: &Book, p: &str, index: usize, n: u16) -> Pick {
    let page = b.pages.iter().find(|x| x.name == p).unwrap();
    let r = page
        .rows
        .iter()
        .filter(|r| r.token.is_some())
        .nth(index)
        .unwrap_or_else(|| panic!("missing {p} {index}"));
    Pick {
        token: r.token.clone().unwrap(),
        amount: n,
        letter: None,
    }
}
fn restored(g: &GameSession) -> GameSession {
    let data = g.to_save_data();
    let g2 = GameSession::from_save_data(
        serde_json::from_slice(&serde_json::to_vec(&data).unwrap()).unwrap(),
    )
    .unwrap();
    assert!(serde_json::to_vec(&g2.to_save_data()).unwrap() == serde_json::to_vec(&data).unwrap());
    assert_eq!(g2.observation(), g.observation());
    g2
}
fn act(g: &mut GameSession, task: T, item: EntityId, amount: u16) {
    let cmd = C::Manage { task, item, amount };
    let mut replay = restored(g);
    let r = g.submit(cmd);
    assert!(r.accepted, "{cmd:?} {r:?}");
    assert_eq!(
        r,
        replay.submit(serde_json::from_str(&serde_json::to_string(&cmd).unwrap()).unwrap())
    );
    assert!(
        serde_json::to_vec(&restored(g).to_save_data()).unwrap()
            == serde_json::to_vec(&replay.to_save_data()).unwrap()
    );
}
#[test]
fn partial_transfers_and_adjustment_preserve_origin_and_history() {
    let mut s = start().to_save_data();
    let rock = floor(&mut s, I::Rock, 9);
    let bag = floor(&mut s, I::Sack, 1);
    let mut g = GameSession::from_save_data(s).unwrap();
    act(&mut g, T::Pickup, rock, 6);
    let id = g.observation().inventory.last().unwrap().item;
    assert_eq!(
        g.world().entities.get(rock).unwrap().item_quantity(),
        Some(3)
    );
    act(&mut g, T::Split, id, 2);
    let split = g.observation().inventory.last().unwrap().item;
    act(&mut g, T::Letter('Z'), split, 2);
    assert_eq!(g.world().inventory.letter_for(split).unwrap().0, 'Z');
    act(&mut g, T::Merge, split, 2);
    assert_eq!(g.turn(), 1);
    act(&mut g, T::Drop, id, 2);
    assert_eq!(g.world().entities.get(id).unwrap().item_quantity(), Some(4));
    act(&mut g, T::Put(bag), id, 3);
    let child = g.observation().container_items[0].item;
    act(&mut g, T::Take(bag), child, 1);
    assert_eq!(g.world().entities.get(id).unwrap().item_quantity(), Some(2));
    act(&mut g, T::Tip(bag), child, 1);
    assert_eq!(
        g.world().entities.get(child).unwrap().item_quantity(),
        Some(1)
    );
    let before = g.to_save_data();
    for amount in [0, 3] {
        assert!(
            !g.submit(C::Manage {
                task: T::Drop,
                item: id,
                amount
            })
            .accepted
        );
        assert!(g.to_save_data() == before);
    }
    let total: u16 = g
        .world()
        .entities
        .entities()
        .iter()
        .filter(|e| {
            e.item()
                .is_some_and(|(k, _, loc, ..)| k == I::Rock && loc != L::Consumed)
        })
        .map(|e| e.item_quantity().unwrap())
        .sum();
    assert_eq!(total, 9);
    println!("history {:?}", SessionAdapter::from(g).view("p").log);
}
#[test]
fn selection_atomic_validation_and_interruption() {
    let mut s = start().to_save_data();
    floor(&mut s, I::Rock, 3);
    floor(&mut s, I::Dagger, 1);
    let g = GameSession::from_save_data(s).unwrap();
    let mut a = SessionAdapter::from(g.clone());
    let first = a.directory("p");
    let one = row(&first, "Pickup", 0, 1);
    let two = row(&first, "Pickup", 1, 1);
    let rev = a.revision();
    assert!(a
        .execute_directory("p", &[one.clone(), one.clone()])
        .is_err());
    assert!(a
        .execute_directory("z", std::slice::from_ref(&one))
        .is_err());
    assert_eq!(rev, a.revision());
    let info = a
        .execute_directory("p", &[one.clone(), two.clone()])
        .unwrap();
    assert_eq!((info.done, info.turns, a.generation()), (2, 2, 2));
    assert!(a
        .execute_directory("p", std::slice::from_ref(&two))
        .is_err());
    let mut b = SessionAdapter::from(g);
    let mut all = one;
    all.amount = 3;
    let info = b.execute_directory("p", &[all, two]).unwrap();
    assert_eq!((info.done, info.turns), (1, 1));
    assert!(b.observation().campaign.unwrap().carried_weight > 140);
}
#[test]
fn floor_food_and_shop_unit_payment() {
    let mut s = start().to_save_data();
    let meal = floor(&mut s, I::FoodRation, 3);
    let mut g = GameSession::from_save_data(s).unwrap();
    let before = g.world().carried_weight();
    act(&mut g, T::EatHere, meal, 1);
    assert_eq!(g.world().carried_weight(), before);
    assert_eq!(
        g.world().entities.get(meal).unwrap().item_quantity(),
        Some(2)
    );
    let mut s = start().to_save_data();
    let home = aihack_core::ids::LevelId::new(aihack_ai_contract::BranchId::Mines, 1);
    let (item, pos) = s
        .world
        .entities
        .entities()
        .iter()
        .find_map(|e| {
            let (k, _, loc, ..) = e.item()?;
            let (level, pos) = loc.map_position()?;
            (level == home && e.item_unpaid() == Some(true) && k == I::ScrollEnchantArmor)
                .then_some((e.id, pos))
        })
        .unwrap();
    s.world.gold = 500;
    s.world.current_level = home;
    s.world
        .entities
        .set_actor_location(s.world.player_id, home, pos);
    s.world.entities.set_item_quantity(item, 4);
    let mut g = GameSession::from_save_data(s).unwrap();
    act(&mut g, T::Pickup, item, 3);
    assert_eq!(g.world().shop_debt, 240);
    let owned = g.observation().inventory.last().unwrap().item;
    act(&mut g, T::Settle, owned, 1);
    assert_eq!((g.world().gold, g.world().shop_debt), (420, 160));
    act(&mut g, T::Drop, owned, 1);
    assert_eq!(g.world().shop_debt, 80);
    act(&mut g, T::Settle, owned, 1);
    assert_eq!((g.world().gold, g.world().shop_debt), (340, 0));
}
#[test]
fn classic_search_quantity_and_confirm() {
    let mut s = start().to_save_data();
    floor(&mut s, I::Rock, 5);
    let g = GameSession::from_save_data(s).unwrap();
    let mut app = TuiApp::new(g, UiRuntimeConfig::default());
    let before = app.revision();
    let key = |a: &mut TuiApp, k| {
        let event = Event::Key(KeyEvent::new(k, M::NONE));
        assert!(runtime_event_to_candidate(event, 60, 24, a).is_none());
    };
    for ch in "#pickup".chars() {
        key(&mut app, K::Char(ch))
    }
    for k in [K::Enter, K::Char('2'), K::Enter] {
        key(&mut app, k)
    }
    assert_eq!(before, app.revision());
    key(&mut app, K::Char('!'));
    assert_eq!(app.revision().turn, 1);
    assert_eq!(app.observation().inventory.last().unwrap().quantity, 2);
    app.quick_save().unwrap();
    app.quick_load().unwrap();
    assert_eq!(app.observation().inventory.last().unwrap().quantity, 2);
}

#[test]
fn partial_put_when_whole_stack_will_not_fit() {
    let mut s = start().to_save_data();
    let target = floor(&mut s, I::BagOfHolding, 1);
    add(&mut s, I::Rock, 39, L::InContainer { container: target });
    let owner = s.world.player_id;
    let id = add(&mut s, I::Rock, 3, L::Inventory { owner });
    let mut game = GameSession::from_save_data(s).unwrap();
    assert!(
        !game.observation().legal_actions.contains(&C::ContainerPut {
            container: target,
            item: id
        })
    );
    let book = game.directory("public", 0);
    let page = book.pages.iter().find(|p| p.name == "Put").unwrap();
    let choice = page
        .rows
        .iter()
        .find(|r| r.label.contains("fits 1 of 3"))
        .unwrap();
    assert_eq!(choice.limit, 1);
    let token = choice.token.clone().unwrap();
    let bad = Pick {
        token: token.clone(),
        amount: 2,
        letter: None,
    };
    let original = game.revision();
    assert!(game.execute_directory("public", 0, &[bad]).is_err());
    assert_eq!(game.revision(), original);
    let info = game
        .execute_directory(
            "public",
            0,
            &[Pick {
                token,
                amount: 1,
                letter: None,
            }],
        )
        .unwrap();
    assert_eq!(info.done, 1);
    assert_eq!(
        game.world().entities.get(id).unwrap().item_quantity(),
        Some(2)
    );
    restored(&game);
}

#[test]
fn nested_hidden_contents_never_change_the_choice() {
    for count in [38, 39] {
        let mut replies = vec![];
        for nested in [I::BagOfHolding, I::Sack] {
            let mut s = start().to_save_data();
            let target = floor(&mut s, I::BagOfHolding, 1);
            add(&mut s, I::Rock, count, L::InContainer { container: target });
            let owner = s.world.player_id;
            let item = add(&mut s, I::Sack, 1, L::Inventory { owner });
            let inner = add(&mut s, I::Sack, 1, L::InContainer { container: item });
            add(&mut s, nested, 1, L::InContainer { container: inner });
            let mut g = GameSession::from_save_data(s).unwrap();
            let b = g.directory("s", 0);
            let choice = b
                .pages
                .iter()
                .find(|p| p.name == "Put")
                .unwrap()
                .rows
                .iter()
                .find(|r| r.label.contains("sack") && r.label.contains("floor"))
                .unwrap();
            let pick = Pick {
                token: choice.token.clone().unwrap(),
                amount: 1,
                letter: None,
            };
            replies.push(serde_json::to_vec(&b).unwrap());
            let before = g.revision();
            let info = g.execute_directory("s", 0, &[pick]).unwrap();
            assert_eq!(info.turns, u64::from(nested == I::BagOfHolding));
            if nested == I::Sack {
                assert_eq!(g.revision(), before)
            }
            restored(&g);
        }
        assert!(replies[0] == replies[1], "hidden content leaked at {count}");
    }
}

#[test]
fn altar_floor_offer_and_cancelled_query() {
    let mut data = start().to_save_data();
    let level = aihack_core::ids::LevelId::main(3);
    let map = data.world.levels.map(level).unwrap();
    let pos = (0..map.height)
        .flat_map(|y| (0..map.width).map(move |x| aihack_ai_contract::Pos { x, y }))
        .find(|&p| map.tile(p) == Ok(aihack_ai_contract::TileKind::Altar))
        .unwrap();
    data.world.current_level = level;
    data.world
        .entities
        .set_actor_location(data.world.player_id, level, pos);
    let item = add(&mut data, I::PotionCure, 3, L::OnMap { level, pos });
    let mut g = GameSession::from_save_data(data).unwrap();
    let before = g.to_save_data();
    let book = g.directory("s", 0);
    assert!(g.to_save_data() == before);
    let offer = book
        .pages
        .iter()
        .find(|p| p.name == "Offer")
        .unwrap()
        .rows
        .iter()
        .find(|r| r.label.contains("Floor"))
        .unwrap();
    assert!(!offer.label.contains("cure"));
    act(&mut g, T::OfferHere, item, 1);
    assert_eq!(
        g.world().entities.get(item).unwrap().item_quantity(),
        Some(2)
    );
    assert_eq!(g.world().inventory.entries.len(), 5);
}

#[test]
fn headless_replays_partial_selection_and_zero_turn_adjust() {
    use aihack_runtime::save::ReplayLineV1;
    let mut data = start().to_save_data();
    let owner = data.world.player_id;
    let item = add(&mut data, I::Rock, 4, L::Inventory { owner });
    let mut g = GameSession::from_save_data(data).unwrap();
    let mut replay = g.clone();
    let mut trace = vec![];
    for (task, amount) in [(T::Letter('Z'), 4), (T::Drop, 2)] {
        let command = C::Manage { task, item, amount };
        let turn_before = g.turn();
        let outcome = g.submit(command);
        assert!(outcome.accepted);
        trace.push(ReplayLineV1 {
            command,
            turn_before,
            snapshot_hash_after: outcome.snapshot_hash.clone(),
            outcome,
        });
    }
    aihack_headless::run_replay_to_turn(&mut replay, 1, &trace).unwrap();
    assert!(replay.to_save_data() == g.to_save_data());
}

#[test]
fn directory_only_executes_current_protocol_selection() {
    use aihack_runtime::adapter::protocol::*;
    let path = std::env::temp_dir().join(format!(
        "aihack-gp7-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&path).unwrap();
    let mut host = Host::open(&path).unwrap();
    let header = |r: &Reply| Header {
        v: 1,
        session_id: r.session_id.clone(),
        request_id: r.next_request_id.clone(),
        expected_revision: r.revision.clone(),
    };
    let title = host.handle(Request::View(View { v: 1 }));
    let first = host.handle(Request::New(New {
        header: header(&title),
        build: Build::Equipped {
            seed: "42".into(),
            role: Role::Knight,
            race: None,
            alignment: None,
            hero_name: String::new(),
        },
    }));
    let choose = |r: &Reply, picks| {
        Request::Directory(DirectoryRequest {
            header: header(r),
            picks,
        })
    };
    let query = host.handle(choose(&first, vec![]));
    assert_eq!(query.revision, first.revision);
    let book = query.directory.as_ref().unwrap();
    let wait = row(book, "Wait", 0, 1);
    let ok = host.handle(choose(&query, vec![wait.clone()]));
    assert_eq!(ok.turn, "1");
    assert_eq!(ok.completed.unwrap().done, 1);
    let live = host.handle(Request::View(View { v: 1 }));
    let stale = host.handle(choose(&live, vec![wait]));
    assert_eq!(stale.error_code, Some("InvalidChoice"));
    assert_eq!((stale.turn, stale.revision), (live.turn, live.revision));
    drop(host);
    for f in std::fs::read_dir(&path).unwrap() {
        std::fs::remove_file(f.unwrap().path()).unwrap();
    }
    std::fs::remove_dir(path).unwrap();
}

#[path = "gp7/audit73.rs"]
mod audit73;
