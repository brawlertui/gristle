//! A page of controls, described once. What it says and does lives here, and each place that
//! shows it decides only how it is drawn: a terminal does it below, and Rumble does it in a window.
use crate::{Buffer, Color, Input, Rect, Theme, Ui, line};

/// What a control is, and what it is set to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// From 0 to 100.
    Slider(u16),
    Switch(bool),
    /// One of a group, and whether it is the one in use.
    Choice(bool),
    Button,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Control {
    /// Says which control changed. It should stay the same however the page is rearranged.
    pub id: &'static str,
    pub name: String,
    pub kind: Kind,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    /// Small words over a group.
    Heading(String),
    Control(Control),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Page {
    pub title: String,
    pub items: Vec<Item>,
}

/// What someone did to a control.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Change {
    Level(u16),
    On(bool),
    /// A choice or a button was picked.
    Picked,
}

/// Something with a page. It is asked for the page again after every change.
pub trait Screen {
    fn page(&self) -> Page;
    fn change(&mut self, id: &str, change: Change);
}

impl Page {
    pub fn new(title: &str) -> Self {
        Self {
            title: title.into(),
            items: Vec::new(),
        }
    }

    pub fn heading(mut self, words: &str) -> Self {
        self.items.push(Item::Heading(words.into()));
        self
    }

    pub fn control(mut self, id: &'static str, name: &str, kind: Kind) -> Self {
        let name = name.into();
        self.items.push(Item::Control(Control { id, name, kind }));
        self
    }

    pub fn controls(&self) -> impl Iterator<Item = &Control> {
        self.items.iter().filter_map(|item| match item {
            Item::Control(control) => Some(control),
            Item::Heading(_) => None,
        })
    }
}

impl Control {
    /// What a key does to this control while it has the keyboard, wherever it is drawn.
    pub fn key(&self, input: Input) -> Option<Change> {
        let press = matches!(input, Input::Enter | Input::Char(' '));
        match self.kind {
            Kind::Slider(level) => match input {
                Input::Left => Some(Change::Level(level.saturating_sub(5))),
                Input::Right => Some(Change::Level((level + 5).min(100))),
                _ => None,
            },
            Kind::Switch(on) => press.then_some(Change::On(!on)),
            Kind::Choice(_) | Kind::Button => press.then_some(Change::Picked),
        }
    }

    /// What it is set to, in words.
    pub fn note(&self) -> String {
        match self.kind {
            Kind::Slider(level) => format!("{level}%"),
            Kind::Switch(true) => "On".into(),
            Kind::Switch(false) => "Off".into(),
            Kind::Choice(true) => "In use".into(),
            Kind::Choice(false) | Kind::Button => String::new(),
        }
    }
}

/// How a page is drawn. What it does is the same in each.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Look {
    #[default]
    Plain,
    /// Like the instruments in a 1970s film: blocks, scales, brackets and large numbers.
    Hud,
}

/// A block in a gauge that isn't lit: a little of the quiet colour over what is behind it.
/// A theme's edge won't do, as in some it is as bright as what is lit.
pub fn unlit(theme: &Theme, live: bool) -> Color {
    let ground = if live { theme.chosen } else { theme.window };
    match (ground, theme.quiet) {
        (Color::Rgb(r, g, b), Color::Rgb(r2, g2, b2)) => {
            let mix = |a: u8, b: u8| ((u16::from(a) * 3 + u16::from(b)) / 4) as u8;
            Color::Rgb(mix(r, r2), mix(g, g2), mix(b, b2))
        }
        _ => theme.edge,
    }
}

impl Ui<'_> {
    /// Show a whole page.
    pub fn page(&mut self, r: Rect, look: Look, screen: &mut dyn Screen) {
        match look {
            Look::Plain => self.plain(r, screen),
            Look::Hud => self.hud(r, screen),
        }
    }

    /// Claim a control's place, and do what was asked of it. True while it has the keyboard.
    fn control(
        &mut self,
        r: Rect,
        track: Rect,
        control: &Control,
        screen: &mut dyn Screen,
    ) -> bool {
        let part = self.part(r);
        let change = match (part.input, control.kind) {
            (Some(Input::Press(x, _) | Input::Drag(x, _)), Kind::Slider(_)) => {
                (x + 1 >= track.x && x <= track.right()).then(|| Change::Level(level_at(track, x)))
            }
            (Some(Input::Press(..)), _) => control.key(Input::Enter),
            (Some(input), _) => {
                // Left and right belong to the control, and never move to another.
                if matches!(input, Input::Left | Input::Right) {
                    self.input = None;
                }
                control.key(input)
            }
            (None, _) => None,
        };
        if let Some(change) = change {
            screen.change(control.id, change);
        }
        part.live
    }

    /// One line for each control.
    fn plain(&mut self, r: Rect, screen: &mut dyn Screen) {
        let t = self.theme;
        let page = screen.page();
        self.title(inset(line(r, 1)), &page.title);
        let mut y = 3;
        for item in &page.items {
            let control = match item {
                Item::Heading(words) => {
                    self.text(inset(line(r, y + 1)), &words.to_uppercase(), t.quiet);
                    y += 2;
                    continue;
                }
                Item::Control(control) => control,
            };
            let row = line(r, y);
            y += 1;
            let words = inset(row);
            let track = Rect {
                x: words.right().saturating_sub(25),
                width: 20.min(words.width),
                ..words
            };
            if self.control(row, track, control, screen) {
                self.fill(row, t.chosen);
            }
            self.text(words, &control.name, t.text);
            self.text_right(words, &control.note(), t.quiet);
            if let Kind::Slider(level) = control.kind {
                self.track(track, level);
            }
        }
    }

    fn hud(&mut self, all: Rect, screen: &mut dyn Screen) {
        let page = screen.page();
        // Wider than this, and a name is too far from what it is set to.
        // The last cell is kept free for showing how far down the page is.
        let wide = all.width.saturating_sub(1).min(76);
        let r = Rect {
            x: all.x + (all.width - wide) / 2,
            width: wide,
            ..all
        };
        let head = inset(line(r, 1));
        self.title(head, &spaced(&page.title));
        let first = self.next;
        let count = page.controls().count();
        if let Some(chosen) = self.memory.focus.checked_sub(first).filter(|n| *n < count) {
            let place = format!("{:02}/{count:02}", chosen + 1);
            self.text_right(head, &place, self.theme.accent);
        }
        let body = Rect {
            y: r.y + 3,
            height: r.height.saturating_sub(3),
            ..r
        };
        let tall = page.items.iter().map(rows).sum::<u16>() + 1;
        if tall <= body.height || body.is_empty() {
            self.memory.from = 0;
            return self.hud_items(body, &page, screen);
        }

        // Too tall to fit, so draw all of it somewhere else, then show the part in view.
        let spare = tall - body.height;
        let from = self.memory.focus.saturating_sub(first);
        let from = follow(&page, from, body.height, self.memory.from).min(spare);
        self.memory.from = from;
        let whole = Rect {
            y: 0,
            height: tall,
            ..body
        };
        let mut buf = Buffer::empty(whole);
        let input = match self.input {
            Some(Input::Press(x, y)) if !body.contains((x, y).into()) => None,
            Some(Input::Press(x, y)) => Some(Input::Press(x, y - body.y + from)),
            other => other,
        };
        let mut inner = Ui {
            buf: &mut buf,
            theme: self.theme,
            memory: &mut *self.memory,
            input,
            next: first,
            cursor: None,
        };
        inner.fill(whole, inner.theme.window);
        inner.hud_items(whole, &page, screen);
        let (next, left) = (inner.next, inner.input);
        self.next = next;
        if input.is_some() && left.is_none() {
            self.input = None;
        }
        for y in 0..body.height {
            for x in body.left()..body.right() {
                self.buf[(x, body.y + y)] = buf[(x, y + from)].clone();
            }
        }
        // How much there is, and how far down this is.
        let long = (body.height * body.height / tall).max(1);
        let top = (body.height - long) * from / spare;
        let edge = all.right().saturating_sub(1);
        for y in top..top + long {
            let at = Rect::new(edge, body.y + y, 1, 1);
            self.text(at, "▐", self.theme.quiet);
        }
    }

    fn hud_items(&mut self, r: Rect, page: &Page, screen: &mut dyn Screen) {
        let t = self.theme;
        let mut y = 1;
        for item in &page.items {
            let control = match item {
                Item::Heading(words) => {
                    let row = inset(line(r, y + 1));
                    let words = format!("{} ", words.to_uppercase());
                    self.text(row, &"─".repeat(row.width.into()), t.edge);
                    self.text(row, &words, t.quiet);
                    y += rows(item);
                    continue;
                }
                Item::Control(control) => control,
            };
            let slider = matches!(control.kind, Kind::Slider(_));
            let part = Rect {
                y: r.y + y,
                height: if slider { 3 } else { 1 },
                ..r
            }
            .intersection(r);
            y += rows(item);
            let words = inset(part);
            let track = Rect {
                width: words.width.saturating_sub(16),
                ..line(words, 1)
            };
            let live = self.control(part, track, control, screen);
            if live {
                self.fill(part, t.chosen);
                self.brackets(part);
            }
            let ink = if live { t.text } else { t.soft };
            self.text(words, &control.name.to_uppercase(), ink);
            if let Kind::Slider(level) = control.kind {
                self.gauge(track, level, live);
                self.digits(words, level);
                continue;
            }
            let on = matches!(control.kind, Kind::Switch(true) | Kind::Choice(true));
            let (mark, ink) = if on {
                ("■", t.accent)
            } else {
                ("□", t.quiet)
            };
            let note = match control.kind {
                Kind::Button => format!("▸ {:<6}", ""),
                _ => format!("{mark} {:<6}", control.note().to_uppercase()),
            };
            // Dots lead the eye from the name to what it is set to.
            let from = crate::wide(&control.name) as u16 + 1;
            let to = words.width.saturating_sub(crate::wide(&note) as u16 + 1);
            let dots = Rect {
                x: words.x + from,
                width: to.saturating_sub(from),
                ..words
            };
            self.text(dots, &"·".repeat(dots.width.into()), t.edge);
            // The lamp keeps its colour, but small words need more to be read on a lit row.
            self.text_right(words, &note, if on && live { t.text } else { ink });
            let lamp = Rect {
                x: words.right().saturating_sub(crate::wide(&note) as u16),
                width: 1,
                ..words
            };
            self.text(lamp.intersection(words), &note, ink);
        }
    }

    /// Corners around what has the keyboard.
    fn brackets(&mut self, r: Rect) {
        let c = self.theme.accent;
        if r.height < 2 {
            self.text(r, "[", c);
            return self.text_right(r, "]", c);
        }
        for (y, left, right) in [(0, "┌", "┐"), (r.height - 1, "└", "┘")] {
            self.text(line(r, y), left, c);
            self.text_right(line(r, y), right, c);
        }
    }

    /// A row of blocks, with a scale under it.
    fn gauge(&mut self, r: Rect, level: u16, live: bool) {
        let t = self.theme;
        let lit = (u32::from(level) * u32::from(r.width) + 50) / 100;
        self.text(r, &"▌".repeat(r.width.into()), unlit(&t, live));
        self.text(r, &"▌".repeat(lit as usize), t.accent);
        // Fewer numbers when they would run into each other.
        let step = match r.width {
            0..16 => 100,
            16..34 => 50,
            _ => 25,
        };
        for at in (0..=100).step_by(step) {
            let mut x = r.x + r.width.saturating_sub(1) * at / 100;
            let mut words = format!("╵{at}");
            if at == 100 {
                // Before its mark, to stay clear of the large number.
                x = x.saturating_sub(3);
                words = "100╵".into();
            }
            self.text(Rect::new(x, r.y + 1, 4, 1), &words, t.quiet);
        }
    }

    /// Numbers three lines high, at the right.
    fn digits(&mut self, r: Rect, number: u16) {
        // Five rows of three dots for each, from the top.
        const DOTS: [[u8; 5]; 10] = [
            [7, 5, 5, 5, 7],
            [2, 6, 2, 2, 7],
            [7, 1, 7, 4, 7],
            [7, 1, 7, 1, 7],
            [5, 5, 7, 1, 1],
            [7, 4, 7, 1, 7],
            [7, 4, 7, 5, 7],
            [7, 1, 1, 1, 1],
            [7, 5, 7, 5, 7],
            [7, 5, 7, 1, 7],
        ];
        for y in 0..3 {
            let mut words = String::new();
            for digit in format!("{number:03}").bytes() {
                let dots = DOTS[usize::from(digit - b'0')];
                for x in [4, 2, 1] {
                    let up = dots[y * 2] & x > 0;
                    let down = dots.get(y * 2 + 1).is_some_and(|row| row & x > 0);
                    words.push(match (up, down) {
                        (true, true) => '█',
                        (true, false) => '▀',
                        (false, true) => '▄',
                        (false, false) => ' ',
                    });
                }
                words.push(' ');
            }
            self.text_right(line(r, y as u16), &words, self.theme.accent);
        }
    }
}

/// How many lines an item takes up, with the space after it.
fn rows(item: &Item) -> u16 {
    match item {
        Item::Heading(_) => 3,
        Item::Control(control) if matches!(control.kind, Kind::Slider(_)) => 4,
        Item::Control(_) => 1,
    }
}

/// Where to scroll to so that a control can be seen, moving no further than needed.
fn follow(page: &Page, chosen: usize, high: u16, from: u16) -> u16 {
    let (mut y, mut top, mut number) = (1, 0, 0);
    for item in &page.items {
        match item {
            // A heading belongs with the control under it.
            Item::Heading(_) => top = y,
            Item::Control(_) if number == chosen => break,
            Item::Control(_) => {
                number += 1;
                top = y + rows(item);
            }
        }
        y += rows(item);
    }
    let end = page
        .items
        .iter()
        .filter(|item| matches!(item, Item::Control(_)));
    let long = end.clone().nth(chosen).map_or(1, rows);
    let from = if chosen == 0 { 0 } else { from.min(top) };
    from.max((y + long + 1).saturating_sub(high))
}

/// Inside a row's ends.
fn inset(r: Rect) -> Rect {
    Rect {
        x: r.x + 2,
        width: r.width.saturating_sub(4),
        ..r
    }
}

/// S P R E A D  O U T
fn spaced(words: &str) -> String {
    let letters = words.to_uppercase();
    letters.chars().flat_map(|c| [c, ' ']).collect()
}

fn level_at(track: Rect, x: u16) -> u16 {
    let last = track.width.saturating_sub(1).max(1);
    x.saturating_sub(track.x).min(last) * 100 / last
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Memory, frame};

    struct Volume(u16);

    impl Screen for Volume {
        fn page(&self) -> Page {
            Page::new("Sound").control("volume", "Volume", Kind::Slider(self.0))
        }
        fn change(&mut self, _: &str, change: Change) {
            if let Change::Level(level) = change {
                self.0 = level;
            }
        }
    }

    #[test]
    fn a_hud_fits_any_width() {
        for wide in 0..90 {
            for high in 0..12 {
                let mut buf = Buffer::empty(Rect::new(0, 0, wide, high));
                let (mut memory, mut volume) = (Memory::default(), Volume(65));
                for input in [None, Some(Input::Right), Some(Input::Press(3, 5))] {
                    frame(&mut buf, Theme::default(), &mut memory, input, |ui| {
                        ui.page(ui.area(), Look::Hud, &mut volume)
                    });
                }
                if wide < 30 || high < 8 {
                    continue;
                }
                let row: String = (0..wide).map(|x| buf[(x, 6)].symbol()).collect();
                assert!(row.contains("╵0 "), "{wide}: {row}");
                assert!(row.contains(" 100╵"), "{wide}: {row}");
            }
        }
    }
}
