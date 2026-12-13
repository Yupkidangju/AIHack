//! 감사 50. 슬롯마다 실제로 생성된 두 권과 완드를 기존 release 순환 연산과 대조한다.
use super::{branch_loot_slot_index, BRANCH_SPELLBOOKS, BRANCH_WANDS};
use crate::{GameClient, GameSession};
use aihack_core::{action::CommandIntent as C, campaign::Role, run_state::RunState};

fn verify(seed: u64, index: usize, role: Role) {
    let mut game = GameSession::try_new(seed).unwrap();
    assert!(game.submit(C::Wait).accepted);
    assert!(game.submit(C::StartCampaign { role }).accepted);
    assert_eq!(game.run_state(), RunState::Playing);
    assert_eq!(game.observation().campaign.unwrap().role, role);

    // 더 넓은 정수에서 합산한 뒤 기존 usize 폭으로 자르고 마지막에 표 길이를 적용한다.
    let offset = |n: usize| (u128::from(seed) + (index * 5 + n) as u128) as usize;
    let mut loot = std::array::from_fn::<_, 13, _>(|_| Vec::new());
    for entity in game.world().entities().entities() {
        let Some((kind, _, location, _, _)) = entity.item() else {
            continue;
        };
        let Some((level, _)) = location.map_position() else {
            continue;
        };
        let Some(slot) = branch_loot_slot_index(level) else {
            continue;
        };
        if BRANCH_SPELLBOOKS.contains(&kind) || BRANCH_WANDS.contains(&kind) {
            loot[slot].push(kind);
        }
    }
    for (slot, items) in loot.iter().enumerate() {
        let expected = [
            BRANCH_SPELLBOOKS[offset(slot * 2) % BRANCH_SPELLBOOKS.len()],
            BRANCH_SPELLBOOKS[offset(slot * 2 + 1) % BRANCH_SPELLBOOKS.len()],
            BRANCH_WANDS[offset(slot) % BRANCH_WANDS.len()],
        ];
        assert_eq!(items, &expected, "{role:?} seed={seed} slot={slot}");
    }
    let bytes = serde_json::to_vec(&game.to_save_data()).unwrap();
    let mut restored =
        GameSession::from_save_data(serde_json::from_slice(&bytes).unwrap()).unwrap();
    assert_eq!(restored.revision(), game.revision());
    assert_eq!(restored.observation(), game.observation());
    assert!(serde_json::to_vec(&restored.to_save_data()).unwrap() == bytes);
    let initial = game.revision();
    let step = game.submit(C::Wait);
    assert!(step.accepted && step.turn_advanced);
    assert_eq!(step, restored.submit(C::Wait));
    assert_eq!(game.revision(), restored.revision());
    assert_eq!(
        game.to_save_data().rng_state,
        restored.to_save_data().rng_state
    );
    println!(
        "A50|{role:?}|{seed}|{:?}|{:?}|{loot:?}",
        initial.snapshot_hash,
        game.revision().snapshot_hash
    );
}

#[test]
fn branch_seed_boundaries() {
    for (index, role) in Role::ALL.into_iter().enumerate() {
        let last = u64::MAX - 5 * index as u64;
        // 마지막 슬롯의 두 번째 책, 첫 번째 책, 완드, 직업 오프셋 자체가 순환하는 경우.
        let mut seeds = vec![last - 25, last - 24, last - 23, last - 11, last, u64::MAX];
        seeds.dedup();
        seeds.extend([42, 7, 1234, 0]);
        for seed in seeds {
            verify(seed, index, role);
        }
    }
}
