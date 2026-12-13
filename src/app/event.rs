use crossterm::event::{KeyEvent, KeyModifiers};

use super::{App, Focus, InputPurpose};

impl App {
    pub(super) fn handle_key_event(&mut self, key_event: KeyEvent) {
        match self.focus {
            Focus::Lists => self.handle_list_key(key_event),
            Focus::Tasks => self.handle_task_key(key_event),
            Focus::Input => self.handle_input_key(key_event),
            Focus::Help => self.handle_help_key(key_event),
            Focus::Exit => {} // TODO: confirm exit
        }
    }

    fn handle_list_key(&mut self, key_event: KeyEvent) {
        match (key_event.code, key_event.modifiers) {
            // navigation
            (crossterm::event::KeyCode::Esc, KeyModifiers::NONE) => self.list_state.select(None),
            (crossterm::event::KeyCode::Char('j'), KeyModifiers::NONE)
            | (crossterm::event::KeyCode::Down, KeyModifiers::NONE) => {
                self.list_state.select_next();
                self.task_state.select(None);
            }
            (crossterm::event::KeyCode::Char('k'), KeyModifiers::NONE)
            | (crossterm::event::KeyCode::Up, KeyModifiers::NONE) => {
                self.list_state.select_previous();
                self.task_state.select(None);
            }
            (crossterm::event::KeyCode::Char('l'), KeyModifiers::NONE)
            | (crossterm::event::KeyCode::Right, KeyModifiers::NONE)
            | (crossterm::event::KeyCode::Enter, KeyModifiers::NONE) => {
                self.focus = Focus::Tasks;
                if self.task_state.selected().is_none() {
                    self.task_state.select(Some(0));
                }
            }

            // action
            (crossterm::event::KeyCode::Char('a'), KeyModifiers::NONE)
            | (crossterm::event::KeyCode::Char('i'), KeyModifiers::NONE) => {
                self.begin_input(InputPurpose::NewList, None);
            }
            (crossterm::event::KeyCode::Char('d'), KeyModifiers::NONE)
            | (crossterm::event::KeyCode::Delete, KeyModifiers::NONE) => {
                if let Some(index) = self.list_state.selected()
                    && self.task_collection.remove_list(index)
                {
                    self.task_state.select(None);
                    if self.task_collection.lists().is_empty() {
                        self.list_state.select(None);
                    } else if index >= self.task_collection.lists().len() {
                        self.list_state
                            .select(Some(self.task_collection.lists().len() - 1));
                    }
                }
            }
            (crossterm::event::KeyCode::Char('R'), KeyModifiers::SHIFT) => {
                if let Some(index) = self.list_state.selected()
                    && let Some(list) = self.task_collection.get_list(index)
                {
                    let name = list.name().to_string();
                    self.begin_input(InputPurpose::RenameList, Some(&name));
                }
            }

            // reorder
            (crossterm::event::KeyCode::Char('K'), KeyModifiers::SHIFT)
            | (crossterm::event::KeyCode::Down, KeyModifiers::SHIFT) => {
                if let Some(list_index) = self.list_state.selected()
                    && (list_index + 1) < self.task_collection.lists().len()
                {
                    self.task_collection
                        .lists_mut()
                        .swap(list_index, list_index + 1);
                    self.list_state.select_next();
                }
            }
            (crossterm::event::KeyCode::Char('J'), KeyModifiers::SHIFT)
            | (crossterm::event::KeyCode::Up, KeyModifiers::SHIFT) => {
                if let Some(list_index) = self.list_state.selected()
                    && list_index > 0
                {
                    self.task_collection
                        .lists_mut()
                        .swap(list_index, list_index - 1);
                    self.list_state.select_previous();
                }
            }

            (crossterm::event::KeyCode::Char('q'), KeyModifiers::NONE) => self.exit(),
            (crossterm::event::KeyCode::Char('w'), KeyModifiers::NONE) => self.save(),
            _ => {}
        }
    }

    fn handle_task_key(&mut self, key_event: KeyEvent) {
        match (key_event.code, key_event.modifiers) {
            // navigation
            (crossterm::event::KeyCode::Char('h'), KeyModifiers::NONE)
            | (crossterm::event::KeyCode::Left, KeyModifiers::NONE)
            | (crossterm::event::KeyCode::Esc, KeyModifiers::NONE) => self.focus = Focus::Lists,
            (crossterm::event::KeyCode::Char('j'), KeyModifiers::NONE)
            | (crossterm::event::KeyCode::Down, KeyModifiers::NONE) => {
                self.task_state.select_next()
            }
            (crossterm::event::KeyCode::Char('k'), KeyModifiers::NONE)
            | (crossterm::event::KeyCode::Up, KeyModifiers::NONE) => {
                self.task_state.select_previous()
            }

            // action
            (crossterm::event::KeyCode::Char('a'), KeyModifiers::NONE)
            | (crossterm::event::KeyCode::Char('i'), KeyModifiers::NONE) => {
                self.begin_input(InputPurpose::NewTask, None);
            }
            (crossterm::event::KeyCode::Char('d'), KeyModifiers::NONE) => {
                let Some(task_index) = self.task_state.selected() else {
                    return;
                };
                let Some(task_list) = self
                    .list_state
                    .selected()
                    .and_then(|index| self.task_collection.get_list_mut(index))
                else {
                    return;
                };
                if task_list.remove_task(task_index) {
                    if task_list.tasks().is_empty() {
                        self.task_state.select(None);
                    } else if task_index >= task_list.tasks().len() {
                        self.task_state.select(Some(task_list.tasks().len() - 1));
                    }
                }
            }
            (crossterm::event::KeyCode::Char(' '), KeyModifiers::NONE)
            | (crossterm::event::KeyCode::Enter, KeyModifiers::NONE) => {
                if let Some((list_index, task_index)) =
                    self.list_state.selected().zip(self.task_state.selected())
                    && let Some(task) = self
                        .task_collection
                        .get_list_mut(list_index)
                        .and_then(|l| l.get_task_mut(task_index))
                {
                    task.toggle();
                }
            }

            // reorder
            (crossterm::event::KeyCode::Char('K'), KeyModifiers::SHIFT)
            | (crossterm::event::KeyCode::Down, KeyModifiers::SHIFT) => {
                let Some(task_index) = self.task_state.selected() else {
                    return;
                };
                let Some(task_list) = self
                    .list_state
                    .selected()
                    .and_then(|index| self.task_collection.get_list_mut(index))
                else {
                    return;
                };

                if (task_index + 1) < task_list.tasks().len() {
                    task_list.tasks_mut().swap(task_index, task_index + 1);
                    self.task_state.select_next()
                }
            }
            (crossterm::event::KeyCode::Char('J'), KeyModifiers::SHIFT)
            | (crossterm::event::KeyCode::Up, KeyModifiers::SHIFT) => {
                let Some(task_index) = self.task_state.selected() else {
                    return;
                };
                let Some(task_list) = self
                    .list_state
                    .selected()
                    .and_then(|index| self.task_collection.get_list_mut(index))
                else {
                    return;
                };

                if task_index > 0 {
                    task_list.tasks_mut().swap(task_index, task_index - 1);
                    self.task_state.select_previous()
                }
            }
            (crossterm::event::KeyCode::Char('A'), KeyModifiers::SHIFT) => {
                let Some((list_index, task_index)) =
                    self.list_state.selected().zip(self.task_state.selected())
                else {
                    return;
                };
                let desc = self
                    .task_collection
                    .get_list(list_index)
                    .and_then(|l| l.get_task(task_index))
                    .and_then(|t| t.description())
                    .map(String::from);
                self.begin_input(InputPurpose::EditDescription, desc.as_deref());
            }
            (crossterm::event::KeyCode::Char('R'), KeyModifiers::SHIFT) => {
                let Some((list_index, task_index)) =
                    self.list_state.selected().zip(self.task_state.selected())
                else {
                    return;
                };
                let Some(task_title) = self
                    .task_collection
                    .get_list(list_index)
                    .and_then(|l| l.get_task(task_index))
                    .map(|t| t.title().to_string())
                else {
                    return;
                };
                self.begin_input(InputPurpose::RenameTask, Some(&task_title));
            }
            _ => {}
        }
    }

    fn handle_help_key(&mut self, _key_event: KeyEvent) {
        // TODO: help key inputs
        todo!("Implement help key events");
    }

    pub(super) fn handle_input_key(&mut self, key_event: KeyEvent) {
        match (key_event.code, key_event.modifiers) {
            (crossterm::event::KeyCode::Enter, KeyModifiers::NONE) => {
                if self.input.value().is_empty() {
                    self.close_input();
                    return;
                }
                match self.input.purpose {
                    InputPurpose::NewList => {
                        self.task_collection
                            .add_list(crate::task::TaskList::new(self.input.value()));
                        // select the newly added list
                        self.list_state
                            .select(Some(self.task_collection.lists().len() - 1));
                    }
                    InputPurpose::NewTask => {
                        if let Some(task_list) = self
                            .list_state
                            .selected()
                            .and_then(|index| self.task_collection.get_list_mut(index))
                        {
                            if let Some(index) = self.task_state.selected() {
                                task_list.insert_task(
                                    index + 1,
                                    crate::task::Task::new(self.input.value(), None),
                                );
                            } else {
                                task_list
                                    .add_task(crate::task::Task::new(self.input.value(), None));
                            }
                        }
                    }
                    InputPurpose::RenameList => {
                        if let Some(task_list) = self
                            .list_state
                            .selected()
                            .and_then(|index| self.task_collection.get_list_mut(index))
                        {
                            task_list.rename(self.input.value());
                        }
                    }
                    InputPurpose::RenameTask => {
                        if let Some((list_index, task_index)) =
                            self.list_state.selected().zip(self.task_state.selected())
                        {
                            let new_title = self.input.value().to_owned();
                            if let Some(task) = self
                                .task_collection
                                .get_list_mut(list_index)
                                .and_then(|l| l.get_task_mut(task_index))
                            {
                                task.rename(&new_title);
                            }
                        }
                    }
                    InputPurpose::EditDescription => {
                        if let Some((list_index, task_index)) =
                            self.list_state.selected().zip(self.task_state.selected())
                        {
                            let new_desc = self.input.value().to_string();
                            let desc = if new_desc.is_empty() {
                                None
                            } else {
                                Some(new_desc.as_str())
                            };
                            if let Some(task) = self
                                .task_collection
                                .get_list_mut(list_index)
                                .and_then(|l| l.get_task_mut(task_index))
                            {
                                task.set_description(desc);
                            }
                        }
                    }
                }

                self.close_input();
            }
            (
                crossterm::event::KeyCode::Char(to_insert),
                KeyModifiers::NONE | KeyModifiers::SHIFT,
            ) => self.input.enter_char(to_insert),
            (crossterm::event::KeyCode::Backspace, KeyModifiers::NONE) => self.input.backspace(),
            (crossterm::event::KeyCode::Left, KeyModifiers::NONE) => self.input.move_cursor_left(),
            (crossterm::event::KeyCode::Right, KeyModifiers::NONE) => {
                self.input.move_cursor_right()
            }
            (crossterm::event::KeyCode::Char('a'), KeyModifiers::CONTROL) => self.input.cursor = 0,
            (crossterm::event::KeyCode::Char('e'), KeyModifiers::CONTROL) => {
                self.input.cursor = self.input.value.chars().count();
            }
            (crossterm::event::KeyCode::Char('w'), KeyModifiers::CONTROL) => {
                let idx = self.input.cursor;
                if idx > 0 {
                    let chars: Vec<char> = self.input.value.chars().collect();
                    let mut new_chars = chars[..idx - 1].to_vec();
                    let after = &chars[idx..];
                    let mut skip = 0;
                    for c in after.iter() {
                        if *c == ' ' {
                            skip += 1;
                        } else {
                            break;
                        }
                    }
                    let mut word_skipped = false;
                    for c in after[skip..].iter() {
                        if *c == ' ' && word_skipped {
                            break;
                        }
                        skip += 1;
                        word_skipped = true;
                    }
                    new_chars.extend_from_slice(&after[skip..]);
                    self.input.value = new_chars.into_iter().collect();
                    self.input.cursor = idx - 1 - skip;
                }
            }
            (crossterm::event::KeyCode::Char('u'), KeyModifiers::CONTROL) => {
                self.input.value.truncate(self.input.byte_index());
                self.input.cursor = 0;
            }
            (crossterm::event::KeyCode::Char('k'), KeyModifiers::CONTROL) => {
                let idx = self.input.cursor;
                let chars: Vec<char> = self.input.value.chars().collect();
                self.input.value = chars[..idx].iter().collect();
            }
            (crossterm::event::KeyCode::Esc, KeyModifiers::NONE) => self.close_input(),
            _ => {}
        }
    }

    pub(super) fn exit(&mut self) {
        self.exit = true;
    }

    pub(super) fn save(&mut self) {
        let Some(ref path) = self.save_path else {
            self.error_message = Some("Could not determine data directory".to_string());
            return;
        };
        let Some(path_str) = path.to_str() else {
            self.error_message = Some("Invalid save path".to_string());
            return;
        };
        if let Err(error) = crate::task::save_to_file(&self.task_collection, path_str) {
            self.error_message = Some(format!("Failed to save: {error}"));
        } else {
            self.saved_task_collection = self.task_collection.clone();
            self.error_message = None;
        }
    }

    fn close_input(&mut self) {
        self.screen = self.previous_screen;
        self.focus = self.previous_focus;
    }
}
