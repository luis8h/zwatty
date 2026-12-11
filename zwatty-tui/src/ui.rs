use ratatui::{
    Frame,
    layout::{Constraint, Flex, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, List},
};

use crate::app::{App, BleDeviceWrapper};

pub fn render(app: &mut App, frame: &mut Frame) {
    let [sidebar_area, main_area] =
        Layout::vertical([Constraint::Length(5), Constraint::Min(0)]).areas(frame.area());

    let [c1, c2] = Layout::horizontal([Constraint::Length(12), Constraint::Length(14)])
        .flex(Flex::Start)
        .spacing(2)
        .areas(sidebar_area);

    frame.render_widget(checkbox_line("filter", app.filter_enabled, false), c1);

    frame.render_widget(checkbox_line("scanning", app.scan_enabled, false), c2);

    let items: Vec<&BleDeviceWrapper> = app
        .devices
        .iter()
        .filter(|d| {
            if app.filter_enabled {
                return d.is_supported;
            }
            true
        })
        .collect();

    let items_str: Vec<&str> = items.iter().map(|d| d.name.as_str()).collect();

    frame.render_stateful_widget(
        List::new(items_str)
            .highlight_style(Modifier::REVERSED)
            .highlight_symbol("> ")
            .block(Block::bordered().title("Devices")),
        main_area,
        &mut app.device_list_state,
    )
}

fn checkbox_line<'a>(label: &'a str, enabled: bool, focused: bool) -> Line<'a> {
    let (marker, marker_style) = if enabled {
        (
            "[x]",
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        )
    } else {
        ("[ ]", Style::default().fg(Color::DarkGray))
    };

    let label_style = if focused {
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::UNDERLINED)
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
