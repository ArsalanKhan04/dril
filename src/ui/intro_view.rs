use ratatui::prelude::*;
use ratatui::widgets::*;

use crate::app::ModuleInfo;

/// Minimal markdown-to-ratatui renderer.
/// Handles: # headings, ## subheadings, `backtick` inline code,
/// - bullet lists, and blank lines.
fn render_markdown(raw: &str) -> Vec<Line<'static>> {
    let mut lines = Vec::new();

    for line in raw.lines() {
        if let Some(heading) = line.strip_prefix("# ") {
            lines.push(Line::from(""));
            lines.push(Line::from(Span::styled(
                heading.to_string(),
                Style::default().fg(Color::Cyan).bold(),
            )));
            lines.push(Line::from(""));
        } else if let Some(heading) = line.strip_prefix("## ") {
            lines.push(Line::from(""));
            lines.push(Line::from(Span::styled(
                heading.to_string(),
                Style::default().fg(Color::White).bold(),
            )));
            lines.push(Line::from(""));
        } else if let Some(bullet) = line.strip_prefix("  - ") {
            lines.push(Line::from(render_inline_code(&format!("  * {}", bullet))));
        } else if let Some(bullet) = line.strip_prefix("- ") {
            lines.push(Line::from(render_inline_code(&format!("  * {}", bullet))));
        } else if line.trim().is_empty() {
            lines.push(Line::from(""));
        } else {
            lines.push(Line::from(render_inline_code(line)));
        }
    }

    lines
}

/// Parse inline `backtick` code spans and style them differently.
fn render_inline_code(text: &str) -> Vec<Span<'static>> {
    let mut spans = Vec::new();
    let mut rest = text;

    while let Some(start) = rest.find('`') {
        // Text before the backtick
        if start > 0 {
            spans.push(Span::raw(rest[..start].to_string()));
        }
        rest = &rest[start + 1..];

        // Find closing backtick
        if let Some(end) = rest.find('`') {
            spans.push(Span::styled(
                rest[..end].to_string(),
                Style::default().fg(Color::Yellow).bold(),
            ));
            rest = &rest[end + 1..];
        } else {
            // No closing backtick, just render the rest
            spans.push(Span::raw(format!("`{}", rest)));
            return spans;
        }
    }

    // Remaining text after last backtick pair
    if !rest.is_empty() {
        spans.push(Span::raw(rest.to_string()));
    }

    if spans.is_empty() {
        spans.push(Span::raw(text.to_string()));
    }

    spans
}

pub fn draw_welcome(frame: &mut Frame, content: &str, scroll_offset: u16) {
    let area = frame.area();

    let chunks = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(1),
        Constraint::Length(1),
    ])
    .split(area);

    // Title bar
    let title = Paragraph::new(" dril ")
        .block(Block::default().borders(Borders::BOTTOM))
        .style(Style::default().fg(Color::Cyan).bold())
        .alignment(Alignment::Center);
    frame.render_widget(title, chunks[0]);

    // Content area with padding
    let content_area = Layout::horizontal([
        Constraint::Length(2),
        Constraint::Min(1),
        Constraint::Length(2),
    ])
    .split(chunks[1]);

    let text_lines = render_markdown(content);
    let total_lines = text_lines.len() as u16;
    let visible = content_area[1].height;

    let paragraph = Paragraph::new(text_lines).scroll((scroll_offset, 0));
    frame.render_widget(paragraph, content_area[1]);

    // Footer
    let scroll_info = if total_lines > visible {
        format!(
            " j/k: scroll  Enter: continue  q: quit  [{}/{}] ",
            scroll_offset + 1,
            total_lines.saturating_sub(visible) + 1
        )
    } else {
        " Enter: continue  q: quit ".to_string()
    };
    let footer = Paragraph::new(scroll_info)
        .style(Style::default().fg(Color::DarkGray))
        .alignment(Alignment::Center);
    frame.render_widget(footer, chunks[2]);
}

pub fn draw_module_intro(
    frame: &mut Frame,
    module: &ModuleInfo,
    content: &str,
    scroll_offset: u16,
) {
    let area = frame.area();

    let chunks = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(1),
        Constraint::Length(1),
    ])
    .split(area);

    // Title bar
    let title = Paragraph::new(format!(" Module {}: {} ", module.id, module.title))
        .block(Block::default().borders(Borders::BOTTOM))
        .style(Style::default().fg(Color::Cyan).bold())
        .alignment(Alignment::Center);
    frame.render_widget(title, chunks[0]);

    // Content area with padding
    let content_area = Layout::horizontal([
        Constraint::Length(2),
        Constraint::Min(1),
        Constraint::Length(2),
    ])
    .split(chunks[1]);

    let text_lines = render_markdown(content);
    let total_lines = text_lines.len() as u16;
    let visible = content_area[1].height;

    let paragraph = Paragraph::new(text_lines).scroll((scroll_offset, 0));
    frame.render_widget(paragraph, content_area[1]);

    // Footer
    let scroll_info = if total_lines > visible {
        format!(
            " j/k: scroll  Enter: start drills  Esc: back  [{}/{}] ",
            scroll_offset + 1,
            total_lines.saturating_sub(visible) + 1
        )
    } else {
        " Enter: start drills  Esc: back ".to_string()
    };
    let footer = Paragraph::new(scroll_info)
        .style(Style::default().fg(Color::DarkGray))
        .alignment(Alignment::Center);
    frame.render_widget(footer, chunks[2]);
}
