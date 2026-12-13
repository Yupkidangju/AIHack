use crate::core::Pos;
use ratatui::layout::Rect;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Viewport {
    pub origin: Pos,
    pub player_pos: Pos,
    pub width: u16,
    pub height: u16,
    pub cell_width: u16,
    pub cell_height: u16,
}

impl Viewport {
    pub fn from_rect(origin: Pos, player_pos: Pos, rect: Rect) -> Self {
        Self {
            origin,
            player_pos,
            width: rect.width,
            height: rect.height,
            cell_width: 1,
            cell_height: 1,
        }
    }

    pub fn for_observation(obs: &crate::core::Observation, rect: Rect) -> Self {
        let (w, h) = aihack_runtime::terrain::dimensions(obs);
        let width = rect.width.min(w as u16);
        let height = rect.height.min(h as u16);
        let origin = Pos {
            x: (obs.player_pos.x - width as i16 / 2).clamp(0, w - width as i16),
            y: (obs.player_pos.y - height as i16 / 2).clamp(0, h - height as i16),
        };
        Self::from_rect(origin, obs.player_pos, Rect::new(0, 0, width, height))
    }

    fn content(self, rect: Rect) -> Rect {
        let width = self.width.min(rect.width);
        let height = self.height.min(rect.height);
        Rect::new(
            rect.x + (rect.width - width) / 2,
            rect.y + (rect.height - height) / 2,
            width,
            height,
        )
    }

    pub fn terminal_to_world(self, column: u16, row: u16, rect: Rect) -> Option<Pos> {
        let area = self.content(rect);
        let dx = column.checked_sub(area.x)?;
        let dy = row.checked_sub(area.y)?;
        if dx >= area.width || dy >= area.height {
            return None;
        }
        Some(Pos {
            x: self.origin.x.checked_add(i16::try_from(dx).ok()?)?,
            y: self.origin.y.checked_add(i16::try_from(dy).ok()?)?,
        })
    }

    pub fn world_to_terminal(self, pos: Pos, rect: Rect) -> Option<(u16, u16)> {
        let area = self.content(rect);
        let dx = u16::try_from(pos.x.checked_sub(self.origin.x)?).ok()?;
        let dy = u16::try_from(pos.y.checked_sub(self.origin.y)?).ok()?;
        if dx >= area.width || dy >= area.height {
            return None;
        }
        Some((area.x + dx, area.y + dy))
    }
}
