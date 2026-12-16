//! 입력 예약은 어댑터에서만 유지한다. 재생은 확정된 명령을 GameSession에 직접 제출한다.
mod navigation;
use super::{view, GameClient, SessionAdapter};
use crate::save::ReplayLineV1;
use aihack_ai_contract::{
    CommandIntent as C, Direction, EntityKind, EntityObservation, Faction, GameEvent as E,
    ItemKind, Observation, RunState,
};
use aihack_core::{
    ids::{EntityId, LevelId},
    position::Pos,
    turn::TurnOutcome,
};
use navigation::Plan;
use std::collections::VecDeque;

#[derive(Default)]
pub(super) struct Flow {
    pending: Option<Run>,
    redo: Option<Redo>,
    line: Option<ReplayLineV1>,
    message: String,
}
struct Run {
    plan: Option<Plan>,
    gear: VecDeque<(EntityId, C)>,
    command: C,
    total: u8,
    done: u8,
    picked: usize,
    skipped: bool,
    floor: VecDeque<(EntityId, u16)>,
}
impl Run {
    fn new(command: C, total: u8) -> Self {
        Self {
            plan: None,
            gear: VecDeque::new(),
            command,
            total,
            done: 0,
            picked: 0,
            skipped: false,
            floor: Default::default(),
        }
    }
    fn summary(&self, reason: &str) -> String {
        let mut s = format!("{}/{} · {}", self.done, self.total, reason);
        if self.picked > 0 {
            s.push_str(&format!(" · picked {}", self.picked));
        }
        if self.skipped {
            s.push_str(" · skipped (manual ,)");
        }
        s
    }
}
struct Redo {
    command: C,
    level: LevelId,
    pos: Pos,
    quantity: Option<u16>,
}
fn quantity(o: &Observation, c: C) -> Option<u16> {
    let item = match c {
        C::Throw { item, .. } | C::Apply { item, .. } | C::Zap { item, .. } | C::Quaff { item } => {
            item
        }
        _ => return None,
    };
    o.inventory
        .iter()
        .find(|i| i.item == item)
        .map(|i| i.quantity)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Allow,
    Skip,
    Unknown,
}

// 공개된 종류의 정의와 표시 수량만 쓴다. 실제 합산 탐색이나 용기 내부 조회는 금지한다.
pub fn pickup_decision(o: &Observation, e: &EntityObservation) -> Decision {
    use Decision::*;
    let Some(c) = &o.campaign else { return Skip };
    if e.unpaid
        || c.carried_weight > c.carrying_capacity
        || !e.alive
        || e.pos != o.player_pos
        || !o.legal_actions.contains(&C::Pickup)
        || unsafe_now(o)
    {
        return Skip;
    }
    let (EntityKind::Item(kind), Some(f)) = (e.kind, &e.facts) else {
        return Unknown;
    };
    if f.bill.is_some() {
        return Skip;
    }
    if e.appearance.is_some()
        || matches!(
            kind,
            ItemKind::Sack | ItemKind::BagOfHolding | ItemKind::Chest
        )
        || e.name.as_deref() != Some(&crate::item_display_name(kind))
    {
        return Unknown;
    }
    let Ok(data) =
        aihack_content::registry().and_then(|r| aihack_content::item_data_from_registry(kind, r))
    else {
        return Unknown;
    };
    let weight = i32::from(data.weight) * i32::from(f.quantity);
    if weight > i32::from(c.carrying_capacity) - i32::from(c.carried_weight) {
        return Skip;
    }
    if o.inventory.len() < 52 {
        return Allow;
    }
    // 일반 소모품도 숨은 강화값이 합산을 막을 수 있다.
    if kind.is_stackable()
        && f.buc.is_some()
        && f.bonus.is_some()
        && o.inventory.iter().any(|i| {
            i.appearance.is_none()
                && i.kind == kind
                && !i.unpaid
                && i.artifact_id.is_none()
                && i.facts.as_ref().is_some_and(|b| {
                    b.buc == f.buc
                        && b.bonus == f.bonus
                        && b.erosion == f.erosion
                        && b.quantity
                            .checked_add(f.quantity)
                            .is_some_and(|n| n <= aihack_core::domain::item::MAX_ITEM_STACK)
                })
        })
    {
        Allow
    } else {
        Unknown
    }
}
fn unsafe_now(o: &Observation) -> bool {
    danger(o) || super::overload(o).is_some()
}
fn danger(o: &Observation) -> bool {
    let p = &o.player;
    p.hp <= 0
        || p.hunger <= 150
        || p.paralysis_turns > 0
        || p.poison_turns > 0
        || p.stunned_turns > 0
        || p.confused_turns > 0
        || p.blind_turns > 0
        || p.hallucinating
        || o.visible_entities.iter().any(|e| {
            e.faction == Some(Faction::Hostile) && e.pos.chebyshev_distance(o.player_pos) <= 1
        })
}
fn interrupted(before: &Observation, o: &Observation, command: C) -> bool {
    // 미관측 전투 때문에 자동 실행이 멈추면 보이지 않는 적의 위치를 추측할 수 있다.
    let events = o
        .last_events
        .iter()
        .rev()
        .take_while(|e| !matches!(e, E::TurnStarted { .. }));
    let goal = match command {
        C::Move(dir) | C::Step(dir) => before.player_pos.offset(dir.delta()),
        _ => before.player_pos,
    };
    o.current_level != before.current_level
        || o.player.riding != before.player.riding
        || (o.player.wolf_turns > 0) != (before.player.wolf_turns > 0)
        || o.player_pos != goal
        || danger(o)
        || (super::overload(o).is_some()
            && (!matches!(command, C::Wear { .. } | C::TakeOff { .. })
                || super::overload(before).is_none()))
        || o.player.hp < before.player.hp
        || o.player.shop_debt != before.player.shop_debt
        || o.visible_entities.iter().any(|e| {
            e.faction == Some(Faction::Hostile)
                && !before
                    .visible_entities
                    .iter()
                    .any(|old| old.entity == e.entity && old.faction == e.faction)
        })
        || events.into_iter().any(|e| {
            matches!(
                e,
                E::TrapTriggered { .. }
                    | E::AttackResolved { .. }
                    | E::PassiveAttackTriggered { .. }
                    | E::LevelChanged { .. }
                    | E::TileRevealed { .. }
                    | E::Message {
                        priority: aihack_core::event::MessagePriority::Danger,
                        ..
                    }
            )
        })
}
#[derive(serde::Serialize)]
pub struct Progress {
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub shortcuts: std::collections::BTreeMap<char, &'static str>,
    pub enabled: bool,
    pub next: Option<String>,
    pub message: String,
}
impl SessionAdapter {
    pub(super) fn journal_feedback(&mut self) {
        self.flow.line = None;
        self.flow.message = "Updated · save to keep changes".into();
    }
    pub fn progress(&self) -> Progress {
        Progress {
            shortcuts: self.shortcuts(),
            enabled: self.game.auto_pickup,
            next: self
                .flow
                .pending
                .as_ref()
                .map(|_| format!("next-{}", self.revision)),
            message: self.flow.message.clone(),
        }
    }
    pub fn last_step(&self) -> Option<&ReplayLineV1> {
        self.flow.line.as_ref()
    }
    pub fn interrupt(&mut self) {
        self.flow.message = self
            .flow
            .pending
            .take()
            .map_or_else(String::new, |r| r.summary("stopped"));
    }
    fn record_one(&mut self, c: C) -> TurnOutcome {
        let turn_before = self.game.turn();
        let outcome = self.apply_one(c);
        self.remember(turn_before, c, &outcome);
        outcome
    }
    pub(super) fn remember(&mut self, turn_before: u64, c: C, outcome: &TurnOutcome) {
        self.flow.line = Some(ReplayLineV1 {
            turn_before,
            command: c,
            snapshot_hash_after: outcome.snapshot_hash.clone(),
            outcome: outcome.clone(),
        });
    }
    pub(super) fn manual(&mut self, c: C) -> TurnOutcome {
        self.interrupt();
        self.flow.message.clear();
        let before = self.observation();
        let out = self.record_one(c);
        self.after_manual(&before, c, out.accepted && out.turn_advanced);
        out
    }
    pub(super) fn after_manual(&mut self, before: &Observation, c: C, advanced: bool) {
        if matches!(
            c,
            C::Manage {
                task: aihack_core::action::ItemTask::Letter(_),
                ..
            }
        ) {
            return;
        }
        self.flow.redo = None;
        if !advanced || self.run_state() != RunState::Playing {
            return;
        }
        let o = self.observation();
        if matches!(c, C::Wait | C::Search)
            || (matches!(c, C::Move(_)) && !interrupted(before, &o, c))
            || quantity(before, c).is_some()
        {
            self.flow.redo = Some(Redo {
                command: c,
                pos: o.player_pos,
                level: o.current_level,
                quantity: quantity(&o, c).or_else(|| quantity(before, c)),
            });
        }
        if self.game.auto_pickup
            && matches!(c, C::Move(_))
            && !unsafe_now(before)
            && !interrupted(before, &o, c)
        {
            let mut run = Run::new(c, 1);
            run.done = 1;
            self.arrive(&mut run, &o);
            if run.skipped || !run.floor.is_empty() {
                self.schedule(run, &o);
            }
        }
    }
    fn arrive(&self, run: &mut Run, o: &Observation) {
        if !self.game.auto_pickup {
            return;
        }
        for e in view::floor_items(o) {
            if pickup_decision(o, e) == Decision::Allow {
                if let Some(f) = &e.facts {
                    run.floor.push_back((e.entity, f.quantity));
                }
            } else {
                run.skipped = true;
            }
        }
    }
    pub(super) fn queue_gear(
        &mut self,
        before: &Observation,
        command: C,
        rest: Vec<(EntityId, C)>,
    ) {
        let mut run = Run::new(command, 1 + rest.len() as u8);
        run.done = 1;
        run.gear = rest.into();
        let after = self.observation();
        if self.run_state() != RunState::Playing || interrupted(before, &after, command) {
            self.flow.message = run.summary("stopped: danger or change");
        } else {
            self.schedule(run, &after)
        }
    }
    fn available(run: &Run, o: &Observation) -> Option<C> {
        if let Some(&(id, c)) = run.gear.front() {
            let i = o.inventory.iter().find(|i| i.item == id)?;
            let same = match c {
                C::TakeOff { slot } => i.equipped_slot == Some(slot),
                C::Wear { item } => item == id && i.equipped_slot.is_none(),
                _ => false,
            };
            return (same && o.legal_actions.contains(&c)).then_some(c);
        }
        if let Some(&(id, n)) = run.floor.front() {
            let e = view::floor_items(o).find(|e| e.entity == id)?;
            return (e.facts.as_ref()?.quantity == n && pickup_decision(o, e) == Decision::Allow)
                .then_some(C::PickupItem { item: id });
        }
        let allowed = run.plan.as_ref().map_or_else(
            || o.legal_actions.contains(&run.command),
            |plan| plan.allowed(o),
        );
        (run.done < run.total && allowed).then_some(run.command)
    }
    fn schedule(&mut self, run: Run, o: &Observation) {
        if run.done == run.total && run.floor.is_empty() {
            self.flow.message = run.summary("complete");
        } else if Self::available(&run, o).is_none() {
            let why = run
                .plan
                .as_ref()
                .filter(|_| run.floor.is_empty())
                .map_or("stopped: target changed", |p| p.reason(o));
            self.flow.message = run.summary(why);
        } else {
            self.flow.message = run.summary("Esc stops");
            self.flow.pending = Some(run);
        }
    }
    // count/<n>/<direction|Wait|Search>, redo, auto, stop 또는 직전 결과의 next 토큰.
    pub fn control(&mut self, input: &str) -> Result<bool, &'static str> {
        let invalid = "InvalidChoice";
        if self.run_state() != RunState::Playing {
            return Err(invalid);
        }
        if input == "stop" {
            self.interrupt();
            return Ok(false);
        }
        let o = self.observation();

        let mut run = if input.starts_with("next-") {
            if self.progress().next.as_deref() != Some(input) {
                return Err(invalid);
            }
            self.flow.pending.take().ok_or(invalid)?
        } else {
            self.interrupt();
            self.flow.line = None;
            let redo = self.flow.redo.take();
            if input == "auto" {
                if o.campaign.is_none() {
                    return Err(invalid);
                }
                self.game.auto_pickup = !self.game.auto_pickup;
                self.revision += 1;
                self.flow.message = if self.game.auto_pickup {
                    "Auto pickup ON · safe items cost 1 turn each"
                } else {
                    "Auto pickup OFF"
                }
                .into();
                return Ok(false);
            }
            if let Some(coords) = input.strip_prefix("preview/") {
                self.flow.redo = redo;
                self.flow.message = navigation::preview(&o, coords);
                return Ok(false);
            }
            if let Some(spec) = input.strip_prefix("move/") {
                let (mode, arg) = spec.split_once('/').ok_or(invalid)?;
                let Some(run) = Plan::start(&o, mode, arg) else {
                    self.flow.message = "No known route or invalid move".into();
                    return Ok(false);
                };
                run
            } else if input == "redo" {
                let Some(r) = redo.filter(|r| {
                    r.level == o.current_level
                        && r.pos == o.player_pos
                        && quantity(&o, r.command) == r.quantity
                        && o.legal_actions.contains(&r.command)
                }) else {
                    self.flow.message = "Redo unavailable · select again".into();
                    return Ok(false);
                };
                Run::new(r.command, 1)
            } else {
                let (n, action) = input
                    .strip_prefix("count/")
                    .and_then(|s| s.split_once('/'))
                    .ok_or(invalid)?;
                let count = n
                    .parse::<u8>()
                    .ok()
                    .filter(|v| *v > 0 && *v <= 99 && v.to_string() == n)
                    .ok_or(invalid)?;
                let command = match action {
                    "Wait" => C::Wait,
                    "Search" => C::Search,
                    _ => C::Move(
                        Direction::ALL
                            .into_iter()
                            .find(|dir| format!("{dir:?}") == action)
                            .ok_or(invalid)?,
                    ),
                };
                Run::new(command, count)
            }
        };
        let Some(cmd) = Self::available(&run, &o).filter(|_| {
            run.plan.as_ref().is_some_and(Plan::single)
                || !unsafe_now(&o)
                || (!run.gear.is_empty() && !danger(&o))
        }) else {
            let why = run
                .plan
                .as_ref()
                .filter(|p| run.floor.is_empty() && !p.allowed(&o))
                .map_or("stopped: unsafe or unavailable", |p| p.reason(&o));
            self.flow.message = run.summary(why);
            return Ok(false);
        };
        let out = self.record_one(cmd);
        if !out.accepted || !out.turn_advanced {
            self.flow.message = run.summary("stopped: no turn");
            return Ok(false);
        }
        let after = self.observation();
        if matches!(cmd, C::PickupItem { .. }) {
            run.floor.pop_front();
            run.picked += 1;
        } else {
            run.gear.pop_front();
            run.done += 1;
        }
        let new_trap = run.plan.is_some()
            && after.visible_tiles.iter().any(|t| {
                t.visible
                    && matches!(t.tile, aihack_ai_contract::TileKind::Trap(_))
                    && !o
                        .visible_tiles
                        .iter()
                        .any(|old| old.pos == t.pos && old.tile == t.tile)
            });
        if self.run_state() != RunState::Playing || interrupted(&o, &after, cmd) || new_trap {
            self.flow.message = run.summary("stopped: danger or change");
        } else {
            if let Some(plan) = run.plan.as_mut().filter(|_| matches!(cmd, C::Step(_))) {
                match plan.arrived(&after) {
                    Ok(Some(dir)) => run.command = C::Step(dir),
                    Ok(None) => {}
                    Err(reason) => {
                        self.flow.message = run.summary(reason);
                        return Ok(true);
                    }
                }
                if plan.pickup() {
                    self.arrive(&mut run, &after);
                }
            } else if matches!(cmd, C::Move(_)) {
                self.arrive(&mut run, &after);
            }
            self.schedule(run, &after);
        }
        Ok(true)
    }
}
