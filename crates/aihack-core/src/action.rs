use serde::{Deserialize, Serialize};

use crate::{
    campaign::SpellKind,
    domain::item::{EquipmentSlot, ItemKind},
    ids::EntityId,
    position::Direction,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NarrativeTopic {
    SituationSummary,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DirectionalAction {
    Open,
    Close,
    Kick,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InventoryAction {
    Drop,
    Wield,
    Wear,
    Quaff,
    Eat,
    Read,
    PutOn,
    Sell,
    Offer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DipTarget {
    Item(EntityId),
    Tile,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EngravingMethod {
    Fingers,
    Item(EntityId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WishChoice {
    Item {
        kind: ItemKind,
        blessed: bool,
        enchant: i8,
    },
    ArtifactExcalibur,
    ArtifactSunsword,
    ArtifactMagicbane,
    ArtifactCleaver,
    ArtifactStormbringer,
    ArtifactSting,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EngravingText {
    Elbereth,
    Warning,
    Safe,
    XMark,
}

impl EngravingText {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Elbereth => "Elbereth",
            Self::Warning => "Beware!",
            Self::Safe => "Safe",
            Self::XMark => "X",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CommandIntent {
    StartCampaign {
        role: crate::campaign::Role,
    },
    StartCampaignWithBuild {
        role: crate::campaign::Role,
        race: crate::campaign::Race,
        alignment: crate::campaign::Alignment,
    },
    EnterBranch,
    Wait,
    Quit,
    Move(Direction),
    Search,
    Kick(Direction),
    Open(Direction),
    Close(Direction),
    Pickup,
    /// 바닥에 여러 물건이 있을 때 선택한 항목. 기존 Pickup은 첫 항목을 유지한다.
    PickupItem {
        item: EntityId,
    },
    Drop {
        item: EntityId,
    },
    Throw {
        item: EntityId,
        direction: Direction,
    },
    ShowInventory,
    Wield {
        item: EntityId,
    },
    Wear {
        item: EntityId,
    },
    PutOn {
        item: EntityId,
    },
    RemoveRing,
    TakeOff {
        slot: EquipmentSlot,
    },
    Buy {
        kind: ItemKind,
    },
    Sell {
        item: EntityId,
    },
    Quaff {
        item: EntityId,
    },
    Eat {
        item: EntityId,
    },
    Zap {
        item: EntityId,
        direction: Direction,
    },
    Read {
        item: EntityId,
    },
    Identify {
        scroll: EntityId,
        target: EntityId,
    },
    Offer {
        item: EntityId,
    },
    Cast {
        spell: SpellKind,
        direction: Option<Direction>,
    },
    Pray,
    Apply {
        item: EntityId,
        direction: Option<Direction>,
    },
    ContainerPut {
        container: EntityId,
        item: EntityId,
    },
    ContainerTake {
        container: EntityId,
        item: EntityId,
    },
    Dip {
        item: EntityId,
        target: DipTarget,
    },
    Engrave {
        method: EngravingMethod,
        text: EngravingText,
    },
    Drink,
    Invoke {
        item: EntityId,
    },
    Enhance {
        skill: crate::campaign::SkillCategory,
    },
    Chat(Direction),
    Pay,
    Wish {
        item: EntityId,
        wish: WishChoice,
    },
    Descend,
    Ascend,
    /// 방향만 기록하고 경로 계획은 재생 시 다시 만들지 않는다.
    Interact(Interaction),
    Gear(GearAction),
    Step(Direction),
    Fight(Direction),
    Manage {
        task: ItemTask,
        item: EntityId,
        amount: u16,
    },
    AcknowledgeMore,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ActionIntent {
    Command(CommandIntent),
    NarrativeRequest { topic: NarrativeTopic },
    Noop,
}

/// 확정된 한 행. 전체 묶음에 대한 구형 입력의 의미는 바꾸지 않는다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ItemTask {
    Pickup,
    Drop,
    Put(EntityId),
    Take(EntityId),
    Tip(EntityId),
    EatHere,
    OfferHere,
    Settle,
    Split,
    Merge,
    Letter(char),
}

/// 사전의 표시 문자와 독립적으로 재생할 장비 행동.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GearAction {
    Secondary(Option<EntityId>),
    Swap,
    Unwield,
    Ring {
        item: EntityId,
        right: bool,
    },
    Quiver(Option<EntityId>),
    Fire {
        item: EntityId,
        direction: Direction,
    },
    Dual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Ability {
    Jump(Direction),
    Teleport(Option<crate::position::Pos>),
    Sit,
    Wipe,
    Ride { pony: EntityId, saddle: EntityId },
    Dismount,
    Howl,
    Turn(EntityId),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Interaction {
    Special(Ability),
    KickItem {
        item: EntityId,
        direction: Direction,
    },
    ForceDoor {
        tool: EntityId,
        direction: Direction,
    },
    Untrap {
        tool: EntityId,
        direction: Direction,
    },
    Chest {
        tool: EntityId,
        chest: EntityId,
        force: bool,
    },
    Rub {
        lamp: EntityId,
        target: EntityId,
    },
}
