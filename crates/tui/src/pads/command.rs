use super::*;

#[derive(Default)]
pub struct PadCell {
    pub name: String,
    pub marked: bool,
    pub selected: bool,
    pub corner: Option<PadCorner>,
}

pub struct PadRows {
    pub bank: usize,
    pub cells: [PadCell; 16],
    pub work_mode: bool,
    pub caption: String,
}

fn corner(corner: Option<PadCorner>) -> String {
    match corner {
        Some(PadCorner::Available) => "target".into(),
        Some(PadCorner::Replace) => "replace".into(),
        Some(PadCorner::Slice(slice)) => format!("slice {slice}"),
        Some(PadCorner::Erase) => "erase".into(),
        None => "unavailable".into(),
    }
}

pub(super) fn target(frame: &mut Frame, area: Rect, panel: &CommandPanel, index: usize) -> bool {
    let Some(rows) = panel.pad_rows.as_ref().filter(|rows| !rows.work_mode) else {
        return false;
    };
    if index >= 12 || panel.labels[index].is_some() {
        return false;
    }
    let pad = &rows.cells[index];
    let lit = panel.flash == Some(index);
    let color = match pad.corner {
        Some(PadCorner::Replace) => ORANGE,
        Some(PadCorner::Slice(_)) => MAGENTA,
        Some(_) => CYAN,
        None => DIM,
    };
    let block = Block::bordered()
        .title(device_number(index + 1).to_string())
        .border_style(Style::new().fg(color))
        .style(Style::new().bg(if lit { color } else { PANEL }));
    let inner = block.inner(area);
    frame.render_widget(Clear, area);
    frame.render_widget(block, area);
    frame.render_widget(
        Paragraph::new(vec![
            Line::from(pad.name.clone()),
            Line::from(corner(pad.corner)),
        ])
        .style(Style::new().fg(if lit { BG } else { TEXT })),
        inner,
    );
    true
}

fn action_lines(panel: &CommandPanel, index: usize, width: u16) -> Vec<Line<'static>> {
    let label = panel.labels[index].as_deref().unwrap_or("");
    let active = panel.labels[index].is_some() && !panel.dim[index];
    let lit = panel.flash == Some(index);
    let color = if !active {
        DIM
    } else if panel.warn[index] {
        ORANGE
    } else if panel.current[index] {
        WHITE
    } else {
        TEXT
    };
    let fill = if lit { color } else { PANEL };
    let label_style = Style::new()
        .fg(if lit { BG } else { color })
        .bg(fill)
        .bold();
    let state_style = Style::new()
        .fg(if lit {
            BG
        } else if active {
            METER
        } else {
            DIM
        })
        .bg(fill);
    let mut lines = vec![Line::from(Span::styled(
        format!("{}", device_number(index + 1)),
        label_style,
    ))];
    let words = label
        .split_whitespace()
        .map(|word| (word, label_style))
        .chain(
            panel.states[index]
                .as_deref()
                .into_iter()
                .flat_map(str::split_whitespace)
                .map(|word| (word, state_style)),
        );
    for (word, style) in words {
        let last = lines.last_mut().unwrap();
        if last.width() + 1 + Span::raw(word).width() > usize::from(width) {
            lines.push(Line::from(Span::styled(word.to_owned(), style)));
        } else {
            last.spans.push(Span::styled(" ", style));
            last.spans.push(Span::styled(word.to_owned(), style));
        }
    }
    lines
}

pub(super) fn work_mode(frame: &mut Frame, grid: Rect, panel: &CommandPanel) -> bool {
    let Some(rows) = panel.pad_rows.as_ref().filter(|rows| rows.work_mode) else {
        return false;
    };
    frame.render_widget(Clear, grid);
    let [pads, caption, actions] = Layout::vertical([
        Constraint::Length(4),
        Constraint::Length(1),
        Constraint::Fill(1),
    ])
    .areas(grid);
    for row in 0..4 {
        let area = Rect::new(pads.x, pads.y + row, pads.width, pads.height.min(1));
        if area.y >= pads.bottom() {
            break;
        }
        let cells = Layout::horizontal([Constraint::Ratio(1, 4); 4]).split(area);
        for (column, area) in cells.iter().enumerate() {
            let index = usize::from(row) * 4 + column;
            let pad = &rows.cells[index];
            let style = Style::new()
                .fg(if pad.marked {
                    MARK
                } else if pad.selected {
                    CYAN
                } else {
                    TEXT
                })
                .bg(if pad.marked { MARK_BG } else { PANEL });
            let name = format!(
                "{}{} {}",
                device_number(index + 1),
                if pad.marked { "●" } else { " " },
                pad.name
            );
            frame.render_widget(Line::from(name).style(style), *area);
        }
    }
    frame.render_widget(
        Line::from(format!("B{} · {}", rows.bank + 1, rows.caption)).fg(MARK),
        caption,
    );
    let action_rows = Layout::vertical([Constraint::Ratio(1, 4); 4]).split(actions);
    for (row, area) in action_rows.iter().enumerate() {
        let cells = Layout::horizontal([Constraint::Ratio(1, 4); 4]).split(*area);
        for (column, area) in cells.iter().enumerate() {
            let index = row * 4 + column;
            let lines = action_lines(panel, index, area.width);
            frame.render_widget(Paragraph::new(lines).bg(PANEL), *area);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    fn panel(work_mode: bool) -> CommandPanel {
        CommandPanel {
            labels: std::array::from_fn(|_| None),
            page: 1,
            page_count: 3,
            view: "PADS",
            target: !work_mode,
            flash: None,
            dim: [false; 16],
            warn: [false; 16],
            current: [false; 16],
            states: std::array::from_fn(|_| None),
            knob_page: None,
            pad_rows: Some(PadRows {
                bank: 0,
                cells: std::array::from_fn(|index| PadCell {
                    name: format!("pad{}", device_number(index + 1)),
                    marked: index == 0 || index == 5,
                    corner: Some(PadCorner::Available),
                    ..Default::default()
                }),
                work_mode,
                caption: "PAD BANK: pads".into(),
            }),
        }
    }

    /// Scenario "The pads stay in view during a work mode" (command-panel).
    #[test]
    fn work_mode_keeps_all_pads_labels_states_and_exit() {
        for (width, height) in [(80, 26), (120, 40)] {
            let mut panel = panel(true);
            for (index, label, state) in [
                (0, "tone", None),
                (1, "sound", None),
                (2, "envelope", None),
                (3, "filter", None),
                (4, "pad fx", None),
                (5, "source", None),
                (6, "peak -1 dB", None),
                (8, "pad grid", Some("shown")),
                (9, "wave / rhythm", Some("sound")),
                (10, "pin wave", Some("off")),
                (12, "mark off", None),
                (13, "undo", None),
                (14, "redo", None),
            ] {
                panel.labels[index] = Some(label.into());
                panel.states[index] = state.map(str::to_owned);
            }
            let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
            terminal
                .draw(|frame| command_panel_in(frame, frame.area(), &panel, None))
                .unwrap();
            let grid = command_panel_area(Rect::new(0, 0, width, height));
            let buffer = terminal.backend().buffer();
            let text: String = buffer.content().iter().map(|cell| cell.symbol()).collect();
            for number in 1..=16 {
                assert!(
                    text.contains(&format!("pad{number}")),
                    "{width}x{height}: pad {number}"
                );
            }
            assert!(text.contains("PAD BANK: pads"));
            assert!(text.contains("mark off"));
            assert_eq!(buffer[(grid.x, grid.y)].bg, MARK_BG);
            assert_eq!(buffer[(grid.x, grid.y)].fg, MARK);
            let actions = Rect::new(grid.x, grid.y + 5, grid.width, grid.height - 5);
            let rows = Layout::vertical([Constraint::Ratio(1, 4); 4]).split(actions);
            for (row, area) in rows.iter().enumerate() {
                let columns = Layout::horizontal([Constraint::Ratio(1, 4); 4]).split(*area);
                for (column, cell) in columns.iter().enumerate() {
                    let index = row * 4 + column;
                    let lines = action_lines(&panel, index, cell.width);
                    assert!(lines.len() <= usize::from(cell.height), "cell {index}");
                    assert!(
                        lines
                            .iter()
                            .all(|line| line.width() <= usize::from(cell.width))
                    );
                    let shown: String = (cell.y..cell.bottom())
                        .flat_map(|y| (cell.x..cell.right()).map(move |x| (x, y)))
                        .map(|position| buffer[position].symbol())
                        .collect();
                    for word in panel.labels[index]
                        .as_deref()
                        .unwrap_or("")
                        .split_whitespace()
                        .chain(
                            panel.states[index]
                                .as_deref()
                                .into_iter()
                                .flat_map(str::split_whitespace),
                        )
                    {
                        assert!(
                            shown.contains(word),
                            "{width}x{height}: {index}: {word}: {shown}"
                        );
                    }
                }
            }
        }
    }

    /// Scenario "Target view shows pads without a menu cell" (command-panel).
    #[test]
    fn target_rows_keep_pad_numbers_names_and_marks() {
        for (width, height) in [(80, 26), (120, 40)] {
            let mut panel = panel(false);
            panel.view = "COPY · pads 1-4: playing layer";
            panel.labels[12] = Some("cancel".into());
            panel.labels[13] = Some("undo".into());
            panel.labels[14] = Some("redo".into());
            panel.pad_rows.as_mut().unwrap().cells[0].corner = Some(PadCorner::Slice(2));
            let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
            terminal
                .draw(|frame| command_panel_in(frame, frame.area(), &panel, None))
                .unwrap();
            let buffer = terminal.backend().buffer();
            let text: String = buffer.content().iter().map(|cell| cell.symbol()).collect();
            for number in 5..=16 {
                assert!(
                    text.contains(&format!("pad{number}")),
                    "{number}: {width}x{height}"
                );
            }
            assert!(text.contains("slice 2"));
            assert!(text.contains("cancel"));
            assert!(!text.contains("menu"));
        }
    }
}
