use super::*;
use crate::world::GameWorld;
use aihack_core::{
    action::Interaction as H,
    domain::{
        item::{BucStatus, ItemKind as I},
        tile::{DoorState, TileKind as T},
    },
};

fn feedback(text: &str) -> GameEvent {
    GameEvent::Message {
        priority: MessagePriority::Info,
        text: text.into(),
    }
}
fn item(w: &GameWorld, id: EntityId, kind: I) -> bool {
    w.inventory.contains(id)
        && w.entities.item_data(id).is_some_and(|d| d.kind == kind)
        && w.entities
            .get(id)
            .is_some_and(|e| e.item_unpaid() != Some(true))
}
fn attempt(
    w: &mut GameWorld,
    rng: &mut GameRng,
    tool: EntityId,
    force: bool,
) -> Result<bool, String> {
    if !item(w, tool, if force { I::PickAxe } else { I::LockPick }) {
        return Err("Select a paid tool.".into());
    }
    let failed = w.entities.get(tool).and_then(|e| e.item_buc()) == Some(BucStatus::Cursed)
        || rng.next_u64().is_multiple_of(4);
    if failed {
        items::consume_one_from_inventory(w, tool)?;
    }
    Ok(!failed)
}
impl GameSession {
    pub(super) fn interact(&mut self, action: H) -> TurnOutcome {
        if self.world.campaign.is_none() {
            return self.reject("Campaign required".into());
        }
        let o = self.observation();
        let is_seen = |dir: Direction| {
            o.visible_tiles
                .iter()
                .find(|t| t.visible && t.pos == o.player_pos.offset(dir.delta()))
                .map(|t| t.tile)
        };
        let note = match action {
            H::Special(s) => return self.special(s, &o),
            H::KickItem { item, .. } => self.description(item, false),
            H::ForceDoor { tool, .. } | H::Untrap { tool, .. } | H::Chest { tool, .. } => {
                self.description(tool, true)
            }
            H::Rub { lamp, .. } => self.description(lamp, true),
        };
        let state = &mut self.inner;
        let w = &mut state.world;
        let rng = &mut state.rng;
        let result = (|| -> Result<Vec<GameEvent>, String> {
            let mut events = Vec::new();
            match action {
                H::Special(_) => unreachable!("handled before borrowing state"),
                H::KickItem { item, direction } => {
                    use aihack_core::domain::entity::EntityLocation;
                    let pos = o.player_pos.offset(direction.delta());
                    let level = w.current_level();
                    if !o.visible_entities.iter().any(|e| {
                        e.entity == item
                            && e.pos == pos
                            && e.alive
                            && !e.unpaid
                            && matches!(
                                e.kind,
                                aihack_ai_contract::EntityKind::Item(I::Rock | I::FoodRation)
                            )
                    }) || w.entities.alive_actor_at(level, pos).is_some()
                    {
                        return Err("No loose item to kick.".into());
                    }
                    let to = pos.offset(direction.delta());
                    if w.current_map()
                        .tile(to)
                        .is_ok_and(|t| t.is_movement_passable())
                        && w.entities.alive_actor_at(level, to).is_none()
                    {
                        if !w
                            .state_mut()
                            .entities
                            .set_item_location(item, EntityLocation::OnMap { level, pos: to })
                        {
                            return Err("Item moved.".into());
                        }
                        events.push(feedback("You kick the stack away."));
                    } else {
                        let player = w.player_id();
                        let stats = w
                            .state_mut()
                            .entities
                            .actor_stats_mut(player)
                            .ok_or("Missing player.")?;
                        let loss = i16::from(stats.hp > 1);
                        stats.hp -= loss;
                        events.push(GameEvent::Message {
                            priority: MessagePriority::Danger,
                            text: format!("The stack will not move. Recoil costs {loss} HP."),
                        });
                    }
                }
                H::Rub { lamp, target } => {
                    let Some(i) = o.inventory.iter().find(|i| i.item == target) else {
                        return Err("Choose a carried item.".into());
                    };
                    if lamp == target
                        || i.unpaid
                        || !item(w, lamp, I::OilLamp)
                        || (i.identified && i.buc_known && i.enchant_known)
                    {
                        return Err("Choose a paid lamp and an unappraised item.".into());
                    }
                    let charges = w
                        .entities
                        .get(lamp)
                        .filter(|e| e.item_tool_active() != Some(true))
                        .and_then(|e| e.item()?.4)
                        .filter(|&q| q > 0)
                        .ok_or("An unlit lamp with fuel is required.")?;
                    w.state_mut()
                        .entities
                        .set_item_charges(lamp, Some(charges - 1));
                    events.push(feedback("You rub the lamp. Its glow reveals the item."));
                    events.extend(items::identify_inventory_target(w, target));
                }
                H::ForceDoor { tool, direction } => {
                    if is_seen(direction) != Some(T::Door(DoorState::Locked)) {
                        return Err("Choose a visible locked door.".into());
                    }
                    let pos = o.player_pos.offset(direction.delta());
                    if attempt(w, rng, tool, true)? {
                        w.current_map_mut()
                            .set_tile(pos, T::Door(DoorState::Open))
                            .map_err(|e| e.to_string())?;
                        events.push(GameEvent::DoorChanged {
                            pos,
                            from: DoorState::Locked,
                            to: DoorState::Open,
                        });
                        events.push(feedback(tools::FORCE));
                    } else {
                        events.push(feedback("The pick-axe breaks. The door stays locked."));
                    }
                }
                H::Untrap { tool, direction } => {
                    let Some(T::Trap(kind)) = is_seen(direction) else {
                        return Err("Choose a visible trap.".into());
                    };
                    if w.current_level().branch == BranchId::Sokoban {
                        return Err("Protected trap.".into());
                    }
                    let pos = o.player_pos.offset(direction.delta());
                    if attempt(w, rng, tool, false)? {
                        w.current_map_mut()
                            .set_tile(pos, T::Disarmed(kind))
                            .map_err(|e| e.to_string())?;
                        events.push(feedback("You disarm the trap."));
                    } else {
                        let player = w.player_id();
                        if let Some(stats) = w.state_mut().entities.actor_stats_mut(player) {
                            stats.hp = stats.hp.saturating_sub(2);
                        }
                        events.push(GameEvent::Message {
                            priority: MessagePriority::Danger,
                            text: "The lock pick breaks. You take 2 damage.".into(),
                        });
                        events.extend(death::collect_death_events_if_hp_depleted(
                            w,
                            player,
                            DeathCause::Trap { trap: kind },
                        )?);
                    }
                }
                H::Chest { tool, chest, force } => {
                    let accessible = o.inventory.iter().any(|i| i.item == chest && !i.unpaid)
                        || crate::adapter::floor_items(&o).any(|e| e.entity == chest && !e.unpaid);
                    if !accessible
                        || !w
                            .entities
                            .item_data(chest)
                            .is_some_and(|d| d.kind == I::Chest)
                    {
                        return Err("Choose a paid chest here.".into());
                    }
                    let e = w.entities.get(chest).ok_or("Missing chest.")?;
                    let locked = e.item_container_locked() == Some(true);
                    let trapped = e.item_container_trapped() == Some(true);
                    if force && !locked {
                        return Err("Chest is not locked.".into());
                    }
                    if !item(w, tool, if force { I::PickAxe } else { I::LockPick }) {
                        return Err("Choose a paid tool.".into());
                    }
                    if !force && !trapped {
                        return Ok(vec![feedback("You find no trap on the chest.")]);
                    }
                    let success = attempt(w, rng, tool, force)?;
                    if success {
                        if force {
                            w.state_mut()
                                .entities
                                .set_item_container_locked(chest, false);
                            events.push(feedback("The chest lock gives way."));
                        } else {
                            w.state_mut()
                                .entities
                                .set_item_container_trapped(chest, false);
                            events.push(feedback("You disarm the chest."));
                        }
                    } else {
                        events.push(feedback("Your tool breaks."));
                    }
                    if trapped && ((force && success) || (!force && !success)) {
                        events.extend(containers::spring_chest(w, rng, chest)?);
                    }
                }
            }
            Ok(events)
        })();
        match result {
            Ok(events) => {
                self.inner.state =
                    death::state_after_deaths_at(&self.world, self.turn.saturating_add(1));
                self.accept_item_result(events, note, None)
            }
            Err(reason) => self.reject(reason),
        }
    }
}
