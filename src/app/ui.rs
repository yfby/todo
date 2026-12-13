use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Constraint, Layout, Position, Rect, Size},
    style::{Color, Modifier, Style, Stylize},
    widgets::{Block, Clear, List, ListItem, Paragraph, StatefulWidget, Widget, Wrap},
};

use super::{App, Focus, InputPurpose, Screen};

impl Widget for &mut App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        match self.screen {
            Screen::Main => self.render_main(area, buf),
            Screen::Help => todo!("Implement help layout rendering"),
            Screen::Exit => {} // TODO: confirm exit
        }
    }
}

impl App {
    fn render_main(&mut self, area: Rect, buf: &mut Buffer) {
        let chunks = Layout::horizontal([Constraint::Length(20), Constraint::Fill(1)]).split(area);

        let list_panel_area = chunks[0];
        let task_panel_area = chunks[1];

        self.render_list_panel(list_panel_area, buf);
        self.render_task_panel(task_panel_area, buf);

        self.render_input(area, buf);
        self.render_error(area, buf);

        if self.task_collection != self.saved_task_collection {
            let unsaved_area = Rect {
                x: area.x + 1,
                y: area.y + area.height.saturating_sub(1),
                width: area.width,
                height: 1,
            };
            Paragraph::new(" Unsaved Changes* ")
                .style(Style::new().add_modifier(Modifier::BOLD))
                .render(unsaved_area, buf);
        }
    }

    fn render_list_panel(&mut self, area: Rect, buf: &mut Buffer) {
        let items: Vec<_> = self.task_collection.list_names();

        let mut block = Block::bordered()
            .title("Lists")
            .title_alignment(Alignment::Left);

        if self.focus == Focus::Lists {
            block = block.border_style(Style::new().light_blue());
        }

        if items.is_empty() {
            Paragraph::new("No Lists")
                .block(block)
                .centered()
                .render(area, buf);
        } else {
            let list = List::new(items).block(block).highlight_style(
                Style::default()
                    .fg(Color::LightYellow)
                    .add_modifier(Modifier::BOLD),
            );

            StatefulWidget::render(list, area, buf, &mut self.list_state);
        }
    }

    fn render_task_panel(&mut self, area: Rect, buf: &mut Buffer) {
        let title = self
            .list_state
            .selected()
            .and_then(|index| self.task_collection.get_list(index))
            .map(|list| list.name().to_string())
            .unwrap_or_else(|| "Tasks".to_string());

        let mut block = Block::bordered()
            .title(title)
            .title_alignment(Alignment::Center);

        if self.focus == Focus::Tasks {
            block = block.border_style(Style::new().light_blue());
        }

        if let Some(tasks) = self
            .list_state
            .selected()
            .and_then(|index| self.task_collection.get_list(index))
            .map(|list| list.tasks())
            .filter(|items| !items.is_empty())
        {
            let mut list_items: Vec<ListItem> = vec![];
            for item in tasks {
                if item.is_completed() {
                    list_items.push(
                        ListItem::new(
                            format!("\u{2611} {}", item.title())
                                .add_modifier(Modifier::CROSSED_OUT),
                        )
                        .gray(),
                    );
                } else {
                    list_items.push(ListItem::new(
                        format!("\u{2610} {}", item.title()).bold().white(),
                    ));
                }
            }

            let list = List::new(list_items).block(block).highlight_style(
                Style::default()
                    .fg(Color::LightYellow)
                    .add_modifier(Modifier::BOLD),
            );
            StatefulWidget::render(list, area, buf, &mut self.task_state);

            // description
            let selected_idx = self.task_state.selected().unwrap_or(0) as u16;

            if let Some((list_index, task_index)) =
                self.list_state.selected().zip(self.task_state.selected())
                && let Some(task) = self
                    .task_collection
                    .get_list(list_index)
                    .and_then(|l| l.get_task(task_index))
                && task.description().is_some()
            {
                let mut description_area = area.resize(Size::new(50, 10));
                description_area.x += 1;
                description_area.y = description_area.y + 2 + selected_idx;

                Clear.render(description_area, buf);
                let description = task.description().unwrap_or("").to_string();

                if self.focus == Focus::Input && self.input.purpose == InputPurpose::EditDescription
                {
                    self.render_input(description_area, buf);
                } else {
                    self.render_description(&description, description_area, buf);
                }
            }
        } else {
            let msg_area = area.centered(Constraint::Length(40), Constraint::Length(1));
            let msg = if self.list_state.selected().is_none() {
                "No List Selected"
            } else {
                "No Tasks Yet"
            };

            if self.list_state.selected().is_some() {
                block.render(area, buf);
            }

            Paragraph::new(msg).centered().render(msg_area, buf);
        }
    }

    fn render_description(&mut self, description: &str, area: Rect, buf: &mut Buffer) {
        let block = Block::bordered()
            .border_style(Style::new().light_green())
            .title("Description")
            .title_alignment(Alignment::Center);

        Paragraph::new(description)
            .wrap(Wrap { trim: false })
            .block(block)
            .render(area, buf);
    }

    pub(super) fn render_input(&mut self, area: Rect, buf: &mut Buffer) {
        let area = area.centered(Constraint::Length(30), Constraint::Length(3));
        if self.focus == Focus::Input {
            Clear.render(area, buf);

            let mut input_block = Block::bordered().border_style(Style::new().light_blue());

            match self.input.purpose {
                InputPurpose::NewList => {
                    input_block = input_block
                        .title("New List")
                        .title_alignment(Alignment::Center);
                }
                InputPurpose::NewTask => {
                    input_block = input_block
                        .title("New Task")
                        .title_alignment(Alignment::Center);
                }
                InputPurpose::RenameList => {
                    input_block = input_block
                        .title("Rename List")
                        .title_alignment(Alignment::Center);
                }
                InputPurpose::RenameTask => {
                    input_block = input_block
                        .title("Rename Task")
                        .title_alignment(Alignment::Center);
                }
                InputPurpose::EditDescription => {
                    input_block = input_block
                        .title("Edit Description")
                        .title_alignment(Alignment::Center);
                }
            }

            Paragraph::new(self.input.value())
                .wrap(Wrap { trim: false })
                .block(input_block)
                .render(area, buf);

            self.cursor_position = Some(Position::new(
                area.x + self.input.cursor as u16 + 1,
                area.y + 1,
            ));
        } else {
            self.cursor_position = None;
        }
    }

    fn render_error(&mut self, area: Rect, buf: &mut Buffer) {
        if let Some(ref msg) = self.error_message {
            let error_area = Rect {
                x: area.x,
                y: area.y + area.height.saturating_sub(1),
                width: area.width.min(msg.len() as u16 + 4),
                height: 1,
            };
            Paragraph::new(msg.as_str())
                .style(Style::new().fg(Color::Red).add_modifier(Modifier::BOLD))
                .render(error_area, buf);
        }
    }

    pub(super) fn begin_input(&mut self, purpose: InputPurpose, preset: Option<&str>) {
        self.previous_screen = self.screen;
        self.previous_focus = self.focus;
        self.input.reset_cursor();
        self.input.value = preset.unwrap_or_default().to_string();
        self.input.purpose = purpose;
        self.focus = Focus::Input;
    }
}
