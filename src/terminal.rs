//! Shows a Gristle app in the terminal it was started from.
use crate::{Input, Memory, Theme, Ui, frame};
use ratatui::crossterm::{
    event::{
        self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind, KeyModifiers,
        MouseButton, MouseEventKind,
    },
    execute,
};
use std::{io, time::Duration};

/// Runs until the view returns true or Esc is pressed. The terminal is put back afterwards, even after a crash.
pub fn run(theme: Theme, mut view: impl FnMut(&mut Ui) -> bool) -> io::Result<()> {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = execute!(io::stdout(), DisableMouseCapture);
        hook(info);
    }));
    let mut memory = Memory::default();
    let result = ratatui::run(|terminal| {
        execute!(io::stdout(), EnableMouseCapture)?;
        let mut input = None;
        let mut settled = false;
        loop {
            let mut stop = false;
            terminal.draw(|f| {
                let cursor = frame(f.buffer_mut(), theme, &mut memory, input.take(), |ui| {
                    stop |= view(ui)
                });
                if let Some(at) = cursor {
                    f.set_cursor_position(at);
                }
            })?;
            if stop {
                return Ok(());
            }
            // A new window can change size just after it opens, before that is being watched for.
            if !settled {
                settled = true;
                event::poll(Duration::from_millis(150))?;
                continue;
            }
            input = match event::read()? {
                Event::Key(k) if k.kind != KeyEventKind::Release => match k.code {
                    KeyCode::Esc => return Ok(()),
                    KeyCode::Char('c') if k.modifiers.contains(KeyModifiers::CONTROL) => {
                        return Ok(());
                    }
                    KeyCode::Up => Some(Input::Up),
                    KeyCode::Down => Some(Input::Down),
                    KeyCode::Left => Some(Input::Left),
                    KeyCode::Right => Some(Input::Right),
                    KeyCode::Tab => Some(Input::Next),
                    KeyCode::BackTab => Some(Input::Back),
                    KeyCode::Enter => Some(Input::Enter),
                    KeyCode::Backspace => Some(Input::Erase),
                    KeyCode::Char(c) => Some(Input::Char(c)),
                    _ => None,
                },
                Event::Mouse(m) => match m.kind {
                    MouseEventKind::Down(MouseButton::Left) => Some(Input::Press(m.column, m.row)),
                    MouseEventKind::Drag(MouseButton::Left) => Some(Input::Drag(m.column, m.row)),
                    _ => None,
                },
                _ => None,
            };
        }
    });
    let _ = execute!(io::stdout(), DisableMouseCapture);
    result
}
