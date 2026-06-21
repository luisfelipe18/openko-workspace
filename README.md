# OpenKO Launcher

## Overview

The OpenKO Launcher is a modern, lightweight, and cross-platform replacement for the original Knight Online MFC launcher. Developed in Rust using the `egui` framework, it aims to seamlessly handle network communications, patch downloads, anti-cheat stub execution, and game launch while keeping resource utilization to a minimum.

## Architecture

The project consists of several core modules:

- **Main UI (egui)**: An immediate mode graphical interface that mimics the original launcher's aesthetic while providing a modern backend. It renders the background, status indicators, dynamic buttons, and a settings menu.
- **Network Protocol (TCP)**: A custom binary TCP client (`network.rs`) designed to communicate with the login server. It negotiates the version handshake using the proprietary `0xAA 0x55` header framing to fetch the latest server patch version.
- **FTP Client**: A reliable file transfer implementation (`ftp_client.rs`) utilizing `suppaftp` over a blocking thread pool to download required updates (`patchXXXX.zip`) securely.
- **Extractor**: A ZIP extraction utility (`extractor.rs`) to decompress game patches directly into the local game folder upon successful download.
- **Config Management**: Centralizes all launcher state and game graphics options in a single declarative `config.yaml` using `serde`.
- **Option Manager**: Maintains backwards compatibility with the legacy C++ client by dynamically generating an `Option.ini` file in the working directory precisely before the `KnightOnline` executable is launched.

## Configuration

All configuration is centralized inside `config.yaml`. The launcher will generate this file if it does not exist.

### Network Settings
The `server` block specifies the IP address, port for the TCP version check, and the directory path for FTP patch downloads.

```yaml
server:
  host: 127.0.0.1
  port: 15100
  ftp_path: /
```

### Game Options
To maintain a clean directory, the launcher does not permanently store the legacy `Option.ini`. Instead, user preferences from the launcher UI are saved into the `options` block of `config.yaml`. 

```yaml
options:
  view_width: 1024
  view_height: 768
  use_shadow: 1
  # Additional parameters...
```
When the user clicks "START", the launcher translates these settings into standard INI format and generates a temporary `Option.ini` file for the legacy executable.

## Build Instructions

Ensure you have the latest stable version of Rust and Cargo installed.

```bash
cd openko-workspace/launcher
cargo build --release
```

The resulting binary will be located in `target/release/launcher`.

## Error Handling

Network connection errors, including FTP rejections (e.g., `os error 61`), are caught and handled gracefully by the asynchronous background thread, projecting user-friendly messages directly onto the UI status label. Complete technical error traces are provided via tooltip hover interactions over the error status.
