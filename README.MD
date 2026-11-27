# NIX-Garden
<p>A simple representation of your Nix Store Packages</p>

### Phase 0 - [26 | 11 | 2026]

1. Name the project using Nix Flake `nix flake new nix_garden`
2. With `Rust` and `Nix` Of Course
3. Then did Cargo init
4. Rust crates Added
    - ratatui and crossterm for the UI
    - serde and serde_json for parsing Nix output
    - clap for the command line
    - anyhow for errors
5. thats probably All for Now in **Phase 0**


### Phase 1 - [26 | 11 | 2026 - 27 | 11 | 2026 ]
1. Exploring NIX Store and How it works
2. Nix Path [Understanding NIX](./Understanding_Nix.md)
3. It took me 3 Days For Just Understanding nix and path-info.
4. Lets Go Ahead...

## Releases

Push a version tag beginning with `v` to create a GitHub Release with downloadable Linux and macOS `.tar.gz` bundles and a Windows `.zip` bundle. Linux and macOS are built with Nix on their native runners; Windows is built with Cargo on its native runner because Nix does not run natively on Windows. Each filename includes the platform and runner architecture.