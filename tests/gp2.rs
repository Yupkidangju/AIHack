use aihack_ai_contract::{
    CommandIntent as C, DipTarget, EntityId, EquipmentSlot, ItemKind as I, Role,
};
use aihack_core::domain::entity::EntityLocation;
use aihack_runtime::{adapter::SessionAdapter, save::SaveDataV1, GameClient, GameSession};
use std::collections::BTreeSet;
fn start(role: Role, seed: u64) -> GameSession {
    let mut game = GameSession::try_new(seed).unwrap();
    assert!(game.submit(C::Wait).accepted);
    assert!(game.submit(C::StartCampaign { role }).accepted);
    game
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
    let letter = s.world.inventory.add_existing_with_next_letter(id).unwrap();
    assert!(s.world.entities.set_item_letter(id, letter));
    id
}
fn reload(g: &GameSession) -> GameSession {
    // AttackProfile.name은 serde(skip)이다. 실제 저장 바이트와 공개 관측을 각각 대조한다.
    let bytes = serde_json::to_vec(&g.to_save_data()).unwrap();
    let restored = GameSession::from_save_data(serde_json::from_slice(&bytes).unwrap()).unwrap();
    assert!(serde_json::to_vec(&restored.to_save_data()).unwrap() == bytes);
    assert_eq!(restored.revision(), g.revision());
    assert_eq!(restored.observation(), g.observation());
    restored
}

fn sample() -> SaveDataV1 {
    start(Role::Knight, 42).to_save_data()
}
fn load(data: SaveDataV1) -> GameSession {
    GameSession::from_save_data(data).unwrap()
}
fn view(g: &GameSession) -> aihack_runtime::adapter::PublicView {
    SessionAdapter::from(g.clone()).view("gp2")
}
fn act(g: &mut GameSession, c: C) -> String {
    let before = g.to_save_data();
    let result = g.submit(c);
    assert!(result.accepted, "{c:?} {:?}", result.events);
    let v = view(g);
    let log = v.log.join(" | ");
    let restored = reload(g);
    assert_eq!(view(&restored).log, v.log);
    println!(
        "{c:?} turn {}->{} rng {}->{} gold {}->{} weight {} debt {} {log}",
        before.turn,
        g.turn(),
        before.rng_state.draws,
        g.to_save_data().rng_state.draws,
        before.world.gold,
        g.to_save_data().world.gold,
        g.world().carried_weight(),
        g.observation().player.shop_debt
    );
    log
}

#[test]
fn catalog() {
    let defs = aihack_content::load_items().unwrap();
    let ids = defs.iter().map(|e| e.id.as_str()).collect::<BTreeSet<_>>();
    assert_eq!(defs.len(), 133);
    assert_eq!(ids.len(), 133);
    assert_eq!(I::ALL.len(), 133);
    assert_eq!(ids, I::ALL.iter().map(|k| k.toml_id()).collect());
    let base = sample();

    for &kind in I::ALL {
        let id = kind.toml_id();
        assert_eq!(aihack_content::item_kind_from_id(id).unwrap(), kind);
        let data = aihack_runtime::domain::item::try_item_data(kind).unwrap();
        let def = defs.iter().find(|e| e.id == id).unwrap();
        assert_eq!(data.kind, kind);
        assert_eq!(data.weight, def.weight);
        assert_eq!(def.stackable, Some(kind.is_stackable()), "{id}");
        assert_eq!(
            def.unidentified_pool.is_some(),
            kind.requires_kind_identification(),
            "{id}"
        );
        let mut s = base.clone();
        let item = if kind == I::AmuletAscension {
            let id = s.world.campaign.unwrap().amulet;
            s.world.entities.set_item_location(
                id,
                EntityLocation::Inventory {
                    owner: s.world.player_id,
                },
            );
            let letter = s.world.inventory.add_existing_with_next_letter(id).unwrap();
            s.world.entities.set_item_letter(id, letter);
            id
        } else {
            give(&mut s, kind)
        };
        if kind.requires_kind_identification() {
            s.world.identified_items.retain(|&k| k != kind);
        }
        let mut rows = vec![];
        for known in [false, true] {
            if known {
                if kind.requires_kind_identification() && !s.world.identified_items.contains(&kind)
                {
                    s.world.identified_items.push(kind);
                    s.world.identified_items.sort_by_key(|k| *k as u16);
                }
                s.world.entities.set_item_buc_known(item, true);
                s.world.entities.set_item_enchant_known(item, true);
            }
            let g =
                GameSession::from_save_data(s.clone()).unwrap_or_else(|e| panic!("{id}: {e:?}"));
            let v = view(&g);
            let row = v.inventory.last().unwrap();
            let expected =
                aihack_runtime::appearance::display_name_for_world_item(42, g.world(), item, kind);
            assert_eq!(row.name, expected, "{id}");
            assert_eq!(row.quantity, 1);
            assert_eq!(
                row.identified,
                known || !kind.requires_kind_identification(),
                "{id}"
            );
            if !row.identified {
                assert_eq!(
                    Some(row.name.as_str()),
                    aihack_runtime::appearance::appearance_for_kind(42, kind)
                );
                let facts = row.facts.as_ref().unwrap();
                assert!(facts.buc.is_none() && facts.uses.is_none() && facts.bonus.is_none());
            }
            let actions = v
                .actions
                .iter()
                .filter(|a| a.letter == Some(row.letter))
                .map(|a| a.kind)
                .collect::<BTreeSet<_>>();
            rows.push(format!(
                "{}|{}",
                row.name,
                actions.into_iter().collect::<Vec<_>>().join(",")
            ));
        }
        println!(
            "GP2|{id}|{kind:?}|{:?}|{}|{}|{}|{}",
            data.class,
            kind.is_stackable(),
            kind.requires_kind_identification(),
            data.weight,
            rows.join("|")
        );
    }
}

#[test]
fn take_off_and_replace() {
    let mut s = sample();
    let dagger = give(&mut s, I::Dagger);
    let sword = s.world.inventory.entries[0].item;
    let mut g = load(s);
    act(&mut g, C::Wield { item: sword });
    let old = g.to_save_data().event_log.len();
    act(&mut g, C::Wield { item: dagger });
    let notes = g.to_save_data().item_notes;
    let note = notes.range(old..).next().unwrap().1;
    assert!(
        note.contains("f dagger x1") && note.contains("a long sword x1"),
        "{note}"
    );
}
#[test]
fn remove_armor() {
    let mut g = load(sample());
    let item = g.observation().inventory[1].item;
    act(&mut g, C::Wear { item });
    let log = act(
        &mut g,
        C::TakeOff {
            slot: EquipmentSlot::Body,
        },
    );
    assert!(
        log.contains("take off your body armor. · b leather armor x1"),
        "{log}"
    );
}
#[test]
fn bag_put() {
    let mut s = sample();
    let container = give(&mut s, I::Sack);
    let item = s.world.inventory.entries[3].item;
    s.world.entities.set_item_quantity(item, 2);
    let mut g = load(s);
    let log = act(&mut g, C::ContainerPut { container, item });
    assert!(log.contains("d food ration x2"), "{log}");
    let log = act(&mut g, C::ContainerTake { container, item });
    assert!(log.contains("pickup d food ration x2"));
}
#[test]
fn spent_spellbook() {
    let mut s = sample();
    let item = give(&mut s, I::SpellbookForceBolt);
    s.world.entities.set_item_charges(item, Some(1));
    let mut g = load(s);
    let old = view(&g).inventory.last().unwrap().name.clone();
    let log = act(&mut g, C::Read { item });
    assert!(!g.world().inventory.contains(item));
    assert!(
        log.contains(&format!("f {old} x1")) && log.contains("dust"),
        "{log}"
    );
}
#[test]
fn dilution() {
    for (qty, merge) in [(1, false), (2, false), (2, true)] {
        let mut s = sample();
        let item = give(&mut s, I::PotionCure);
        s.world.entities.set_item_quantity(item, qty);
        let water = give(&mut s, I::PotionWater);
        if merge {
            s.world.entities.set_item_quantity(water, 2);
        }
        let mut g = load(s);
        let old = view(&g).inventory[5].name.clone();
        let log = act(
            &mut g,
            C::Dip {
                item,
                target: DipTarget::Item(water),
            },
        );
        let after = view(&g);
        assert!(log.contains(&format!("f {old} x1")), "{log}");
        let result = after.inventory.last().unwrap();
        assert_eq!(result.letter, if qty == 1 { 'f' } else { 'g' });
        assert_eq!(result.quantity, if merge { 2 } else { 1 });
        assert_eq!(g.world().inventory.contains(water), merge);
        assert_eq!(
            g.world().entities.get(item).unwrap().item().unwrap().0,
            if qty == 1 {
                I::PotionWater
            } else {
                I::PotionCure
            }
        );
        assert!(
            log.contains(&format!("-> {} {} x1", result.letter, result.name)),
            "{log}"
        );
    }
}

#[test]
fn sold_unit() {
    let mut s = sample();
    let level = aihack_core::ids::LevelId::main(2);
    let map = s.world.levels.map(level).unwrap();
    let pos = (0..map.height)
        .flat_map(|y| (0..map.width).map(move |x| aihack_ai_contract::Pos { x, y }))
        .find(|&p| map.tile(p) == Ok(aihack_ai_contract::TileKind::Shop))
        .unwrap();
    s.world.current_level = level;
    s.world
        .entities
        .set_actor_location(s.world.player_id, level, pos);
    let item = s.world.inventory.entries[3].item;
    s.world.entities.set_item_quantity(item, 3);
    let mut g = load(s);
    let log = act(&mut g, C::Sell { item });
    assert_eq!(view(&g).inventory[3].quantity, 2);
    assert!(log.contains("d food ration x1"));
}
#[test]
fn remove_ring_by_slot() {
    let mut s = sample();
    let item = give(&mut s, I::RingProtection);
    let mut g = load(s);
    let old = view(&g).inventory.last().unwrap().name.clone();
    let equip = act(&mut g, C::PutOn { item });
    assert!(equip.contains(&format!("f {old} x1")));
    let identified = view(&g).inventory.last().unwrap().name.clone();
    assert_ne!(old, identified);
    let log = act(&mut g, C::RemoveRing);
    assert!(log.contains(&format!("take off your ring. · f {identified} x1")));
}
#[test]
fn destroyed_containers() {
    let mut s = sample();
    let container = give(&mut s, I::BagOfHolding);
    let item = give(&mut s, I::BagOfHolding);
    let mut g = load(s);
    let log = act(&mut g, C::ContainerPut { container, item });
    assert_eq!(view(&g).inventory.len(), 5);
    assert!(log.contains("f bag of holding x1") && log.contains("g bag of holding x1"));
}
#[test]
fn granted_item() {
    let mut s = sample();
    let item = give(&mut s, I::WandWishing);
    let mut g = load(s);
    let log = act(
        &mut g,
        C::Wish {
            item,
            wish: aihack_ai_contract::WishChoice::Item {
                kind: I::Dagger,
                blessed: true,
                enchant: 2,
            },
        },
    );
    assert!(log.contains("g dagger x1"));
}

#[test]
fn classic_history_shows_transformation_result() {
    use aihack_tui::tui::{render_frame, TuiApp, UiCommandCandidate, UiRuntimeConfig};
    use ratatui::{backend::TestBackend, Terminal};
    let mut s = sample();
    let item = give(&mut s, I::PotionCure);
    let water = give(&mut s, I::PotionWater);
    let mut g = load(s);
    act(
        &mut g,
        C::Dip {
            item,
            target: DipTarget::Item(water),
        },
    );
    for width in [60, 80] {
        let mut app = TuiApp::new(reload(&g), UiRuntimeConfig::default());
        app.handle_candidate_owned(UiCommandCandidate::ShowMessages)
            .unwrap();
        let mut term = Terminal::new(TestBackend::new(width, 24)).unwrap();
        term.draw(|f| render_frame(f, &mut app)).unwrap();
        let buf = term.backend().buffer();
        let screen = (0..24)
            .map(|y| (0..width).map(|x| buf[(x, y)].symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");
        println!("{screen}");
        assert!(screen.contains("murky potion x1") && screen.contains("f potion of water x1"));
    }
}

fn floor(s: &mut SaveDataV1, kind: I, qty: u16) -> EntityId {
    let id = s
        .world
        .entities
        .spawn_item(
            kind,
            EntityLocation::OnMap {
                level: s.world.current_level,
                pos: aihack_ai_contract::Pos { x: 8, y: 4 },
            },
        )
        .unwrap();
    assert!(s.world.entities.set_item_quantity(id, qty));
    id
}

#[test]
fn stack_change_and_history_have_different_quantities() {
    let mut s = sample();
    let item = give(&mut s, I::Rock);
    s.world.entities.set_item_quantity(item, 3);
    let incoming = floor(&mut s, I::Rock, 2);
    let mut g = load(s);
    let log = act(&mut g, C::Pickup);
    assert!(log.contains("pickup f rock x2"));
    assert_eq!(view(&g).inventory.last().unwrap().quantity, 5);
    assert_eq!(
        g.world().entities.get(incoming).unwrap().item().unwrap().2,
        EntityLocation::Consumed
    );
    let log = act(
        &mut g,
        C::Throw {
            item,
            direction: aihack_ai_contract::Direction::East,
        },
    );
    assert!(log.contains("f rock x1"));
    assert_eq!(view(&g).inventory.last().unwrap().quantity, 4);
    let log = act(&mut g, C::Drop { item });
    assert!(log.contains("drop f rock x4"));
    assert!(view(&g).underfoot[0].contains("rock x4"));
}

#[test]
fn old_name_survives_letter_reuse_and_later_identification() {
    let mut s = sample();
    let first = give(&mut s, I::PotionCure);
    let later = floor(&mut s, I::Dagger, 1);
    let mut g = load(s);
    let old = view(&g).inventory.last().unwrap().name.clone();
    let log = act(&mut g, C::Quaff { item: first });
    assert!(log.contains(&format!("consumed f {old} x1")));
    let log = act(&mut g, C::Pickup);
    assert_eq!(g.world().inventory.letter_for(later).unwrap().0, 'f');
    assert!(log.contains("pickup f dagger x1"));
    assert!(log.contains(&format!("consumed f {old} x1")));
    assert!(!log.contains("consumed f dagger"));
}
#[test]
fn appraisal_and_unknown_numeric_fields_are_independent() {
    let mut s = sample();
    let first = give(&mut s, I::WandFire);
    let second = give(&mut s, I::WandFire);
    let scroll = give(&mut s, I::ScrollIdentify);
    s.world.entities.set_item_charges(first, Some(0));
    let mut g = load(s);
    capture("before", &g);
    let unknown = view(&g).inventory[5].name.clone();
    assert_eq!(view(&g).inventory[5].facts.as_ref().unwrap().uses, None);
    let log = act(
        &mut g,
        C::Identify {
            scroll,
            target: first,
        },
    );
    let v = view(&g);
    capture("after", &g);
    assert_ne!(v.inventory[5].name, unknown);
    assert_eq!(v.inventory[5].name, v.inventory[6].name);
    assert!(log.contains(&format!("identified item · f {} x1", v.inventory[5].name)));
    assert_eq!(v.inventory[5].facts.as_ref().unwrap().uses, Some(0));
    assert_eq!(v.inventory[6].facts.as_ref().unwrap().uses, None);
    assert!(g.world().inventory.contains(second));
}

#[test]
fn action_notes_are_bounded_and_not_reconstructed() {
    let mut g = load(sample());
    let item = g.observation().inventory[1].item;
    act(&mut g, C::Wear { item });
    act(
        &mut g,
        C::TakeOff {
            slot: EquipmentSlot::Body,
        },
    );
    let mut s = g.to_save_data();
    let index = *s.item_notes.keys().next_back().unwrap();
    for (i, text) in [
        (index, "control\n".to_owned()),
        (index, "x".repeat(257)),
        (index - 1, "wrong event".to_owned()),
        (0, "not an action".to_owned()),
    ] {
        let mut bad = s.clone();
        bad.item_notes.insert(i, text);
        assert!(GameSession::from_save_data(bad).is_err());
    }
    let mut hidden = s.clone();
    hidden.public_event_indices.retain(|&i| i != index);
    assert!(GameSession::from_save_data(hidden).is_err());
    s.item_notes.clear();
    let legacy = load(s);
    assert!(view(&legacy)
        .log
        .iter()
        .any(|line| line == "You take off your body armor."));
    for _ in 0..5 {
        assert!(g.submit(C::Wait).accepted)
    }
    assert!(reload(&g).to_save_data().item_notes.is_empty());
}

#[test]
fn offering_identifies_the_remaining_stack() {
    let mut data = sample();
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
    let item = give(&mut data, I::PotionCure);
    data.world.entities.set_item_quantity(item, 3);
    let mut g = load(data);
    let old = view(&g).inventory.last().unwrap().name.clone();
    let log = act(&mut g, C::Offer { item });
    let v = view(&g);
    let remaining = v.inventory.last().unwrap();
    assert_eq!(remaining.quantity, 2);
    assert!(log.contains(&format!("consumed f {old} x1")));
    assert!(
        log.contains(&format!("identified item · f {} x2", remaining.name)),
        "{log}"
    );
}

#[test]
fn engraving_tool_is_named_without_disclosing_charges() {
    use aihack_ai_contract::{EngravingMethod, EngravingText};
    let mut s = sample();
    let item = give(&mut s, I::WandFire);
    if !s.world.identified_items.contains(&I::WandFire) {
        s.world.identified_items.push(I::WandFire);
        s.world.identified_items.sort_by_key(|k| *k as u16);
    }
    let mut g = load(s);
    let before = view(&g);
    let tool = before.inventory.last().unwrap();
    assert_eq!(tool.facts.as_ref().unwrap().uses, None);
    let c = C::Engrave {
        method: EngravingMethod::Item(item),
        text: EngravingText::Warning,
    };
    assert!(g.observation().legal_actions.contains(&c));
    let old = g
        .world()
        .entities
        .get(item)
        .unwrap()
        .item()
        .unwrap()
        .4
        .unwrap();
    let log = act(&mut g, c);
    assert_eq!(
        g.world().entities.get(item).unwrap().item().unwrap().4,
        Some(old - 1)
    );
    assert_eq!(
        view(&g)
            .inventory
            .last()
            .unwrap()
            .facts
            .as_ref()
            .unwrap()
            .uses,
        None
    );
    assert!(
        log.contains(&format!("f {} x1", tool.name)) && !log.contains("charges"),
        "{log}"
    );
}

// 감사용 사본은 명시적으로 지정한 새 출력 폴더에만 남긴다.
fn capture(label: &str, g: &GameSession) {
    let Some(dir) = std::env::var_os("AIHACK_GP2_CAPTURE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    for (kind, data) in [
        ("save", serde_json::to_vec(&g.to_save_data()).unwrap()),
        ("view", serde_json::to_vec(&view(g)).unwrap()),
    ] {
        let mut out = std::fs::File::create_new(dir.join(format!("{label}-{kind}.json"))).unwrap();
        std::io::Write::write_all(&mut out, &data).unwrap();
    }
}

#[test]
fn mixing_keeps_unidentified_output_private() {
    let mut s = sample();
    let item = s.world.inventory.entries[4].item;
    let reagent = give(&mut s, I::PotionCure);
    s.world
        .identified_items
        .retain(|x| !matches!(x, I::PotionCure | I::PotionExtraHealing));
    let mut g = load(s);
    let command = C::Dip {
        item,
        target: DipTarget::Item(reagent),
    };
    assert!(g.observation().legal_actions.contains(&command));
    let log = act(&mut g, command);
    let v = view(&g);
    let output = v.inventory.last().unwrap();
    assert!(!output.identified);
    assert_eq!(
        g.world().entities.get(item).unwrap().item().unwrap().0,
        I::PotionExtraHealing
    );
    assert!(log.contains(&format!("-> e {} x1", output.name)));
    assert!(!log.contains(&aihack_runtime::item_display_name(I::PotionExtraHealing)));
    assert!(!log.contains(&aihack_runtime::item_display_name(I::PotionCure)));
}

mod audit64 {
    use super::*;
    use aihack_ai_contract::{Direction as D, DoorState, GameEvent, Pos, TileKind};
    use std::path::{Path, PathBuf};

    fn input(name: &str, fallback: impl FnOnce() -> GameSession) -> GameSession {
        if let Some(root) = std::env::var_os("AIHACK_A64_DIR") {
            let bytes = std::fs::read(PathBuf::from(root).join(name)).unwrap();
            return load(serde_json::from_slice(&bytes).unwrap());
        }
        fallback()
    }

    fn output(g: &GameSession, name: &str) {
        if let Some(root) = std::env::var_os("AIHACK_A64_DIR") {
            let legacy = input(name, || unreachable!());
            assert_eq!(legacy.revision(), g.revision());
            assert_eq!(
                reload(&legacy).to_save_data().item_notes,
                legacy.to_save_data().item_notes
            );
            if name.ends_with("-done.json") {
                assert!(legacy.to_save_data().item_notes.is_empty());
            }
            let mut old: serde_json::Value =
                serde_json::from_slice(&std::fs::read(PathBuf::from(root).join(name)).unwrap())
                    .unwrap();
            let mut current = serde_json::to_value(g.to_save_data()).unwrap();
            for save in [&mut old, &mut current] {
                save.as_object_mut().unwrap().remove("item_notes");
            }
            assert!(old == current, "{name}: state, RNG or raw event changed");
        }
        if let Some(dir) = std::env::var_os("AIHACK_A64_CAPTURE") {
            let path = Path::new(&dir);
            assert!(!path.join(name).exists());
            aihack_runtime::save::ArtifactStore::open(path)
                .unwrap()
                .save_session(g, Path::new(name))
                .unwrap();
        }
    }

    #[test]
    fn erosion_affects_the_whole_stack() {
        for qty in [1, 3] {
            let mut g = input(&format!("spear-{qty}.json"), || {
                let mut s = sample();
                let item = give(&mut s, I::Spear);
                s.world.entities.set_item_quantity(item, qty);
                give(&mut s, I::PotionWater);
                load(s)
            });
            let bag = g.observation().inventory;
            let item = bag[5].item;
            let water = bag[6].item;
            let cmd = C::Dip {
                item,
                target: DipTarget::Item(water),
            };
            assert!(g.observation().legal_actions.contains(&cmd));
            let log = act(&mut g, cmd);
            assert!(!g.world().inventory.contains(water));
            let row = &g.observation().inventory[5];
            assert_eq!((row.quantity, row.erosion), (qty, 1));
            output(&g, &format!("rust-{qty}.json"));
            if qty == 3 {
                let mut split = reload(&g);
                act(
                    &mut split,
                    C::Throw {
                        item,
                        direction: D::East,
                    },
                );
                let mut stacks = split
                    .to_save_data()
                    .world
                    .entities
                    .entities()
                    .iter()
                    .filter_map(|e| {
                        (e.item()?.0 == I::Spear).then_some((e.item_quantity()?, e.item_erosion()?))
                    })
                    .collect::<Vec<_>>();
                stacks.sort();
                assert_eq!(stacks, vec![(1, 1), (2, 1)]);
            }
            assert!(
                log.contains(&format!("f spear x{qty} + g potion of water x1")),
                "{log}"
            );
        }
    }
    #[test]
    fn blessing_splits_one_instead_of_eroding_the_stack() {
        let mut s = sample();
        let item = give(&mut s, I::Spear);
        s.world.entities.set_item_quantity(item, 3);
        let water = give(&mut s, I::PotionWater);
        s.world
            .entities
            .set_item_buc(water, aihack_ai_contract::BucStatus::Blessed);
        let mut g = load(s);
        let log = act(
            &mut g,
            C::Dip {
                item,
                target: DipTarget::Item(water),
            },
        );
        let rows = g.observation().inventory;
        assert_eq!(rows[5].quantity, 2);
        assert_eq!(rows[6].quantity, 1);
        assert_eq!(
            rows[6].facts.as_ref().unwrap().buc,
            Some(aihack_ai_contract::BucStatus::Blessed)
        );
        assert!(log.contains("f spear x1 + g potion of water x1 -> g spear x1"));
    }

    #[test]
    fn dig_receipt_follows_the_terrain_change() {
        let mut g = start(Role::Archeologist, 42);
        for _ in 0..2 {
            assert!(g.submit(C::Move(D::North)).accepted);
        }
        let old = input("dig.json", || g.clone());
        assert_eq!(g.revision(), old.revision());
        let item = g.observation().inventory[0].item;
        let c = C::Apply {
            item,
            direction: Some(D::North),
        };
        assert!(g.observation().legal_actions.contains(&c));
        let log = act(&mut g, c);
        assert_eq!(
            g.world().current_map().tile(Pos { x: 8, y: 1 }),
            Ok(TileKind::Floor)
        );
        output(&g, "dig-done.json");
        assert!(
            log.contains("You dig through the rock. · a pick-axe x1"),
            "{log}"
        );
    }

    fn key_game() -> GameSession {
        input("key.json", || {
            let mut s = sample();
            give(&mut s, I::SkeletonKey);
            s.world.entities.set_actor_location(
                s.world.player_id,
                s.world.current_level,
                Pos { x: 13, y: 5 },
            );
            load(s)
        })
    }
    #[test]
    fn locking_and_unlocking_each_record_the_key() {
        let mut g = key_game();
        let item = g.observation().inventory[5].item;
        let before = g.to_save_data();
        assert!(
            !g.submit(C::Apply {
                item,
                direction: Some(D::West)
            })
            .accepted
        );
        assert_eq!(g.to_save_data(), before);
        for door in [DoorState::Locked, DoorState::Closed] {
            let c = C::Apply {
                item,
                direction: Some(D::East),
            };
            assert!(g.observation().legal_actions.contains(&c));
            act(&mut g, c);
            assert_eq!(
                g.world().current_map().tile(Pos { x: 14, y: 5 }),
                Ok(TileKind::Door(door))
            );
            g = reload(&g);
        }
        output(&g, "key-done.json");
        let entries = view(&g).log;
        for verb in ["lock", "unlock"] {
            assert!(
                entries.contains(&format!("You {verb} the door. · f skeleton key x1")),
                "{entries:?}"
            );
        }
        act(&mut g, C::Drop { item });
        assert!(view(&reload(&g))
            .log
            .iter()
            .any(|l| l.contains("unlock the door. · f skeleton key x1")));
    }
    #[test]
    fn tool_annotation_stays_with_its_action() {
        let mut s = sample();
        let item = give(&mut s, I::TinWhistle);
        let mut g = load(s);
        let log = act(
            &mut g,
            C::Apply {
                item,
                direction: None,
            },
        );
        assert_eq!(log.matches("f tin whistle x1").count(), 1);
        let mut bad = g.to_save_data();
        let message = bad
            .event_log
            .iter()
            .find(|e| matches!(e, GameEvent::Message { .. }))
            .unwrap()
            .clone();
        let i = bad.event_log.len();
        bad.event_log.push(message);
        bad.public_event_indices.push(i);
        bad.item_notes.insert(i, "f tin whistle x1".into());
        assert!(GameSession::from_save_data(bad).is_err());
    }

    #[test]
    fn monster_feedback_and_wrong_transition_cannot_own_the_note() {
        use aihack_core::domain::{entity::Faction, monster::MonsterKind};
        let mut s = key_game().to_save_data();
        let item = s.world.inventory.entries[5].item;
        let kind = MonsterKind::Orc;
        let template = aihack_content::monster_template_from_registry(
            kind,
            aihack_content::registry().unwrap(),
        )
        .unwrap();
        let pos = Pos { x: 12, y: 5 };
        let orc = s
            .world
            .entities
            .spawn_monster_with_faction(kind, template, Faction::Hostile, pos)
            .unwrap();
        s.world
            .entities
            .set_actor_location(orc, s.world.current_level, pos);
        let potion = s
            .world
            .entities
            .spawn_item(I::PotionHealing, EntityLocation::Inventory { owner: orc })
            .unwrap();
        s.world.entities.push_monster_inventory(orc, potion);
        s.world.entities.actor_stats_mut(orc).unwrap().hp = 2;
        let mut g = load(s);
        let log = act(
            &mut g,
            C::Apply {
                item,
                direction: Some(D::East),
            },
        );
        assert!(log.contains("quaffs a healing potion"), "{log}");
        assert_eq!(log.matches("f skeleton key x1").count(), 1);
        let data = g.to_save_data();
        let (&index, note) = data.item_notes.iter().next().unwrap();
        let later = *data
            .public_event_indices
            .iter()
            .find(|&&i| i > index && matches!(data.event_log[i], GameEvent::Message { .. }))
            .unwrap();
        let mut bad = data.clone();
        bad.item_notes.insert(later, note.clone());
        assert!(GameSession::from_save_data(bad).is_err());
        let mut bad = data.clone();
        bad.event_log[index] = data.event_log[later].clone();
        assert!(GameSession::from_save_data(bad).is_err());
        let mut bad = data.clone();
        bad.event_log[index - 1] = GameEvent::DoorChanged {
            pos: Pos { x: 14, y: 5 },
            from: DoorState::Closed,
            to: DoorState::Open,
        };
        assert!(GameSession::from_save_data(bad).is_err());
        let mut bad = data.clone();
        bad.public_event_indices.retain(|&i| i != index);
        assert!(GameSession::from_save_data(bad).is_err());
        let mut legacy = data;
        legacy.item_notes.clear();
        assert!(view(&reload(&load(legacy)))
            .log
            .iter()
            .any(|s| s == "You lock the door."));
    }

    #[test]
    fn key_receipt_survives_letter_reuse() {
        let mut s = key_game().to_save_data();
        // 펫의 연속 이동으로 열쇠 사건이 8개 이력에서 밀려나지 않도록 시야 밖에 둔다.
        let level = s.world.current_level;
        let pet = s
            .world
            .entities
            .alive_friendly_at(level, Pos { x: 7, y: 3 })
            .unwrap();
        assert!(s
            .world
            .entities
            .set_actor_location(pet, level, Pos { x: 3, y: 4 }));
        let key = s.world.inventory.entries[5].item;
        let dagger = s
            .world
            .entities
            .spawn_item(
                I::Dagger,
                EntityLocation::OnMap {
                    level: s.world.current_level,
                    pos: Pos { x: 13, y: 5 },
                },
            )
            .unwrap();
        let mut g = load(s);
        act(
            &mut g,
            C::Apply {
                item: key,
                direction: Some(D::East),
            },
        );
        act(&mut g, C::Drop { item: key });
        let log = act(&mut g, C::PickupItem { item: dagger });
        assert!(
            log.contains("lock the door. · f skeleton key x1")
                && log.contains("pickup f dagger x1"),
            "{log}"
        );
    }
}
