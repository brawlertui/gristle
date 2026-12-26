# Gristle

A terminal application framework, for terminal apps that look designed.

**Status: just begun.** The first parts work, but anything can still change. What comes next is in the [roadmap](ROADMAP.md).

## The idea

Terminal apps are quick, light and work anywhere. Gristle makes it easy to build ones that look good too:

- **Good looks by default.** Spacing, colour and type that work before you change anything
- **Mouse and keyboard.** Both work everywhere, without extra code
- **Small.** Learn it in an evening

## Try it

It needs Rust.

```
cargo run --example parts
```

That shows every part on one screen. Tab moves between them, the mouse works too, and Esc closes it.

## Thanks

Built on [Ratatui](https://ratatui.rs), which draws to the terminal.

Part of [Jupiter Mission](https://github.com/jupitermission). It doesn't need any of the other projects.

## Licence

[MIT](LICENSE). Use it for anything.
