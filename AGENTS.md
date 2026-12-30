# AGENTS.md

GitHub is the engineering source of truth for this repository.
[`ROADMAP.md`](ROADMAP.md) is the authoritative development plan.

## This product

Gristle is a standalone terminal application framework, written in Rust and built on Ratatui. New feature development is frozen. Keep the existing consumer pins and functionality intact; no rewrite, migration, archival or dependency change without separate approval. Bruiser and planned Brawl are the independent replacement direction.

- Standalone terminal apps are the main use.
- A compact page that Rumble can also show is optional.
- Direct drawing and custom looks stay available.
- The gallery in `examples/parts` shows the current parts and themes.
- Implemented and checked: the gallery parts, the built-in themes, and layout that adapts when the terminal changes size.
- Still open: mouse and keyboard checks in the repository, saved pictures, Japanese input checks, crash-restore checks, a short example for each part, a newcomer guide, and a custom control example.
- Do not describe Gristle as a finished framework, or as required by Domino, Strider or Tenrin.

## Rules

- Rust is the default implementation language.
- Keep the product independently useful.
- Legitimate shared library dependencies are permitted. Avoid unnecessary coupling between products.
- Preserve existing architectural dependencies until an approved migration replaces them.
- Prefer simple, idiomatic, maintainable Rust.
- Avoid speculative abstractions and premature framework expansion.
- Preserve approved product names, terminology, identity and scope.
- Protect experimental branches, uncommitted work and existing test evidence.
- Use persistent worktrees for substantial implementation.
- Run engineering checks locally while GitHub Actions allowance is exhausted.
- Distinguish implemented, verified, unverified and planned functionality.
- Never present a planned feature as working.
- Do not publish private handovers or retired strategic ideas as current direction.
- Obtain Finn's explicit approval before merging, changing visibility, or expanding scope.

## Local checks

```
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo test --no-default-features
```

Leave Gristle pull request 11 on hold unless Finn says otherwise.
