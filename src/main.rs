use iced::{Font, Theme, application};

use crate::app::App;

mod app;

fn main() -> iced::Result {
    application(App::new, App::update, App::view)
        .title("note")
        .theme(|_: &App| Theme::Dark)
        .default_font(Font::MONOSPACE)
        .centered()
        .run()
}
