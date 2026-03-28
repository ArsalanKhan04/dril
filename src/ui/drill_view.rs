use ratatui::prelude::*;
use ratatui::widgets::*;

use crate::drill::runner::DrillRunner;

pub fn draw_keystroke_drill(frame: &mut Frame, runner: &DrillRunner) {
    let area = frame.area();
    let drill = &runner.drill;

    let chunks = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(5),
        Constraint::Length(3),
    ])
    .split(area);

    // Title bar
    let title = Paragraph::new(format!(" {} — {} ", drill.module, drill.title))
        .block(Block::default().borders(Borders::BOTTOM))
        .style(Style::default().fg(Color::Cyan).bold());
    frame.render_widget(title, chunks[0]);

    // Center area
    let center = Layout::vertical([
        Constraint::Percentage(30),
        Constraint::Length(3),
        Constraint::Length(2),
        Constraint::Length(3),
        Constraint::Percentage(30),
    ])
    .split(chunks[1]);

    let objective = Paragraph::new(drill.objective.description.as_str())
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::White).bold());
    frame.render_widget(objective, center[1]);

    if runner.last_wrong {
        let wrong = Paragraph::new("x Try again")
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::Red).bold());
        frame.render_widget(wrong, center[2]);
    }

    // Hints
    if runner.hint_level > 0 {
        let mut hint_lines = Vec::new();
        for i in 1..=runner.hint_level {
            if let Some(hint) = drill.hints.get(&i.to_string()) {
                hint_lines.push(Line::from(Span::styled(
                    format!("Hint {}: {}", i, hint),
                    Style::default().fg(Color::Yellow),
                )));
            }
        }
        let hints = Paragraph::new(hint_lines).alignment(Alignment::Center);
        frame.render_widget(hints, center[3]);
    }

    // Status bar
    let status = Paragraph::new(" [?] Hint  [Ctrl+G] Reset  [Ctrl+Q] Quit ")
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::DarkGray));
    frame.render_widget(status, chunks[2]);
}

pub fn draw_motion_drill(frame: &mut Frame, runner: &DrillRunner) {
    let area = frame.area();
    let drill = &runner.drill;
    let state = runner.sim_state.as_ref().unwrap();

    let chunks = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(5),
        Constraint::Length(3),
    ])
    .split(area);

    // Title bar with objective
    let title = Paragraph::new(format!(
        " {} — {} | {} ",
        drill.module, drill.title, drill.objective.description
    ))
    .block(Block::default().borders(Borders::BOTTOM))
    .style(Style::default().fg(Color::Cyan));
    frame.render_widget(title, chunks[0]);

    // Buffer area
    let target = drill.success.cursor_at.as_ref();

    let mut text_lines: Vec<Line> = Vec::new();
    for (row_idx, line) in state.lines.iter().enumerate() {
        let mut spans: Vec<Span> = Vec::new();
        for (col_idx, ch) in line.chars().enumerate() {
            let style = if row_idx == state.row && col_idx == state.col {
                Style::default().fg(Color::Black).bg(Color::White)
            } else if target.is_some_and(|t| row_idx == t[0] && col_idx == t[1]) {
                Style::default().fg(Color::Black).bg(Color::Yellow)
            } else {
                Style::default().fg(Color::White)
            };
            spans.push(Span::styled(ch.to_string(), style));
        }
        if row_idx == state.row && state.col >= line.len() {
            spans.push(Span::styled(" ", Style::default().bg(Color::White)));
        }
        text_lines.push(Line::from(spans));
    }

    let buffer_widget = Paragraph::new(text_lines).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .padding(Padding::uniform(1)),
    );
    frame.render_widget(buffer_widget, chunks[1]);

    // Hints below buffer if active
    if runner.hint_level > 0 {
        // Draw hints in the buffer area's bottom portion
    }

    // Status bar
    let optimal_text = drill
        .objective
        .optimal_keystrokes
        .map(|o| format!("Optimal: {}", o))
        .unwrap_or_default();

    let status = Paragraph::new(format!(
        " Keystrokes: {}  |  {}  |  [?] Hint  [Ctrl+G] Reset  [Ctrl+Q] Quit ",
        state.keystrokes, optimal_text
    ))
    .alignment(Alignment::Center)
    .style(Style::default().fg(Color::DarkGray));
    frame.render_widget(status, chunks[2]);
}

pub fn draw_readline_drill(frame: &mut Frame, runner: &DrillRunner) {
    let area = frame.area();
    let drill = &runner.drill;
    let state = runner.readline_state.as_ref().unwrap();
    let show_keymap = drill.setup.show_keymap.unwrap_or(false);

    let chunks = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(5),
        Constraint::Length(1),
    ])
    .split(area);

    // Title bar
    let title = Paragraph::new(format!(" {} — {} ", drill.module, drill.title))
        .block(Block::default().borders(Borders::BOTTOM))
        .style(Style::default().fg(Color::Cyan).bold());
    frame.render_widget(title, chunks[0]);

    // Main content area — optionally split for keymap panel
    let content_area = if show_keymap {
        Layout::horizontal([Constraint::Min(30), Constraint::Length(24)])
            .split(chunks[1])
    } else {
        Layout::horizontal([Constraint::Min(30)]).split(chunks[1])
    };

    // Left side: objective + simulated terminal
    let left = Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(1),
        Constraint::Length(3),
        Constraint::Length(1),
        Constraint::Min(1),
    ])
    .split(content_area[0]);

    // Objective
    let objective = Paragraph::new(drill.objective.description.as_str())
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::White).bold());
    frame.render_widget(objective, left[0]);

    // Simulated terminal line
    let prompt = drill.setup.prompt.as_deref().unwrap_or("$ ");
    let mut spans: Vec<Span> = vec![Span::styled(
        prompt.to_string(),
        Style::default().fg(Color::Green).bold(),
    )];

    for (i, &ch) in state.buffer.iter().enumerate() {
        let style = if i == state.cursor {
            Style::default().fg(Color::Black).bg(Color::White)
        } else {
            Style::default().fg(Color::White)
        };
        spans.push(Span::styled(ch.to_string(), style));
    }
    // Show cursor at end of buffer
    if state.cursor >= state.buffer.len() {
        spans.push(Span::styled(
            " ",
            Style::default().fg(Color::Black).bg(Color::White),
        ));
    }

    let terminal_line = Paragraph::new(Line::from(spans)).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .style(Style::default()),
    );
    frame.render_widget(terminal_line, left[2]);

    // Hints
    if runner.hint_level > 0 {
        let mut hint_lines = Vec::new();
        for i in 1..=runner.hint_level {
            if let Some(hint) = drill.hints.get(&i.to_string()) {
                hint_lines.push(Line::from(Span::styled(
                    format!("  Hint {}: {}", i, hint),
                    Style::default().fg(Color::Yellow),
                )));
            }
        }
        let hints = Paragraph::new(hint_lines);
        frame.render_widget(hints, left[4]);
    }

    // Keymap panel (right side)
    if show_keymap && content_area.len() > 1 {
        let keymap_lines = vec![
            Line::from(""),
            keymap_line("Ctrl+A", "go to start"),
            keymap_line("Ctrl+E", "go to end"),
            Line::from(""),
            keymap_line("Alt+B ", "word back"),
            keymap_line("Alt+F ", "word forward"),
            Line::from(""),
            keymap_line("Ctrl+K", "kill to end"),
            keymap_line("Ctrl+U", "kill to start"),
            keymap_line("Ctrl+W", "kill word back"),
            keymap_line("Alt+D ", "kill word fwd"),
            Line::from(""),
            keymap_line("Ctrl+Y", "yank (paste)"),
            keymap_line("Ctrl+D", "delete char"),
            keymap_line("Ctrl+T", "transpose"),
        ];
        let keymap = Paragraph::new(keymap_lines).block(
            Block::default()
                .title(" Shortcuts ")
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded),
        );
        frame.render_widget(keymap, content_area[1]);
    }

    // Status bar
    let optimal_text = drill
        .objective
        .optimal_keystrokes
        .map(|o| format!("Optimal: {}", o))
        .unwrap_or_default();

    let status = Paragraph::new(format!(
        " Keystrokes: {}  |  {}  |  [Esc] Hint  [Ctrl+G] Reset  [Ctrl+Q] Quit ",
        state.keystrokes, optimal_text
    ))
    .alignment(Alignment::Center)
    .style(Style::default().fg(Color::DarkGray));
    frame.render_widget(status, chunks[2]);
}

fn keymap_line<'a>(shortcut: &'a str, desc: &'a str) -> Line<'a> {
    Line::from(vec![
        Span::raw(" "),
        Span::styled(shortcut, Style::default().fg(Color::Cyan).bold()),
        Span::raw("  "),
        Span::styled(desc, Style::default().fg(Color::DarkGray)),
    ])
}

pub fn draw_drill_complete(
    frame: &mut Frame,
    drill_title: &str,
    objective: &str,
    keystrokes: u32,
    optimal: Option<u32>,
    elapsed_secs: f64,
    stars: u8,
) {
    let area = frame.area();

    let star_display = match stars {
        3 => "*** PERFECT! ***",
        2 => "** Great! **",
        1 => "* Complete *",
        _ => "Complete",
    };

    let star_color = match stars {
        3 => Color::Yellow,
        2 => Color::Green,
        _ => Color::White,
    };

    let center = Layout::vertical([
        Constraint::Percentage(25),
        Constraint::Length(11),
        Constraint::Percentage(25),
    ])
    .split(area);

    let horizontal = Layout::horizontal([
        Constraint::Percentage(15),
        Constraint::Min(45),
        Constraint::Percentage(15),
    ])
    .split(center[1]);

    let mut lines = vec![
        Line::from(Span::styled(
            star_display,
            Style::default().fg(star_color).bold(),
        )),
        Line::from(""),
        Line::from(Span::styled(
            objective,
            Style::default().fg(Color::Cyan),
        )),
        Line::from(""),
        Line::from(format!("Keystrokes: {}", keystrokes)),
    ];

    if let Some(opt) = optimal {
        lines.push(Line::from(format!("Optimal:    {}", opt)));
    }

    lines.push(Line::from(format!("Time:       {:.1}s", elapsed_secs)));
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "Press Enter to continue",
        Style::default().fg(Color::DarkGray),
    )));

    let result = Paragraph::new(lines).alignment(Alignment::Center).block(
        Block::default()
            .title(format!(" {} ", drill_title))
            .title_alignment(Alignment::Center)
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded),
    );

    frame.render_widget(result, horizontal[1]);
}
