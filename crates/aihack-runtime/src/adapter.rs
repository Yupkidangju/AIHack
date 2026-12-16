//! UI 공통 세션. 진단용 GameClient 결과는 Rust 내부에서만 사용한다.
mod advice;
pub mod field;
pub mod flow;
pub mod protocol;
mod view;
use crate::{
    save::{SlotError, SlotId, Slots},
    GameClient, GameError, GameSession,
};
pub use advice::{move_block, overload, prayer_status};
use aihack_ai_contract::{ClientRevision, CommandIntent, Observation, RunState};
use aihack_core::turn::TurnOutcome;
pub use view::{
    action_label, event_line, item_name, shop_label, Hud, Prompt, PublicAction, PublicMap,
    PublicView,
};
pub use view::{floor_entry, floor_items, floor_label, floor_target, history_line, spell_bindings};

pub struct SessionAdapter {
    game: GameSession,
    revision: u64,
    flow: flow::Flow,
}
impl From<GameSession> for SessionAdapter {
    fn from(game: GameSession) -> Self {
        Self {
            game,
            revision: 0,
            flow: Default::default(),
        }
    }
}
impl SessionAdapter {
    pub fn new(seed: u64) -> Result<Self, GameError> {
        Ok(GameSession::try_new(seed)?.into())
    }
    pub fn start_equipped(&mut self, intent: CommandIntent, name: &str) -> TurnOutcome {
        let out = self.game.start_equipped(intent, name);
        if out.accepted {
            self.revision += 1;
        }
        out
    }
    pub fn hero_name(&self) -> Option<&str> {
        self.game.hero_name()
    }
    pub fn generation(&self) -> u64 {
        self.revision
    }
    pub fn save_to_store(
        &self,
        store: &crate::save::ArtifactStore,
        path: &std::path::Path,
    ) -> Result<(), GameError> {
        store.save_session(&self.game, path)
    }
    pub fn kill_count(&self) -> u32 {
        self.game.world().kill_count()
    }
    pub fn seed(&self) -> u64 {
        self.game.seed()
    }
    pub fn save(
        &self,
        slots: &Slots,
        id: SlotId,
        expected: Option<&str>,
    ) -> Result<String, SlotError> {
        slots.save(id, expected, &self.game)
    }
    pub fn load(
        &mut self,
        slots: &Slots,
        id: SlotId,
        expected: Option<&str>,
    ) -> Result<(), SlotError> {
        let loaded = slots.load(id, expected)?;
        *self = loaded.into();
        Ok(())
    }
    pub fn view(&self, session_id: &str) -> PublicView {
        PublicView::project(
            &self.observation(),
            self.run_state(),
            session_id,
            self.revision,
        )
    }
    pub fn choose(&mut self, session_id: &str, action_id: &str) -> Option<TurnOutcome> {
        let obs = self.observation();
        let command = view::choices(&obs, self.run_state(), session_id, self.revision)
            .find(|(a, _)| a.action_id == action_id)?
            .1;
        Some(self.submit(command))
    }
}
impl GameClient for SessionAdapter {
    fn observation(&self) -> Observation {
        self.game.observation()
    }
    fn revision(&self) -> ClientRevision {
        self.game.revision()
    }
    fn run_state(&self) -> RunState {
        self.game.run_state()
    }
    fn submit(&mut self, command: CommandIntent) -> TurnOutcome {
        self.manual(command)
    }
}
impl SessionAdapter {
    fn apply_one(&mut self, command: CommandIntent) -> TurnOutcome {
        let before = self.game.run_state();
        let out = self.game.submit(command);
        // 호환 질문은 실패해도 닫힐 수 있다. 이전 선택을 다음 화면에서 재사용하지 않는다.
        if out.accepted || before != out.next_state {
            self.revision += 1;
        }
        out
    }
}
