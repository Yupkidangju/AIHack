//! 고정 슬롯의 잠금과 변경 검사는 두 UI에서 동일하게 수행한다.
use super::*;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::cell::RefCell;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum SlotId {
    Quick,
    Alternate,
}
impl SlotId {
    fn file(self) -> &'static Path {
        Path::new(match self {
            Self::Quick => "quick-save.json",
            Self::Alternate => "alternate-save.json",
        })
    }
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
pub enum SlotError {
    Busy,
    Conflict,
    InvalidSave,
    Storage,
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SlotInfo {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hero_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<aihack_ai_contract::Role>,
    pub slot_id: SlotId,
    pub version: Option<String>,
    pub error: Option<SlotError>,
    pub write_protected: bool,
}

pub struct Slots {
    store: ArtifactStore,
    secret: [u8; 32],
    // 확인한 버전만 보관한다. 최초 조회에 실패한 슬롯은 빈 파일 생성만 허용한다.
    known: RefCell<[Option<String>; 2]>,
}
impl Slots {
    pub fn store(&self) -> &ArtifactStore {
        &self.store
    }
    pub fn open(directory: &Path) -> Result<Self, GameError> {
        // Classic은 시작할 때 슬롯을 한 번 확인한다. 이후 조회는 승인 기준을 바꾸지 않는다.
        let slots = Self::unconfirmed(directory)?;
        for info in slots.refresh() {
            if info.error.is_none() {
                slots.known.borrow_mut()[info.slot_id as usize] = info.version;
            }
        }
        Ok(slots)
    }

    // Desktop에서 기존 저장을 받아들이는 경로는 명시적인 Load뿐이다.
    pub(crate) fn unconfirmed(directory: &Path) -> Result<Self, GameError> {
        let mut secret = [0; 32];
        getrandom::fill(&mut secret)
            .map_err(|_| GameError::Io("slot initialization failed".into()))?;
        Ok(Self {
            store: ArtifactStore::open(directory)?,
            secret,
            known: RefCell::new([None, None]),
        })
    }
    fn lock(&self, id: SlotId) -> Result<fs::File, SlotError> {
        let path = id.file().with_extension("lock");
        let mut options = OpenOptions::new();
        options.read(true).write(true).create(true);
        configure_no_follow(&mut options);
        let file = self
            .store
            .root
            .open_with(&path, &options)
            .map_err(|_| SlotError::Storage)?;
        validate_open_file(&file, &path).map_err(|_| SlotError::Storage)?;
        let file = file.into_std();
        file.try_lock().map_err(|e| match e {
            fs::TryLockError::WouldBlock => SlotError::Busy,
            _ => SlotError::Storage,
        })?;
        Ok(file)
    }
    fn token(&self, id: SlotId, data: &[u8]) -> String {
        let digest = Sha256::digest(data);
        let mut key = Sha256::new();
        key.update(self.secret);
        key.update([id as u8]);
        key.update(digest);
        format!("{:x}", key.finalize())
    }
    fn read(&self, id: SlotId) -> Result<Option<String>, SlotError> {
        let path = id.file();
        if self
            .store
            .file_identity_if_exists(path)
            .map_err(|_| SlotError::Storage)?
            .is_none()
        {
            return Ok(None);
        }
        self.store
            .read_bounded(path, MAX_SAVE_BYTES, "save bytes")
            .map(Some)
            .map_err(|_| SlotError::InvalidSave)
    }
    fn version(&self, id: SlotId, data: Option<&str>) -> Option<String> {
        data.map(|s| self.token(id, s.as_bytes()))
    }
    pub fn refresh(&self) -> [SlotInfo; 2] {
        [SlotId::Quick, SlotId::Alternate].map(|id| {
            let mut hero_name = None;
            let mut role = None;
            let result = self.lock(id).and_then(|_lock| {
                self.read(id).map(|s| {
                    if let Some(game) = s.as_deref().and_then(|text| Self::decode(text).ok()) {
                        role = game.world().campaign.map(|c| c.role);
                        hero_name = game.hero_name().map(str::to_owned);
                    }
                    self.version(id, s.as_deref())
                })
            });
            // version은 Load에 필요한 디스크 관측이다. Busy는 충돌을 의미하지 않는다.
            let write_protected = result
                .as_ref()
                .is_ok_and(|version| version != &self.known.borrow()[id as usize]);
            SlotInfo {
                hero_name,
                role,
                slot_id: id,
                version: result.clone().ok().flatten(),
                error: result.err(),
                write_protected,
            }
        })
    }
    pub fn known(&self, id: SlotId) -> Result<Option<String>, SlotError> {
        Ok(self.known.try_borrow().map_err(|_| SlotError::Busy)?[id as usize].clone())
    }
    fn decode(data: &str) -> Result<GameSession, SlotError> {
        let save = serde_json::from_str(data).map_err(|_| SlotError::InvalidSave)?;
        GameSession::from_save_data(save).map_err(|_| SlotError::InvalidSave)
    }
    pub fn save(
        &self,
        id: SlotId,
        expected: Option<&str>,
        game: &GameSession,
    ) -> Result<String, SlotError> {
        let _lock = self.lock(id)?;
        let prior = self.read(id)?;
        if self.version(id, prior.as_deref()).as_deref() != expected {
            return Err(SlotError::Conflict);
        }
        if let Some(data) = prior {
            Self::decode(&data)?;
        }
        // 최신 조회 토큰을 다시 보내도 다른 진행을 덮어쓸 수 없도록 잠금 안에서 재검사한다.
        if self.known(id)?.as_deref() != expected {
            return Err(SlotError::Conflict);
        }
        let snapshot = game.to_save_data();
        validate_save_data_with_registry(&snapshot, game.world().content_registry())
            .map_err(|_| SlotError::InvalidSave)?;
        let bytes = encode_save_data(&snapshot).map_err(|_| SlotError::InvalidSave)?;
        self.store
            .write_atomic(id.file(), &bytes)
            .map_err(|_| SlotError::Storage)?;
        let token = self.token(id, &bytes);
        self.known.borrow_mut()[id as usize] = Some(token.clone());
        Ok(token)
    }
    pub fn load(&self, id: SlotId, expected: Option<&str>) -> Result<GameSession, SlotError> {
        let _lock = self.lock(id)?;
        let data = self.read(id)?;
        let current = self.version(id, data.as_deref());
        if current.as_deref() != expected {
            return Err(SlotError::Conflict);
        }
        self.restore(id, data, current)
    }

    /// Classic의 명시적 L만 최신 파일을 선택한다. 확인과 복원을 하나의 잠금 안에서 끝낸다.
    pub fn load_latest(&self, id: SlotId) -> Result<GameSession, SlotError> {
        let _lock = self.lock(id)?;
        let data = self.read(id)?;
        let current = self.version(id, data.as_deref());
        self.restore(id, data, current)
    }

    fn restore(
        &self,
        id: SlotId,
        data: Option<String>,
        current: Option<String>,
    ) -> Result<GameSession, SlotError> {
        let game = Self::decode(&data.ok_or(SlotError::InvalidSave)?)?;
        self.known.borrow_mut()[id as usize] = current;
        Ok(game)
    }
}
