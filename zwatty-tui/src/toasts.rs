use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

use ratatui::{
    layout::Rect,
    style::{Color, Style},
    widgets::{Block, Clear, Paragraph, Wrap},
    Frame,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastLevel {
    Info,
    Success,
    Warning,
    Error,
}

impl ToastLevel {
    fn color(self) -> Color {
        match self {
            Self::Info => Color::Cyan,
            Self::Success => Color::Green,
            Self::Warning => Color::Yellow,
            Self::Error => Color::Red,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Info => " Info ",
            Self::Success => " Success ",
            Self::Warning => " Warning ",
            Self::Error => " Error ",
        }
    }
}

#[derive(Debug)]
pub struct Toast {
    pub message: String,
    pub level: ToastLevel,
    pub expires_at: Instant,
}

impl Toast {
    pub fn new(message: impl Into<String>, level: ToastLevel, ttl: Duration) -> Self {
        Self {
            message: message.into(),
            level,
            expires_at: Instant::now() + ttl,
        }
    }

    pub fn new_err(message: impl Into<String>) -> Self {
        Self::new(message, ToastLevel::Error, Duration::from_secs(5))
    }

    pub fn new_info(message: impl Into<String>) -> Self {
        Self::new(message, ToastLevel::Info, Duration::from_secs(3))
    }

    pub fn is_expired(&self) -> bool {
        Instant::now() >= self.expires_at
    }
}

pub struct ToastStack {
    toasts: VecDeque<Toast>,
    pub max_visible: usize,
    pub max_queued: usize,
    pub gap: u16,
}

impl Default for ToastStack {
    fn default() -> Self {
        Self::new(4, 16, 1)
    }
}

impl ToastStack {
    pub fn new(max_visible: usize, max_queued: usize, gap: u16) -> Self {
        Self {
            toasts: VecDeque::new(),
            max_visible: max_visible.max(1),
            max_queued: max_queued.max(1),
            gap,
        }
    }

    pub fn push(&mut self, toast: Toast) {
        self.prune_expired();
        if self.toasts.len() >= self.max_queued {
            self.toasts.pop_front();
        }
        self.toasts.push_back(toast);
    }

    pub fn dismiss_oldest(&mut self) {
        self.prune_expired();
        self.toasts.pop_front();
    }

    pub fn dismiss_newest(&mut self) {
        self.prune_expired();
        self.toasts.pop_back();
    }

    pub fn clear_all(&mut self) {
        self.toasts.clear();
    }

    pub fn prune_expired(&mut self) {
        while let Some(front) = self.toasts.front() {
            if front.is_expired() {
                self.toasts.pop_front();
            } else {
                break;
            }
        }
        self.toasts.retain(|t| !t.is_expired());
    }
}

fn toast_box_size(toast: &Toast, area: Rect) -> (u16, u16) {
    let max_width = area.width.saturating_sub(4).clamp(12, 48);
    let content_width = (toast.message.chars().count() as u16 + 2).clamp(12, max_width);
    let box_width = content_width + 2;

    let text_lines = ((toast.message.chars().count() as u16).saturating_sub(1)
        / content_width.max(1))
        + 1;
    let box_height = (text_lines + 2).min(area.height.saturating_sub(2)).max(3);

    (box_width, box_height)
}

/// Renders active toasts stacked upward from the bottom-right corner, with
/// newer toasts appearing closest to the bottom edge.
pub fn render_toast_stack(frame: &mut Frame, stack: &mut ToastStack) {
    stack.prune_expired();

    let area = frame.area();
    if stack.toasts.is_empty() || area.width < 10 || area.height < 4 {
        return;
    }

    let mut cursor_bottom = area.bottom().saturating_sub(1);
    let top_limit = area.top().saturating_add(1);

    // Iterate newest-to-oldest so the newest toast sits at the bottom-right
    // and earlier toasts stack upward above it.
    for toast in stack.toasts.iter().rev().take(stack.max_visible) {
        let (box_width, mut box_height) = toast_box_size(toast, area);

        if cursor_bottom <= top_limit {
            break;
        }
        let available_height = cursor_bottom.saturating_sub(top_limit);
        if available_height < 3 {
            break;
        }
        box_height = box_height.min(available_height);

        let x = area.right().saturating_sub(box_width + 2);
        let y = cursor_bottom.saturating_sub(box_height);
        let toast_area = Rect::new(x, y, box_width, box_height);

        let accent = toast.level.color();
        let block = Block::bordered()
            .title(toast.level.label())
            .border_style(Style::default().fg(accent));

        let paragraph = Paragraph::new(toast.message.as_str())
            .block(block)
            .wrap(Wrap { trim: true });

        frame.render_widget(Clear, toast_area);
        frame.render_widget(paragraph, toast_area);

        cursor_bottom = y.saturating_sub(stack.gap);
    }
}
