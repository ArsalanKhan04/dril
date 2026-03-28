use ratatui::prelude::*;
use ratatui::widgets::*;

use crate::app::ModuleInfo;
use crate::drill::types::Drill;
use crate::progress::store::ProgressStore;

pub fn draw_module_menu(frame: &mut Frame, modules: &[ModuleInfo], selected: usize) {
    let area = frame.area();

    let items: Vec<ListItem> = modules
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let style = if i == selected {
                Style::default().fg(Color::Black).bg(Color::Cyan).bold()
            } else {
                Style::default().fg(Color::White)
            };
            ListItem::new(format!("  Module {}: {}  ", m.id, m.title)).style(style)
        })
        .collect();

    let list = List::new(items).block(
        Block::default()
            .title(" dril — Select Module ")
            .title_alignment(Alignment::Center)
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded),
    );

    let vertical = Layout::vertical([
        Constraint::Percentage(30),
        Constraint::Min(modules.len() as u16 + 4),
        Constraint::Percentage(30),
    ])
    .split(area);

    let horizontal = Layout::horizontal([
        Constraint::Percentage(20),
        Constraint::Min(50),
        Constraint::Percentage(20),
    ])
    .split(vertical[1]);

    frame.render_widget(list, horizontal[1]);

    let footer = Paragraph::new(" j/k: navigate  Enter: select  q: quit ")
        .style(Style::default().fg(Color::DarkGray))
        .alignment(Alignment::Center);
    frame.render_widget(footer, vertical[2]);
}

pub fn draw_drill_menu(
    frame: &mut Frame,
    module: &ModuleInfo,
    drills: &[Drill],
    selected: usize,
    progress: &ProgressStore,
) {
    let area = frame.area();

    let items: Vec<ListItem> = drills
        .iter()
        .enumerate()
        .map(|(i, d)| {
            let stars = progress
                .get_stars(&d.id)
                .map(|s| match s {
                    3 => "***",
                    2 => "** ",
                    1 => "*  ",
                    _ => "   ",
                })
                .unwrap_or("   ");

            let diff = match d.difficulty {
                1 => "  ",
                2 => " +",
                _ => "++",
            };

            let style = if i == selected {
                Style::default().fg(Color::Black).bg(Color::Cyan).bold()
            } else {
                Style::default().fg(Color::White)
            };
            ListItem::new(format!(
                "  [{}] {} {} — {}  ",
                stars, diff, d.module, d.title
            ))
            .style(style)
        })
        .collect();

    let list = List::new(items).block(
        Block::default()
            .title(format!(
                " Module {}: {} — Select Drill ",
                module.id, module.title
            ))
            .title_alignment(Alignment::Center)
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded),
    );

    let vertical = Layout::vertical([
        Constraint::Percentage(10),
        Constraint::Min(drills.len() as u16 + 4),
        Constraint::Percentage(10),
    ])
    .split(area);

    let horizontal = Layout::horizontal([
        Constraint::Percentage(10),
        Constraint::Min(60),
        Constraint::Percentage(10),
    ])
    .split(vertical[1]);

    frame.render_widget(list, horizontal[1]);

    let footer = Paragraph::new(" j/k: navigate  Enter: start drill  Esc: back ")
        .style(Style::default().fg(Color::DarkGray))
        .alignment(Alignment::Center);
    frame.render_widget(footer, vertical[2]);
}
