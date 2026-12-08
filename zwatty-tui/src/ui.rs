use ratatui::{
    Frame, style::Modifier, widgets::{Block, List},
};

use crate::app::App;

pub fn render(app: &mut App, frame: &mut Frame) {
    frame.render_stateful_widget(
        List::new(
            app.devices
                .iter()
                .map(|d| d.name.as_deref().unwrap_or("<unknown name>")),
        )
        .highlight_style(Modifier::REVERSED)
        .highlight_symbol("> ")
        .block(Block::bordered().title("Devices")),
        frame.area(),
        &mut app.device_list_state,
    )
}
