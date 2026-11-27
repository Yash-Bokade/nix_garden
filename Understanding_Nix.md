### Phase 1

So I had The Question Which WAs the Part of the Excercize for making this Project
    
    Explore your own store by hand in a terminal before designing anything.
    
    - Learn what these commands tell you, and run each on your system closure and on a small package:
        1. `nix path-info` with the recursive, size and JSON options
        2. `nix-store --query` with requisites, references and referrers
        3. `nix-store --gc --print-roots` and `--print-dead`
    - List your generations (system profile, user profile and home-manager) and note where the links live under `/nix/var/nix/profiles`.
    - Write down answers to these in a notes file:
        1. What are `narSize` and `closureSize`, and how do they differ?
        2. Which paths are in every closure?
        3. What is a GC root, and what kinds exist (profiles, result symlinks, running processes)?
    - Find your five biggest paths and your five most-shared paths.
---
**So Here Are the Answers**

# All paths in your package's closure, with sizes:
nix path-info --recursive --size --closure-size --human-readable "$PKG"

# JSON (great for scripting / jq):
nix path-info --recursive --size --closure-size --json "$PKG" | jq .

# Just your top-level path (no recursion) with size:
nix path-info --size --closure-size "$PKG"   

# Full transitive closure (everything your package depends on):
nix-store --query --requisites "$PKG"

# Direct dependencies only (immediate children):
nix-store --query --references "$PKG"

# Who depends on your package (likely just your profile/result):
nix-store --query --referrers "$PKG"

# Bonus: who depends on glibc (to see how shared it is):
nix-store --query --referrers "$(nix path-info 'nixpkgs#glibc')"   

# All GC roots on your system:
sudo nix-store --gc --print-roots

# What would be deleted (dry run):
sudo nix-store --gc --print-dead | head -20   

# System (NixOS):
sudo nix-env --list-generations --profile /nix/var/nix/profiles/system

# User profile (nix-env style):
nix-env --list-generations --profile ~/.local/state/nix/profiles/profile

# Home Manager (if installed):
home-manager generations

# See the actual symlinks:
ls -la /nix/var/nix/profiles/
ls -la ~/.local/state/nix/profiles/   

# Five biggest paths in your entire store:
nix path-info --all --size --human-readable | sort -k2,2hr | head -5
