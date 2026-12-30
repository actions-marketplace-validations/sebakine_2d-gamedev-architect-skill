# SOLARIS BREACH — Bevy 0.17 (Rust) 2.5D Showcase

A crisp, playable 2.5D DOOM-style boomer shooter built with **GDA** and **Bevy 0.17.3 (Rust)** to demonstrate clean domain/ECS separation, HDR Bloom, dynamic corridor lighting, zero-halo 2D billboard sprites, and deterministic headless testing (`MinimalPlugins`).

## Run locally

```sh
cd showcase/bevy-solaris-breach
cargo test --locked
cargo run --locked
```

## Controls

- `WASD` / `Up` `Down` — Move & strafe
- `Mouse` (click window to lock, `Esc` to release) or `Q`/`E` / `Left`/`Right` — Turn
- `LMB` / `Space` / `J` — Fire Solar Pulse Cannon
- `Shift` — Dash (burst speed + brief invulnerability frames)
- `R` — Instant clean reset
- `M` — Toggle 48 kHz audio mute

## Verified GDA Gates

- `cargo fmt --check` & `cargo clippy --locked --all-targets -- -D warnings`: **0 warnings**
- `cargo test --locked`: **5/5 passing** (negative gate rejection before 3/3 seals, wall collision sliding, dash cooldown, i-frames & combat kill, double reset, and Bevy `MinimalPlugins` `FixedUpdate` edge consumption)
- `gda validate`, `gda analyze --strict`, `gda slop --strict`, `gda assets --strict`: **0 findings** across 16 Rust scripts and 10 PNG assets (8.13 MiB RGBA8)

## License

Governed by [showcase/LICENSE-SHOWCASE.md](../LICENSE-SHOWCASE.md) (All Rights Reserved · Non-Commercial Showcase: free to compile, run, and study; commercial template or asset resale prohibited without written permission).
