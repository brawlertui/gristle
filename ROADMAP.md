# Roadmap

The one plan for Gristle. A box is ticked when the thing works, or the decision is made.

## Decided

- [x] Written in Rust
- [x] Built on [Ratatui](https://ratatui.rs), with thanks. It draws to the terminal; Gristle adds the look, the controls, and the mouse and keyboard handling

## First: write once, run in both

You describe an app once. Gristle shows it in a terminal, and [Rumble](https://github.com/jupitermission/rumble) shows it in a window of its own. This comes first because it decides how everything else is built.

- [ ] One page with a slider, a switch, a list and a button works the same way in both
- [ ] The same for a text box, a long page and several pages
- [ ] Total freedom: use a look as it comes, change it, make your own, or draw everything yourself. Your own controls work with the keyboard and mouse just like ours
- [ ] A decision, once a real app has tried it: build everything this way, or keep it for settings pages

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

[Tenrin Linux](https://github.com/tenrinlinux/tenrin-linux)'s Settings, made with Gristle. If it needs a part, Gristle gets it.

- [ ] Several pages, with a list to move between them
- [ ] New parts: scrolling, a question box, and messages for when something goes wrong
- [ ] Text boxes that can select, copy, paste, undo and redo
- [ ] The same parts can be drawn outside a terminal, by [Rumble](https://github.com/jupitermission/rumble)

## Version 0.3: Domino

An app for the start and end of a session: what was I working on, what changed, and is it safely saved? It works on any Linux computer.

- [ ] **Projects:** shows each one as a tile, with dots for work that isn't saved yet. This view only looks
- [ ] **Changes:** shows what's different in plain English, and saves or sends it only when you ask
- [ ] **Files:** browses a project, with previews
- [ ] New parts: tiles, a folder tree and split panels
- [ ] Tested on throwaway projects, never on someone's real work

## Version 0.4: Strider

An app for the middle of a session: what's running, and where? Domino looks after your projects; Strider looks after what's open.

- [ ] **Check first:** find out what it can reliably see and switch to, starting with tmux and Niri. If the answer is "not enough", it stops here
- [ ] **Sessions:** lists your open terminals by project. This view only looks
- [ ] **Jump:** takes you to the one you choose
- [ ] **Agents:** shows which coding agents are working and which are waiting for you, and says "unknown" when it can't tell
- [ ] **Workspaces:** opens a project's usual terminals and apps together, only when you ask

## Later

- [ ] Movement, with a setting to turn it off
- [ ] More parts: tables, tabs, menus and charts
- [ ] A starter template, to begin a new app with one command
- [ ] Tested on macOS
- [ ] Better in [Ruckus](https://github.com/jupitermission/ruckus): smooth movement, sharp pictures and different sizes of text. Apps still work in any other terminal
- [ ] A drawing engine made for both letters and pixels, if Ratatui's grid of letters starts to hold apps back

## Not planned

- Windows and web versions, until 0.1 is solid
