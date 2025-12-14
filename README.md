# 🧹 Janitor (Rust)

A high-performance, resource-efficient background daemon for automated file organization and system cleanup, built with **Rust**.

![Rust](https://img.shields.io/badge/built_with-Rust-dca282.svg)
![Platform](https://img.shields.io/badge/platform-Linux-0078D6.svg)
![License](https://img.shields.io/badge/license-GPL-green.svg)

## 📖 Overview

**Janitor** is designed to solve digital clutter without consuming system resources. Unlike heavy Electron-based tools or interpreted scripts (Python/JS), Janitor compiles to a native binary with zero runtime dependencies.

It runs silently in the background, monitoring critical directories (Downloads, Desktop, Pictures, Temp) to organize files into semantic categories and enforce retention policies for temporary files.

## 🚀 Key Features

- **📂 Smart Organization:** Automatically moves files into logical subfolders (`Docs`, `Images`, `Dev`, `ISOs`, etc.) based on a highly configurable `HashMap` rule set.
- **🛡️ Active Download Protection:** Smart detection of partial downloads (e.g., `.crdownload`, `.part`, `.tmp`) to prevent race conditions during file transfers.
- **⏱️ Retention Policy:**
  - **Screenshots:** Automatically deletes images older than 7 days.
  - **Temp Files:** Aggressively cleans system temporary directories (`/tmp` on Linux, `%TEMP%` on Windows) for files older than 24 hours.
- **🔔 Native Notifications:** Uses native desktop APIs (freedesktop.org on Linux, Toast on Windows) to alert the user only when significant actions occur.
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

### Prerequisites
- [Rust Toolchain](https://rust-lang.org/tools/install/) (Cargo & rustc)
- **Linux (Fedora/RHEL):** Ensure development tools are installed for linking:
  ```bash
  sudo dnf groupinstall "Development Tools"
  # Depending on your notification crate, you might need dbus dev libs:
  sudo dnf install dbus-devel
  ```

### 1. Build from Source

Clone the repository and build specifically for release mode to ensure maximum optimization:

```bash
git clone https://github.com/nikolasribeiro/janitor.git
cd janitor
cargo build --release
```

### 2. Linux Integration (Fedora 43 / systemd)

To run Janitor as a proper user daemon (automatically starting on login and restarting on failure), we use a **systemd user unit**.

#### Step A: Install the Binary
Move the compiled binary to your local bin directory (ensure this path is in your `$PATH`):

```bash
mkdir -p ~/.local/bin
cp target/release/janitor ~/.local/bin/
```

#### Step B: Create Service Unit
Create the service definition file:

```bash
mkdir -p ~/.config/systemd/user/
nano ~/.config/systemd/user/janitor.service
```

Paste the following configuration:

```ini
[Unit]
Description=Janitor Daemon - Automated File Organizer
Documentation=https://github.com/nikolasribeiro/janitor
After=network.target

[Service]
Type=simple
ExecStart=%h/.local/bin/janitor
Restart=on-failure
RestartSec=5s
# Resource limits (optional protection)
MemoryMax=100M
CPUQuota=10%

[Install]
WantedBy=default.target
```

*Note: `%h` in the unit file automatically resolves to your home directory.*

#### Step C: Enable & Start
Reload the daemon to recognize the new file, enable it to start on login, and start it immediately:

```bash
systemctl --user daemon-reload
systemctl --user enable --now janitor
```

### 3. Verification

Check the status of the service and view live logs:

```bash
# Check status
systemctl --user status janitor

# Follow logs in real-time
journalctl --user -u janitor -f
```