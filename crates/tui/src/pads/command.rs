use super::*;

/// A target pad shown in place of an empty panel cell.
#[derive(Default)]
pub struct PadCell {
    pub name: String,
    pub corner: Option<PadCorner>,
}

pub struct PadRows {
    pub cells: [PadCell; 16],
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
    let Some(rows) = panel.pad_rows.as_ref() else {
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

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    fn panel() -> CommandPanel {
        CommandPanel {
            labels: std::array::from_fn(|_| None),
            page: 1,
            page_count: 3,
            view: "PADS",
            target: true,
            flash: None,
            dim: [false; 16],
            warn: [false; 16],
            current: [false; 16],
            states: std::array::from_fn(|_| None),
            knob_page: None,
            pad_rows: Some(PadRows {
                cells: std::array::from_fn(|index| PadCell {
                    name: format!("pad{}", device_number(index + 1)),
                    corner: Some(PadCorner::Available),
                }),
            }),
        }
    }

    /// Scenario "Target view shows pads without a menu cell" (command-panel).
    #[test]
    fn target_rows_keep_pad_numbers_names_and_marks() {
        for (width, height) in [(80, 26), (120, 40)] {
            let mut panel = panel();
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
