use super::{CommandIntent, DipTarget, EntityId, GameEvent, GameSession, TurnOutcome};
use crate::appearance::display_name_for_world_item;

pub(super) struct DipInputs {
    target: String,
    reagent: Option<String>,
}

impl DipInputs {
    pub(super) fn describe(self, affected: u16) -> String {
        let mut text = format!("{} x{affected}", self.target);
        if let Some(reagent) = self.reagent {
            text.push_str(&format!(" + {reagent}"));
        }
        text
    }
}

impl GameSession {
    fn item_label(&self, id: EntityId) -> Option<String> {
        let entity = self.world.entities.get(id)?;
        let kind = entity.item()?.0;
        let name = display_name_for_world_item(self.seed(), &self.world, id, kind);
        let location = self
            .world
            .inventory
            .letter_for(id)
            .map(|l| l.0.to_string())
            .unwrap_or_else(|| "floor".into());
        Some(format!("{location} {name}"))
    }

    pub(super) fn description(&self, id: EntityId, one: bool) -> Option<String> {
        let qty = if one {
            1
        } else {
            self.world.entities.get(id)?.item_quantity()?
        };
        Some(format!("{} x{qty}", self.item_label(id)?))
    }

    // 다음 턴에 재사용된 문자나 몬스터가 옮긴 물건을 결과로 오인하지 않는다.
    pub(super) fn dip_inputs(&self, item: EntityId, target: DipTarget) -> Option<DipInputs> {
        let reagent = match target {
            DipTarget::Tile => None,
            DipTarget::Item(id) => Some(self.description(id, true)?),
        };
        Some(DipInputs {
            target: self.item_label(item)?,
            reagent,
        })
    }

    pub(super) fn accept_item_result(
        &mut self,
        events: Vec<GameEvent>,
        input: Option<String>,
        result: Option<EntityId>,
    ) -> TurnOutcome {
        let note = match (input, result.and_then(|id| self.description(id, true))) {
            (Some(from), Some(to)) => Some(format!("{from} -> {to}")),
            (from, to) => from.or(to),
        };
        // 턴 후처리나 몬스터의 메시지를 검색하지 않는다. accept_turn이 맨 앞에 TurnStarted를 넣는다.
        let message = events
            .iter()
            .position(|e| matches!(e, GameEvent::Message { .. }))
            .map(|i| self.event_log.len() + 1 + i);
        let outcome = self.accept_turn(events);
        if let (Some(index), Some(note)) = (message, note) {
            if self.public_event_indices.contains(&index) {
                self.item_notes.insert(index, note);
            }
        }
        outcome
    }

    fn action_description(&self, intent: CommandIntent) -> Option<String> {
        use CommandIntent::*;
        let bag = &self.world.inventory;
        match intent {
            Gear(aihack_core::action::GearAction::Unwield) => {
                self.description(bag.equipped_melee?, false)
            }
            Gear(aihack_core::action::GearAction::Secondary(item)) => {
                self.description(item.or(bag.secondary)?, false)
            }
            Gear(aihack_core::action::GearAction::Quiver(item)) => {
                self.description(item.or(bag.quiver)?, false)
            }
            TakeOff { slot } => self.description(bag.equipped_in(slot)?, false),
            RemoveRing => self.description(bag.equipped_right_ring.or(bag.equipped_ring)?, false),
            Sell { item }
            | Read { item }
            | Invoke { item }
            | Engrave {
                method: super::EngravingMethod::Item(item),
                ..
            } => self.description(item, true),
            ContainerPut { container, item } => Some(format!(
                "{} / {}",
                self.description(item, false)?,
                self.description(container, false)?
            )),
            _ => None,
        }
    }

    // 트랜잭션 양쪽을 모두 볼 수 있을 때만 작성한다. 병합 후 대상 ID와
    // 투척 후 분리된 ID는 원래 소지품의 종류·수량·문자를 보장하지 않는다.
    pub(super) fn capture_item_notes(&mut self, before: &Self, intent: CommandIntent) {
        use GameEvent::*;
        let offset = before.event_log.len();
        for &i in &self.public_event_indices {
            if i < offset {
                continue;
            }
            let event = &self.event_log[i];
            if let CommandIntent::Manage { item, amount, task } = intent {
                use aihack_core::action::ItemTask::*;
                let affected = match (task, event) {
                    (Pickup | Take(_), ItemPickedUp { letter, .. }) => Some(letter.0.to_string()),
                    (Drop, ItemDropped { .. }) => before
                        .world
                        .inventory
                        .letter_for(item)
                        .map(|l| l.0.to_string()),
                    (OfferHere | EatHere, ItemConsumed { .. }) => Some("floor".into()),
                    (Put(_), Message { .. }) if i == offset + 1 => before
                        .world
                        .inventory
                        .letter_for(item)
                        .map(|l| l.0.to_string()),
                    _ => None,
                };
                if let Some(place) = affected {
                    if let Some(data) = before.world.entities.item_data(item) {
                        let name = display_name_for_world_item(
                            before.seed(),
                            &before.world,
                            item,
                            data.kind,
                        );
                        self.item_notes
                            .insert(i, format!("{place} {name} x{amount}"));
                    }
                    continue;
                }
            }
            if i == offset + 1
                && matches!(event, Message { .. })
                && matches!(self.event_log[offset], TurnStarted { .. })
            {
                if let Some(note) = before.action_description(intent) {
                    self.item_notes.insert(i, note);
                }
                continue;
            }
            let (item, letter, one) = match *event {
                ItemPickedUp { item, letter, .. } => {
                    let source = match intent {
                        CommandIntent::PickupItem { item } => Some(item),
                        CommandIntent::Pickup => before
                            .world
                            .entities
                            .item_at(before.world.current_level(), before.world.player_pos()),
                        CommandIntent::ContainerTake { item, .. } => Some(item),
                        _ => Some(item),
                    };
                    let Some(source) = source else { continue };
                    (source, Some(letter), false)
                }
                ItemThrown { item, .. } => {
                    let source = if let CommandIntent::Throw { item, .. }
                    | CommandIntent::Gear(
                        aihack_core::action::GearAction::Fire { item, .. },
                    ) = intent
                    {
                        item
                    } else {
                        item
                    };
                    (source, before.world.inventory.letter_for(source), true)
                }
                ItemDropped { item, .. }
                | ItemEquipped { item, .. }
                | ItemConsumed { item, .. }
                | WandZapped { item, .. }
                | ScrollRead { item, .. }
                | ItemIdentified { item, .. } => (
                    item,
                    before.world.inventory.letter_for(item),
                    matches!(
                        event,
                        ItemConsumed { .. } | ScrollRead { .. } | WandZapped { .. }
                    ),
                ),
                _ => continue,
            };
            let Some(letter) = letter else { continue };
            // 구매는 새 개체 또는 합산된 결과 ID를 받는다. 일반 줍기는 합산 전 원본을 쓴다.
            let purchase = matches!(
                (intent, event),
                (CommandIntent::Buy { .. }, ItemPickedUp { .. })
            );
            // 헌납 직후의 감정은 한 개가 사라진 뒤의 묶음을 대상으로 한다.
            let source = if purchase || matches!(event, ItemIdentified { .. }) {
                &self.world
            } else {
                &before.world
            };
            let Some(entity) = source.entities.get(item) else {
                continue;
            };
            let Some(data) = source.entities.item_data(item) else {
                continue;
            };
            let name = display_name_for_world_item(before.seed(), source, item, data.kind);
            let qty = if purchase {
                let previous = before
                    .world
                    .entities
                    .get(item)
                    .and_then(|e| e.item_quantity())
                    .unwrap_or(0);
                entity.item_quantity().unwrap_or(1).saturating_sub(previous)
            } else if one {
                1
            } else {
                entity.item_quantity().unwrap_or(1)
            };
            let mut note = format!("{} {name} x{qty}", letter.0);
            if let ItemEquipped { slot, .. } = *event {
                if let Some(old) = before
                    .world
                    .inventory
                    .equipped_in(slot)
                    .filter(|&old| old != item)
                    .and_then(|old| before.description(old, false))
                {
                    note.push_str(&format!(" (replaced {old})"));
                }
                let current =
                    display_name_for_world_item(self.seed(), &self.world, item, data.kind);
                if current != name {
                    note.push_str(&format!(" -> {current}"));
                }
            }
            if matches!(event, ItemPickedUp { .. }) {
                let weight = self.world.carried_weight();
                let delta = i32::from(weight) - i32::from(before.world.carried_weight());
                let limit = self.world.carrying_capacity();
                note.push_str(&format!(" ({delta:+} wt, {weight}/{limit}"));
                if weight > limit {
                    note.push_str(&format!(", {} over", weight - limit));
                }
                note.push(')');
            }
            self.item_notes.insert(i, note);
        }
    }
}
