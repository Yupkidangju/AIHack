use crate::core::{observation::ItemObservation, CommandIntent, Direction, Observation, Pos};
use crossterm::event::KeyCode;
use ratatui::layout::Rect;

use super::{layout::TuiLayout, viewport::Viewport};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiPanel {
    Map,
    Status,
    Inspect,
    Log,
    Command,
    Debug,
    Inventory,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InspectPresentation {
    Inventory,
    Hover,
    Decision,
}

pub fn inspect_presentation(
    hovered: Option<Pos>,
    decision_lines: &[String],
) -> InspectPresentation {
    if hovered.is_some() {
        InspectPresentation::Hover
    } else if decision_lines.is_empty() {
        InspectPresentation::Inventory
    } else {
        InspectPresentation::Decision
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiInputEvent {
    Key(CommandIntent),
    MouseHover { column: u16, row: u16 },
    MouseClick { column: u16, row: u16 },
    FocusPanel(UiPanel),
    SaveRequest,
    LoadRequest,
    Quit,
}

/// TUI 화면 전환과 명령 후보다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiCommandCandidate {
    BeginAction(char),
    ChooseItem {
        action: char,
        item: aihack_ai_contract::EntityId,
    },
    ChooseSpell(aihack_ai_contract::SpellKind),
    ChooseWish(aihack_ai_contract::EntityId),
    ChooseIdentifyTarget(aihack_ai_contract::EntityId),
    ChooseContainer(aihack_ai_contract::EntityId),
    ChooseDipSource(aihack_ai_contract::EntityId),
    ChooseEngraveMethod(aihack_ai_contract::EngravingMethod),
    MenuPage(bool),
    ConfirmQuit,
    OpenCommands,
    ShowMessages,
    Command(CommandIntent),
    Inspect(Pos),
    Focus(UiPanel),
    Save,
    Load,
    Quit,
    /// Game Over에서 새 게임을 시작한다.
    NewRun,
    CloseOverlay,
    BackToTitle,
    CreationCycleRole(bool),
    CreationCycleRace,
    CreationCycleAlignment,
    InventoryLetter(char),
    FocusNext,
    FocusPrevious,
    ToggleDebug,
    /// 표시 전용 LLM 결과를 제거하며 core command는 생성하지 않는다.
    DismissLlmResult,
    LlmNarrative,
    LlmSuggest,
    LlmJudge,
    LlmApply,
    LlmRetry,
    LlmInput(char),
    LlmBackspace,
    LlmSubmitInput,
    LlmCancelInput,
}

pub fn creation_role_for_key(ch: char) -> Option<aihack_ai_contract::Role> {
    use aihack_ai_contract::Role;
    match ch {
        '1'..='9' => Some(Role::ALL[(ch as usize) - ('1' as usize)]),
        'b' | 'B' => Some(Role::Barbarian),
        'g' | 'G' => Some(Role::Ranger),
        'm' | 'M' => Some(Role::Monk),
        'k' | 'K' => Some(Role::Archeologist),
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelCta {
    pub label: String,
    pub candidate: Option<UiCommandCandidate>,
}

pub fn command_panel_ctas(observation: &Observation) -> Vec<PanelCta> {
    let open_candidate = key_to_candidate('o', observation);
    vec![
        PanelCta {
            label: "[i] Inventory".to_string(),
            candidate: key_to_candidate('i', observation),
        },
        PanelCta {
            label: "[. ] Wait".to_string(),
            candidate: observation
                .legal_actions
                .contains(&CommandIntent::Wait)
                .then_some(UiCommandCandidate::Command(CommandIntent::Wait)),
        },
        PanelCta {
            label: if open_candidate.is_some() {
                "[o] Open".to_string()
            } else {
                "[o] Open*".to_string()
            },
            candidate: open_candidate,
        },
        PanelCta {
            label: "[?] All".to_string(),
            candidate: Some(UiCommandCandidate::OpenCommands),
        },
        PanelCta {
            label: "[hover] Inspect".to_string(),
            candidate: Some(UiCommandCandidate::Focus(UiPanel::Inspect)),
        },
    ]
}

pub fn inventory_panel_ctas(observation: &Observation) -> Vec<PanelCta> {
    observation
        .inventory
        .iter()
        .map(|item| {
            let slot = item
                .equipped_slot
                .filter(|_| item.facts.is_none())
                .map(|slot| format!(" {:?}", slot))
                .unwrap_or_default();
            let identified = if item.identified { "" } else { " ?" };
            let label = format!(
                "{} {}{}{}",
                item.letter.0,
                item_observation_label(item),
                slot,
                identified
            );
            let candidate = if super::play_menu::can_prompt_identify(observation, item.item) {
                Some(UiCommandCandidate::ChooseIdentifyTarget(item.item))
            } else if let Some(candidate) =
                super::play_menu::apply_candidate(observation, item.item)
            {
                Some(candidate)
            } else {
                primary_inventory_command(item)
                    .filter(|intent| observation.legal_actions.contains(intent))
                    .map(UiCommandCandidate::Command)
            };
            PanelCta { label, candidate }
        })
        .collect()
}

// 방향 입력을 받는 화면에서만 숫자와 탐색 키를 문자 방향으로 해석한다.
pub(super) const DIRECTIONS: [(char, char, KeyCode, Direction); 8] = [
    ('y', '7', KeyCode::Home, Direction::NorthWest),
    ('k', '8', KeyCode::Up, Direction::North),
    ('u', '9', KeyCode::PageUp, Direction::NorthEast),
    ('l', '6', KeyCode::Right, Direction::East),
    ('n', '3', KeyCode::PageDown, Direction::SouthEast),
    ('j', '2', KeyCode::Down, Direction::South),
    ('b', '1', KeyCode::End, Direction::SouthWest),
    ('h', '4', KeyCode::Left, Direction::West),
];

pub(super) fn direction_key(code: KeyCode) -> Option<(char, Direction)> {
    DIRECTIONS
        .into_iter()
        .find_map(|(letter, digit, nav, direction)| {
            (code == nav || code == KeyCode::Char(digit) || code == KeyCode::Char(letter))
                .then_some((letter, direction))
        })
}

// 직접 명령은 키와 비활성 안내를 함께 관리한다. 메뉴 물건 문자는 이 표를 사용하지 않는다.
const DIRECT_COMMANDS: &[(char, CommandIntent, &str)] = &[
    ('.', CommandIntent::Wait, "Wait unavailable."),
    ('s', CommandIntent::Search, "Search unavailable."),
    (',', CommandIntent::Pickup, "Pickup unavailable here."),
    ('i', CommandIntent::ShowInventory, "Inventory unavailable."),
    ('>', CommandIntent::Descend, "Descend unavailable here."),
    ('<', CommandIntent::Ascend, "Ascend unavailable here."),
    ('p', CommandIntent::Pray, "Prayer unavailable now."),
    (
        'B',
        CommandIntent::EnterBranch,
        "Branch entry unavailable here.",
    ),
    ('T', CommandIntent::RemoveRing, "Remove ring unavailable."),
    (
        'g',
        CommandIntent::Drink,
        "Drink unavailable here. Use q for potions.",
    ),
    ('D', CommandIntent::Pay, "Pay unavailable here."),
];

pub(super) fn unavailable_notice(code: KeyCode) -> Option<&'static str> {
    if direction_key(code).is_some() {
        return Some("Move unavailable in that direction.");
    }
    let KeyCode::Char(key) = code else {
        return None;
    };
    let key = if key == '5' { '.' } else { key };
    DIRECT_COMMANDS
        .iter()
        .find(|(binding, _, _)| *binding == key)
        .map(|(_, _, notice)| *notice)
}

pub fn keyboard_baseline() -> Vec<(char, UiInputEvent)> {
    let mut keys: Vec<_> = DIRECTIONS
        .into_iter()
        .map(|(letter, _, _, direction)| {
            (letter, UiInputEvent::Key(CommandIntent::Move(direction)))
        })
        .collect();
    keys.extend(
        DIRECT_COMMANDS
            .iter()
            .map(|&(key, intent, _)| (key, UiInputEvent::Key(intent))),
    );
    keys.extend([
        ('S', UiInputEvent::SaveRequest),
        ('L', UiInputEvent::LoadRequest),
        ('Q', UiInputEvent::Quit),
    ]);
    keys
}

pub fn key_to_candidate(key: char, observation: &Observation) -> Option<UiCommandCandidate> {
    if matches!(
        key,
        'o' | 'c'
            | 'K'
            | 'w'
            | 'e'
            | 'P'
            | 'q'
            | 'f'
            | 'd'
            | 't'
            | 'z'
            | 'r'
            | '$'
            | 'Z'
            | 'O'
            | 'x'
            | 'a'
            | 'C'
            | 'v'
            | 'E'
            | 'V'
            | 'X'
            | 'm'
    ) {
        return Some(UiCommandCandidate::BeginAction(key));
    }
    if key == 'Q' {
        return Some(UiCommandCandidate::Quit);
    }
    if key == '?' {
        return Some(UiCommandCandidate::OpenCommands);
    }
    if key == 'M' {
        return Some(UiCommandCandidate::ShowMessages);
    }
    let llm_candidate = match key {
        'G' => Some(UiCommandCandidate::LlmNarrative),
        'A' => Some(UiCommandCandidate::LlmSuggest),
        'J' => Some(UiCommandCandidate::LlmJudge),
        'Y' => Some(UiCommandCandidate::LlmApply),
        'N' => Some(UiCommandCandidate::DismissLlmResult),
        'R' => Some(UiCommandCandidate::LlmRetry),
        _ => None,
    };
    if llm_candidate.is_some() {
        return llm_candidate;
    }

    if key == ','
        && observation
            .legal_actions
            .iter()
            .any(|c| matches!(c, CommandIntent::PickupItem { .. }))
    {
        return Some(UiCommandCandidate::BeginAction(','));
    }
    let command_candidate = |intent: CommandIntent| {
        observation
            .legal_actions
            .contains(&intent)
            .then_some(UiCommandCandidate::Command(intent))
    };

    let key = match key {
        '5' => '.',
        digit @ '1'..='9' => direction_key(KeyCode::Char(digit))?.0,
        other => other,
    };
    let base = keyboard_baseline()
        .into_iter()
        .find(|(candidate, _)| *candidate == key)
        .and_then(|(_, event)| match event {
            UiInputEvent::Key(intent) => command_candidate(intent),
            UiInputEvent::SaveRequest => Some(UiCommandCandidate::Save),
            UiInputEvent::LoadRequest => Some(UiCommandCandidate::Load),
            UiInputEvent::Quit => Some(UiCommandCandidate::Quit),
            _ => unreachable!("keyboard baseline only emits key/save/load/quit"),
        });
    if base.is_some() {
        return base;
    }

    None
}

pub fn map_mouse_event(
    event: UiInputEvent,
    layout: TuiLayout,
    viewport: Viewport,
    observation: &Observation,
    inspect_presentation: InspectPresentation,
) -> Option<UiCommandCandidate> {
    match event {
        UiInputEvent::MouseHover { column, row } => viewport
            .terminal_to_world(column, row, layout.map)
            .map(UiCommandCandidate::Inspect),
        UiInputEvent::MouseClick { column, row } => {
            if let Some(pos) = viewport.terminal_to_world(column, row, layout.map) {
                let player = viewport.player_pos;
                if pos == player
                    && observation.run_state == aihack_ai_contract::RunStateSummary::Playing
                {
                    return key_to_candidate('.', observation);
                }
                let dx = pos.x - player.x;
                let dy = pos.y - player.y;
                direction_from_delta(dx, dy)
                    .map(|direction| UiCommandCandidate::Command(CommandIntent::Move(direction)))
                    .or(Some(UiCommandCandidate::Inspect(pos)))
            } else if contains(layout.inspect, column, row) {
                inspect_panel_click_candidate(
                    layout.inspect,
                    column,
                    row,
                    observation,
                    inspect_presentation,
                )
                .or(Some(UiCommandCandidate::Focus(UiPanel::Inspect)))
            } else if contains(layout.status, column, row) {
                Some(UiCommandCandidate::Focus(UiPanel::Status))
            } else if contains(layout.command, column, row) {
                command_panel_click_candidate(layout.command, column, row, observation)
                    .or(Some(UiCommandCandidate::Focus(UiPanel::Command)))
            } else {
                None
            }
        }
        UiInputEvent::FocusPanel(panel) => Some(UiCommandCandidate::Focus(panel)),
        UiInputEvent::SaveRequest => Some(UiCommandCandidate::Save),
        UiInputEvent::LoadRequest => Some(UiCommandCandidate::Load),
        UiInputEvent::Quit => Some(UiCommandCandidate::Quit),
        UiInputEvent::Key(intent) => Some(UiCommandCandidate::Command(intent)),
    }
}

pub fn llm_footer_click_candidate(
    command: Rect,
    column: u16,
    row: u16,
    footer: &str,
) -> Option<UiCommandCandidate> {
    if row != command.y.saturating_add(2) || column < command.x {
        return None;
    }
    let offset = column.saturating_sub(command.x) as usize;
    [
        ("[G] Narrative", UiCommandCandidate::LlmNarrative),
        ("[A] Suggest", UiCommandCandidate::LlmSuggest),
        ("[J] Judge", UiCommandCandidate::LlmJudge),
        ("[Y] Apply", UiCommandCandidate::LlmApply),
        ("[N] Dismiss", UiCommandCandidate::DismissLlmResult),
        ("[R] Retry", UiCommandCandidate::LlmRetry),
    ]
    .into_iter()
    .find_map(|(label, candidate)| {
        footer.match_indices(label).find_map(|(start, _)| {
            (offset >= start && offset < start + label.len()).then_some(candidate)
        })
    })
}

fn contains(rect: Rect, column: u16, row: u16) -> bool {
    column >= rect.x && column < rect.x + rect.width && row >= rect.y && row < rect.y + rect.height
}

fn inspect_panel_click_candidate(
    inspect: Rect,
    column: u16,
    row: u16,
    observation: &Observation,
    presentation: InspectPresentation,
) -> Option<UiCommandCandidate> {
    if presentation != InspectPresentation::Inventory {
        return None;
    }
    let row_index = row.checked_sub(inspect.y + 1)? as usize;
    let offset = column.checked_sub(inspect.x)? as usize;
    let cta = inventory_panel_ctas(observation).get(row_index)?.clone();
    (offset < cta.label.chars().count())
        .then_some(cta.candidate)
        .flatten()
}

fn command_panel_click_candidate(
    command: Rect,
    column: u16,
    row: u16,
    observation: &Observation,
) -> Option<UiCommandCandidate> {
    if row != command.y.saturating_add(1) {
        return None;
    }
    let offset = column.checked_sub(command.x)? as usize;
    let mut start = 0usize;
    for cta in command_panel_ctas(observation) {
        let end = start + cta.label.chars().count();
        if (start..end).contains(&offset) {
            return cta.candidate;
        }
        start = end + 1;
    }
    None
}

fn primary_inventory_command(item: &ItemObservation) -> Option<CommandIntent> {
    match item
        .item_class
        .or_else(|| aihack_runtime::item_class(item.kind))
    {
        Some(aihack_ai_contract::ItemClass::Weapon) => {
            Some(CommandIntent::Wield { item: item.item })
        }
        Some(aihack_ai_contract::ItemClass::Armor) => Some(CommandIntent::Wear { item: item.item }),
        Some(aihack_ai_contract::ItemClass::Ring | aihack_ai_contract::ItemClass::Amulet) => {
            Some(CommandIntent::PutOn { item: item.item })
        }
        Some(aihack_ai_contract::ItemClass::Potion) => {
            Some(CommandIntent::Quaff { item: item.item })
        }
        Some(aihack_ai_contract::ItemClass::Scroll | aihack_ai_contract::ItemClass::Spellbook) => {
            Some(CommandIntent::Read { item: item.item })
        }
        _ => None,
    }
}

pub(super) fn fact_tags(facts: &aihack_ai_contract::ItemFacts) -> Vec<String> {
    let mut tags = Vec::new();
    if let Some(slot) = facts.slot {
        tags.push(format!("({})", slot.label()));
    }
    if let Some(value) = facts.bonus {
        tags.push(format!("{value:+}"));
    }
    if let Some(uses) = facts.uses {
        tags.push(format!("({uses} uses)"));
    }
    tags.push(
        match facts.buc {
            Some(aihack_ai_contract::BucStatus::Blessed) => "blessed",
            Some(aihack_ai_contract::BucStatus::Uncursed) => "uncursed",
            Some(aihack_ai_contract::BucStatus::Cursed) => "cursed",
            None => "BUC?",
        }
        .to_string(),
    );
    if facts.erosion > 0 {
        tags.push(
            match facts.erosion {
                1 => "rusty",
                2 => "very rusty",
                _ => "thoroughly rusty",
            }
            .into(),
        );
    }
    tags
}

pub(super) fn bill_tag(facts: &aihack_ai_contract::ItemFacts) -> Option<String> {
    let bill = facts.bill.as_ref()?;
    let gold = bill.unit_price.saturating_mul(u32::from(facts.quantity));
    Some(format!(
        "(unpaid {gold}g {}:{})",
        bill.origin.branch.display_name(),
        bill.origin.depth
    ))
}

pub(super) use aihack_runtime::adapter::item_name;

pub(crate) fn item_observation_label(item: &ItemObservation) -> String {
    let mut parts = Vec::new();
    if item.quantity > 1 {
        parts.push(format!("{}x", item.quantity));
    }
    if item.facts.is_none() {
        // 구형 인벤토리는 기존 접두사와 이름을 유지한다.
        if item.enchant_known && item.enchantment != 0 {
            parts.push(format!("{:+}", item.enchantment));
        }
        if item.buc_known {
            match item.buc {
                aihack_ai_contract::BucStatus::Blessed => parts.push("blessed".into()),
                aihack_ai_contract::BucStatus::Cursed => parts.push("cursed".into()),
                _ => {}
            }
        }
    }
    parts.push(item_name(item));
    if let Some(facts) = &item.facts {
        parts.extend(fact_tags(facts));
        parts.extend(bill_tag(facts));
    }
    if item.tool_active {
        let tag = if item.kind == crate::domain::item::ItemKind::Blindfold {
            "(worn)"
        } else {
            "(lit)"
        };
        parts.push(tag.to_string());
    }
    if item.container_locked {
        parts.push("(locked)".to_string());
    }
    if item.contained_count > 0 {
        parts.push(format!("({} items)", item.contained_count));
    }
    if item.unpaid && item.facts.as_ref().and_then(|f| f.bill.as_ref()).is_none() {
        parts.push("(unpaid)".to_string());
    }
    parts.join(" ")
}

pub(crate) fn item_label(kind: crate::domain::item::ItemKind) -> String {
    aihack_runtime::item_display_name(kind)
}

pub(super) fn direction_from_delta(dx: i16, dy: i16) -> Option<crate::core::Direction> {
    match (dx, dy) {
        (-1, -1) => Some(crate::core::Direction::NorthWest),
        (0, -1) => Some(crate::core::Direction::North),
        (1, -1) => Some(crate::core::Direction::NorthEast),
        (-1, 0) => Some(crate::core::Direction::West),
        (1, 0) => Some(crate::core::Direction::East),
        (-1, 1) => Some(crate::core::Direction::SouthWest),
        (0, 1) => Some(crate::core::Direction::South),
        (1, 1) => Some(crate::core::Direction::SouthEast),
        _ => None,
    }
}
