# 🧹 Janitor (Rust)

A high-performance, resource-efficient background daemon for automated file organization and system cleanup, built with **Rust**.

![Rust](https://img.shields.io/badge/built_with-Rust-dca282.svg)
![Platform](https://img.shields.io/badge/platform-Windows-0078D6.svg)
![License](https://img.shields.io/badge/license-GPL-green.svg)

## 📖 Overview

**Janitor** is designed to solve digital clutter without consuming system resources. Unlike heavy Electron-based tools or interpreted scripts (Python/JS), Janitor compiles to a native binary with zero runtime dependencies.

It runs silently in the background, monitoring critical directories (Downloads, Desktop, Pictures, Temp) to organize files into semantic categories and enforce retention policies for temporary files.

## 🚀 Key Features

- **📂 Smart Organization:** Automatically moves files into logical subfolders (`Docs`, `Images`, `Dev`, `ISOs`, etc.) based on a highly configurable `HashMap` rule set.
- **🛡️ Active Download Protection:** Smart detection of partial downloads (e.g., `.crdownload`, `.part`, `.tmp`) to prevent race conditions during file transfers.
- **⏱️ Retention Policy:**
  - **Screenshots:** Automatically deletes images older than 7 days.
  - **Temp Files:** Aggressively cleans `%TEMP%` directory for files older than 24 hours (respecting Windows file locks).
- **🔔 Native Notifications:** Uses Windows Toast Notifications to alert the user only when significant actions occur.
- **⚡ Zero-Cost Abstractions:** Uses `std::thread::sleep` for a polling mechanism that results in **~0% CPU usage** while idle.
- **🔒 Safety First:** Built with Rust's memory safety guarantees. Handles permission errors and file locks gracefully without crashing.

## 🏗️ Architecture

The project follows a modular "System Tool" architecture, separating data definitions from operational logic.

```text
src/
├── main.rs      # Entry point, configuration, and event loop orchestration.
├── models.rs    # Data structures (File, Folder) and low-level FS operations.
└── ops.rs       # High-level logic (Organization rules, cleaning policies).
```

## Installation & Usage

**Prerequisites** [Rust Toolchain](https://rust-lang.org/tools/install/)

### Build from Source

1. Clone the repository

```bash
git clone https://github.com/nikolasribeiro/janitor.git
cd janitor
```

2. Build for production (Optimized release):

```bash
cargo build --release
```

3. The executable will be located at `target/release/janitor.exe.`
