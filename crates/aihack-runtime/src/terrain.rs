//! 두 화면이 공통으로 사용하는 관측 지형. 저장·충돌 타일은 변경하지 않는다.
use crate::campaign_map::{room_bounds, CAMPAIGN_MAP_HEIGHT, CAMPAIGN_MAP_WIDTH};
use aihack_ai_contract::{DoorState, Observation, Pos, TileKind};
use aihack_core::domain::map::{PHASE2_HEIGHT, PHASE2_WIDTH};

pub fn dimensions(obs: &Observation) -> (i16, i16) {
    if let Some(size) = obs.map_dimensions {
        return size;
    }
    // 과거 관측 JSON에는 크기가 없다. 실제 세션은 로드와 층 전환마다 위 값을 채운다.
    if obs.campaign.is_some() {
        (CAMPAIGN_MAP_WIDTH, CAMPAIGN_MAP_HEIGHT)
    } else {
        (PHASE2_WIDTH, PHASE2_HEIGHT)
    }
}

pub struct TerrainView {
    cells: std::collections::HashMap<Pos, char>,
}

impl TerrainView {
    pub fn from_observation(obs: &Observation) -> Self {
        let (width, height) = dimensions(obs);
        let rooms = obs
            .campaign
            .as_ref()
            .map(|_| room_bounds(obs.seed, obs.current_level));
        let mut cells = std::collections::HashMap::with_capacity(obs.visible_tiles.len());
        for tile in &obs.visible_tiles {
            let pos = tile.pos;
            if !(0..width).contains(&pos.x) || !(0..height).contains(&pos.y) {
                continue;
            }
            let glyph = match tile.tile.observation_equivalent() {
                TileKind::Wall | TileKind::HiddenDoor => '|',
                TileKind::Floor | TileKind::HiddenTrap(_) | TileKind::Disarmed(_) => {
                    let corridor = rooms.as_ref().is_some_and(|bounds| {
                        !bounds.iter().any(|&(x1, y1, x2, y2)| {
                            (x1..=x2).contains(&pos.x) && (y1..=y2).contains(&pos.y)
                        })
                    });
                    if corridor {
                        '#'
                    } else {
                        '.'
                    }
                }
                TileKind::Door(DoorState::Closed | DoorState::Locked) => '+',
                TileKind::Door(DoorState::Open) => '/',
                TileKind::StairsDown => '>',
                TileKind::StairsUp => '<',
                TileKind::Trap(_) | TileKind::MagicPortal => '^',
                TileKind::Shop => '$',
                TileKind::Altar => '_',
                TileKind::Fountain | TileKind::DryFountain => '{',
                TileKind::Sink => '}',
                TileKind::Water | TileKind::Lava => '~',
                TileKind::Boulder => '0',
            };
            cells.insert(pos, glyph);
        }
        Self { cells }
    }

    pub fn glyph(&self, pos: Pos) -> Option<char> {
        let cell = *self.cells.get(&pos)?;
        if cell != '|' {
            return Some(cell);
        }
        // 시야 밖 원본 맵을 조회하지 않고 공개된 벽과 문만으로 연결 방향을 고른다.
        let connected = |dx, dy| {
            matches!(
                self.cells.get(&Pos {
                    x: pos.x + dx,
                    y: pos.y + dy
                }),
                Some('|' | '+' | '/')
            )
        };
        let horizontal = u8::from(connected(-1, 0)) + u8::from(connected(1, 0));
        let vertical = u8::from(connected(0, -1)) + u8::from(connected(0, 1));
        Some(if horizontal > vertical { '-' } else { '|' })
    }
}
