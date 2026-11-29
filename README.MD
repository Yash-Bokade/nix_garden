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


### Phase 1 - [26 | 11 | 2026 -> 27 | 11 | 2026 ]
1. Exploring NIX Store and How it works
2. Nix Path [Understanding NIX](./Understanding_Nix.md)
3. It took me 3 Days For Just Understanding nix and path-info.
4. Lets Go Ahead...

### Phase 2|3|4|5 = [28 | 11 | 2026 -> -|-|-]
![Data Layer Files Layout in `src`](./Assets/Images/Markdown/image.png)

1. Initialyzing All the files required for Data Layer 
2. Addied A simple Garden rs file for tree and soild Management
3. Solid Garden TUI Build.


... {WORK IN PROGRESS} 😒
## Releases

Push a version tag beginning with `v` to create a GitHub Release with downloadable Linux and macOS `.tar.gz` bundles and a Windows `.zip` bundle. Linux is built with Nix; macOS and Windows are built with Cargo on their native runners. The release job publishes any platform artifacts that built successfully, even if another platform build fails. Each filename includes the platform and runner architecture.

        Rules I'm fixing now
        Tree = one generation root.
        Height = unique size (what deleting only that generation would free).
        Shared paths are drawn once, as common soil.
        Harvest is dry-run first. The real delete needs an explicit confirmation and goes through the standard Nix tools.
        Never touch the current or booted generation.
        Not in v1
        wgpu or any GUI
        Animations, seasons, health score (Phase 7 extras)
        Comparing two machines, "why is this here?" mode
        Proof it works

        [ ] Unique-size numbers match what Nix's dead-path listing reports after a dry run
        [ ] Unit tests run against a saved fixture, not my live store
        [ ] UI never freezes during a scan
        [ ] nix run works from the flake
        [ ] README explains how unique size is computed and the harvest safety rules

|DAYS|PHASE|DATE
|:-:|:-:|:-:|
|1|Setup and understand the data| 27/Nov 26|
|2-3|Data layer| 28-29/Nov 26| 
|4-5|Garden model| 29/Nov 26|
|6-7|TUI| 29/Nov 26 [Sarted]|
|8-9|Rings|-
|10-11|Harvest|-
|12-13|Polish|-
|14|Package, publish, buffer|-