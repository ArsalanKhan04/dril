use ratatui::prelude::*;
use ratatui::widgets::*;

use crate::drill::runner::DrillRunner;
use crate::drill::types::SuccessCondition;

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
    let status = Paragraph::new(" [?] Hint  [Ctrl+Q] Quit ")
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
    let target = match &drill.success {
        SuccessCondition::CursorAt { cursor_at } => Some(cursor_at),
        _ => None,
    };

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
        " Keystrokes: {}  |  {}  |  [?] Hint  [Ctrl+Q] Quit ",
        state.keystrokes, optimal_text
    ))
    .alignment(Alignment::Center)
    .style(Style::default().fg(Color::DarkGray));
    frame.render_widget(status, chunks[2]);
}

pub fn draw_drill_complete(
    frame: &mut Frame,
    drill_id: &str,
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
        Constraint::Percentage(30),
        Constraint::Length(8),
        Constraint::Percentage(30),
    ])
    .split(area);

    let horizontal = Layout::horizontal([
        Constraint::Percentage(20),
        Constraint::Min(40),
        Constraint::Percentage(20),
    ])
    .split(center[1]);

    let mut lines = vec![
        Line::from(Span::styled(
            star_display,
            Style::default().fg(star_color).bold(),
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
            .title(format!(" Drill Complete: {} ", drill_id))
            .title_alignment(Alignment::Center)
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded),
    );

    frame.render_widget(result, horizontal[1]);
}
