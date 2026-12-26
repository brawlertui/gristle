//! Gristle decides what an app looks like and how it behaves.
//! It draws into a grid of characters and never knows where that grid is shown.
pub use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
};

#[cfg(feature = "terminal")]
pub mod terminal;

#[derive(Clone, Copy)]
pub struct Theme {
    pub window: Color,
    pub low: Color,
    pub raised: Color,
    pub edge: Color,
    pub text: Color,
    pub soft: Color,
    pub quiet: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub chosen: Color,
}

impl Default for Theme {
    /// A plain dark look, to be replaced with your own colours.
    fn default() -> Self {
        Self {
            window: Color::from_u32(0x14171a),
            low: Color::from_u32(0x1a1e22),
            raised: Color::from_u32(0x21262b),
            edge: Color::from_u32(0x363d44),
            text: Color::from_u32(0xe2e6ea),
            soft: Color::from_u32(0xc6ccd2),
            quiet: Color::from_u32(0x9aa4ae),
            accent: Color::from_u32(0x5fb3d9),
            on_accent: Color::from_u32(0x07202c),
            chosen: Color::from_u32(0x1d313c),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Input {
    Up,
    Down,
    Left,
    Right,
    Next,
    Back,
    Enter,
    Erase,
    Char(char),
    /// The main mouse button went down on this cell.
    Press(u16, u16),
    /// The mouse moved with the main button held.
    Drag(u16, u16),
}

/// What must be remembered between drawings: which part has the keyboard.
#[derive(Default)]
pub struct Memory {
    focus: usize,
    parts: usize,
    held: Option<usize>,
}

pub struct Ui<'a> {
    pub buf: &'a mut Buffer,
    pub theme: Theme,
    memory: &'a mut Memory,
    input: Option<Input>,
    next: usize,
    pub cursor: Option<(u16, u16)>,
}

struct Part {
    live: bool,
    input: Option<Input>,
}

/// Handle one input, then draw what is true afterwards.
pub fn frame(
    buf: &mut Buffer,
    theme: Theme,
    memory: &mut Memory,
    input: Option<Input>,
    mut view: impl FnMut(&mut Ui),
) -> Option<(u16, u16)> {
    if input.is_some() {
        let mut ui = Ui {
            buf,
            theme,
            memory,
            input,
            next: 0,
            cursor: None,
        };
        view(&mut ui);
        let (parts, left) = (ui.next, ui.input);
        memory.parts = parts;
        if let (Some(step), true) = (left, parts > 0) {
            match step {
                Input::Next | Input::Down | Input::Right => {
                    memory.focus = (memory.focus + 1) % parts
                }
                Input::Back | Input::Up | Input::Left => {
                    memory.focus = (memory.focus + parts - 1) % parts
                }
                _ => {}
            }
        }
        if !matches!(input, Some(Input::Press(..) | Input::Drag(..))) {
            memory.held = None;
        }
    }
    buf.reset();
    let mut ui = Ui {
        buf,
        theme,
        memory,
        input: None,
        next: 0,
        cursor: None,
    };
    let whole = ui.buf.area;
    ui.fill(whole, theme.window);
    view(&mut ui);
    ui.cursor
}

fn inside(r: Rect, x: u16, y: u16) -> bool {
    x >= r.x && x < r.right() && y >= r.y && y < r.bottom()
}

pub fn line(r: Rect, y: u16) -> Rect {
    Rect {
        y: r.y + y,
        height: 1,
        ..r
    }
    .intersection(r)
}

impl Ui<'_> {
    pub fn area(&self) -> Rect {
        self.buf.area
    }

    /// Claim the next place in the Tab order, and take the input if it is meant for this part.
    fn part(&mut self, r: Rect) -> Part {
        let id = self.next;
        self.next += 1;
        let input = match self.input {
            Some(Input::Press(x, y)) if inside(r, x, y) => {
                self.memory.focus = id;
                self.memory.held = Some(id);
                self.input.take()
            }
            Some(Input::Drag(..)) if self.memory.held == Some(id) => self.input.take(),
            Some(Input::Press(..) | Input::Drag(..)) => None,
            other if self.memory.focus == id => other,
            _ => None,
        };
        Part {
            live: self.memory.focus == id,
            input,
        }
    }

    pub fn fill(&mut self, r: Rect, colour: Color) {
        self.buf
            .set_style(r.intersection(self.buf.area), Style::new().bg(colour));
    }

    pub fn text(&mut self, r: Rect, words: &str, colour: Color) {
        let r = r.intersection(self.buf.area);
        if !r.is_empty() {
            self.buf
                .set_stringn(r.x, r.y, words, r.width.into(), Style::new().fg(colour));
        }
    }

    pub fn title(&mut self, r: Rect, words: &str) {
        self.text(r, words, self.theme.text);
        self.buf
            .set_style(r.intersection(self.buf.area), Modifier::BOLD);
    }

    pub fn text_right(&mut self, r: Rect, words: &str, colour: Color) {
        let wide = (ratatui::text::Span::raw(words).width() as u16).min(r.width);
        self.text(
            Rect {
                x: r.right() - wide,
                width: wide,
                ..r
            },
            words,
            colour,
        );
    }

    pub fn frame(&mut self, r: Rect, colour: Color) {
        let r = r.intersection(self.buf.area);
        if r.width < 2 || r.height < 2 {
            return;
        }
        let across = "─".repeat(usize::from(r.width) - 2);
        self.text(line(r, 0), &format!("┌{across}┐"), colour);
        self.text(line(r, r.height - 1), &format!("└{across}┘"), colour);
        for y in 1..r.height - 1 {
            self.text(line(r, y), "│", colour);
            self.text_right(line(r, y), "│", colour);
        }
    }

    /// A list where one row is chosen. True when the choice changes.
    pub fn list(&mut self, r: Rect, rows: &[(&str, &str)], chosen: &mut usize) -> bool {
        let part = self.part(r);
        let before = *chosen;
        match part.input {
            Some(Input::Down) if *chosen + 1 < rows.len() => {
                *chosen += 1;
                self.input = None;
            }
            Some(Input::Up) if *chosen > 0 => {
                *chosen -= 1;
                self.input = None;
            }
            Some(Input::Press(_, y)) => *chosen = usize::from(y - r.y).min(rows.len() - 1),
            _ => {}
        }
        for (i, (name, note)) in rows.iter().enumerate() {
            let row = line(r, i as u16);
            let on = i == *chosen;
            if on {
                self.fill(row, self.theme.chosen);
                let mark = if part.live {
                    self.theme.accent
                } else {
                    self.theme.quiet
                };
                self.text(row, "▎", mark);
            }
            let colour = if on { self.theme.text } else { self.theme.soft };
            self.text(
                Rect {
                    x: row.x + 2,
                    width: row.width.saturating_sub(2),
                    ..row
                },
                name,
                colour,
            );
            self.text_right(
                Rect {
                    width: row.width.saturating_sub(1),
                    ..row
                },
                note,
                self.theme.quiet,
            );
        }
        before != *chosen
    }

    fn named(&mut self, r: Rect, live: bool, name: &str, note: &str) {
        if live {
            for y in 0..r.height {
                self.text(line(r, y), "▎", self.theme.accent);
            }
        }
        let words = Rect {
            x: r.x + 2,
            width: r.width.saturating_sub(2),
            ..r
        };
        self.text(line(words, 0), name, self.theme.text);
        self.text(line(words, 1), note, self.theme.quiet);
    }

    pub fn switch(&mut self, r: Rect, name: &str, note: &str, on: &mut bool) -> bool {
        let part = self.part(r);
        let flip = matches!(
            part.input,
            Some(Input::Char(' ') | Input::Enter | Input::Press(..))
        );
        if flip {
            *on = !*on;
            self.input = None;
        }
        self.named(r, part.live, name, note);
        let s = Rect {
            x: r.right().saturating_sub(6),
            width: 6,
            height: 1,
            ..r
        };
        let (track, knob, at) = if *on {
            (self.theme.accent, self.theme.text, 4)
        } else {
            (self.theme.edge, self.theme.quiet, 0)
        };
        self.fill(s, track);
        self.fill(
            Rect {
                x: s.x + at,
                width: 2,
                ..s
            },
            knob,
        );
        flip
    }

    pub fn slider(&mut self, r: Rect, name: &str, note: &str, value: &mut u16) -> bool {
        // The track gives way before the name does.
        let named = ratatui::text::Span::raw(name).width() as u16 + 9;
        let wide = r.width.saturating_sub(named).clamp(2, 20);
        let part = self.part(r);
        let track = Rect {
            x: r.right().saturating_sub(wide + 5),
            width: wide,
            height: 1,
            ..r
        };
        let before = *value;
        match part.input {
            Some(Input::Right) => *value = (*value + 5).min(100),
            Some(Input::Left) => *value = value.saturating_sub(5),
            Some(Input::Press(x, _) | Input::Drag(x, _)) if x + 1 >= track.x => {
                *value = x.saturating_sub(track.x).min(wide - 1) * 100 / (wide - 1);
            }
            _ => {}
        }
        if matches!(part.input, Some(Input::Left | Input::Right)) {
            self.input = None;
        }
        self.named(r, part.live, name, note);
        let at = *value * (wide - 1) / 100;
        self.text(track, &"━".repeat(wide.into()), self.theme.edge);
        self.text(
            Rect { width: at, ..track },
            &"━".repeat(at.into()),
            self.theme.accent,
        );
        self.text(
            Rect {
                x: track.x + at,
                width: 1,
                ..track
            },
            "█",
            self.theme.text,
        );
        self.text_right(line(r, 0), &format!("{value}%"), self.theme.quiet);
        before != *value
    }

    /// A box three lines high to type in.
    pub fn field(&mut self, r: Rect, words: &mut String) -> bool {
        let part = self.part(r);
        let changed = match part.input {
            Some(Input::Char(c)) => {
                words.push(c);
                true
            }
            Some(Input::Erase) => words.pop().is_some(),
            _ => false,
        };
        self.fill(r, self.theme.raised);
        self.frame(
            r,
            if part.live {
                self.theme.accent
            } else {
                self.theme.edge
            },
        );
        let space = Rect {
            x: r.x + 2,
            width: r.width.saturating_sub(4),
            ..line(r, 1)
        };
        self.text(space, words, self.theme.text);
        if part.live {
            let typed = (ratatui::text::Span::raw(words.as_str()).width() as u16).min(space.width);
            self.cursor = Some((space.x + typed, space.y));
        }
        changed
    }

    pub fn button(&mut self, r: Rect, word: &str, main: bool) -> bool {
        let part = self.part(r);
        let pressed = matches!(
            part.input,
            Some(Input::Enter | Input::Char(' ') | Input::Press(..))
        );
        let (ground, ink) = match (main, part.live) {
            (true, _) => (self.theme.accent, self.theme.on_accent),
            (false, true) => (self.theme.chosen, self.theme.text),
            (false, false) => (self.theme.raised, self.theme.text),
        };
        self.fill(r, ground);
        let label = if part.live {
            format!("›{word}‹")
        } else {
            format!(" {word} ")
        };
        let wide = label.chars().count() as u16;
        self.text(
            Rect {
                x: r.x + r.width.saturating_sub(wide) / 2,
                width: wide,
                ..r
            },
            &label,
            ink,
        );
        pressed
    }

    /// Words you can click, with a line under the one in use. Used along a bar.
    pub fn tab(&mut self, r: Rect, word: &str, on: bool) -> bool {
        let part = self.part(r);
        let pressed = matches!(part.input, Some(Input::Enter | Input::Press(..)));
        let wide = ratatui::text::Span::raw(word).width() as u16;
        let ink = if on {
            self.theme.text
        } else {
            self.theme.quiet
        };
        self.text(
            Rect {
                x: r.x + r.width.saturating_sub(wide) / 2,
                width: wide,
                ..r
            },
            word,
            ink,
        );
        if on {
            let under = Style::new()
                .underline_color(self.theme.accent)
                .add_modifier(Modifier::UNDERLINED);
            self.buf.set_style(r.intersection(self.buf.area), under);
        }
        pressed
    }

    pub fn hints(&mut self, r: Rect, keys: &[(&str, &str)]) {
        self.fill(r, self.theme.low);
        let mut x = r.x + 1;
        for (key, what) in keys {
            for (words, colour, gap) in [(key, self.theme.accent, 1), (what, self.theme.quiet, 3)] {
                self.text(
                    Rect {
                        x,
                        width: r.right().saturating_sub(x),
                        ..r
                    },
                    words,
                    colour,
                );
                x += ratatui::text::Span::raw(*words).width() as u16 + gap;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(memory: &mut Memory, on: &mut bool, level: &mut u16, input: Input) {
        let mut buf = Buffer::empty(Rect::new(0, 0, 50, 4));
        frame(&mut buf, Theme::default(), memory, Some(input), |ui| {
            ui.switch(Rect::new(0, 0, 50, 2), "a", "", on);
            ui.slider(Rect::new(0, 2, 50, 2), "b", "", level);
        });
    }

    #[test]
    fn keys_and_mouse_reach_the_right_part() {
        let (mut m, mut on, mut level) = (Memory::default(), false, 50);
        press(&mut m, &mut on, &mut level, Input::Char(' '));
        assert!(on, "space flips the switch that has the keyboard");
        press(&mut m, &mut on, &mut level, Input::Next);
        press(&mut m, &mut on, &mut level, Input::Right);
        assert_eq!(
            (on, level),
            (true, 55),
            "the slider moves and the switch does not"
        );
        press(&mut m, &mut on, &mut level, Input::Press(48, 0));
        assert!(!on, "a click flips it back");
        press(&mut m, &mut on, &mut level, Input::Press(25, 2));
        assert_eq!(level, 0, "a click at the start of the track");
        press(&mut m, &mut on, &mut level, Input::Drag(49, 0));
        assert_eq!(
            (on, level),
            (false, 100),
            "a drag stays with the slider it began on"
        );
    }

    #[test]
    fn a_narrow_slider_leaves_its_name_readable() {
        let mut buf = Buffer::empty(Rect::new(0, 0, 28, 2));
        frame(
            &mut buf,
            Theme::default(),
            &mut Memory::default(),
            None,
            |ui| {
                ui.slider(Rect::new(0, 0, 28, 2), "Brightness", "", &mut 65);
            },
        );
        let row: String = (0..28).map(|x| buf[(x, 0)].symbol()).collect();
        assert!(row.contains("Brightness ") && row.ends_with("65%"), "{row}");
    }
}
