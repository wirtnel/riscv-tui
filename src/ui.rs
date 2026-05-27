use ratatui::{
    layout::{Layout, Constraint, Direction},
    widgets::{Block, Borders, Paragraph, List, ListItem},
    style::{Style, Color, Modifier},
    Frame,
};
use crate::app::{App, ActivePane};

pub fn render(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(2)
        .constraints([
            Constraint::Length(3), // Header
            Constraint::Length(3), // Input
            Constraint::Length(7), // Details
            Constraint::Min(0),    // History Stack
        ])
        .split(f.area());

    // Color logic based on active pane
    let input_color = if app.active_pane == ActivePane::Input { Color::Cyan } else { Color::DarkGray };
    let history_color = if app.active_pane == ActivePane::History { Color::Cyan } else { Color::DarkGray };

    // 1. Header
    let mode = if app.is_little_endian { "LITTLE-ENDIAN" } else { "BIG-ENDIAN" };
    let header = Paragraph::new(format!(" RISC-V TUI | MODE: {} | TAB: Switch Pane | E: Swap Endian | ENTER: Push to Stack ", mode))
        .block(Block::default().borders(Borders::ALL).title(" Status "));
    f.render_widget(header, chunks[0]);

    // 2. Input View
    let input_p = Paragraph::new(app.input.as_str())
        .block(Block::default().borders(Borders::ALL).title(" Hex Input "))
        .style(Style::default().fg(input_color));
    f.render_widget(input_p, chunks[1]);

    // 3. Active Decoder Preview (Shows what is currently in the input box, or selected in history)
    let display_inst = if app.active_pane == ActivePane::Input {
        app.current_preview.as_ref()
    } else {
        app.history.get(app.history_idx)
    };

    if let Some(dec) = display_inst {
        let items = vec![
            ListItem::new(format!("Binary  : {}", dec.binary_str)).style(Style::default().fg(Color::Yellow)),
            ListItem::new(format!("Decode  : {} - {}", dec.format_type, dec.details)),
            ListItem::new(format!("Constrnt: {}", dec.combinatorial_space)).style(Style::default().fg(Color::Green)),
            ListItem::new(format!("Limits  : {}", dec.data_limits)).style(Style::default().fg(Color::LightMagenta)),
        ];
        let list = List::new(items).block(Block::default().borders(Borders::ALL).title(" Arithmetic Constraints "));
        f.render_widget(list, chunks[2]);
    } else {
        let empty_det = Block::default().borders(Borders::ALL).title(" Arithmetic Constraints ");
        f.render_widget(empty_det, chunks[2]);
    }

    // 4. History Stack
    let mut history_items = Vec::new();
    for (i, inst) in app.history.iter().enumerate() {
        let prefix = if i == app.history_idx && app.active_pane == ActivePane::History { "> " } else { "  " };
        let style = if i == app.history_idx && app.active_pane == ActivePane::History {
            Style::default().fg(Color::White).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Gray)
        };
        
        let content = format!("{}[{:#010x}] {}", prefix, inst.inst, inst.format_type);
        history_items.push(ListItem::new(content).style(style));
    }

    let history_list = List::new(history_items)
        .block(Block::default().borders(Borders::ALL).title(" Execution Stack History "))
        .style(Style::default().fg(history_color));
    f.render_widget(history_list, chunks[3]);
}
