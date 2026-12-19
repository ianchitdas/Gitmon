# GitMon

Hatch a pixelated digital creature that evolves with your GitHub coding journey. Built in Rust as a native desktop app (`eframe` / `egui`) with a soft pastel green arcade aesthetic.

## Features

- **GitHub-Powered Hatching**: Paste any GitHub profile link (e.g. `https://github.com/rust-lang`), repository link (`https://github.com/user/repo`), or `@username` handle.
- **Language-Based Species**: Different programming languages hatch different pixel-art creatures:
  - **Rust** → `Ferrisaur`
  - **Python / Jupyter** → `Pytholing`
  - **JavaScript / TypeScript / Vue / Svelte** → `Nodepuff`
  - **Go** → `Gophin`
  - **C / C++ / Assembly / Zig** → `Segmantis`
  - **Java / Kotlin / Scala / C#** → `Javalisk`
  - **Ruby / Elixir** → `Rubygem`
  - **HTML / CSS / SCSS** → `Pixeltail`
  - **Swift / Dart / Objective-C** → `Swiftraptor`
  - **Shell / Other** → `Shellpod`
- **4 Evolution Stages**: Creatures earn XP from public repos, stars, followers, account age, and language diversity, evolving through **Sproutling → Adept → Elder → Apex** (plus **Shiny** variants).
- **Trade with Other Developers**:
  - **Trade Plaza**: Swap 1-for-1 with other developers' creatures (`+150` Trade XP).
  - **P2P Trade Codes**: Export any creature as a checksummed `GITMON1:...` code to share with friends, or import theirs.
- **Local Persistence**: Automatically saves your collection, active companion, and trade history to `gitmon_save.json`.

## Running

```bash
cargo run --release
```

To run tests:

```bash
cargo test
```

### Optional: GitHub API Token

Unauthenticated GitHub API requests are rate-limited to 60 requests/hour. You can raise this limit by setting `GITHUB_TOKEN` before launching:

```powershell
$env:GITHUB_TOKEN="ghp_your_token_here"
cargo run --release
```
