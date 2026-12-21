# Lamplighter

Sindri's survival game, and a game rather than a showcase. Wick, a wandering
lamplighter with a sword and a lantern, keeps a light alive in a land shut
under the Lid: pixel sprites in a 3D world under a tilted camera, 2D lighting
as the core mechanic, survival systems in Decay and screen UI, and saves. It is
held to the standard of a game somebody would choose to play. Read README.md
for how to run it and `docs/plan.md` for the design and the order of work.

- The game is scene data, prefabs and Decay in `assets/`. Keep gameplay there;
  the Rust crate is only the headless test harness and holds no game code.
- Bellwater's trails, decor and stone are generated: edit the sources in
  `valley/` and run the generator, never the generated entities by hand. See
  `valley/README.md`.
- Build against the engine commit in `.sindri-engine`. Move it only with
  `python3 tools/pin_engine.py <commit>`, which updates Cargo.toml too.
- Before pushing, run `cargo test`, the valley checks, and with the engine's
  tools at the pinned commit, `decay-lsp --check .` and `sindri project check .`
  (see README.md).
- For engine behaviour, Decay and the scene format, read the engine's
  `AGENTS.md`, `docs/scripting.md` and `decay/LANGUAGE.md` at the pinned commit.
- A gap Lamplighter finds is closed in vardirhq/sindri-engine, generally, never
  shaped around this game. Then move the pin.
