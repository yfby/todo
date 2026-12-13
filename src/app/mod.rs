pub(crate) mod event;
pub(crate) mod input;
pub(crate) mod ui;

use color_eyre::Result;
use crossterm::event::{Event, KeyEventKind};
use ratatui::{DefaultTerminal, layout::Position, widgets::ListState};
use std::io;
use std::path::PathBuf;

use crate::task;
use input::{InputPurpose, TextInput};

pub struct App {
    pub(crate) exit: bool,
    pub(crate) screen: Screen,
    pub(crate) focus: Focus,
    pub(crate) previous_screen: Screen,
    pub(crate) previous_focus: Focus,
    pub(crate) save_path: Option<PathBuf>,
    pub(crate) saved_task_collection: task::TaskListCollection,
    pub(crate) task_collection: task::TaskListCollection,
    pub(crate) list_state: ListState,
    pub(crate) task_state: ListState,
    pub(crate) input: TextInput,
    pub(crate) cursor_position: Option<Position>,
    pub(crate) error_message: Option<String>,
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Screen {
    Main,
    Help,
    #[allow(dead_code)]
    Exit,
}

#[derive(PartialEq, Clone, Copy)]
pub(crate) enum Focus {
    Lists,
    Tasks,
    Input,
    Help,
    #[allow(dead_code)]
    Exit, // TODO: confirm exit
}

impl Default for App {
    fn default() -> Self {
        let save_path = task::save_file_path();
        let load = |path: &Option<PathBuf>| -> task::TaskListCollection {
            path.as_ref()
                .and_then(|p| p.to_str())
                .map(task::load_or_default)
                .unwrap_or_default()
        };
        let loaded = load(&save_path);
        Self {
            exit: false,
            screen: Screen::Main,
            focus: Focus::Lists,
            previous_screen: Screen::Main,
            previous_focus: Focus::Lists,
            save_path,
            saved_task_collection: loaded.clone(),
            task_collection: loaded,
            list_state: ListState::default().with_selected(Some(0)),
            task_state: ListState::default().with_selected(None),
            input: TextInput {
                value: String::new(),
                cursor: 0,
                purpose: InputPurpose::NewList,
            },
            cursor_position: None,
            error_message: None,
        }
    }
}

impl App {
    pub fn run(mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        while !self.exit {
            terminal.draw(|frame| {
                frame.render_widget(&mut self, frame.area());

                if let Some(pos) = self.cursor_position {
                    frame.set_cursor_position(pos);
                }
            })?;

            self.handle_events()?;
        }
        Ok(())
    }

    fn handle_events(&mut self) -> io::Result<()> {
        match crossterm::event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_key_event(key_event)
            }
            _ => {}
        };
        Ok(())
    }
}
