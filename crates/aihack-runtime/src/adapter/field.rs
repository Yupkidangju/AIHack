//! 화면의 명령 사전과 행별 실행. 공개 문자열과 명령 원본은 같은 요청에서만 연결한다.
use super::{view, GameSession, PublicMap, RunState, SessionAdapter};
use aihack_ai_contract::{BucStatus, ItemFacts};
use aihack_ai_contract::{CommandIntent as C, EntityKind, ItemClass, ItemKind, Observation};
use aihack_core::{action::ItemTask as T, ids::EntityId};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub(crate) mod journal;
pub const MAX_PICKS: usize = 52;
#[derive(Serialize)]
pub struct Book {
    pub pages: Vec<Page>,
    pub max_picks: usize,
}
#[derive(Serialize)]
pub struct Page {
    pub name: String,
    pub keys: String,
    pub help: String,
    pub bulk: bool,
    pub rows: Vec<Row>,
}
#[derive(Serialize)]
pub struct Row {
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub editor: Option<journal::Editor>,
    /// 검색 대상의 공개 상태. 같은 행에 표시한 용기의 상태는 포함하지 않는다.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buc: Option<&'static str>,
    pub limit: u16,
    pub letter: bool,
    pub token: Option<String>,
    #[serde(skip)]
    action: Option<C>,
    #[serde(skip)]
    rest: Vec<(EntityId, C)>,
}
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Pick {
    pub token: String,
    pub amount: u16,
    pub letter: Option<char>,
}
#[derive(Serialize)]
pub struct ResultInfo {
    pub done: usize,
    pub requested: usize,
    pub turns: u64,
    pub message: String,
}

impl Page {
    fn add(&mut self, label: String, action: Option<C>, limit: u16) {
        self.item_row(label, action, limit, None)
    }
    fn item_row(
        &mut self,
        label: String,
        action: Option<C>,
        limit: u16,
        facts: Option<&ItemFacts>,
    ) {
        let letter = matches!(
            action,
            Some(C::Manage {
                task: T::Letter(_),
                ..
            })
        );
        self.rows.push(Row {
            editor: None,
            label,
            buc: facts.map(public_buc),
            action,
            rest: vec![],
            limit,
            letter,
            token: None,
        })
    }
    fn info(&mut self, text: impl Into<String>) {
        self.add(text.into(), None, 0)
    }
    fn task(
        &mut self,
        label: String,
        task: T,
        item: EntityId,
        amount: u16,
        facts: Option<&ItemFacts>,
    ) {
        self.item_row(label, Some(C::Manage { task, item, amount }), amount, facts)
    }
}
impl Book {
    fn add(&mut self, name: &str, keys: &str, help: &str, bulk: bool) -> &mut Page {
        self.pages.push(Page {
            name: name.into(),
            keys: keys.into(),
            help: help.into(),
            bulk,
            rows: vec![],
        });
        self.pages.last_mut().expect("page inserted")
    }
    fn page(&mut self, name: &str) -> &mut Page {
        self.pages
            .iter_mut()
            .find(|p| p.name == name)
            .expect("declared command page")
    }
}

// 화면에서만 사용하는 별칭과 비용. 기존 명령의 적격성은 legal_actions를 따른다.
const INDEX: &[(&str, &str, &str)] = &[
    (
        "Underfoot",
        ": look herecmdmenu floor",
        "Inspect for free. Confirming a local action costs 1 turn.",
    ),
    (
        "Nearby",
        "glance whatis therecmdmenu seetrap position",
        "Inspect for free. Confirming a directional action costs 1 turn.",
    ),
    (
        "Terrain",
        "terrain map cursor",
        "Free · recorded terrain only. Search a symbol, tile or coordinates.",
    ),
    (
        "Overview",
        "overview levels",
        "Free · explored levels only.",
    ),
    (
        "Inventory",
        "i inventtype pack BUC",
        "Free · filter by class, letter, status or unpaid.",
    ),
    (
        "Equipment",
        "seeall seearmor seeweapon seerings seeamulet seetools",
        "Free · equipment and tools. See Secondary, Swap, Twoweapon, Quiver, Fire, Ring, Dress and Takeoffall.",
    ),
    (
        "Discoveries",
        "known knownclass",
        "Free · identified types. Search a class or name.",
    ),
    (
        "Status",
        "attributes seegold skills gold",
        "Free · stats, gold, skills and conditions.",
    ),
    (
        "Spells",
        "seespells +",
        "Free · learned spells and failure rates.",
    ),
    (
        "Messages",
        "M prevmsg history log",
        "Free · recent public messages.",
    ),
    (
        "Pickup",
        ", floor",
        "1 turn per item row · choose amounts underfoot.",
    ),
    (
        "Drop",
        "d droptype",
        "1 turn per row · return unpaid goods in their shop.",
    ),
    (
        "Put",
        "C loot containerput",
        "1 turn per row · pack into an unlocked container. Nesting magic bags is dangerous.",
    ),
    (
        "Take",
        "C loot containertake",
        "1 turn per row · take from a carried or floor container. Traps may interrupt.",
    ),
    (
        "Tip",
        "tip empty spill",
        "1 turn per row · spill contents onto the floor. Traps may interrupt.",
    ),
    (
        "Settle",
        "pay debt unpaid bill",
        "1 turn per row · pay for specific units. A partial payment needs a free letter.",
    ),
    (
        "Split",
        "adjust quantity",
        "Free · divide a stack into two letters. Leave at least one behind.",
    ),
    (
        "Merge",
        "adjust combine",
        "Free · combine with a compatible stack. Unpaid and incompatible stacks cannot merge.",
    ),
    (
        "Letter",
        "adjust reletter swap letters",
        "Free · assign a–z or A–Z. Occupied letters swap.",
    ),
    (
        "Eat",
        "f food corpse",
        "1 turn · choose food from your pack or underfoot. Pay for merchandise first.",
    ),
    (
        "Offer",
        "O sacrifice",
        "1 turn · at an altar. Pay for merchandise first. Hold the quest amulet.",
    ),
    (
        "Move",
        "arrows numpad ykuhlbjn direction",
        "1 turn · step, attack or exchange with a pet. Check Nearby for blocked paths.",
    ),
    (
        "Wait",
        ". 5 rest",
        "1 turn · wait in place.",
    ),
    (
        "Search",
        "s find secret",
        "1 turn · search nearby squares.",
    ),
    (
        "Open",
        "o door",
        "1 turn · select an adjacent closed door.",
    ),
    (
        "Close",
        "c door",
        "1 turn · select an open door.",
    ),
    (
        "Kick",
        "K",
        "1 turn · choose a direction.",
    ),
    (
        "Wield",
        "w weapon",
        "1 turn · select a weapon. Already wielded costs 0.",
    ),
    (
        "Wear",
        "e armor",
        "1 turn · select armor. Already worn costs 0.",
    ),
    (
        "PutOn",
        "P ring amulet",
        "1 turn · wear an accessory.",
    ),
    (
        "RemoveRing",
        "T remove",
        "1 turn · right ring first. Use TakeOff to select a slot.",
    ),
    (
        "TakeOff",
        "x remove armor",
        "1 turn · choose an occupied non-weapon slot.",
    ),
    (
        "Quaff",
        "q potion",
        "1 turn · drink a carried potion.",
    ),
    (
        "Drink",
        "g quaff water",
        "1 turn · use a fountain or sink here.",
    ),
    (
        "Throw",
        "t",
        "1 turn · single projectile, then direction.",
    ),
    (
        "Read",
        "r scroll book",
        "1 turn · choose reading material. See Identify for a selected target.",
    ),
    (
        "Identify",
        "r read",
        "1 turn · choose scroll and target.",
    ),
    (
        "Cast",
        "Z spell",
        "1 turn + spell cost · select spell and direction if needed.",
    ),
    (
        "Zap",
        "z wand",
        "1 turn · choose wand and direction.",
    ),
    (
        "Wish",
        "z wand",
        "1 turn · requires a suitable known wand.",
    ),
    (
        "Apply",
        "a use tool",
        "1 turn · tool and target or current square.",
    ),
    (
        "Dip",
        "v",
        "1 turn · item and potion or water.",
    ),
    (
        "Engrave",
        "E",
        "1 turn · method and inscription.",
    ),
    (
        "Pray",
        "p",
        "1 turn · check risk before confirming.",
    ),
    (
        "Invoke",
        "V artifact",
        "1 turn · select a usable artifact.",
    ),
    (
        "Enhance",
        "X skill",
        "1 turn · requires a ready skill.",
    ),
    (
        "Chat",
        "m talk",
        "1 turn · adjacent speaker. Classic m, Desktop Commands.",
    ),
    (
        "Buy",
        "$ shop",
        "1 turn + price · stand in a shop.",
    ),
    (
        "Sell",
        "$ shop",
        "1 turn · choose saleable goods in a shop.",
    ),
    (
        "Pay",
        "D donate",
        "1 turn · settle debt or donate when eligible.",
    ),
    (
        "Descend",
        "> down",
        "1 turn · requires stairs down.",
    ),
    (
        "Ascend",
        "< up",
        "1 turn · requires stairs up.",
    ),
    (
        "EnterBranch",
        "B portal",
        "1 turn · requires a branch entrance.",
    ),
    (
        "Help",
        "# ? whatdoes list extended escape reqmenu S L Q F2 F3 F9 save load quit title start campaign direction",
        "Free · search a command name, alias or key. Esc cancels.",
    ),
    (
        "Unavailable",
        "not supported",
        "Reference only · no direct command in this release.",
    ),
];

fn public_buc(f: &ItemFacts) -> &'static str {
    match f.buc {
        Some(BucStatus::Cursed) => "Cursed",
        Some(BucStatus::Uncursed) => "Uncursed",
        Some(BucStatus::Blessed) => "Blessed",
        None => "BUC?",
    }
}

fn append_facts(label: &mut String, f: &ItemFacts) {
    label.push(' ');
    label.push_str(public_buc(f));
    if let Some(n) = f.bonus {
        label.push_str(&format!(" {n:+}"))
    }
    if let Some(n) = f.uses {
        label.push_str(&format!(" uses {n}"))
    }
    if f.erosion > 0 {
        label.push_str(&format!(" erosion {}", f.erosion))
    }
    if let Some(b) = &f.bill {
        label.push_str(&format!(" unpaid {}g each", b.unit_price))
    }
}

fn container_text(o: &Observation, id: EntityId) -> Option<String> {
    if let Some(i) = o.inventory.iter().find(|i| i.item == id) {
        return Some(format!("pack {}", item_text(i)));
    }
    let (idx, e) = view::floor_items(o)
        .enumerate()
        .find(|(_, e)| e.entity == id)?;
    let mut label = view::floor_entry(idx, e);
    if e.facts.as_ref().is_some_and(|f| f.buc.is_none()) {
        label.push_str(" BUC?")
    }
    Some(label)
}

// 사전 전용 경계다. 기존 Eat·Offer 단일 명령과 과거 재생은 그대로 둔다.
fn prepaid(o: &Observation, cmd: C) -> bool {
    match cmd {
        C::Eat { item } | C::Offer { item } => {
            o.inventory.iter().any(|i| i.item == item && !i.unpaid)
        }
        C::Manage {
            task: T::EatHere | T::OfferHere,
            item,
            ..
        } => view::floor_items(o).any(|e| e.entity == item && !e.unpaid),
        _ => true,
    }
}

fn item_text(i: &aihack_ai_contract::ItemObservation) -> String {
    let mut label = format!("{} {} x{}", i.letter.0, view::item_name(i), i.quantity);
    if let Some(class) = i.item_class {
        label.push_str(&format!(" {class:?}"))
    }
    if let Some(f) = &i.facts {
        append_facts(&mut label, f);
    }
    if let Some(slot) = i.equipped_slot {
        label.push_str(&format!(" [{slot:?}]"))
    }
    if i.tool_active {
        label.push_str(" active")
    }
    label
}

// 저장에 메모가 있다는 사실만으로 해당 층을 탐험한 것으로 간주하지 않는다.
fn known_level(g: &GameSession, id: aihack_core::ids::LevelId) -> bool {
    let world = g.world();
    id == world.current_level()
        || world
            .levels
            .get(id)
            .is_some_and(|l| l.explored.iter().any(|&seen| seen))
}

fn information(book: &mut Book, g: &GameSession, o: &Observation) {
    let hero = &o.player;
    let here = o.player_pos;
    let map = PublicMap::project(o);
    if o.player.paralysis_turns > 0 {
        book.page("Underfoot")
            .info("Paralyzed · only Wait advances time.");
    }
    for t in &map.tiles {
        let cell = &t.cell;
        let p = cell.pos;
        let text = format!(
            "{},{} {} {:?}{}{}",
            p.x,
            p.y,
            t.glyph,
            cell.tile,
            if cell.visible { "" } else { " (memory)" },
            cell.engraving
                .as_ref()
                .map_or(String::new(), |e| format!(" · {e}"))
        );
        book.page("Terrain").info(text.clone());
        if p == here {
            book.page("Underfoot").info(text)
        } else if here.chebyshev_distance(p) == 1 {
            book.page("Nearby").info(text)
        }
    }
    for e in &map.entities {
        if e.pos != here && here.chebyshev_distance(e.pos) == 1 {
            let mut text = format!("{},{} {} {}", e.pos.x, e.pos.y, e.glyph, e.name);
            if e.faction == Some(aihack_ai_contract::Faction::Pet) && !g.journal.hide_aliases {
                if let Some(name) = o
                    .visible_entities
                    .iter()
                    .filter(|v| {
                        v.pos == e.pos
                            && v.alive
                            && v.faction == Some(aihack_ai_contract::Faction::Pet)
                    })
                    .find_map(|v| g.journal.pets.get(&v.entity.0))
                {
                    text.push_str(&format!(" · named {name}"))
                }
            }
            book.page("Nearby").info(text)
        }
    }
    for dir in aihack_ai_contract::Direction::ALL {
        if let Some(reason) = super::move_block(o, dir) {
            book.page("Nearby").info(format!("{dir:?} · {reason}"))
        }
    }
    for (idx, e) in view::floor_items(o).enumerate() {
        book.page("Underfoot").item_row(
            format!("Floor {} · {}", idx + 1, view::floor_entry(idx, e)),
            None,
            0,
            e.facts.as_ref(),
        );
    }
    let hud = super::Hud::project(o);
    book.page("Status").info(format!(
        "HP {}/{} · MP {}/{} · AC {} · Luck {}",
        hero.hp, hero.max_hp, hero.mp, hero.max_mp, hero.ac, hero.luck
    ));
    book.page("Status").info(format!(
        "Gold {} · Debt {} · Hunger {}",
        hero.gold, hero.shop_debt, hero.hunger
    ));
    for condition in hud.conditions {
        book.page("Status").info(condition.label)
    }
    if let Some(c) = &o.campaign {
        book.page("Status").info(format!(
            "{:?} · Lv {} · XP {} · Load {}/{}",
            c.role, c.level, c.xp, c.carried_weight, c.carrying_capacity
        ));
        if let Some(a) = c.attributes {
            book.page("Status").info(format!(
                "Str {} Dex {} Con {} Int {} Wis {} Cha {}",
                a.str_, a.dex, a.con, a.int, a.wis, a.cha
            ))
        }
        for skill in &c.skills {
            book.page("Status").info(format!(
                "{:?} {:?} · practice {}",
                skill.category, skill.rank, skill.practice
            ))
        }
        for (spell, rate) in &c.spell_failure_rates {
            book.page("Spells")
                .info(format!("{} · {rate}% failure", spell.display_name()))
        }
        for &kind in &c.identified_items {
            if let Ok(data) =
                aihack_content::item_data_from_registry(kind, g.world().content_registry())
            {
                let name = crate::item_display_name(kind);
                let appearance =
                    crate::appearance::appearance_for_kind(o.seed, kind).unwrap_or_default();
                book.page("Discoveries")
                    .info(format!("{:?} · {name} {appearance}", data.class))
            }
        }
    }
    for l in &g.world().levels.levels {
        if known_level(g, l.id) {
            book.page("Overview").info(format!(
                "{:?} {}{} · {} remembered squares",
                l.id.branch,
                l.id.depth,
                if l.id == o.current_level {
                    " (here)"
                } else {
                    ""
                },
                l.remembered.len()
            ));
            if let Some((_, text)) = g.journal.notes.iter().find(|(id, _)| *id == l.id) {
                book.page("Overview").info(format!("  Note · {text}"));
            }
        }
    }
    for i in &o.inventory {
        let inv = &g.world().inventory;
        let mut text = item_text(i);
        if inv.secondary == Some(i.item) {
            text.push_str(if inv.dual {
                " [Off hand]"
            } else {
                " [Secondary]"
            })
        }
        if inv.quiver == Some(i.item) {
            text.push_str(" [Quiver]")
        }
        journal::append_alias(&mut text, g, i);
        book.page("Inventory")
            .item_row(text, None, 0, i.facts.as_ref());
        if i.equipped_slot.is_some() || i.tool_active {
            book.page("Equipment")
                .item_row(item_text(i), None, 0, i.facts.as_ref())
        }
    }
    for idx in (0..o.last_events.len()).rev() {
        book.page("Messages").info(view::history_line(o, idx))
    }
    for text in [
        "S · Save / L · Load / Q · Quit or return to title",
        "? · Action menu / # · Directory / : · Underfoot",
        "Directions · y k u / h . l / b j n or numpad 789 / 456 / 123",
        "Choose a direction or target by its full action label.",
        "Source · search floor, pack, a letter, or a container name.",
        "Esc · cancel. Unassigned Ctrl and Alt shortcuts do nothing.",
        "New hero · title, choose class and build. Classic F2 name, F3 old replay.",
        "More · Enter to continue. Esc cancels a restored question.",
    ] {
        book.page("Help").info(text)
    }
}
// 단축키를 선택하는 물건과 상태를 검색할 물건은 다를 수 있다.
// 특히 감정은 두루마리가 아닌 감정 대상, 침지는 담그는 쪽의 공개 상태를 쓴다.
fn action_subject(o: &Observation, command: C) -> Option<&aihack_ai_contract::ItemObservation> {
    use aihack_core::{action::EngravingMethod, domain::item::EquipmentSlot};
    let in_slot = |slot| o.inventory.iter().find(|i| i.equipped_slot == Some(slot));
    let id = match command {
        C::Wield { item }
        | C::Wear { item }
        | C::PutOn { item }
        | C::Sell { item }
        | C::Quaff { item }
        | C::Read { item }
        | C::Invoke { item }
        | C::Throw { item, .. }
        | C::Zap { item, .. }
        | C::Apply { item, .. }
        | C::Dip { item, .. }
        | C::Wish { item, .. }
        | C::Engrave {
            method: EngravingMethod::Item(item),
            ..
        } => item,
        C::Identify { target, .. } => target,
        C::TakeOff { slot } => return in_slot(slot),
        C::RemoveRing => {
            return in_slot(EquipmentSlot::RightRing).or_else(|| in_slot(EquipmentSlot::LeftRing))
        }
        _ => return None,
    };
    o.inventory.iter().find(|i| i.item == id)
}

fn tasks(book: &mut Book, g: &GameSession, o: &Observation, session: &str, rev: u64) {
    let campaign = o.campaign.is_some();
    let ready = campaign && o.player.paralysis_turns == 0;
    for (a, c) in view::choices(o, RunState::Playing, session, rev) {
        let page = match a.kind {
            "ContainerPut" => "Put",
            "ContainerTake" => "Take",
            "ShowInventory" => continue,
            k => k,
        };
        if a.direction.is_some()
            && matches!(
                c,
                C::Move(_) | C::Kick(_) | C::Chat(_) | C::Open(_) | C::Close(_)
            )
        {
            book.page("Nearby").add(a.label.clone(), Some(c), 1);
        }
        if matches!(
            c,
            C::Drink | C::Ascend | C::Descend | C::EnterBranch | C::Search
        ) {
            book.page("Underfoot").add(a.label.clone(), Some(c), 1);
        }
        if ready
            && matches!(
                c,
                C::Pickup
                    | C::PickupItem { .. }
                    | C::Drop { .. }
                    | C::ContainerTake { .. }
                    | C::ContainerPut { .. }
            )
        {
            continue;
        }
        if let C::Eat { item } | C::Offer { item } = c {
            if prepaid(o, c) {
                if let Some(i) = o.inventory.iter().find(|i| i.item == item) {
                    book.page(page).item_row(
                        format!("Pack · {page} {}", item_text(i)),
                        Some(c),
                        1,
                        i.facts.as_ref(),
                    );
                }
            }
        } else if let Some(dest) = book.pages.iter_mut().find(|p| p.name == page) {
            if let Some(subject) = action_subject(o, c) {
                let mut label = a.label;
                if let Some(facts) = &subject.facts {
                    label.push_str(&format!(" · {}", subject.letter.0));
                    append_facts(&mut label, facts);
                }
                dest.item_row(label, Some(c), 1, subject.facts.as_ref());
            } else {
                dest.add(a.label, Some(c), 1)
            }
        }
    }
    book.page("Pray").help = format!("1 turn · {}", super::prayer_status(o));
    if !ready {
        return;
    }
    let altar = o.visible_tiles.iter().any(|t| {
        t.pos == o.player_pos && t.visible && t.tile == aihack_core::domain::tile::TileKind::Altar
    });
    for (idx, e) in view::floor_items(o).enumerate() {
        let name = format!("Floor {} · {}", idx + 1, view::floor_label(e));
        let qty = e.facts.as_ref().map_or(1, |f| f.quantity);
        if o.legal_actions.contains(&C::Pickup) {
            for page in ["Underfoot", "Pickup"] {
                book.page(page).task(
                    format!("Pick up {name}"),
                    T::Pickup,
                    e.entity,
                    qty,
                    e.facts.as_ref(),
                )
            }
        }
        if let EntityKind::Item(k) = e.kind {
            if e.unpaid {
                continue;
            }
            if altar && k != ItemKind::AmuletAscension {
                book.page("Offer").task(
                    format!("Offer {name}"),
                    T::OfferHere,
                    e.entity,
                    1,
                    e.facts.as_ref(),
                );
            }
            if aihack_content::registry()
                .ok()
                .and_then(|reg| aihack_content::item_data_from_registry(k, reg).ok())
                .is_some_and(|data| matches!(data.class, ItemClass::Food | ItemClass::Corpse))
            {
                book.page("Eat").task(
                    format!("Eat {name}"),
                    T::EatHere,
                    e.entity,
                    1,
                    e.facts.as_ref(),
                )
            }
        }
    }
    for i in &o.inventory {
        let label = item_text(i);
        let id = i.item;
        if o.legal_actions.contains(&C::Drop { item: id }) {
            book.page("Drop")
                .task(label.clone(), T::Drop, id, i.quantity, i.facts.as_ref())
        }
        book.page("Letter")
            .task(label.clone(), T::Letter(' '), id, 1, i.facts.as_ref());
        if i.quantity > 1 {
            book.page("Split").task(
                label.clone(),
                T::Split,
                id,
                i.quantity - 1,
                i.facts.as_ref(),
            )
        }
        if !i.unpaid
            && o.inventory
                .iter()
                .any(|j| j.item != id && !j.unpaid && view::item_name(j) == view::item_name(i))
        {
            book.page("Merge")
                .task(label.clone(), T::Merge, id, 1, i.facts.as_ref())
        }
        if i.facts
            .as_ref()
            .and_then(|f| f.bill.as_ref())
            .is_some_and(|bill| bill.origin == o.current_level)
            && o.player.current_shop_debt > 0
        {
            book.page("Settle")
                .task(label.clone(), T::Settle, id, i.quantity, i.facts.as_ref())
        }
    }
    // 기존 전체 묶음 명령은 공간이 충분할 때만 노출한다.
    // 일부만 들어가는 경우에는 공개된 직접 내용물 무게로 상한을 정한다.
    for bag in o
        .inventory
        .iter()
        .map(|i| i.item)
        .chain(view::floor_items(o).map(|e| e.entity))
    {
        let world = g.world();
        let Some(cap) = world
            .entities
            .item_data(bag)
            .and_then(|d| d.container_capacity)
        else {
            continue;
        };
        if world
            .entities
            .get(bag)
            .and_then(|e| e.item_container_locked())
            == Some(true)
        {
            continue;
        }
        let space = i32::from(cap) - crate::observation::visible_contents_weight(world, bag);
        if space <= 0 {
            continue;
        }
        for i in o
            .inventory
            .iter()
            .filter(|i| i.quantity > 1 && !i.unpaid && i.equipped_slot.is_none())
        {
            let Some(weight) = world
                .entities
                .item_data(i.item)
                .map(|d| i32::from(d.weight))
            else {
                continue;
            };
            if weight <= 0 || space / weight >= i32::from(i.quantity) || space < weight {
                continue;
            }
            if let Some(dest) = container_text(o, bag) {
                book.page("Put").task(
                    format!(
                        "Put {} in {dest} · fits {} of {}",
                        item_text(i),
                        space / weight,
                        i.quantity
                    ),
                    T::Put(bag),
                    i.item,
                    (space / weight) as u16,
                    i.facts.as_ref(),
                )
            }
        }
    }
    for &c in &o.legal_actions {
        match c {
            C::ContainerTake { container, item } => {
                if let Some(i) = o
                    .container_items
                    .iter()
                    .find(|i| i.container == container && i.item == item)
                {
                    if let Some(source) = container_text(o, container) {
                        let mut child = format!("{} x{}", i.name, i.quantity);
                        if let Some(f) = &i.facts {
                            append_facts(&mut child, f)
                        }
                        for (topic, verb, task) in [
                            ("Take", "Take", T::Take(container)),
                            ("Tip", "Spill", T::Tip(container)),
                        ] {
                            book.page(topic).task(
                                format!("{verb} {child} from {source}"),
                                task,
                                item,
                                i.quantity,
                                i.facts.as_ref(),
                            );
                        }
                    }
                }
            }
            C::ContainerPut { container, item } => {
                if let (Some(i), Some(dest)) = (
                    o.inventory.iter().find(|i| i.item == item),
                    container_text(o, container),
                ) {
                    book.page("Put").task(
                        format!("Put {} in {dest}", item_text(i)),
                        T::Put(container),
                        item,
                        i.quantity,
                        i.facts.as_ref(),
                    )
                }
            }
            _ => {}
        }
    }
}

// 기존 토큰 검증을 통과한 뒤에도 이후 단계의 원 개체와 부위를 다시 검사한다.
fn gear_pages(book: &mut Book, g: &GameSession, o: &Observation) {
    use aihack_core::{action::GearAction as G, domain::item::EquipmentSlot as S};
    for (name, keys, help) in [
        (
            "Secondary",
            "reserve",
            "Ready a free weapon or clear the reserve · free",
        ),
        ("Swap", "swap", "Exchange primary and secondary · 1 turn"),
        (
            "Quiver",
            "quiver",
            "Reserve paid rocks or rune arrows · free",
        ),
        (
            "Fire",
            "fire",
            "One prepared unit · rune arrows require rune bow · 1 turn",
        ),
        ("Ring", "left right", "Choose a hand explicitly · 1 turn"),
        (
            "Takeoffall",
            "takeoffall",
            "Outer first · 1 turn per slot · Esc stops",
        ),
        (
            "Dress",
            "layers",
            "Remove cloak, wear body armor, restore cloak · Esc stops",
        ),
        (
            "Twoweapon",
            "twoweapon",
            "Two one-handed weapons · no shield · free",
        ),
    ] {
        book.add(name, keys, help, false);
    }
    if o.campaign.is_none() || o.player.paralysis_turns != 0 {
        return;
    }
    let inv = &g.world().inventory;
    if inv.equipped_shield.is_some() && crate::gear::two_handed(g.world(), inv.equipped_melee) {
        book.page("Equipment")
            .info("Legacy hand conflict · remove the shield or switch weapons.");
    }
    if inv.quiver.is_none() {
        book.page("Fire").info("Choose a stack with Quiver first.");
    }
    if inv.secondary.is_none() {
        book.page("Swap").info("Choose a secondary weapon first.");
    }
    if inv.equipped_melee.is_some() {
        book.page("Wield")
            .add("Empty hands · unwield".into(), Some(C::Gear(G::Unwield)), 1)
    }
    for i in &o.inventory {
        let id = i.item;
        let label = item_text(i);
        let facts = i.facts.as_ref();
        if inv.secondary == Some(id) {
            book.page("Equipment").item_row(
                format!(
                    "{} · {label}",
                    if inv.dual { "Off hand" } else { "Secondary" }
                ),
                None,
                0,
                facts,
            );
            book.page("Secondary").item_row(
                format!("Clear · {label}"),
                Some(C::Gear(G::Secondary(None))),
                1,
                facts,
            );
            book.page("Swap").item_row(
                format!("Swap to {label}"),
                Some(C::Gear(G::Swap)),
                1,
                facts,
            );
        } else if inv.quiver == Some(id) {
            book.page("Equipment")
                .item_row(format!("Quiver · {label}"), None, 0, facts);
            book.page("Quiver").item_row(
                format!("Clear · {label}"),
                Some(C::Gear(G::Quiver(None))),
                1,
                facts,
            );
            if !crate::gear::can_fire(g.world(), id) {
                book.page("Fire").info(if i.kind == ItemKind::RuneArrow {
                    "Wield a rune bow first."
                } else {
                    "Put away the rune bow first."
                });
                continue;
            }
            for direction in aihack_ai_contract::Direction::ALL {
                book.page("Fire").item_row(
                    format!("Fire {direction:?} · {label}"),
                    Some(C::Gear(G::Fire {
                        item: id,
                        direction,
                    })),
                    1,
                    facts,
                )
            }
        } else if i.equipped_slot.is_none() {
            if !i.unpaid && i.artifact_id.is_none() {
                if i.item_class == Some(ItemClass::Weapon) {
                    book.page("Secondary").item_row(
                        format!("Ready {label}"),
                        Some(C::Gear(G::Secondary(Some(id)))),
                        1,
                        facts,
                    )
                }
                if matches!(i.kind, ItemKind::Rock | ItemKind::RuneArrow) {
                    book.page("Quiver").item_row(
                        format!("Ready {label}"),
                        Some(C::Gear(G::Quiver(Some(id)))),
                        1,
                        facts,
                    )
                }
            }
            if i.item_class == Some(ItemClass::Ring) {
                for (hand, right) in [("Left", false), ("Right", true)] {
                    book.page("Ring").item_row(
                        format!("{hand} · {label}"),
                        Some(C::Gear(G::Ring { item: id, right })),
                        1,
                        facts,
                    )
                }
            }
            if let Some(cloak) = inv.equipped_cloak {
                if g.world()
                    .entities
                    .item_data(id)
                    .and_then(|d| d.effective_armor_slot())
                    == Some(S::Body)
                {
                    let page = book.page("Dress");
                    page.item_row(
                        format!("Wear under cloak · {label}"),
                        Some(C::TakeOff { slot: S::Cloak }),
                        1,
                        facts,
                    );
                    page.rows.last_mut().unwrap().rest =
                        vec![(id, C::Wear { item: id }), (cloak, C::Wear { item: cloak })];
                }
            }
        }
    }
    let mut slots = [
        S::Cloak,
        S::Shield,
        S::Gloves,
        S::Helm,
        S::Boots,
        S::Body,
        S::RightRing,
        S::LeftRing,
        S::Amulet,
    ]
    .into_iter()
    .filter_map(|slot| inv.equipped_in(slot).map(|id| (id, C::TakeOff { slot })));
    if let Some((_, first)) = slots.next() {
        let page = book.page("Takeoffall");
        let rest: Vec<_> = slots.collect();
        page.add(
            format!("Remove {} worn items · keep weapon", rest.len() + 1),
            Some(first),
            1,
        );
        page.rows.last_mut().unwrap().rest = rest;
    }
    if inv.secondary.is_some() && inv.equipped_melee.is_some() {
        if inv.equipped_shield.is_some() {
            book.page("Twoweapon").info("Remove the shield first.");
            return;
        }
        if [inv.equipped_melee, inv.secondary]
            .into_iter()
            .flatten()
            .any(|id| {
                g.world()
                    .entities
                    .item_data(id)
                    .is_none_or(|d| !crate::gear::one_hand(d.kind))
            })
        {
            book.page("Twoweapon")
                .info("Use two one-handed melee weapons.");
            return;
        }
        book.page("Twoweapon").add(
            if inv.dual {
                "Disable two-weapon combat"
            } else {
                "Enable two-weapon combat"
            }
            .into(),
            Some(C::Gear(G::Dual)),
            1,
        );
    } else {
        book.page("Twoweapon")
            .info("Choose a primary and a secondary weapon first.");
    }
}

fn interactions(book: &mut Book, g: &GameSession, o: &Observation) {
    use crate::systems::shop;
    use aihack_core::{
        action::Interaction as H,
        domain::tile::{DoorState, TileKind as K},
        ids::BranchId,
    };
    for (name, help) in [
        (
            "Order",
            "Shop counter · one item per turn · check the price",
        ),
        (
            "Force",
            "Paid pick-axe · locked door or chest · breakage and trap risk",
        ),
        (
            "Rub",
            "Unlit oil lamp · identify one paid item · 1 fuel and 1 turn",
        ),
        (
            "Untrap",
            "Paid lock pick · seen trap or chest · failure may hurt",
        ),
    ] {
        book.add(name, "", help, false);
    }
    if o.campaign.is_none() || o.player.paralysis_turns > 0 {
        return;
    }
    let order = book.page("Order");
    if o.visible_tiles
        .iter()
        .any(|t| t.visible && t.pos == o.player_pos && t.tile == K::Shop)
        && shop::is_on_shop(g.world())
    {
        let mut offers: Vec<_> = shop::ORDERS
            .iter()
            .map(|&k| (view::shop_label(o, k), k))
            .collect();
        offers.sort_by(|a, b| a.0.cmp(&b.0));
        for (label, kind) in offers {
            if shop::buy_price_for_world(g.world(), kind).is_ok_and(|p| p <= o.player.gold)
                && shop::can_attempt_buy(&o.inventory, kind)
            {
                order.add(label, Some(C::Buy { kind }), 1);
            } else {
                order.info(format!("{label} · check gold and space"));
            }
        }
    } else {
        order.info("Visit the shop counter to order.");
    }
    for direction in aihack_ai_contract::Direction::ALL {
        let pos = o.player_pos.offset(direction.delta());
        if o.visible_entities
            .iter()
            .any(|e| e.alive && e.pos == pos && matches!(e.kind, EntityKind::Monster(_)))
        {
            continue;
        }
        for (n, e) in o
            .visible_entities
            .iter()
            .filter(|e| {
                e.alive
                    && e.pos == pos
                    && !e.unpaid
                    && matches!(
                        e.kind,
                        EntityKind::Item(ItemKind::Rock | ItemKind::FoodRation)
                    )
            })
            .enumerate()
        {
            book.page("Kick").item_row(
                format!("Kick {direction:?} #{} · {}", n + 1, view::floor_label(e)),
                Some(C::Interact(H::KickItem {
                    item: e.entity,
                    direction,
                })),
                1,
                e.facts.as_ref(),
            );
        }
    }
    for i in o.inventory.iter().filter(|i| !i.unpaid) {
        let tool = i.item;
        if i.kind == ItemKind::OilLamp
            && !i.tool_active
            && i.facts.as_ref().and_then(|f| f.uses) != Some(0)
        {
            for j in o.inventory.iter().filter(|j| {
                j.item != tool && !j.unpaid && (!j.identified || !j.buc_known || !j.enchant_known)
            }) {
                book.page("Rub").item_row(
                    format!("Inspect {} with {} lamp", item_text(j), i.letter.0),
                    Some(C::Interact(H::Rub {
                        lamp: tool,
                        target: j.item,
                    })),
                    1,
                    j.facts.as_ref(),
                );
            }
        }
        if !matches!(i.kind, ItemKind::PickAxe | ItemKind::LockPick) {
            continue;
        }
        let force = i.kind == ItemKind::PickAxe;
        let page = book.page(if force { "Force" } else { "Untrap" });
        for direction in aihack_ai_contract::Direction::ALL {
            let pos = o.player_pos.offset(direction.delta());
            let tile = o
                .visible_tiles
                .iter()
                .find(|t| t.visible && t.pos == pos)
                .map(|t| t.tile);
            let command = match (force, tile) {
                (true, Some(K::Door(DoorState::Locked))) => H::ForceDoor { tool, direction },
                (false, Some(K::Trap(_))) if o.current_level.branch != BranchId::Sokoban => {
                    H::Untrap { tool, direction }
                }
                _ => continue,
            };
            page.item_row(
                format!("{direction:?} · {}", item_text(i)),
                Some(C::Interact(command)),
                1,
                i.facts.as_ref(),
            );
        }
        let mut row = |chest, name: String| {
            page.item_row(
                format!("{name} · {}", item_text(i)),
                Some(C::Interact(H::Chest { tool, chest, force })),
                1,
                i.facts.as_ref(),
            )
        };
        for j in o
            .inventory
            .iter()
            .filter(|j| j.kind == ItemKind::Chest && !j.unpaid && (!force || j.container_locked))
        {
            row(j.item, format!("Pack {}", item_text(j)));
        }
        for (idx, e) in view::floor_items(o).enumerate() {
            if matches!(e.kind, EntityKind::Item(ItemKind::Chest)) && !e.unpaid {
                row(e.entity, format!("Floor {}", view::floor_entry(idx, e)));
            }
        }
    }
    for (name, why) in [
        ("Force", "Need a pick-axe and a locked door or chest."),
        ("Rub", "Need a lamp with fuel and an unappraised item."),
        ("Untrap", "Need a lock pick and a visible trap or chest."),
    ] {
        let page = book.page(name);
        if page.rows.is_empty() {
            page.info(why);
        }
    }
}

impl GameSession {
    pub fn directory(&self, session: &str, rev: u64) -> Book {
        let mut book = Book {
            pages: vec![],
            max_picks: MAX_PICKS,
        };
        if self.run_state() != RunState::Playing {
            return book;
        }
        let o = self.observation();
        for &(name, keys, help) in INDEX {
            let bulk = o.campaign.is_some()
                && matches!(name, "Pickup" | "Drop" | "Put" | "Take" | "Tip" | "Settle");
            book.add(name, keys, help, bulk);
        }
        information(&mut book, self, &o);
        tasks(&mut book, self, &o, session, rev);
        gear_pages(&mut book, self, &o);
        interactions(&mut book, self, &o);
        book.add("Count", "&", "Map shortcut · Esc cancels", false)
            .info("On map: & then 1–99, Enter, direction / . / s");
        book.add("Redo", "^", "Map shortcut · once", false)
            .info("On map: ^ repeats the last eligible action if still valid.");
        let auto = book.add("Autopickup", "@", "Map shortcut · 1 turn per stack", false);
        if o.campaign.is_none() {
            auto.info("Unavailable outside campaign.")
        } else {
            auto.info(if self.auto_pickup {
                "ON · @ on map to disable"
            } else {
                "OFF · @ on map to enable"
            });
            auto.info("After walking, take safe paid stacks. Use , for skipped items.");
        }
        for (name, key, help) in [
            ("Run", ";r", "Straight ahead · auto pickup applies"),
            ("Runquiet", ";q", "Straight ahead · skip pickup"),
            ("Rush", ";u", "Stop at junctions and landmarks"),
            ("Go", ";g", "Continue straight at junctions"),
            (
                "Nopickup",
                ";n",
                "One step · no attack, swap, push or pickup",
            ),
            ("Fight", ";f", "Strike in place · empty air costs 1 turn"),
            (
                "Travel",
                ";t",
                "Enter x,y or click a known tile, then Enter",
            ),
        ] {
            book.add(name, key, "Map shortcut · Esc stops", false)
                .info(help);
        }
        journal::pages(&mut book, self, &o);
        for (name, help) in [
            (
                "Jump",
                "Knight / Monk · two visible steps · 10 nutrition · no Sokoban",
            ),
            (
                "Teleport",
                "Wizard or teleport control · 5 MP · no Sokoban or Planes",
            ),
            (
                "Sit",
                "Sit at a fountain or sink · recover HP and get muddy",
            ),
            ("Wipe", "Wipe mud from your face · other blindness remains"),
            (
                "Ride",
                "Adjacent tame pony + paid saddle · order here at a shop",
            ),
            (
                "Monster",
                "Wolf only · adjacent foes · howl costs 5 nutrition",
            ),
            ("Turn", "Knight / Priest · adjacent undead · 10 nutrition"),
        ] {
            book.add(name, "", help, false);
        }
        for (name, mut label, ability) in self.abilities(&o) {
            let facts = match ability {
                aihack_core::action::Ability::Ride { saddle, .. } => o
                    .inventory
                    .iter()
                    .find(|i| i.item == saddle)
                    .and_then(|i| i.facts.as_ref()),
                _ => None,
            };
            if let Some(f) = facts {
                append_facts(&mut label, f);
            }
            book.page(name).item_row(
                label,
                Some(C::Interact(aihack_core::action::Interaction::Special(
                    ability,
                ))),
                1,
                facts,
            );
        }
        let w = self.world();
        if o.campaign.is_some()
            && o.player.paralysis_turns == 0
            && crate::systems::shop::is_on_shop(w)
            && o.visible_tiles.iter().any(|t| {
                t.visible && t.pos == o.player_pos && t.tile == aihack_ai_contract::TileKind::Shop
            })
        {
            let kind = ItemKind::Saddle;
            let allowed = crate::systems::shop::buy_price_for_world(w, kind)
                .is_ok_and(|price| price <= o.player.gold)
                && crate::systems::shop::can_attempt_buy(&o.inventory, kind);
            book.page("Ride").add(
                format!("Order {}", view::shop_label(&o, kind)),
                allowed.then_some(C::Buy { kind }),
                1,
            );
        }
        if w.abilities.wolf > 0 {
            book.page("Monster")
                .info(format!("Wolf · {} turns remaining", w.abilities.wolf));
        }
        if w.abilities.face > 0 {
            book.page("Wipe")
                .info(format!("Muddy · {} turns remaining", w.abilities.face));
        }
        for name in "shell suspend exploremode wizard autopickup-exceptions".split_whitespace() {
            book.page("Unavailable")
                .info(format!("{name} · not supported"))
        }
        for page in &mut book.pages {
            if page.rows.is_empty() && o.player.paralysis_turns > 0 {
                page.help = "Paralyzed · wait for the effect to end.".into()
            }
            for (idx, row) in page.rows.iter_mut().enumerate() {
                if row.action.is_some() || row.editor.is_some() {
                    let mut hash = Sha256::new();
                    hash.update(session);
                    hash.update(rev.to_le_bytes());
                    hash.update(page.name.as_bytes());
                    hash.update((idx as u64).to_le_bytes());
                    hash.update(row.label.as_bytes());
                    // 128비트 공개 행 토큰으로 52행도 IPC 4096바이트 안에 담는다.
                    let token = format!("{:x}", hash.finalize())[..32].to_owned();
                    if let Some(editor) = &mut row.editor {
                        editor.token = token;
                    } else {
                        row.token = Some(token);
                    }
                }
            }
        }
        book
    }

    pub fn execute_directory(
        &mut self,
        session: &str,
        rev: u64,
        picks: &[Pick],
    ) -> Result<ResultInfo, &'static str> {
        self.execute_rows(session, rev, picks, |_, _, _, _| {})
    }
    fn execute_rows(
        &mut self,
        session: &str,
        rev: u64,
        picks: &[Pick],
        mut committed: impl FnMut(&Observation, C, &aihack_core::turn::TurnOutcome, &[(EntityId, C)]),
    ) -> Result<ResultInfo, &'static str> {
        let invalid = "InvalidChoice";
        if picks.is_empty() || picks.len() > MAX_PICKS {
            return Err(invalid);
        }
        let first = self.directory(session, rev);
        let mut plan = Vec::new();
        let mut used = std::collections::HashSet::new();
        let mut page_name = None;
        for pick in picks {
            let (page, row) = first
                .pages
                .iter()
                .find_map(|p| {
                    p.rows
                        .iter()
                        .find(|r| r.token.as_ref() == Some(&pick.token))
                        .map(|r| (p, r))
                })
                .ok_or(invalid)?;
            if (picks.len() > 1 && !page.bulk)
                || page_name.is_some_and(|name| name != page.name)
                || pick.amount == 0
                || pick.amount > row.limit
                || row.letter != pick.letter.is_some()
            {
                return Err(invalid);
            }
            page_name = Some(page.name.as_str());
            let action = row.action.ok_or(invalid)?;
            if let C::Manage { item, .. } = action {
                if !used.insert(item) {
                    return Err(invalid);
                }
            }
            plan.push((action, row.limit, pick, &row.rest));
        }
        let start = self.turn();
        let mut done = 0;
        let mut message = String::new();
        for (action, limit, pick, rest) in plan {
            if done > 0
                && !self
                    .directory(session, rev + done as u64)
                    .pages
                    .iter()
                    .any(|p| {
                        p.name == page_name.unwrap_or_default()
                            && p.rows
                                .iter()
                                .any(|r| r.action == Some(action) && r.limit == limit)
                    })
            {
                message = "Selection changed. Check the remaining items.".into();
                break;
            }
            let cmd = match action {
                C::Manage { task, item, .. } => {
                    let task = if let Some(ch) = pick.letter {
                        if !ch.is_ascii_alphabetic() {
                            return Err(invalid);
                        }
                        T::Letter(ch)
                    } else {
                        task
                    };
                    let amount = if matches!(task, T::Merge | T::Letter(_)) {
                        self.world
                            .entities
                            .get(item)
                            .and_then(|e| e.item_quantity())
                            .ok_or(invalid)?
                    } else {
                        pick.amount
                    };
                    C::Manage { task, item, amount }
                }
                other => other,
            };
            let before = self.observation();
            if !prepaid(&before, cmd) {
                return Err(invalid);
            }
            let result = self.submit(cmd);
            committed(&before, cmd, &result, rest);
            if !result.accepted {
                message = "Action declined. Check capacity, equipment and ownership.".into();
                break;
            }
            done += 1;
            if done == picks.len() {
                break;
            }
            let o = self.observation();
            if self.run_state() != RunState::Playing
                || o.current_level != before.current_level
                || o.player_pos != before.player_pos
                || o.player.hp < before.player.hp
                || o.player.paralysis_turns > 0
                || o.player.poison_turns > before.player.poison_turns
                || o.player.confused_turns > before.player.confused_turns
                || o.player.stunned_turns > before.player.stunned_turns
                || o.player.blind_turns > before.player.blind_turns
                || o.player.hunger <= 150
                || o.player.hallucination_turns > before.player.hallucination_turns
                || (super::overload(&o).is_some() && super::overload(&before).is_none())
                || o.visible_entities.iter().any(|e| {
                    e.faction == Some(aihack_ai_contract::Faction::Hostile)
                        && (o.player_pos.chebyshev_distance(e.pos) <= 1
                            || !before
                                .visible_entities
                                .iter()
                                .any(|old| old.entity == e.entity && old.faction == e.faction))
                })
                || result.events.iter().any(|e| {
                    matches!(
                        e,
                        aihack_ai_contract::GameEvent::Message {
                            priority: aihack_core::event::MessagePriority::Danger,
                            ..
                        } | aihack_ai_contract::GameEvent::AttackResolved { .. }
                    )
                })
            {
                message = "Stopped after a change in danger or position.".into();
                break;
            }
        }
        Ok(ResultInfo {
            done,
            requested: picks.len(),
            turns: self.turn() - start,
            message,
        })
    }
}

impl SessionAdapter {
    pub fn directory(&self, id: &str) -> Book {
        self.game.directory(id, self.revision)
    }
    pub fn execute_directory(
        &mut self,
        id: &str,
        picks: &[Pick],
    ) -> Result<ResultInfo, &'static str> {
        self.interrupt();
        let mut last = None;
        let mut info =
            self.game
                .execute_rows(id, self.revision, picks, |before, command, out, rest| {
                    if picks.len() == 1 {
                        last = Some((before.clone(), command, out.clone(), rest.to_vec()));
                    }
                })?;
        self.revision += info.done as u64;
        if let Some((before, command, out, rest)) = last {
            self.after_manual(&before, command, out.accepted && out.turn_advanced);
            self.remember(before.turn, command, &out);
            if !rest.is_empty() && out.accepted && out.turn_advanced {
                info.requested += rest.len();
                self.queue_gear(&before, command, rest);
                info.message = self.progress().message;
            }
        } else {
            self.flow = Default::default();
        }

        Ok(info)
    }
}
