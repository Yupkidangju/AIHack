use super::*;
use crate::systems::npc;
use aihack_core::{
    action::ItemTask,
    domain::inventory::{Inventory, InventoryLetter},
};

fn notice(text: String) -> GameEvent {
    GameEvent::Message {
        priority: MessagePriority::Info,
        text,
    }
}
impl GameSession {
    pub(super) fn submit_manage(
        &mut self,
        task: ItemTask,
        item: EntityId,
        amount: u16,
    ) -> TurnOutcome {
        use ItemTask::*;
        if self.world.campaign.is_none() {
            return self.reject("Campaign required".into());
        }
        let Some(entity) = self.world.entities.get(item) else {
            return self.reject("Missing item".into());
        };
        let Some(qty) = entity.item_quantity() else {
            return self.reject("Not an item".into());
        };
        if amount == 0 || amount > qty {
            return self.reject("Invalid amount".into());
        }
        let floor = self
            .world
            .entities
            .items_at(self.world.current_level(), self.world.player_pos())
            .contains(&item);
        match task {
            Pickup | EatHere | OfferHere if !floor => return self.reject("Not underfoot".into()),
            Take(_) | Tip(_) | Pickup | EatHere | OfferHere => {}
            _ if !self.world.inventory.contains(item) => return self.reject("Not carried".into()),
            _ => {}
        }
        if matches!(task, EatHere | OfferHere)
            && (amount != 1 || entity.item_unpaid() == Some(true))
        {
            return self.reject("Pick up and pay first".into());
        }
        let partial = (amount < qty).then_some(amount);
        if task == Pickup {
            let part = if partial.is_some() {
                match items::split_stack(&mut self.inner.world, item, amount) {
                    Ok(id) => id,
                    Err(e) => return self.reject(e),
                }
            } else {
                item
            };
            return self.submit_pickup(Some(part));
        }
        let kind = self
            .world
            .entities
            .item_data(item)
            .expect("checked item")
            .kind;
        let seed = self.seed();
        let name = crate::appearance::display_name_for_world_item(seed, &self.world, item, kind);
        let next_turn = self.turn.saturating_add(1);
        let state = &mut self.inner;
        let w = &mut state.world;
        let result = (|| -> Result<Vec<GameEvent>, String> {
            match task {
                Pickup => unreachable!(),
                Drop => {
                    let event = if partial.is_some() {
                        items::check_detachable(w, item)?;
                        let part = items::split_stack(w, item, amount)?;
                        items::place_drop(w, part)?
                    } else {
                        items::drop(w, item)?
                    };
                    Ok(vec![event])
                }
                Put(bag) => containers::put_units(seed, w, &mut state.rng, bag, item, partial),
                Take(bag) | Tip(bag) => containers::take_units(
                    seed,
                    w,
                    &mut state.rng,
                    bag,
                    item,
                    partial,
                    matches!(task, Tip(_)),
                ),
                EatHere => items::eat_from(w, &mut state.rng, item, true),
                OfferHere => altar::offer_from(w, &mut state.rng, item, true),
                Settle => {
                    let level = w.current_level();
                    let e = w.entities.get(item).ok_or("missing item")?;
                    let price = npc::unpaid_item_price(w, item)
                        .checked_mul(u32::from(amount))
                        .ok_or("price overflow")?;
                    if e.item_unpaid() != Some(true)
                        || e.item_unpaid_level() != Some(level)
                        || !npc::has_peaceful_shopkeeper_on_level(w)
                        || price == 0
                        || w.gold < price
                        || npc::shop_debt_on(w, level) < price
                    {
                        return Err("Cannot settle that bill".into());
                    }
                    let paid = if partial.is_some() {
                        split_carried(w, item, amount)?
                    } else {
                        item
                    };
                    let world = w.state_mut();
                    world.entities.set_item_unpaid(paid, false);
                    world.entities.set_item_unpaid_level(paid, None);
                    world.gold -= price;
                    npc::sub_shop_debt(w, level, price);
                    Ok(vec![notice(format!("Paid {price}g for {name} x{amount}."))])
                }
                Split => {
                    if partial.is_none() {
                        return Err("Leave at least one item in the stack".into());
                    }
                    let part = split_carried(w, item, amount)?;
                    let letter = w.inventory.letter_for(part).ok_or("missing letter")?.0;
                    Ok(vec![notice(format!(
                        "Split {name} x{amount} into {letter}."
                    ))])
                }
                Merge => {
                    if partial.is_some() {
                        return Err("Choose the entire stack".into());
                    }
                    let (target, letter, total) =
                        items::merge_target(w, item).ok_or("No compatible stack")?;
                    items::remove_inventory_item(w, item)?;
                    items::merge_stack(&mut w.state_mut().entities, target, item, total);
                    Ok(vec![notice(format!(
                        "Combined {name} into {} x{total}.",
                        letter.0
                    ))])
                }
                Letter(ch) => {
                    let desired = InventoryLetter(ch);
                    let idx =
                        Inventory::index_for_letter(desired).ok_or("Invalid inventory letter")?;
                    let old = w.inventory.letter_for(item).ok_or("Missing letter")?;
                    if partial.is_some() || desired == old {
                        return Err("Choose a different letter".into());
                    }
                    let world = w.state_mut();
                    for row in &mut world.inventory.entries {
                        if row.item == item {
                            row.letter = desired
                        } else if row.letter == desired {
                            row.letter = old
                        } else {
                            continue;
                        }
                        world.entities.set_item_letter(row.item, row.letter);
                    }
                    world.inventory.next_letter_index =
                        world.inventory.next_letter_index.max(idx + 1);
                    Ok(vec![notice(format!(
                        "Moved {name} from {} to {ch}.",
                        old.0
                    ))])
                }
            }
        })();
        match result {
            Err(e) => self.reject(e),
            Ok(events) if matches!(task, Split | Merge | Letter(_)) => {
                self.accept_without_turn(events)
            }
            Ok(events) => {
                state.state = death::state_after_deaths_at(&state.world, next_turn);
                self.accept_turn(events)
            }
        }
    }
}

fn split_carried(w: &mut GameWorld, item: EntityId, amount: u16) -> Result<EntityId, String> {
    items::check_detachable(w, item)?;
    let part = items::split_stack(w, item, amount)?;
    let state = w.state_mut();
    let letter = state
        .inventory
        .add_existing_with_next_letter(part)
        .ok_or("Pack full")?;
    state.entities.set_item_letter(part, letter);
    Ok(part)
}
