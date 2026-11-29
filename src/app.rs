//! TUI state and key handling. No drawing happens here (see ui.rs).

use anyhow::Result;
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::cache::Scan;
use crate::garden::{self, Garden, Tree};
use crate::graph::Graph;
use crate::theme::Theme;
use crate::ui;

pub struct App {
    pub garden: Garden,
    pub graph: Graph,
    pub scan_created: u64,
    pub now: u64,
    pub selected: usize,
    /// Enter toggles this: the details panel takes focus and scrolls.
    pub inspecting: bool,
    pub scroll: usize,
    pub should_quit: bool,
    pub theme: Theme,
}

impl App {
    pub fn new(scan: Scan) -> Self {
        let graph = Graph::from_paths(scan.paths.clone());
        let garden = garden::build(&graph, &scan.generations);
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        Self {
            garden,
            graph,
            scan_created: scan.created,
            now,
            selected: 0,
            inspecting: false,
            scroll: 0,
            should_quit: false,
            theme: Theme::default(),
        }
    }

    pub fn tree(&self) -> Option<&Tree> {
        self.garden.trees.get(self.selected)
    }

    /// Paths only the selected tree holds, as (name, size), biggest first.
    pub fn contributors(&self) -> Vec<(String, u64)> {
        self.tree()
            .map(|t| {
                t.unique_paths
                    .iter()
                    .filter_map(|p| self.graph.get(p))
                    .map(|s| (s.name.clone(), s.nar_size))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
        if key.kind != KeyEventKind::Press {
            return;
        }
        // Raw mode swallows Ctrl-C, so handle it ourselves.
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.should_quit = true;
            return;
        }
        match key.code {
            KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Esc => {
                self.inspecting = false;
                self.scroll = 0;
            }
            KeyCode::Enter => {
                self.inspecting = !self.inspecting;
                self.scroll = 0;
            }
            KeyCode::Left | KeyCode::Char('h') => self.select_prev(),
            KeyCode::Right | KeyCode::Char('l') => self.select_next(),
            KeyCode::Home | KeyCode::Char('g') => self.select(0),
            KeyCode::End | KeyCode::Char('G') => self.select(usize::MAX),
            KeyCode::Up | KeyCode::Char('k') => {
                if self.inspecting {
                    self.scroll = self.scroll.saturating_sub(1);
                } else {
                    self.select_prev();
                }
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if self.inspecting {
                    let max = self.tree().map(|t| t.unique_paths.len()).unwrap_or(0);
                    self.scroll = (self.scroll + 1).min(max.saturating_sub(1));
                } else {
                    self.select_next();
                }
            }
            _ => {}
        }
    }

    fn select(&mut self, index: usize) {
        let last = self.garden.trees.len().saturating_sub(1);
        self.selected = index.min(last);
        self.scroll = 0;
    }

    fn select_prev(&mut self) {
        self.select(self.selected.saturating_sub(1));
    }

    fn select_next(&mut self) {
        self.select(self.selected.saturating_add(1));
    }
}

/// Start the terminal UI and block until the user quits.
pub fn run(scan: Scan) -> Result<()> {
    let mut app = App::new(scan);
    let mut terminal = ratatui::init();
    let result = event_loop(&mut terminal, &mut app);
    ratatui::restore(); // always put the terminal back, even after an error
    result
}

fn event_loop(terminal: &mut DefaultTerminal, app: &mut App) -> Result<()> {
    while !app.should_quit {
        terminal.draw(|frame| ui::draw(frame, app))?;
        if let Event::Key(key) = event::read()? {
            app.handle_key(key);
        }
        // Other events (like a resize) just trigger a redraw on the next loop.
    }
    Ok(())
}

#[cfg(test)]
pub(crate) fn sample_scan() -> Scan {
    use crate::model::{Generation, StorePath};

    fn sp(name: &str, size: u64, refs: &[&str]) -> StorePath {
        StorePath::new(
            &format!("/nix/store/{name}"),
            size,
            refs.iter().map(|r| format!("/nix/store/{r}")).collect(),
            None,
        )
    }
    fn generation(profile: &str, number: u32, root: &str) -> Generation {
        Generation {
            profile: profile.into(),
            number,
            date: 1_700_000_000,
            root: format!("/nix/store/{root}"),
        }
    }

    // c is shared soil; a and d are single-generation leaves; e is its own profile
    Scan {
        created: 0,
        generations: vec![
            generation("home-manager", 1, "h5-e"),
            generation("system", 1, "h1-a"),
            generation("system", 2, "h4-d"),
        ],
        paths: vec![
            sp("h1-a", 3_000_000, &["h3-c"]),
            sp("h3-c", 100_000_000, &[]),
            sp("h4-d", 1_000_000, &["h3-c"]),
            sp("h5-e", 500_000, &[]),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    #[test]
    fn arrows_move_and_clamp() {
        let mut app = App::new(sample_scan());
        assert_eq!(app.selected, 0);
        app.handle_key(press(KeyCode::Left));
        assert_eq!(app.selected, 0);
        app.handle_key(press(KeyCode::Right));
        app.handle_key(press(KeyCode::Right));
        app.handle_key(press(KeyCode::Right));
        assert_eq!(app.selected, 2);
        app.handle_key(press(KeyCode::Home));
        assert_eq!(app.selected, 0);
        app.handle_key(press(KeyCode::End));
        assert_eq!(app.selected, 2);
    }

    #[test]
    fn enter_toggles_inspect_and_esc_leaves() {
        let mut app = App::new(sample_scan());
        app.handle_key(press(KeyCode::Enter));
        assert!(app.inspecting);
        app.handle_key(press(KeyCode::Esc));
        assert!(!app.inspecting);
    }

    #[test]
    fn q_and_ctrl_c_quit() {
        let mut app = App::new(sample_scan());
        app.handle_key(press(KeyCode::Char('q')));
        assert!(app.should_quit);

        let mut app = App::new(sample_scan());
        app.handle_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));
        assert!(app.should_quit);
    }

    #[test]
    fn scroll_stays_in_range() {
        let mut app = App::new(sample_scan());
        app.handle_key(press(KeyCode::Right)); // system 1 has 1 unique path
        app.handle_key(press(KeyCode::Enter));
        for _ in 0..10 {
            app.handle_key(press(KeyCode::Down));
        }
        assert_eq!(app.scroll, 0);
    }
}
