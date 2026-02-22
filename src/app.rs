use iced::{
    Element, Length, Task,
    widget::{container, text::Wrapping, text_editor},
};

pub struct App {
    content: text_editor::Content,
}

impl Default for App {
    fn default() -> Self {
        Self {
            content: text_editor::Content::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Edit(text_editor::Action),
}

impl App {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Edit(action) => {
                self.content.perform(action);
            }
        }

        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        container(
            text_editor(&self.content)
                .on_action(Message::Edit)
                .height(Length::Fill)
                .wrapping(Wrapping::WordOrGlyph),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }
}
