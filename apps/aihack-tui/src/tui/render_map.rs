use crate::core::Observation;
use ratatui::{buffer::Buffer, layout::Rect, style::Style, widgets::Widget};

use super::{labels::AutoLabel, viewport::Viewport, UiTheme};

/// 라벨 표시를 지원하는 맵 위젯이다.
pub struct MapWidget<'a> {
    pub observation: &'a Observation,
    pub viewport: Viewport,
    /// 호환용 입력이다. 라벨은 지도 셀 대신 조사 패널 제목에서 표시한다.
    pub labels: &'a [AutoLabel],
    pub theme: UiTheme,
}

impl Widget for MapWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let map = aihack_runtime::adapter::PublicMap::project(self.observation);
        ProjectedMapWidget {
            map: &map,
            viewport: self.viewport,
            theme: self.theme,
        }
        .render(area, buf);
    }
}

pub(super) struct ProjectedMapWidget<'a> {
    pub map: &'a aihack_runtime::adapter::PublicMap,
    pub viewport: Viewport,
    pub theme: UiTheme,
}
impl Widget for ProjectedMapWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let map = self.map;
        for projected in &map.tiles {
            let tile = &projected.cell;
            if let Some((cx, cy)) = self.viewport.world_to_terminal(tile.pos, area) {
                use ratatui::style::Color;
                let glyph = projected.glyph;
                let style = if tile.visible {
                    let fg = match tile.tile {
                        crate::domain::tile::TileKind::Altar => match tile.altar_alignment {
                            Some(aihack_ai_contract::Alignment::Lawful) => Color::White,
                            Some(aihack_ai_contract::Alignment::Neutral) => Color::Yellow,
                            Some(aihack_ai_contract::Alignment::Chaotic) => Color::LightRed,
                            None => self.theme.fg,
                        },
                        crate::domain::tile::TileKind::Fountain => Color::Cyan,
                        crate::domain::tile::TileKind::DryFountain => self.theme.muted,
                        crate::domain::tile::TileKind::Sink => Color::Gray,
                        crate::domain::tile::TileKind::Water => Color::Blue,
                        crate::domain::tile::TileKind::Lava => Color::LightRed,
                        crate::domain::tile::TileKind::Boulder => Color::Gray,
                        crate::domain::tile::TileKind::MagicPortal => Color::LightMagenta,
                        crate::domain::tile::TileKind::Floor if tile.engraving.is_some() => {
                            self.theme.accent
                        }
                        _ => self.theme.fg,
                    };
                    Style::default().fg(fg).bg(self.theme.bg)
                } else {
                    Style::default().fg(self.theme.muted).bg(self.theme.bg)
                };
                buf[(cx, cy)].set_char(glyph).set_style(style);
            }
        }
        // 바닥 물건 위에 actor를 그리고 마지막에 player를 그려 겹친 셀의 우선순위를 보장한다.
        for actors in [false, true] {
            for entity in &map.entities {
                if entity.item == actors {
                    continue;
                }
                let glyph = entity.glyph;
                let fg = match entity.faction {
                    Some(aihack_ai_contract::Faction::Pet) => ratatui::style::Color::LightGreen,
                    Some(aihack_ai_contract::Faction::Shopkeeper) => ratatui::style::Color::White,
                    Some(aihack_ai_contract::Faction::Peaceful) => {
                        entity_color(entity.color.as_deref()).unwrap_or(ratatui::style::Color::Cyan)
                    }
                    _ => entity_color(entity.color.as_deref()).unwrap_or(if actors {
                        self.theme.danger
                    } else {
                        self.theme.accent
                    }),
                };
                if let Some((x, y)) = self.viewport.world_to_terminal(entity.pos, area) {
                    buf[(x, y)]
                        .set_char(glyph)
                        .set_style(Style::default().fg(fg).bg(self.theme.bg));
                }
            }
        }
        if let Some((px, py)) = self.viewport.world_to_terminal(map.player, area) {
            buf[(px, py)]
                .set_char('@')
                .set_style(Style::default().fg(self.theme.accent).bg(self.theme.bg));
        }
    }
}

fn entity_color(color: Option<&str>) -> Option<ratatui::style::Color> {
    use ratatui::style::Color;
    match color? {
        "brown" | "yellow" | "orange" => Some(Color::Yellow),
        "bright_yellow" => Some(Color::LightYellow),
        "gray" | "dark_gray" => Some(Color::Gray),
        "black" => Some(Color::DarkGray),
        "bright_blue" => Some(Color::LightBlue),
        "blue" => Some(Color::Blue),
        "green" => Some(Color::Green),
        "bright_green" => Some(Color::LightGreen),
        "magenta" => Some(Color::Magenta),
        "bright_magenta" => Some(Color::LightMagenta),
        "red" => Some(Color::Red),
        "bright_red" => Some(Color::LightRed),
        "cyan" => Some(Color::Cyan),
        "bright_cyan" => Some(Color::LightCyan),
        "white" => Some(Color::White),
        _ => None,
    }
}
