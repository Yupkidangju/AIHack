use super::input::{item_observation_label, UiCommandCandidate as U};
use aihack_ai_contract::{
    CommandIntent as C, DipTarget, EngravingMethod, EngravingText, EntityId, ItemKind, Observation,
    SpellKind, WishChoice,
};
use ratatui::layout::Rect;

pub(super) const PAGE_SIZE: usize = 10;

fn number_key(index: usize) -> char {
    char::from(b"1234567890"[index % PAGE_SIZE])
}

pub(super) struct Entry {
    pub key: char,
    pub label: String,
    pub candidate: U,
}

enum MenuKind {
    List,
    Direction,
    Confirm,
}

pub(super) struct PlayMenu {
    kind: MenuKind,
    pub title: String,
    pub entries: Vec<Entry>,
    pub page: usize,
    details: Vec<String>,
}

impl PlayMenu {
    pub fn new(title: &str, entries: Vec<Entry>) -> Self {
        Self {
            kind: MenuKind::List,
            title: title.into(),
            entries,
            page: 0,
            details: Vec::new(),
        }
    }

    pub fn confirmation(title: &str, entries: Vec<Entry>) -> Self {
        Self {
            kind: MenuKind::Confirm,
            ..Self::new(title, entries)
        }
    }

    pub fn allows_followup(&self) -> bool {
        !matches!(self.kind, MenuKind::Confirm)
    }

    fn direction(title: &str, entries: Vec<Entry>) -> Self {
        Self {
            kind: MenuKind::Direction,
            ..Self::new(title, entries)
        }
    }

    pub fn is_direction(&self) -> bool {
        matches!(self.kind, MenuKind::Direction)
    }

    pub fn visible(&self) -> &[Entry] {
        let start = (self.page * PAGE_SIZE).min(self.entries.len());
        &self.entries[start..(start + PAGE_SIZE).min(self.entries.len())]
    }

    pub fn area(&self, width: u16, height: u16) -> Rect {
        let w = width.min(72);
        let h = ((self.visible().len() + self.details.len()) as u16 + 3).min(height);
        Rect::new((width - w) / 2, (height - h) / 2, w, h)
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines: Vec<_> = self
            .visible()
            .iter()
            .map(|entry| {
                if entry.key == ' ' {
                    format!("    {}", entry.label)
                } else {
                    format!("[{}] {}", entry.key, entry.label)
                }
            })
            .collect();
        if self.entries.is_empty() {
            lines.push("No available choices in this state.".into());
        } else if self.is_direction() {
            lines.push("Arrows / keypad 789 46 123 / ykulnjbh".into());
        } else {
            lines.push(format!(
                "Page {}/{}  [<] Prev [>] Next",
                self.page + 1,
                self.entries.len().div_ceil(PAGE_SIZE).max(1)
            ));
        }
        lines.extend(self.details.iter().cloned());
        lines.push("[Esc] Cancel / Close".into());
        lines
    }

    pub fn key(&self, key: char) -> Option<U> {
        match key {
            '<' => Some(U::MenuPage(false)),
            '>' => Some(U::MenuPage(true)),
            ' ' => None,
            _ => self
                .visible()
                .iter()
                .find(|entry| entry.key == key)
                .map(|entry| entry.candidate),
        }
    }

    pub fn click(&self, width: u16, height: u16, x: u16, y: u16) -> Option<U> {
        let area = self.area(width, height);
        if !super::rect_contains(area, x, y) {
            return None;
        }
        let row = y.checked_sub(area.y + 1)? as usize;
        if let Some(entry) = self.visible().get(row) {
            let column = usize::from(x - area.x);
            return (entry.key != ' ' && column < 4 + entry.label.chars().count())
                .then_some(entry.candidate);
        }
        if row == self.visible().len() {
            let line = &self.lines()[row];
            let column = usize::from(x - area.x);
            for (label, next) in [("[<] Prev", false), ("[>] Next", true)] {
                let start = line.find(label)?;
                if (start..start + label.len()).contains(&column) {
                    return Some(U::MenuPage(next));
                }
            }
            return None;
        }
        (row == self.visible().len() + self.details.len() + 1).then_some(U::CloseOverlay)
    }
}

fn belongs(command: C, key: char) -> bool {
    matches!(
        (key, command),
        ('o', C::Open(_))
            | ('c', C::Close(_))
            | ('K', C::Kick(_))
            | ('w', C::Wield { .. })
            | ('e', C::Wear { .. })
            | ('P', C::PutOn { .. })
            | ('q', C::Quaff { .. } | C::Drink)
            | ('f', C::Eat { .. })
            | ('d', C::Drop { .. })
            | ('t', C::Throw { .. })
            | ('z', C::Zap { .. } | C::Wish { .. })
            | ('r', C::Read { .. })
            | ('$', C::Buy { .. } | C::Sell { .. } | C::Pay)
            | ('O', C::Offer { .. })
            | ('Z', C::Cast { .. })
            | ('x', C::TakeOff { .. })
            | ('a', C::Apply { .. })
            | ('C', C::ContainerPut { .. } | C::ContainerTake { .. })
            | ('v', C::Dip { .. })
            | ('E', C::Engrave { .. })
            | ('V', C::Invoke { .. })
            | ('X', C::Enhance { .. })
            | ('m', C::Chat(_))
    )
}

fn item_of(command: C) -> Option<EntityId> {
    match command {
        C::Wield { item }
        | C::Wear { item }
        | C::PutOn { item }
        | C::Sell { item }
        | C::Offer { item }
        | C::Quaff { item }
        | C::Eat { item }
        | C::Drop { item }
        | C::Read { item }
        | C::Throw { item, .. }
        | C::Zap { item, .. }
        | C::Wish { item, .. }
        | C::Apply { item, .. }
        | C::Dip { item, .. }
        | C::Engrave {
            method: EngravingMethod::Item(item),
            ..
        }
        | C::Invoke { item } => Some(item),
        _ => None,
    }
}

// 현재 위치도 가능하더라도 방향 후보가 있으면 사용자가 대상을 정한다.
pub(super) fn apply_candidate(observation: &Observation, item: EntityId) -> Option<U> {
    let mut here = None;
    for &command in &observation.legal_actions {
        if let C::Apply {
            item: source,
            direction,
        } = command
        {
            if source != item {
                continue;
            }
            if direction.is_some() {
                return Some(U::ChooseItem { action: 'a', item });
            }
            here = Some(U::Command(command));
        }
    }
    here
}

pub(super) fn action_menu(
    observation: &Observation,
    key: char,
    selected: Option<EntityId>,
) -> PlayMenu {
    if key == ',' {
        let entries = observation
            .legal_actions
            .iter()
            .copied()
            .filter(|cmd| matches!(cmd, C::Pickup | C::PickupItem { .. }))
            .enumerate()
            .filter_map(|(i, c)| {
                Some(Entry {
                    key: number_key(i),
                    label: aihack_runtime::adapter::action_label(observation, c)?,
                    candidate: U::Command(c),
                })
            })
            .collect();
        return PlayMenu::new("Underfoot", entries);
    }
    let commands: Vec<_> = observation
        .legal_actions
        .iter()
        .copied()
        .filter(|command| belongs(*command, key))
        .collect();
    let mut entries = Vec::new();
    if key == 'z' {
        if let Some(wand) = selected {
            let is_wish_wand = observation
                .inventory
                .iter()
                .find(|i| i.item == wand)
                .is_some_and(|i| i.identified && i.kind == ItemKind::WandWishing);
            if is_wish_wand
                && commands
                    .iter()
                    .any(|c| matches!(c, C::Wish { item, .. } if *item == wand))
            {
                return wish_menu_from_obs(observation, wand);
            }
        }
    }
    if matches!(key, 'o' | 'c' | 'K' | 'm') || selected.is_some() {
        for command in commands {
            if selected.is_some() && item_of(command) != selected {
                continue;
            }
            if let C::Apply {
                direction: None, ..
            } = command
            {
                entries.push(Entry {
                    key: '.',
                    label: "Here (chest / lock)".into(),
                    candidate: U::Command(command),
                });
                continue;
            }
            let direction = match command {
                C::Open(d)
                | C::Close(d)
                | C::Kick(d)
                | C::Chat(d)
                | C::Throw { direction: d, .. }
                | C::Zap { direction: d, .. }
                | C::Apply {
                    direction: Some(d), ..
                } => d,
                _ => continue,
            };
            let key = super::input::DIRECTIONS
                .into_iter()
                .find(|(_, _, _, d)| *d == direction)
                .expect("direction binding")
                .0;
            // 벽이나 보이지 않는 방향의 후보는 성공 가능한 문 위치를 뜻하지 않는다.
            let target = observation.player_pos.offset(direction.delta());
            let uncertain = matches!(
                command,
                C::Open(_) | C::Close(_) | C::Kick(_) | C::Apply { .. }
            ) && !observation.visible_tiles.iter().any(|t| {
                t.visible
                    && t.pos == target
                    && !(matches!(command, C::Kick(_))
                        && t.tile == aihack_ai_contract::TileKind::Wall)
            });
            entries.push(Entry {
                key,
                label: if uncertain {
                    format!("Try {direction:?}")
                } else {
                    format!("{direction:?}")
                },
                candidate: U::Command(command),
            });
        }
        return PlayMenu::direction("Choose direction", entries);
    }
    if key == 'Z' {
        for (key_char, spell) in aihack_runtime::adapter::spell_bindings(observation) {
            let fail_pct = observation
                .campaign
                .as_ref()
                .and_then(|camp| {
                    camp.spell_failure_rates
                        .iter()
                        .find(|&&(s, _)| s == spell)
                        .map(|&(_, pct)| pct)
                })
                .unwrap_or(0);
            entries.push(Entry {
                key: key_char,
                label: spell_label(spell, spell.mana_cost(), fail_pct),
                candidate: if spell.is_directional() {
                    U::ChooseSpell(spell)
                } else {
                    U::Command(C::Cast {
                        spell,
                        direction: None,
                    })
                },
            });
        }
        return PlayMenu::new(
            &format!("Cast Spell (MP: {})", observation.player.mp),
            entries,
        );
    }
    if key == 'x' {
        let mut idx = 0usize;
        for command in &commands {
            if let C::TakeOff { slot } = *command {
                entries.push(Entry {
                    key: number_key(idx),
                    label: format!("Take off {}", slot.label()),
                    candidate: U::Command(*command),
                });
                idx += 1;
            }
        }
        return PlayMenu::new("Take off equipped", entries);
    }
    if key == '$' {
        if commands.contains(&C::Pay) {
            let current = observation.player.current_shop_debt;
            let total = observation.player.shop_debt;
            entries.push(Entry {
                key: if observation.inventory.iter().any(|i| i.letter.0 == 'P') {
                    '!'
                } else {
                    'P'
                },
                label: if current > 0 && total > current {
                    format!("Pay shop debt ({current}g; total {total}g)")
                } else if current > 0 {
                    format!("Pay shop debt ({current}g)")
                } else {
                    "Pay / Donate".into()
                },
                candidate: U::Command(C::Pay),
            });
        }
        let mut extra = Vec::new();
        let mut buy_index = 0usize;
        for command in &commands {
            if let C::Buy { kind } = command {
                // 기존 판매 문자와 페이지 경계를 유지한다.
                let (rows, key) = match kind {
                    ItemKind::RuneBow => (&mut extra, '+'),
                    ItemKind::RuneArrow => (&mut extra, '-'),
                    _ => {
                        let key = number_key(buy_index);
                        buy_index += 1;
                        (&mut entries, key)
                    }
                };
                rows.push(Entry {
                    key,
                    label: aihack_runtime::adapter::shop_label(observation, *kind),
                    candidate: U::Command(*command),
                });
            }
        }
        for item in &observation.inventory {
            if let Some(command) = commands.iter().find(|c| item_of(**c) == Some(item.item)) {
                entries.push(Entry {
                    key: item.letter.0,
                    label: format!("Sell {}", item_observation_label(item)),
                    candidate: U::Command(*command),
                });
            }
        }
        entries.extend(extra);
        return PlayMenu::new(
            &format!("Shop (Gold: {})", observation.player.gold),
            entries,
        );
    }
    if key == 'a' {
        for item in &observation.inventory {
            if let Some(candidate) = apply_candidate(observation, item.item) {
                entries.push(Entry {
                    key: item.letter.0,
                    label: item_observation_label(item),
                    candidate,
                });
            }
        }
        return PlayMenu::new("Apply tool", entries);
    }
    if key == 'C' {
        let mut containers = Vec::new();
        for command in &commands {
            let container = match *command {
                C::ContainerPut { container, .. } | C::ContainerTake { container, .. } => container,
                _ => continue,
            };
            if !containers.contains(&container) {
                containers.push(container);
            }
        }
        for (idx, container) in containers.into_iter().enumerate() {
            let label = observation
                .inventory
                .iter()
                .find(|item| item.item == container)
                .map(|item| {
                    format!(
                        "{} (inventory {})",
                        item_observation_label(item),
                        item.letter.0
                    )
                })
                .or_else(|| aihack_runtime::adapter::floor_target(observation, container))
                .unwrap_or_else(|| "Container (floor)".into());
            entries.push(Entry {
                key: number_key(idx),
                label,
                candidate: U::ChooseContainer(container),
            });
        }
        return PlayMenu::new("Loot container", entries);
    }
    if key == 'v' {
        for item in &observation.inventory {
            if commands
                .iter()
                .any(|c| matches!(c, C::Dip { item: i, .. } if *i == item.item))
            {
                entries.push(Entry {
                    key: item.letter.0,
                    label: item_observation_label(item),
                    candidate: U::ChooseDipSource(item.item),
                });
            }
        }
        return PlayMenu::new("Dip item", entries);
    }
    if key == 'E' {
        if commands.iter().any(|c| {
            matches!(
                c,
                C::Engrave {
                    method: EngravingMethod::Fingers,
                    ..
                }
            )
        }) {
            entries.push(Entry {
                key: '0',
                label: "Fingers (dust)".into(),
                candidate: U::ChooseEngraveMethod(EngravingMethod::Fingers),
            });
        }
        for item in &observation.inventory {
            if commands.iter().any(|c| {
                matches!(c, C::Engrave { method: EngravingMethod::Item(id), .. } if *id == item.item)
            }) {
                entries.push(Entry {
                    key: item.letter.0,
                    label: item_observation_label(item),
                    candidate: U::ChooseEngraveMethod(EngravingMethod::Item(item.item)),
                });
            }
        }
        return PlayMenu::new("Engrave with", entries);
    }
    if key == 'V' {
        for item in &observation.inventory {
            if let Some(command) = commands
                .iter()
                .find(|c| matches!(c, C::Invoke { item: id } if *id == item.item))
            {
                entries.push(Entry {
                    key: item.letter.0,
                    label: item_observation_label(item),
                    candidate: U::Command(*command),
                });
            }
        }
        let cd = observation
            .campaign
            .as_ref()
            .map(|c| c.artifact_invoke_cooldown)
            .unwrap_or(0);
        let title = if cd > 0 {
            format!("Invoke Artifact (Cooldown: {cd}t)")
        } else {
            "Invoke Artifact".to_string()
        };
        return PlayMenu::new(&title, entries);
    }
    if key == 'X' {
        if let Some(campaign) = &observation.campaign {
            for (idx, skill_obs) in campaign.skills.iter().enumerate() {
                let key_char = char::from(b'1' + idx as u8);
                let threshold = skill_obs.rank.practice_threshold();
                let next_name = skill_obs
                    .rank
                    .next()
                    .map(|r| r.display_name())
                    .unwrap_or("MAX");
                if skill_obs.ready
                    && observation.legal_actions.contains(&C::Enhance {
                        skill: skill_obs.category,
                    })
                {
                    entries.push(Entry {
                        key: key_char,
                        label: format!(
                            "{} [{} -> {}] READY!",
                            skill_obs.category.display_name(),
                            skill_obs.rank.display_name(),
                            next_name
                        ),
                        candidate: U::Command(C::Enhance {
                            skill: skill_obs.category,
                        }),
                    });
                } else {
                    entries.push(Entry {
                        key: ' ',
                        label: format!(
                            "{} [{} / cap {} | prac {}/{}]",
                            skill_obs.category.display_name(),
                            skill_obs.rank.display_name(),
                            skill_obs.cap.display_name(),
                            skill_obs.practice,
                            threshold
                        ),
                        candidate: U::CloseOverlay,
                    });
                }
            }
        }
        return PlayMenu::new("Skills (#enhance)", entries);
    }
    if key == 'q' && commands.contains(&C::Drink) {
        entries.push(Entry {
            key: '0',
            label: "Drink from fountain/sink".into(),
            candidate: U::Command(C::Drink),
        });
    }
    for item in &observation.inventory {
        if let Some(command) = commands.iter().find(|c| item_of(**c) == Some(item.item)) {
            entries.push(Entry {
                key: item.letter.0,
                label: item_observation_label(item),
                candidate: if key == 'z' && item.identified && item.kind == ItemKind::WandWishing {
                    U::ChooseWish(item.item)
                } else if matches!(key, 't' | 'z') {
                    U::ChooseItem {
                        action: key,
                        item: item.item,
                    }
                } else if key == 'r' && can_prompt_identify(observation, item.item) {
                    U::ChooseIdentifyTarget(item.item)
                } else {
                    U::Command(*command)
                },
            });
        }
    }
    PlayMenu::new(&format!("Choose item [{key}]"), entries)
}

pub(super) fn spell_direction_menu(observation: &Observation, spell: SpellKind) -> PlayMenu {
    let entries = super::input::DIRECTIONS
        .into_iter()
        .filter_map(|(key, _, _, direction)| {
            let command = C::Cast {
                spell,
                direction: Some(direction),
            };
            observation.legal_actions.contains(&command).then(|| Entry {
                key,
                label: format!("{direction:?}"),
                candidate: U::Command(command),
            })
        })
        .collect();
    PlayMenu::direction("Cast direction", entries)
}

pub(super) fn container_menu(observation: &Observation, container: EntityId) -> PlayMenu {
    let mut entries = Vec::new();
    let take_items: Vec<_> = observation
        .container_items
        .iter()
        .filter(|ci| {
            ci.container == container
                && observation.legal_actions.contains(&C::ContainerTake {
                    container,
                    item: ci.item,
                })
        })
        .collect();
    for (idx, ci) in take_items.into_iter().enumerate() {
        let qty = if ci.quantity > 1 {
            format!("{}x ", ci.quantity)
        } else {
            String::new()
        };
        let tags = ci
            .facts
            .as_ref()
            .map(|f| super::input::fact_tags(f).join(" "))
            .unwrap_or_default();
        entries.push(Entry {
            key: number_key(idx),
            label: format!("Take {qty}{} {tags}", ci.name),
            candidate: U::Command(C::ContainerTake {
                container,
                item: ci.item,
            }),
        });
    }
    for item in &observation.inventory {
        let cmd = C::ContainerPut {
            container,
            item: item.item,
        };
        if observation.legal_actions.contains(&cmd) {
            entries.push(Entry {
                key: item.letter.0,
                label: format!("Put {}", item_observation_label(item)),
                candidate: U::Command(cmd),
            });
        }
    }
    PlayMenu::new("Container (#loot)", entries)
}

pub(super) fn dip_target_menu(observation: &Observation, source: EntityId) -> PlayMenu {
    let mut entries = Vec::new();
    let tile_cmd = C::Dip {
        item: source,
        target: DipTarget::Tile,
    };
    if observation.legal_actions.contains(&tile_cmd) {
        entries.push(Entry {
            key: '0',
            label: "Current tile (fountain/sink/water/altar)".into(),
            candidate: U::Command(tile_cmd),
        });
    }
    for item in &observation.inventory {
        let cmd = C::Dip {
            item: source,
            target: DipTarget::Item(item.item),
        };
        if observation.legal_actions.contains(&cmd) {
            entries.push(Entry {
                key: item.letter.0,
                label: format!("Into {}", item_observation_label(item)),
                candidate: U::Command(cmd),
            });
        }
    }
    PlayMenu::new("Dip into", entries)
}

pub(super) fn engrave_text_menu(observation: &Observation, method: EngravingMethod) -> PlayMenu {
    let entries = [
        ('e', "Elbereth", EngravingText::Elbereth),
        ('w', "Beware!", EngravingText::Warning),
        ('s', "Safe", EngravingText::Safe),
        ('x', "X", EngravingText::XMark),
    ]
    .into_iter()
    .filter_map(|(key, label, text)| {
        let cmd = C::Engrave { method, text };
        observation.legal_actions.contains(&cmd).then(|| Entry {
            key,
            label: label.into(),
            candidate: U::Command(cmd),
        })
    })
    .collect();
    PlayMenu::new("Engrave text", entries)
}

pub(super) fn can_prompt_identify(observation: &Observation, scroll: EntityId) -> bool {
    let is_identified_scroll = observation.inventory.iter().any(|item| {
        item.item == scroll
            && item.kind == crate::domain::item::ItemKind::ScrollIdentify
            && item.identified
    });
    is_identified_scroll
        && observation
            .legal_actions
            .iter()
            .any(|c| matches!(c, C::Identify { scroll: s, .. } if *s == scroll))
}

pub(super) fn identify_target_menu(observation: &Observation, scroll: EntityId) -> PlayMenu {
    let entries = observation
        .inventory
        .iter()
        .filter_map(|item| {
            let command = C::Identify {
                scroll,
                target: item.item,
            };
            observation.legal_actions.contains(&command).then(|| Entry {
                key: item.letter.0,
                label: item_observation_label(item),
                candidate: U::Command(command),
            })
        })
        .collect();
    PlayMenu::new("Identify item", entries)
}

fn spell_label(spell: SpellKind, cost: i16, fail_pct: u8) -> String {
    format!("{} (MP {cost}, fail {fail_pct}%)", spell.display_name())
}

pub(super) fn wish_menu_from_obs(observation: &Observation, wand: EntityId) -> PlayMenu {
    let entries = observation
        .legal_actions
        .iter()
        .copied()
        .filter_map(|c| match c {
            C::Wish { item, wish } if item == wand => Some((c, wish)),
            _ => None,
        })
        .enumerate()
        .map(|(idx, (command, wish))| Entry {
            key: number_key(idx),
            label: wish_label(wish),
            candidate: U::Command(command),
        })
        .collect();
    PlayMenu::new("Make a Wish", entries)
}

fn wish_label(wish: WishChoice) -> String {
    match wish {
        WishChoice::Item {
            kind,
            blessed,
            enchant,
        } => {
            let b_str = if blessed { "blessed " } else { "" };
            let e_str = if enchant != 0 {
                format!("{enchant:+} ")
            } else {
                String::new()
            };
            format!("{e_str}{b_str}{kind:?}")
        }
        WishChoice::ArtifactExcalibur => "Excalibur".to_string(),
        WishChoice::ArtifactSunsword => "Sunsword".to_string(),
        WishChoice::ArtifactMagicbane => "Magicbane".to_string(),
        WishChoice::ArtifactCleaver => "Cleaver".to_string(),
        WishChoice::ArtifactStormbringer => "Stormbringer".to_string(),
        WishChoice::ArtifactSting => "Sting".to_string(),
    }
}

pub(super) fn inventory_menu(observation: &Observation) -> PlayMenu {
    PlayMenu::new(
        "INVENTORY",
        observation
            .inventory
            .iter()
            .map(|item| Entry {
                key: item.letter.0,
                label: item_observation_label(item),
                candidate: U::ChooseItem {
                    action: 'i',
                    item: item.item,
                },
            })
            .collect(),
    )
}

pub(super) fn item_menu(observation: &Observation, item: EntityId) -> PlayMenu {
    let mut entries: Vec<_> = [
        ('w', "Wield"),
        ('e', "Wear"),
        ('P', "Put on"),
        ('q', "Quaff"),
        ('f', "Eat"),
        ('r', "Read"),
        ('d', "Drop"),
        ('t', "Throw"),
        ('z', "Zap"),
        ('a', "Apply"),
        ('v', "Dip"),
        ('E', "Engrave"),
        ('V', "Invoke"),
        ('$', "Sell"),
        ('O', "Offer"),
    ]
    .into_iter()
    .filter_map(|(key, label)| {
        let command = observation
            .legal_actions
            .iter()
            .copied()
            .find(|c| item_of(*c) == Some(item) && belongs(*c, key))?;
        Some(Entry {
            key,
            label: label.into(),
            candidate: if key == 'z'
                && observation
                    .inventory
                    .iter()
                    .find(|i| i.item == item)
                    .is_some_and(|i| i.identified && i.kind == ItemKind::WandWishing)
            {
                U::ChooseWish(item)
            } else if key == 'a' {
                apply_candidate(observation, item)?
            } else if matches!(key, 't' | 'z') {
                U::ChooseItem { action: key, item }
            } else if key == 'v' {
                U::ChooseDipSource(item)
            } else if key == 'E' {
                U::ChooseEngraveMethod(EngravingMethod::Item(item))
            } else if key == 'r' && can_prompt_identify(observation, item) {
                U::ChooseIdentifyTarget(item)
            } else {
                U::Command(command)
            },
        })
    })
    .collect();
    if observation.legal_actions.iter().any(|c| {
        matches!(
            c,
            C::ContainerPut { container, .. } | C::ContainerTake { container, .. }
                if *container == item
        )
    }) {
        entries.push(Entry {
            key: 'C',
            label: "Loot container".into(),
            candidate: U::ChooseContainer(item),
        });
    }
    if let Some(inv_item) = observation.inventory.iter().find(|i| i.item == item) {
        if let Some(slot) = inv_item.equipped_slot {
            let take_off = C::TakeOff { slot };
            if slot != aihack_ai_contract::EquipmentSlot::Melee
                && observation.legal_actions.contains(&take_off)
            {
                entries.push(Entry {
                    key: 'x',
                    label: "Take off".into(),
                    candidate: U::Command(take_off),
                });
            }
        }
    }
    let mut menu = PlayMenu::new("Item action", entries);
    if let Some(inv) = observation.inventory.iter().find(|i| i.item == item) {
        if let Some(facts) = &inv.facts {
            menu.details.push(format!(
                "{} x{} {}",
                inv.letter.0,
                inv.quantity,
                super::input::item_name(inv)
            ));
            menu.details.extend(super::input::bill_tag(facts));
            menu.details.push(super::input::fact_tags(facts).join(" "));
        }
    }
    menu
}

pub(super) fn commands_menu(observation: &Observation, llm_enabled: bool) -> PlayMenu {
    let mut entries: Vec<_> = [
        ('s', "Search", C::Search),
        (',', "Pickup", C::Pickup),
        ('p', "Pray", C::Pray),
        ('T', "Remove ring", C::RemoveRing),
        ('D', "Descend", C::Descend),
        ('U', "Ascend", C::Ascend),
        ('g', "Drink", C::Drink),
        ('!', "Pay / Donate", C::Pay),
        ('.', "Wait", C::Wait),
    ]
    .into_iter()
    .filter(|(_, _, c)| *c == C::Pray || observation.legal_actions.contains(c))
    .map(|(key, label, c)| Entry {
        key: if observation.legal_actions.contains(&c) {
            key
        } else {
            ' '
        },
        label: if c == C::Pray {
            aihack_runtime::adapter::prayer_status(observation)
        } else {
            label.into()
        },
        candidate: if c == C::Pickup {
            super::input::key_to_candidate(key, observation).unwrap_or(U::CloseOverlay)
        } else {
            U::Command(c)
        },
    })
    .collect();
    if observation.legal_actions.contains(&C::EnterBranch) {
        let label = match (
            observation
                .campaign
                .as_ref()
                .is_some_and(|c| c.on_magic_portal),
            observation.current_level.branch,
            observation.current_level.depth,
        ) {
            (true, _, _) => "Enter Magic Portal",
            (_, aihack_ai_contract::BranchId::Main, 3) => "Enter Mines",
            (_, aihack_ai_contract::BranchId::Main, 4) => "Enter Sokoban",
            (_, aihack_ai_contract::BranchId::Main, 5) => "Enter Quest",
            (_, aihack_ai_contract::BranchId::Main, 6) => "Enter Gehennom",
            _ => "Enter Branch",
        };
        entries.push(Entry {
            key: 'B',
            label: label.into(),
            candidate: U::Command(C::EnterBranch),
        });
    }
    for (key, label) in [
        ('o', "Open"),
        ('c', "Close"),
        ('K', "Kick"),
        ('q', "Quaff"),
        ('d', "Drop"),
        ('t', "Throw"),
        ('z', "Zap"),
        ('w', "Wield"),
        ('e', "Wear"),
        ('P', "Put on"),
        ('x', "Take off"),
        ('f', "Eat"),
        ('r', "Read"),
        ('$', "Shop"),
        ('Z', "Cast"),
        ('O', "Offer"),
        ('a', "Apply"),
        ('C', "Container"),
        ('v', "Dip"),
        ('E', "Engrave"),
        ('V', "Invoke"),
        ('X', "Enhance"),
        ('m', "Chat"),
    ] {
        if observation.legal_actions.iter().any(|&c| belongs(c, key))
            || (key == 'X' && observation.campaign.is_some())
        {
            entries.push(Entry {
                key,
                label: label.into(),
                candidate: U::BeginAction(key),
            });
        }
    }
    for (key, label, candidate) in [
        ('i', "Inventory", U::Command(C::ShowInventory)),
        ('S', "Save", U::Save),
        ('L', "Load", U::Load),
        ('Q', "Quit", U::Quit),
        ('G', "Narrative", U::LlmNarrative),
        ('A', "Suggestion", U::LlmSuggest),
        ('J', "Judge", U::LlmJudge),
        ('F', "Debug", U::ToggleDebug),
    ] {
        if (key == 'i' && !observation.legal_actions.contains(&C::ShowInventory))
            || (!llm_enabled && matches!(key, 'G' | 'A' | 'J'))
        {
            continue;
        }
        entries.push(Entry {
            key,
            label: label.into(),
            candidate,
        });
    }
    entries.push(Entry {
        key: 'M',
        label: "Messages".into(),
        candidate: U::ShowMessages,
    });
    PlayMenu::new("COMMANDS", entries)
}

// 최소 60열에서 단축키 4칸을 남긴다. 줄을 나눈 뒤 페이지와 클릭 좌표를 함께 계산한다.
pub(super) fn history(obs: &Observation) -> PlayMenu {
    let mut entries = Vec::new();
    for (i, index) in (0..obs.last_events.len()).rev().enumerate() {
        let text = aihack_runtime::adapter::history_line(obs, index);
        let mut rest = text.as_str();
        let mut key = char::from(b'0' + i as u8);
        loop {
            let end = rest
                .char_indices()
                .nth(56)
                .map_or(rest.len(), |(limit, _)| {
                    if rest[limit..].starts_with(' ') {
                        limit
                    } else {
                        rest[..limit].rfind(' ').filter(|n| *n > 0).unwrap_or(limit)
                    }
                });
            entries.push(Entry {
                key,
                label: rest[..end].to_owned(),
                candidate: U::CloseOverlay,
            });
            rest = rest[end..].trim_start();
            if rest.is_empty() {
                break;
            }
            key = ' ';
        }
    }
    for condition in aihack_runtime::adapter::Hud::project(obs).conditions {
        entries.push(Entry {
            key: ' ',
            label: format!("Now: {}", condition.label),
            candidate: U::CloseOverlay,
        });
    }
    PlayMenu::new("Recent messages", entries)
}
