use aihack_ai_contract::{CommandIntent as C, Direction, Observation, RunStateSummary};
use aihack_core::domain::tile::TileKind;

// 사유는 엔진의 원시 오류 대신 해당 프레임에 공개된 정보로만 구성한다.
pub fn overload(o: &Observation) -> Option<String> {
    let (w, cap) = o
        .campaign
        .as_ref()
        .map(|c| (c.carried_weight, c.carrying_capacity))
        .or(o.legacy_load)?;
    if w <= cap {
        return None;
    }
    let mut actions = Vec::new();
    for (key, available) in [
        (
            "drop (d)",
            o.legal_actions.iter().any(|c| matches!(c, C::Drop { .. })),
        ),
        (
            "eat (f)",
            o.legal_actions.iter().any(|c| matches!(c, C::Eat { .. })),
        ),
        (
            "quaff (q)",
            o.legal_actions.iter().any(|c| matches!(c, C::Quaff { .. })),
        ),
    ] {
        if available {
            actions.push(key);
        }
    }
    let help = if o.player.paralysis_turns > 0 {
        "wait (.) until paralysis ends".into()
    } else if actions.is_empty() {
        "reduce load".into()
    } else {
        actions.join(", ")
    };
    Some(format!("Overloaded {w}/{cap} (+{}): {help}", w - cap))
}

pub fn move_block(o: &Observation, dir: Direction) -> Option<String> {
    if o.run_state != RunStateSummary::Playing || o.legal_actions.contains(&C::Move(dir)) {
        return None;
    }
    if o.player.paralysis_turns > 0 {
        return Some("Paralyzed. Wait (.)".into());
    }
    use crate::public_move::{Block, MoveFacts};
    let load = overload(o);
    let facts = MoveFacts {
        origin: o.player_pos,
        size: crate::terrain::dimensions(o),
        branch: o.current_level.branch,
        campaign: o.campaign.is_some(),
        overloaded: load.is_some(),
        tiles: &o.visible_tiles,
        entities: &o.visible_entities,
    };
    let reason = match facts.check(dir) {
        Err(Block::Overloaded) => return load,
        Err(Block::Corner(side, why)) => format!("Diagonal blocked by {why} {side:?}."),
        Err(Block::Obstacle(why)) => format!("Blocked by {why}."),
        Err(Block::Push) => "Cannot push the boulder there.".into(),
        Ok(()) => "That direction is unavailable.".into(),
    };
    Some(match load {
        Some(load) => format!("{reason} {load}"),
        None => reason,
    })
}

pub fn prayer_status(o: &Observation) -> String {
    let cd = o.player.prayer_cooldown;
    let mut text = if cd > 0 {
        format!("Pray: wait {cd}")
    } else if o.legal_actions.contains(&C::Pray) {
        "Pray: ready".into()
    } else {
        "Pray unavailable".into()
    };
    if let Some(c) = &o.campaign {
        let altar = o
            .visible_tiles
            .iter()
            .find(|t| t.visible && t.pos == o.player_pos && t.tile == TileKind::Altar);
        let hostile =
            altar.is_some_and(|t| t.altar_alignment.is_some() && t.altar_alignment != c.alignment);
        if hostile {
            text.push_str(" · wrath risk: hostile altar");
        } else if altar.is_some_and(|t| t.altar_alignment.is_none()) {
            text.push_str(" · altar unknown");
        } else if altar.is_some() {
            text.push_str(" · aligned altar");
        }
        if c.prayer_timeout == 0 && c.god_anger > 0 {
            text.push_str(&format!(" · wrath risk: anger {}", c.god_anger));
        } else if c.prayer_timeout > 0 {
            text.push_str(&format!(
                " · wrath risk: {} turns, anger {}",
                c.prayer_timeout, c.god_anger
            ));
        }
    }
    text
}
