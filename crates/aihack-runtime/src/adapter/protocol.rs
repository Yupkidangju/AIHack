//! 요청 검증은 슬롯이나 게임에 접근하기 전에 수행한다.
use super::{PublicView, SessionAdapter};
use crate::{
    save::{SlotError, SlotId, SlotInfo, Slots},
    GameClient,
};
use aihack_ai_contract::{Alignment, CommandIntent as C, Race, Role, RunState};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Header {
    pub v: u8,
    pub session_id: String,
    pub request_id: String,
    pub expected_revision: String,
}
#[derive(Deserialize)]
#[serde(tag = "mode", rename_all = "camelCase", deny_unknown_fields)]
pub enum Build {
    Legacy {
        seed: String,
    },
    Role {
        seed: String,
        role: Role,
    },
    Campaign {
        seed: String,
        role: Role,
        race: Race,
        alignment: Alignment,
    },
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct New {
    pub header: Header,
    pub build: Build,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Submit {
    pub header: Header,
    pub action_id: String,
    pub choice: (),
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SlotRequest {
    pub header: Header,
    pub slot_id: SlotId,
    #[serde(deserialize_with = "version")]
    pub expected_version: Option<String>,
}
fn version<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    Option::deserialize(d)
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Close {
    pub header: Header,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct View {
    pub v: u8,
}
pub enum Request {
    View(View),
    New(New),
    Submit(Submit),
    Save(SlotRequest),
    Load(SlotRequest),
    Close(Close),
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Reply {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub builds: Option<Vec<BuildOptions>>,
    pub v: u8,
    pub session_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    pub next_request_id: String,
    pub revision: String,
    pub status: &'static str,
    pub turn: String,
    pub turn_advanced: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view: Option<PublicView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slots: Option<[SlotInfo; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slot_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<&'static str>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildOptions {
    role: Role,
    races: &'static [Race],
    alignments: &'static [Alignment],
    default_race: Race,
    default_alignment: Alignment,
}

fn number(s: &str) -> Option<u64> {
    if s.len() > 20 || s.starts_with('+') || (s.len() > 1 && s.starts_with('0')) {
        return None;
    }
    s.parse().ok()
}
fn new_id() -> Result<String, &'static str> {
    let mut id = [0; 16];
    getrandom::fill(&mut id).map_err(|_| "Unavailable")?;
    Ok(format!("{:032x}", u128::from_le_bytes(id)))
}
fn storage(e: SlotError) -> &'static str {
    match e {
        SlotError::Busy => "Busy",
        SlotError::Storage => "Storage",
        SlotError::Conflict => "Conflict",
        SlotError::InvalidSave => "InvalidSave",
    }
}
pub struct Host {
    game: SessionAdapter,
    id: String,
    next: u64,
    slots: Slots,
}
impl Host {
    pub fn open(dir: &std::path::Path) -> Result<Self, &'static str> {
        Ok(Self {
            game: SessionAdapter::new(0).map_err(|_| "Unavailable")?,
            id: new_id()?,
            next: 1,
            slots: Slots::unconfirmed(dir).map_err(|_| "Storage")?,
        })
    }
    fn reply(&self, request: Option<String>, error: Option<&'static str>) -> Reply {
        let status = match error {
            None => "ok",
            Some("Storage" | "Unavailable" | "InvalidSave") => "error",
            Some(_) => "rejected",
        };
        Reply {
            builds: None,
            v: 1,
            session_id: self.id.clone(),
            request_id: request,
            next_request_id: self.next.to_string(),
            revision: self.game.generation().to_string(),
            status,
            turn: self.game.game.turn().to_string(),
            turn_advanced: false,
            view: if error.is_none() && self.game.run_state() != RunState::Title {
                Some(self.game.view(&self.id))
            } else {
                None
            },
            slots: None,
            slot_version: None,
            error_code: error,
        }
    }
    fn authorize(&mut self, h: &Header) -> Result<(), &'static str> {
        if h.v != 1 {
            return Err("Version");
        }
        if h.session_id != self.id {
            return Err("Stale");
        }
        let n = number(&h.request_id)
            .filter(|n| *n > 0)
            .ok_or("InvalidRequest")?;
        if n < self.next {
            return Err("Duplicate");
        }
        if n > self.next {
            return Err("OutOfOrder");
        }
        self.next = self.next.checked_add(1).ok_or("Unavailable")?;
        if number(&h.expected_revision) != Some(self.game.generation()) {
            return Err("Stale");
        }
        Ok(())
    }
    fn replace(&mut self, game: SessionAdapter) -> Result<(), &'static str> {
        self.id = new_id()?;
        // 생성 화면의 두 내부 전이는 새 세션의 사용자 명령으로 세지 않는다.
        self.game = game;
        self.game.revision = 0;
        self.next = 1;
        Ok(())
    }
    pub fn handle(&mut self, request: Request) -> Reply {
        let header = match &request {
            Request::View(v) => {
                if v.v != 1 {
                    return self.reply(None, Some("Version"));
                }
                let mut reply = self.reply(None, None);
                reply.slots = Some(self.slots.refresh());
                reply.builds = Some(
                    Role::ALL
                        .into_iter()
                        .map(|role| BuildOptions {
                            role,
                            races: role.allowed_races(),
                            alignments: role.allowed_alignments(),
                            default_race: role.default_race(),
                            default_alignment: role.default_alignment(),
                        })
                        .collect(),
                );
                return reply;
            }
            Request::New(r) => &r.header,
            Request::Submit(r) => &r.header,
            Request::Save(r) | Request::Load(r) => &r.header,
            Request::Close(r) => &r.header,
        };
        let id = number(&header.request_id).map(|n| n.to_string());
        if let Err(code) = self.authorize(header) {
            return self.reply(id, Some(code));
        }
        let previous_revision = self.game.generation();
        let mut advanced = false;
        let mut slot_version = None;
        let result = (|| -> Result<(), &'static str> {
            match request {
                Request::New(r) => {
                    let (seed, cmd) = match r.build {
                        Build::Legacy { seed } => (seed, C::Wait),
                        Build::Role { seed, role } => (seed, C::StartCampaign { role }),
                        Build::Campaign {
                            seed,
                            role,
                            race,
                            alignment,
                        } if role.is_valid_combo(race, alignment) => (
                            seed,
                            C::StartCampaignWithBuild {
                                role,
                                race,
                                alignment,
                            },
                        ),
                        _ => return Err("InvalidBuild"),
                    };
                    let mut game = SessionAdapter::new(number(&seed).ok_or("InvalidSeed")?)
                        .map_err(|_| "Unavailable")?;
                    if !game.submit(C::Wait).accepted || !game.submit(cmd).accepted {
                        return Err("InvalidBuild");
                    }
                    self.replace(game)?;
                }
                Request::Submit(r) => {
                    if r.action_id.len() > 80 || self.game.run_state() == RunState::Title {
                        return Err("InvalidChoice");
                    }
                    let out = self
                        .game
                        .choose(&self.id, &r.action_id)
                        .ok_or("InvalidChoice")?;
                    if !out.accepted {
                        return Err("ActionRejected");
                    }
                    advanced = out.turn_advanced;
                }
                Request::Save(r) => {
                    if self.game.run_state() == RunState::Title {
                        return Err("NoGame");
                    }
                    slot_version = Some(
                        self.game
                            .save(&self.slots, r.slot_id, r.expected_version.as_deref())
                            .map_err(storage)?,
                    );
                }
                Request::Load(r) => {
                    let loaded = self
                        .slots
                        .load(r.slot_id, r.expected_version.as_deref())
                        .map_err(storage)?;
                    self.replace(loaded.into())?;
                    slot_version = r.expected_version;
                }
                Request::Close(_) => {
                    self.replace(SessionAdapter::new(0).map_err(|_| "Unavailable")?)?
                }
                Request::View(_) => unreachable!(),
            }
            Ok(())
        })();
        let mut reply = self.reply(id, result.err());
        if reply.error_code == Some("ActionRejected") && self.game.generation() != previous_revision
        {
            reply.view = Some(self.game.view(&self.id));
        }
        reply.turn_advanced = advanced;
        reply.slot_version = slot_version;
        reply
    }
}
