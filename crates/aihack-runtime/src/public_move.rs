//! 후보와 안내가 공유하는 공개 지형 판정. 보지 못한 칸은 실행 시 확인한다.
use aihack_ai_contract::{
    Direction, EntityKind, EntityObservation, Pos, TileKind, TileObservation,
};
use aihack_core::{
    domain::{entity::Faction, tile::TrapKind},
    ids::BranchId,
};

pub(crate) struct MoveFacts<'a> {
    pub origin: Pos,
    pub size: (i16, i16),
    pub branch: BranchId,
    pub campaign: bool,
    pub overloaded: bool,
    pub tiles: &'a [TileObservation],
    pub entities: &'a [EntityObservation],
}

pub(crate) enum Block {
    Overloaded,
    Corner(Direction, &'static str),
    Obstacle(&'static str),
    Push,
}

impl MoveFacts<'_> {
    pub fn seen(&self, p: Pos) -> Option<TileKind> {
        let i = self
            .tiles
            .binary_search_by_key(&(p.y, p.x), |t| (t.pos.y, t.pos.x))
            .ok()?;
        self.tiles[i].visible.then_some(self.tiles[i].tile)
    }
    pub fn actor(&self, p: Pos) -> Option<&EntityObservation> {
        self.entities
            .iter()
            .find(|e| e.pos == p && e.alive && matches!(e.kind, EntityKind::Monster(_)))
    }
    fn contains(&self, p: Pos) -> bool {
        (0..self.size.0).contains(&p.x) && (0..self.size.1).contains(&p.y)
    }
    fn obstacle(&self, p: Pos) -> Option<&'static str> {
        match self.seen(p)? {
            TileKind::Trap(TrapKind::Pit) if self.branch == BranchId::Sokoban => {
                Some("open Sokoban pit")
            }
            t if t.is_movement_passable() => None,
            TileKind::Wall => Some("wall"),
            TileKind::Door(_) => Some("closed door"),
            TileKind::Boulder => Some("boulder"),
            _ => Some("terrain"),
        }
    }
    pub fn check(&self, dir: Direction) -> Result<(), Block> {
        let target = self.origin.offset(dir.delta());
        if !self.contains(target) {
            return Err(Block::Obstacle("map edge"));
        }
        if let Some((a, b)) = dir.orthogonal_components() {
            for side in [a, b] {
                let p = self.origin.offset(side.delta());
                if let Some(why) = self
                    .obstacle(p)
                    .or_else(|| self.actor(p).map(|_| "creature"))
                {
                    return Err(Block::Corner(side, why));
                }
            }
        }
        if self.seen(target) == Some(TileKind::Boulder) {
            let beyond = target.offset(dir.delta());
            if !self.campaign
                || self.actor(target).is_some()
                || !self.contains(beyond)
                || self.actor(beyond).is_some()
                || !matches!(
                    self.seen(beyond),
                    None | Some(TileKind::Floor | TileKind::Trap(TrapKind::Pit))
                )
            {
                return Err(Block::Push);
            }
        } else {
            if let Some(why) = self.obstacle(target) {
                return Err(Block::Obstacle(why));
            }
            match self.actor(target).and_then(|e| e.faction) {
                Some(Faction::Hostile) => return Ok(()),
                Some(Faction::Pet | Faction::Peaceful | Faction::Shopkeeper) if self.campaign => {}
                None => {}
                _ => return Err(Block::Obstacle("creature")),
            }
        }
        if self.overloaded {
            Err(Block::Overloaded)
        } else {
            Ok(())
        }
    }
}
