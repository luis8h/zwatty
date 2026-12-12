use ratatui::{
    Frame, layout::{Constraint, Flex, Layout}, style::{Color, Modifier, Style}, text::{Line, Span}, widgets::{Block, List, ListItem},
};

use crate::{app::App, toasts::render_toast_stack};

pub fn render(app: &mut App, frame: &mut Frame) {
    let [sidebar_area, main_area] =
        Layout::vertical([Constraint::Length(5), Constraint::Min(0)]).areas(frame.area());

    let [c1, c2] = Layout::horizontal([Constraint::Length(12), Constraint::Length(14)])
        .flex(Flex::Start)
        .spacing(2)
        .areas(sidebar_area);

    frame.render_widget(checkbox_line("filter", app.filter_enabled, false), c1);

    frame.render_widget(checkbox_line("scanning", app.scan_enabled, false), c2);

    let list_items: Vec<ListItem> = app
        .devices
        .iter()
        .filter(|d| !app.filter_enabled || d.is_supported)
        .map(|d| {
            let color = if d.is_connected {
                Color::Cyan
            } else {
                Color::White
            };

            ListItem::new(Line::from(Span::styled(
                d.name.as_str(),
                Style::default().fg(color),
            )))
        })
        .collect();

    frame.render_stateful_widget(
        List::new(list_items)
            .highlight_style(Modifier::REVERSED)
            .highlight_symbol("> ")
            .block(Block::bordered().title("Devices")),
        main_area,
        &mut app.device_list_state,
    );

    render_toast_stack(frame, &mut app.toasts);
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
