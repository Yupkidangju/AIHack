//! 지도 접두 입력만 편집한다. 경로와 실행 판정은 SessionAdapter가 맡는다.
use super::{
    compute_layout, input, Event, KeyCode, KeyEventKind, MouseEventKind, RunState, TuiApp,
    UiOverlay,
};
use crossterm::event::MouseButton;

fn preview(app: &mut TuiApp, coords: &str) {
    app.motion_input = Some(format!("t{coords}/"));
    app.control(&format!("preview/{coords}"));
}
pub(super) fn intercept(app: &mut TuiApp, event: &Event, width: u16, height: u16) -> bool {
    if app.run_state() != RunState::Playing
        || app.overlay != UiOverlay::None
        || app.directory.is_some()
        || app.menu.is_some()
        || app.soft_input.is_some()
        || app.count_input.is_some()
    {
        return false;
    }
    if let Event::Mouse(mouse) = event {
        if let Some(s) = &app.motion_input {
            if mouse.kind == MouseEventKind::Down(MouseButton::Left) {
                let layout = compute_layout(width, height);
                let viewport = app.viewport_for_observation(layout);
                let target = viewport.terminal_to_world(mouse.column, mouse.row, layout.map);
                if super::rect_contains(layout.map, mouse.column, mouse.row) {
                    if let Some(p) = target.filter(|_| s.starts_with('t')) {
                        preview(app, &format!("{},{}", p.x, p.y));
                    } else {
                        let mode = app.motion_input.take().unwrap_or_default();
                        let dir = target.and_then(|p| {
                            input::direction_from_delta(
                                p.x - viewport.player_pos.x,
                                p.y - viewport.player_pos.y,
                            )
                        });
                        direction(app, &mode, dir);
                    }
                    // 자기 칸과 먼 칸도 여기서 소비한다. 일반 대기·이동으로 넘기지 않는다.
                    return true;
                }
            }
            if matches!(mouse.kind, MouseEventKind::Moved | MouseEventKind::Up(_)) {
                return true;
            }
            app.motion_input = None;
            app.input_notice = None;
        }
        return false;
    }
    let Event::Key(key) = event else { return false };
    if key.kind != KeyEventKind::Press {
        return app.motion_input.is_some();
    }
    let Some(value) = app.motion_input.take() else {
        if key.code != KeyCode::Char(';') {
            return false;
        }
        app.motion_input = Some(String::new());
        app.input_notice = Some("r Run q Quiet u Rush g Go n Step f Fight t Travel".into());
        return true;
    };
    match key.code {
        KeyCode::Esc => app.input_notice = Some("Move cancelled".into()),
        KeyCode::Char('S') => return false,
        code if value.is_empty() => {
            let mode = match code {
                KeyCode::Char('r') => "run",
                KeyCode::Char('q') => "quiet",
                KeyCode::Char('g') => "go",
                KeyCode::Char('u') => "rush",
                KeyCode::Char('n') => "nopickup",
                KeyCode::Char('f') => "fight",
                KeyCode::Char('t') => "t",
                _ => {
                    app.input_notice = Some("Move cancelled".into());
                    return true;
                }
            };
            app.motion_input = Some(mode.into());
            app.input_notice = Some(if mode == "t" {
                "Travel · click map or enter x,y".into()
            } else {
                format!("{mode} · direction or Esc")
            });
        }
        code if value.starts_with('t') => {
            let coords = &value[1..];
            match code {
                KeyCode::Enter if coords.ends_with('/') => {
                    app.control(&format!("move/travel/{}", coords.trim_end_matches('/')))
                }
                KeyCode::Enter
                    if coords.split_once(',').is_some_and(|(x, y)| {
                        [x, y].iter().all(|s| {
                            (1..=5).contains(&s.len()) && s.bytes().all(|c| c.is_ascii_digit())
                        })
                    }) =>
                {
                    preview(app, coords)
                }
                KeyCode::Backspace | KeyCode::Char('0'..='9' | ',') => {
                    let mut next = coords.trim_end_matches('/').to_owned();
                    if let KeyCode::Char(ch) = code {
                        if next.len() < 12 {
                            next.push(ch)
                        }
                    } else {
                        next.pop();
                    }
                    app.input_notice = Some(format!("Travel x,y · {next} · Enter"));
                    app.motion_input = Some(format!("t{next}"));
                }
                _ => app.input_notice = Some("Travel cancelled".into()),
            }
        }
        code => direction(app, &value, input::direction_key(code).map(|(_, dir)| dir)),
    }
    true
}

fn direction(app: &mut TuiApp, mode: &str, dir: Option<crate::core::Direction>) {
    if let Some(dir) = dir.filter(|_| !mode.is_empty()) {
        app.control(&format!("move/{mode}/{dir:?}"));
    } else {
        app.input_notice = Some("Move cancelled · direction required".into());
    }
}
