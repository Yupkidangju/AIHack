//! 캠페인 생성 미리보기와 표시 이름. 관측·행동 이력에는 이름을 넣지 않는다.
use aihack_ai_contract::{ItemKind as I, Race, Role};
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

pub fn normalize_name(raw: &str) -> Result<Option<String>, &'static str> {
    let invalid = "InvalidName";
    if raw.len() > 384
        || raw
            .chars()
            .any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'))
    {
        return Err(invalid);
    }
    let name: String = raw
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .nfc()
        .collect();
    if name.is_empty() {
        return Ok(None);
    }
    if name.len() > 96 || name.width() > 24 || name.graphemes(true).count() > 12 {
        return Err(invalid);
    }
    let mut base = false;
    let mut has_letter = false;
    for ch in name.chars() {
        if is_combining_mark(ch) {
            if !base
                || matches!(ch, '\u{034f}' | '\u{180b}'..='\u{180d}' | '\u{180f}'
                    | '\u{fe00}'..='\u{fe0f}' | '\u{e0100}'..='\u{e01ef}')
            {
                return Err(invalid);
            }
        } else {
            base = ch.is_alphanumeric()
                && !matches!(ch, '\u{115f}' | '\u{1160}' | '\u{3164}' | '\u{ffa0}');
            if !base && ch != ' ' && ch != '-' {
                return Err(invalid);
            }
            has_letter |= base;
        }
    }
    if !has_letter {
        return Err(invalid);
    }
    Ok(Some(name))
}

pub fn erase_last(text: &mut String) {
    if let Some((offset, _)) = text.grapheme_indices(true).next_back() {
        text.truncate(offset)
    }
}

pub fn starting_load(role: Role, race: Race) -> Option<(i16, i16)> {
    if !role.allowed_races().contains(&race) {
        return None;
    }
    let registry = aihack_content::registry().ok()?;
    let mut total = 0i16;
    for &(kind, count, _) in crate::bootstrap::starting_kit_for_role(role) {
        let data = aihack_content::item_data_from_registry(kind, registry).ok()?;
        total = total.checked_add(data.weight.checked_mul(i16::try_from(count).ok()?)?)?;
    }
    Some((
        total,
        role.base_attributes()
            .with_race_deltas(race)
            .carrying_capacity(),
    ))
}

fn equipment(role: Role) -> &'static [I] {
    match role {
        Role::Knight => &[I::LongSword, I::ArmorLeather, I::ArmorShield],
        Role::Scout => &[I::ShortSword, I::ArmorBoots],
        Role::Mage => &[I::Dagger, I::ArmorCloak],
        Role::Cleric => &[I::Mace, I::ArmorShield],
        Role::Valkyrie => &[I::LongSword, I::ArmorShield],
        Role::Wizard => &[I::Quarterstaff, I::ArmorCloak],
        Role::Rogue | Role::Archeologist => &[I::Dagger, I::ArmorLeather],
        Role::Priest => &[I::Mace, I::ArmorCloak],
        Role::Samurai => &[I::Katana, I::ArmorLeather],
        Role::Barbarian => &[I::BattleAxe, I::ArmorLeather],
        Role::Ranger => &[I::ElvenDagger, I::ArmorCloak],
        Role::Monk => &[I::ArmorCloak, I::ArmorGloves],
    }
}

pub fn starting_ac(role: Role) -> Option<i16> {
    let registry = aihack_content::registry().ok()?;
    let mut ac = aihack_core::domain::player::adventurer_template().ac;
    for &kind in equipment(role) {
        let data = aihack_content::item_data_from_registry(kind, registry).ok()?;
        if data.effective_armor_slot().is_some() {
            ac = ac.checked_sub(data.ac_bonus)?;
        }
    }
    Some(ac)
}

pub(crate) fn equip(world: &mut crate::world::GameWorld, role: Role) -> Result<(), String> {
    use crate::systems::items::{wear, wield};
    use aihack_core::domain::item::EquipmentSlot as S;
    let kit = equipment(role);
    for &kind in kit {
        let mut candidates = world
            .inventory
            .entries
            .iter()
            .map(|e| e.item)
            .filter(|&id| {
                world
                    .entities
                    .item_data(id)
                    .is_some_and(|item| item.kind == kind)
            });
        let id = candidates.next().ok_or("missing starting equipment")?;
        if candidates.next().is_some() {
            return Err("ambiguous starting equipment".into());
        }
        let slot = world
            .entities
            .item_data(id)
            .and_then(|item| item.effective_armor_slot())
            .unwrap_or(S::Melee);
        if world.inventory.equipped_in(slot).is_some()
            || (slot == S::Shield
                && kit
                    .iter()
                    .any(|k| matches!(k, I::Quarterstaff | I::BattleAxe)))
        {
            return Err("conflicting starting equipment".into());
        }
        if slot == S::Melee {
            wield(world, id)?;
        } else {
            wear(world, id)?;
        }
    }
    Ok(())
}
