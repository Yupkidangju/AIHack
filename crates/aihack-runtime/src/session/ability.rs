use super::*;
use crate::systems::vision;
use aihack_ai_contract::{EntityKind, Faction, Role};
use aihack_core::{
    action::Ability as A,
    domain::{
        entity::ActorKind, item::ItemKind as I, monster::MonsterKind as M, status::Resistances,
        tile::TileKind as T,
    },
};

// 기존 재생의 원시 메시지를 유지한다. 현재 생존 개체는 사망·변신 뒤의 조우 증거가 될 수 없다.
const AWAKENING: &str = "A demilich awakens in Gehennom!";

fn message(text: impl Into<String>) -> GameEvent {
    GameEvent::Message {
        priority: MessagePriority::Info,
        text: text.into(),
    }
}
fn enemy(o: &Observation) -> impl Iterator<Item = EntityId> + '_ {
    o.visible_entities
        .iter()
        .filter(|e| {
            e.alive
                && e.faction == Some(Faction::Hostile)
                && o.player_pos.chebyshev_distance(e.pos) == 1
        })
        .map(|e| e.entity)
}

impl GameSession {
    // 사전과 직접 요청이 공개 대상과 비용 검사를 공유한다. 착지 칸의 실제 점유는 비용을 낸 뒤 확인한다.
    pub(crate) fn abilities(&self, o: &Observation) -> Vec<(&'static str, String, A)> {
        let mut rows = Vec::new();
        let Some(c) = &o.campaign else { return rows };
        let p = &o.player;
        if p.paralysis_turns > 0 {
            return rows;
        }
        let w = self.world();
        let a = w.abilities;
        let here = o.player_pos;
        let clear =
            p.blind_turns == 0 && !p.blindfolded && p.confused_turns == 0 && p.stunned_turns == 0;
        let visible = |pos| {
            o.visible_tiles
                .iter()
                .find(|t| t.visible && t.pos == pos)
                .map(|t| t.tile)
        };
        let occupied = |pos| {
            o.visible_entities
                .iter()
                .any(|e| e.pos == pos && e.alive && matches!(e.kind, EntityKind::Monster(_)))
        };
        let mobile = c.carried_weight <= c.carrying_capacity;
        if a.face > 0 {
            rows.push((
                "Wipe",
                format!("Clean your face · {} turns left", a.face),
                A::Wipe,
            ))
        }
        if a.mount.is_some() {
            rows.push(("Ride", "Dismount".into(), A::Dismount))
        } else {
            if !w.is_levitating() && matches!(visible(here), Some(T::Fountain | T::Sink)) {
                rows.push((
                    "Sit",
                    "Rest here · heal 2 HP, splash mud on face".into(),
                    A::Sit,
                ))
            }
            if clear && mobile && !w.has_conflict() && a.wolf == 0 && !w.is_levitating() {
                for pet in &o.visible_entities {
                    if pet.kind == EntityKind::Monster(M::Pony)
                        && pet.alive
                        && pet.faction == Some(Faction::Pet)
                        && here.chebyshev_distance(pet.pos) == 1
                    {
                        for saddle in o
                            .inventory
                            .iter()
                            .filter(|i| i.kind == I::Saddle && !i.unpaid)
                        {
                            rows.push((
                                "Ride",
                                format!(
                                    "Mount pony ({},{}) · {} saddle",
                                    pet.pos.x, pet.pos.y, saddle.letter.0
                                ),
                                A::Ride {
                                    pony: pet.entity,
                                    saddle: saddle.item,
                                },
                            ))
                        }
                    }
                }
            }
            if clear
                && mobile
                && p.hunger > 10
                && matches!(c.role, Role::Knight | Role::Monk)
                && o.current_level.branch != BranchId::Sokoban
            {
                for dir in Direction::ALL {
                    let mid = here.offset(dir.delta());
                    let to = mid.offset(dir.delta());
                    if visible(mid).is_some_and(|t| {
                        t.is_movement_passable() && !matches!(t, T::Lava | T::Water)
                    }) && visible(to).is_some_and(|t| {
                        t.is_movement_passable() && !matches!(t, T::Lava | T::Water)
                    }) && !occupied(to)
                    {
                        rows.push((
                            "Jump",
                            format!("{dir:?} to {},{} · {:?}", to.x, to.y, visible(to).unwrap()),
                            A::Jump(dir),
                        ))
                    }
                }
            }
        }
        if clear
            && p.mp >= 5
            && !matches!(o.current_level.branch, BranchId::Sokoban | BranchId::Planes)
        {
            if w.has_teleport_control() {
                for tile in &o.visible_tiles {
                    if tile.visible
                        && tile.tile == T::Floor
                        && tile.pos != here
                        && !occupied(tile.pos)
                    {
                        rows.push((
                            "Teleport",
                            format!("Choose {},{} · 5 MP", tile.pos.x, tile.pos.y),
                            A::Teleport(Some(tile.pos)),
                        ))
                    }
                }
            } else if c.role == Role::Wizard {
                rows.push(("Teleport", "Random floor · 5 MP".into(), A::Teleport(None)))
            }
        }
        if a.wolf > 0 && p.hunger > 5 && enemy(o).next().is_some() {
            rows.push((
                "Monster",
                format!("Wolf howl · 4 damage to nearby foes · {} turns", a.wolf),
                A::Howl,
            ))
        }
        if clear && p.hunger > 10 && matches!(c.role, Role::Priest | Role::Knight) {
            for e in &o.visible_entities {
                if let EntityKind::Monster(kind) = e.kind {
                    if e.alive
                        && e.faction == Some(Faction::Hostile)
                        && here.chebyshev_distance(e.pos) == 1
                        && aihack_content::monster_has_ai_flag(kind, "undead", w.content_registry())
                    {
                        rows.push((
                            "Turn",
                            format!(
                                "Turn {} ({},{})",
                                aihack_content::monster_display_name(kind, w.content_registry()),
                                e.pos.x,
                                e.pos.y
                            ),
                            A::Turn(e.entity),
                        ))
                    }
                }
            }
        }
        rows
    }
    pub(super) fn special(&mut self, action: A, o: &Observation) -> TurnOutcome {
        if !self.abilities(o).iter().any(|r| r.2 == action) {
            return self.reject("Ability unavailable.".into());
        }
        let state = &mut self.inner;
        let w = &mut state.world;
        let level = w.current_level();
        let from = w.player_pos();
        let player = w.player_id();
        let mut events = Vec::new();
        match action {
            A::Jump(_) | A::Teleport(_) => {
                let to = match action {
                    A::Jump(dir) => {
                        w.state_mut().nutrition -= 10;
                        let mid = from.offset(dir.delta());
                        let dest = mid.offset(dir.delta());
                        (spells::jump_passable(w, level, mid)
                            && spells::jump_passable(w, level, dest))
                        .then_some(dest)
                    }
                    A::Teleport(target) => {
                        w.state_mut().mp -= 5;
                        target
                            .or_else(|| spells::pick_safe_floor_far(w, &mut state.rng, level, from))
                    }
                    _ => unreachable!(),
                };
                if let Some(to) = to.filter(|&pos| w.entities.alive_actor_at(level, pos).is_none())
                {
                    if matches!(action, A::Teleport(_))
                        && w.state_mut().abilities.mount.take().is_some()
                    {
                        events.push(message("You dismount."))
                    }
                    w.set_player_location(level, to);
                    events.push(GameEvent::EntityMoved {
                        entity: player,
                        from,
                        to,
                    });
                    return self.finish_landing(events);
                }
                events.push(message("You fail to land."))
            }
            A::Sit => {
                let stats = w.state_mut().entities.actor_stats_mut(player).unwrap();
                let hp = stats.hp;
                stats.hp = hp.saturating_add(2).min(stats.max_hp);
                events.push(message(format!(
                    "You sit and recover {} HP. Mud covers your eyes. Use Wipe.",
                    stats.hp - hp
                )));
                w.state_mut().abilities.face = 6;
            }
            A::Wipe => {
                w.state_mut().abilities.face = 0;
                events.push(message("You wipe the mud from your face."))
            }
            A::Ride { pony, saddle } => {
                w.state_mut().abilities.mount = Some((pony, saddle));
                events.push(message("You mount the pony."))
            }
            A::Dismount => {
                w.state_mut().abilities.mount = None;
                events.push(message("You dismount."))
            }
            A::Turn(_) | A::Howl => {
                let turn = matches!(action, A::Turn(_));
                w.state_mut().nutrition -= if turn { 10 } else { 5 };
                let targets = if let A::Turn(id) = action {
                    vec![id]
                } else {
                    enemy(o).collect()
                };
                for target in targets {
                    let stats = w.state_mut().entities.actor_stats_mut(target).unwrap();
                    if turn && stats.resistances.contains(Resistances::MAGIC_RESISTANCE) {
                        events.push(message("The undead resists your holy power."));
                        continue;
                    }
                    let damage = if turn { 10 } else { 4 };
                    stats.hp = stats.hp.saturating_sub(damage);
                    events.push(message(if turn {
                        "Holy light strikes for 10 damage."
                    } else {
                        "You howl for 4 damage."
                    }));
                    match death::collect_death_events_after_attack(w, player, target) {
                        Ok(extra) => events.extend(extra),
                        Err(e) => return self.abort_transaction(e),
                    }
                }
            }
        }
        self.inner.state = death::state_after_deaths_at(&self.world, self.turn.saturating_add(1));
        self.accept_turn(events)
    }
}

impl GameSession {
    fn mount_valid(&self) -> bool {
        let w = self.world();
        let Some((id, saddle)) = w.abilities.mount else {
            return true;
        };
        w.player_alive()
            && w.abilities.wolf == 0
            && !w.has_conflict()
            && !w.is_levitating()
            && w.inventory.contains(saddle)
            && w.entities.get(saddle).is_some_and(|e| {
                e.item_unpaid() != Some(true) && e.item().is_some_and(|t| t.0 == I::Saddle)
            })
            && matches!(w.entities.get(id).and_then(|e|e.actor()),Some((ActorKind::Monster(M::Pony),Faction::Pet,l,pos,_,true)) if l==w.current_level()&&pos.chebyshev_distance(w.player_pos())==1)
    }
    fn valid_awakening(&self) -> bool {
        let mut entered = false;
        let mut recorded = false;
        for event in self.event_log() {
            match event {
                GameEvent::TurnStarted { .. } => entered = false,
                GameEvent::LevelChanged { entity, to, .. } if *entity == self.world.player_id() => {
                    entered = to.branch == BranchId::Gehennom;
                }
                GameEvent::Message { text, priority } if text == AWAKENING => {
                    if !entered || recorded || *priority != MessagePriority::Info {
                        return false;
                    }
                    recorded = true;
                }
                _ => {}
            }
        }
        recorded == self.world.abilities.awakened
    }
    pub(crate) fn valid_abilities(&self) -> bool {
        let a = self.world.abilities;
        (a.empty() || self.world.campaign.is_some())
            && a.face <= 5
            && a.wolf <= 10
            && (a.modern || (!a.awakened && a.wolf == 0))
            && self.valid_awakening()
            && self.mount_valid()
            && (self.world.player_alive() || a.wolf == 0)
    }
    pub(super) fn before_actors(&mut self, events: &mut Vec<GameEvent>) {
        let w = &mut self.inner.world;
        let level = w.current_level();
        let pos = w.player_pos();
        let moved = events.iter().find_map(|e| match e {
            GameEvent::EntityMoved { entity, from, to } if *entity == w.player_id() => {
                Some((*from, *to))
            }
            _ => None,
        });
        let changed = events
            .iter()
            .any(|e| matches!(e,GameEvent::LevelChanged{entity,..} if *entity==w.player_id()));
        if let Some((id, _)) = w.abilities.mount {
            if changed
                || moved.is_some_and(|(from, to)| from.chebyshev_distance(to) != 1 || to != pos)
            {
                w.state_mut().abilities.mount = None;
                events.push(message("You dismount before travelling."));
            } else if let Some((from, _)) = moved {
                if w.entities.alive_actor_at(level, from).is_none() {
                    if let Some((l, old)) = w.entities.actor_location(id) {
                        if l == level && old != from && old.chebyshev_distance(from) == 1 {
                            w.state_mut().entities.set_actor_location(id, level, from);
                            events.push(GameEvent::EntityMoved {
                                entity: id,
                                from: old,
                                to: from,
                            });
                        }
                    }
                }
            }
        }
        if changed
            && level.branch == BranchId::Gehennom
            && w.abilities.modern
            && !w.abilities.awakened
            && w.player_alive()
        {
            let dest = vision::visible_positions(w)
                .into_iter()
                .filter(|&p| {
                    p != pos
                        && w.current_map().tile(p).ok() == Some(T::Floor)
                        && w.entities.alive_actor_at(level, p).is_none()
                })
                .min_by_key(|p| {
                    (
                        (p.x != pos.x && p.y != pos.y),
                        p.chebyshev_distance(pos).abs_diff(3),
                        p.y,
                        p.x,
                    )
                });
            if let (Some(dest), Ok(stats)) = (
                dest,
                crate::domain::monster::try_monster_template_from_registry(
                    M::DemiLich,
                    w.content_registry(),
                ),
            ) {
                if let Ok(id) = w.state_mut().entities.spawn_monster_with_faction(
                    M::DemiLich,
                    stats,
                    Faction::Hostile,
                    dest,
                ) {
                    w.state_mut().entities.set_actor_location(id, level, dest);
                    w.state_mut().abilities.awakened = true;
                    events.push(message(AWAKENING));
                }
            }
        }
        let a = &mut w.state_mut().abilities;
        if a.wolf > 0 {
            a.wolf -= 1;
            if a.wolf == 0 {
                events.push(message("You return to your normal form."))
            }
        }
        if a.face > 0 {
            a.face -= 1;
            if a.face == 0 {
                events.push(message("The mud dries and falls away."))
            }
        }
        self.after_actors(events);
    }
    pub(super) fn after_actors(&mut self, events: &mut Vec<GameEvent>) {
        if !self.mount_valid() {
            self.inner.world.state_mut().abilities.mount = None;
            events.push(message("You are forced to dismount."));
        }
        if !self.world.player_alive() {
            self.inner.world.state_mut().abilities.wolf = 0;
        }
    }
}
