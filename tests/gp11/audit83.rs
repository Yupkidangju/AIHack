use super::*;
use aihack_ai_contract::{LearnedSpell, SpellKind};
use aihack_core::action::DipTarget;
use aihack_headless::{run_replay_all, run_replay_to_turn, HeadlessRunError, ReplayMismatchField};
use aihack_runtime::save::ReplayLineV1;

fn check(mode: &str, scroll: Option<B>) {
    let mut s = if scroll.is_some() {
        start()
    } else {
        let mut base = GameSession::try_new(42).unwrap();
        submit(&mut base, C::Wait, 0);
        assert!(
            base.start_equipped(C::StartCampaign { role: Role::Priest }, "")
                .accepted
        );
        let mut s = base.to_save_data();
        s.world.learned_spells = vec![LearnedSpell {
            spell: SpellKind::RemoveCurseSpell,
            learned_at_turn: 0,
        }];
        s
    };
    let hammer = give(&mut s, I::WarHammer);
    let water = give(&mut s, I::PotionWater);
    let paper = give(&mut s, I::ScrollRemoveCurse);
    let rock = give(&mut s, I::Rock);
    for (item, buc) in [
        (hammer, B::Uncursed),
        (water, B::Cursed),
        (paper, scroll.unwrap_or(B::Uncursed)),
        (rock, B::Cursed),
    ] {
        s.world.entities.set_item_buc(item, buc);
        s.world.entities.set_item_buc_known(item, true);
    }
    for kind in [I::PotionWater, I::ScrollRemoveCurse] {
        if !s.world.identified_items.contains(&kind) {
            s.world.identified_items.push(kind)
        }
    }
    let mut g = load(s);
    if g.world().inventory.equipped_shield.is_some() {
        submit(&mut g, C::TakeOff { slot: S::Shield }, 1);
    }
    submit(&mut g, C::Gear(G::Secondary(Some(hammer))), 0);
    submit(&mut g, C::Gear(G::Quiver(Some(rock))), 0);
    if mode == "main" {
        submit(&mut g, C::Gear(G::Swap), 1)
    }
    if mode != "reserve" {
        submit(&mut g, C::Gear(G::Dual), 0)
    }
    let dip = C::Dip {
        item: hammer,
        target: DipTarget::Item(water),
    };
    assert!(g.observation().legal_actions.contains(&dip));
    submit(&mut g, dip, 1);
    assert!(!g.world().inventory.contains(water));
    let mut g = restore(&g);
    assert_eq!(
        g.world().entities.get(hammer).unwrap().item_buc(),
        Some(B::Cursed)
    );
    if mode == "off" {
        reject(&mut g, C::Gear(G::Dual))
    }
    let before = g.observation();
    let action = if scroll.is_some() {
        C::Read { item: paper }
    } else {
        C::Cast {
            spell: SpellKind::RemoveCurseSpell,
            direction: None,
        }
    };
    assert!(before.legal_actions.contains(&action));
    submit(&mut g, action, 1);
    if scroll.is_none() {
        let after = g.observation();
        let cost = SpellKind::RemoveCurseSpell.mana_cost();
        assert!(after.last_events.iter().any(|e| matches!(e,
          aihack_core::event::GameEvent::SpellCast{spell:SpellKind::RemoveCurseSpell,mp_after,..}
            if *mp_after==before.player.mp-cost
        )), "{:?}",after.last_events);
    }
    let mut g = restore(&g);
    assert_eq!(g.world().inventory.contains(paper), scroll.is_none());
    assert_eq!(before.player.ac, g.observation().player.ac);
    assert_eq!(g.world().inventory.quiver, Some(rock));
    let bag = &g.world().inventory;
    assert_eq!(bag.dual, mode != "reserve");
    assert_eq!(
        if mode == "main" {
            bag.equipped_melee
        } else {
            bag.secondary
        },
        Some(hammer)
    );
    let known = |id| {
        g.observation()
            .inventory
            .into_iter()
            .find(|i| i.item == id)
            .unwrap()
            .facts
            .unwrap()
            .buc
            .unwrap()
    };
    let cleared = scroll == Some(B::Blessed) || (mode != "reserve" && scroll != Some(B::Cursed));
    println!(
        "{mode} {scroll:?} hammer={:?} quiver={:?} turn={} mp={}",
        known(hammer),
        known(rock),
        g.turn(),
        g.observation().player.mp
    );
    assert_eq!(
        known(rock),
        if scroll == Some(B::Blessed) {
            B::Uncursed
        } else {
            B::Cursed
        }
    );
    assert_eq!(known(hammer), if cleared { B::Uncursed } else { B::Cursed });
    let release = C::Gear(if mode == "reserve" {
        G::Secondary(None)
    } else {
        G::Dual
    });
    if mode == "off" && !cleared {
        reject(&mut g, release)
    } else {
        submit(&mut g, release, 0);
        assert!(!restore(&g).world().inventory.dual)
    }
}
#[test]
fn normal_active() {
    check("off", Some(B::Uncursed))
}
#[test]
fn controls() {
    for mode in ["main", "reserve", "off"] {
        for buc in [B::Blessed, B::Uncursed, B::Cursed] {
            if (mode, buc) != ("off", B::Uncursed) {
                check(mode, Some(buc))
            }
        }
    }
}
#[test]
fn spell_active() {
    check("off", None)
}
#[test]
fn spell_main_and_reserve() {
    check("main", None);
    check("reserve", None)
}
fn sample() -> (GameSession, Vec<ReplayLineV1>) {
    (
        equipment_session(),
        include_str!("dual.jsonl")
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect(),
    )
}
#[test]
fn zero_turn() {
    let (mut g, lines) = sample();
    assert_eq!(
        run_replay_to_turn(&mut g, 0, &lines)
            .unwrap()
            .submitted_commands,
        0
    );
    assert_eq!(run_replay_all(&mut g, &[]).unwrap().submitted_commands, 0);
    let mut direct = g.clone();
    assert!(direct.submit(lines[0].command).accepted);
    let r = run_replay_all(&mut g, &lines[..1]).unwrap();
    assert!(direct.to_save_data() == g.to_save_data());
    assert_eq!(r.submitted_commands, 1);
    assert_eq!(r.accepted_turns, 0);
    assert_eq!(r.final_hash.0, "7d34a5da460348e8");
    assert_eq!(g.world().inventory.secondary, Some(EntityId(228)));
}
#[test]
fn exact_end() {
    let (g, lines) = sample();
    let mut by_turn = g.clone();
    let r = run_replay_to_turn(&mut by_turn, 2, &lines).unwrap();
    assert_eq!(r.submitted_commands, 4);
    assert_eq!(r.final_hash.0, "8c9aa8af8283ff25");
    assert!(!by_turn.world().inventory.dual);
    for n in [3, 5] {
        let mut direct = g.clone();
        for l in &lines[..n] {
            assert!(direct.submit(l.command).accepted);
        }
        let mut replay = g.clone();
        let r = run_replay_all(&mut replay, &lines[..n]).unwrap();
        assert_eq!(r.submitted_commands, n as u64);
        assert_eq!(r.final_hash, lines[n - 1].snapshot_hash_after);
        assert!(direct.to_save_data() == replay.to_save_data());
        assert_eq!(replay.world().inventory.quiver, Some(EntityId(230)));
        if n == 5 {
            assert!(replay.world().inventory.dual);
            assert_eq!(r.final_hash.0, "003bd1a810e57d74");
        }
    }
}
#[test]
fn tail_mutation() {
    let (mut g, mut lines) = sample();
    let initial = g.to_save_data();
    lines[4].snapshot_hash_after.0 = "0000000000000000".into();
    assert_eq!(
        run_replay_all(&mut g, &lines).unwrap_err(),
        HeadlessRunError::ReplayMismatch {
            line: 5,
            field: ReplayMismatchField::SnapshotHashAfter,
            submitted_commands: 5
        }
    );
    assert!(g.to_save_data() == initial)
}
