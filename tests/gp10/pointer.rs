use super::{knight, p, Pos};
use aihack_tui::tui::{compute_layout, runtime_event_to_candidate, TuiApp, UiRuntimeConfig};
use crossterm::event::{
    Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
fn start() -> TuiApp {
    TuiApp::new(knight(), UiRuntimeConfig::default())
}
fn input(app: &mut TuiApp, event: Event) {
    if let Some(c) = runtime_event_to_candidate(event, 80, 24, app) {
        app.handle_candidate_owned(c).unwrap();
    }
}
fn keys(app: &mut TuiApp, sequence: &str) {
    for ch in sequence.chars() {
        let code = match ch {
            '\n' => KeyCode::Enter,
            '\x1b' => KeyCode::Esc,
            _ => KeyCode::Char(ch),
        };
        input(app, Event::Key(KeyEvent::new(code, KeyModifiers::NONE)));
    }
}
fn click(app: &mut TuiApp, target: Pos) {
    let map = compute_layout(80, 24).map;
    let (column, row) = app
        .viewport_for_observation(compute_layout(80, 24))
        .world_to_terminal(target, map)
        .unwrap();
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        input(
            app,
            Event::Mouse(MouseEvent {
                kind,
                column,
                row,
                modifiers: KeyModifiers::NONE,
            }),
        );
    }
}
#[test]
fn pet() {
    for mode in [";n", ";f"] {
        let mut app = start();
        let before = app.observation();
        keys(&mut app, mode);
        click(&mut app, Pos { x: 7, y: 3 });
        assert_eq!(app.revision().turn, 0, "{mode}");
        assert_eq!(before, app.observation());
        assert!(!app.advance_pending());
    }
}
#[test]
fn empty_fight() {
    let mut app = start();
    keys(&mut app, ";f");
    click(&mut app, p(9));
    assert_eq!(app.observation().player_pos, p(8));
    assert_eq!(app.revision().turn, 1);
    let mut control = start();
    keys(&mut control, ";f6");
    assert_eq!(app.observation(), control.observation());
}
#[test]
fn sword() {
    let mut app = start();
    if let Some(folder) = std::env::var_os("AIHACK_GP10_CAPTURE") {
        let dir = std::path::PathBuf::from(folder);
        std::fs::create_dir(&dir).unwrap();
        app = app.with_save_directory(&dir).unwrap();
    }
    keys(&mut app, "#drop\nlong sword\n!@6");
    let before = app.observation();
    assert_eq!(
        (before.turn, before.player_pos, before.inventory.len()),
        (2, p(9), 4)
    );
    keys(&mut app, ";n4;n");
    click(&mut app, p(8));
    let extra = app.advance_pending();
    app.quick_save().unwrap();
    println!(
        "Classic after click turn {} pos {:?} extra pickup {extra} inventory {}",
        app.revision().turn,
        app.observation().player_pos,
        app.observation().inventory.len()
    );
    assert_eq!(app.revision().turn, 2);
    assert!(!extra);
    assert_eq!(app.observation(), before);
    app.quick_load().unwrap();
    assert_eq!(app.observation(), before);
    keys(&mut app, ";n\x1b");
    click(&mut app, p(8));
    assert!(app.advance_pending());
    assert_eq!(app.revision().turn, 4);
    assert_eq!(app.observation().inventory.len(), 5);
}
#[test]
fn directions_cancel_and_manual_click() {
    for mode in [";r", ";q", ";g", ";u", ";n"] {
        let mut app = start();
        keys(&mut app, mode);
        click(&mut app, p(9));
        let mut control = start();
        keys(&mut control, &format!("{mode}6"));
        assert_eq!(app.observation(), control.observation());
        let continues = matches!(mode, ";r" | ";q" | ";g");
        assert_eq!(app.advance_pending(), continues, "{mode}");
        if continues {
            let before = app.observation();
            click(&mut app, before.player_pos);
            assert!(!app.advance_pending());
            assert_eq!(before, app.observation());
        }
    }
    for (mode, target) in [(";", p(9)), (";n", p(8)), (";f", p(11)), (";r", p(8))] {
        let mut app = start();
        keys(&mut app, mode);
        click(&mut app, target);
        assert_eq!(app.revision().turn, 0, "{mode}");
        click(&mut app, p(9));
        assert_eq!(app.observation().player_pos, p(9));
        click(&mut app, p(9));
        assert_eq!(app.revision().turn, 2);
    }
}
