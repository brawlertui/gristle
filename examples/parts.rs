//! Every part on one screen. It changes nothing on the computer.
use gristle::{Rect, Theme, line, terminal};

const PAGES: [(&str, &str); 7] = [
    ("Appearance", ""),
    ("Displays", ""),
    ("Sound", ""),
    ("Network", ""),
    ("Bluetooth", ""),
    ("Keyboard", ""),
    ("Power", ""),
];

fn main() -> std::io::Result<()> {
    let (mut page, mut theme, mut name) = (0, 0, String::from("Harbour"));
    let (mut night, mut awake, mut level) = (true, false, 65);
    terminal::run(Theme::default(), move |ui| {
        let (t, all) = (ui.theme, ui.area());
        let side = Rect {
            width: 24.min(all.width),
            height: all.height.saturating_sub(1),
            ..all
        };
        ui.fill(side, t.low);
        for y in 0..side.height {
            ui.text_right(line(side, y), "│", t.edge);
        }
        ui.title(
            Rect {
                x: 2,
                width: 20,
                ..line(side, 1)
            },
            "Settings",
        );
        let rows = Rect {
            y: 3,
            height: 7,
            width: side.width.saturating_sub(1),
            ..side
        };
        ui.list(rows.intersection(side), &PAGES, &mut page);

        let body = Rect {
            x: side.right() + 3,
            y: 1,
            width: all.width.saturating_sub(side.width + 6),
            height: all.height.saturating_sub(2),
        };
        let at = |y: u16, h: u16| {
            Rect {
                y: body.y + y,
                height: h,
                ..body
            }
            .intersection(body)
        };
        ui.title(at(0, 1), PAGES[page].0);
        ui.text(at(2, 1), "Theme", t.quiet);
        ui.frame(at(3, 5), t.edge);
        let inner = Rect {
            x: body.x + 1,
            width: body.width.saturating_sub(2),
            ..at(4, 3)
        };
        ui.list(
            inner,
            &[
                ("Harbour", "In use"),
                ("Paper", "Light"),
                ("Midnight", "Dark"),
            ],
            &mut theme,
        );
        ui.text(at(9, 1), "Name", t.quiet);
        ui.field(at(10, 3), &mut name);
        ui.switch(
            at(14, 2),
            "Night light",
            "Warmer colours after sunset",
            &mut night,
        );
        ui.switch(at(17, 2), "Stay awake", "Keep the screen on", &mut awake);
        ui.slider(at(20, 2), "Brightness", "Built-in screen", &mut level);
        let row = at(23, 1);
        let mut stop = false;
        if row.width > 22 {
            stop |= ui.button(
                Rect {
                    x: row.right() - 21,
                    width: 10,
                    ..row
                },
                "Cancel",
                false,
            );
            stop |= ui.button(
                Rect {
                    x: row.right() - 9,
                    width: 9,
                    ..row
                },
                "Apply",
                true,
            );
        }
        ui.hints(
            Rect {
                y: all.bottom().saturating_sub(1),
                height: 1,
                ..all
            },
            &[
                ("↑↓", "move"),
                ("Tab", "next"),
                ("Space", "switch"),
                ("←→", "adjust"),
                ("Esc", "close"),
            ],
        );
        stop
    })
}
