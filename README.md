# Gristle

A terminal application framework, for terminal apps that look designed.

**Status: just begun.** The first parts work, but anything can still change. What comes next is in the [roadmap](ROADMAP.md).

## The idea

Terminal apps are quick, light and work anywhere. Gristle makes it easy to build ones that look good too:

- **Good looks by default.** Spacing, colour and type that work before you change anything
- **Themes you know.** Tokyo Night, Catppuccin, Gruvbox, Nord and more, or your own colours
- **Mouse and keyboard.** Both work everywhere, without extra code
- **Small.** Learn it in an evening

## Try it

It needs Rust.

```
cargo run --example parts
```

That shows every part on one screen. The up and down arrows change the theme, Tab moves between the parts, the mouse works too, and Esc closes it.

## Thanks

Built on [Ratatui](https://ratatui.rs), which draws to the terminal. The themes are the work of [these projects](THEMES.md).

Part of [Jupiter Mission](https://github.com/jupitermission). It doesn't need any of the other projects.

## Licence

[MIT](LICENSE). Use it for anything.
