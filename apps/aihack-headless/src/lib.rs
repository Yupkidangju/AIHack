use serde::Serialize;
use thiserror::Error;

use aihack_ai_contract::{
    CommandIntent, Direction, DoorState, EntityKind, Faction, ItemKind, Observation, Pos, RunState,
    SnapshotHash, SpellKind, TileKind,
};
use aihack_runtime::{save::ReplayLineV1, GameClient};

/// Headless runner가 한 accepted turn을 만들기 위해 시도할 command 후보를 제공한다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum HeadlessPolicy {
    WaitV1,
    SurvivalV1,
    ReplayFile,
}

/// Headless 실행의 재현 가능한 결과 요약이다.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HeadlessRunReport {
    pub seed: u64,
    pub policy: HeadlessPolicy,
    pub requested_turns: u64,
    pub accepted_turns: u64,
    pub submitted_commands: u64,
    pub final_state: RunState,
    pub final_hash: SnapshotHash,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReplayMismatchField {
    TurnBefore,
    Accepted,
    TurnAdvanced,
    Events,
    OutcomeSnapshotHash,
    NextState,
    SnapshotHashAfter,
}

#[derive(Debug, Clone, PartialEq, Eq, Error, Serialize)]
pub enum HeadlessRunError {
    #[error("campaign ascended at turn {turn} before requested target")]
    VictoryBeforeTarget { turn: u64, submitted_commands: u64 },
    #[error("target turn {target} is before loaded turn {turn}")]
    TargetBeforeCurrent { turn: u64, target: u64 },
    #[error("no accepted action at turn {turn} after {attempts} attempts")]
    NoAcceptedAction {
        turn: u64,
        attempts: u8,
        submitted_commands: u64,
    },
    #[error("game ended at turn {turn}")]
    GameOver { turn: u64, submitted_commands: u64 },
    #[error("replay ended before target turn {turn}")]
    ReplayExhausted { turn: u64, submitted_commands: u64 },
    #[error("replay integrity mismatch at line {line}: {field:?}")]
    ReplayMismatch {
        line: usize,
        field: ReplayMismatchField,
        submitted_commands: u64,
    },
}

impl HeadlessRunError {
    pub const fn submitted_commands(&self) -> u64 {
        match self {
            Self::TargetBeforeCurrent { .. } => 0,
            Self::NoAcceptedAction {
                submitted_commands, ..
            }
            | Self::VictoryBeforeTarget {
                submitted_commands, ..
            }
            | Self::GameOver {
                submitted_commands, ..
            }
            | Self::ReplayExhausted {
                submitted_commands, ..
            }
            | Self::ReplayMismatch {
                submitted_commands, ..
            } => *submitted_commands,
        }
    }
}

/// Replay line의 command를 순서대로 적용해 absolute target turn까지 재생한다.
pub fn run_replay_to_turn<C: GameClient + Clone>(
    session: &mut C,
    target_turn: u64,
    replay: &[ReplayLineV1],
) -> Result<HeadlessRunReport, HeadlessRunError> {
    replay_checked(session, Some(target_turn), replay)
}

/// 마지막 무턴 명령까지 확인한다. requested_turns는 검증을 끝낸 절대 턴이다.
pub fn run_replay_all<C: GameClient + Clone>(
    session: &mut C,
    replay: &[ReplayLineV1],
) -> Result<HeadlessRunReport, HeadlessRunError> {
    replay_checked(session, None, replay)
}

fn replay_checked<C: GameClient + Clone>(
    session: &mut C,
    target: Option<u64>,
    replay: &[ReplayLineV1],
) -> Result<HeadlessRunReport, HeadlessRunError> {
    let start_turn = session.revision().turn;
    if let Some(target_turn) = target.filter(|&t| t < start_turn) {
        return Err(HeadlessRunError::TargetBeforeCurrent {
            turn: start_turn,
            target: target_turn,
        });
    }
    let mut working = session.clone();
    let mut submitted_commands = 0;
    let needs_more =
        |turn: u64, consumed: usize| target.map_or(consumed < replay.len(), |goal| turn < goal);
    if needs_more(start_turn, 0) && matches!(working.run_state(), RunState::Victory { .. }) {
        return Err(HeadlessRunError::VictoryBeforeTarget {
            turn: start_turn,
            submitted_commands,
        });
    }
    for (line_index, line) in replay.iter().enumerate() {
        if !needs_more(working.revision().turn, line_index) {
            break;
        }
        let line_number = line_index + 1;
        if line.turn_before != working.revision().turn {
            return Err(replay_mismatch(
                line_number,
                ReplayMismatchField::TurnBefore,
                submitted_commands,
            ));
        }
        submitted_commands += 1;
        let actual = working.submit(line.command);
        for (matches, field) in [
            (
                actual.accepted == line.outcome.accepted,
                ReplayMismatchField::Accepted,
            ),
            (
                actual.turn_advanced == line.outcome.turn_advanced,
                ReplayMismatchField::TurnAdvanced,
            ),
            (
                actual.events == line.outcome.events,
                ReplayMismatchField::Events,
            ),
            (
                actual.snapshot_hash == line.outcome.snapshot_hash,
                ReplayMismatchField::OutcomeSnapshotHash,
            ),
            (
                actual.next_state == line.outcome.next_state,
                ReplayMismatchField::NextState,
            ),
            (
                actual.snapshot_hash == line.snapshot_hash_after,
                ReplayMismatchField::SnapshotHashAfter,
            ),
        ] {
            if !matches {
                return Err(replay_mismatch(line_number, field, submitted_commands));
            }
        }
        if needs_more(working.revision().turn, line_number)
            && matches!(working.run_state(), RunState::Victory { .. })
        {
            return Err(HeadlessRunError::VictoryBeforeTarget {
                turn: working.revision().turn,
                submitted_commands,
            });
        }
        if matches!(working.run_state(), RunState::GameOver { .. }) {
            return Err(HeadlessRunError::GameOver {
                turn: working.revision().turn,
                submitted_commands,
            });
        }
    }
    if needs_more(working.revision().turn, replay.len()) {
        return Err(HeadlessRunError::ReplayExhausted {
            turn: working.revision().turn,
            submitted_commands,
        });
    }
    let observation = working.observation();
    let revision = working.revision();
    let report = HeadlessRunReport {
        seed: observation.seed,
        policy: HeadlessPolicy::ReplayFile,
        requested_turns: target.unwrap_or(revision.turn),
        accepted_turns: revision.turn - start_turn,
        submitted_commands,
        final_state: working.run_state(),
        final_hash: revision.snapshot_hash,
    };
    *session = working;
    Ok(report)
}

fn replay_mismatch(
    line: usize,
    field: ReplayMismatchField,
    submitted_commands: u64,
) -> HeadlessRunError {
    HeadlessRunError::ReplayMismatch {
        line,
        field,
        submitted_commands,
    }
}

/// 목표 absolute turn까지 진행하며, 한 turn에서 최대 16개 후보만 시도한다.
pub fn run_to_turn<C: GameClient + ?Sized>(
    session: &mut C,
    target_turn: u64,
    policy: HeadlessPolicy,
) -> Result<HeadlessRunReport, HeadlessRunError> {
    run_to_turn_with_trace(session, target_turn, policy).map(|(report, _)| report)
}

/// Replay output을 원하는 adapter를 위해 제출 순서를 함께 반환한다.
pub fn run_to_turn_with_trace<C: GameClient + ?Sized>(
    session: &mut C,
    target_turn: u64,
    policy: HeadlessPolicy,
) -> Result<(HeadlessRunReport, Vec<ReplayLineV1>), HeadlessRunError> {
    let start_turn = session.revision().turn;
    if target_turn < start_turn {
        return Err(HeadlessRunError::TargetBeforeCurrent {
            turn: start_turn,
            target: target_turn,
        });
    }
    let mut submitted_commands = 0;
    let mut trace = Vec::new();

    while session.revision().turn < target_turn {
        if matches!(session.run_state(), RunState::Victory { .. }) {
            return Err(HeadlessRunError::VictoryBeforeTarget {
                turn: session.revision().turn,
                submitted_commands,
            });
        }
        let turn_before = session.revision().turn;
        let mut candidates = policy.candidates(session);
        if policy != HeadlessPolicy::ReplayFile
            && !candidates.contains(&CommandIntent::Wait)
            && session
                .observation()
                .legal_actions
                .contains(&CommandIntent::Wait)
        {
            candidates.truncate(15);
            candidates.push(CommandIntent::Wait);
        }
        let mut advanced = false;
        let mut attempts = 0;

        for command in candidates.into_iter().take(16) {
            attempts += 1;
            submitted_commands += 1;
            let outcome = session.submit(command);
            let accepted = outcome.accepted;
            trace.push(ReplayLineV1 {
                turn_before,
                command,
                snapshot_hash_after: outcome.snapshot_hash.clone(),
                outcome,
            });
            if matches!(session.run_state(), RunState::GameOver { .. }) {
                return Err(HeadlessRunError::GameOver {
                    turn: session.revision().turn,
                    submitted_commands,
                });
            }
            if accepted && session.revision().turn > turn_before {
                advanced = true;
                break;
            }
        }

        if !advanced {
            return Err(HeadlessRunError::NoAcceptedAction {
                turn: turn_before,
                attempts,
                submitted_commands,
            });
        }
    }

    let observation = session.observation();
    let revision = session.revision();
    let report = HeadlessRunReport {
        seed: observation.seed,
        policy,
        requested_turns: target_turn,
        accepted_turns: revision.turn - start_turn,
        submitted_commands,
        final_state: session.run_state(),
        final_hash: revision.snapshot_hash,
    };
    Ok((report, trace))
}

impl HeadlessPolicy {
    pub const fn id(self) -> &'static str {
        match self {
            Self::WaitV1 => "wait-v1",
            Self::SurvivalV1 => "survival-v1",
            Self::ReplayFile => "replay-file",
        }
    }

    pub const fn wait_v1() -> Self {
        Self::WaitV1
    }

    pub const fn survival_v1() -> Self {
        Self::SurvivalV1
    }

    pub fn candidates<C: GameClient + ?Sized>(self, session: &C) -> Vec<CommandIntent> {
        match self {
            Self::WaitV1 => vec![CommandIntent::Wait],
            Self::SurvivalV1 => survival_candidates(session),
            Self::ReplayFile => Vec::new(),
        }
    }
}

fn survival_candidates<C: GameClient + ?Sized>(session: &C) -> Vec<CommandIntent> {
    let observation = session.observation();
    survival_candidates_for_observation(&observation)
}

fn survival_candidates_for_observation(observation: &Observation) -> Vec<CommandIntent> {
    let kind_known = |item: &aihack_ai_contract::observation::ItemObservation| {
        observation.campaign.is_none() || item.identified || item.appearance.is_none()
    };

    if observation.campaign.is_some()
        && (observation.player.poison_turns > 0
            || observation.player.blind_turns > 0
            || observation.player.confused_turns > 0
            || observation.player.stunned_turns > 0
            || observation.player.hallucinating)
    {
        if let Some(horn) = observation.inventory.iter().find(|item| {
            item.kind == ItemKind::UnicornHorn
                && !(item.buc_known && item.buc == aihack_ai_contract::BucStatus::Cursed)
        }) {
            let command = CommandIntent::Apply {
                item: horn.item,
                direction: None,
            };
            if observation.legal_actions.contains(&command) {
                return vec![command];
            }
        }
        let cure_spell = CommandIntent::Cast {
            spell: SpellKind::CureSickness,
            direction: None,
        };
        if observation.legal_actions.contains(&cure_spell) {
            return vec![cure_spell];
        }
    }

    if observation.campaign.is_some()
        && !observation
            .inventory
            .iter()
            .any(|item| item.equipped_slot == Some(aihack_ai_contract::EquipmentSlot::Amulet))
    {
        if let Some(amulet) = observation.inventory.iter().find(|item| {
            kind_known(item)
                && matches!(
                    item.kind,
                    ItemKind::AmuletLifeSaving | ItemKind::AmuletReflection
                )
                && !(item.buc_known && item.buc == aihack_ai_contract::BucStatus::Cursed)
        }) {
            let command = CommandIntent::PutOn { item: amulet.item };
            if observation.legal_actions.contains(&command) {
                return vec![command];
            }
        }
    }

    if observation.player.poison_turns > 0 {
        if let Some(item) = observation
            .inventory
            .iter()
            .find(|item| kind_known(item) && item.kind == ItemKind::PotionCure)
            .map(|item| item.item)
        {
            let command = CommandIntent::Quaff { item };
            if observation.legal_actions.contains(&command) {
                return vec![command];
            }
        }
    }

    if observation.player.hp.saturating_mul(2) <= observation.player.max_hp {
        for spell in [SpellKind::ExtraHealing, SpellKind::Heal] {
            let heal_spell = CommandIntent::Cast {
                spell,
                direction: None,
            };
            if observation.legal_actions.contains(&heal_spell) {
                return vec![heal_spell];
            }
        }
        if let Some(item) = observation
            .inventory
            .iter()
            .find(|item| {
                kind_known(item)
                    && matches!(
                        item.kind,
                        ItemKind::PotionHealing
                            | ItemKind::PotionExtraHealing
                            | ItemKind::PotionCure
                    )
            })
            .map(|item| item.item)
        {
            let command = CommandIntent::Quaff { item };
            if observation.legal_actions.contains(&command) {
                return vec![command];
            }
        }
    }

    if observation.player.hunger <= 150 {
        if let Some(item) = observation
            .inventory
            .iter()
            .filter(|item| {
                matches!(
                    item.kind,
                    ItemKind::FoodRation | ItemKind::CorpseJackal | ItemKind::Corpse
                ) && observation
                    .legal_actions
                    .contains(&CommandIntent::Eat { item: item.item })
            })
            .min_by_key(|item| usize::from(item.kind != ItemKind::FoodRation))
            .map(|item| item.item)
        {
            return vec![CommandIntent::Eat { item }];
        }
    }

    if observation.campaign.is_some()
        && observation.player.current_shop_debt > 0
        && observation.legal_actions.contains(&CommandIntent::Pay)
    {
        return vec![CommandIntent::Pay];
    }

    if let Some(campaign) = &observation.campaign {
        if campaign.has_amulet
            && campaign.on_high_altar.is_some()
            && campaign.on_high_altar == campaign.alignment
        {
            if let Some(offer_amulet) = observation.inventory.iter().find_map(|item| {
                if item.kind == ItemKind::AmuletAscension {
                    let cmd = CommandIntent::Offer { item: item.item };
                    observation.legal_actions.contains(&cmd).then_some(cmd)
                } else {
                    None
                }
            }) {
                return vec![offer_amulet];
            }
        }
        if campaign.has_amulet
            && campaign.on_magic_portal
            && observation
                .legal_actions
                .contains(&CommandIntent::EnterBranch)
        {
            return vec![CommandIntent::EnterBranch];
        }
    }

    for direction in priority_directions() {
        if visible_hostile_in_direction(observation, direction, 5) {
            let command = CommandIntent::Cast {
                spell: SpellKind::ForceBolt,
                direction: Some(direction),
            };
            if observation.legal_actions.contains(&command) {
                return vec![command];
            }
        }
    }

    for direction in priority_directions() {
        let delta = direction.delta();
        let hostile_adjacent = observation.visible_entities.iter().any(|entity| {
            matches!(entity.kind, EntityKind::Monster(_))
                && entity.faction.is_none_or(|f| f == Faction::Hostile)
                && entity.pos.x == observation.player_pos.x + delta.dx
                && entity.pos.y == observation.player_pos.y + delta.dy
        });
        let command = CommandIntent::Move(direction);
        if hostile_adjacent && observation.legal_actions.contains(&command) {
            return vec![command];
        }
    }

    if !observation.inventory.iter().any(|item| {
        matches!(
            item.equipped_slot,
            Some(
                aihack_runtime::domain::item::EquipmentSlot::LeftRing
                    | aihack_runtime::domain::item::EquipmentSlot::RightRing
            )
        )
    }) {
        if let Some(item) = observation.inventory.iter().find(|item| {
            kind_known(item)
                && matches!(
                    item.kind,
                    ItemKind::RingPoisonResistance
                        | ItemKind::RingFireResistance
                        | ItemKind::RingProtection
                )
        }) {
            let command = CommandIntent::PutOn { item: item.item };
            if observation.legal_actions.contains(&command) {
                return vec![command];
            }
        }
    }

    let unpaid_here = observation.campaign.is_some()
        && observation.visible_entities.iter().any(|entity| {
            matches!(entity.kind, EntityKind::Item(_))
                && entity.pos == observation.player_pos
                && entity.unpaid
        });
    if !unpaid_here && observation.legal_actions.contains(&CommandIntent::Pickup) {
        return vec![CommandIntent::Pickup];
    }

    for direction in priority_directions() {
        let target = observation.player_pos.offset(direction.delta());
        if observation
            .visible_tiles
            .iter()
            .any(|tile| tile.pos == target && tile.tile == TileKind::Door(DoorState::Locked))
        {
            let command = CommandIntent::Kick(direction);
            if observation.legal_actions.contains(&command) {
                return vec![command];
            }
        }
    }

    if observation.player.levitation_turns == 0 {
        for direction in priority_directions() {
            let target = observation.player_pos.offset(direction.delta());
            let is_lava = observation
                .visible_tiles
                .iter()
                .any(|tile| tile.pos == target && tile.tile == TileKind::Lava);
            let command = CommandIntent::Move(direction);
            if !is_lava && observation.legal_actions.contains(&command) {
                return vec![command];
            }
        }
    }

    for direction in priority_directions() {
        let command = CommandIntent::Move(direction);
        if observation.legal_actions.contains(&command) {
            return vec![command];
        }
    }

    vec![CommandIntent::Wait]
}

fn visible_hostile_in_direction(
    observation: &Observation,
    direction: Direction,
    max_distance: i16,
) -> bool {
    let delta = direction.delta();
    for step in 1..=max_distance {
        let pos = Pos {
            x: observation.player_pos.x + delta.dx * step,
            y: observation.player_pos.y + delta.dy * step,
        };
        if observation.visible_entities.iter().any(|entity| {
            entity.alive
                && matches!(entity.kind, EntityKind::Monster(_))
                && entity.faction.is_none_or(|f| f == Faction::Hostile)
                && entity.pos == pos
        }) {
            return true;
        }
        let passable = observation.visible_tiles.iter().any(|tile| {
            tile.visible
                && tile.pos == pos
                && !matches!(
                    tile.tile,
                    TileKind::Wall
                        | TileKind::Boulder
                        | TileKind::Door(DoorState::Closed | DoorState::Locked)
                        | TileKind::HiddenDoor
                )
        });
        if !passable {
            return false;
        }
    }
    false
}

const fn priority_directions() -> [Direction; 8] {
    [
        Direction::North,
        Direction::East,
        Direction::South,
        Direction::West,
        Direction::NorthEast,
        Direction::SouthEast,
        Direction::SouthWest,
        Direction::NorthWest,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use aihack_ai_contract::Role;
    use aihack_runtime::GameSession;

    #[test]
    fn dbg_f011_survival_pay_branch_uses_current_shop_debt_not_global_debt() {
        let mut session = GameSession::try_new(42).unwrap();
        assert!(session.submit(CommandIntent::Wait).accepted);
        assert!(
            session
                .submit(CommandIntent::StartCampaign { role: Role::Knight })
                .accepted
        );

        let base = session.observation();

        // Debt exists on another shop floor (global shop_debt > 0), but current floor has 0 debt
        // while Pay is legal (e.g., adjacent to TemplePriest or Oracle): must NOT trigger shop Pay.
        let mut other_floor_debt = base.clone();
        other_floor_debt.player.shop_debt = 80;
        other_floor_debt.player.current_shop_debt = 0;
        if !other_floor_debt.legal_actions.contains(&CommandIntent::Pay) {
            other_floor_debt.legal_actions.push(CommandIntent::Pay);
        }
        assert_ne!(
            survival_candidates_for_observation(&other_floor_debt),
            vec![CommandIntent::Pay]
        );

        // Debt exists on the current shop floor (current_shop_debt > 0) and Pay is legal: must Pay.
        let mut current_floor_debt = base;
        current_floor_debt.player.shop_debt = 160;
        current_floor_debt.player.current_shop_debt = 80;
        if !current_floor_debt
            .legal_actions
            .contains(&CommandIntent::Pay)
        {
            current_floor_debt.legal_actions.push(CommandIntent::Pay);
        }
        assert_eq!(
            survival_candidates_for_observation(&current_floor_debt),
            vec![CommandIntent::Pay]
        );
    }
}
