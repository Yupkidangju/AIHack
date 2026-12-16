//! 사전의 개인 편집은 공개 행으로만 선택한다. AI 관측이나 게임 명령으로 변환하지 않는다.
use super::{Book, EntityId, GameSession, ItemKind, Observation, Page, SessionAdapter, C};
use crate::save::SaveDataV1;
use aihack_ai_contract::{Faction, ItemObservation};
use aihack_core::{
    domain::entity::{EntityLocation, EntityStore},
    ids::LevelId,
    turn::TurnOutcome,
};
use std::collections::BTreeSet;

#[derive(Default, serde::Serialize)]
pub struct Editor {
    pub token: String,
    pub value: Option<String>,
    pub hint: &'static str,
    #[serde(skip)]
    target: Option<Target>,
}
enum Target {
    Level(LevelId),
    Object(u32),
    Pet(u32),
    Appearance(String),
    Bind(&'static str),
    Clear,
    Auto,
    Visibility,
    Reset,
}
const TEXT: &str = "Name or note · 12 characters · blank clears";
const INVALID: &str = "InvalidChoice";
fn live_item(store: &EntityStore, id: u32) -> bool {
    store
        .item_location(EntityId(id))
        .is_some_and(|loc| loc != EntityLocation::Consumed)
}
fn live_pet(store: &EntityStore, id: u32) -> bool {
    store
        .get(EntityId(id))
        .is_some_and(|e| e.is_alive_actor() && e.faction() == Some(Faction::Pet))
}
pub(crate) fn valid(s: &SaveDataV1) -> bool {
    let j = &s.journal;
    if j.empty() {
        return true;
    }
    let mut seen = BTreeSet::new();
    s.world.campaign.is_some()
        && j.objects.len() <= 256
        && j.pets.len() <= 64
        && j.appearances.len() <= ItemKind::ALL.len()
        && j.notes
            .iter()
            .all(|(l, _)| seen.insert(*l) && s.world.levels.get(*l).is_some())
        && j.objects.keys().all(|&id| live_item(&s.world.entities, id))
        && j.pets.keys().all(|&id| live_pet(&s.world.entities, id))
        && j.appearances.keys().all(|a| {
            ItemKind::ALL.iter().any(|&kind| {
                crate::appearance::appearance_for_kind(s.seed, kind) == Some(a.as_str())
            })
        })
        && j.notes
            .iter()
            .map(|(_, s)| s)
            .chain(j.objects.values())
            .chain(j.pets.values())
            .chain(j.appearances.values())
            .all(|s| crate::creation::normalize_name(s).ok().flatten().as_ref() == Some(s))
}
impl GameSession {
    pub(crate) fn update_journal(&mut self, cmd: C, out: &TurnOutcome) {
        if self.world().campaign.is_some() {
            let player = self.world().player_id();
            record(&mut self.journal, player, cmd, out);
        }
        let store = &self.inner.world.entities;
        self.journal.objects.retain(|&id, _| live_item(store, id));
        self.journal.pets.retain(|&id, _| live_pet(store, id));
    }
}
impl Page {
    fn edit(&mut self, label: String, target: Target, hint: &'static str, value: Option<String>) {
        self.info(label);
        self.rows.last_mut().unwrap().editor = Some(Editor {
            target: Some(target),
            hint,
            value,
            ..Default::default()
        });
    }
    fn name(&mut self, mut label: String, target: Target, current: Option<&String>) {
        if let Some(v) = current {
            label.push_str(&format!(" · {v}"))
        }
        self.edit(
            label,
            target,
            TEXT,
            Some(current.cloned().unwrap_or_default()),
        )
    }
}
pub(super) fn append_alias(text: &mut String, g: &GameSession, i: &ItemObservation) {
    let j = &g.journal;
    if !j.hide_aliases {
        if let Some(n) = j.objects.get(&i.item.0) {
            text.push_str(&format!(" · named {n}"))
        }
        if let Some(n) = i.appearance.as_ref().and_then(|a| j.appearances.get(a)) {
            text.push_str(&format!(" · called {n}"))
        }
    }
}
pub(super) fn pages(book: &mut Book, g: &GameSession, o: &Observation) {
    let version = concat!("AIHack ", env!("CARGO_PKG_VERSION"));
    book.add("Versionshort", "", "Product version", false)
        .info(version);
    let page = book.add("Version", "", "Public build information", false);
    page.info(version);
    page.info("Shared Rust engine · Classic TUI / Desktop Tauri / Headless");
    page.info(format!(
        "Campaign saves V{} · replay JSONL",
        aihack_core::save::SAVE_SCHEMA_VERSION_V4
    ));
    let page = book.add(
        "History",
        "",
        "Product history · see M for play messages",
        false,
    );
    page.info("0.3.0 · 2026-12-06 · public release");
    page.info("0.4.0 · 2026-12-14 · shared Classic and Desktop campaign saves");
    let j = &g.journal;
    setup(book, j);
    let page = book.add(
        "Annotate",
        "",
        "Edit current level · saved with this game",
        false,
    );
    let level = o.current_level;
    let here = j.notes.iter().find(|(id, _)| *id == level).map(|x| &x.1);
    page.name(
        format!("Here · {} {}", level.branch.display_name(), level.depth),
        Target::Level(level),
        here,
    );
    for (id, text) in &j.notes {
        if *id != level && super::known_level(g, *id) {
            page.info(format!(
                "{} {} · {text}",
                id.branch.display_name(),
                id.depth
            ))
        }
    }
    let page = book.add(
        "Call",
        "name",
        "Name a carried item, unidentified appearance or visible pet",
        false,
    );
    let mut seen = BTreeSet::new();
    for i in &o.inventory {
        let id = i.item.0;
        page.name(
            format!("Item {}", super::item_text(i)),
            Target::Object(id),
            j.objects.get(&id),
        );
        // 이름에 적힌 상태 단어와 실제 공개 상태를 분리한다.
        page.rows.last_mut().unwrap().buc = i.facts.as_ref().map(super::public_buc);
        if let Some(a) = &i.appearance {
            if seen.insert(a) {
                page.name(
                    format!("Appearance {a}"),
                    Target::Appearance(a.clone()),
                    j.appearances.get(a),
                )
            }
        }
    }
    for e in &o.visible_entities {
        if e.alive && e.faction == Some(Faction::Pet) {
            page.name(
                format!(
                    "Pet {} ({},{})",
                    e.name.as_deref().unwrap_or("companion"),
                    e.pos.x,
                    e.pos.y
                ),
                Target::Pet(e.entity.0),
                j.pets.get(&e.entity.0),
            )
        }
    }
    let page = book.add(
        "Options",
        "",
        "Per game · see Bindings for shortcuts",
        false,
    );
    let on = |v| if v { "ON" } else { "OFF" };
    page.edit(
        format!(
            "Auto pickup · {} · 1 turn per safe stack",
            on(g.auto_pickup)
        ),
        Target::Auto,
        "Toggle automatic pickup?",
        None,
    );
    page.edit(
        format!("Display aliases · {}", on(!j.hide_aliases)),
        Target::Visibility,
        "Toggle Inventory and Nearby aliases?",
        None,
    );
    page.edit(
        "Reset options and keys".into(),
        Target::Reset,
        "Reset settings? Names and notes stay.",
        None,
    );
    if o.campaign.is_none() {
        for p in book.pages.iter_mut().filter(|p| {
            matches!(
                p.name.as_str(),
                "Call" | "Annotate" | "Options" | "Bindings" | "Conduct"
            )
        }) {
            p.rows.clear();
            p.info("Campaign required.");
        }
    }
}
fn rename<K: Ord>(
    map: &mut std::collections::BTreeMap<K, String>,
    key: K,
    value: Option<String>,
    limit: usize,
) -> Result<(), &'static str> {
    if let Some(v) = value {
        if map.len() >= limit && !map.contains_key(&key) {
            return Err(INVALID);
        }
        map.insert(key, v);
    } else {
        map.remove(&key);
    }
    Ok(())
}
impl SessionAdapter {
    pub fn edit_journal(&mut self, session: &str, spec: &str) -> Result<(), &'static str> {
        let (token, text) = spec.split_once('/').ok_or(INVALID)?;
        if token.len() != 32 || text.len() > 384 || self.progress().next.is_some() {
            return Err(INVALID);
        }
        let edit = self
            .directory(session)
            .pages
            .into_iter()
            .flat_map(|p| p.rows)
            .filter_map(|r| r.editor)
            .find(|e| e.token == token)
            .ok_or(INVALID)?;
        if edit.value.is_none() && !text.is_empty() {
            return Err(INVALID);
        }
        let j = &mut self.game.journal;
        let target = edit.target.ok_or(INVALID)?;
        let value = if matches!(target, Target::Bind(_)) {
            None
        } else {
            crate::creation::normalize_name(text)?
        };
        match target {
            Target::Bind(id) => {
                if text.is_empty() {
                    j.bindings.remove(id);
                } else {
                    let key = text.chars().next().ok_or("InvalidBinding")?;
                    if text.len() != 1
                        || !KEYS.contains(key)
                        || j.bindings.iter().any(|(k, v)| k != id && *v == key)
                    {
                        return Err("InvalidBinding");
                    }
                    j.bindings.insert(id.into(), key);
                }
            }
            Target::Clear => j.bindings.clear(),
            Target::Level(id) => {
                j.notes.retain(|(l, _)| *l != id);
                if let Some(v) = value {
                    j.notes.push((id, v));
                    j.notes.sort_by_key(|e| e.0);
                }
            }
            Target::Object(id) => rename(&mut j.objects, id, value, 256)?,
            Target::Pet(id) => rename(&mut j.pets, id, value, 64)?,
            Target::Appearance(a) => rename(&mut j.appearances, a, value, ItemKind::ALL.len())?,
            Target::Visibility => j.hide_aliases = !j.hide_aliases,
            Target::Auto => return self.control("auto").map(|_| ()),
            Target::Reset => {
                j.hide_aliases = false;
                j.bindings.clear();
                self.game.auto_pickup = false;
            }
        }
        self.revision += 1;
        self.journal_feedback();
        Ok(())
    }
}
const KEYS: &str = "[]{}|";
// 저장에는 명령 ID를, 양 UI에는 기존 지도 입력 또는 사전 주제만 전달한다.
const BINDINGS: &[(&str, &str)] = &[
    ("Wait", "."),
    ("Search", "s"),
    ("Pickup", ","),
    ("Pray", "p"),
    ("Count", "&"),
    ("Redo", "^"),
    ("Autopickup", "@"),
    ("Motion", ";"),
    ("Quiver", "#Quiver"),
    ("Fire", "#Fire"),
    ("Swap", "#Swap"),
    ("Twoweapon", "#Twoweapon"),
];
fn destination(id: &str) -> Option<&'static str> {
    BINDINGS
        .iter()
        .find(|(name, _)| *name == id)
        .map(|(_, to)| *to)
}
pub(crate) fn restore_keys(j: &mut aihack_core::save::Journal) {
    let mut seen = BTreeSet::new();
    if !j
        .bindings
        .iter()
        .all(|(id, key)| destination(id).is_some() && KEYS.contains(*key) && seen.insert(*key))
    {
        j.bindings.clear()
    }
}
impl SessionAdapter {
    pub fn shortcut(&self, key: char) -> Option<&'static str> {
        self.game
            .journal
            .bindings
            .iter()
            .find_map(|(id, k)| if key == *k { destination(id) } else { None })
    }
    pub(crate) fn shortcuts(&self) -> std::collections::BTreeMap<char, &'static str> {
        self.game
            .journal
            .bindings
            .iter()
            .filter_map(|(id, k)| Some((*k, destination(id)?)))
            .collect()
    }
}
fn record(j: &mut aihack_core::save::Journal, player: EntityId, cmd: C, out: &TurnOutcome) {
    use aihack_core::{
        action::ItemTask, domain::combat::DeathCause, event::GameEvent, save::Conduct,
    };
    if matches!(
        cmd,
        C::StartCampaign { .. } | C::StartCampaignWithBuild { .. }
    ) {
        j.conduct = Some(Conduct {
            known: true,
            ..Default::default()
        });
        return;
    }
    let meal = match cmd {
        C::Eat { item }
        | C::Manage {
            task: ItemTask::EatHere,
            item,
            ..
        } => Some(item),
        _ => None,
    };
    for event in &out.events {
        match event {
            GameEvent::ItemConsumed { entity, item }
                if *entity == player && Some(*item) == meal =>
            {
                let c = j.conduct.get_or_insert_with(Conduct::default);
                c.meals = c.meals.saturating_add(1);
            }
            GameEvent::EntityDied {
                entity,
                cause: DeathCause::Combat { attacker },
            } if *attacker == player && *entity != player => {
                let c = j.conduct.get_or_insert_with(Conduct::default);
                c.kills = c.kills.saturating_add(1);
            }
            _ => {}
        }
    }
}
fn setup(book: &mut Book, j: &aihack_core::save::Journal) {
    let page = book.add(
        "Conduct",
        "",
        "This campaign · pet kills and unattributed damage excluded",
        false,
    );
    let c = j.conduct.clone().unwrap_or_default();
    for (name, n) in [
        ("Fasting · meals", c.meals),
        ("Pacifism · direct kills", c.kills),
    ] {
        let state = match (c.known, n) {
            (false, 0) => "Past unknown",
            (true, 0) => "Intact",
            (false, _) => "Broken · past unknown",
            (true, _) => "Broken",
        };
        let count = if c.known {
            n.to_string()
        } else {
            format!("at least {n}")
        };
        page.info(format!("{name} {count} · {state}"))
    }
    let page = book.add(
        "Bindings",
        "",
        "Extra map keys [ ] { } | · defaults stay active",
        false,
    );
    for &(id, to) in BINDINGS {
        let value = j.bindings.get(id).map(char::to_string).unwrap_or_default();
        let key = if value.is_empty() { "none" } else { &value };
        page.edit(
            format!("{id} · {to} · extra {key}"),
            Target::Bind(id),
            "One key [ ] { } | · blank clears",
            Some(value),
        );
    }
    page.edit(
        "Reset extra keys".into(),
        Target::Clear,
        "Clear all extra keys?",
        None,
    );
}
