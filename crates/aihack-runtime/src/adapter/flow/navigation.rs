//! 경로 선택은 공개 관측만 읽는다. 실제 지형과 충돌은 한 걸음 제출 시점에만 판정한다.
use super::{Direction as D, Observation, Pos, Run, VecDeque, C};
use aihack_ai_contract::{EntityKind, Faction, TileKind as T};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Run,
    Quiet,
    Rush,
    Go,
    Travel,
    NoPickup,
    Fight,
}

pub(super) struct Plan {
    mode: Mode,
    heading: D,
    path: VecDeque<D>,
}
fn tile(o: &Observation, p: Pos) -> Option<T> {
    let i = o
        .visible_tiles
        .binary_search_by_key(&(p.y, p.x), |t| (t.pos.y, t.pos.x))
        .ok()?;
    Some(o.visible_tiles[i].tile.observation_equivalent())
}
fn occupied(o: &Observation, p: Pos) -> bool {
    o.visible_entities
        .iter()
        .any(|e| e.pos == p && e.alive && matches!(e.kind, EntityKind::Monster(_)))
}
fn safe(o: &Observation, p: Pos) -> bool {
    tile(o, p).is_some_and(|t| {
        t.is_movement_passable() && !matches!(t, T::Water | T::Lava | T::Trap(_) | T::MagicPortal)
    }) && !occupied(o, p)
}
fn clear(o: &Observation, p: Pos, d: D) -> bool {
    safe(o, p.offset(d.delta()))
        && d.orthogonal_components()
            .is_none_or(|(a, b)| safe(o, p.offset(a.delta())) && safe(o, p.offset(b.delta())))
}
fn route(o: &Observation, goal: Pos) -> Option<VecDeque<D>> {
    let start = o.player_pos;
    if goal == start || !safe(o, goal) {
        return None;
    }
    let mut queue = VecDeque::from([start]);
    let mut parent = HashMap::new();
    while let Some(p) = queue.pop_front() {
        for dir in D::ALL {
            let q = p.offset(dir.delta());
            if q == start || parent.contains_key(&q) || !clear(o, p, dir) {
                continue;
            }
            parent.insert(q, (p, dir));
            if q == goal {
                let mut result = VecDeque::new();
                let mut cursor = q;
                while cursor != start {
                    let (prev, step) = parent[&cursor];
                    result.push_front(step);
                    cursor = prev;
                }
                return (result.len() <= 255).then_some(result);
            }
            queue.push_back(q);
        }
    }
    None
}
fn target(text: &str) -> Option<Pos> {
    let (x, y) = text.split_once(',')?;
    Some(Pos {
        x: x.parse::<i16>().ok()?,
        y: y.parse::<i16>().ok()?,
    })
}
pub(super) fn preview(o: &Observation, coords: &str) -> String {
    let Some(steps) = target(coords).and_then(|p| route(o, p)) else {
        return "No known route · Esc".into();
    };
    format!(
        "{coords} · steps {} · {:?} · Enter / Esc",
        steps.len(),
        steps[0]
    )
}
impl Plan {
    pub(super) fn start(o: &Observation, mode: &str, arg: &str) -> Option<Run> {
        let mode = match mode {
            "run" => Mode::Run,
            "quiet" => Mode::Quiet,
            "rush" => Mode::Rush,
            "go" => Mode::Go,
            "travel" => Mode::Travel,
            "nopickup" => Mode::NoPickup,
            "fight" => Mode::Fight,
            _ => return None,
        };
        let (heading, path, total) = if mode == Mode::Travel {
            let steps = route(o, target(arg)?)?;
            let len = steps.len() as u8;
            (steps[0], steps, len)
        } else {
            let dir = D::ALL.into_iter().find(|d| format!("{d:?}") == arg)?;
            (
                dir,
                VecDeque::new(),
                if matches!(mode, Mode::Fight | Mode::NoPickup) {
                    1
                } else {
                    99
                },
            )
        };
        let mut run = Run::new(
            if mode == Mode::Fight {
                C::Fight(heading)
            } else {
                C::Step(heading)
            },
            total,
        );
        run.plan = Some(Self {
            mode,
            heading,
            path,
        });
        Some(run)
    }
    pub(super) fn single(&self) -> bool {
        matches!(self.mode, Mode::NoPickup | Mode::Fight)
    }
    pub(super) fn pickup(&self) -> bool {
        matches!(self.mode, Mode::Run | Mode::Travel)
    }
    fn corridor(&self) -> bool {
        matches!(self.mode, Mode::Rush | Mode::Go)
    }
    pub(super) fn reason(&self, o: &Observation) -> &'static str {
        let p = o.player_pos.offset(self.heading.delta());
        if occupied(o, p) {
            return "stopped: occupied";
        }
        match tile(o, p) {
            None => "stopped: unknown",
            Some(T::Door(_)) => "stopped: door",
            Some(T::Boulder) => "stopped: boulder",
            Some(T::Trap(_) | T::Lava | T::Water | T::MagicPortal) => "stopped: hazard",
            _ => "stopped: blocked",
        }
    }
    pub(super) fn allowed(&self, o: &Observation) -> bool {
        let p = o.player_pos.offset(self.heading.delta());
        if self.mode == Mode::Fight {
            return !o.visible_entities.iter().any(|e| {
                e.pos == p
                    && e.alive
                    && matches!(
                        e.faction,
                        Some(Faction::Pet | Faction::Peaceful | Faction::Shopkeeper)
                    )
            });
        }
        if self.mode == Mode::NoPickup {
            return !occupied(o, p) && tile(o, p) != Some(T::Boulder);
        }
        clear(o, o.player_pos, self.heading)
            && !(self.corridor() && matches!(tile(o, p), Some(T::Door(_))))
    }
    pub(super) fn arrived(&mut self, o: &Observation) -> Result<Option<D>, &'static str> {
        if self.single() {
            return Ok(None);
        }
        if self.mode == Mode::Travel {
            self.path.pop_front();
            if let Some(next) = self.path.front() {
                self.heading = *next;
                return Ok(Some(*next));
            }
            return Ok(None);
        }
        if self.corridor() {
            let here = o.player_pos;
            if !matches!(tile(o, here), Some(T::Floor))
                || super::view::floor_items(o).next().is_some()
            {
                return Err("interest");
            }
            // 갈림길 수는 직교 출구로 센다. 열린 방의 대각선은 독립 출구로 중복 집계하지 않는다.
            let forward = self.heading.delta();
            let mut exits = D::ALL.into_iter().filter(|d| {
                let delta = d.delta();
                d.orthogonal_components().is_none()
                    && delta.dx * forward.dx + delta.dy * forward.dy >= 0
                    && safe(o, here.offset(delta))
            });
            let first = exits.next();
            let multiple = exits.next().is_some();
            if self.mode == Mode::Rush && multiple {
                return Err("junction");
            }
            if !clear(o, here, self.heading) {
                if multiple {
                    return Err("ambiguous junction");
                }
                self.heading = first.ok_or("dead end")?;
            }
        }
        Ok(Some(self.heading))
    }
}
