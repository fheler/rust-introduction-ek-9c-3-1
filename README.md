# Rust Introduction — EK 9c.3.1

This project completes the course starter exercises for Part 1 and Part 2(b), the browser/WASM option.

- **Part 1** is a Rust library. The integration tests call its functions directly. The extra exercises add triangle area, point formatting, and a generic minimum search.
- **Part 2(b)** is a falling-block game. Rust handles movement, rotation, collisions, scoring, and line clearing. WebAssembly lets the same game core run in the browser, where a small client draws the board, reads input, and plays sound.

| Folder | Responsibility |
| --- | --- |
| `part1` | Rust bootcamp functions, integration tests, and additional exercises |
| `game_core` | Board, pieces, collisions, line clearing, wall kicks, and ghost piece |
| `web_client` | Canvas rendering, keyboard and touch controls, pause/restart, and sound |

## Run on Windows

Install stable Rust with [rustup](https://rust-lang.org/install) and install [Trunk](https://trunk-rs.github.io/trunk/). From the repository root in PowerShell:

```powershell
rustup target add wasm32-unknown-unknown
cargo test --workspace
trunk serve
```

Open the localhost address printed by Trunk. Use the arrow keys to move or rotate, Space to drop, P to pause, R to restart and M to toggle sound. The same actions are available as on-screen buttons.

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p web_client --target wasm32-unknown-unknown -- -D warnings
trunk build --release
```

Serve the generated `dist` directory through a static HTTP server. Its asset URLs are relative, so it can also be hosted under a subdirectory.

For the optional browser smoke tests, install Node.js and Chrome, then run these commands after the release build:

```powershell
npm ci --prefix web_client/tests
npm test --prefix web_client/tests
```

These tests serve the bundle locally and check keyboard controls, pause and restart, sound, and the touch layout.

## Concepts Used

- `take_ownership` consumes a `String`. `borrow_first_char` reads a borrowed string, and `push_exclamation` uses an exclusive mutable borrow.
- `furthest_from_origin` and `min_by_key` return references tied to their input slices. `Option` expresses an empty input, while `Result` preserves an invalid port's error.
- On `Point`, `Debug` enables `{:?}`, `Clone` adds explicit cloning, `Copy` lets assignment copy the coordinates, and `PartialEq` enables `==`. `Display` instead provides a readable `(x, y)` string.
- The game core owns the board. The browser callbacks share it via `Rc<RefCell<_>>` on a single thread. Canvas redraws on browser frames while gravity accumulates elapsed time separately.
