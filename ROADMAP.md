# Roadmap

The one plan for Gristle. A box is ticked when the thing works, or the decision is made.

## To decide first

- [x] The language it's written in: Rust
- [ ] Its own drawing code, or built on an existing library with credit. Suggested: try a small one of its own first, then compare
- [x] A name for the demo app: Domino

## The demo app: Domino

One app for the start and end of a session: what was I working on, what changed, and is it safely saved? It has three views, one key apart, built one version at a time. Each version is useful by itself.

It's made only with Gristle's own parts. If the app needs something, the toolkit gets it.

## Version 0.1: Projects

Domino:

- [ ] Shows every project in the folders you choose, each as a tile. Its dots show how much work isn't saved yet
- [ ] Opens the one you pick
- [ ] Only looks. It never changes a project

The toolkit:

- [ ] Draw text, boxes and colour without flicker
- [ ] Layout that adapts when the window changes size
- [ ] Keyboard and mouse input
- [ ] Movement, with a setting to turn it off
- [ ] Five parts: text, list, input box, button, panel
- [ ] The terminal is always left as it was found, even after a crash
- [ ] A guide that takes a newcomer from nothing to a running app

## Version 0.2: Changes

- [ ] Shows what's different in a project, in plain English
- [ ] Saves the changes (a Git commit), and sends them (a push), only when you ask
- [ ] New parts: scrolling text, text with several lines, a question box

## Version 0.3: Files

- [ ] Browses a project's files, with previews of text and code
- [ ] New parts: a folder tree, split panels

## Later

- [ ] More parts: tables, tabs, menus, charts
- [ ] Themes
- [ ] Tested on macOS

## Not planned

- Windows and web versions, until 0.1 is solid
