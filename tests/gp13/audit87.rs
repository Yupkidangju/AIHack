use super::*;
fn input(tag: &str, fallback: impl FnOnce() -> GameSession) -> GameSession {
    let Some(dir) = std::env::var_os("GP13_A87_INPUT") else {
        return fallback();
    };
    let bytes = std::fs::read(std::path::PathBuf::from(dir).join(tag)).unwrap();
    GameSession::from_save_data(serde_json::from_slice(&bytes).unwrap()).unwrap()
}
fn screen(g: GameSession, width: u16, sequence: &str) -> String {
    use ratatui::{backend::TestBackend, Terminal};
    let mut app = TuiApp::new(g, UiRuntimeConfig::default());
    for c in sequence.chars() {
        let code = match c {
            '\n' => K::Enter,
            '~' => K::Esc,
            _ => K::Char(c),
        };
        assert!(runtime_event_to_candidate(
            Event::Key(KeyEvent::new(code, M::NONE)),
            width,
            24,
            &mut app
        )
        .is_none());
    }
    let mut term = Terminal::new(TestBackend::new(width, 24)).unwrap();
    term.draw(|f| aihack_tui::tui::render_frame(f, &mut app))
        .unwrap();
    term.backend()
        .buffer()
        .content
        .chunks(width.into())
        .map(|r| r.iter().map(|c| c.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}
#[test]
fn name_opens_call() {
    let mut app = TuiApp::new(start(), UiRuntimeConfig::default());
    let before = app.revision();
    for s in ["call", "name", "NAME", "CaLl"] {
        keys(&mut app, &format!("#{s}\n"));
        let f = frame(&mut app);
        assert!(
            f.starts_with("Call-") && f.contains("Itemalongsword"),
            "{s} {}",
            &f[..18]
        );
        keys(&mut app, "long sword\nCancel~~");
    }
    keys(&mut app, "#Name\nlong sword\nSwordName\n");
    app.quick_save().unwrap();
    app.quick_load().unwrap();
    keys(&mut app, "#call\nlong sword");
    assert!(frame(&mut app).contains("SwordName"));
    keys(&mut app, "~#discoveries\n");
    assert!(frame(&mut app).starts_with("Discoveries"));
    let unavailable = labels(&A::from(start()), "Unavailable");
    assert!(
        !unavailable.contains("name · not supported")
            && unavailable.contains("shell · not supported")
    );
    assert_eq!(app.revision(), before);
}
#[test]
fn visible_width() {
    let mut cases = Vec::new();
    for (tag, alias) in [
        ("one", "가나다라마바사아자차카타"),
        ("two", "가나다라마바사아자차카파"),
    ] {
        let g = input(&format!("{tag}.json"), || {
            let mut a = A::from(start());
            edit(&mut a, "Call", "Item a ", alias);
            reload(&a, &format!("{tag}.json"))
        });
        cases.push((tag, alias, g));
    }
    let mut failures = vec![];
    for width in [60, 80, 100] {
        for page in ["inventory", "call"] {
            let mut previous = String::new();
            for (tag, alias, g) in &cases {
                let f = screen(g.clone(), width, &format!("#{page}\nlong sword"));
                if let Some(root) = std::env::var_os("GP13_CAPTURE") {
                    let dir = std::path::PathBuf::from(root);
                    std::fs::create_dir_all(&dir).unwrap();
                    std::fs::write(dir.join(format!("{tag}-{page}-{width}.txt")), &f).unwrap()
                }
                let complete = f
                    .replace([' ', '\n'], "")
                    .replace("...", "")
                    .contains(alias);
                println!("{width} {page} {alias} complete={complete}");
                if !complete || previous == f {
                    failures.push((width, page, *tag))
                }
                previous = f;
            }
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}
#[test]
fn item_filter_only() {
    let mut s = start().to_save_data();
    let owner = s.world.player_id;
    let wand = add(&mut s, I::WandFire, 1, L::Inventory { owner });
    s.world.entities.set_item_buc_known(wand, false);
    let mut app = TuiApp::new(
        GameSession::from_save_data(s).unwrap(),
        UiRuntimeConfig::default(),
    );
    let before = app.revision();
    keys(&mut app, "#call\nlong sword uncursed");
    assert!(frame(&mut app).contains("Itemalongsword"));
    keys(&mut app, "\nCursed\n#call\ncursed");
    assert!(frame(&mut app).contains("Nomatches"));
    keys(&mut app, "~#call\nbuc?");
    let f = frame(&mut app);
    assert!(f.contains("Itemf") && !f.contains("Appearance") && !f.contains("Pet"));
    keys(&mut app, "\nCancel~#call\nf buc?\n미상\n");
    app.quick_save().unwrap();
    app.quick_load().unwrap();
    keys(&mut app, "#call\nbuc?");
    assert!(frame(&mut app).contains("미상"));
    assert_eq!(before, app.revision());
}
#[test]
fn unvisited_preserved_not_listed() {
    use aihack_core::ids::{BranchId, LevelId};
    let mines = LevelId::new(BranchId::Mines, 1);
    let g = input("cases/levels.json", || {
        let mut s = start().to_save_data();
        s.journal.notes.push((mines, "기록".into()));
        GameSession::from_save_data(s).unwrap()
    });
    let original = g.to_save_data();
    for page in ["overview", "annotate"] {
        let frame = screen(g.clone(), 80, &format!("#{page}\n")).replace(' ', "");
        assert!(!frame.contains("기록") && !frame.contains("Mines1"));
    }
    let a = A::from(g);
    for page in ["Overview", "Annotate"] {
        let text = labels(&a, page);
        assert!(
            !text.contains("기록") && !text.contains("Mines 1"),
            "{text}"
        );
    }
    let reloaded = reload(&a, "unvisited.json").to_save_data();
    // 생성 직후의 메모리 전용 필드는 제외하고 저장 계약 전체를 대조한다.
    assert!(serde_json::to_vec(&original).unwrap() == serde_json::to_vec(&reloaded).unwrap());
    assert!(reloaded.journal.notes.contains(&(mines, "기록".into())));
}
#[test]
fn mixed_two_aliases_and_public_facts() {
    let mut s = start().to_save_data();
    let owner = s.world.player_id;
    let wand = add(&mut s, I::WandFire, 1, L::Inventory { owner });
    s.world.entities.set_item_buc_known(wand, false);
    let mut a = A::from(GameSession::from_save_data(s).unwrap());
    edit(&mut a, "Call", "Item f ", "검A가나다라마바사아자타");
    edit(&mut a, "Call", "Appearance ", "빛B가나다라마바사아자파");
    edit(&mut a, "Call", "Pet ", "Blessed");
    let g = reload(&a, "mixed.json");
    for width in [60, 80, 100] {
        let f = screen(g.clone(), width, "#inventory\nbuc?")
            .replace([' ', '\n'], "")
            .replace("...", "");
        assert!(
            f.contains("검A가나다라마바사아자타") && f.contains("빛B가나다라마바사아자파"),
            "{width} {f}"
        );
    }
    let b = topic(&a, "Call");
    assert!(b
        .rows
        .iter()
        .filter(|r| r.label.starts_with("Pet ") || r.label.starts_with("Appearance "))
        .all(|r| r.buc.is_none()));
    assert!(screen(g, 80, "#name\nblessed").contains("No matches"));
}
