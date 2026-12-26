# Roadmap

The one plan for Gristle. A box is ticked when the thing works, or the decision is made.

## Decided

- [x] Written in Rust
- [x] Built on [Ratatui](https://ratatui.rs), with thanks. It draws to the terminal; Gristle adds the look, the controls, and the mouse and keyboard handling

## Version 0.1: The gallery

One app that shows every part on one screen, to try them out and see a theme change everywhere at once.

- [ ] Parts: text, list, input box, button, switch, slider, panel and key hints
- [ ] Every part works with both mouse and keyboard
- [ ] Every part is checked against a saved picture of itself
- [ ] Themes: one set of colours for everything
- [ ] Layout that adapts when the window changes size
- [ ] Typing in any language, including Japanese
- [ ] The terminal is always left as it was found, even after a crash
- [ ] A short example for each part
- [ ] A guide that takes a newcomer from nothing to a running app

## Version 0.2: A real settings app

[Tenrin Linux](https://github.com/jupitermission/tenrin-linux)'s Settings, made with Gristle. If it needs a part, Gristle gets it.

- [ ] Several pages, with a list to move between them
- [ ] New parts: scrolling, a question box, and messages for when something goes wrong
- [ ] The same parts can be drawn outside a terminal, by [Rumble](https://github.com/jupitermission/rumble)

## Version 0.3: Domino

An app for the start and end of a session: what was I working on, what changed, and is it safely saved? It works on any Linux computer.

- [ ] **Projects:** shows each one as a tile, with dots for work that isn't saved yet. This view only looks
- [ ] **Changes:** shows what's different in plain English, and saves or sends it only when you ask
- [ ] **Files:** browses a project, with previews
- [ ] New parts: tiles, a folder tree and split panels

## Later

- [ ] Movement, with a setting to turn it off
- [ ] More parts: tables, tabs, menus and charts
- [ ] A starter template, to begin a new app with one command
- [ ] Tested on macOS

## Not planned

- Windows and web versions, until 0.1 is solid
