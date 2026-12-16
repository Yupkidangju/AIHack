use aihack_content::ContentRegistry;
use aihack_core::{
    domain::{
        entity::EntityLocation,
        item::{BucStatus, ItemData, ItemKind, MAX_ITEM_STACK},
        tile::TileKind,
    },
    event::{GameEvent, MessagePriority},
    ids::EntityId,
};

use crate::{appearance, systems::items, world::GameWorld};

/// 일반 상점의 키와 생성 순서를 유지하는 사전 전용 주문 목록. 환각은 조합 전용이다.
pub(crate) const ORDERS: [ItemKind; 22] = [
    ItemKind::ScrollLevelTeleport,
    ItemKind::PotionBlindness,
    ItemKind::PotionConfusion,
    ItemKind::PotionLevitation,
    ItemKind::RingColdResistance,
    ItemKind::RingShockResistance,
    ItemKind::RingSleepResistance,
    ItemKind::RingInvisibility,
    ItemKind::RingLevitation,
    ItemKind::RingConflict,
    ItemKind::RingTeleportControl,
    ItemKind::RingSeeInvisible,
    ItemKind::AmuletMagicalBreathing,
    ItemKind::AmuletPoisonResistance,
    ItemKind::AmuletUnchanging,
    ItemKind::TwoHandedSword,
    ItemKind::WarHammer,
    ItemKind::ArmorShieldReflection,
    ItemKind::ArmorCloakMagicResistance,
    ItemKind::PotionGainLevel,
    ItemKind::PotionPolymorph,
    ItemKind::ScrollMagicMapping,
];

pub const SHOP_CATALOG: [ItemKind; 11] = [
    ItemKind::FoodRation,
    ItemKind::PotionHealing,
    ItemKind::PotionCure,
    ItemKind::ScrollEnchantWeapon,
    ItemKind::ScrollEnchantArmor,
    ItemKind::ScrollRemoveCurse,
    ItemKind::RingProtection,
    ItemKind::RingPoisonResistance,
    ItemKind::RingFireResistance,
    ItemKind::RuneBow,
    ItemKind::RuneArrow,
];

pub fn is_on_shop(world: &GameWorld) -> bool {
    world.campaign.is_some()
        && world.current_map().tile(world.player_pos()).ok() == Some(TileKind::Shop)
        && !crate::systems::npc::has_hostile_shopkeeper_on_level(world)
}

pub fn buy_price(kind: ItemKind, registry: &ContentRegistry) -> Result<u32, String> {
    if kind != ItemKind::Saddle && !SHOP_CATALOG.contains(&kind) && !ORDERS.contains(&kind) {
        return Err("item is not sold in this shop".to_string());
    }
    let data = crate::domain::item::try_item_data_from_registry(kind, registry)
        .map_err(|error| error.to_string())?;
    Ok(data.base_price.max(10))
}

pub fn buy_price_for_world(world: &GameWorld, kind: ItemKind) -> Result<u32, String> {
    let base = buy_price(kind, world.content_registry())?;
    Ok(world
        .campaign
        .map(|c| c.attributes.cha_buy_price(base))
        .unwrap_or(base))
}

pub fn sell_price(data: &ItemData) -> u32 {
    (data.base_price / 2).max(1)
}

pub fn sell_price_for_world(world: &GameWorld, data: &ItemData) -> u32 {
    world
        .campaign
        .map(|c| c.attributes.cha_sell_price(data.base_price))
        .unwrap_or_else(|| sell_price(data))
}

// 미확인 속성은 구매 시도를 막지 않는다. 실제 병합은 buy에서만 판정한다.
pub fn can_attempt_buy(inventory: &[aihack_ai_contract::ItemObservation], kind: ItemKind) -> bool {
    inventory.len() < aihack_core::domain::inventory::MAX_INVENTORY_SLOTS
        || (kind.is_stackable()
            && inventory.iter().any(|entry| {
                entry.kind == kind
                    && !entry.unpaid
                    && entry.artifact_id.is_none()
                    && entry.quantity < MAX_ITEM_STACK
                    && entry.erosion == 0
                    && (!entry.buc_known || entry.buc == BucStatus::Uncursed)
                    && (!entry.enchant_known || entry.enchantment == 0)
            }))
}

fn find_buy_stack(
    world: &GameWorld,
    kind: ItemKind,
) -> Option<(
    EntityId,
    aihack_core::domain::inventory::InventoryLetter,
    u16,
)> {
    if world.campaign.is_none() || !kind.is_stackable() {
        return None;
    }
    world.inventory.entries.iter().find_map(|entry| {
        let entity = world.entities.get(entry.item)?;
        let (existing_kind, _, _, _, _) = entity.item()?;
        let qty = entity.item_quantity().unwrap_or(1);
        if existing_kind == kind
            && entity.item_unpaid() != Some(true)
            && entity.item_buc().unwrap_or(BucStatus::Uncursed) == BucStatus::Uncursed
            && entity.item_enchantment().unwrap_or(0) == 0
            && entity.item_erosion() == Some(0)
            && entity.item_artifact_id().is_none()
            && qty < MAX_ITEM_STACK
        {
            Some((entry.item, entry.letter, qty + 1))
        } else {
            None
        }
    })
}

fn shop_item_log_name(seed: u64, world: &GameWorld, kind: ItemKind) -> String {
    appearance::display_name_for_kind(seed, world, kind)
}

pub fn buy(seed: u64, world: &mut GameWorld, kind: ItemKind) -> Result<Vec<GameEvent>, String> {
    if !is_on_shop(world) {
        return Err("must be standing in a shop to buy".to_string());
    }
    let price = buy_price_for_world(world, kind)?;
    if world.gold < price {
        return Err("not enough gold".to_string());
    }
    let data = crate::domain::item::try_item_data_from_registry(kind, world.content_registry())
        .map_err(|error| error.to_string())?;
    let log_name = shop_item_log_name(seed, world, kind);
    if let Some((item_id, letter, next_qty)) = find_buy_stack(world, kind) {
        let player_id = world.player_id;
        let entities = &mut world.state_mut().entities;
        entities.set_item_quantity(item_id, next_qty);
        world.state_mut().gold -= price;
        return Ok(vec![
            GameEvent::ItemPickedUp {
                entity: player_id,
                item: item_id,
                letter,
            },
            GameEvent::Message {
                priority: MessagePriority::Info,
                text: format!("Bought {log_name} for {price} gold."),
            },
        ]);
    }
    if !world.inventory.has_free_slot() {
        return Err("inventory letter capacity exceeded".to_string());
    }
    let player_id = world.player_id;
    let item_id = world
        .state_mut()
        .entities
        .spawn_item_with_data(kind, data, EntityLocation::Inventory { owner: player_id })
        .map_err(|error| error.to_string())?;
    let letter = world
        .state_mut()
        .inventory
        .add_existing_with_next_letter(item_id)
        .ok_or_else(|| "inventory letter capacity exceeded".to_string())?;
    world.state_mut().entities.set_item_letter(item_id, letter);
    world.state_mut().entities.set_item_buc_known(item_id, true);
    world
        .state_mut()
        .entities
        .set_item_enchant_known(item_id, true);
    world.state_mut().gold -= price;
    Ok(vec![
        GameEvent::ItemPickedUp {
            entity: player_id,
            item: item_id,
            letter,
        },
        GameEvent::Message {
            priority: MessagePriority::Info,
            text: format!("Bought {log_name} for {price} gold."),
        },
    ])
}

pub fn sell(seed: u64, world: &mut GameWorld, item: EntityId) -> Result<Vec<GameEvent>, String> {
    if !is_on_shop(world) {
        return Err("must be standing in a shop to sell".to_string());
    }
    if !world.inventory.contains(item) {
        return Err("item is not in player inventory".to_string());
    }
    let data = *world
        .entities
        .item_data(item)
        .ok_or_else(|| "entity is not an item".to_string())?;
    if data.kind == ItemKind::AmuletAscension {
        return Err("cannot sell the Amulet of Ascension".to_string());
    }
    if world.entities.get(item).and_then(|e| e.item_unpaid()) == Some(true) {
        return Err("cannot sell unpaid shop merchandise".to_string());
    }
    if let Some((non_empty, active, buc)) = world.entities.get(item).map(|entity| {
        (
            !entity.item_contained_items().unwrap_or_default().is_empty(),
            entity.item_tool_active() == Some(true),
            entity.item_buc(),
        )
    }) {
        if non_empty {
            return Err("cannot sell a non-empty container".to_string());
        }
        if data.kind == ItemKind::Blindfold && active {
            if buc == Some(BucStatus::Cursed) {
                return Err("The blindfold is cursed and stuck to your face!".to_string());
            }
            world.state_mut().entities.set_item_tool_active(item, false);
        }
        if data.kind == ItemKind::OilLamp && active {
            world.state_mut().entities.set_item_tool_active(item, false);
        }
    }
    items::check_detachable(world, item)?;
    let price = sell_price_for_world(world, &data);
    let log_name = shop_item_log_name(seed, world, data.kind);
    items::consume_one_from_inventory(world, item)?;
    world.state_mut().gold = world.gold.saturating_add(price);
    Ok(vec![GameEvent::Message {
        priority: MessagePriority::Info,
        text: format!("Sold {log_name} for {price} gold."),
    }])
}
