use crate::terrain::{dimensions, TerrainView};
use aihack_ai_contract::*;
use serde::Serialize;
pub fn event_line(event: &GameEvent, player: aihack_ai_contract::EntityId) -> String {
    use aihack_ai_contract::MessagePriority;
    match event {
        GameEvent::TurnStarted { turn } => format!(". turn {turn}"),
        GameEvent::Waited { turn } => format!(". wait (turn {turn})"),
        GameEvent::EntityMoved { entity, to, .. } => {
            let subject = if *entity == player { "You" } else { "Creature" };
            format!("> {subject} moved ({},{})", to.x, to.y)
        }
        GameEvent::LevelChanged { to, .. } => format!("> level {:?}:{}", to.branch, to.depth),
        GameEvent::DoorChanged { to, .. } => format!("> door {to:?}"),
        GameEvent::TileRevealed { pos, tile } => {
            format!("? revealed {tile:?} ({},{})", pos.x, pos.y)
        }
        GameEvent::ItemPickedUp { letter, .. } => format!("+ pickup {}", letter.0),
        GameEvent::ItemDropped { pos, .. } => format!("- drop ({},{})", pos.x, pos.y),
        GameEvent::ItemEquipped { slot, .. } => format!("= equip {slot:?}"),
        GameEvent::ItemConsumed { .. } => "- consumed item".to_string(),
        GameEvent::EntityHealed {
            amount, hp_after, ..
        } => format!("+ healed {amount} (hp {hp_after})"),
        GameEvent::TrapTriggered { damage, .. } => format!("! trap {damage}"),
        GameEvent::ItemThrown { to, .. } => format!("/ threw ({},{})", to.x, to.y),
        GameEvent::WandZapped {
            direction,
            charges_after,
            ..
        } => format!("/ zap {direction:?} ({charges_after})"),
        GameEvent::ScrollRead { .. } => "* read scroll".to_string(),
        GameEvent::ItemIdentified { .. } => "* identified item".to_string(),
        GameEvent::DoorKicked { pos } => format!("! kick ({},{})", pos.x, pos.y),
        GameEvent::PassiveAttackTriggered { .. } => "! passive strike".to_string(),
        GameEvent::PrayerOffered { cooldown_after, .. } => {
            format!("* prayed (cooldown set to {cooldown_after})")
        }
        GameEvent::SpellCast {
            spell, mp_after, ..
        } => format!("* cast {spell:?} (mp {mp_after})"),
        GameEvent::AttackResolved {
            hit: true, damage, ..
        } => format!("! hit for {damage}"),
        GameEvent::AttackResolved { hit: false, .. } => "~ miss".to_string(),
        GameEvent::EntityDied { .. } => "! died".into(),
        GameEvent::CommandRejected { .. } => "Action rejected.".into(),
        GameEvent::Message { priority, text } => match priority {
            MessagePriority::Danger | MessagePriority::Warning => format!("! {text}"),
            MessagePriority::Info | MessagePriority::Low => text.clone(),
        },
    }
}

pub fn floor_items(o: &Observation) -> impl Iterator<Item = &EntityObservation> {
    o.visible_entities
        .iter()
        .filter(|e| e.alive && e.pos == o.player_pos && matches!(e.kind, EntityKind::Item(_)))
}
// 용기를 열거나 집기 전, 같은 칸의 어느 용기인지 공개 순서로만 구분한다.
pub fn floor_entry(index: usize, e: &EntityObservation) -> String {
    let label = floor_label(e);
    if matches!(
        e.kind,
        EntityKind::Item(ItemKind::Sack | ItemKind::BagOfHolding | ItemKind::Chest)
    ) {
        format!("{label} (floor #{})", index + 1)
    } else {
        label
    }
}

pub fn floor_target(o: &Observation, id: EntityId) -> Option<String> {
    floor_items(o)
        .enumerate()
        .find(|(_, e)| e.entity == id)
        .map(|(index, e)| floor_entry(index, e))
}

pub fn floor_label(e: &EntityObservation) -> String {
    let name = e
        .appearance
        .clone()
        .or_else(|| e.name.clone())
        .unwrap_or_else(|| match e.kind {
            EntityKind::Item(k) => crate::item_display_name(k),
            _ => "item".into(),
        });
    let qty = e.facts.as_ref().map_or(1, |f| f.quantity);
    let mut label = format!("{name} x{qty}");
    if let Some(facts) = &e.facts {
        if let Some(bonus) = facts.bonus {
            label.push_str(&format!(" {bonus:+}"));
        }
        if let Some(uses) = facts.uses {
            label.push_str(&format!(" uses {uses}"));
        }
        if facts.erosion > 0 {
            label.push_str(&format!(" erosion {}", facts.erosion));
        }
        if let Some(buc) = facts.buc {
            label.push_str(&format!(" {buc:?}"));
        }
        if let Some(bill) = &facts.bill {
            label.push_str(&format!(
                " unpaid {}g",
                bill.unit_price.saturating_mul(u32::from(qty))
            ));
        }
    }
    label
}

pub fn history_line(o: &Observation, index: usize) -> String {
    let event = &o.last_events[index];
    let base = event_line(event, o.player.entity);
    if let (GameEvent::PrayerOffered { .. }, Some(delta)) = (event, o.prayer_luck.get(&index)) {
        return if *delta == 0 {
            format!("{base} · luck unchanged")
        } else {
            format!("{base} · luck {delta:+}")
        };
    }
    let Some(note) = o.item_notes.get(&index) else {
        return base;
    };
    match event {
        GameEvent::ItemPickedUp { .. } => format!("+ pickup {note}"),
        GameEvent::ItemDropped { pos, .. } => format!("- drop {note} ({},{})", pos.x, pos.y),
        GameEvent::ItemThrown { to, .. } => format!("/ threw ({},{}) · {note}", to.x, to.y),
        GameEvent::Message { text, .. } if text == "/ threw an item" => format!("/ threw {note}"),
        GameEvent::ItemConsumed { .. } => format!("- consumed {note}"),
        GameEvent::ScrollRead { .. } => format!("* read {note}"),
        _ => format!("{base} · {note}"),
    }
}

pub fn item_name(item: &ItemObservation) -> String {
    item.appearance
        .clone()
        .or_else(|| item.name.clone())
        .unwrap_or_else(|| crate::item_display_name(item.kind))
}

#[derive(Serialize)]
pub struct PublicMap {
    pub width: i16,
    pub height: i16,
    pub player: Pos,
    pub tiles: Vec<PublicTile>,
    pub entities: Vec<PublicEntity>,
}
#[derive(Serialize)]
pub struct PublicTile {
    #[serde(flatten)]
    pub cell: TileObservation,
    pub glyph: char,
}
#[derive(Serialize)]
pub struct PublicEntity {
    pub pos: Pos,
    pub glyph: char,
    pub name: String,
    pub color: Option<String>,
    pub hp: Option<i16>,
    pub faction: Option<Faction>,
    pub item: bool,
    pub facts: Option<ItemFacts>,
}
impl PublicMap {
    pub fn project(o: &Observation) -> Self {
        let terrain = TerrainView::from_observation(o);
        let (width, height) = dimensions(o);
        let tiles = o
            .visible_tiles
            .iter()
            .filter_map(|tile| {
                let mut cell = tile.clone();
                cell.tile = cell.tile.observation_equivalent();
                Some(PublicTile {
                    cell,
                    glyph: terrain.glyph(tile.pos)?,
                })
            })
            .collect();
        let entities = o
            .visible_entities
            .iter()
            .filter(|e| e.alive)
            .map(|e| {
                let (item, name, glyph) = match e.kind {
                    EntityKind::Item(k) => (
                        true,
                        e.appearance
                            .clone()
                            .or_else(|| e.name.clone())
                            .unwrap_or_else(|| crate::item_display_name(k)),
                        e.glyph.unwrap_or_else(|| crate::item_glyph(k)),
                    ),
                    EntityKind::Monster(_) if e.hp.is_none() => {
                        (false, "sensed creature".into(), '?')
                    }
                    EntityKind::Monster(k) => (
                        false,
                        e.name
                            .clone()
                            .unwrap_or_else(|| crate::monster_display_name(k)),
                        e.glyph.unwrap_or_else(|| crate::monster_glyph(k)),
                    ),
                    EntityKind::Player => (false, "player".into(), '@'),
                };
                PublicEntity {
                    pos: e.pos,
                    name,
                    glyph,
                    item,
                    color: e.color.clone(),
                    faction: e.faction,
                    hp: e.hp,
                    facts: e.facts.clone(),
                }
            })
            .collect();
        Self {
            width,
            height,
            player: o.player_pos,
            tiles,
            entities,
        }
    }
}

#[derive(Clone, Copy, Serialize)]
#[serde(tag = "kind", content = "action", rename_all = "camelCase")]
pub enum Prompt {
    Direction(DirectionalAction),
    Inventory(InventoryAction),
}
impl Prompt {
    fn from_state(state: RunState) -> Option<Self> {
        match state {
            RunState::AwaitingDirection { action } => Some(Self::Direction(action)),
            RunState::AwaitingInventorySelection { action } => Some(Self::Inventory(action)),
            _ => None,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicView {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt: Option<Prompt>,
    pub state: RunStateSummary,
    pub score: Option<i32>,
    pub level: LevelId,
    pub map: PublicMap,
    pub hud: Hud,
    pub inventory: Vec<PublicItem>,
    pub contents: Vec<Content>,
    pub log: Vec<String>,
    /// 이번 턴 기도 결과의 공개 log 상대 위치. 원시 사건 번호는 노출하지 않는다.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prayer_log_index: Option<usize>,
    pub actions: Vec<PublicAction>,
    pub blocked_moves: std::collections::BTreeMap<String, String>,
    pub overload: Option<String>,
    pub prayer: String,
    pub underfoot: Vec<String>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hud {
    pub conditions: Vec<Condition>,
    pub turn: String,
    pub player: PlayerStats,
    pub campaign: Option<Hero>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerStats {
    pub hp: i16,
    pub max_hp: i16,
    pub ac: i16,
    pub current_level: LevelId,
    pub hunger: i16,
    pub luck: i16,
    pub prayer_cooldown: u16,
    pub paralysis_turns: u8,
    pub poison_turns: u8,
    pub hallucinating: bool,
    pub gold: u32,
    pub fire_resistant: bool,
    pub poison_resistant: bool,
    pub mp: i16,
    pub max_mp: i16,
    pub resistances: u16,
    pub blind_turns: u8,
    pub confused_turns: u8,
    pub stunned_turns: u8,
    pub fast_turns: u8,
    pub levitation_turns: u8,
    pub invisible_turns: u8,
    pub blindfolded: bool,
    pub shop_debt: u32,
    pub current_shop_debt: u32,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hero {
    pub role: aihack_core::campaign::Role,
    pub race: Option<Race>,
    pub alignment: Option<Alignment>,
    pub attributes: Option<Attributes>,
    pub xp: u32,
    pub level: u8,
    pub carried_weight: i16,
    pub carrying_capacity: i16,
    pub skills: Vec<SkillObservation>,
    pub spell_failure_rates: Vec<(SpellKind, u8)>,
    pub has_amulet: bool,
    pub special_level_id: Option<String>,
    pub on_high_altar: Option<Alignment>,
    pub on_magic_portal: bool,
    pub god_anger: i16,
    pub prayer_timeout: u16,
    pub artifact_invoke_cooldown: u16,
}
#[derive(Serialize)]
pub struct Condition {
    pub label: String,
    pub short: String,
}

// 표시 순서는 양 UI에서 같다. 장비에서 비롯한 활성 표시용 1을 1턴으로 오인하지 않는다.
fn conditions(o: &Observation) -> Vec<Condition> {
    use aihack_core::domain::status::HungerState;
    let p = &o.player;
    let mut out = Vec::new();
    if p.paralysis_turns > 0 {
        out.push(Condition {
            label: format!("Paralyzed {} · Wait (.)", p.paralysis_turns),
            short: format!("PAR:{}", p.paralysis_turns),
        });
    }
    let mut push = |label: &str, short: &str, turns: u8| {
        out.push(if turns > 0 {
            Condition {
                label: format!("{label} {turns}"),
                short: format!("{short}:{turns}"),
            }
        } else {
            Condition {
                label: label.into(),
                short: short.into(),
            }
        });
    };
    if p.max_hp > 0 && i32::from(p.hp) * 10 <= i32::from(p.max_hp) * 3 {
        push("Low HP", "HP!", 0);
    }
    if p.poison_turns > 0 {
        push("Poison", "POIS", p.poison_turns);
    }
    match HungerState::from_nutrition(p.hunger) {
        HungerState::Fainting => push("Fainting", "FAINT", 0),
        HungerState::Weak => push("Weak", "WEAK", 0),
        HungerState::Hungry => push("Hungry", "HUNGRY", 0),
        HungerState::Satiated => push("Satiated", "FULL", 0),
        _ => {}
    }
    if p.riding {
        push("Riding", "RIDE", 0);
    }
    if p.wolf_turns > 0 {
        push("Wolf", "WOLF", p.wolf_turns);
    }
    if p.muddy_turns > 0 {
        push("Muddy", "MUD", p.muddy_turns);
    }
    if p.blindfolded {
        push("Blindfold", "MASK", 0);
    }
    for (label, short, turns) in [
        ("Blind", "BLIND", p.blind_turns),
        ("Confused", "CONF", p.confused_turns),
        ("Stunned", "STUN", p.stunned_turns),
    ] {
        if turns > 0 {
            push(label, short, turns);
        }
    }
    if p.hallucinating {
        push("Hallucinating", "HALL", p.hallucination_turns);
    }
    for (label, short, turns, gear) in [
        (
            "Levitation",
            "LEV",
            p.levitation_turns,
            ItemKind::RingLevitation,
        ),
        ("Fast", "FAST", p.fast_turns, ItemKind::ArmorSpeedBoots),
        (
            "Invisible",
            "INVIS",
            p.invisible_turns,
            ItemKind::RingInvisibility,
        ),
    ] {
        if turns == 0 {
            continue;
        }
        if o.inventory
            .iter()
            .any(|i| i.kind == gear && i.equipped_slot.is_some() && i.identified)
        {
            push(&format!("{label} (equipped)"), short, 0);
        } else {
            push(label, short, turns);
        }
    }
    out
}

impl Hud {
    pub fn project(o: &Observation) -> Self {
        let p = &o.player;
        let player = PlayerStats {
            hp: p.hp,
            max_hp: p.max_hp,
            ac: p.ac,
            current_level: p.current_level,
            hunger: p.hunger,
            luck: p.luck,
            prayer_cooldown: p.prayer_cooldown,
            paralysis_turns: p.paralysis_turns,
            poison_turns: p.poison_turns,
            hallucinating: p.hallucinating,
            gold: p.gold,
            fire_resistant: p.fire_resistant,
            poison_resistant: p.poison_resistant,
            mp: p.mp,
            max_mp: p.max_mp,
            resistances: p.resistances,
            blind_turns: p.blind_turns,
            confused_turns: p.confused_turns,
            stunned_turns: p.stunned_turns,
            fast_turns: p.fast_turns,
            levitation_turns: p.levitation_turns,
            invisible_turns: p.invisible_turns,
            blindfolded: p.blindfolded,
            shop_debt: p.shop_debt,
            current_shop_debt: p.current_shop_debt,
        };
        let campaign = o.campaign.as_ref().map(|c| Hero {
            role: c.role,
            race: c.race,
            alignment: c.alignment,
            attributes: c.attributes,
            xp: c.xp,
            level: c.level,
            carried_weight: c.carried_weight,
            carrying_capacity: c.carrying_capacity,
            skills: c.skills.clone(),
            spell_failure_rates: c.spell_failure_rates.clone(),
            has_amulet: c.has_amulet,
            special_level_id: c.special_level_id.clone(),
            on_high_altar: c.on_high_altar,
            on_magic_portal: c.on_magic_portal,
            god_anger: c.god_anger,
            prayer_timeout: c.prayer_timeout,
            artifact_invoke_cooldown: c.artifact_invoke_cooldown,
        });
        Self {
            turn: o.turn.to_string(),
            conditions: conditions(o),
            player,
            campaign,
        }
    }
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicItem {
    pub glyph: Option<char>,
    pub letter: char,
    pub name: String,
    pub quantity: u16,
    pub identified: bool,
    pub facts: Option<ItemFacts>,
    pub equipped: Option<EquipmentSlot>,
    pub active: bool,
    pub locked: bool,
    pub count: u16,
}
#[derive(Serialize)]
pub struct Content {
    #[serde(rename = "takeActionId")]
    pub take_action_id: Option<String>,
    pub container: String,
    pub name: String,
    pub quantity: u16,
    pub facts: Option<ItemFacts>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicAction {
    pub kind: &'static str,
    pub direction: Option<Direction>,
    pub letter: Option<char>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_key: Option<char>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spell: Option<&'static str>,
    pub action_id: String,
    pub label: String,
}

fn target(o: &Observation, id: EntityId) -> String {
    if let Some(i) = o.inventory.iter().find(|i| i.item == id) {
        return format!("{} {}", i.letter.0, item_name(i));
    }
    if let Some(i) = o.container_items.iter().find(|i| i.item == id) {
        return if i.quantity > 1 {
            format!("{} x{}", i.name, i.quantity)
        } else {
            i.name.clone()
        };
    }
    floor_target(o, id).unwrap_or_else(|| "floor".into())
}
pub fn shop_label(o: &Observation, kind: ItemKind) -> String {
    let known = o
        .campaign
        .as_ref()
        .is_none_or(|c| c.identified_items.contains(&kind));
    let name = if known {
        crate::item_display_name(kind)
    } else {
        crate::appearance::appearance_for_kind(o.seed, kind)
            .map(str::to_owned)
            .unwrap_or_else(|| crate::item_display_name(kind))
    };
    let price = crate::shop_buy_price(kind).map(|base| {
        o.campaign
            .as_ref()
            .and_then(|c| c.attributes)
            .map(|a| a.cha_buy_price(base))
            .unwrap_or(base)
    });
    price.map_or_else(|| format!("Buy {name}"), |p| format!("Buy {name} ({p}g)"))
}

pub fn action_label(o: &Observation, c: CommandIntent) -> Option<String> {
    use CommandIntent::*;
    let item_label = |verb: &str, id| format!("{verb} {}", target(o, id));
    Some(match c {
        Manage { .. } | Quit | StartCampaign { .. } | StartCampaignWithBuild { .. } => return None,
        Move(d) if o.run_state == RunStateSummary::AwaitingDirection => format!("Direction {d:?}"),
        Gear(_) | Interact(_) => return None,
        Step(d) => format!("Step {d:?}"),
        Fight(d) => format!("Fight {d:?}"),
        Move(d) => format!("Move {d:?}"),
        Open(d) => format!("Open {d:?}"),
        Close(d) => format!("Close {d:?}"),
        Kick(d) => format!("Kick {d:?}"),
        Chat(d) => format!("Chat {d:?}"),
        Wait => "Wait".into(),
        Search => "Search".into(),
        EnterBranch => "Enter branch".into(),
        Pickup => floor_items(o).next().map_or_else(
            || "Pickup".into(),
            |e| format!("Pickup {}", floor_entry(0, e)),
        ),
        PickupItem { item } => format!("Pickup {}", floor_target(o, item)?),
        ShowInventory => "Inventory".into(),
        Drop { item } => item_label("Drop", item),
        Wield { item } => item_label("Wield", item),
        Wear { item } => item_label("Wear", item),
        PutOn { item } => item_label("Put on", item),
        RemoveRing => "Remove ring".into(),
        TakeOff { slot } => format!("Take off {}", slot.label()),
        Buy { kind } => shop_label(o, kind),
        Sell { item } => item_label("Sell", item),
        Quaff { item } => item_label("Quaff", item),
        Eat { item } => item_label("Eat", item),
        Read { item } => item_label("Read", item),
        Offer { item } => item_label("Offer", item),
        Invoke { item } => item_label("Invoke", item),
        Throw { item, direction } => format!("Throw {} {direction:?}", target(o, item)),
        Zap { item, direction } => format!("Zap {} {direction:?}", target(o, item)),
        Identify { scroll, target: id } => {
            format!("Identify {} with {}", target(o, id), target(o, scroll))
        }
        Cast { spell, direction } => format!(
            "Cast {} {}",
            spell.display_name(),
            direction.map(|d| format!("{d:?}")).unwrap_or_default()
        )
        .trim_end()
        .into(),
        Apply { item, direction } => format!(
            "Apply {} {}",
            target(o, item),
            direction.map(|d| format!("{d:?}")).unwrap_or_default()
        )
        .trim_end()
        .into(),
        ContainerPut { container, item } => {
            format!("Put {} in {}", target(o, item), target(o, container))
        }
        ContainerTake { container, item } => {
            format!("Take {} from {}", target(o, item), target(o, container))
        }
        Dip { item, target: dest } => format!(
            "Dip {} in {}",
            target(o, item),
            match dest {
                DipTarget::Tile => "terrain".into(),
                DipTarget::Item(id) => target(o, id),
            }
        ),
        Engrave { method, text } => format!(
            "Engrave {} with {}",
            text.as_str(),
            match method {
                EngravingMethod::Fingers => "fingers".into(),
                EngravingMethod::Item(id) => target(o, id),
            }
        ),
        Drink => "Drink".into(),
        Pray => "Pray".into(),
        Pay => "Pay".into(),
        Enhance { skill } => format!("Enhance {}", skill.display_name()),
        Descend => "Descend".into(),
        Ascend => "Ascend".into(),
        AcknowledgeMore
            if matches!(
                o.run_state,
                RunStateSummary::AwaitingDirection | RunStateSummary::AwaitingInventorySelection
            ) =>
        {
            "Cancel".into()
        }
        AcknowledgeMore => "Continue".into(),
        Wish { item, wish } => format!(
            "Wish {}: {}",
            target(o, item),
            match wish {
                WishChoice::Item { kind, .. } => crate::item_display_name(kind),
                _ => format!("{wish:?}"),
            }
        ),
    })
}

// 입력과 분류에 필요한 공용 정보만 내보낸다. 화면은 번역된 문구를 파싱하지 않는다.
fn action_info(
    o: &Observation,
    c: CommandIntent,
) -> (&'static str, Option<Direction>, Option<char>) {
    use CommandIntent::*;
    let (kind, dir, id) = match c {
        Interact(_) => ("Interact", None, None),
        Gear(_) => ("Gear", None, None),
        Step(d) => ("Step", Some(d), None),
        Fight(d) => ("Fight", Some(d), None),
        Move(d) => ("Move", Some(d), None),
        Open(d) => ("Open", Some(d), None),
        Close(d) => ("Close", Some(d), None),
        Kick(d) => ("Kick", Some(d), None),
        Chat(d) => ("Chat", Some(d), None),
        Throw { item, direction } => ("Throw", Some(direction), Some(item)),
        Zap { item, direction } => ("Zap", Some(direction), Some(item)),
        Apply { item, direction } => ("Apply", direction, Some(item)),
        Cast { direction, .. } => ("Cast", direction, None),
        Identify { scroll, .. } => ("Identify", None, Some(scroll)),
        ContainerPut { item, .. } => ("ContainerPut", None, Some(item)),
        ContainerTake { .. } => ("ContainerTake", None, None),
        Dip { item, .. } => ("Dip", None, Some(item)),
        Wish { item, .. } => ("Wish", None, Some(item)),
        Drop { item } => ("Drop", None, Some(item)),
        Wield { item } => ("Wield", None, Some(item)),
        Wear { item } => ("Wear", None, Some(item)),
        PutOn { item } => ("PutOn", None, Some(item)),
        Sell { item } => ("Sell", None, Some(item)),
        Quaff { item } => ("Quaff", None, Some(item)),
        Eat { item } => ("Eat", None, Some(item)),
        Read { item } => ("Read", None, Some(item)),
        Offer { item } => ("Offer", None, Some(item)),
        Invoke { item } => ("Invoke", None, Some(item)),
        EnterBranch => ("EnterBranch", None, None),
        Wait => ("Wait", None, None),
        Search => ("Search", None, None),
        Pickup | PickupItem { .. } => ("Pickup", None, None),
        ShowInventory => ("ShowInventory", None, None),
        RemoveRing => ("RemoveRing", None, None),
        Pray => ("Pray", None, None),
        Drink => ("Drink", None, None),
        Pay => ("Pay", None, None),
        Descend => ("Descend", None, None),
        Ascend => ("Ascend", None, None),
        AcknowledgeMore if o.run_state != RunStateSummary::MorePrompt => ("Cancel", None, None),
        AcknowledgeMore => ("Continue", None, None),
        TakeOff { slot } => (
            "TakeOff",
            None,
            o.inventory
                .iter()
                .find(|i| i.equipped_slot == Some(slot))
                .map(|i| i.item),
        ),
        Buy { .. } => ("Buy", None, None),
        Engrave { method, .. } => (
            "Engrave",
            None,
            match method {
                EngravingMethod::Item(id) => Some(id),
                EngravingMethod::Fingers => None,
            },
        ),
        Enhance { .. } => ("Enhance", None, None),
        Manage { .. } | StartCampaign { .. } | StartCampaignWithBuild { .. } | Quit => {
            unreachable!("not a public action")
        }
    };
    (
        kind,
        dir,
        id.and_then(|target| {
            o.inventory
                .iter()
                .find(|i| i.item == target)
                .map(|i| i.letter.0)
        }),
    )
}

// 방향별 후보 수와 관계없이 두 화면에서 같은 주문에 같은 키를 배정한다.
pub fn spell_bindings(o: &Observation) -> Vec<(char, SpellKind)> {
    let available = o
        .legal_actions
        .iter()
        .filter_map(|c| match c {
            CommandIntent::Cast { spell, .. } => Some(*spell),
            _ => None,
        })
        .collect::<Vec<_>>();
    "123456789abcdefghijklmnopqrs"
        .chars()
        .zip(
            SpellKind::ALL
                .iter()
                .copied()
                .filter(|s| available.contains(s)),
        )
        .collect()
}

fn target_key(o: &Observation, c: CommandIntent, spells: &[(char, SpellKind)]) -> Option<char> {
    match c {
        CommandIntent::Identify { target, .. }
        | CommandIntent::Dip {
            target: DipTarget::Item(target),
            ..
        } => o
            .inventory
            .iter()
            .find(|i| i.item == target)
            .map(|i| i.letter.0),
        CommandIntent::Dip {
            target: DipTarget::Tile,
            ..
        } => Some('0'),
        CommandIntent::Engrave { text, .. } => Some(match text {
            EngravingText::Elbereth => 'e',
            EngravingText::Warning => 'w',
            EngravingText::Safe => 's',
            EngravingText::XMark => 'x',
        }),
        CommandIntent::Cast { spell, .. } => spells
            .iter()
            .find(|(_, s)| *s == spell)
            .map(|(key, _)| *key),
        _ => None,
    }
}

// 선택 번호는 세션·리비전과 공개 순서·문구에만 의존한다. 엔진 ID나 상태 해시를 포함하지 않는다.
pub(super) fn choices<'a>(
    o: &'a Observation,
    state: RunState,
    session: &'a str,
    revision: u64,
) -> impl Iterator<Item = (PublicAction, CommandIntent)> + 'a {
    let spells = spell_bindings(o);
    o.legal_actions
        .iter()
        .copied()
        .filter_map(move |c| {
            // Move는 복원 대기 중에는 이동이 아니라 방향 응답이다.
            let label = match (state, c) {
                (RunState::AwaitingDirection { action }, CommandIntent::Move(dir)) => {
                    format!("{action:?} {dir:?}")
                }
                _ => action_label(o, c)?,
            };
            Some((label, c))
        })
        .enumerate()
        .map(move |(idx, (label, c))| {
            let (kind, direction, letter) = action_info(o, c);
            (
                PublicAction {
                    kind,
                    direction,
                    letter,
                    target_key: target_key(o, c, &spells),
                    spell: match c {
                        CommandIntent::Cast { spell, .. } => Some(spell.display_name()),
                        _ => None,
                    },
                    action_id: {
                        use sha2::{Digest, Sha256};
                        let mut digest = Sha256::new();
                        digest.update(session.as_bytes());
                        digest.update(revision.to_le_bytes());
                        digest.update((idx as u64).to_le_bytes());
                        digest.update(label.as_bytes());
                        format!("{:x}", digest.finalize())
                    },
                    label,
                },
                c,
            )
        })
}
impl PublicView {
    pub fn classic(o: &Observation, state: RunState) -> Self {
        Self::project(o, state, "classic", o.turn)
    }
    pub(super) fn project(o: &Observation, state: RunState, session: &str, revision: u64) -> Self {
        let hud = Hud::project(o);
        let inventory = o
            .inventory
            .iter()
            .map(|i| PublicItem {
                glyph: i.glyph,
                letter: i.letter.0,
                name: item_name(i),
                quantity: i.quantity,
                identified: i.identified,
                facts: i.facts.clone(),
                equipped: i.equipped_slot,
                active: i.tool_active,
                locked: i.container_locked,
                count: i.contained_count,
            })
            .collect();
        // 두 내부 번호는 이 투영에서만 비교한다. 클라이언트에는 해당 행의 선택만 보낸다.
        let mut take_ids = std::collections::HashMap::new();
        let actions = choices(o, state, session, revision)
            .map(|(action, command)| {
                if let CommandIntent::ContainerTake { container, item } = command {
                    take_ids.insert((container, item), action.action_id.clone());
                }
                action
            })
            .collect();
        let contents = o
            .container_items
            .iter()
            .map(|i| Content {
                take_action_id: take_ids.remove(&(i.container, i.item)),
                container: target(o, i.container),
                name: i.name.clone(),
                facts: i.facts.clone(),
                quantity: i.quantity,
            })
            .collect();
        let score = match state {
            RunState::GameOver { final_score, .. } | RunState::Victory { final_score } => {
                Some(final_score)
            }
            _ => None,
        };
        Self {
            state: o.run_state,
            prompt: Prompt::from_state(state),
            score,
            hud,
            map: PublicMap::project(o),
            inventory,
            contents,
            level: o.current_level,
            prayer_log_index: o
                .last_events
                .windows(2)
                .position(|pair| {
                    matches!(
                        pair,
                        [GameEvent::TurnStarted { turn }, GameEvent::PrayerOffered { entity, .. }]
                            if *turn == o.turn && *entity == o.player.entity
                    )
                })
                .map(|index| index + 1),
            log: (0..o.last_events.len())
                .map(|i| history_line(o, i))
                .collect(),
            blocked_moves: Direction::ALL
                .into_iter()
                .filter_map(|dir| super::move_block(o, dir).map(|msg| (format!("{dir:?}"), msg)))
                .collect(),
            overload: super::overload(o),
            prayer: super::prayer_status(o),
            underfoot: floor_items(o)
                .enumerate()
                .map(|(index, e)| floor_entry(index, e))
                .collect(),
            actions,
        }
    }
}
