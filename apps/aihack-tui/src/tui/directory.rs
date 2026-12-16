//! 로컬 검색과 선택 상태. 확정 시에만 공통 Rust 실행 경계를 호출한다.
use super::*;
use aihack_runtime::adapter::field::Row;

// 렌더러와 같은 자소·열 기준으로 분할한다. 다음 줄의 표시 기호도 폭에 포함한다.
fn wrap_label(label: &str, width: u16) -> Vec<String> {
    use ratatui::text::Span;
    let mut lines = Vec::new();
    let mut row = String::new();
    let mut used = 0;
    for g in Span::raw(label).styled_graphemes(ratatui::style::Style::default()) {
        let cells = Span::raw(g.symbol).width();
        if used + cells > usize::from(width) && !row.is_empty() {
            lines.push(row);
            row = String::from("...");
            used = 3;
        }
        row.push_str(g.symbol);
        used += cells;
    }
    lines.push(row);
    lines
}

pub(super) struct Browser {
    book: Book,
    editing: Option<(usize, String)>,
    page: Option<usize>,
    query: String,
    cursor: usize,
    chosen: Vec<Pick>,
    digits: String,
    letter: bool,
    reverse: bool,
    hint: String,
}
enum Response {
    Continue,
    Close,
    Confirm,
    Edit(String),
}

impl Browser {
    fn new(book: Book, floor: bool) -> Self {
        let page = if floor {
            book.pages.iter().position(|p| p.name == "Underfoot")
        } else {
            None
        };
        Self {
            book,
            editing: None,
            page,
            query: String::new(),
            cursor: 0,
            chosen: vec![],
            digits: String::new(),
            letter: false,
            reverse: false,
            hint: String::new(),
        }
    }
    fn matches(&self) -> Vec<usize> {
        let q = self.query.to_lowercase();
        let test = |s: &str| {
            let lower = s.to_lowercase();
            q.split_whitespace().all(|word| lower.contains(word))
        };
        let mut rows: Vec<_> = if let Some(idx) = self.page {
            self.book.pages[idx]
                .rows
                .iter()
                .enumerate()
                .filter(|(_, r)| {
                    let lower = r.label.to_lowercase();
                    q.split_whitespace().all(|word| match word {
                        "cursed" | "uncursed" | "blessed" | "buc?" => r
                            .buc
                            .is_some_and(|status| status.eq_ignore_ascii_case(word)),
                        _ => lower.contains(word),
                    })
                })
                .map(|(i, _)| i)
                .collect()
        } else {
            let mut matches: Vec<_> = self
                .book
                .pages
                .iter()
                .enumerate()
                .filter(|(_, p)| {
                    test(&format!("{} {} {}", p.name, p.keys, p.help))
                        || (p.name == "Unavailable" && p.rows.iter().any(|r| test(&r.label)))
                })
                .map(|(i, _)| i)
                .collect();
            matches.sort_by_key(|&i| {
                let page = &self.book.pages[i];
                if page.name.eq_ignore_ascii_case(&q) {
                    0
                } else if page.keys.split_whitespace().any(|word| word == self.query) {
                    1
                } else if page
                    .keys
                    .split_whitespace()
                    .any(|word| word.eq_ignore_ascii_case(&q))
                {
                    2
                } else {
                    3
                }
            });
            matches
        };
        if self.reverse {
            rows.reverse()
        }
        rows
    }
    fn picked(&self, row: &Row) -> Option<usize> {
        self.chosen
            .iter()
            .position(|c| Some(&c.token) == row.token.as_ref())
    }
    fn toggle(&mut self, idx: usize) {
        let Some(p) = self.page else {
            self.page = Some(idx);
            self.reset();
            return;
        };
        let page = &self.book.pages[p];
        let row = &page.rows[idx];
        if let Some(editor) = &row.editor {
            self.editing = Some((idx, editor.value.clone().unwrap_or_default()));
            return;
        }
        let Some(token) = &row.token else { return };
        if let Some(pos) = self.picked(row) {
            self.chosen.remove(pos);
            return;
        }
        if !page.bulk {
            self.chosen.clear()
        }
        if self.chosen.len() >= self.book.max_picks {
            self.hint = "Selection full.".into();
            return;
        }
        let amount = if self.digits.is_empty() {
            row.limit
        } else {
            self.digits.parse().unwrap_or(0)
        };
        if amount == 0 || amount > row.limit {
            self.hint = format!("Choose 1 to {}", row.limit);
            return;
        }
        self.chosen.push(Pick {
            token: token.clone(),
            amount,
            letter: None,
        });
        self.digits.clear();
        self.letter = row.letter;
    }
    fn reset(&mut self) {
        self.chosen.clear();
        self.digits.clear();
        self.query.clear();
        self.cursor = 0;
        self.reverse = false;
        self.letter = false;
    }
    fn key(&mut self, code: KeyCode, height: u16) -> Response {
        if let Some((idx, value)) = &mut self.editing {
            let editor = self.book.pages[self.page.unwrap()].rows[*idx]
                .editor
                .as_ref()
                .unwrap();
            match code {
                KeyCode::Esc => return Response::Close,
                KeyCode::Enter => return Response::Edit(format!("{}/{}", editor.token, value)),
                KeyCode::Backspace => aihack_runtime::creation::erase_last(value),
                KeyCode::Char(c)
                    if editor.value.is_some() && !c.is_control() && value.len() < 384 =>
                {
                    value.push(c)
                }
                _ => {}
            }
            return Response::Continue;
        }
        let indices = self.matches();
        let current = indices.get(self.cursor).copied();
        self.hint.clear();
        let jump = height.saturating_sub(9).max(1) as usize;
        if self.letter {
            match code {
                KeyCode::Char(ch) if ch.is_ascii_alphabetic() => {
                    self.chosen[0].letter = Some(ch);
                    self.letter = false;
                }
                KeyCode::Esc => {
                    self.letter = false;
                    self.chosen.clear()
                }
                _ => {}
            }
            return Response::Continue;
        }
        match code {
            KeyCode::Esc => return Response::Close,
            KeyCode::Tab => {
                self.page = None;
                self.reset()
            }
            KeyCode::Up => self.cursor = self.cursor.saturating_sub(1),
            KeyCode::Down => self.cursor += 1,
            KeyCode::PageUp => self.cursor = self.cursor.saturating_sub(jump),
            KeyCode::PageDown => self.cursor += jump,
            KeyCode::Home => self.cursor = 0,
            KeyCode::End => self.cursor = indices.len(),
            KeyCode::Char('!')
                if self.page.is_some()
                    && !indices.is_empty()
                    && !self.chosen.is_empty()
                    && self.digits.is_empty() =>
            {
                return Response::Confirm
            }
            KeyCode::Enter => {
                if let Some(i) = current {
                    self.toggle(i)
                }
            }
            KeyCode::Char('~') => {
                self.reverse = !self.reverse;
                self.cursor = 0
            }
            KeyCode::Char(ch @ ('*' | '@'))
                if self.page.is_some_and(|p| self.book.pages[p].bulk) =>
            {
                let page = &self.book.pages[self.page.unwrap()];
                let set: Vec<_> = indices
                    .iter()
                    .map(|&i| &page.rows[i])
                    .filter(|r| ch == '*' || self.picked(r).is_none())
                    .filter_map(|r| {
                        Some(Pick {
                            token: r.token.clone()?,
                            amount: r.limit,
                            letter: None,
                        })
                    })
                    .collect();
                if set.len() > self.book.max_picks {
                    self.hint = "Filter first (one pack per request).".into()
                } else {
                    self.chosen = set;
                    self.digits.clear()
                }
            }
            KeyCode::Char(ch)
                if ch.is_ascii_digit()
                    && self
                        .page
                        .is_some_and(|p| self.book.pages[p].rows.iter().any(|r| r.limit > 1)) =>
            {
                if self.digits.len() < 5 {
                    self.digits.push(ch);
                } else {
                    self.hint = "Quantity too large".into()
                }
            }
            KeyCode::Backspace => {
                if self.digits.pop().is_none() {
                    self.query.pop();
                    self.cursor = 0
                }
            }
            KeyCode::Char(c) if !c.is_control() && self.query.len() < 60 => {
                self.query.push(c);
                self.cursor = 0
            }
            _ => {}
        }
        self.cursor = self.cursor.min(self.matches().len().saturating_sub(1));
        Response::Continue
    }
    fn help(&self) -> &str {
        self.page.map_or(
            "Search commands, aliases or keys. Enter opens a topic.",
            |idx| self.book.pages[idx].help.as_str(),
        )
    }
    fn first_row(&self, width: u16) -> usize {
        2 + self
            .help()
            .chars()
            .count()
            .div_ceil(usize::from(width.saturating_sub(1).max(1)))
            .min(2)
    }
    pub(super) fn draw(&self, f: &mut ratatui::Frame, size: Rect, theme: UiTheme) {
        let indices = self.matches();
        let page = self.page.map(|i| &self.book.pages[i]);
        let title = page.map_or("Command directory", |p| p.name.as_str());
        if let Some((idx, value)) = &self.editing {
            let row = &page.unwrap().rows[*idx];
            let edit = row.editor.as_ref().unwrap();
            let mut lines = wrap_label(&row.label, size.width);
            lines.push(edit.hint.into());
            if edit.value.is_some() {
                lines.push(format!("> {value}_"))
            }
            lines.push("Enter confirm · Esc cancel".into());
            f.render_widget(
                render_panels::ThemedTextPanel {
                    title,
                    lines,
                    theme,
                },
                size,
            );
            return;
        }
        let mut lines = vec![format!(
            "Find: {}_   {}/{}",
            self.query,
            usize::from(!indices.is_empty()) + self.cursor,
            indices.len()
        )];
        let text = self.help();
        let width = size.width.saturating_sub(1) as usize;
        let chars: Vec<_> = text.chars().collect();
        for line in chars.chunks(width.max(1)).take(2) {
            lines.push(line.iter().collect())
        }
        let count = size.height.saturating_sub(9).max(1) as usize;
        let start = self.cursor / count * count;
        if indices.is_empty() {
            lines.push("No matches or no available targets here.".into())
        }
        let mut continuation = Vec::new();
        for (pos, &i) in indices.iter().enumerate().skip(start).take(count) {
            let mark = if pos == self.cursor { ">" } else { " " };
            if let Some(p) = page {
                let r = &p.rows[i];
                let check = if let Some(n) = self.picked(r) {
                    let pick = &self.chosen[n];
                    format!(
                        "[{}]",
                        pick.letter
                            .map_or_else(|| pick.amount.to_string(), |c| c.to_string())
                    )
                } else if r.editor.is_some() {
                    "[>]".into()
                } else if r.token.is_some() {
                    "[ ]".into()
                } else {
                    "   ".into()
                };
                let row = format!("{mark} {check} {}", r.label);
                if pos == self.cursor {
                    let mut parts = wrap_label(&row, size.width).into_iter();
                    lines.push(parts.next().unwrap());
                    continuation.extend(parts);
                } else {
                    lines.push(row);
                }
            } else {
                let p = &self.book.pages[i];
                let state = if p.rows.is_empty() {
                    "not now".to_string()
                } else {
                    format!("{}", p.rows.len())
                };
                lines.push(format!("{mark} {:<14} {:>7}  {}", p.name, state, p.keys))
            }
        }
        // 목록의 화면 행과 클릭 위치는 그대로 유지한다.
        lines.extend(continuation);
        lines.push(if self.letter {
            "Destination letter: a-z / A-Z".into()
        } else if page.is_some_and(|p| p.rows.iter().any(|r| r.editor.is_some())) {
            "Enter or click [>] to edit".into()
        } else if !self.hint.is_empty() {
            self.hint.clone()
        } else {
            format!(
                "{} selected · quantity {} · ! confirm",
                self.chosen.len(),
                if self.digits.is_empty() {
                    "max"
                } else {
                    &self.digits
                }
            )
        });
        lines.push("Arrows/Pg · Enter select · Tab index · Esc cancel".into());
        if page.is_some_and(|p| p.bulk) {
            lines.push("Digits before Enter · * listed · @ invert · ~ reverse".into())
        }
        f.render_widget(
            render_panels::ThemedTextPanel {
                title,
                lines,
                theme,
            },
            size,
        );
    }
}

pub(super) fn intercept(event: &Event, app: &mut TuiApp, width: u16, height: u16) -> bool {
    if let Some(mut browser) = app.directory.take() {
        let response = match event {
            Event::Mouse(_) if browser.editing.is_some() => Response::Continue,
            Event::Mouse(m)
                if matches!(
                    m.kind,
                    MouseEventKind::ScrollDown | MouseEventKind::ScrollUp
                ) =>
            {
                browser.key(
                    if m.kind == MouseEventKind::ScrollDown {
                        KeyCode::Down
                    } else {
                        KeyCode::Up
                    },
                    height,
                )
            }
            Event::Mouse(m) if m.kind == MouseEventKind::Down(event::MouseButton::Left) => {
                let rows = browser.matches();
                let count = height.saturating_sub(9).max(1) as usize;
                let first = browser.first_row(width);
                let index = usize::from(m.row).checked_sub(first);
                if let Some(offset) = index.filter(|&i| i < count) {
                    let cursor = browser.cursor / count * count + offset;
                    if cursor < rows.len() && !browser.letter {
                        browser.cursor = cursor;
                        browser.toggle(rows[cursor]);
                    }
                }
                Response::Continue
            }
            Event::Key(k)
                if k.kind == KeyEventKind::Press
                    || k.kind == KeyEventKind::Repeat
                        && matches!(k.code, KeyCode::Up | KeyCode::Down | KeyCode::Backspace) =>
            {
                browser.key(k.code, height)
            }
            _ => Response::Continue,
        };
        match response {
            Response::Continue => app.directory = Some(browser),
            Response::Close | Response::Confirm | Response::Edit(_) => {
                if let Response::Edit(spec) = response {
                    if let Some(c) = app.client.controls() {
                        app.input_notice = Some(match c.edit_journal("classic", &spec) {
                            Ok(()) => c.progress().message,
                            Err("InvalidName") => {
                                "Use 12 letters or digits, spaces or hyphens.".into()
                            }
                            Err(_) => {
                                "Invalid entry or selection. Check format and conflicts.".into()
                            }
                        });
                    }
                } else if matches!(response, Response::Confirm) {
                    app.input_notice = Some(match app.client.commit_rows(&browser.chosen) {
                        Ok(info) => format!(
                            "{}/{} complete · {} turns {}",
                            info.done, info.requested, info.turns, info.message
                        ),
                        Err(_) => "Selection expired.".into(),
                    });
                }
                app.focused_panel = UiPanel::Map;
                if let Event::Key(k) = event {
                    app.transition_gesture.blocked = Some(KeyGesture::from_event(k));
                    app.transition_gesture.blocked_until =
                        Some(app.clock.now() + TRANSITION_GESTURE_QUIET_WINDOW);
                    app.transition_gesture.consecutive_idle_polls = 0;
                }
            }
        }
        return true;
    }
    if app.run_state() == RunState::Playing
        && app.menu.is_none()
        && app.overlay == UiOverlay::None
        && app.soft_input.is_none()
    {
        if let Event::Key(k) = event {
            if k.kind == KeyEventKind::Press && matches!(k.code, KeyCode::Char('#' | ':')) {
                app.transition_gesture.playing_press = None;
                app.input_notice = None;
                app.directory = Some(Browser::new(
                    app.client.book(),
                    k.code == KeyCode::Char(':'),
                ));
                return true;
            }
        }
    }
    false
}
// 추가 키는 지도에서만 기존 키 경로로 넘긴다. 선택·편집·접두의 문자는 그대로 보존한다.
pub(super) fn shortcut(event: &mut Event, app: &mut TuiApp) -> bool {
    let Event::Key(k) = event else { return false };
    let KeyCode::Char(ch) = k.code else {
        return false;
    };
    if app.run_state() != RunState::Playing
        || app.focused_panel != UiPanel::Map
        || app.overlay != UiOverlay::None
        || app.directory.is_some()
        || app.menu.is_some()
        || app.soft_input.is_some()
        || app.motion_input.is_some()
        || app.count_input.is_some()
    {
        return false;
    }
    let Some(key) = app.client.controls().and_then(|c| c.shortcut(ch)) else {
        return false;
    };
    if k.kind != KeyEventKind::Press {
        return true;
    }
    if let Some(topic) = key.strip_prefix('#') {
        let mut browser = Browser::new(app.client.book(), false);
        browser.page = browser.book.pages.iter().position(|p| p.name == topic);
        app.transition_gesture.playing_press = None;
        app.input_notice = None;
        app.directory = Some(browser);
        return true;
    }
    k.code = KeyCode::Char(key.as_bytes()[0] as char);
    k.modifiers = event::KeyModifiers::NONE;
    false
}
