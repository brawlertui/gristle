# Gristle

A terminal application framework, for terminal apps that look designed.

**Status: retired.** This existing Ratatui-based framework is preserved for current consumers. [Bruiser](https://github.com/brawlertui/brawlertui/tree/main/bruiser) is BrawlerTUI’s independent TUI foundation; [Brawl](https://github.com/brawlertui/brawlertui/tree/main/brawl) is the widget library built on it, and its first widgets work. No migration or archival has occurred. The [roadmap](ROADMAP.md) preserves the prior plan and migration boundary.

## The idea

Gristle is for building terminal apps:

- **A default look.** Spacing, colour and type are chosen so an app can start from them
- **Themes.** Tokyo Night, Catppuccin, Gruvbox, Nord and others, or your own colours
- **Mouse and keyboard.** The parts example handles both
- **Small API.** A terminal app can use Gristle on its own

Gristle can also describe a compact page once, for apps that later want the same form in a window. That path is optional.

## Try it

It needs a recent version of Rust. It is tested with Rust 1.100.1. No minimum version is declared; the locked version of Ratatui asks for at least 1.88.

```
cargo run --example parts
```

That shows the current parts on one screen. The up and down arrows change the theme, Tab moves between the parts, the mouse works too, and Esc closes it.

## Thanks

Built on [Ratatui](https://ratatui.rs), which draws to the terminal. The themes are the work of [these projects](THEMES.md).

Part of [BrawlerTUI](https://github.com/brawlertui). Gristle can be used without the other BrawlerTUI projects.

## Licence

[MIT](LICENSE). Use it for anything.
