<div align="center">
  <img src="assets/gitmon_icon.png" alt="GitMon Icon" width="96" height="96" />
  <h1>GitMon</h1>
  <p><strong>Hatch a pixelated digital companion that grows and evolves with your GitHub commits.</strong></p>

  <p>
    <img src="https://img.shields.io/badge/Built%20with-Rust-dea584?style=for-the-badge&logo=rust&logoColor=white" alt="Built with Rust" />
    <img src="https://img.shields.io/badge/UI-eframe%20%2F%20egui-7ad09b?style=for-the-badge" alt="eframe egui" />
    <img src="https://img.shields.io/badge/Platform-Windows%20Desktop-8ecae6?style=for-the-badge&logo=windows&logoColor=white" alt="Windows Desktop" />
    <img src="https://img.shields.io/badge/Evolutions-10%20Stages-f4a2b8?style=for-the-badge" alt="10 Evolution Stages" />
    <a href="../../releases">
      <img src="https://img.shields.io/badge/Download-Latest%20Release-4c9868?style=for-the-badge&logo=github" alt="Download Latest Release" />
    </a>
  </p>
</div>

<p align="center">
  <img src="images/UI.png" alt="GitMon Desktop App Screenshot" width="820" />
</p>

---

## Download

Grab the latest pre-built Windows executable from the **[Releases](../../releases)** page — no Rust toolchain or terminal required. Just download and double-click `gitmon.exe` to launch.

---

## Features

- **GitHub-Powered Growth**: Paste your GitHub profile URL (e.g. `https://github.com/octocat`) or `@username` to pull your public commits, repositories, stars, followers, and account age.
- **10 Evolution Stages**: Watch your GitMon grow through 10 unique pixel-art forms as you commit more code. Unearned stages appear as locked silhouettes showing the XP required to unlock them.
- **Name Your GitMon**: Give your companion a custom name when hatching or rename it anytime.
- **4 Pastel Themes**: Switch between **Mint**, **Cream**, **Blossom**, and **Night** themes tailored to GitMon's palette.
- **8-Bit Arcade SFX**: Built-in pure-Rust chiptune sound effects for hatching, syncing, evolving, and UI clicks, with a quick **SFX: ON / OFF** toggle.
- **Responsive Desktop UI**: Adapts smoothly from compact windows to fullscreen with zero console window.
- **Local Save**: Automatically persists your GitMon, theme, and sound preference to `gitmon_save.json`.

---

## Evolution Stages

| Stage | Form | XP Required |
| :---: | :--- | :---: |
| 1 | **Egg** | `0 XP` |
| 2 | **Hatchling** | `20 XP` |
| 3 | **Child** | `150 XP` |
| 4 | **Young** | `400 XP` |
| 5 | **Adolescent** | `800 XP` |
| 6 | **Adult** | `1,400 XP` |
| 7 | **Advanced** | `2,200 XP` |
| 8 | **Elite** | `3,300 XP` |
| 9 | **Legendary** | `4,800 XP` |
| 10 | **Ultimate** | `7,000 XP` |

> **How XP is earned**: `1 XP` per commit (up to `5,000`, then `1 XP` per `5` commits), plus small bonuses for public repositories, stars, followers, and account age.

---

## Build from Source

Requires [Rust](https://www.rust-lang.org/tools/install) (Edition 2021).

```bash
# Run in release mode
cargo run --release

# Run unit tests
cargo test
```

### Optional: Higher GitHub API Rate Limit

Unauthenticated GitHub API requests are limited to 60 requests/hour. Set `GITHUB_TOKEN` before launching to increase the limit:

```powershell
$env:GITHUB_TOKEN="ghp_your_token_here"
cargo run --release
```
