//! 가방 소유권과 같은 개체 참조를 사용하는 장비 전환.
use crate::{systems::items, world::GameWorld};
use aihack_core::{
    action::GearAction as G,
    domain::item::{BucStatus, EquipmentSlot as S, ItemClass, ItemKind as I},
    event::{GameEvent, MessagePriority},
    ids::EntityId,
};

pub(crate) fn requires_both(kind: I) -> bool {
    matches!(
        kind,
        I::TwoHandedSword | I::RuneBow | I::Quarterstaff | I::BattleAxe
    )
}
pub(crate) fn one_hand(kind: I) -> bool {
    !requires_both(kind) && !matches!(kind, I::Rock | I::RuneArrow)
}
pub(crate) fn two_handed(w: &GameWorld, id: Option<EntityId>) -> bool {
    id.and_then(|item| w.entities.item_data(item))
        .is_some_and(|d| requires_both(d.kind))
}
fn cursed(w: &GameWorld, id: EntityId) -> bool {
    w.entities.get(id).and_then(|e| e.item_buc()) == Some(BucStatus::Cursed)
}
fn available(w: &GameWorld, id: EntityId) -> bool {
    w.inventory.contains(id)
        && w.inventory.slot_of(id).is_none()
        && w.entities
            .get(id)
            .is_some_and(|e| e.item_unpaid() != Some(true) && e.item_artifact_id().is_none())
}
fn message(text: &str) -> GameEvent {
    GameEvent::Message {
        priority: MessagePriority::Info,
        text: text.into(),
    }
}
pub(crate) fn change(w: &mut GameWorld, action: G) -> Result<(GameEvent, bool), String> {
    let inv = &w.inventory;
    let weapon = inv.equipped_melee;
    let secondary = inv.secondary;
    if inv.equipped_shield.is_some()
        && two_handed(w, weapon)
        && matches!(action, G::Secondary(Some(_)) | G::Quiver(Some(_)))
    {
        return Err("Resolve the saved shield conflict first.".into());
    }
    match action {
        G::Secondary(next) => {
            if inv.dual || next == secondary {
                return Err("Secondary slot unavailable.".into());
            }
            if let Some(item) = next {
                if !available(w, item)
                    || inv.quiver == next
                    || !w
                        .entities
                        .item_data(item)
                        .is_some_and(|d| d.class == ItemClass::Weapon)
                {
                    return Err("Choose a free weapon.".into());
                }
            }
            w.state_mut().inventory.secondary = next;
            Ok((
                message(if next.is_some() {
                    "Secondary weapon ready."
                } else {
                    "Secondary slot cleared."
                }),
                false,
            ))
        }
        G::Unwield => {
            if inv.dual {
                return Err("End two-weapon combat first.".into());
            }
            items::take_off(w, S::Melee).map(|e| (e, true))
        }
        G::Swap => {
            let next = secondary.ok_or("Select a secondary weapon.")?;
            if inv.dual
                || !available(w, next)
                || weapon.is_some_and(|id| {
                    cursed(w, id)
                        || w.entities.get(id).is_some_and(|e| {
                            e.item_artifact_id().is_some() || e.item_unpaid() == Some(true)
                        })
                })
                || (inv.equipped_shield.is_some() && two_handed(w, secondary))
            {
                return Err("Cannot swap weapons.".into());
            }
            // 장착 경로에서 저주 지식을 갱신한다. 실패 시 턴 트랜잭션이 두 참조를 함께 버린다.
            w.state_mut().inventory.secondary = None;
            let event = items::wield(w, next)?.ok_or("No change.")?;
            w.state_mut().inventory.secondary = weapon;
            Ok((event, true))
        }
        G::Ring { item, right } => {
            let slot = if right { S::RightRing } else { S::LeftRing };
            let event = items::put_on_at(w, item, Some(slot))?.ok_or("Ring already worn.")?;
            Ok((event, true))
        }
        G::Quiver(next) => {
            if next == inv.quiver {
                return Err("No change.".into());
            }
            if let Some(id) = next {
                if !available(w, id)
                    || secondary == next
                    || !w
                        .entities
                        .item_data(id)
                        .is_some_and(|d| matches!(d.kind, I::Rock | I::RuneArrow))
                {
                    return Err("Choose a free, paid stack.".into());
                }
            }
            w.state_mut().inventory.quiver = next;
            Ok((
                message(if next.is_some() {
                    "Quiver ready."
                } else {
                    "Quiver cleared."
                }),
                false,
            ))
        }
        G::Fire { .. } => Err("Choose a direction.".into()),
        G::Dual => {
            let (Some(main), Some(off)) = (weapon, secondary) else {
                return Err("Two weapons required.".into());
            };
            if !inv.dual
                && (inv.equipped_shield.is_some()
                    || main == off
                    || [main, off].iter().any(|&id| {
                        !w.entities
                            .item_data(id)
                            .is_some_and(|d| d.class == ItemClass::Weapon && one_hand(d.kind))
                            || w.entities.get(id).is_none_or(|e| {
                                e.item_unpaid() == Some(true) || e.item_artifact_id().is_some()
                            })
                    }))
            {
                return Err("Choose two one-handed weapons and remove the shield.".into());
            }
            if cursed(w, off) {
                return Err("The secondary weapon cannot change hands.".into());
            }
            let active = !inv.dual;
            w.state_mut().inventory.dual = active;
            Ok((
                message(if active {
                    "Two-weapon combat on."
                } else {
                    "Two-weapon combat off."
                }),
                false,
            ))
        }
    }
}
pub(crate) fn can_fire(w: &GameWorld, item: EntityId) -> bool {
    let bow = w
        .inventory
        .equipped_melee
        .and_then(|id| w.entities.item_data(id))
        .is_some_and(|d| d.kind == I::RuneBow);
    if bow
        && w.inventory
            .equipped_melee
            .and_then(|id| w.entities.get(id))
            .is_some_and(|e| e.item_unpaid() == Some(true))
    {
        return false;
    }
    w.inventory.quiver == Some(item)
        && available(w, item)
        && w.entities
            .item_data(item)
            .is_some_and(|d| matches!((d.kind, bow), (I::Rock, false) | (I::RuneArrow, true)))
}
