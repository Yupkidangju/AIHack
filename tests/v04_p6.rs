//! 고정된 키만 입력한다. 경로 작성에 쓰인 월드 탐색기는 재생에 포함하지 않는다.
use aihack_ai_contract::{ItemKind, RunState};
use aihack_runtime::GameSession;
use aihack_tui::tui::{runtime_event_to_candidate, TuiApp, UiClock, UiRuntimeConfig};
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use std::{
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
    time::Duration,
};
#[derive(Default)]
struct Clock(AtomicU64);
impl UiClock for Clock {
    fn now(&self) -> Duration {
        Duration::from_millis(self.0.load(Ordering::Relaxed))
    }
}
struct Player(TuiApp, Arc<Clock>, String);
impl Player {
    fn new() -> Self {
        Self::start("_1")
    }
    fn start(keys: &str) -> Self {
        let clock = Arc::new(Clock::default());
        let mut p = Self(
            TuiApp::new_with_llm_enabled_and_clock(
                GameSession::try_new(42).unwrap(),
                UiRuntimeConfig::default(),
                false,
                clock.clone(),
            )
            .with_manual_start(),
            clock,
            String::new(),
        );
        p.keys(keys);
        p
    }
    fn keys(&mut self, keys: &str) {
        for (idx, ch) in keys.chars().enumerate() {
            self.2.push(ch);
            self.1 .0.fetch_add(700, Ordering::Relaxed);
            self.0.release_transition_gesture_on_idle();
            self.0.release_transition_gesture_on_idle();
            let key = if ch == '_' {
                KeyCode::Enter
            } else {
                KeyCode::Char(ch)
            };
            let event = Event::Key(KeyEvent::new(key, KeyModifiers::NONE));
            let candidate =
                runtime_event_to_candidate(event, 80, 24, &mut self.0).unwrap_or_else(|| {
                    panic!(
                        "missing {idx} {ch} in {keys} at {:?} {:?}",
                        self.0.revision(),
                        self.0.run_state()
                    )
                });
            let choose_first = matches!(
                candidate,
                aihack_tui::tui::UiCommandCandidate::BeginAction(',')
            );
            let before = choose_first.then(|| self.0.revision());
            assert!(!self.0.handle_candidate_owned(candidate).unwrap());
            if let Some(before) = before {
                // 과거 키열의 Pickup은 같은 칸에 여럿이면 첫 물건을 집었다.
                assert_eq!(ch, ',');
                assert_eq!(self.0.revision(), before);
                self.keys("1");
                assert_eq!(self.0.revision().turn, before.turn + 1);
            }
            assert!(self.0.storage_error().is_none());
        }
    }
    fn segment(&mut self, line: &str) -> u64 {
        let mut fields = line.split_whitespace();
        let turn = fields.next().unwrap().parse::<u64>().unwrap();
        let level = fields.next().unwrap();
        self.keys(fields.next().unwrap());
        let o = self.0.observation();
        let c = o.campaign.unwrap();
        let actual = format!("{:?}{}", o.current_level.branch, o.current_level.depth);
        println!(
            "P6 {} {} {:?} HP {} MP {} hunger {} xp {} lv {} goal {} {:?} {:?}",
            o.turn,
            actual,
            o.player_pos,
            o.player.hp,
            o.player.mp,
            o.player.hunger,
            c.xp,
            c.level,
            c.has_amulet,
            self.0.run_state(),
            self.0.revision().snapshot_hash
        );
        assert_eq!(o.turn, turn, "{line} {:?}", o.last_events);
        assert_eq!(actual, level);
        turn
    }
    fn check_end_screen(&mut self, expected: &str) {
        use ratatui::{backend::TestBackend, Terminal};
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|frame| aihack_tui::tui::render_frame(frame, &mut self.0))
            .unwrap();
        let screen = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        assert!(screen.contains(expected), "{screen}");
        assert!(screen.contains("New Run"));
    }
    fn restore(&mut self) {
        let before = self.0.revision();
        let o = self.0.observation();
        self.0.quick_save().unwrap();
        self.0.quick_load().unwrap();
        assert_eq!(self.0.revision(), before);
        assert_eq!(self.0.observation(), o);
    }
}
const WIN: &str = include_str!("fixtures/v04_p6/win.keys");
#[test]
fn knight_to_astral() {
    use aihack_ai_contract::GameEvent;
    use aihack_core::domain::entity::Faction;
    let mut p = Player::new();
    let pet = |p: &Player| {
        p.0.observation()
            .visible_entities
            .into_iter()
            .find(|e| e.faction == Some(Faction::Pet))
            .unwrap()
            .entity
    };
    let pony = pet(&p);
    for line in WIN.lines() {
        let turn = p.segment(line);
        let o = p.0.observation();
        let camp = o.campaign.as_ref().unwrap();
        match turn {
            32 => assert!(o
                .last_events
                .iter()
                .any(|e| matches!(e, GameEvent::TrapTriggered { .. }))),
            78 | 144 | 200 | 270 => assert_eq!(pet(&p), pony),
            101 => assert!(o
                .last_events
                .iter()
                .any(|e| matches!(e, GameEvent::TileRevealed { .. }))),
            267 => assert!(camp.xp > 0 && camp.level > 1),
            555 => assert!(o
                .last_events
                .iter()
                .any(|e| matches!(e, GameEvent::SpellCast { .. }))),
            1020 | 1022 => assert!(camp.has_amulet),
            1021 => assert!(!camp.has_amulet),
            1405 | 1524 | 1584 | 1756 | 1969 => {
                assert!(o.last_events.iter().any(|e|matches!(e,GameEvent::Message{text,..} if text.contains("pursuing") || text.contains("Wizard of Yendor"))));
                println!("pursuit {turn} {:?}", o.last_events.last())
            }
            _ => (),
        }
        if matches!(turn, 102 | 1022 | 1405) {
            p.restore();
        }
    }
    assert!(matches!(p.0.run_state(), RunState::Victory { .. }));
    p.restore();
    assert_eq!(p.0.revision().snapshot_hash.0, "8eb83194ee9e2b69");
    p.check_end_screen("ASCENDED");
}
#[test]
fn branch_rewards_and_return() {
    let mut p = Player::new();
    for line in WIN.lines() {
        let turn = p.segment(line);
        if turn == 267 {
            let before = p.0.observation();
            p.keys("S,");
            let bag = p.0.observation();
            let corpse = bag
                .inventory
                .iter()
                .find(|i| i.kind == ItemKind::Corpse)
                .unwrap();
            println!(
                "corpse {:?} {} {:?}",
                corpse.name, corpse.letter.0, corpse.item
            );
            p.keys("ff");
            let after = p.0.observation();
            assert!(after.player.hunger > before.player.hunger);
            assert!(!after.inventory.iter().any(|i| i.item == corpse.item));
            println!("eat {} -> {}", before.player.hunger, after.player.hunger);
            p.keys("L");
            assert_eq!(before, p.0.observation());
            p.segment(include_str!("fixtures/v04_p6/gift.keys").trim());
            let gift =
                p.0.observation()
                    .inventory
                    .into_iter()
                    .find(|i| i.artifact_id.as_deref() == Some("sunsword"))
                    .unwrap();
            assert_eq!(gift.kind, ItemKind::BroadSword);
            println!("gift {:?} {:?}", gift.name, gift.facts);
            p.keys("L");
            assert_eq!(before, p.0.observation());
        }
        if turn == 488 || turn == 572 {
            let rev = p.0.revision();
            let original = p.0.observation();
            p.keys("S");
            let tape = if turn == 488 {
                include_str!("fixtures/v04_p6/soko.keys")
            } else {
                include_str!("fixtures/v04_p6/quest.keys")
            };
            for step in tape.lines() {
                p.segment(step);
            }
            let obs = p.0.observation();
            assert!(obs
                .inventory
                .iter()
                .any(|i| i.kind == ItemKind::AmuletReflection
                    && i.artifact_id.is_some() == (turn == 572)));
            p.keys("L");
            assert_eq!(rev, p.0.revision());
            assert_eq!(original, p.0.observation());
            if turn == 572 {
                let sword = |p: &Player| {
                    p.0.observation()
                        .campaign
                        .unwrap()
                        .skills
                        .into_iter()
                        .find(|s| s.category == aihack_ai_contract::SkillCategory::Sword)
                        .unwrap()
                };
                let before = sword(&p);
                assert!(before.ready);
                p.keys("X2");
                let after = sword(&p);
                println!("enhance {before:?} -> {after:?}");
                assert_eq!(before.rank.next(), Some(after.rank));
                p.restore();
                break;
            }
        }
    }
}
#[test]
fn natural_death() {
    let mut p = Player::new();
    let pet =
        p.0.observation()
            .visible_entities
            .into_iter()
            .find(|e| e.faction == Some(aihack_ai_contract::Faction::Pet))
            .unwrap()
            .entity;
    let mut hostile = false;
    for _ in 0..1100 {
        if !matches!(p.0.run_state(), RunState::Playing) {
            break;
        }
        p.keys(".");
        if !hostile
            && p.0
                .observation()
                .visible_entities
                .iter()
                .any(|e| e.entity == pet && e.faction == Some(aihack_ai_contract::Faction::Hostile))
        {
            println!("former pet hostile {:?}", p.0.revision());
            hostile = true;
        }
    }
    println!("death {:?} {:?}", p.0.revision(), p.0.run_state());
    assert!(hostile);
    assert!(
        matches!(p.0.run_state(), RunState::GameOver { cause:aihack_core::domain::combat::DeathCause::Combat{attacker},.. } if attacker==pet)
    );
    p.restore();
    assert_eq!(p.0.revision().turn, 692);
    assert_eq!(p.0.revision().snapshot_hash.0, "b5f96ddfe3d3e8e8");
    p.check_end_screen("GAME OVER");
}

#[test]
fn sensory_changes() {
    let mut monk = Player::start("_m");
    let seen = |p: &Player| {
        p.0.observation()
            .visible_tiles
            .iter()
            .filter(|t| t.visible)
            .count()
    };
    let normal = seen(&monk);
    monk.keys("ag");
    assert!(monk.0.observation().player.blindfolded);
    let blind = seen(&monk);
    assert!(blind < normal);
    monk.restore();
    monk.keys("ag");
    assert_eq!(normal, seen(&monk));
    let mut digger = Player::start("_k");
    let lamp = |p: &Player| {
        p.0.observation()
            .inventory
            .into_iter()
            .find(|i| i.kind == ItemKind::OilLamp)
            .unwrap()
    };
    let initial = lamp(&digger).facts.unwrap().uses.unwrap();
    digger.keys("ac.");
    digger.restore();
    let lit = lamp(&digger);
    assert!(lit.tool_active);
    assert!(lit.facts.unwrap().uses.unwrap() < initial);
    digger.keys("ac");
    assert!(!lamp(&digger).tool_active);
    println!(
        "vision {normal} -> {blind} -> {normal}, fuel {initial} -> {:?}",
        lamp(&digger).facts.unwrap().uses
    );
}

// survival-v1 왕복 지점에서 다른 공개 이동으로 벗어날 수 있는지 확인한다.
#[test]
fn escape_policy_loop() {
    let mut p = Player::new();
    p.keys("kklllll");
    let start = p.0.observation();
    assert_eq!((start.player_pos.x, start.player_pos.y), (13, 2));
    p.keys("jk");
    let back = p.0.observation();
    assert_eq!(back.player_pos, start.player_pos);
    println!(
        "loop {:?} moves {:?}",
        back.player_pos,
        back.legal_actions
            .iter()
            .filter(|cmd| matches!(cmd, aihack_ai_contract::CommandIntent::Move(_)))
            .collect::<Vec<_>>()
    );
    p.keys("h");
    let end = p.0.observation();
    assert_eq!((end.player_pos.x, end.player_pos.y), (12, 2));
    assert_eq!(end.turn, start.turn + 3);
}

// 같은 깊이의 서로 다른 층에 실제로 도달한다. 이동 기록에는 메모 입력을 보태지 않는다.
#[test]
fn audit87_visited_branch_notes() {
    fn input(p: &mut Player, seq: &str) {
        let rev = p.0.revision();
        for c in seq.chars() {
            p.1 .0.fetch_add(700, Ordering::Relaxed);
            p.0.release_transition_gesture_on_idle();
            p.0.release_transition_gesture_on_idle();
            let key = match c {
                '\n' => KeyCode::Enter,
                '~' => KeyCode::Esc,
                _ => KeyCode::Char(c),
            };
            assert!(runtime_event_to_candidate(
                Event::Key(KeyEvent::new(key, KeyModifiers::NONE)),
                80,
                24,
                &mut p.0
            )
            .is_none());
        }
        assert_eq!(p.0.revision(), rev);
    }
    let mut p = Player::new();
    input(&mut p, "#annotate\n\nMainNote\n");
    for line in WIN.lines().take(10) {
        let turn = p.segment(line);
        if turn == 200 {
            input(&mut p, "#annotate\n\nMinesNote\n");
        }
    }
    assert_eq!(p.0.revision().turn, 329);
    p.restore();
    for page in ["annotate", "overview"] {
        input(&mut p, &format!("#{page}\n"));
        let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
        term.draw(|f| aihack_tui::tui::render_frame(f, &mut p.0))
            .unwrap();
        let text = term
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|c| c.symbol())
            .collect::<String>();
        assert!(
            text.contains("MainNote") && text.contains("MinesNote"),
            "{text}"
        );
        println!("{page} at 329: MainNote and MinesNote visible");
        input(&mut p, "~");
    }
}

#[test]
fn gp14_natural_gehennom() {
    use aihack_ai_contract::{EntityKind, MonsterKind};
    use std::fs;
    let clock = Arc::new(Clock::default());
    let mut p = Player(
        TuiApp::new_with_llm_enabled_and_clock(
            GameSession::try_new(42).unwrap(),
            UiRuntimeConfig::default(),
            false,
            clock.clone(),
        ),
        clock,
        String::new(),
    );
    let dir = std::env::var_os("GP14_CAPTURE").map(std::path::PathBuf::from);
    if let Some(d) = &dir {
        fs::create_dir_all(d).unwrap();
        p.0 = p.0.with_save_directory(d).unwrap();
    }
    let capture = |p: &mut Player, name: &str| {
        p.restore();
        if let Some(d) = &dir {
            fs::copy(d.join("quick-save.json"), d.join(format!("{name}.json"))).unwrap();
        }
    };
    p.keys("_1");
    for (n, line) in WIN.lines().take(17).enumerate() {
        let mut path = line.split_whitespace().nth(2).unwrap().to_owned();
        if n == 0 {
            path = path.replacen("waebec", "...", 1);
        }
        if n == 16 {
            assert_eq!(path.pop(), Some('>'));
            p.keys(&path);
            capture(&mut p, "before");
            p.keys(">");
        } else {
            p.keys(&path)
        }
        let o = p.0.observation();
        println!(
            "{} {:?} {:?} hp={} {:?}",
            o.turn,
            o.current_level,
            o.player_pos,
            o.player.hp,
            p.0.revision()
        );
        assert_eq!(
            o.turn,
            line.split_whitespace()
                .next()
                .unwrap()
                .parse::<u64>()
                .unwrap()
        );
    }
    let o = p.0.observation();
    let find = |o: &aihack_ai_contract::Observation| {
        o.visible_entities
            .iter()
            .find(|e| e.kind == EntityKind::Monster(MonsterKind::DemiLich))
            .map(|e| e.pos)
    };
    println!(
        "encounter {:?} {:?}",
        find(&o),
        o.last_events.iter().rev().take(10).collect::<Vec<_>>()
    );
    assert!(find(&o).is_some());
    capture(&mut p, "encounter");
    if let Some(d) = &dir {
        fs::write(d.join("natural.keys"), &p.2).unwrap()
    }
    p.keys(".");
    let after = p.0.observation();
    println!(
        "response hp={} {:?}",
        after.player.hp,
        after.last_events.iter().rev().take(6).collect::<Vec<_>>()
    );
    capture(&mut p, "response");
    p.keys("kk");
    let adjacent = p.0.observation();
    let pos = find(&adjacent).unwrap();
    assert_eq!(pos.chebyshev_distance(adjacent.player_pos), 1);
    capture(&mut p, "adjacent");
    for c in "#turn\ndemilich\n!".chars() {
        p.2.push(if c == '\n' { '_' } else { c });
        p.1 .0.fetch_add(700, Ordering::Relaxed);
        p.0.release_transition_gesture_on_idle();
        p.0.release_transition_gesture_on_idle();
        let key = if c == '\n' {
            KeyCode::Enter
        } else {
            KeyCode::Char(c)
        };
        assert!(runtime_event_to_candidate(
            Event::Key(KeyEvent::new(key, KeyModifiers::NONE)),
            80,
            24,
            &mut p.0
        )
        .is_none());
    }
    let turned = p.0.observation();
    assert_eq!(turned.turn, 648);
    assert!(format!("{:?}", turned.last_events).contains("resists your holy"));
    println!(
        "natural resistance {:?} {:?}",
        p.0.revision(),
        turned.last_events.iter().rev().take(5).collect::<Vec<_>>()
    );
    capture(&mut p, "resisted");
    if let Some(d) = dir {
        fs::write(d.join("natural-full.keys"), &p.2).unwrap();
    }
}
