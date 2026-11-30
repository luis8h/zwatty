use ratatui::{
    Frame,
    widgets::{Block, List},
};

use crate::app::App;

pub fn render(app: &mut App, frame: &mut Frame) {
    frame.render_widget(
        List::new(app.devices.iter().map(|d| d.name.as_str()))
            .block(Block::bordered().title("Devices")),
        frame.area(),
    )
}
