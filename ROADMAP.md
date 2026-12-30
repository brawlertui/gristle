# Roadmap

**Retired as of 30 December 2026.** The checklist below preserves prior plans and evidence, not an active feature queue. Keep current consumers operational; only separately approved necessary maintenance or migration work may proceed. Bruiser and Brawl are the new independent TUI direction. Archive only after maintained consumers have migrated and Finn approves.

## Decided

- [x] Written in Rust
- [x] Built on [Ratatui](https://ratatui.rs), with thanks. It draws to the terminal; Gristle adds the look, the controls, and the mouse and keyboard handling
- [x] Standalone terminal apps are the main use. A shared page is optional
- [x] Direct drawing and custom looks stay available

## Version 0.1: The gallery

One app that shows the parts on one screen, to try them out and see a theme change.

- [x] Parts: text, list, input box, button, switch, slider, panel and key hints
- [ ] Mouse and keyboard checks for those parts
- [ ] Saved-picture checks where they help
- [x] Themes: one set of colours for the parts
- [x] Layout that adapts when the terminal changes size
- [ ] Text entry for more than ASCII, including Japanese, once that is checked
- [ ] The terminal is left as it was found, including after a crash, once that is checked
- [ ] A short example for each part
- [ ] A guide that takes a newcomer from nothing to a running app
- [ ] A custom control can be added without changing Gristle itself

## Version 0.2: A real terminal app

A small settings-style app, made only with Gristle. If it needs a part, Gristle gets it.

- [ ] Several pages, with a list to move between them
- [ ] New parts: scrolling, a question box, and messages for when something goes wrong
- [ ] Text boxes that can select, copy, paste, undo and redo
- [ ] An in-app panel for a short glance, using made-up figures rather than live system data

## Optional: the same compact page in a window

A compact form can be described once. Gristle shows it in a terminal, and [Rumble](https://github.com/jupitermission/rumble) can show it in a window. This is useful for settings pages. It is not how every Gristle app has to be built.

- [ ] One page with a slider, a switch, a list and a button works the same way in both
- [ ] The same for a text box, a long page and several pages
- [ ] A look can be used as it comes, changed, or replaced. Custom controls work with the keyboard and mouse
- [ ] Keep this path for compact pages, unless a real app shows it should do more

## Later

- [ ] Movement, with a setting to turn it off
- [ ] More parts: tables, tabs, menus and charts
- [ ] A starter template, to begin a new app with one command
- [ ] Checks on macOS
- [ ] Optional extras when running in Ruckus. Apps still need to work in other terminals
- [ ] A drawing engine made for both letters and pixels, if Ratatui's grid of letters starts to hold apps back
- [ ] Used by Domino or Strider if those apps choose a terminal interface

## Not planned

- Windows and web versions, until 0.1 is solid
- Making every app share one layout with Rumble
