# TSP

An interactive visualizer for the traveling salesman problem.

## How to run

You need Nix with `nixpkgs` available and an active graphical session. `nix-shell` downloads the dependencies declared in `shell.nix`, including Rust, Cargo, and the graphics and audio libraries. On the first run, Cargo downloads the project's crates and builds the executable inside the Nix shell.

Run this command from the repository root.

```sh
nix-shell --run 'cargo run --locked --release'
```

The app opens in its own full-screen window. Choose an instance from the menu, enter the number of tours to generate, and click **Gerar** (Generate). Press `Esc` to return to the menu or `Q` to quit.
