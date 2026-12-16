use std::{
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};

use crossterm::{
    cursor,
    event::{
        self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEvent, KeyEventKind,
        MouseEventKind,
    },
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use ratatui::{backend::CrosstermBackend, layout::Rect, Terminal};

use aihack_ai_contract::{ClientRevision, Observation, RunState};
use aihack_runtime::{
    adapter::SessionAdapter,
    save::{ArtifactStore, SlotError, SlotId, Slots},
    GameClient, GameError, GameSession,
};

use crate::llm::{
    config::{validate_user_text, LlmRequestKind, LocalLlmConfig},
    decision::{
        decision_log_lines, validate_decision_payload, DecisionSource, SuggestedAction,
        ValidatedDecision,
    },
    narrative::{narrative_log_lines, NarrativeResponse, NarrativeSource},
    service::{
        validate_response_schema, LlmPayload, LlmRequestInput, LlmResponseEnvelope, LocalLlmPort,
        LocalLlmService,
    },
    soft_adjudication::{
        fallback_soft_adjudication, soft_adjudication_lines, SoftAdjudicationResponse,
        SoftAdjudicationSource,
    },
    transport::LlmResponseError,
};
use aihack_llm::worker::{LlmEnqueueError, RequestId};
mod directory;
mod motion;
mod play_menu;
use aihack_runtime::adapter::field::{Book, Pick, ResultInfo};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LlmUiStatus {
    Disabled,
    Connecting,
    Ready,
    Pending {
        kind: LlmRequestKind,
        request_id: String,
    },
    Busy,
    Timeout {
        kind: LlmRequestKind,
    },
    Unavailable,
    Invalid,
    Stale,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageOperation {
    Save,
    Load,
    NewRun,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiOverlay {
    None,
    Inventory,
    StorageError { operation: StorageOperation },
}

/// UI cooldown 검증을 wall clock과 분리하는 monotonic clock 경계다.
pub trait UiClock: Send + Sync {
    fn now(&self) -> Duration;
}

struct SystemUiClock {
    started: Instant,
}

impl Default for SystemUiClock {
    fn default() -> Self {
        Self {
            started: Instant::now(),
        }
    }
}

impl UiClock for SystemUiClock {
    fn now(&self) -> Duration {
        self.started.elapsed()
    }
}

struct OutstandingLlmRequest {
    request_id: RequestId,
    revision: ClientRevision,
    kind: LlmRequestKind,
    ignored: bool,
}

pub mod config;
pub mod effects;
pub mod input;
pub mod labels;
pub mod layout;
pub mod render_map;
pub mod render_panels;
pub mod theme;
pub mod viewport;

pub use config::UiRuntimeConfig;
pub use effects::{project_event, UiEffectEvent, UiEffectKind};
pub use input::{
    key_to_candidate, keyboard_baseline, llm_footer_click_candidate, map_mouse_event,
    InspectPresentation, UiCommandCandidate, UiInputEvent, UiPanel,
};
pub use layout::{compute_layout, LayoutTier, TuiLayout};
pub use theme::UiTheme;
pub use viewport::Viewport;

pub const MIN_TERMINAL_WIDTH: u16 = 60;
pub const MIN_TERMINAL_HEIGHT: u16 = 24;
const TRANSITION_GESTURE_QUIET_WINDOW: Duration = Duration::from_millis(500);

#[derive(Debug, Clone, PartialEq, Eq)]
struct KeyGesture {
    code: KeyCode,
}

impl KeyGesture {
    fn from_event(event: &KeyEvent) -> Self {
        Self { code: event.code }
    }

    fn matches(&self, event: &KeyEvent) -> bool {
        logical_key_codes_match(self.code, event.code)
    }
}

fn logical_key_codes_match(left: KeyCode, right: KeyCode) -> bool {
    if left == right {
        return true;
    }
    matches!(
        (left, right),
        (
            KeyCode::Enter | KeyCode::Char('\r' | '\n'),
            KeyCode::Enter | KeyCode::Char('\r' | '\n')
        ) | (
            KeyCode::Esc | KeyCode::Char('\u{1b}'),
            KeyCode::Esc | KeyCode::Char('\u{1b}')
        ) | (
            KeyCode::Backspace | KeyCode::Char('\u{7f}'),
            KeyCode::Backspace | KeyCode::Char('\u{7f}')
        )
    )
}

#[derive(Debug, Default)]
struct TransitionGestureGate {
    blocked: Option<KeyGesture>,
    // idle은 Press 전용 단말의 차단만 해제한다. 명시적 Repeat에는 Playing에서 시작한 키가 필요하다.
    playing_press: Option<KeyGesture>,
    consecutive_idle_polls: u8,
    blocked_until: Option<Duration>,
}

pub fn terminal_size_supported(width: u16, height: u16) -> bool {
    width >= MIN_TERMINAL_WIDTH && height >= MIN_TERMINAL_HEIGHT
}

/// TUI adapter가 저장·새 run과 runtime 조회에 사용하는 경계다.
pub trait TuiClient: GameClient {
    fn controls(&mut self) -> Option<&mut SessionAdapter> {
        None
    }
    fn auto_enabled(&self) -> bool {
        false
    }
    fn book(&self) -> Book;
    fn commit_rows(&mut self, rows: &[Pick]) -> Result<ResultInfo, &'static str>;
    fn start_hero(&mut self, intent: aihack_ai_contract::CommandIntent, name: &str) -> bool;
    fn hero_name(&self) -> Option<&str>;
    fn into_ui(self) -> Box<dyn TuiClient>
    where
        Self: Sized + 'static,
    {
        Box::new(self)
    }
    fn save_quick(&self, slots: &Slots) -> Result<(), GameError> {
        self.save_to_store(slots.store(), Path::new("quick-save.json"))
    }
    fn load_quick(&mut self, slots: &Slots) -> Result<(), GameError> {
        self.load_from_store(slots.store(), Path::new("quick-save.json"))
    }
    fn save_to_store(&self, store: &ArtifactStore, path: &Path) -> Result<(), GameError>;
    fn load_from_store(&mut self, store: &ArtifactStore, path: &Path) -> Result<(), GameError>;
    fn start_new_run(&mut self) -> Result<(), GameError>;
    fn back_to_title(&mut self) -> Result<(), GameError>;
    fn kill_count(&self) -> u32;
}

impl TuiClient for GameSession {
    fn book(&self) -> Book {
        self.directory("classic", 0)
    }
    fn commit_rows(&mut self, rows: &[Pick]) -> Result<ResultInfo, &'static str> {
        self.execute_directory("classic", 0, rows)
    }
    fn start_hero(&mut self, intent: aihack_ai_contract::CommandIntent, name: &str) -> bool {
        self.start_equipped(intent, name).accepted
    }
    fn hero_name(&self) -> Option<&str> {
        self.hero_name()
    }
    fn into_ui(self) -> Box<dyn TuiClient> {
        Box::new(SessionAdapter::from(self))
    }
    fn save_to_store(&self, store: &ArtifactStore, path: &Path) -> Result<(), GameError> {
        store.save_session(self, path)
    }

    fn load_from_store(&mut self, store: &ArtifactStore, path: &Path) -> Result<(), GameError> {
        *self = store.load_session(path)?;
        Ok(())
    }

    fn start_new_run(&mut self) -> Result<(), GameError> {
        *self = GameSession::try_new(self.observation().seed.wrapping_add(1))?;
        Ok(())
    }

    fn back_to_title(&mut self) -> Result<(), GameError> {
        *self = GameSession::try_new(self.observation().seed)?;
        Ok(())
    }

    fn kill_count(&self) -> u32 {
        self.world().kill_count()
    }
}

fn slot_error(e: SlotError) -> GameError {
    GameError::Io(format!("slot: {e:?}"))
}

impl TuiClient for SessionAdapter {
    fn controls(&mut self) -> Option<&mut SessionAdapter> {
        Some(self)
    }
    fn auto_enabled(&self) -> bool {
        self.progress().enabled
    }
    fn book(&self) -> Book {
        self.directory("classic")
    }
    fn commit_rows(&mut self, rows: &[Pick]) -> Result<ResultInfo, &'static str> {
        self.execute_directory("classic", rows)
    }
    fn start_hero(&mut self, intent: aihack_ai_contract::CommandIntent, name: &str) -> bool {
        self.start_equipped(intent, name).accepted
    }
    fn hero_name(&self) -> Option<&str> {
        self.hero_name()
    }
    fn save_quick(&self, slots: &Slots) -> Result<(), GameError> {
        let version = slots.known(SlotId::Quick).map_err(slot_error)?;
        self.save(slots, SlotId::Quick, version.as_deref())
            .map(|_| ())
            .map_err(slot_error)
    }
    fn load_quick(&mut self, slots: &Slots) -> Result<(), GameError> {
        *self = slots.load_latest(SlotId::Quick).map_err(slot_error)?.into();
        Ok(())
    }
    fn save_to_store(&self, store: &ArtifactStore, path: &Path) -> Result<(), GameError> {
        self.save_to_store(store, path)
    }
    fn load_from_store(&mut self, store: &ArtifactStore, path: &Path) -> Result<(), GameError> {
        *self = store.load_session(path)?.into();
        Ok(())
    }
    fn start_new_run(&mut self) -> Result<(), GameError> {
        *self = Self::new(self.seed().wrapping_add(1))?;
        Ok(())
    }
    fn back_to_title(&mut self) -> Result<(), GameError> {
        *self = Self::new(self.seed())?;
        Ok(())
    }
    fn kill_count(&self) -> u32 {
        self.kill_count()
    }
}

struct TuiStorage {
    _directory: Option<tempfile::TempDir>,
    slots: Slots,
}

impl TuiStorage {
    fn ephemeral() -> Result<Self, GameError> {
        let directory = tempfile::tempdir().map_err(|error| GameError::Io(error.to_string()))?;
        let slots = Slots::open(directory.path())?;
        Ok(Self {
            _directory: Some(directory),
            slots,
        })
    }
}

pub struct TuiApp {
    menu: Option<play_menu::PlayMenu>,
    client: Box<dyn TuiClient>,
    storage: Option<TuiStorage>,
    overlay: UiOverlay,
    clock: Arc<dyn UiClock>,
    pub config: UiRuntimeConfig,
    next_effect_id: u64,
    latest_narrative: Option<NarrativeResponse>,
    latest_decision: Option<(SuggestedAction, Option<bool>)>,
    latest_soft_adjudication: Option<SoftAdjudicationResponse>,
    llm_enabled: bool,
    llm_status: LlmUiStatus,
    soft_input: Option<String>,
    queued_llm_request: Option<LlmRequestKind>,
    outstanding_llm_request: Option<OutstandingLlmRequest>,
    ignored_request_ids: Vec<RequestId>,
    last_llm_request: Option<LlmRequestKind>,
    validated_decision: Option<ValidatedDecision>,
    last_llm_enqueue: [Option<Duration>; 3],
    hovered_pos: Option<crate::core::Pos>,
    focused_panel: UiPanel,
    /// F9 키로 토글하는 debug observation 패널 표시 상태다.
    /// 이 상태는 UI-only이며 core나 snapshot hash에 영향을 주지 않는다.
    pub debug_observation_visible: bool,
    /// 현재 표시 중인 자동 라벨 목록이다.
    /// 이 상태는 UI-only이며 core나 snapshot hash에 영향을 주지 않는다.
    pub active_labels: Vec<labels::AutoLabel>,
    /// 마지막으로 라벨을 업데이트한 턴 번호다.
    /// 턴이 진행될 때만 새 라벨을 수집한다.
    pub last_label_update_turn: u64,
    transition_gesture: TransitionGestureGate,
    motion_input: Option<String>,
    count_input: Option<String>,
    directory: Option<directory::Browser>,
    input_notice: Option<String>,
    manual_start: bool,
    hero_name: String,
    editing_name: Option<String>,
    creation_role: Option<aihack_ai_contract::Role>,
    creation_race: aihack_ai_contract::Race,
    creation_alignment: aihack_ai_contract::Alignment,
}

impl TuiApp {
    /// production과 별도 프로세스 재개가 공유하는 지속 저장 경계다.
    pub fn with_save_directory(mut self, directory: &Path) -> Result<Self, GameError> {
        self.storage = Some(TuiStorage {
            _directory: None,
            slots: Slots::open(directory)?,
        });
        self.overlay = UiOverlay::None;
        Ok(self)
    }
    pub fn new(client: impl TuiClient + 'static, config: UiRuntimeConfig) -> Self {
        Self::new_with_llm_enabled(client, config, false)
    }

    pub fn new_with_llm_enabled(
        client: impl TuiClient + 'static,
        config: UiRuntimeConfig,
        llm_enabled: bool,
    ) -> Self {
        Self::new_with_llm_enabled_and_clock(
            client,
            config,
            llm_enabled,
            Arc::new(SystemUiClock::default()),
        )
    }

    /// 결정적 cooldown test가 주입 clock을 사용할 수 있는 생성 경계다.
    pub fn new_with_llm_enabled_and_clock(
        client: impl TuiClient + 'static,
        config: UiRuntimeConfig,
        llm_enabled: bool,
        clock: Arc<dyn UiClock>,
    ) -> Self {
        let storage = TuiStorage::ephemeral().ok();
        let overlay = if storage.is_some() {
            UiOverlay::None
        } else {
            UiOverlay::StorageError {
                operation: StorageOperation::Save,
            }
        };
        Self {
            client: client.into_ui(),
            menu: None,
            storage,
            overlay,
            clock,
            config,
            next_effect_id: 1,
            latest_narrative: None,
            latest_decision: None,
            latest_soft_adjudication: None,
            llm_enabled,
            llm_status: if llm_enabled {
                LlmUiStatus::Ready
            } else {
                LlmUiStatus::Disabled
            },
            soft_input: None,
            queued_llm_request: None,
            outstanding_llm_request: None,
            ignored_request_ids: Vec::new(),
            last_llm_request: None,
            validated_decision: None,
            last_llm_enqueue: [None; 3],
            hovered_pos: None,
            focused_panel: UiPanel::Map,
            debug_observation_visible: false,
            active_labels: Vec::new(),
            last_label_update_turn: 0,
            transition_gesture: TransitionGestureGate::default(),
            motion_input: None,
            count_input: None,
            directory: None,
            input_notice: None,
            manual_start: false,
            hero_name: String::new(),
            editing_name: None,
            creation_role: None,
            creation_race: aihack_ai_contract::Race::Human,
            creation_alignment: aihack_ai_contract::Alignment::Lawful,
        }
    }

    pub fn llm_status(&self) -> &LlmUiStatus {
        &self.llm_status
    }

    pub fn soft_input(&self) -> Option<&str> {
        self.soft_input.as_deref()
    }

    pub fn take_llm_request(&mut self) -> Option<LlmRequestKind> {
        self.queued_llm_request.take()
    }

    pub fn dispatch_llm_request(&mut self, port: &dyn LocalLlmPort) {
        let Some(kind) = self.take_llm_request() else {
            return;
        };
        if self.outstanding_llm_request.is_some() {
            self.llm_status = LlmUiStatus::Busy;
            return;
        }
        let revision = self.revision();
        let observation = self.observation();
        let enqueue_result = port.enqueue(LlmRequestInput::from_observation(
            revision.clone(),
            &observation,
            kind.clone(),
        ));
        let Some(kind_index) = llm_kind_index(&kind) else {
            self.llm_status = LlmUiStatus::Invalid;
            return;
        };
        self.last_llm_enqueue[kind_index] = Some(self.clock.now());
        self.last_llm_request = Some(kind.clone());
        match enqueue_result {
            Ok(request_id) => {
                self.llm_status = LlmUiStatus::Pending {
                    kind: kind.clone(),
                    request_id: request_id.as_str().to_string(),
                };
                self.outstanding_llm_request = Some(OutstandingLlmRequest {
                    request_id,
                    revision,
                    kind,
                    ignored: false,
                });
            }
            Err(LlmEnqueueError::Disabled) => self.llm_status = LlmUiStatus::Disabled,
            Err(LlmEnqueueError::Busy { .. }) => self.llm_status = LlmUiStatus::Busy,
            Err(LlmEnqueueError::InvalidInput { .. }) => self.llm_status = LlmUiStatus::Invalid,
            Err(LlmEnqueueError::WorkerStopped) => self.llm_status = LlmUiStatus::Unavailable,
            Err(_) => self.llm_status = LlmUiStatus::Invalid,
        }
    }

    pub fn poll_llm_response(&mut self, port: &dyn LocalLlmPort) {
        while let Some(envelope) = port.try_recv() {
            self.accept_llm_response(envelope);
        }
    }

    pub fn accept_llm_response(&mut self, envelope: LlmResponseEnvelope) {
        if let Some(index) = self
            .ignored_request_ids
            .iter()
            .position(|request_id| request_id == &envelope.request_id)
        {
            self.ignored_request_ids.remove(index);
            return;
        }
        if validate_response_schema(envelope.schema_version).is_err() {
            self.outstanding_llm_request.take();
            self.llm_status = LlmUiStatus::Invalid;
            return;
        }
        let Some(outstanding) = self.outstanding_llm_request.as_ref() else {
            self.llm_status = LlmUiStatus::Invalid;
            return;
        };
        if envelope.request_id != outstanding.request_id {
            self.llm_status = LlmUiStatus::Invalid;
            return;
        }
        let outstanding = self.outstanding_llm_request.take().expect("checked above");
        if outstanding.ignored {
            self.llm_status = LlmUiStatus::Ready;
            return;
        }
        let current_revision = self.revision();
        if envelope.revision != outstanding.revision || envelope.revision != current_revision {
            self.llm_status = LlmUiStatus::Stale;
            return;
        }
        match envelope.result {
            Ok(payload) => self.accept_llm_payload(outstanding.kind, payload, current_revision),
            Err(error) => self.accept_llm_error(&outstanding.kind, error),
        }
    }

    fn accept_llm_payload(
        &mut self,
        expected_kind: LlmRequestKind,
        payload: LlmPayload,
        current_revision: ClientRevision,
    ) {
        match (expected_kind, payload) {
            (LlmRequestKind::Narrative, LlmPayload::Narrative(payload)) => {
                self.set_narrative_response(NarrativeResponse {
                    text: payload.text,
                    source: NarrativeSource::Provider,
                    timed_out: false,
                });
                self.llm_status = LlmUiStatus::Ready;
            }
            (LlmRequestKind::Decision, LlmPayload::Decision(payload)) => {
                match validate_decision_payload(
                    current_revision.clone(),
                    payload,
                    &current_revision,
                    &self.observation().action_space,
                ) {
                    Ok(validated) => {
                        self.set_decision_suggestion(
                            SuggestedAction {
                                action: validated.action(),
                                rationale: validated.rationale().to_string(),
                                source: DecisionSource::Provider,
                            },
                            None,
                        );
                        self.validated_decision = Some(validated);
                        self.llm_status = LlmUiStatus::Ready;
                    }
                    Err(error) => self.accept_llm_error(&LlmRequestKind::Decision, error),
                }
            }
            (LlmRequestKind::SoftAdjudication { .. }, LlmPayload::SoftAdjudication(payload)) => {
                self.set_soft_adjudication(SoftAdjudicationResponse {
                    payload,
                    source: SoftAdjudicationSource::Provider,
                });
                self.llm_status = LlmUiStatus::Ready;
            }
            _ => self.llm_status = LlmUiStatus::Invalid,
        }
    }

    fn accept_llm_error(&mut self, kind: &LlmRequestKind, error: LlmResponseError) {
        let timed_out = matches!(error, LlmResponseError::Timeout);
        self.llm_status = match error {
            LlmResponseError::Disabled => LlmUiStatus::Disabled,
            LlmResponseError::Timeout => LlmUiStatus::Timeout { kind: kind.clone() },
            LlmResponseError::Unavailable | LlmResponseError::HttpStatus { .. } => {
                LlmUiStatus::Unavailable
            }
            LlmResponseError::Stale => LlmUiStatus::Stale,
            _ => LlmUiStatus::Invalid,
        };
        match kind {
            LlmRequestKind::Narrative => self.set_narrative_response(NarrativeResponse {
                text: "Local narrator unavailable.".to_string(),
                source: NarrativeSource::Fallback,
                timed_out,
            }),
            LlmRequestKind::SoftAdjudication { .. } => {
                self.set_soft_adjudication(fallback_soft_adjudication())
            }
            LlmRequestKind::Decision => {}
            _ => {}
        }
    }

    fn queue_llm_request(&mut self, kind: LlmRequestKind) {
        if !self.llm_enabled {
            self.llm_status = LlmUiStatus::Disabled;
            return;
        }
        let Some(kind_index) = llm_kind_index(&kind) else {
            self.llm_status = LlmUiStatus::Invalid;
            return;
        };
        let now = self.clock.now();
        if self.last_llm_enqueue[kind_index]
            .is_some_and(|instant| now.saturating_sub(instant) < Duration::from_millis(250))
        {
            return;
        }
        if self.queued_llm_request.is_none() && self.outstanding_llm_request.is_none() {
            self.queued_llm_request = Some(kind);
            self.llm_status = LlmUiStatus::Connecting;
        }
    }

    pub fn observation(&self) -> Observation {
        self.client.observation()
    }

    pub fn revision(&self) -> ClientRevision {
        self.client.revision()
    }

    pub fn run_state(&self) -> RunState {
        self.client.run_state()
    }

    pub fn quick_save(&self) -> Result<(), GameError> {
        let storage = self
            .storage
            .as_ref()
            .ok_or_else(|| GameError::Io("TUI quick-save storage unavailable".to_string()))?;
        self.client.save_quick(&storage.slots)
    }

    pub fn quick_load(&mut self) -> Result<(), GameError> {
        let storage = self
            .storage
            .as_ref()
            .ok_or_else(|| GameError::Io("TUI quick-load storage unavailable".to_string()))?;
        self.client.load_quick(&storage.slots)?;
        self.reset_transients();
        Ok(())
    }

    pub fn ui_overlay(&self) -> &UiOverlay {
        &self.overlay
    }

    pub fn storage_error(&self) -> Option<StorageOperation> {
        match self.overlay {
            UiOverlay::StorageError { operation } => Some(operation),
            UiOverlay::None | UiOverlay::Inventory => None,
        }
    }

    pub fn project_effects(&mut self) -> Vec<UiEffectEvent> {
        let mut out = Vec::new();
        for event in &self.observation().last_events {
            if let Some(effect) =
                effects::project_event_with_config(event, self.next_effect_id, &self.config)
            {
                self.next_effect_id += 1;
                out.push(effect);
            }
        }
        out
    }

    pub fn set_narrative_response(&mut self, response: NarrativeResponse) {
        self.latest_narrative = Some(response);
    }

    pub fn set_decision_suggestion(&mut self, suggestion: SuggestedAction, accepted: Option<bool>) {
        self.latest_decision = Some((suggestion, accepted));
    }

    pub fn set_soft_adjudication(&mut self, response: SoftAdjudicationResponse) {
        self.latest_soft_adjudication = Some(response);
    }

    pub fn narrative_lines(&self) -> Vec<String> {
        self.latest_narrative
            .as_ref()
            .map(narrative_log_lines)
            .unwrap_or_else(|| {
                vec![
                    "Narrative(idle)".to_string(),
                    "narrative not requested".to_string(),
                ]
            })
    }

    pub fn decision_lines(&self) -> Vec<String> {
        self.latest_decision
            .as_ref()
            .map(|(suggestion, accepted)| decision_log_lines(suggestion, *accepted))
            .unwrap_or_else(|| {
                vec![
                    "Decision(idle)".to_string(),
                    "decision support not requested".to_string(),
                ]
            })
    }

    pub fn soft_adjudication_lines(&self) -> Vec<String> {
        self.latest_soft_adjudication
            .as_ref()
            .map(soft_adjudication_lines)
            .unwrap_or_else(|| {
                vec![
                    "Soft judgment · idle".to_string(),
                    "soft adjudication not requested".to_string(),
                ]
            })
    }

    fn llm_result_lines(&self) -> Vec<String> {
        if let Some(response) = self.latest_soft_adjudication.as_ref() {
            soft_adjudication_lines(response)
        } else if let Some((suggestion, accepted)) = self.latest_decision.as_ref() {
            decision_log_lines(suggestion, *accepted)
        } else {
            Vec::new()
        }
    }

    fn has_llm_result(&self) -> bool {
        self.latest_narrative.is_some()
            || self.latest_decision.is_some()
            || self.latest_soft_adjudication.is_some()
            || self.outstanding_llm_request.is_some()
    }

    fn dismiss_llm_result(&mut self) {
        self.latest_narrative = None;
        self.latest_decision = None;
        self.latest_soft_adjudication = None;
        self.validated_decision = None;
        if let Some(outstanding) = self.outstanding_llm_request.as_mut() {
            outstanding.ignored = true;
        }
        self.llm_status = if self.llm_enabled {
            LlmUiStatus::Ready
        } else {
            LlmUiStatus::Disabled
        };
    }

    fn reset_transients(&mut self) {
        self.count_input = None;
        self.motion_input = None;
        self.directory = None;
        self.input_notice = None;
        self.menu = None;
        if let Some(outstanding) = self.outstanding_llm_request.take() {
            if self.ignored_request_ids.len() == 16 {
                self.ignored_request_ids.remove(0);
            }
            self.ignored_request_ids.push(outstanding.request_id);
        }
        self.next_effect_id = 1;
        self.latest_narrative = None;
        self.latest_decision = None;
        self.latest_soft_adjudication = None;
        self.soft_input = None;
        self.queued_llm_request = None;
        self.last_llm_request = None;
        self.validated_decision = None;
        self.last_llm_enqueue = [None; 3];
        self.hovered_pos = None;
        self.focused_panel = UiPanel::Map;
        self.overlay = UiOverlay::None;
        self.debug_observation_visible = false;
        self.active_labels.clear();
        self.last_label_update_turn = 0;
        self.hero_name.clear();
        self.manual_start = false;
        self.editing_name = None;
        self.creation_role = None;
        self.creation_race = aihack_ai_contract::Race::Human;
        self.creation_alignment = aihack_ai_contract::Alignment::Lawful;
        self.llm_status = if self.llm_enabled {
            LlmUiStatus::Ready
        } else {
            LlmUiStatus::Disabled
        };
    }

    pub fn hovered_pos(&self) -> Option<crate::core::Pos> {
        self.hovered_pos
    }

    pub fn focused_panel(&self) -> UiPanel {
        self.focused_panel
    }

    pub fn theme(&self) -> UiTheme {
        UiTheme::from_high_contrast(self.config.high_contrast)
    }

    pub fn supports_terminal_size(&self, width: u16, height: u16) -> bool {
        width >= self.config.min_terminal_width && height >= self.config.min_terminal_height
    }

    pub fn run_single_frame(&mut self, width: u16, height: u16) -> Result<TuiLayout, String> {
        let layout = compute_layout(width, height);
        layout.validate()?;
        Ok(layout)
    }

    pub fn viewport_for_observation(&self, layout: TuiLayout) -> Viewport {
        Viewport::for_observation(&self.observation(), layout.map)
    }

    // 키보드 필터와 마우스 적중 검사 전에 호출되므로 선택 상태를 변경하지 않는다.
    /// 헤더 없는 이전 키 기록은 준비 턴까지 보존한다.
    pub fn with_manual_start(mut self) -> Self {
        self.manual_start = true;
        self
    }

    fn identity(&self, obs: &Observation) -> String {
        let Some(c) = obs.campaign.as_ref() else {
            return String::new();
        };
        let role = c.role.display_name();
        self.client
            .hero_name()
            .map_or_else(|| role.into(), |n| format!("{n} · {role}"))
    }

    fn status_identity(&self, obs: &Observation, width: u16) -> String {
        let mut title = format!("STATUS {}", self.identity(obs));
        if ratatui::text::Line::raw(&title).width() > usize::from(width) {
            while !title.is_empty()
                && ratatui::text::Line::raw(&title).width() >= usize::from(width)
            {
                aihack_runtime::creation::erase_last(&mut title);
            }
            title.push('…');
        }
        title
    }

    fn creation_lines(&self) -> Vec<String> {
        let mut lines = render_panels::character_creation_lines_with_selection(
            self.creation_role,
            self.creation_race,
            self.creation_alignment,
        );
        let role = self
            .creation_role
            .unwrap_or(aihack_ai_contract::Role::Knight);
        if let Some((w, cap)) = aihack_runtime::creation::starting_load(role, self.creation_race) {
            lines.push(format!("  Load {w}/{cap} · {} free", cap - w));
        }
        if self.manual_start {
            lines.push("  [F3] Manual replay · AC 10 · no name".into());
        } else if let Some(raw) = &self.editing_name {
            lines.push(format!("  Name > {raw}_"));
            lines.push(
                if self.input_notice.is_some() {
                    "  Invalid name: 1-12 letters/digits, spaces or hyphens"
                } else {
                    "  Enter: keep   Esc: discard   12 characters max"
                }
                .into(),
            );
        } else {
            lines.push(format!(
                "  [F2] Name: {}  [F3] Old replay",
                if self.hero_name.is_empty() {
                    role.display_name()
                } else {
                    &self.hero_name
                }
            ));
        }
        lines
    }

    fn creation_candidate(&self, role: aihack_ai_contract::Role) -> UiCommandCandidate {
        use aihack_ai_contract::CommandIntent;
        if self.creation_role.is_some() {
            let race = if role.allowed_races().contains(&self.creation_race) {
                self.creation_race
            } else {
                role.default_race()
            };
            let alignment = if role.allowed_alignments().contains(&self.creation_alignment) {
                self.creation_alignment
            } else {
                role.default_alignment()
            };
            UiCommandCandidate::Command(CommandIntent::StartCampaignWithBuild {
                role,
                race,
                alignment,
            })
        } else {
            UiCommandCandidate::Command(CommandIntent::StartCampaign { role })
        }
    }

    fn inventory_candidate_for_letter(&self, letter: char) -> Option<UiCommandCandidate> {
        use aihack_ai_contract::{CommandIntent, InventoryAction, ItemKind};

        let observation = self.observation();
        let item = observation
            .inventory
            .iter()
            .find(|item| item.letter.0 == letter)?;
        let intent = match self.run_state() {
            RunState::AwaitingInventorySelection { action } => match action {
                InventoryAction::Drop => CommandIntent::Drop { item: item.item },
                InventoryAction::Wield => CommandIntent::Wield { item: item.item },
                InventoryAction::Wear => CommandIntent::Wear { item: item.item },
                InventoryAction::Quaff => CommandIntent::Quaff { item: item.item },
                InventoryAction::Eat => CommandIntent::Eat { item: item.item },
                InventoryAction::Read => CommandIntent::Read { item: item.item },
                InventoryAction::PutOn => CommandIntent::PutOn { item: item.item },
                InventoryAction::Sell => CommandIntent::Sell { item: item.item },
                InventoryAction::Offer => CommandIntent::Offer { item: item.item },
            },
            _ => match item
                .item_class
                .or_else(|| aihack_runtime::item_class(item.kind))
            {
                Some(aihack_ai_contract::ItemClass::Weapon) => {
                    CommandIntent::Wield { item: item.item }
                }
                Some(aihack_ai_contract::ItemClass::Armor) => {
                    CommandIntent::Wear { item: item.item }
                }
                Some(
                    aihack_ai_contract::ItemClass::Ring | aihack_ai_contract::ItemClass::Amulet,
                ) => CommandIntent::PutOn { item: item.item },
                Some(aihack_ai_contract::ItemClass::Potion) => {
                    CommandIntent::Quaff { item: item.item }
                }
                Some(aihack_ai_contract::ItemClass::Food) => CommandIntent::Eat { item: item.item },
                Some(aihack_ai_contract::ItemClass::Corpse) => {
                    CommandIntent::Eat { item: item.item }
                }
                Some(
                    aihack_ai_contract::ItemClass::Scroll
                    | aihack_ai_contract::ItemClass::Spellbook,
                ) => CommandIntent::Read { item: item.item },
                Some(aihack_ai_contract::ItemClass::Tool) => {
                    return play_menu::apply_candidate(&observation, item.item)
                }
                Some(
                    aihack_ai_contract::ItemClass::Wand
                    | aihack_ai_contract::ItemClass::Rock
                    | aihack_ai_contract::ItemClass::Quest
                    | aihack_ai_contract::ItemClass::Gem,
                )
                | None => {
                    let _ = ItemKind::Dagger;
                    return None;
                }
            },
        };
        observation
            .legal_actions
            .contains(&intent)
            .then_some(UiCommandCandidate::Command(intent))
    }

    fn cycle_focus(&mut self, backwards: bool) {
        const ORDER: [UiPanel; 6] = [
            UiPanel::Map,
            UiPanel::Status,
            UiPanel::Inventory,
            UiPanel::Inspect,
            UiPanel::Log,
            UiPanel::Command,
        ];
        let index = ORDER
            .iter()
            .position(|panel| *panel == self.focused_panel)
            .unwrap_or(0);
        let next = if backwards {
            (index + ORDER.len() - 1) % ORDER.len()
        } else {
            (index + 1) % ORDER.len()
        };
        self.focused_panel = ORDER[next];
    }

    // 키·마우스·검증된 AI 제안을 같은 표시·라벨·거절 경로로 처리한다.
    fn control(&mut self, action: &str) {
        if let Some(client) = self.client.controls() {
            self.input_notice = Some(match client.control(action) {
                Ok(_) => client.progress().message,
                Err(_) => "Unavailable here".into(),
            });
        }
    }
    pub fn advance_pending(&mut self) -> bool {
        let Some(step) = self.client.controls().and_then(|c| c.progress().next) else {
            return false;
        };
        self.control(&step);
        true
    }
    fn submit_ui_command(&mut self, intent: aihack_ai_contract::CommandIntent) -> bool {
        use aihack_ai_contract::CommandIntent as C;
        if !self.manual_start
            && matches!(
                intent,
                C::StartCampaign { .. } | C::StartCampaignWithBuild { .. }
            )
        {
            let accepted = self.client.start_hero(intent, &self.hero_name);
            if accepted {
                self.hero_name.clear()
            } else {
                self.input_notice = Some("Invalid build".into())
            }
            return accepted;
        }
        let outcome = self.client.submit(intent);
        if intent == aihack_ai_contract::CommandIntent::ShowInventory && outcome.accepted {
            self.overlay = UiOverlay::Inventory;
            self.menu = Some(play_menu::inventory_menu(&self.observation()));
            self.focused_panel = UiPanel::Inventory;
        } else {
            self.overlay = UiOverlay::None;
            self.menu = None;
            if !outcome.accepted {
                // 엔진 오류의 내부 좌표와 숨은 타일 이름은 로그에 전달하지 않는다.
                self.input_notice = Some("Action rejected. No turn spent.".into());
            }
        }
        // 턴이 진행된 경우에만 새 자동 라벨을 수집한다.
        if outcome.turn_advanced {
            let observation = self.observation();
            let current_time_ms = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64;
            self.active_labels = labels::collect_auto_labels(&observation, current_time_ms);
            if intent == aihack_ai_contract::CommandIntent::Search
                && observation.player.hp * 10 > observation.player.max_hp * 3
                && observation
                    .last_events
                    .iter()
                    .rev()
                    .take_while(|e| !matches!(e, aihack_ai_contract::GameEvent::TurnStarted { .. }))
                    .all(|e| {
                        matches!(
                            e,
                            aihack_ai_contract::GameEvent::EntityMoved { .. }
                                | aihack_ai_contract::GameEvent::AttackResolved { hit: false, .. }
                        )
                    })
            {
                self.input_notice = Some("Search complete. Nothing new found.".into());
            }
        }
        if let Some(client) = self.client.controls() {
            let message = client.progress().message;
            if !message.is_empty() {
                self.input_notice = Some(message)
            }
        }
        outcome.accepted
    }

    pub fn handle_candidate_owned(
        &mut self,
        candidate: UiCommandCandidate,
    ) -> Result<bool, GameError> {
        if !matches!(
            candidate,
            UiCommandCandidate::Inspect(_)
                | UiCommandCandidate::Focus(_)
                | UiCommandCandidate::FocusNext
                | UiCommandCandidate::FocusPrevious
        ) {
            self.input_notice = None;
        }
        // 마우스로 열거나 확정한 모달도 이전 이동의 반복을 이어받지 않는다.
        if !self.candidate_is_repeat_safe(&candidate) {
            self.transition_gesture.playing_press = None;
        }
        if matches!(
            candidate,
            UiCommandCandidate::Save
                | UiCommandCandidate::Load
                | UiCommandCandidate::LlmJudge
                | UiCommandCandidate::LlmNarrative
                | UiCommandCandidate::LlmSuggest
                | UiCommandCandidate::ToggleDebug
        ) {
            self.menu = None;
            self.overlay = UiOverlay::None;
        }
        match candidate {
            UiCommandCandidate::BeginAction(key) => {
                self.menu = Some(play_menu::action_menu(&self.observation(), key, None));
                Ok(false)
            }
            UiCommandCandidate::ChooseItem { action, item } => {
                self.menu = Some(if action == 'i' {
                    play_menu::item_menu(&self.observation(), item)
                } else {
                    play_menu::action_menu(&self.observation(), action, Some(item))
                });
                Ok(false)
            }
            UiCommandCandidate::ChooseSpell(spell) => {
                self.menu = Some(play_menu::spell_direction_menu(&self.observation(), spell));
                Ok(false)
            }
            UiCommandCandidate::ChooseWish(wand) => {
                self.menu = Some(play_menu::wish_menu_from_obs(&self.observation(), wand));
                Ok(false)
            }
            UiCommandCandidate::ChooseIdentifyTarget(scroll) => {
                self.menu = Some(play_menu::identify_target_menu(&self.observation(), scroll));
                Ok(false)
            }
            UiCommandCandidate::ChooseContainer(container) => {
                self.menu = Some(play_menu::container_menu(&self.observation(), container));
                Ok(false)
            }
            UiCommandCandidate::ChooseDipSource(item) => {
                self.menu = Some(play_menu::dip_target_menu(&self.observation(), item));
                Ok(false)
            }
            UiCommandCandidate::ChooseEngraveMethod(method) => {
                self.menu = Some(play_menu::engrave_text_menu(&self.observation(), method));
                Ok(false)
            }
            UiCommandCandidate::MenuPage(forward) => {
                if let Some(menu) = &mut self.menu {
                    let max = menu.entries.len().saturating_sub(1) / play_menu::PAGE_SIZE;
                    menu.page = if forward {
                        (menu.page + 1).min(max)
                    } else {
                        menu.page.saturating_sub(1)
                    };
                }
                Ok(false)
            }
            UiCommandCandidate::OpenCommands => {
                self.menu = Some(play_menu::commands_menu(
                    &self.observation(),
                    self.llm_enabled,
                ));
                Ok(false)
            }
            UiCommandCandidate::ShowMessages => {
                let obs = self.observation();
                let mut history = play_menu::history(&obs);
                if obs.campaign.is_some() {
                    history
                        .title
                        .push_str(&format!(" · {}", self.identity(&obs)))
                }
                self.menu = Some(history);
                Ok(false)
            }
            UiCommandCandidate::ConfirmQuit => Ok(true),
            UiCommandCandidate::Command(intent) => {
                // 마우스 이동 후보도 키보드와 동일한 공개 경계에서 차단한다.
                if let aihack_ai_contract::CommandIntent::Move(dir) = intent {
                    if let Some(reason) =
                        aihack_runtime::adapter::move_block(&self.observation(), dir)
                    {
                        self.input_notice = Some(reason);
                        return Ok(false);
                    }
                }
                self.submit_ui_command(intent);
                Ok(false)
            }
            UiCommandCandidate::Inspect(pos) => {
                self.hovered_pos = Some(pos);
                self.focused_panel = UiPanel::Inspect;
                Ok(false)
            }
            UiCommandCandidate::Focus(panel) => {
                self.focused_panel = panel;
                Ok(false)
            }
            UiCommandCandidate::Save => {
                if self.quick_save().is_err() {
                    self.overlay = UiOverlay::StorageError {
                        operation: StorageOperation::Save,
                    };
                } else {
                    self.overlay = UiOverlay::None;
                }
                Ok(false)
            }
            UiCommandCandidate::Load => {
                if self.quick_load().is_err() {
                    self.overlay = UiOverlay::StorageError {
                        operation: StorageOperation::Load,
                    };
                }
                Ok(false)
            }
            UiCommandCandidate::Quit => {
                if matches!(
                    self.run_state(),
                    RunState::Title | RunState::GameOver { .. } | RunState::Victory { .. }
                ) {
                    return Ok(true);
                }
                self.menu = Some(play_menu::PlayMenu::confirmation(
                    "Quit this run?",
                    vec![
                        play_menu::Entry {
                            key: 'y',
                            label: "Quit without saving".into(),
                            candidate: UiCommandCandidate::ConfirmQuit,
                        },
                        play_menu::Entry {
                            key: 'n',
                            label: "Keep playing".into(),
                            candidate: UiCommandCandidate::CloseOverlay,
                        },
                    ],
                ));
                Ok(false)
            }
            UiCommandCandidate::NewRun => {
                if self.client.start_new_run().is_err() {
                    self.overlay = UiOverlay::StorageError {
                        operation: StorageOperation::NewRun,
                    };
                    return Ok(false);
                }
                self.reset_transients();
                Ok(false)
            }
            UiCommandCandidate::CloseOverlay => {
                self.menu = None;
                self.overlay = UiOverlay::None;
                self.focused_panel = UiPanel::Map;
                Ok(false)
            }
            UiCommandCandidate::BackToTitle => {
                if self.client.back_to_title().is_err() {
                    self.overlay = UiOverlay::StorageError {
                        operation: StorageOperation::NewRun,
                    };
                } else {
                    self.reset_transients();
                }
                Ok(false)
            }
            UiCommandCandidate::CreationCycleRole(forward) => {
                use aihack_ai_contract::Role;
                let len = Role::ALL.len();
                let curr = self.creation_role.unwrap_or(Role::Knight);
                let idx = Role::ALL.iter().position(|r| *r == curr).unwrap_or(0);
                let next = Role::ALL[if forward {
                    (idx + 1) % len
                } else {
                    (idx + len - 1) % len
                }];
                self.creation_role = Some(next);
                if !next.allowed_races().contains(&self.creation_race) {
                    self.creation_race = next.default_race();
                }
                if !next.allowed_alignments().contains(&self.creation_alignment) {
                    self.creation_alignment = next.default_alignment();
                }
                Ok(false)
            }
            UiCommandCandidate::CreationCycleRace => {
                use aihack_ai_contract::{Race, Role};
                let idx = Race::ALL
                    .iter()
                    .position(|r| *r == self.creation_race)
                    .unwrap_or(0);
                self.creation_race = Race::ALL[(idx + 1) % Race::ALL.len()];
                if self.creation_role.is_none() {
                    self.creation_role = Some(Role::Knight);
                }
                Ok(false)
            }
            UiCommandCandidate::CreationCycleAlignment => {
                use aihack_ai_contract::{Alignment, Role};
                let idx = Alignment::ALL
                    .iter()
                    .position(|a| *a == self.creation_alignment)
                    .unwrap_or(0);
                self.creation_alignment = Alignment::ALL[(idx + 1) % Alignment::ALL.len()];
                if self.creation_role.is_none() {
                    self.creation_role = Some(Role::Knight);
                }
                Ok(false)
            }
            UiCommandCandidate::InventoryLetter(letter) => {
                match self.inventory_candidate_for_letter(letter) {
                    Some(UiCommandCandidate::Command(intent)) => {
                        if self.submit_ui_command(intent) {
                            self.focused_panel = UiPanel::Map;
                        }
                    }
                    Some(candidate) => return self.handle_candidate_owned(candidate),
                    None => {}
                }
                Ok(false)
            }
            UiCommandCandidate::FocusNext => {
                self.cycle_focus(false);
                Ok(false)
            }
            UiCommandCandidate::FocusPrevious => {
                self.cycle_focus(true);
                Ok(false)
            }
            UiCommandCandidate::ToggleDebug => {
                self.debug_observation_visible = !self.debug_observation_visible;
                Ok(false)
            }
            UiCommandCandidate::DismissLlmResult => {
                self.dismiss_llm_result();
                Ok(false)
            }
            UiCommandCandidate::LlmNarrative => {
                self.queue_llm_request(LlmRequestKind::Narrative);
                Ok(false)
            }
            UiCommandCandidate::LlmSuggest => {
                self.queue_llm_request(LlmRequestKind::Decision);
                Ok(false)
            }
            UiCommandCandidate::LlmJudge => {
                if self.llm_enabled {
                    self.soft_input = Some(String::new());
                } else {
                    self.llm_status = LlmUiStatus::Disabled;
                }
                Ok(false)
            }
            UiCommandCandidate::LlmInput(character) => {
                if let Some(input) = self.soft_input.as_mut() {
                    if !character.is_control() && input.chars().count() < 240 {
                        input.push(character);
                    }
                }
                Ok(false)
            }
            UiCommandCandidate::LlmBackspace => {
                if let Some(input) = self.soft_input.as_mut() {
                    input.pop();
                }
                Ok(false)
            }
            UiCommandCandidate::LlmSubmitInput => {
                if let Some(input) = self.soft_input.as_ref() {
                    match validate_user_text(input) {
                        Ok(user_text) => {
                            self.soft_input = None;
                            self.queue_llm_request(LlmRequestKind::SoftAdjudication { user_text });
                        }
                        Err(_) => self.llm_status = LlmUiStatus::Invalid,
                    }
                }
                Ok(false)
            }
            UiCommandCandidate::LlmCancelInput => {
                self.soft_input = None;
                self.llm_status = if self.llm_enabled {
                    LlmUiStatus::Ready
                } else {
                    LlmUiStatus::Disabled
                };
                Ok(false)
            }
            UiCommandCandidate::LlmApply => {
                let Some(validated) = self.validated_decision.take() else {
                    return Ok(false);
                };
                if validated.revision() != &self.revision()
                    || !self
                        .observation()
                        .action_space
                        .commands
                        .contains(&validated.action())
                {
                    self.llm_status = LlmUiStatus::Stale;
                    return Ok(false);
                }
                if let aihack_ai_contract::ActionIntent::Command(command) = validated.action() {
                    let applied = self.submit_ui_command(command);
                    if let Some((_, accepted)) = self.latest_decision.as_mut() {
                        *accepted = Some(applied);
                    }
                }
                Ok(false)
            }
            UiCommandCandidate::LlmRetry => {
                if self.outstanding_llm_request.is_none() {
                    if let Some(kind) = self.last_llm_request.clone() {
                        self.queue_llm_request(kind);
                    }
                }
                Ok(false)
            }
        }
    }

    /// 합성 Release를 독립 gesture로 신뢰할 수 없는 transport에서 quiet/drain을 종료 조건으로 쓴다.
    pub fn release_transition_gesture_on_idle(&mut self) {
        if self.transition_gesture.blocked.is_none() {
            self.transition_gesture.consecutive_idle_polls = 0;
            return;
        }
        self.transition_gesture.consecutive_idle_polls = self
            .transition_gesture
            .consecutive_idle_polls
            .saturating_add(1);
        let quiet_window_elapsed = self
            .transition_gesture
            .blocked_until
            .is_some_and(|deadline| self.clock.now() >= deadline);
        if self.transition_gesture.consecutive_idle_polls >= 2 && quiet_window_elapsed {
            self.transition_gesture.blocked = None;
            self.transition_gesture.consecutive_idle_polls = 0;
            self.transition_gesture.blocked_until = None;
        }
    }

    fn filter_keyboard_candidate(
        &mut self,
        key: &KeyEvent,
        candidate: Option<UiCommandCandidate>,
    ) -> Option<UiCommandCandidate> {
        let continues_play = self
            .transition_gesture
            .playing_press
            .as_ref()
            .is_some_and(|press| press.matches(key));
        if key.kind == KeyEventKind::Release {
            if continues_play {
                self.transition_gesture.playing_press = None;
            }
            return None;
        }

        let candidate_repeat_safe = candidate
            .as_ref()
            .is_some_and(|candidate| self.candidate_is_repeat_safe(candidate));
        if let Some(blocked) = self.transition_gesture.blocked.as_ref() {
            let followup = key.kind == KeyEventKind::Press
                && candidate.is_some()
                && self
                    .menu
                    .as_ref()
                    .is_some_and(play_menu::PlayMenu::allows_followup);
            if blocked.matches(key) || (!candidate_repeat_safe && !followup) {
                self.transition_gesture.consecutive_idle_polls = 0;
                self.transition_gesture.blocked_until =
                    Some(self.clock.now() + TRANSITION_GESTURE_QUIET_WINDOW);
                return None;
            }
        }
        // 포커스는 진행 중인 이동의 출처나 직전 선택 키 보호를 바꾸지 않는다.
        if matches!(
            candidate,
            Some(
                UiCommandCandidate::FocusNext
                    | UiCommandCandidate::FocusPrevious
                    | UiCommandCandidate::Focus(_)
            )
        ) {
            return candidate;
        }

        let candidate = candidate?;
        let playing_command =
            candidate_repeat_safe && matches!(candidate, UiCommandCandidate::Command(_));
        if key.kind == KeyEventKind::Repeat {
            return (candidate_repeat_safe && (!playing_command || continues_play))
                .then_some(candidate);
        }
        if !candidate_repeat_safe {
            self.transition_gesture.playing_press = None;
            self.transition_gesture.blocked = Some(KeyGesture::from_event(key));
            self.transition_gesture.consecutive_idle_polls = 0;
            self.transition_gesture.blocked_until =
                Some(self.clock.now() + TRANSITION_GESTURE_QUIET_WINDOW);
        } else {
            self.transition_gesture = TransitionGestureGate {
                playing_press: playing_command.then(|| KeyGesture::from_event(key)),
                ..Default::default()
            };
        }
        Some(candidate)
    }

    fn candidate_is_repeat_safe(&self, candidate: &UiCommandCandidate) -> bool {
        match candidate {
            UiCommandCandidate::LlmInput(_) | UiCommandCandidate::LlmBackspace => {
                self.soft_input.is_some()
            }
            UiCommandCandidate::Focus(_)
            | UiCommandCandidate::FocusNext
            | UiCommandCandidate::FocusPrevious => true,
            UiCommandCandidate::Command(
                aihack_ai_contract::CommandIntent::Move(_)
                | aihack_ai_contract::CommandIntent::Wait,
            ) => {
                self.overlay == UiOverlay::None
                    && self.menu.is_none()
                    && self.soft_input.is_none()
                    && self.run_state() == RunState::Playing
            }
            _ => false,
        }
    }
}

fn llm_kind_index(kind: &LlmRequestKind) -> Option<usize> {
    match kind {
        LlmRequestKind::Narrative => Some(0),
        LlmRequestKind::Decision => Some(1),
        LlmRequestKind::SoftAdjudication { .. } => Some(2),
        _ => None,
    }
}

/// RunState에 따라 Title -> CharacterCreation -> Playing <-> GameOver 화면을 분기한다.
pub fn run_tui(seed: u64) -> Result<(), Box<dyn std::error::Error>> {
    run_tui_with_config(seed, UiRuntimeConfig::default())
}

pub fn run_tui_with_config(
    seed: u64,
    ui_config: UiRuntimeConfig,
) -> Result<(), Box<dyn std::error::Error>> {
    run_tui_with_config_and_save_dir(seed, ui_config, Path::new("runtime/tui"))
}

pub fn run_tui_with_config_and_save_dir(
    seed: u64,
    ui_config: UiRuntimeConfig,
    save_dir: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let llm_config = LocalLlmConfig::from_env().map_err(|error| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("invalid local LLM configuration: {error:?}"),
        )
    })?;
    let llm_enabled = llm_config.enabled();
    let service = LocalLlmService::from_config(llm_config)
        .map_err(|error| std::io::Error::other(format!("local LLM startup failed: {error:?}")))?;
    run_tui_with_service(seed, service, llm_enabled, ui_config, save_dir)
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct TerminalRestoreState {
    cursor_hidden: bool,
    mouse_capture: bool,
    raw_mode: bool,
    alternate_screen: bool,
}

trait TerminalRestoreOps {
    fn show_cursor(&mut self) -> std::io::Result<()>;
    fn disable_mouse_capture(&mut self) -> std::io::Result<()>;
    fn disable_raw_mode(&mut self) -> std::io::Result<()>;
    fn leave_alternate_screen(&mut self) -> std::io::Result<()>;
}

trait TerminalSetupOps {
    fn enter_alternate_screen(&mut self) -> std::io::Result<()>;
    fn enable_raw_mode(&mut self) -> std::io::Result<()>;
    fn enable_mouse_capture(&mut self) -> std::io::Result<()>;
    fn hide_cursor(&mut self) -> std::io::Result<()>;
}

struct CrosstermSetupOps<'a> {
    stdout: &'a mut std::io::Stdout,
}

impl TerminalSetupOps for CrosstermSetupOps<'_> {
    fn enter_alternate_screen(&mut self) -> std::io::Result<()> {
        self.stdout.execute(EnterAlternateScreen).map(|_| ())
    }

    fn enable_raw_mode(&mut self) -> std::io::Result<()> {
        terminal::enable_raw_mode()
    }

    fn enable_mouse_capture(&mut self) -> std::io::Result<()> {
        self.stdout
            .execute(EnableMouseCapture)?
            .execute(event::EnableFocusChange)
            .map(|_| ())
    }

    fn hide_cursor(&mut self) -> std::io::Result<()> {
        self.stdout.execute(cursor::Hide).map(|_| ())
    }
}

struct CrosstermRestoreOps;

impl TerminalRestoreOps for CrosstermRestoreOps {
    fn show_cursor(&mut self) -> std::io::Result<()> {
        std::io::stdout().execute(cursor::Show).map(|_| ())
    }

    fn disable_mouse_capture(&mut self) -> std::io::Result<()> {
        std::io::stdout()
            .execute(event::DisableFocusChange)?
            .execute(DisableMouseCapture)
            .map(|_| ())
    }

    fn disable_raw_mode(&mut self) -> std::io::Result<()> {
        terminal::disable_raw_mode()
    }

    fn leave_alternate_screen(&mut self) -> std::io::Result<()> {
        std::io::stdout().execute(LeaveAlternateScreen).map(|_| ())
    }
}

fn setup_terminal_state(
    state: &mut TerminalRestoreState,
    ops: &mut impl TerminalSetupOps,
    enable_mouse: bool,
) -> std::io::Result<()> {
    ops.enter_alternate_screen()?;
    state.alternate_screen = true;
    ops.enable_raw_mode()?;
    state.raw_mode = true;
    if enable_mouse {
        ops.enable_mouse_capture()?;
        state.mouse_capture = true;
    }
    ops.hide_cursor()?;
    state.cursor_hidden = true;
    Ok(())
}

fn restore_terminal_state(
    state: &mut TerminalRestoreState,
    ops: &mut impl TerminalRestoreOps,
) -> std::io::Result<()> {
    let mut first_error = None;
    let mut attempt = |result: std::io::Result<()>| {
        if let Err(error) = result {
            if first_error.is_none() {
                first_error = Some(error);
            }
        }
    };

    if state.cursor_hidden {
        attempt(ops.show_cursor());
        state.cursor_hidden = false;
    }
    if state.mouse_capture {
        attempt(ops.disable_mouse_capture());
        state.mouse_capture = false;
    }
    if state.raw_mode {
        attempt(ops.disable_raw_mode());
        state.raw_mode = false;
    }
    if state.alternate_screen {
        attempt(ops.leave_alternate_screen());
        state.alternate_screen = false;
    }
    first_error.map_or(Ok(()), Err)
}

fn run_with_terminal_restore<T, E>(
    state: &mut TerminalRestoreState,
    ops: &mut impl TerminalRestoreOps,
    run: impl FnOnce() -> Result<T, E>,
) -> Result<T, E>
where
    E: From<std::io::Error>,
{
    let run_result = run();
    let restore_result = restore_terminal_state(state, ops).map_err(E::from);
    match run_result {
        Ok(value) => restore_result.map(|()| value),
        Err(error) => {
            let _ = restore_result;
            Err(error)
        }
    }
}

#[derive(Default)]
struct TerminalSessionGuard {
    state: TerminalRestoreState,
}

impl TerminalSessionGuard {
    fn restore(&mut self) -> std::io::Result<()> {
        restore_terminal_state(&mut self.state, &mut CrosstermRestoreOps)
    }
}

impl Drop for TerminalSessionGuard {
    fn drop(&mut self) {
        let _ = self.restore();
    }
}

fn run_tui_with_service(
    seed: u64,
    mut llm_service: LocalLlmService,
    llm_enabled: bool,
    ui_config: UiRuntimeConfig,
    save_dir: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut stdout = std::io::stdout();
    let mut terminal_guard = TerminalSessionGuard::default();
    {
        let mut setup_ops = CrosstermSetupOps {
            stdout: &mut stdout,
        };
        setup_terminal_state(
            &mut terminal_guard.state,
            &mut setup_ops,
            ui_config.enable_mouse,
        )?;
    }
    let mut restore_ops = CrosstermRestoreOps;
    let run_result = run_with_terminal_restore(
        &mut terminal_guard.state,
        &mut restore_ops,
        || -> Result<(), Box<dyn std::error::Error>> {
            let backend = CrosstermBackend::new(stdout);
            let mut terminal = Terminal::new(backend)?;
            let mut app =
                TuiApp::new_with_llm_enabled(SessionAdapter::new(seed)?, ui_config, llm_enabled)
                    .with_save_directory(save_dir)?;
            let mut last_step = std::time::Instant::now();
            loop {
                app.poll_llm_response(&llm_service);
                terminal.draw(|frame| render_frame(frame, &mut app))?;
                let size = terminal.size()?;
                if event::poll(Duration::from_millis(50))? {
                    let input_event = event::read()?;
                    last_step = std::time::Instant::now();
                    let candidate =
                        runtime_event_to_candidate(input_event, size.width, size.height, &mut app);
                    if let Some(candidate) = candidate {
                        if app.handle_candidate_owned(candidate)? {
                            break;
                        }
                        app.dispatch_llm_request(&llm_service);
                    }
                } else {
                    app.release_transition_gesture_on_idle();
                    if last_step.elapsed() >= Duration::from_millis(180)
                        && app.supports_terminal_size(size.width, size.height)
                        && app.advance_pending()
                    {
                        last_step = std::time::Instant::now();
                    }
                }
            }
            Ok(())
        },
    );

    // 외부 응답이 지연되어도 terminal cleanup을 마친 뒤 worker 종료를 기다린다.
    let _worker_stopped = llm_service.shutdown_with_grace(Duration::from_millis(250));

    run_result?;
    Ok(())
}

/// 실행 루프와 버퍼 회귀가 동일한 화면 그리기를 사용한다.
pub fn render_frame(frame: &mut ratatui::Frame, app: &mut TuiApp) {
    let size = frame.area();
    if !app.supports_terminal_size(size.width, size.height) {
        frame.render_widget(
            render_panels::ThemedTextPanel {
                title: "TUI",
                lines: vec!["terminal requires 60x24; resize or press Q/Esc to exit".to_string()],
                theme: app.theme(),
            },
            size,
        );
        return;
    }
    match app.run_state() {
        crate::core::session::RunState::Title => render_title_screen(frame, size, app.theme()),
        crate::core::session::RunState::CharacterCreation => {
            render_character_creation_screen(frame, size, app)
        }
        crate::core::session::RunState::Playing
        | crate::core::session::RunState::AwaitingDirection { .. }
        | crate::core::session::RunState::AwaitingInventorySelection { .. }
        | crate::core::session::RunState::MorePrompt => render_play_screen(frame, size, app),
        crate::core::session::RunState::GameOver { cause, final_score } => {
            render_game_over_screen(frame, size, app, cause, final_score)
        }
        RunState::Victory { final_score } => {
            frame.render_widget(
                render_panels::ThemedTextPanel {
                    title: &format!("ASCENDED {}", app.identity(&app.observation())),
                    lines: render_panels::victory_lines(final_score),
                    theme: app.theme(),
                },
                size,
            );
        }
    }
    if let Some(browser) = &app.directory {
        browser.draw(frame, size, app.theme());
    } else {
        render_global_overlay(frame, size, app);
    }
}

fn render_title_screen(frame: &mut ratatui::Frame, size: Rect, theme: UiTheme) {
    frame.render_widget(
        render_panels::ThemedTextPanel {
            title: "AIHack",
            lines: render_panels::title_lines(),
            theme,
        },
        size,
    );
}

fn render_character_creation_screen(frame: &mut ratatui::Frame, size: Rect, app: &TuiApp) {
    frame.render_widget(
        render_panels::ThemedTextPanel {
            title: "Character Creation",
            lines: app.creation_lines(),
            theme: app.theme(),
        },
        size,
    );
}

fn render_play_screen(frame: &mut ratatui::Frame, _size: Rect, app: &mut TuiApp) {
    let layout = compute_layout(_size.width, _size.height);
    let observation = app.observation();
    let public = aihack_runtime::adapter::PublicView::classic(&observation, app.run_state());
    let viewport = Viewport::for_observation(&observation, layout.map);

    // frame 직전에 만료된 라벨을 제거한다.
    let current_time_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64;
    labels::filter_expired_labels(&mut app.active_labels, current_time_ms);

    // AwaitingDirection, AwaitingInventorySelection, MorePrompt 상태일 때 상태 메시지 오버레이
    let state_overlay = match app.run_state() {
        crate::core::session::RunState::AwaitingDirection { action } => {
            let action_name = match action {
                crate::core::action::DirectionalAction::Open => "open",
                crate::core::action::DirectionalAction::Close => "close",
                crate::core::action::DirectionalAction::Kick => "kick",
            };
            Some(render_panels::awaiting_direction_lines(action_name))
        }
        crate::core::session::RunState::AwaitingInventorySelection { action } => {
            let action_name = match action {
                crate::core::action::InventoryAction::Drop => "drop",
                crate::core::action::InventoryAction::Wield => "wield",
                crate::core::action::InventoryAction::Wear => "wear",
                crate::core::action::InventoryAction::Quaff => "quaff",
                crate::core::action::InventoryAction::Eat => "eat",
                crate::core::action::InventoryAction::Read => "read",
                crate::core::action::InventoryAction::PutOn => "put on",
                crate::core::action::InventoryAction::Sell => "sell",
                crate::core::action::InventoryAction::Offer => "offer",
            };
            Some(render_panels::awaiting_inventory_lines(action_name))
        }
        crate::core::session::RunState::MorePrompt => Some(render_panels::more_prompt_lines()),
        _ => None,
    };

    frame.render_widget(
        render_map::ProjectedMapWidget {
            map: &public.map,
            viewport,
            theme: app.theme(),
        },
        layout.map,
    );
    let status_title =
        if layout.log.height <= 1 && !public.underfoot.is_empty() && public.overload.is_some() {
            format!("Floor: {}", public.underfoot.join(", "))
        } else if observation.campaign.is_some() {
            app.status_identity(&observation, layout.status.width)
        } else {
            "STATUS".into()
        };
    let mut status_lines = render_panels::hud_lines(&public.hud, layout.status.width.into());
    status_lines.extend(
        render_panels::llm_status_lines(app.llm_status())
            .into_iter()
            .take(1),
    );
    frame.render_widget(
        render_panels::ThemedTextPanel {
            title: &status_title,
            lines: status_lines,
            theme: app.theme(),
        },
        layout.status,
    );
    let command_title = format!(
        "COMMANDS | {}{}  # Index  : Here  ; Move  & Count ^ Redo @ Auto",
        if app.client.auto_enabled() {
            "Auto ON · "
        } else {
            ""
        },
        public.prayer
    );
    let mut command_lines = render_panels::command_lines(&observation, app.focused_panel());
    command_lines[1] = command_footer(app, layout, &observation);
    frame.render_widget(
        render_panels::ThemedTextPanel {
            title: &command_title,
            lines: command_lines,
            theme: app.theme(),
        },
        layout.command,
    );
    let mut lines = render_panels::log_lines(&observation, &app.narrative_lines());
    if let Some(notice) = &app.input_notice {
        lines.insert(0, notice.clone());
    }
    let log_title = if layout.log.height == 1 || public.underfoot.is_empty() {
        "LOG".to_owned()
    } else {
        format!("LOG | Underfoot: {}", public.underfoot.join(", "))
    };
    frame.render_widget(
        render_panels::ThemedTextPanel {
            title: &log_title,
            lines,
            theme: app.theme(),
        },
        layout.log,
    );
    // 제목에 배치해 지도 셀과 인벤토리의 클릭 행을 보존한다.
    let mut inspect_title = String::from("INSPECT");
    for label in &app.active_labels {
        if inspect_title.chars().count() + 1 + label.text.chars().count()
            <= layout.inspect.width as usize
        {
            inspect_title.push(' ');
            inspect_title.push_str(&label.text);
        }
    }
    frame.render_widget(
        render_panels::ThemedTextPanel {
            title: &inspect_title,
            lines: render_panels::inspect_lines(
                &observation,
                app.hovered_pos(),
                app.focused_panel(),
                &app.llm_result_lines(),
            ),
            theme: app.theme(),
        },
        layout.inspect,
    );
    // F9 토글 debug observation 패널이다.
    // 이 패널은 UI-only이며 snapshot hash에 영향을 주지 않는다.
    if app.debug_observation_visible {
        let debug_lines = render_panels::debug_observation_lines(&observation);
        let debug_area = debug_observation_area(layout, &observation);
        frame.render_widget(
            render_panels::ThemedTextPanel {
                title: "DEBUG OBS",
                lines: debug_lines,
                theme: app.theme(),
            },
            debug_area,
        );
    } else if let Some(debug) = layout.debug {
        // roomy layout(120x36+)에서 기본 debug 패널 표시
        frame.render_widget(
            render_panels::ThemedTextPanel {
                title: "DEBUG",
                lines: vec![format!("effects {}", app.project_effects().len())],
                theme: app.theme(),
            },
            debug,
        );
    }

    if let Some(input) = app.soft_input() {
        frame.render_widget(
            render_panels::ThemedTextPanel {
                title: "SOFT JUDGMENT INPUT",
                lines: render_panels::soft_input_lines(input),
                theme: app.theme(),
            },
            layout.inspect,
        );
    }

    // blocking prompt는 최소 화면의 1행 log에 자르지 않고 root 중앙 modal로 표시한다.
    if let Some(lines) = state_overlay {
        let overlay_height = (lines.len() as u16 + 1).min(_size.height);
        let overlay_width = _size.width.min(72);
        let overlay_area = Rect {
            x: _size.x + _size.width.saturating_sub(overlay_width) / 2,
            y: _size.y + _size.height.saturating_sub(overlay_height) / 2,
            width: overlay_width,
            height: overlay_height,
        };
        frame.render_widget(
            render_panels::ThemedTextPanel {
                title: "STATE",
                lines,
                theme: app.theme(),
            },
            overlay_area,
        );
    }
}

/// renderer와 mouse dispatcher가 공유하는 F9 observation panel 영역이다.
pub fn debug_observation_area(layout: TuiLayout, observation: &Observation) -> Rect {
    let debug_height = render_panels::debug_observation_lines(observation).len() as u16 + 2;
    Rect {
        x: layout.map.x + layout.map.width.saturating_sub(40),
        y: layout.map.y,
        width: 40.min(layout.map.width),
        height: debug_height.min(layout.map.height),
    }
}

fn rect_contains(rect: Rect, column: u16, row: u16) -> bool {
    column >= rect.x
        && column < rect.x.saturating_add(rect.width)
        && row >= rect.y
        && row < rect.y.saturating_add(rect.height)
}

fn render_game_over_screen(
    frame: &mut ratatui::Frame,
    size: Rect,
    app: &TuiApp,
    cause: crate::domain::combat::DeathCause,
    final_score: i32,
) {
    let cause_text = match cause {
        crate::domain::combat::DeathCause::Combat { .. } => "Killed in combat".to_owned(),
        crate::domain::combat::DeathCause::Trap { trap } => {
            format!("Killed by {:?}", trap)
        }
        crate::domain::combat::DeathCause::Poison => "Killed by poison".to_string(),
        crate::domain::combat::DeathCause::Starvation => "Died of starvation".to_string(),
        crate::domain::combat::DeathCause::Drowning => "Drowned in deep water".to_string(),
        crate::domain::combat::DeathCause::Lava => "Incinerated in molten lava".to_string(),
        crate::domain::combat::DeathCause::Explosion => "Killed by an explosion".to_string(),
        crate::domain::combat::DeathCause::DivineWrath => "Smitten by divine wrath".to_string(),
        crate::domain::combat::DeathCause::ArtifactBlast => "Blasted by an artifact".to_string(),
    };
    let observation = app.observation();
    let lines = render_panels::game_over_lines(
        &cause_text,
        observation.turn,
        observation.current_level.depth,
        app.client.kill_count(),
        final_score,
        observation.seed,
    );
    frame.render_widget(
        render_panels::ThemedTextPanel {
            title: &format!("GAME OVER {}", app.identity(&observation)),
            lines,
            theme: app.theme(),
        },
        size,
    );
}

/// RunState에 따라 키 입력을 다른 후보로 매핑한다.
fn key_to_candidate_for_state(
    ch: char,
    state: &crate::core::session::RunState,
    observation: &Observation,
) -> Option<UiCommandCandidate> {
    use crate::core::session::RunState;
    match state {
        RunState::Title => match ch {
            '\n' | '\r' | 'n' | 'N' => Some(UiCommandCandidate::Command(
                crate::core::action::CommandIntent::Wait,
            )),
            'q' | 'Q' => Some(UiCommandCandidate::Quit),
            'l' | 'L' => Some(UiCommandCandidate::Load),
            _ => None,
        },
        RunState::CharacterCreation => match ch {
            c if input::creation_role_for_key(c).is_some() => {
                input::creation_role_for_key(c).map(|role| {
                    UiCommandCandidate::Command(aihack_ai_contract::CommandIntent::StartCampaign {
                        role,
                    })
                })
            }
            '\n' | '\r' => Some(UiCommandCandidate::Command(
                aihack_ai_contract::CommandIntent::StartCampaign {
                    role: aihack_ai_contract::Role::Knight,
                },
            )),
            '0' => Some(UiCommandCandidate::Command(
                crate::core::action::CommandIntent::Wait,
            )),
            'q' | 'Q' => Some(UiCommandCandidate::Quit),
            _ => None,
        },
        RunState::GameOver { .. } | RunState::Victory { .. } => match ch {
            'n' | 'N' => Some(UiCommandCandidate::NewRun),
            'q' | 'Q' => Some(UiCommandCandidate::Quit),
            _ => None,
        },
        RunState::AwaitingDirection { .. } => input::direction_key(KeyCode::Char(ch))
            .map(|(_, direction)| direction)
            .map(crate::core::action::CommandIntent::Move)
            .map(UiCommandCandidate::Command),
        RunState::AwaitingInventorySelection { .. } => observation
            .inventory
            .iter()
            .any(|item| item.letter.0 == ch)
            .then_some(UiCommandCandidate::InventoryLetter(ch)),
        RunState::MorePrompt => Some(UiCommandCandidate::Command(
            crate::core::action::CommandIntent::AcknowledgeMore,
        )),
        RunState::Playing => key_to_candidate(ch, observation),
    }
}

pub fn runtime_key_to_candidate(
    key_code: KeyCode,
    state: &crate::core::session::RunState,
    observation: &Observation,
) -> Option<UiCommandCandidate> {
    use crate::core::session::RunState;
    let key_code = if matches!(
        state,
        RunState::Playing | RunState::AwaitingDirection { .. }
    ) && !matches!(key_code, KeyCode::Char(_))
    {
        input::direction_key(key_code).map_or(key_code, |(letter, _)| KeyCode::Char(letter))
    } else {
        key_code
    };
    match state {
        RunState::MorePrompt => {
            return Some(UiCommandCandidate::Command(
                crate::core::action::CommandIntent::AcknowledgeMore,
            ));
        }
        RunState::AwaitingDirection { .. } => {
            return match key_code {
                KeyCode::Esc => Some(UiCommandCandidate::Command(
                    crate::core::action::CommandIntent::AcknowledgeMore,
                )),
                KeyCode::Char(character) => {
                    key_to_candidate_for_state(character, state, observation)
                }
                _ => None,
            };
        }
        RunState::AwaitingInventorySelection { .. } => {
            return match key_code {
                KeyCode::Esc => Some(UiCommandCandidate::Command(
                    crate::core::action::CommandIntent::AcknowledgeMore,
                )),
                KeyCode::Char(character) => {
                    key_to_candidate_for_state(character, state, observation)
                }
                _ => None,
            };
        }
        RunState::GameOver { .. } | RunState::Victory { .. } => {
            return match key_code {
                KeyCode::Esc => Some(UiCommandCandidate::Quit),
                KeyCode::Char(character) => {
                    key_to_candidate_for_state(character, state, observation)
                }
                _ => None,
            };
        }
        _ => {}
    }
    match key_code {
        KeyCode::Esc => match state {
            crate::core::session::RunState::CharacterCreation => {
                Some(UiCommandCandidate::BackToTitle)
            }
            crate::core::session::RunState::AwaitingDirection { .. }
            | crate::core::session::RunState::AwaitingInventorySelection { .. }
            | crate::core::session::RunState::MorePrompt => Some(UiCommandCandidate::Command(
                crate::core::action::CommandIntent::AcknowledgeMore,
            )),
            crate::core::session::RunState::Title
            | crate::core::session::RunState::Playing
            | crate::core::session::RunState::GameOver { .. }
            | RunState::Victory { .. } => Some(UiCommandCandidate::Quit),
        },
        KeyCode::Tab => Some(UiCommandCandidate::FocusNext),
        KeyCode::BackTab => Some(UiCommandCandidate::FocusPrevious),
        KeyCode::Enter => key_to_candidate_for_state('\n', state, observation),
        KeyCode::Char(character) => key_to_candidate_for_state(character, state, observation),
        _ => None,
    }
}

/// 실제 event loop와 회귀 테스트가 공유하는 단일 state-aware dispatcher다.
fn modal_mouse_candidate(
    input: Event,
    width: u16,
    height: u16,
    app: &TuiApp,
) -> Option<UiCommandCandidate> {
    let Event::Mouse(mouse) = input else {
        return None;
    };
    if mouse.kind != MouseEventKind::Down(event::MouseButton::Left) {
        return None;
    }
    if matches!(app.ui_overlay(), UiOverlay::StorageError { .. }) {
        return Some(UiCommandCandidate::CloseOverlay);
    }
    let (lines, candidates): (Vec<String>, Vec<(&str, UiCommandCandidate)>) = match app.run_state()
    {
        RunState::Title => (
            render_panels::title_lines(),
            vec![
                (
                    "Press Enter to Start",
                    UiCommandCandidate::Command(aihack_ai_contract::CommandIntent::Wait),
                ),
                ("L - Load Game", UiCommandCandidate::Load),
                ("Q - Quit", UiCommandCandidate::Quit),
            ],
        ),
        RunState::CharacterCreation => {
            use aihack_ai_contract::{CommandIntent, Role};
            let role_candidate = |role| app.creation_candidate(role);
            let confirm_candidate = match app.creation_role {
                Some(role) => UiCommandCandidate::Command(CommandIntent::StartCampaignWithBuild {
                    role,
                    race: app.creation_race,
                    alignment: app.creation_alignment,
                }),
                None => role_candidate(Role::Knight),
            };
            (
                app.creation_lines(),
                vec![
                    ("[1] Knight", role_candidate(Role::Knight)),
                    ("[2] Scout", role_candidate(Role::Scout)),
                    ("[3] Mage", role_candidate(Role::Mage)),
                    ("[4] Cleric", role_candidate(Role::Cleric)),
                    ("[5] Valkyrie", role_candidate(Role::Valkyrie)),
                    ("[6] Wizard", role_candidate(Role::Wizard)),
                    ("[7] Rogue", role_candidate(Role::Rogue)),
                    ("[8] Priest", role_candidate(Role::Priest)),
                    ("[9] Samurai", role_candidate(Role::Samurai)),
                    ("[b] Barbarian", role_candidate(Role::Barbarian)),
                    ("[g] Ranger", role_candidate(Role::Ranger)),
                    ("[m] Monk", role_candidate(Role::Monk)),
                    ("[k] Archeologist", role_candidate(Role::Archeologist)),
                    ("[R] Race:", UiCommandCandidate::CreationCycleRace),
                    ("[A] Align:", UiCommandCandidate::CreationCycleAlignment),
                    ("[Tab] Next", UiCommandCandidate::CreationCycleRole(true)),
                    ("Press Enter to confirm", confirm_candidate),
                    (
                        "[0] Legacy",
                        UiCommandCandidate::Command(CommandIntent::Wait),
                    ),
                    ("Esc - Back to Title", UiCommandCandidate::BackToTitle),
                ],
            )
        }
        RunState::GameOver {
            cause: _,
            final_score: _,
        } => (
            render_panels::game_over_lines("", 0, 0, 0, 0, 0),
            vec![
                ("[N] New Run", UiCommandCandidate::NewRun),
                ("[Q] Quit", UiCommandCandidate::Quit),
            ],
        ),
        RunState::Victory { final_score } => (
            render_panels::victory_lines(final_score),
            vec![
                ("[N] New Run", UiCommandCandidate::NewRun),
                ("[Q] Quit", UiCommandCandidate::Quit),
            ],
        ),
        _ => {
            if let Some(input) = app.soft_input() {
                let area = compute_layout(width, height).inspect;
                let lines = render_panels::soft_input_lines(input);
                return text_cta_at(
                    &lines,
                    area,
                    mouse.column,
                    mouse.row,
                    &[
                        ("[Enter] Submit", UiCommandCandidate::LlmSubmitInput),
                        ("[Esc] Cancel", UiCommandCandidate::LlmCancelInput),
                    ],
                );
            }
            return None;
        }
    };
    text_cta_at(
        &lines,
        Rect::new(0, 0, width, height),
        mouse.column,
        mouse.row,
        &candidates,
    )
}

fn text_cta_at(
    lines: &[String],
    area: Rect,
    x: u16,
    y: u16,
    candidates: &[(&str, UiCommandCandidate)],
) -> Option<UiCommandCandidate> {
    if !rect_contains(area, x, y) {
        return None;
    }
    let line = lines.get(y.checked_sub(area.y + 1)? as usize)?;
    let offset = x.checked_sub(area.x)? as usize;
    candidates.iter().find_map(|(label, candidate)| {
        let start = line.find(label)?;
        (offset >= start && offset < start + label.len()).then_some(*candidate)
    })
}

pub fn runtime_event_to_candidate(
    input_event: Event,
    width: u16,
    height: u16,
    app: &mut TuiApp,
) -> Option<UiCommandCandidate> {
    if !matches!(&input_event, Event::Key(k) if k.kind==KeyEventKind::Release)
        && !matches!(
            input_event,
            Event::FocusGained
                | Event::Mouse(event::MouseEvent {
                    kind: MouseEventKind::Moved | MouseEventKind::Up(_),
                    ..
                })
        )
    {
        if let Some(c) = app.client.controls() {
            if c.progress().next.is_some() {
                c.interrupt();
                app.input_notice = Some(c.progress().message);
                if let Event::Mouse(mouse) = &input_event {
                    if matches!(mouse.kind, MouseEventKind::Down(_))
                        && app.supports_terminal_size(width, height)
                        && rect_contains(compute_layout(width, height).map, mouse.column, mouse.row)
                    {
                        return None;
                    }
                }
                if matches!(&input_event,Event::Key(k) if k.code==KeyCode::Esc || k.kind==KeyEventKind::Repeat)
                {
                    return None;
                }
            }
        }
        if !matches!(input_event, Event::Key(_)) && app.count_input.take().is_some() {
            app.input_notice = Some("Count cancelled".into());
        }
    }
    if matches!(input_event, Event::FocusLost | Event::Resize(..))
        && app.motion_input.take().is_some()
    {
        app.input_notice = Some("Move cancelled".into());
    }
    // 문자로 보고된 조합키를 일반 행동으로 재해석하지 않는다.
    // 단말의 전용 Tab·Enter·방향키와 Shift 문자는 원래 경로를 유지한다.
    if matches!(&input_event,Event::Key(k) if matches!(k.code,KeyCode::Char(_))
        && k.modifiers.intersects(event::KeyModifiers::CONTROL | event::KeyModifiers::ALT | event::KeyModifiers::SUPER | event::KeyModifiers::META | event::KeyModifiers::HYPER))
    {
        app.transition_gesture.playing_press = None;
        return None;
    }
    if !app.supports_terminal_size(width, height) {
        return match input_event {
            Event::Key(key) => {
                let candidate = (key.kind == KeyEventKind::Press
                    && matches!(key.code, KeyCode::Char('q' | 'Q') | KeyCode::Esc))
                .then_some(UiCommandCandidate::ConfirmQuit);
                app.filter_keyboard_candidate(&key, candidate)
            }
            _ => None,
        };
    }
    let mut input_event = input_event;
    if directory::shortcut(&mut input_event, app) {
        return None;
    }
    if motion::intercept(app, &input_event, width, height) {
        return None;
    }
    if app.run_state() == RunState::Playing
        && app.overlay == UiOverlay::None
        && app.directory.is_none()
        && app.menu.is_none()
        && app.soft_input.is_none()
    {
        if let Event::Key(k) = &input_event {
            if k.kind == KeyEventKind::Press {
                if let Some(mut value) = app.count_input.take() {
                    match k.code {
                        KeyCode::Esc => app.input_notice = Some("Count cancelled".into()),
                        KeyCode::Char('S') => return Some(UiCommandCandidate::Save),
                        code if value.ends_with('/') => {
                            let action = match code {
                                KeyCode::Char('.' | '5') => Some("Wait".into()),
                                KeyCode::Char('s') => Some("Search".into()),
                                _ => input::direction_key(code).map(|(_, dir)| format!("{dir:?}")),
                            };
                            if let Some(action) = action {
                                app.control(&format!("count/{value}{action}"))
                            } else {
                                app.input_notice =
                                    Some("Count cancelled · use a direction, . or s".into())
                            }
                        }
                        KeyCode::Enter
                            if (1..=2).contains(&value.len()) && !value.starts_with('0') =>
                        {
                            app.input_notice = Some(format!("Count {value} · move / . / s"));
                            value.push('/');
                            app.count_input = Some(value);
                        }
                        KeyCode::Enter => app.input_notice = Some("Count must be 1–99".into()),
                        _ => {
                            // 33번째 자리부터는 잘린 값을 유효한 횟수로 복구하지 않는다.
                            if value.len() <= 32 {
                                match k.code {
                                    KeyCode::Char(ch @ '0'..='9') => value.push(ch),
                                    KeyCode::Backspace => {
                                        value.pop();
                                    }
                                    _ => {}
                                }
                            }
                            app.input_notice = Some(if value.len() > 32 {
                                "Count too long · Enter or Esc to reset".into()
                            } else if value.len() > 2 || value.starts_with('0') {
                                "Count must be 1–99 · Backspace to edit".into()
                            } else {
                                format!("Count {value} · Enter")
                            });
                            app.count_input = Some(value);
                        }
                    }
                    return None;
                }
                match k.code {
                    KeyCode::Char('&') => {
                        app.count_input = Some(String::new());
                        app.input_notice = Some("Count 1–99 · Enter, then move / . / s".into());
                        return None;
                    }
                    KeyCode::Char('@' | '^') => {
                        app.control(if k.code == KeyCode::Char('@') {
                            "auto"
                        } else {
                            "redo"
                        });
                        return None;
                    }
                    _ => {}
                }
            } else if app.count_input.is_some() {
                return None;
            }
        }
    }
    if directory::intercept(&input_event, app, width, height) {
        return None;
    }
    if app.run_state() == RunState::CharacterCreation {
        if let Some(raw) = app.editing_name.as_mut() {
            use aihack_runtime::creation::{erase_last, normalize_name};
            match input_event {
                Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {
                    KeyCode::Esc | KeyCode::Enter => {
                        if key.code == KeyCode::Enter {
                            if app.input_notice.as_deref() == Some("InvalidName") {
                                return None;
                            }
                            let Ok(name) = normalize_name(raw) else {
                                app.input_notice = Some("InvalidName".into());
                                return None;
                            };
                            app.hero_name = name.unwrap_or_default();
                        }
                        app.editing_name = None;
                        app.input_notice = None;
                        app.transition_gesture.blocked = Some(KeyGesture::from_event(&key));
                        app.transition_gesture.blocked_until =
                            Some(app.clock.now() + TRANSITION_GESTURE_QUIET_WINDOW);
                        app.transition_gesture.consecutive_idle_polls = 0;
                    }
                    KeyCode::Backspace => {
                        erase_last(raw);
                        app.input_notice = None;
                    }
                    KeyCode::Char(ch) if !ch.is_control() => {
                        if raw.len() + ch.len_utf8() <= 384 {
                            raw.push(ch);
                            app.input_notice = None;
                        } else {
                            app.input_notice = Some("InvalidName".into());
                        }
                    }
                    _ => {}
                },
                Event::Paste(text) => {
                    if raw.len().saturating_add(text.len()) > 384 {
                        app.input_notice = Some("InvalidName".into());
                        return None;
                    }
                    let joined = format!("{raw}{text}");
                    if normalize_name(&joined).is_ok() {
                        *raw = joined;
                        app.input_notice = None
                    } else {
                        app.input_notice = Some("InvalidName".into())
                    }
                }
                _ => {}
            }
            return None;
        }
        if matches!(&input_event,Event::Key(k) if k.code==KeyCode::F(3)&&k.kind==KeyEventKind::Press)
            && app.hero_name.is_empty()
        {
            app.manual_start = !app.manual_start;
            return None;
        }
        if !app.manual_start
            && matches!(&input_event,Event::Key(k) if k.code==KeyCode::F(2)&&k.kind==KeyEventKind::Press)
        {
            app.input_notice = None;
            app.editing_name = Some(app.hero_name.clone());
            return None;
        }
    }
    if matches!(&input_event, Event::Mouse(_))
        && app.menu.is_none()
        && (app.ui_overlay() != &UiOverlay::None
            || app.soft_input().is_some()
            || matches!(
                app.run_state(),
                RunState::Title
                    | RunState::CharacterCreation
                    | RunState::AwaitingDirection { .. }
                    | RunState::AwaitingInventorySelection { .. }
                    | RunState::MorePrompt
                    | RunState::GameOver { .. }
                    | RunState::Victory { .. }
            ))
    {
        return modal_mouse_candidate(input_event, width, height, app);
    }
    let key = match input_event {
        Event::Key(key) => key,
        Event::Mouse(mouse) => {
            if let Some(menu) = &app.menu {
                return match mouse.kind {
                    MouseEventKind::Down(event::MouseButton::Left) => {
                        menu.click(width, height, mouse.column, mouse.row)
                    }
                    MouseEventKind::ScrollDown => Some(UiCommandCandidate::MenuPage(true)),
                    MouseEventKind::ScrollUp => Some(UiCommandCandidate::MenuPage(false)),
                    _ => None,
                };
            }
            let layout = compute_layout(width, height);
            if app.debug_observation_visible
                && rect_contains(
                    debug_observation_area(layout, &app.observation()),
                    mouse.column,
                    mouse.row,
                )
            {
                return None;
            }
            let viewport = app.viewport_for_observation(layout);
            let input = match mouse.kind {
                MouseEventKind::Moved => UiInputEvent::MouseHover {
                    column: mouse.column,
                    row: mouse.row,
                },
                MouseEventKind::Down(event::MouseButton::Left) => UiInputEvent::MouseClick {
                    column: mouse.column,
                    row: mouse.row,
                },
                _ => return None,
            };
            return map_mouse_event_for_state(input, layout, viewport, app);
        }
        _ => return None,
    };
    let candidate = if let Some(menu) = &app.menu {
        match key.code {
            KeyCode::Esc => Some(UiCommandCandidate::CloseOverlay),
            code if menu.is_direction() => match code {
                KeyCode::Char('.') => menu.key('.'),
                _ => input::direction_key(code).and_then(|(letter, _)| menu.key(letter)),
            },
            KeyCode::PageDown => Some(UiCommandCandidate::MenuPage(true)),
            KeyCode::PageUp => Some(UiCommandCandidate::MenuPage(false)),
            KeyCode::Char(ch) => menu.key(ch),
            _ => None,
        }
    } else if matches!(app.ui_overlay(), UiOverlay::StorageError { .. }) {
        Some(UiCommandCandidate::CloseOverlay)
    } else if app.ui_overlay() == &UiOverlay::Inventory {
        match key.code {
            KeyCode::Esc | KeyCode::Char('i' | 'I') => Some(UiCommandCandidate::CloseOverlay),
            KeyCode::Char(letter) => Some(UiCommandCandidate::InventoryLetter(letter)),
            KeyCode::Tab => Some(UiCommandCandidate::FocusNext),
            KeyCode::BackTab => Some(UiCommandCandidate::FocusPrevious),
            _ => None,
        }
    } else if app.soft_input().is_some() {
        match key.code {
            KeyCode::Enter => Some(UiCommandCandidate::LlmSubmitInput),
            KeyCode::Backspace => Some(UiCommandCandidate::LlmBackspace),
            KeyCode::Esc => Some(UiCommandCandidate::LlmCancelInput),
            KeyCode::Char(character) => Some(UiCommandCandidate::LlmInput(character)),
            _ => None,
        }
    } else {
        let state = app.run_state();
        if matches!(
            state,
            RunState::AwaitingDirection { .. }
                | RunState::AwaitingInventorySelection { .. }
                | RunState::MorePrompt
                | RunState::GameOver { .. }
                | RunState::Victory { .. }
        ) {
            runtime_key_to_candidate(key.code, &state, &app.observation())
        } else if state == RunState::CharacterCreation {
            use aihack_ai_contract::CommandIntent;
            match key.code {
                KeyCode::Tab => Some(UiCommandCandidate::CreationCycleRole(true)),
                KeyCode::BackTab => Some(UiCommandCandidate::CreationCycleRole(false)),
                KeyCode::Char('r' | 'R') => Some(UiCommandCandidate::CreationCycleRace),
                KeyCode::Char('a' | 'A') => Some(UiCommandCandidate::CreationCycleAlignment),
                KeyCode::Enter if app.creation_role.is_some() => {
                    let role = app.creation_role.expect("checked is_some");
                    Some(UiCommandCandidate::Command(
                        CommandIntent::StartCampaignWithBuild {
                            role,
                            race: app.creation_race,
                            alignment: app.creation_alignment,
                        },
                    ))
                }
                KeyCode::Char(c) => input::creation_role_for_key(c)
                    .map(|role| app.creation_candidate(role))
                    .or_else(|| runtime_key_to_candidate(key.code, &state, &app.observation())),
                key_code => runtime_key_to_candidate(key_code, &state, &app.observation()),
            }
        } else {
            match key.code {
                KeyCode::F(9) => Some(UiCommandCandidate::ToggleDebug),
                KeyCode::Char('N') | KeyCode::Esc if app.has_llm_result() => {
                    Some(UiCommandCandidate::DismissLlmResult)
                }
                key_code => runtime_key_to_candidate(key_code, &state, &app.observation()),
            }
        }
    };
    let filtered = app.filter_keyboard_candidate(&key, candidate);
    // 전환 보호가 거른 입력과 현재 공개 후보가 없는 직접 명령을 구분한다.
    if candidate.is_none()
        && key.kind == KeyEventKind::Press
        && app.transition_gesture.blocked.is_none()
        && app.run_state() == RunState::Playing
        && app.menu.is_none()
        && app.ui_overlay() == &UiOverlay::None
        && app.soft_input().is_none()
    {
        let obs = app.observation();
        app.input_notice = if let Some((_, dir)) = input::direction_key(key.code) {
            aihack_runtime::adapter::move_block(&obs, dir)
        } else if key.code == KeyCode::Char('p') {
            Some(aihack_runtime::adapter::prayer_status(&obs))
        } else {
            input::unavailable_notice(key.code).map(str::to_owned)
        };
    }
    filtered
}

fn render_global_overlay(frame: &mut ratatui::Frame, size: Rect, app: &TuiApp) {
    if let Some(menu) = &app.menu {
        frame.render_widget(
            render_panels::ThemedTextPanel {
                title: &menu.title,
                lines: menu.lines(),
                theme: app.theme(),
            },
            menu.area(size.width, size.height),
        );
        return;
    }
    let (title, lines) = match app.ui_overlay() {
        UiOverlay::None => return,
        UiOverlay::Inventory => (
            "INVENTORY",
            render_panels::inventory_overlay_lines(&app.observation()),
        ),
        UiOverlay::StorageError { operation } => (
            "STORAGE ERROR",
            render_panels::storage_error_lines(*operation),
        ),
    };
    let height = (lines.len() as u16 + 2).min(size.height);
    let width = size.width.min(72);
    let area = Rect {
        x: size.x + size.width.saturating_sub(width) / 2,
        y: size.y + size.height.saturating_sub(height) / 2,
        width,
        height,
    };
    frame.render_widget(
        render_panels::ThemedTextPanel {
            title,
            lines,
            theme: app.theme(),
        },
        area,
    );
}

// 표시와 클릭 판정에서 같은 행을 사용해 가려진 LLM 버튼이 작동하지 않게 한다.
fn command_footer(app: &TuiApp, layout: TuiLayout, o: &Observation) -> String {
    if let Some(load) = aihack_runtime::adapter::overload(o) {
        return load;
    }
    if layout.log.height <= 1 {
        let items = aihack_runtime::adapter::floor_items(o)
            .enumerate()
            .map(|(index, e)| aihack_runtime::adapter::floor_entry(index, e))
            .collect::<Vec<_>>();
        if !items.is_empty() {
            return format!("Underfoot: {}", items.join(", "));
        }
    }
    render_panels::llm_footer_line(
        app.llm_status(),
        app.validated_decision.is_some(),
        app.has_llm_result(),
    )
}

/// RunState에 따라 마우스 입력을 처리한다.
fn map_mouse_event_for_state(
    event: UiInputEvent,
    layout: TuiLayout,
    viewport: Viewport,
    app: &TuiApp,
) -> Option<UiCommandCandidate> {
    use crate::core::session::RunState;
    match app.run_state() {
        RunState::Title
        | RunState::CharacterCreation
        | RunState::GameOver { .. }
        | RunState::Victory { .. } => None,
        _ => {
            if let UiInputEvent::MouseClick { column, row } = event {
                let footer = command_footer(app, layout, &app.observation());
                if let Some(candidate) =
                    input::llm_footer_click_candidate(layout.command, column, row, &footer)
                {
                    return Some(candidate);
                }
            }
            input::map_mouse_event(
                event,
                layout,
                viewport,
                &app.observation(),
                input::inspect_presentation(app.hovered_pos(), &app.llm_result_lines()),
            )
        }
    }
}

pub fn runtime_smoke() -> Result<Rect, String> {
    let mut app = TuiApp::new(
        GameSession::try_new(42).map_err(|error| error.to_string())?,
        UiRuntimeConfig::default(),
    );
    let layout = app.run_single_frame(100, 32)?;
    Ok(layout.map)
}

#[cfg(test)]
mod terminal_restore_tests {
    use super::{
        restore_terminal_state, run_with_terminal_restore, setup_terminal_state,
        TerminalRestoreOps, TerminalRestoreState, TerminalSetupOps,
    };
    use std::io;

    #[derive(Default)]
    struct FakeRestoreOps {
        calls: Vec<&'static str>,
        fail_at: Option<usize>,
    }

    impl FakeRestoreOps {
        fn step(&mut self, name: &'static str) -> io::Result<()> {
            let index = self.calls.len();
            self.calls.push(name);
            if self.fail_at == Some(index) {
                Err(io::Error::other(format!("injected {name} failure")))
            } else {
                Ok(())
            }
        }
    }

    impl TerminalRestoreOps for FakeRestoreOps {
        fn show_cursor(&mut self) -> io::Result<()> {
            self.step("show_cursor")
        }
        fn disable_mouse_capture(&mut self) -> io::Result<()> {
            self.step("disable_mouse")
        }
        fn disable_raw_mode(&mut self) -> io::Result<()> {
            self.step("disable_raw")
        }
        fn leave_alternate_screen(&mut self) -> io::Result<()> {
            self.step("leave_alternate")
        }
    }

    #[derive(Default)]
    struct FakeSetupOps {
        calls: Vec<&'static str>,
        fail_at: Option<usize>,
    }

    impl FakeSetupOps {
        fn step(&mut self, name: &'static str) -> io::Result<()> {
            let index = self.calls.len();
            self.calls.push(name);
            if self.fail_at == Some(index) {
                Err(io::Error::other(format!("injected {name} failure")))
            } else {
                Ok(())
            }
        }
    }

    impl TerminalSetupOps for FakeSetupOps {
        fn enter_alternate_screen(&mut self) -> io::Result<()> {
            self.step("enter_alternate")
        }
        fn enable_raw_mode(&mut self) -> io::Result<()> {
            self.step("enable_raw")
        }
        fn enable_mouse_capture(&mut self) -> io::Result<()> {
            self.step("enable_mouse")
        }
        fn hide_cursor(&mut self) -> io::Result<()> {
            self.step("hide_cursor")
        }
    }

    #[test]
    fn best_effort_restore_attempts_every_step_after_each_injected_failure() {
        for fail_at in 0..4 {
            let mut state = TerminalRestoreState {
                cursor_hidden: true,
                mouse_capture: true,
                raw_mode: true,
                alternate_screen: true,
            };
            let mut ops = FakeRestoreOps {
                fail_at: Some(fail_at),
                ..Default::default()
            };

            assert!(restore_terminal_state(&mut state, &mut ops).is_err());
            assert_eq!(
                ops.calls,
                [
                    "show_cursor",
                    "disable_mouse",
                    "disable_raw",
                    "leave_alternate"
                ]
            );
            assert_eq!(state, TerminalRestoreState::default());
        }
    }

    #[test]
    fn setup_failure_records_only_completed_states_and_restores_them() {
        for fail_at in 0..4 {
            let mut state = TerminalRestoreState::default();
            let mut setup = FakeSetupOps {
                fail_at: Some(fail_at),
                ..Default::default()
            };
            assert!(setup_terminal_state(&mut state, &mut setup, true).is_err());

            let mut restore = FakeRestoreOps::default();
            restore_terminal_state(&mut state, &mut restore).unwrap();
            let expected = match fail_at {
                0 => Vec::new(),
                1 => vec!["leave_alternate"],
                2 => vec!["disable_raw", "leave_alternate"],
                3 => vec!["disable_mouse", "disable_raw", "leave_alternate"],
                _ => unreachable!(),
            };
            assert_eq!(restore.calls, expected, "setup fail_at={fail_at}");
            assert_eq!(state, TerminalRestoreState::default());
        }
    }

    #[test]
    fn terminal_new_draw_and_read_failures_share_the_full_restore_boundary() {
        for stage in ["terminal_new", "draw", "read"] {
            let mut state = TerminalRestoreState {
                cursor_hidden: true,
                mouse_capture: true,
                raw_mode: true,
                alternate_screen: true,
            };
            let mut restore = FakeRestoreOps::default();
            let result: io::Result<()> =
                run_with_terminal_restore(&mut state, &mut restore, || {
                    Err(io::Error::other(format!("injected {stage} failure")))
                });
            assert!(result.is_err(), "stage={stage}");
            assert_eq!(
                restore.calls,
                [
                    "show_cursor",
                    "disable_mouse",
                    "disable_raw",
                    "leave_alternate"
                ],
                "stage={stage}"
            );
            assert_eq!(state, TerminalRestoreState::default());
        }
    }
}

#[cfg(test)]
mod blocking_prompt_render_tests {
    use super::{render_play_screen, TuiApp, UiRuntimeConfig};
    use aihack_ai_contract::RunState;
    use aihack_runtime::GameSession;
    use ratatui::{backend::TestBackend, Terminal};

    fn rendered_symbols(state: RunState, width: u16, height: u16) -> String {
        let mut save = GameSession::new_for_playing(42).to_save_data();
        save.run_state = state;
        let session = GameSession::from_save_data(save).unwrap();
        let mut app = TuiApp::new(session, UiRuntimeConfig::default());
        let backend = TestBackend::new(width, height);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| render_play_screen(frame, frame.area(), &mut app))
            .unwrap();
        let buffer = terminal.backend().buffer();
        let mut rendered = String::new();
        for row in 0..height {
            for column in 0..width {
                rendered.push_str(buffer[(column, row)].symbol());
            }
            rendered.push('\n');
        }
        rendered
    }

    #[test]
    fn minimum_supported_sizes_render_complete_blocking_prompt_content() {
        for (width, height) in [(60, 24), (80, 24)] {
            let more = rendered_symbols(RunState::MorePrompt, width, height);
            assert!(more.contains("--More--"), "size={width}x{height}");
            assert!(
                more.contains("Press any key to continue"),
                "size={width}x{height}"
            );
        }
    }
}
