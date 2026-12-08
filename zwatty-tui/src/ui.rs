use ratatui::{
    Frame, layout::{Constraint, Layout}, style::{Color, Modifier, Style}, text::{Line, Span}, widgets::{Block, List},
};

use crate::app::App;

pub fn render(app: &mut App, frame: &mut Frame) {
    let [sidebar_area, main_area] = Layout::vertical([
        Constraint::Length(5),
        Constraint::Min(0),
    ])
    .areas(frame.area());

    frame.render_widget(checkbox_line("filter", app.filter_supported, false), sidebar_area);

    frame.render_stateful_widget(
        List::new(
            app.devices
                .iter()
                .filter(|d| {
                    if app.filter_supported {
                        return d.is_supported;
                    }
                    true
                })
                .map(|d| d.name.as_deref().unwrap_or("<unknown>")),
        )
        .highlight_style(Modifier::REVERSED)
        .highlight_symbol("> ")
        .block(Block::bordered().title("Devices")),
        main_area,
        &mut app.device_list_state,
    )
}

fn checkbox_line<'a>(label: &'a str, enabled: bool, focused: bool) -> Line<'a> {
    let (marker, marker_style) = if enabled {
        ("[x]", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD))
    } else {
        ("[ ]", Style::default().fg(Color::DarkGray))
    };

    let label_style = if focused {
        Style::default().fg(Color::Yellow).add_modifier(Modifier::UNDERLINED)
    } else if enabled {
        Style::default().fg(Color::White)
    } else {
        Style::default().fg(Color::Gray)
    };

    Line::from(vec![
        Span::styled(marker, marker_style),
        Span::raw(" "),
        Span::styled(label, label_style),
    ])
}
