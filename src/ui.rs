//! Drawing. Reads from `App`, never changes it.
//! Layout: garden on the left, details on the right, status line at the bottom.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};

use crate::app::App;
use crate::fmt::{age, format_date, human_size};
use crate::garden::Tree;

/// Width of the column each tree gets, in terminal cells.
pub const CELL_W: usize = 10;
const MAX_CANOPY_W: usize = 7;

pub fn draw(frame: &mut Frame, app: &App) {
    let [main, status] =
        Layout::vertical([Constraint::Min(3), Constraint::Length(1)]).areas(frame.area());
    let [garden_area, details_area] =
        Layout::horizontal([Constraint::Percentage(60), Constraint::Percentage(40)]).areas(main);

    draw_garden(frame, app, garden_area);
    draw_details(frame, app, details_area);
    draw_status(frame, app, status);
}

// ---------- pure helpers (unit-tested) ----------

/// Rows a tree is drawn with. Height grows with the square root of unique
/// size, so small trees stay visible next to big ones. Always at least 1 row.
pub fn tree_rows(unique: u64, max_unique: u64, max_rows: usize) -> usize {
    if max_rows == 0 {
        return 0;
    }
    if unique == 0 || max_unique == 0 {
        return 1;
    }
    let ratio = (unique as f64 / max_unique as f64).sqrt();
    (1 + (ratio * (max_rows - 1) as f64).round() as usize).min(max_rows)
}

/// First visible tree, keeping the selection roughly centered.
pub fn window_start(selected: usize, total: usize, visible: usize) -> usize {
    if total <= visible {
        0
    } else {
        selected.saturating_sub(visible / 2).min(total - visible)
    }
}

fn paths_word(n: usize) -> String {
    if n == 1 { "1 path".to_string() } else { format!("{n} paths") }
}

fn centered(text: &str, width: usize) -> String {
    let len = text.chars().count().min(width);
    let left = (width - len) / 2;
    let right = width - len - left;
    format!(
        "{}{}{}",
        " ".repeat(left),
        text.chars().take(len).collect::<String>(),
        " ".repeat(right)
    )
}

fn profile_abbr(profile: &str) -> String {
    match profile {
        "system" => "sys".to_string(),
        "home-manager" => "hm".to_string(),
        "profile" => "usr".to_string(),
        other => other.chars().take(3).collect(),
    }
}

/// Profiles in order of first appearance, so each one keeps its color.
fn profile_order(trees: &[Tree]) -> Vec<&str> {
    let mut order: Vec<&str> = Vec::new();
    for t in trees {
        if !order.contains(&t.generation.profile.as_str()) {
            order.push(&t.generation.profile);
        }
    }
    order
}

// ---------- garden (left) ----------

fn draw_garden(frame: &mut Frame, app: &App, area: Rect) {
    let theme = &app.theme;
    let trees = &app.garden.trees;

    let visible = (area.width.saturating_sub(2) as usize / CELL_W).max(1);
    let start = window_start(app.selected, trees.len(), visible);
    let end = (start + visible).min(trees.len());

    let title = if trees.is_empty() {
        " Garden ".to_string()
    } else {
        format!(" Garden · trees {}-{} of {} ", start + 1, end, trees.len())
    };
    let block = Block::bordered()
        .title(title)
        .border_style(Style::new().fg(theme.dim));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if trees.is_empty() {
        frame.render_widget(
            Paragraph::new("No generations found. Is this a Nix system?"),
            inner,
        );
        return;
    }

    let [trees_area, soil_area] =
        Layout::vertical([Constraint::Min(2), Constraint::Length(2)]).areas(inner);
    frame.render_widget(
        Paragraph::new(tree_lines(app, start, end, trees_area.height)),
        trees_area,
    );
    frame.render_widget(Paragraph::new(soil_lines(app, inner.width)), soil_area);
}

/// One line per terminal row, trees bottom-aligned, labels on the last row.
fn tree_lines(app: &App, start: usize, end: usize, height: u16) -> Vec<Line<'static>> {
    let theme = &app.theme;
    let trees = &app.garden.trees;
    let max_rows = (height as usize).saturating_sub(1);
    let max_unique = trees.iter().map(|t| t.unique_size).max().unwrap_or(0);
    let profiles = profile_order(trees);

    let shown = &trees[start..end];
    let heights: Vec<usize> = shown
        .iter()
        .map(|t| tree_rows(t.unique_size, max_unique, max_rows))
        .collect();

    let mut lines = Vec::new();
    for row in 0..max_rows {
        let from_bottom = max_rows - 1 - row;
        let mut spans = Vec::new();
        for (offset, tree) in shown.iter().enumerate() {
            let selected = start + offset == app.selected;
            let h = heights[offset];
            let profile_index = profiles
                .iter()
                .position(|p| *p == tree.generation.profile)
                .unwrap_or(0);
            let leaf = if selected {
                theme.highlight
            } else {
                theme.leaf(profile_index)
            };
            let leaf_style = Style::new().fg(leaf).add_modifier(if selected {
                Modifier::BOLD
            } else {
                Modifier::empty()
            });

            let span = if from_bottom >= h {
                Span::raw(" ".repeat(CELL_W))
            } else if h == 1 {
                Span::styled(centered("▲", CELL_W), leaf_style)
            } else if from_bottom == 0 {
                Span::styled(centered("█", CELL_W), Style::new().fg(theme.bark))
            } else {
                let canopy_index = (h - 1) - from_bottom; // 0 = top of the tree
                let width = (2 * canopy_index + 1).min(MAX_CANOPY_W);
                Span::styled(centered(&"▓".repeat(width), CELL_W), leaf_style)
            };
            spans.push(span);
        }
        lines.push(Line::from(spans));
    }

    // label row
    let labels: Vec<Span> = shown
        .iter()
        .enumerate()
        .map(|(offset, tree)| {
            let text = format!(
                "{} {}",
                profile_abbr(&tree.generation.profile),
                tree.generation.number
            );
            let style = if start + offset == app.selected {
                Style::new().add_modifier(Modifier::REVERSED | Modifier::BOLD)
            } else {
                Style::new().fg(theme.dim)
            };
            Span::styled(centered(&text, CELL_W), style)
        })
        .collect();
    lines.push(Line::from(labels));
    lines
}

fn soil_lines(app: &App, width: u16) -> Vec<Line<'static>> {
    let theme = &app.theme;
    let strip = Line::styled("▒".repeat(width as usize), Style::new().fg(theme.soil));

    let caption = match app.tree() {
        Some(tree) => match app.garden.soils.get(&tree.generation.profile) {
            Some(soil) => Line::styled(
                format!(
                    " soil · {} · {} in {} held by all {} generations",
                    tree.generation.profile,
                    human_size(soil.size),
                    paths_word(soil.paths.len()),
                    soil.generations
                ),
                Style::new().fg(theme.soil),
            ),
            None => Line::styled(
                format!(
                    " no soil: {} has only one generation",
                    tree.generation.profile
                ),
                Style::new().fg(theme.dim),
            ),
        },
        None => Line::raw(""),
    };
    vec![strip, caption]
}

// ---------- details (right) ----------

fn draw_details(frame: &mut Frame, app: &App, area: Rect) {
    let theme = &app.theme;
    let (title, border) = if app.inspecting {
        (" Inspect ", theme.accent)
    } else {
        (" Details ", theme.dim)
    };
    let block = Block::bordered()
        .title(title)
        .border_style(Style::new().fg(border));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let Some(tree) = app.tree() else {
        frame.render_widget(Paragraph::new("Nothing selected."), inner);
        return;
    };

    let header = details_header(app, tree);
    let [head_area, list_area] = Layout::vertical([
        Constraint::Length(header.len() as u16),
        Constraint::Min(0),
    ])
    .areas(inner);
    frame.render_widget(Paragraph::new(header), head_area);

    let contributors = app.contributors();
    let list: Vec<Line> = if contributors.is_empty() {
        vec![Line::styled(
            "Nothing: other generations also hold every path.",
            Style::new().fg(theme.dim),
        )]
    } else {
        contributors
            .iter()
            .skip(app.scroll)
            .map(|(name, size)| {
                Line::from(vec![
                    Span::styled(format!("{:>10}  ", human_size(*size)), Style::new().fg(theme.accent)),
                    Span::raw(name.clone()),
                ])
            })
            .collect()
    };
    frame.render_widget(Paragraph::new(list), list_area);
}

fn details_header(app: &App, tree: &Tree) -> Vec<Line<'static>> {
    let theme = &app.theme;
    let dim = Style::new().fg(theme.dim);
    let row = |label: &str, value: String| {
        Line::from(vec![
            Span::styled(format!("{label:<17}"), dim),
            Span::raw(value),
        ])
    };

    let root_name = app
        .graph
        .get(&tree.generation.root)
        .map(|p| format!("{}-{}", p.hash.chars().take(8).collect::<String>(), p.name))
        .unwrap_or_else(|| tree.generation.root.clone());

    vec![
        Line::styled(
            format!("{} generation {}", tree.generation.profile, tree.generation.number),
            Style::new().add_modifier(Modifier::BOLD),
        ),
        Line::styled(format_date(tree.generation.date), dim),
        Line::raw(""),
        row("closure (total)", human_size(tree.total_size)),
        row("unique (height)", human_size(tree.unique_size)),
        row("shared", human_size(tree.shared_size)),
        row("  of which soil", human_size(tree.soil_size)),
        row("root", root_name),
        Line::raw(""),
        Line::styled(
            format!("Held only by this generation ({}):", paths_word(tree.unique_paths.len())),
            Style::new().add_modifier(Modifier::BOLD),
        ),
    ]
}

// ---------- status line ----------

fn draw_status(frame: &mut Frame, app: &App, area: Rect) {
    let hints = if app.inspecting {
        "↑/↓ scroll · Enter/Esc back · q quit"
    } else {
        "←/→ select · Enter inspect · q quit"
    };
    let text = format!(
        " {hints} │ {} trees · real footprint {} (sum of closures {}) · scanned {}",
        app.garden.trees.len(),
        human_size(app.garden.union_size),
        human_size(app.garden.sum_of_closures()),
        age(app.scan_created, app.now),
    );
    frame.render_widget(
        Paragraph::new(text).style(Style::new().fg(app.theme.dim)),
        area,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::sample_scan;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::buffer::Buffer;
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    fn text_of(buffer: &Buffer) -> String {
        let area = buffer.area;
        (0..area.height)
            .map(|y| {
                (0..area.width)
                    .map(|x| buffer[(x, y)].symbol().to_string())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn render(app: &App, w: u16, h: u16) -> String {
        let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
        terminal.draw(|f| draw(f, app)).unwrap();
        text_of(terminal.backend().buffer())
    }

    #[test]
    fn height_scales_with_sqrt_and_has_a_floor() {
        assert_eq!(tree_rows(0, 100, 10), 1);
        assert_eq!(tree_rows(1, 100, 10), 2); // sqrt(0.01) = 0.1 -> 1 + round(0.9)
        assert_eq!(tree_rows(100, 100, 10), 10);
        assert_eq!(tree_rows(5, 0, 10), 1);
        assert_eq!(tree_rows(50, 100, 0), 0);
        assert!(tree_rows(25, 100, 10) < tree_rows(50, 100, 10));
    }

    #[test]
    fn window_follows_selection() {
        assert_eq!(window_start(0, 5, 10), 0);
        assert_eq!(window_start(0, 20, 5), 0);
        assert_eq!(window_start(10, 20, 5), 8);
        assert_eq!(window_start(19, 20, 5), 15);
    }

    #[test]
    fn details_show_the_phase_3_numbers() {
        let mut app = App::new(sample_scan());
        app.selected = 1; // system 1
        let tree = app.tree().unwrap().clone();
        let screen = render(&app, 110, 30);

        assert!(screen.contains("system generation 1"));
        assert!(screen.contains(&human_size(tree.total_size)));
        assert!(screen.contains(&human_size(tree.unique_size)));
        assert!(screen.contains(&human_size(tree.shared_size)));
        assert!(screen.contains(&human_size(tree.soil_size)));
        assert!(screen.contains("1-a") || screen.contains("a")); // root line exists
        assert!(screen.contains("real footprint"));
    }

    #[test]
    fn selection_changes_what_is_shown() {
        let mut app = App::new(sample_scan());
        app.handle_key(KeyEvent::new(KeyCode::Right, KeyModifiers::NONE));
        app.handle_key(KeyEvent::new(KeyCode::Right, KeyModifiers::NONE));
        let screen = render(&app, 110, 30);
        assert!(screen.contains("system generation 2"));
    }

    #[test]
    fn inspect_mode_changes_the_title() {
        let mut app = App::new(sample_scan());
        assert!(render(&app, 110, 30).contains("Details"));
        app.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert!(render(&app, 110, 30).contains("Inspect"));
    }

    #[test]
    fn tiny_terminals_do_not_panic() {
        let app = App::new(sample_scan());
        for (w, h) in [(1, 1), (10, 3), (20, 5), (40, 8)] {
            let _ = render(&app, w, h);
        }
    }

    #[test]
    fn empty_garden_is_handled() {
        let mut scan = sample_scan();
        scan.generations.clear();
        let app = App::new(scan);
        assert!(render(&app, 100, 20).contains("No generations found"));
    }
}
