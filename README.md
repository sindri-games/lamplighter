# Lamplighter

Choose **New Game** to follow Wick into Bellwater Hollow. Use the arrows
and Enter or tap a menu choice. **Continue** resumes the last saved
checkpoint. Existing decoration saves open on the restored valley.
Starting over requires confirmation.

Cross the western bridge and tap the rubble when Wick is close.
The hand lights up when an action is available. Tap it or press **Enter**
to act. The sword or **Space** swings Wick’s lantern to cut nearby brambles.

Walk south past the same bridge to leave for Alder Wood. Use Enter or tap the prompt
to talk to Rowan, collect timber and slate, and return through the south pass.
Lay the path at the bridge, then meet Rowan at the ruins to rebuild the cabin
and unlock decoration.

Start with the [valley expansion guide](valley/README.md) to add a light
trail, reshape the falls or add a decoration. It includes coordinates, copyable examples and the
commands that verify a change.
The [game plan](docs/plan.md) covers controls and the
earlier survival scenes.

## Make Bellwater your own

Tap the brass hammer or press **B**. Use the chevrons or **Q/E** to browse
pieces. Tap the ground or use WASD or the arrow keys to move the preview.
Green means clear, red means blocked. Tap the check or press **Enter** to
place. The Keeper stays put while decorating.

Outdoors, press **B** then **Q** from the starting selection to preview a
garden spring. Keep stepping back to find the slate spire, river stones and
mossy shelf. Try framing a spring with two shelves turned toward each other.
River stones can cross a path without blocking it.

Tap a placed piece at its base to select it. The outline turns gold.
Use the arrows button (**M**) to pick it up, choose a destination and
confirm. The curved arrow (**R**) turns the piece. Turns on placed pieces
apply immediately. Choose the bin (**X**) and confirm to remove. The
top-right cross or **Escape** cancels a pending move and returns to play.

Cross the western bridge and turn right at the bell for a level garden beside
the cabin. The meadow, garden and cabin share
48 slots. The standalone player saves confirmed edits to `valley-save.json`
on desktop or local storage in the browser. Allow two seconds for a write.
Other hosts need to connect a persistent Sindri save backend.

See [Add a decoration](valley/README.md#add-a-decoration) to add new pieces.

## Development

Lamplighter is a [Sindri](https://github.com/vardirhq/sindri-engine) project:
the game is `assets/` (its scenes, prefabs and Decay), `valley/` holds the
generators that write Bellwater's trails, decor and stone, and `src/` with
`tests/` is a headless harness that plays it. It builds against the engine
commit in `.sindri-engine`; `python3 tools/pin_engine.py <commit>` moves the
pin. [docs/plan.md](docs/plan.md) is the design and the order of work.

```sh
cargo test                       # plays the game headlessly against the pinned engine
python3 valley/test_valley.py    # and the generator checks in valley/README.md
```

For the project checks, use the engine's tools at the same commit:

```sh
git clone https://github.com/vardirhq/sindri-engine ../sindri-engine
git -C ../sindri-engine checkout "$(cat .sindri-engine)"
SINDRI="cargo run -q --manifest-path ../sindri-engine/Cargo.toml -p sindri-cli --"
cargo run -q --manifest-path ../sindri-engine/Cargo.toml -p decay-lsp -- --check .
$SINDRI project check .
$SINDRI play run . --scene valley.scene --steps "wait:0.5 hold:D wait:2 release:D expect:keeper.x>3" --track keeper
```

To open it in the editor, run `cargo editor` in the engine checkout and open
this folder.

CI runs all of these on every push and pull request and deploys `main` to
Pages at <https://sindri-games.github.io/lamplighter/>. A nightly run checks
the game against the engine's `main`, so a breaking engine change shows up
within a day.

The engine keeps a frozen copy of this project's assets at
`fixtures/lamplighter` for its editor and mobile tests. That copy is not the
game: change the game here.

The game's history before it moved here is in
[vardirhq/sindri-engine](https://github.com/vardirhq/sindri-engine) under
`games/lamplighter`; this repository carries those commits.
