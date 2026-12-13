use std::{
    collections::VecDeque,
    sync::{
        mpsc::{self, Receiver, SyncSender, TrySendError},
        Arc, Condvar, Mutex,
    },
    thread::{self, JoinHandle},
    time::Duration,
};

use aihack_ai_contract::{
    ActionSpace, Alignment, Attributes, BucStatus, ClientRevision, EntityId, EntityKind,
    EntityObservation, EquipmentSlot, Faction, GameEvent, InventoryLetter, ItemClass, ItemKind,
    ItemObservation, Observation, PlayerObservation, Pos, Race, Role, RunStateSummary,
    SkillCategory, SkillRank, SpecialRoomKind, SpellKind, TileKind, TileObservation,
};
use serde::Serialize;

use crate::{
    config::{validate_user_text, LlmRequestKind, LocalLlmConfig},
    transport::{LlmResponseError, OpenAiNarrativeTransport, REQUEST_BODY_LIMIT},
    worker::{LlmEnqueueError, RequestId, WORKER_CAPACITY},
};

pub use aihack_ai_contract::llm::LlmPayload;

pub const LLM_SCHEMA_VERSION: u16 = 1;
pub type SessionRevision = ClientRevision;
pub type VisibleTile = TileObservation;
pub type VisibleEntity = LlmVisibleEntity;
pub type InventoryObservation = LlmInventoryItem;
pub type GameEventSummary = GameEvent;

fn is_zero_i16(value: &i16) -> bool {
    *value == 0
}
fn is_zero_u32(value: &u32) -> bool {
    *value == 0
}
fn is_zero_u16(value: &u16) -> bool {
    *value == 0
}
fn is_zero_u8(value: &u8) -> bool {
    *value == 0
}
fn is_zero_i8(value: &i8) -> bool {
    *value == 0
}
fn is_one_u16(value: &u16) -> bool {
    *value == 1
}
fn is_true(value: &bool) -> bool {
    *value
}
fn is_false(value: &bool) -> bool {
    !*value
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LlmVisibleEntity {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facts: Option<aihack_ai_contract::ItemFacts>,
    pub entity: EntityId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<EntityKind>,
    pub pos: Pos,
    pub hp: Option<i16>,
    pub alive: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub appearance: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub glyph: Option<char>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub faction: Option<Faction>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub unpaid: bool,
}

impl LlmVisibleEntity {
    fn from_obs(entity: &EntityObservation, in_campaign: bool) -> Self {
        let hide_kind = in_campaign
            && (entity.appearance.is_some()
                || (matches!(entity.kind, aihack_ai_contract::EntityKind::Monster(_))
                    && entity.hp.is_none()));
        Self {
            facts: entity.facts.clone(),
            entity: entity.entity,
            kind: (!hide_kind).then_some(entity.kind),
            pos: entity.pos,
            hp: entity.hp,
            alive: entity.alive,
            appearance: entity.appearance.clone(),
            glyph: entity.glyph,
            name: entity.name.clone(),
            color: entity.color.clone(),
            faction: entity.faction,
            unpaid: entity.unpaid,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LlmInventoryItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uses: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bill: Option<aihack_ai_contract::ItemBill>,
    pub item: EntityId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<ItemKind>,
    pub letter: InventoryLetter,
    pub equipped_slot: Option<EquipmentSlot>,
    pub identified: bool,
    #[serde(skip_serializing_if = "is_true")]
    pub buc_known: bool,
    #[serde(skip_serializing_if = "is_true")]
    pub enchant_known: bool,
    #[serde(skip_serializing_if = "BucStatus::is_uncursed")]
    pub buc: BucStatus,
    #[serde(skip_serializing_if = "is_zero_i8")]
    pub enchantment: i8,
    #[serde(skip_serializing_if = "is_one_u16")]
    pub quantity: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub appearance: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub glyph: Option<char>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item_class: Option<ItemClass>,
    #[serde(skip_serializing_if = "is_zero_u16")]
    pub contained_count: u16,
    #[serde(skip_serializing_if = "is_false")]
    pub tool_active: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub container_locked: bool,
    #[serde(skip_serializing_if = "is_zero_u8")]
    pub erosion: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artifact_id: Option<String>,
    #[serde(skip_serializing_if = "is_false")]
    pub unpaid: bool,
}

impl LlmInventoryItem {
    fn from_obs(item: &ItemObservation, in_campaign: bool) -> Self {
        let hide_kind = in_campaign && !item.identified && item.appearance.is_some();
        Self {
            uses: item.facts.as_ref().and_then(|f| f.uses),
            bill: item.facts.as_ref().and_then(|f| f.bill.clone()),
            item: item.item,
            kind: (!hide_kind).then_some(item.kind),
            letter: item.letter,
            equipped_slot: item.equipped_slot,
            identified: item.identified,
            buc_known: item.buc_known,
            enchant_known: item.enchant_known,
            buc: item.buc,
            enchantment: item.enchantment,
            quantity: item.quantity,
            appearance: item.appearance.clone(),
            glyph: item.glyph,
            name: item.name.clone(),
            color: item.color.clone(),
            item_class: item.item_class,
            contained_count: item.contained_count,
            tool_active: item.tool_active,
            container_locked: item.container_locked,
            erosion: item.erosion,
            artifact_id: item.artifact_id.clone(),
            unpaid: item.unpaid,
        }
    }
}

const COMPACT_VIEW_LIMIT_BYTES: usize = 24_000;
const CAMPAIGN_MAX_REAL_TILES: usize = 1_680;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LlmEquippedSlot {
    pub slot: EquipmentSlot,
    pub label: String,
    #[serde(skip_serializing_if = "is_false")]
    pub cursed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artifact_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LlmSpellSummary {
    pub spell: SpellKind,
    pub mana_cost: i16,
    pub fail_pct: u8,
    #[serde(skip_serializing_if = "is_false")]
    pub directional: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LlmSkillSummary {
    pub category: SkillCategory,
    pub rank: SkillRank,
    #[serde(skip_serializing_if = "is_false")]
    pub ready: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LlmCampaignSummary {
    pub role: Role,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub race: Option<Race>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alignment: Option<Alignment>,
    pub level: u8,
    pub xp: u32,
    pub carried_weight: i16,
    pub carrying_capacity: i16,
    #[serde(skip_serializing_if = "is_false")]
    pub has_amulet: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attributes: Option<Attributes>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub resistances: String,
    #[serde(skip_serializing_if = "is_zero_i16")]
    pub god_anger: i16,
    #[serde(skip_serializing_if = "is_zero_u16")]
    pub prayer_timeout: u16,
    #[serde(skip_serializing_if = "is_zero_u16")]
    pub artifact_invoke_cooldown: u16,
    #[serde(skip_serializing_if = "is_zero_u32")]
    pub shop_debt: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub special_level_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub special_room: Option<SpecialRoomKind>,
    #[serde(skip_serializing_if = "is_false")]
    pub on_magic_portal: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_high_altar: Option<Alignment>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub equipped: Vec<LlmEquippedSlot>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub spells: Vec<LlmSpellSummary>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skills: Vec<LlmSkillSummary>,
}

fn masked_item_label(item: &ItemObservation, in_campaign: bool) -> String {
    if in_campaign && !item.identified {
        if let Some(appearance) = &item.appearance {
            return appearance.clone();
        }
    }
    item.name
        .clone()
        .unwrap_or_else(|| format!("{:?}", item.kind))
}

impl LlmCampaignSummary {
    fn from_obs(observation: &Observation) -> Option<Self> {
        let campaign = observation.campaign.as_ref()?;
        let equipped = observation
            .inventory
            .iter()
            .filter_map(|item| {
                let slot = item.equipped_slot?;
                Some(LlmEquippedSlot {
                    slot,
                    label: masked_item_label(item, true),
                    cursed: item.buc_known && item.buc == BucStatus::Cursed,
                    artifact_id: item.artifact_id.clone(),
                })
            })
            .collect();
        let tools = observation
            .inventory
            .iter()
            .filter(|item| item.item_class == Some(ItemClass::Tool))
            .map(|item| {
                let label = masked_item_label(item, true);
                if item.tool_active {
                    format!("{label} (active)")
                } else {
                    label
                }
            })
            .collect();
        let spells = campaign
            .spell_failure_rates
            .iter()
            .map(|&(spell, fail_pct)| LlmSpellSummary {
                spell,
                mana_cost: spell.mana_cost(),
                fail_pct,
                directional: spell.is_directional(),
            })
            .collect();
        let skills = campaign
            .skills
            .iter()
            .filter(|s| s.rank != SkillRank::Unskilled || s.ready)
            .map(|s| LlmSkillSummary {
                category: s.category,
                rank: s.rank,
                ready: s.ready,
            })
            .collect();
        Some(Self {
            role: campaign.role,
            race: campaign.race,
            alignment: campaign.alignment,
            level: campaign.level,
            xp: campaign.xp,
            carried_weight: campaign.carried_weight,
            carrying_capacity: campaign.carrying_capacity,
            has_amulet: campaign.has_amulet,
            attributes: campaign.attributes,
            resistances: aihack_ai_contract::Resistances(observation.player.resistances)
                .badge_string(),
            god_anger: campaign.god_anger,
            prayer_timeout: campaign.prayer_timeout,
            artifact_invoke_cooldown: campaign.artifact_invoke_cooldown,
            shop_debt: observation.player.shop_debt,
            special_level_id: campaign.special_level_id.clone(),
            special_room: campaign.special_room,
            on_magic_portal: campaign.on_magic_portal,
            on_high_altar: campaign.on_high_altar,
            equipped,
            tools,
            spells,
            skills,
        })
    }
}

fn is_poi_tile(tile: TileKind) -> bool {
    !matches!(tile, TileKind::Floor | TileKind::Wall)
}

fn trim_view(
    view: &mut LlmObservationView,
    player_pos: Pos,
    tile_cap: usize,
    entity_cap: usize,
    event_cap: usize,
) {
    if view.visible_tiles.len() > tile_cap {
        view.visible_tiles.sort_by_key(|t| {
            (
                !is_poi_tile(t.tile),
                t.pos.chebyshev_distance(player_pos),
                t.pos.y,
                t.pos.x,
            )
        });
        view.visible_tiles.truncate(tile_cap);
        view.visible_tiles.sort_by_key(|t| (t.pos.y, t.pos.x));
    }
    if view.visible_entities.len() > entity_cap {
        view.visible_entities.sort_by_key(|e| {
            (
                e.pos.chebyshev_distance(player_pos),
                e.pos.y,
                e.pos.x,
                e.entity.0,
            )
        });
        view.visible_entities.truncate(entity_cap);
    }
    if view.last_events.len() > event_cap {
        let keep_from = view.last_events.len() - event_cap;
        view.last_events.drain(..keep_from);
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LlmObservationView {
    pub turn: u64,
    pub run_state: RunStateSummary,
    pub player: PlayerObservation,
    pub visible_tiles: Vec<VisibleTile>,
    pub visible_entities: Vec<VisibleEntity>,
    pub inventory: Vec<InventoryObservation>,
    pub last_events: Vec<GameEventSummary>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub campaign: Option<LlmCampaignSummary>,
}

impl From<&Observation> for LlmObservationView {
    fn from(observation: &Observation) -> Self {
        let in_campaign = observation.campaign.is_some();
        let mut view = Self {
            turn: observation.turn,
            run_state: observation.run_state,
            player: observation.player.clone(),
            visible_tiles: observation
                .visible_tiles
                .iter()
                .filter(|tile| tile.visible)
                .cloned()
                .collect(),
            visible_entities: observation
                .visible_entities
                .iter()
                .map(|entity| LlmVisibleEntity::from_obs(entity, in_campaign))
                .collect(),
            inventory: observation
                .inventory
                .iter()
                .map(|item| LlmInventoryItem::from_obs(item, in_campaign))
                .collect(),
            last_events: observation.last_events.clone(),
            campaign: LlmCampaignSummary::from_obs(observation),
        };
        if in_campaign && observation.visible_tiles.len() <= CAMPAIGN_MAX_REAL_TILES {
            let needs_compact = view.visible_tiles.len() > 240
                || serde_json::to_string(&view)
                    .map(|s| s.len() > COMPACT_VIEW_LIMIT_BYTES)
                    .unwrap_or(true);
            if needs_compact {
                trim_view(&mut view, observation.player_pos, 240, 128, 8);
                if serde_json::to_string(&view)
                    .map(|s| s.len() > COMPACT_VIEW_LIMIT_BYTES)
                    .unwrap_or(true)
                {
                    trim_view(&mut view, observation.player_pos, 120, 64, 6);
                    if serde_json::to_string(&view)
                        .map(|s| s.len() > COMPACT_VIEW_LIMIT_BYTES)
                        .unwrap_or(true)
                    {
                        trim_view(&mut view, observation.player_pos, 48, 32, 4);
                        if let Some(summary) = &mut view.campaign {
                            summary.tools.truncate(8);
                            summary.spells.truncate(10);
                            summary.skills.truncate(8);
                        }
                    }
                }
            }
        }
        view
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LlmRequestInput {
    pub schema_version: u16,
    pub revision: SessionRevision,
    pub observation: LlmObservationView,
    pub action_space: ActionSpace,
    pub kind: LlmRequestKind,
}

impl LlmRequestInput {
    pub fn from_observation(
        revision: ClientRevision,
        observation: &Observation,
        kind: LlmRequestKind,
    ) -> Self {
        let mut input = Self {
            schema_version: observation.schema_version,
            revision,
            observation: LlmObservationView::from(observation),
            action_space: observation.action_space.clone(),
            kind,
        };
        if observation.campaign.is_some()
            && observation.visible_tiles.len() <= CAMPAIGN_MAX_REAL_TILES
            && canonical_request_json(&input)
                .map(|s| s.len() > REQUEST_BODY_LIMIT)
                .unwrap_or(false)
        {
            trim_view(&mut input.observation, observation.player_pos, 16, 16, 2);
            if canonical_request_json(&input)
                .map(|s| s.len() > REQUEST_BODY_LIMIT)
                .unwrap_or(false)
            {
                input.observation.inventory.retain(|i| {
                    i.equipped_slot.is_some() || matches!(i.kind, Some(ItemKind::AmuletAscension))
                });
                input.observation.inventory.truncate(24);
            }
        }
        input
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LlmResponseEnvelope {
    pub schema_version: u16,
    pub request_id: RequestId,
    pub revision: ClientRevision,
    pub result: Result<LlmPayload, LlmResponseError>,
}

pub trait LocalLlmPort {
    fn enqueue(&self, input: LlmRequestInput) -> Result<RequestId, LlmEnqueueError>;
    fn try_recv(&self) -> Option<LlmResponseEnvelope>;
}

#[derive(Default)]
struct ResponseQueue {
    entries: Mutex<VecDeque<LlmResponseEnvelope>>,
    ready: Condvar,
}

struct WorkerRequest {
    request_id: RequestId,
    input: LlmRequestInput,
}

pub struct LocalLlmService {
    request_tx: Option<SyncSender<WorkerRequest>>,
    response_queue: Arc<ResponseQueue>,
    handle: Option<JoinHandle<()>>,
    done_rx: Option<Receiver<()>>,
    outstanding: Arc<Mutex<[bool; 3]>>,
}

impl LocalLlmService {
    pub fn disabled() -> Self {
        Self {
            request_tx: None,
            response_queue: Arc::new(ResponseQueue::default()),
            handle: None,
            done_rx: None,
            outstanding: Arc::new(Mutex::new([false; 3])),
        }
    }

    pub fn from_config(config: LocalLlmConfig) -> Result<Self, LlmResponseError> {
        if !config.enabled() {
            return Ok(Self::disabled());
        }
        let transport = OpenAiNarrativeTransport::new(config)?;
        let (request_tx, request_rx) = mpsc::sync_channel(WORKER_CAPACITY);
        let (done_tx, done_rx) = mpsc::sync_channel(1);
        let response_queue = Arc::new(ResponseQueue::default());
        let worker_response_queue = Arc::clone(&response_queue);
        let outstanding = Arc::new(Mutex::new([false; 3]));
        let worker_outstanding = Arc::clone(&outstanding);
        let handle = thread::Builder::new()
            .name("aihack-llm".to_string())
            .spawn(move || {
                run_worker(
                    transport,
                    request_rx,
                    worker_response_queue,
                    worker_outstanding,
                );
                let _ = done_tx.try_send(());
            })
            .map_err(|_| LlmResponseError::Unavailable)?;
        Ok(Self {
            request_tx: Some(request_tx),
            response_queue,
            handle: Some(handle),
            done_rx: Some(done_rx),
            outstanding,
        })
    }

    pub fn shutdown_with_grace(&mut self, grace: Duration) -> bool {
        self.request_tx.take();
        let Some(handle) = self.handle.take() else {
            self.done_rx.take();
            return true;
        };
        let finished = self
            .done_rx
            .take()
            .is_some_and(|done_rx| done_rx.recv_timeout(grace).is_ok());
        if finished {
            let _ = handle.join();
        }
        finished
    }

    pub fn recv_timeout(&self, timeout: Duration) -> Option<LlmResponseEnvelope> {
        let queue = self.response_queue.entries.lock().ok()?;
        let (mut queue, _) = self
            .response_queue
            .ready
            .wait_timeout_while(queue, timeout, |entries| entries.is_empty())
            .ok()?;
        queue.pop_front()
    }

    pub fn wait_for_response(&self, timeout: Duration) -> bool {
        let Ok(queue) = self.response_queue.entries.lock() else {
            return false;
        };
        let Ok((queue, _)) =
            self.response_queue
                .ready
                .wait_timeout_while(queue, timeout, |entries| entries.is_empty())
        else {
            return false;
        };
        !queue.is_empty()
    }
}

impl LocalLlmPort for LocalLlmService {
    fn enqueue(&self, mut input: LlmRequestInput) -> Result<RequestId, LlmEnqueueError> {
        let request_tx = self.request_tx.as_ref().ok_or(LlmEnqueueError::Disabled)?;
        prepare_request_input(&mut input)?;
        let kind_index = request_kind_index(&input.kind);
        {
            let mut outstanding = self
                .outstanding
                .lock()
                .map_err(|_| LlmEnqueueError::WorkerStopped)?;
            if outstanding[kind_index] {
                return Err(LlmEnqueueError::Busy {
                    capacity: WORKER_CAPACITY as u16,
                });
            }
            outstanding[kind_index] = true;
        }
        let request_id = RequestId::new();
        if let Err(error) = request_tx.try_send(WorkerRequest {
            request_id: request_id.clone(),
            input,
        }) {
            if let Ok(mut outstanding) = self.outstanding.lock() {
                outstanding[kind_index] = false;
            }
            return Err(match error {
                TrySendError::Full(_) => LlmEnqueueError::Busy {
                    capacity: WORKER_CAPACITY as u16,
                },
                TrySendError::Disconnected(_) => LlmEnqueueError::WorkerStopped,
            });
        }
        Ok(request_id)
    }

    fn try_recv(&self) -> Option<LlmResponseEnvelope> {
        self.response_queue.entries.lock().ok()?.pop_front()
    }
}

impl Drop for LocalLlmService {
    fn drop(&mut self) {
        let _ = self.shutdown_with_grace(Duration::from_millis(250));
    }
}

fn run_worker(
    transport: OpenAiNarrativeTransport,
    request_rx: Receiver<WorkerRequest>,
    response_queue: Arc<ResponseQueue>,
    outstanding: Arc<Mutex<[bool; 3]>>,
) {
    while let Ok(request) = request_rx.recv() {
        let kind_index = request_kind_index(&request.input.kind);
        let revision = request.input.revision.clone();
        let result = transport.complete_input(&request.input);
        if let Ok(mut outstanding) = outstanding.lock() {
            outstanding[kind_index] = false;
        }
        push_response(
            &response_queue,
            LlmResponseEnvelope {
                schema_version: 1,
                request_id: request.request_id,
                revision,
                result,
            },
        );
    }
}

pub fn validate_response_schema(schema_version: u16) -> Result<(), LlmResponseError> {
    if schema_version == LLM_SCHEMA_VERSION {
        Ok(())
    } else {
        Err(LlmResponseError::UnsupportedSchema {
            expected: LLM_SCHEMA_VERSION,
            actual: schema_version,
        })
    }
}

pub(crate) fn prepare_request_input(input: &mut LlmRequestInput) -> Result<(), LlmEnqueueError> {
    if input.schema_version != LLM_SCHEMA_VERSION {
        return Err(LlmEnqueueError::UnsupportedSchema {
            expected: LLM_SCHEMA_VERSION,
            actual: input.schema_version,
        });
    }
    if input.observation.visible_tiles.len() > 800
        || input.observation.visible_entities.len() > 128
        || input.observation.inventory.len() > 52
        || input.observation.last_events.len() > 20
        || input.action_space.commands.len() > 64
    {
        return Err(LlmEnqueueError::InvalidInput {
            code: crate::config::LlmInputCode::PayloadTooLarge,
        });
    }
    if let LlmRequestKind::SoftAdjudication { user_text } = &mut input.kind {
        *user_text =
            validate_user_text(user_text).map_err(|code| LlmEnqueueError::InvalidInput { code })?;
    }
    if canonical_request_json(input)
        .map_err(|_| LlmEnqueueError::InvalidInput {
            code: crate::config::LlmInputCode::PayloadTooLarge,
        })?
        .len()
        > REQUEST_BODY_LIMIT
    {
        return Err(LlmEnqueueError::InvalidInput {
            code: crate::config::LlmInputCode::PayloadTooLarge,
        });
    }
    Ok(())
}

pub fn canonical_request_size_bytes(input: &LlmRequestInput) -> serde_json::Result<usize> {
    canonical_request_json(input).map(|json| json.len())
}

pub(crate) fn canonical_request_json(input: &LlmRequestInput) -> serde_json::Result<String> {
    let (kind, user_text) = match &input.kind {
        LlmRequestKind::Narrative => (WireRequestKind::Narrative, None),
        LlmRequestKind::Decision => (WireRequestKind::Decision, None),
        LlmRequestKind::SoftAdjudication { user_text } => {
            (WireRequestKind::SoftAdjudication, Some(user_text.as_str()))
        }
    };
    serde_json::to_string(&LlmWireInput {
        schema_version: input.schema_version,
        revision: &input.revision,
        kind,
        observation: &input.observation,
        action_space: &input.action_space,
        user_text,
    })
}

#[derive(Serialize)]
struct LlmWireInput<'a> {
    schema_version: u16,
    revision: &'a ClientRevision,
    kind: WireRequestKind,
    observation: &'a LlmObservationView,
    action_space: &'a ActionSpace,
    #[serde(rename = "userText", skip_serializing_if = "Option::is_none")]
    user_text: Option<&'a str>,
}

#[derive(Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum WireRequestKind {
    Narrative,
    Decision,
    SoftAdjudication,
}

fn push_response(response_queue: &ResponseQueue, response: LlmResponseEnvelope) {
    if let Ok(mut queue) = response_queue.entries.lock() {
        if queue.len() == WORKER_CAPACITY {
            queue.pop_front();
        }
        queue.push_back(response);
        response_queue.ready.notify_one();
    }
}

fn request_kind_index(kind: &LlmRequestKind) -> usize {
    match kind {
        LlmRequestKind::Narrative => 0,
        LlmRequestKind::Decision => 1,
        LlmRequestKind::SoftAdjudication { .. } => 2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aihack_ai_contract::llm::NarrativePayload;
    use aihack_ai_contract::SnapshotHash;

    #[test]
    fn response_queue_drops_the_oldest_presentation_when_full() {
        let queue = ResponseQueue::default();
        for turn in 0..=WORKER_CAPACITY as u64 {
            push_response(
                &queue,
                LlmResponseEnvelope {
                    schema_version: 1,
                    request_id: RequestId::new(),
                    revision: ClientRevision {
                        turn,
                        snapshot_hash: SnapshotHash(format!("hash-{turn}")),
                    },
                    result: Ok(LlmPayload::Narrative(NarrativePayload {
                        text: format!("response-{turn}"),
                    })),
                },
            );
        }

        let queue = queue.entries.lock().unwrap();
        assert_eq!(queue.len(), WORKER_CAPACITY);
        assert_eq!(queue.front().unwrap().revision.turn, 1);
        assert_eq!(queue.back().unwrap().revision.turn, WORKER_CAPACITY as u64);
    }
}
