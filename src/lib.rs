//! Gristle decides what an app looks like and how it behaves.
//! It draws into a grid of characters and never knows where that grid is shown.
/// For its own parts, which can be drawn into `Ui::buf`.
pub use ratatui;
pub use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
};
use unicode_segmentation::UnicodeSegmentation;

pub mod page;
#[cfg(feature = "terminal")]
pub mod terminal;

/// One set of colours for everything.
#[derive(Debug, Clone, Copy, PartialEq)]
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
    /// How well something is doing, such as a battery's charge. Never the only sign of it.
    pub good: Color,
    pub fair: Color,
    pub bad: Color,
}

impl Theme {
    /// Every theme that comes with Gristle, by name. The first is the default.
    /// The colours are other people's work: see THEMES.md.
    pub const ALL: [(&str, Theme); 10] = [
        ("Tokyo Night", Theme::TOKYO_NIGHT),
        ("Catppuccin", Theme::CATPPUCCIN),
        ("Gruvbox", Theme::GRUVBOX),
        ("Nord", Theme::NORD),
        ("Dracula", Theme::DRACULA),
        ("Rosé Pine", Theme::ROSE_PINE),
        ("Everforest", Theme::EVERFOREST),
        ("Kanagawa", Theme::KANAGAWA),
        ("Catppuccin Latte", Theme::CATPPUCCIN_LATTE),
        ("Gruvbox Light", Theme::GRUVBOX_LIGHT),
    ];

    pub const TOKYO_NIGHT: Theme = Theme {
        window: Color::from_u32(0x1a1b26),
        low: Color::from_u32(0x16161e),
        raised: Color::from_u32(0x292e42),
        edge: Color::from_u32(0x363b54),
        text: Color::from_u32(0xc0caf5),
        soft: Color::from_u32(0xa9b1d6),
        quiet: Color::from_u32(0x9aa5ce),
        accent: Color::from_u32(0x7aa2f7),
        on_accent: Color::from_u32(0x16161e),
        chosen: Color::from_u32(0x29355a),
        good: Color::from_u32(0x9ece6a),
        fair: Color::from_u32(0xe0af68),
        bad: Color::from_u32(0xf7768e),
    };

    /// The Mocha flavour.
    pub const CATPPUCCIN: Theme = Theme {
        window: Color::from_u32(0x1e1e2e),
        low: Color::from_u32(0x181825),
        raised: Color::from_u32(0x313244),
        edge: Color::from_u32(0x45475a),
        text: Color::from_u32(0xcdd6f4),
        soft: Color::from_u32(0xbac2de),
        quiet: Color::from_u32(0xa6adc8),
        accent: Color::from_u32(0xcba6f7),
        on_accent: Color::from_u32(0x11111b),
        chosen: Color::from_u32(0x313244),
        good: Color::from_u32(0xa6e3a1),
        fair: Color::from_u32(0xf9e2af),
        bad: Color::from_u32(0xf38ba8),
    };

    pub const GRUVBOX: Theme = Theme {
        window: Color::from_u32(0x282828),
        low: Color::from_u32(0x1d2021),
        raised: Color::from_u32(0x3c3836),
        edge: Color::from_u32(0x504945),
        text: Color::from_u32(0xebdbb2),
        soft: Color::from_u32(0xd5c4a1),
        quiet: Color::from_u32(0xbdae93),
        accent: Color::from_u32(0xfabd2f),
        on_accent: Color::from_u32(0x282828),
        chosen: Color::from_u32(0x3c3836),
        good: Color::from_u32(0xb8bb26),
        fair: Color::from_u32(0xfabd2f),
        bad: Color::from_u32(0xfb4934),
    };

    pub const NORD: Theme = Theme {
        window: Color::from_u32(0x2e3440),
        low: Color::from_u32(0x3b4252),
        raised: Color::from_u32(0x434c5e),
        edge: Color::from_u32(0x4c566a),
        text: Color::from_u32(0xeceff4),
        soft: Color::from_u32(0xe5e9f0),
        quiet: Color::from_u32(0xd8dee9),
        accent: Color::from_u32(0x88c0d0),
        on_accent: Color::from_u32(0x2e3440),
        chosen: Color::from_u32(0x434c5e),
        good: Color::from_u32(0xa3be8c),
        fair: Color::from_u32(0xebcb8b),
        bad: Color::from_u32(0xbf616a),
    };

    /// Its own grey is too faint for notes, so `quiet` is a shade between that and its white.
    pub const DRACULA: Theme = Theme {
        window: Color::from_u32(0x282a36),
        low: Color::from_u32(0x282a36),
        raised: Color::from_u32(0x44475a),
        edge: Color::from_u32(0x6272a4),
        text: Color::from_u32(0xf8f8f2),
        soft: Color::from_u32(0xf8f8f2),
        quiet: Color::from_u32(0xc3c9d8),
        accent: Color::from_u32(0xbd93f9),
        on_accent: Color::from_u32(0x282a36),
        chosen: Color::from_u32(0x44475a),
        good: Color::from_u32(0x50fa7b),
        fair: Color::from_u32(0xf1fa8c),
        bad: Color::from_u32(0xff5555),
    };

    pub const ROSE_PINE: Theme = Theme {
        window: Color::from_u32(0x191724),
        low: Color::from_u32(0x1f1d2e),
        raised: Color::from_u32(0x26233a),
        edge: Color::from_u32(0x403d52),
        text: Color::from_u32(0xe0def4),
        soft: Color::from_u32(0xe0def4),
        quiet: Color::from_u32(0x908caa),
        accent: Color::from_u32(0xc4a7e7),
        on_accent: Color::from_u32(0x191724),
        chosen: Color::from_u32(0x26233a),
        good: Color::from_u32(0x9ccfd8),
        fair: Color::from_u32(0xf6c177),
        bad: Color::from_u32(0xeb6f92),
    };

    /// The hard contrast version.
    pub const EVERFOREST: Theme = Theme {
        window: Color::from_u32(0x272e33),
        low: Color::from_u32(0x1e2326),
        raised: Color::from_u32(0x2e383c),
        edge: Color::from_u32(0x414b50),
        text: Color::from_u32(0xd3c6aa),
        soft: Color::from_u32(0xd3c6aa),
        quiet: Color::from_u32(0x9da9a0),
        accent: Color::from_u32(0xa7c080),
        on_accent: Color::from_u32(0x1e2326),
        chosen: Color::from_u32(0x2e383c),
        good: Color::from_u32(0xa7c080),
        fair: Color::from_u32(0xdbbc7f),
        bad: Color::from_u32(0xe67e80),
    };

    pub const KANAGAWA: Theme = Theme {
        window: Color::from_u32(0x1f1f28),
        low: Color::from_u32(0x16161d),
        raised: Color::from_u32(0x2a2a37),
        edge: Color::from_u32(0x54546d),
        text: Color::from_u32(0xdcd7ba),
        soft: Color::from_u32(0xc8c093),
        quiet: Color::from_u32(0x9cabca),
        accent: Color::from_u32(0x7e9cd8),
        on_accent: Color::from_u32(0x16161d),
        chosen: Color::from_u32(0x223249),
        good: Color::from_u32(0x98bb6c),
        fair: Color::from_u32(0xe6c384),
        bad: Color::from_u32(0xe46876),
    };

    pub const CATPPUCCIN_LATTE: Theme = Theme {
        window: Color::from_u32(0xeff1f5),
        low: Color::from_u32(0xeff1f5),
        raised: Color::from_u32(0xdce0e8),
        edge: Color::from_u32(0xbcc0cc),
        text: Color::from_u32(0x4c4f69),
        soft: Color::from_u32(0x5c5f77),
        quiet: Color::from_u32(0x5c5f77),
        accent: Color::from_u32(0x8839ef),
        on_accent: Color::from_u32(0xeff1f5),
        chosen: Color::from_u32(0xdce0e8),
        good: Color::from_u32(0x40a02b),
        fair: Color::from_u32(0xfe640b),
        bad: Color::from_u32(0xd20f39),
    };

    pub const GRUVBOX_LIGHT: Theme = Theme {
        window: Color::from_u32(0xfbf1c7),
        low: Color::from_u32(0xf2e5bc),
        raised: Color::from_u32(0xebdbb2),
        edge: Color::from_u32(0xbdae93),
        text: Color::from_u32(0x3c3836),
        soft: Color::from_u32(0x504945),
        quiet: Color::from_u32(0x665c54),
        accent: Color::from_u32(0xaf3a03),
        on_accent: Color::from_u32(0xfbf1c7),
        chosen: Color::from_u32(0xebdbb2),
        good: Color::from_u32(0x79740e),
        fair: Color::from_u32(0xb57614),
        bad: Color::from_u32(0x9d0006),
    };
}

impl Default for Theme {
    fn default() -> Self {
        Self::ALL[0].1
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

/// Words an input method is still choosing, as when typing Japanese. A terminal shows these
/// itself, so only fill them in when drawing somewhere else.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Composing {
    pub words: String,
    /// The part being chosen now, counted in bytes. The cursor goes at its end.
    pub part: std::ops::Range<usize>,
}

/// What must be remembered between drawings: which part has the keyboard.
#[derive(Default)]
pub struct Memory {
    /// Shown in the text box that has the keyboard, and not part of its words yet.
    pub composing: Composing,
    focus: usize,
    parts: usize,
    held: Option<usize>,
    /// How far down a page is scrolled, when it is too tall to show at once.
    from: u16,
}

pub struct Ui<'a> {
    pub buf: &'a mut Buffer,
    pub theme: Theme,
    memory: &'a mut Memory,
    input: Option<Input>,
    next: usize,
    pub cursor: Option<(u16, u16)>,
}

/// A control's place in the Tab order.
pub struct Part {
    /// Whether it has the keyboard.
    pub live: bool,
    /// What was asked of it, if anything. A press or a drag says which cell.
    pub input: Option<Input>,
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

/// How many cells these words take up. A Japanese letter or an emoji takes two.
pub fn wide(words: &str) -> usize {
    ratatui::text::Span::raw(words).width()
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

    /// Change every colour from here on. Call it before drawing anything else.
    pub fn use_theme(&mut self, theme: Theme) {
        self.theme = theme;
        self.fill(self.buf.area, theme.window);
    }

    /// Claim the next place in the Tab order, and take the input if it is meant for this part.
    /// Every control starts with this, and so can one of your own.
    pub fn part(&mut self, r: Rect) -> Part {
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

    /// Keep a key for this part, when it would otherwise move the keyboard to another.
    pub fn keep(&mut self) {
        self.input = None;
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
                // Grey while the keys are somewhere else.
                let back = if part.live {
                    self.theme.chosen
                } else {
                    self.theme.raised
                };
                self.fill(row, back);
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
            self.fill(r, self.theme.chosen);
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
            (self.theme.accent, self.theme.on_accent, 3)
        } else {
            (self.theme.edge, self.theme.quiet, 1)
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
        self.track(track, *value);
        self.text_right(line(r, 0), &format!("{value}%"), self.theme.quiet);
        before != *value
    }

    /// A slider's line, filled up to its handle.
    pub fn track(&mut self, track: Rect, level: u16) {
        let wide = track.width;
        let at = level * wide.saturating_sub(1) / 100;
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
    }

    /// A box three lines high to type in.
    pub fn field(&mut self, r: Rect, words: &mut String) -> bool {
        let part = self.part(r);
        let changed = match part.input {
            Some(Input::Char(c)) => {
                words.push(c);
                true
            }
            // One letter as you see it, which can be several characters: é, or a flag.
            Some(Input::Erase) => match words.grapheme_indices(true).next_back() {
                Some((last, _)) => {
                    words.truncate(last);
                    true
                }
                None => false,
            },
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
        if !part.live {
            self.text(space, words, self.theme.text);
            return changed;
        }
        let composing = self.memory.composing.clone();
        let before = composing.words.grapheme_indices(true);
        let before = before.take_while(|(at, _)| *at < composing.part.end);
        let caret = wide(words) + before.map(|(_, letter)| wide(letter)).sum::<usize>();
        // Words too long for the box slide left, so the cursor always shows.
        let mut hidden = caret.saturating_sub(usize::from(space.width).saturating_sub(1));
        let style = Style::new().fg(self.theme.text);
        let typed = words.graphemes(true).map(|letter| (letter, style));
        let chosen = composing.words.grapheme_indices(true).map(|(at, letter)| {
            let line = style
                .add_modifier(Modifier::UNDERLINED)
                .underline_color(self.theme.accent);
            if composing.part.contains(&at) {
                (letter, line.bg(self.theme.chosen))
            } else {
                (letter, line)
            }
        });
        let (mut x, mut slid) = (space.x, 0);
        for (letter, style) in typed.chain(chosen) {
            let cells = wide(letter);
            if hidden > 0 {
                // A wide letter can go a cell further than needed.
                hidden = hidden.saturating_sub(cells);
                slid += cells;
                continue;
            }
            let room = usize::from(space.right().saturating_sub(x));
            if cells > room {
                break;
            }
            self.buf.set_stringn(x, space.y, letter, room, style);
            x += cells as u16;
        }
        if space.width > 0 {
            self.cursor = Some((space.x + (caret - slid) as u16, space.y));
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

    /// Type into a box 10 letters wide, then return what it shows and where the cursor is.
    fn typed(memory: &mut Memory, words: &mut String, input: Option<Input>) -> (String, u16) {
        let mut buf = Buffer::empty(Rect::new(0, 0, 14, 3));
        let cursor = frame(&mut buf, Theme::default(), memory, input, |ui| {
            ui.field(Rect::new(0, 0, 14, 3), words);
        });
        let row = (2..12).map(|x| buf[(x, 1)].symbol()).collect();
        (row, cursor.expect("the box has the keyboard").0 - 2)
    }

    #[test]
    fn erasing_takes_one_whole_letter() {
        let mut m = Memory::default();
        // An accent on its own, a family, a flag, a skin colour, and Japanese.
        for letter in ["e\u{301}", "👨‍👩‍👧", "🇮🇪", "👍🏽", "語", "が"] {
            let mut words = String::from("a");
            for c in letter.chars() {
                typed(&mut m, &mut words, Some(Input::Char(c)));
            }
            assert_eq!(words, format!("a{letter}"));
            typed(&mut m, &mut words, Some(Input::Erase));
            assert_eq!(words, "a", "after erasing {letter}");
        }
        let mut none = String::new();
        typed(&mut m, &mut none, Some(Input::Erase));
        assert_eq!(none, "");
    }

    #[test]
    fn long_words_keep_the_cursor_in_view() {
        let mut m = Memory::default();
        let mut show = |words: &str| typed(&mut m, &mut words.into(), None);
        assert_eq!(show("123456789"), ("123456789 ".into(), 9));
        assert_eq!(show("123456789abc"), ("456789abc ".into(), 9));
        let (row, cursor) = show("日本語日本語");
        assert_eq!((row.replace(' ', ""), cursor), ("語日本語".into(), 8));
    }

    #[test]
    fn words_being_chosen_are_shown_but_not_kept() {
        let mut m = Memory::default();
        let mut words = String::from("a");
        m.composing = Composing {
            words: "にほん".into(),
            part: 0..6,
        };
        let (row, cursor) = typed(&mut m, &mut words, None);
        assert_eq!((row.replace(' ', ""), cursor), ("aにほん".into(), 5));
        assert_eq!(words, "a");
        // Never trust what an input method sends: this ends inside a letter, or past the end.
        for (start, end) in [(0, 1), (2, 99), (7, 2)] {
            m.composing.part = start..end;
            typed(&mut m, &mut words, None);
        }
    }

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

    /// How far apart two colours are in brightness, from 1 to 21, as web pages are measured (WCAG).
    fn contrast(a: Color, b: Color) -> f64 {
        let light = |c| {
            let Color::Rgb(r, g, b) = c else {
                panic!("a theme colour must be exact")
            };
            let [r, g, b] = [r, g, b].map(|v| {
                let v = f64::from(v) / 255.;
                if v <= 0.04045 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            });
            0.2126 * r + 0.7152 * g + 0.0722 * b
        };
        let (a, b) = (light(a), light(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn every_theme_is_easy_to_read() {
        let mut faint = Vec::new();
        for (name, t) in Theme::ALL {
            let mut pairs = vec![
                ("words on accent", t.on_accent, t.accent, 4.5),
                ("accent", t.accent, t.window, 4.5),
                ("accent", t.accent, t.low, 4.5),
                // Here it is only ever a line, not words.
                ("accent", t.accent, t.raised, 3.),
            ];
            for ground in [t.window, t.low, t.raised, t.chosen] {
                pairs.push(("text", t.text, ground, 4.5));
                pairs.push(("soft", t.soft, ground, 4.5));
                pairs.push(("quiet", t.quiet, ground, 4.5));
            }
            // For bars and marks, whose shape says the same thing. Light themes have paler ones.
            for (what, ink) in [("good", t.good), ("fair", t.fair), ("bad", t.bad)] {
                pairs.push((what, ink, t.window, 2.5));
            }
            for (what, ink, ground, least) in pairs {
                let c = contrast(ink, ground);
                if c < least {
                    faint.push(format!("{name}: {what} is only {c:.2} on {ground}"));
                }
            }
        }
        assert!(faint.is_empty(), "{faint:#?}");
    }

    #[test]
    fn a_new_theme_reaches_the_whole_window() {
        let mut buf = Buffer::empty(Rect::new(0, 0, 10, 3));
        frame(&mut buf, Theme::NORD, &mut Memory::default(), None, |ui| {
            ui.use_theme(Theme::GRUVBOX_LIGHT)
        });
        assert!(
            buf.content
                .iter()
                .all(|c| c.bg == Theme::GRUVBOX_LIGHT.window)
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
