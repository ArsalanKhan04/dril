use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyModifiers};
use ratatui::prelude::*;
use std::io;
use std::time::Duration;

use crate::drill::loader;
use crate::drill::runner::{DrillResult, DrillRunner};
use crate::drill::types::Drill;
use crate::progress::store::ProgressStore;

pub enum Screen {
    Welcome {
        scroll_offset: u16,
        content: String,
    },
    ModuleMenu {
        selected: usize,
    },
    ModuleIntro {
        module_index: usize,
        scroll_offset: u16,
        content: String,
    },
    DrillMenu {
        module_index: usize,
        selected: usize,
        drills: Vec<Drill>,
    },
    RunningDrill {
        runner: Box<DrillRunner>,
    },
    DrillComplete {
        drill_title: String,
        objective: String,
        keystrokes: u32,
        optimal: Option<u32>,
        elapsed_secs: f64,
        stars: u8,
    },
}

pub struct App {
    pub screen: Screen,
    pub modules: Vec<ModuleInfo>,
    pub progress: ProgressStore,
    pub should_quit: bool,
    stashed_menu: Option<(usize, usize, Vec<Drill>)>,
}

pub struct ModuleInfo {
    pub id: String,
    pub title: String,
    pub drill_file: String,
    pub intro_file: String,
}

pub fn run(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<()> {
    let modules = vec![
        ModuleInfo {
            id: "1".into(),
            title: "Shell Foundations".into(),
            drill_file: "drills/module01_shell.toml".into(),
            intro_file: "content/module01_intro.md".into(),
        },
        ModuleInfo {
            id: "2".into(),
            title: "Vim Core Motions".into(),
            drill_file: "drills/module02_vim_motions.toml".into(),
            intro_file: "content/module02_intro.md".into(),
        },
    ];

    let progress = ProgressStore::load()?;

    // Restore last position or start at welcome screen
    let initial_screen = if let Some((mi, di)) = progress.last_position {
        if mi < modules.len() {
            let module = &modules[mi];
            if let Ok(drills) = loader::load_drills(&module.drill_file) {
                let di = di.min(drills.len().saturating_sub(1));
                Screen::DrillMenu {
                    module_index: mi,
                    selected: di,
                    drills,
                }
            } else {
                let content = loader::load_content("content/welcome.md")?;
                Screen::Welcome {
                    scroll_offset: 0,
                    content,
                }
            }
        } else {
            let content = loader::load_content("content/welcome.md")?;
            Screen::Welcome {
                scroll_offset: 0,
                content,
            }
        }
    } else {
        let content = loader::load_content("content/welcome.md")?;
        Screen::Welcome {
            scroll_offset: 0,
            content,
        }
    };

    let mut app = App {
        screen: initial_screen,
        modules,
        progress,
        should_quit: false,
        stashed_menu: None,
    };

    while !app.should_quit {
        terminal.draw(|frame| {
            crate::ui::draw(frame, &app);
        })?;

        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == crossterm::event::KeyEventKind::Press {
                    handle_input(&mut app, key)?;
                }
            }
        }
    }

    app.progress.save()?;
    Ok(())
}

fn max_scroll(content: &str) -> u16 {
    let lines = content.lines().count() as u16;
    // Leave some room; actual visible height depends on terminal but this
    // prevents scrolling way past the end. The draw function handles the rest.
    lines.saturating_sub(5)
}

fn handle_input(app: &mut App, key: crossterm::event::KeyEvent) -> Result<()> {
    // Global quit: Ctrl+Q from non-drill screens only
    // (RunningDrill handles Ctrl+Q itself to return to menu, not exit app)
    if key.code == KeyCode::Char('q') && key.modifiers == KeyModifiers::CONTROL {
        if !matches!(app.screen, Screen::RunningDrill { .. }) {
            app.should_quit = true;
            return Ok(());
        }
    }

    match &mut app.screen {
        Screen::Welcome {
            scroll_offset,
            content,
        } => match key.code {
            KeyCode::Char('j') | KeyCode::Down => {
                *scroll_offset = (*scroll_offset + 1).min(max_scroll(content));
            }
            KeyCode::Char('k') | KeyCode::Up => {
                *scroll_offset = scroll_offset.saturating_sub(1);
            }
            KeyCode::Enter | KeyCode::Char(' ') => {
                app.screen = Screen::ModuleMenu { selected: 0 };
            }
            KeyCode::Char('q') => {
                app.should_quit = true;
            }
            _ => {}
        },
        Screen::ModuleMenu { selected } => match key.code {
            KeyCode::Char('j') | KeyCode::Down => {
                *selected = (*selected + 1).min(app.modules.len() - 1);
            }
            KeyCode::Char('k') | KeyCode::Up => {
                *selected = selected.saturating_sub(1);
            }
            KeyCode::Enter => {
                let mi = *selected;
                let module = &app.modules[mi];
                let content = loader::load_content(&module.intro_file)?;
                app.screen = Screen::ModuleIntro {
                    module_index: mi,
                    scroll_offset: 0,
                    content,
                };
            }
            KeyCode::Esc => {
                let content = loader::load_content("content/welcome.md")?;
                app.screen = Screen::Welcome {
                    scroll_offset: 0,
                    content,
                };
            }
            KeyCode::Char('q') => {
                app.should_quit = true;
            }
            _ => {}
        },
        Screen::ModuleIntro {
            module_index,
            scroll_offset,
            content,
        } => match key.code {
            KeyCode::Char('j') | KeyCode::Down => {
                *scroll_offset = (*scroll_offset + 1).min(max_scroll(content));
            }
            KeyCode::Char('k') | KeyCode::Up => {
                *scroll_offset = scroll_offset.saturating_sub(1);
            }
            KeyCode::Enter | KeyCode::Char(' ') => {
                let mi = *module_index;
                let module = &app.modules[mi];
                let drills = loader::load_drills(&module.drill_file)?;
                app.screen = Screen::DrillMenu {
                    module_index: mi,
                    selected: 0,
                    drills,
                };
            }
            KeyCode::Esc => {
                let mi = *module_index;
                app.screen = Screen::ModuleMenu { selected: mi };
            }
            _ => {}
        },
        Screen::DrillMenu {
            module_index,
            selected,
            drills,
        } => match key.code {
            KeyCode::Char('j') | KeyCode::Down => {
                *selected = (*selected + 1).min(drills.len().saturating_sub(1));
            }
            KeyCode::Char('k') | KeyCode::Up => {
                *selected = selected.saturating_sub(1);
            }
            KeyCode::Enter => {
                let drill = drills[*selected].clone();
                let mi = *module_index;
                let si = *selected;
                let ds = drills.clone();
                app.progress.last_position = Some((mi, si));
                app.stashed_menu = Some((mi, si, ds));
                let runner = Box::new(DrillRunner::new(drill));
                app.screen = Screen::RunningDrill { runner };
            }
            KeyCode::Esc => {
                let mi = *module_index;
                app.screen = Screen::ModuleMenu { selected: mi };
            }
            _ => {}
        },
        Screen::RunningDrill { runner } => {
            let result = runner.handle_input(key);
            if let Some(drill_result) = result {
                match drill_result {
                    DrillResult::Quit => {
                        if let Some((mi, si, ds)) = app.stashed_menu.take() {
                            app.screen = Screen::DrillMenu {
                                module_index: mi,
                                selected: si,
                                drills: ds,
                            };
                        } else {
                            app.screen = Screen::ModuleMenu { selected: 0 };
                        }
                    }
                    DrillResult::Reset => {
                        let new_runner = Box::new(DrillRunner::new(runner.drill.clone()));
                        app.screen = Screen::RunningDrill { runner: new_runner };
                    }
                    DrillResult::Success {
                        keystrokes,
                        elapsed,
                    } => {
                        let optimal = runner.drill.objective.optimal_keystrokes;
                        let stars = calculate_stars(keystrokes, optimal);
                        app.progress.record(&runner.drill.id, stars, keystrokes);
                        app.screen = Screen::DrillComplete {
                            drill_title: runner.drill.title.clone(),
                            objective: runner.drill.objective.description.clone(),
                            keystrokes,
                            optimal,
                            elapsed_secs: elapsed.as_secs_f64(),
                            stars,
                        };
                    }
                }
            }
        }
        Screen::DrillComplete { .. } => match key.code {
            KeyCode::Enter | KeyCode::Char(' ') => {
                if let Some((mi, si, ds)) = app.stashed_menu.take() {
                    app.screen = Screen::DrillMenu {
                        module_index: mi,
                        selected: si,
                        drills: ds,
                    };
                } else {
                    app.screen = Screen::ModuleMenu { selected: 0 };
                }
            }
            _ => {}
        },
    }

    Ok(())
}

fn calculate_stars(actual: u32, optimal: Option<u32>) -> u8 {
    match optimal {
        Some(opt) => {
            let ratio = actual as f64 / opt as f64;
            if ratio <= 1.2 {
                3
            } else if ratio <= 2.0 {
                2
            } else {
                1
            }
        }
        None => {
            if actual == 1 {
                3
            } else {
                1
            }
        }
    }
}
