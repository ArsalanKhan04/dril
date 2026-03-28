pub mod drill_view;
pub mod intro_view;
pub mod menu;

use ratatui::prelude::*;

use crate::app::{App, Screen};

pub fn draw(frame: &mut Frame, app: &App) {
    match &app.screen {
        Screen::Welcome {
            scroll_offset,
            content,
        } => {
            intro_view::draw_welcome(frame, content, *scroll_offset);
        }
        Screen::ModuleMenu { selected } => {
            menu::draw_module_menu(frame, &app.modules, *selected);
        }
        Screen::ModuleIntro {
            module_index,
            scroll_offset,
            content,
        } => {
            let module = &app.modules[*module_index];
            intro_view::draw_module_intro(frame, module, content, *scroll_offset);
        }
        Screen::DrillMenu {
            module_index,
            selected,
            drills,
        } => {
            let module = &app.modules[*module_index];
            menu::draw_drill_menu(frame, module, drills, *selected, &app.progress);
        }
        Screen::RunningDrill { runner } => {
            if runner.drill.drill_type == "keystroke" {
                drill_view::draw_keystroke_drill(frame, runner);
            } else if runner.drill.drill_type == "readline" {
                drill_view::draw_readline_drill(frame, runner);
            } else {
                drill_view::draw_motion_drill(frame, runner);
            }
        }
        Screen::DrillComplete {
            drill_title,
            objective,
            keystrokes,
            optimal,
            elapsed_secs,
            stars,
        } => {
            drill_view::draw_drill_complete(
                frame,
                drill_title,
                objective,
                *keystrokes,
                *optimal,
                *elapsed_secs,
                *stars,
            );
        }
    }
}
