# OkemoDOS

OkemoDOS is a terminal-first Linux distribution based on Debian Stable. It targets 64-bit Intel and AMD computers, boots as a live ISO or USB, and retains native access to Debian packages through `apt`.

The current 0.1 development image establishes the distribution build, hardware firmware, networking, OkemoDOS identity, and terminal experience. It includes a temporary live-account wizard and a non-destructive preview of the custom installer.

## Current scope

- Debian 13 `trixie` base
- Hybrid x86-64 ISO for legacy BIOS and UEFI
- Debian-signed Secure Boot packages
- Common Wi-Fi, CPU, GPU, storage, and peripheral firmware
- Terminal-only environment with NetworkManager and practical command-line tools
- Temporary user-selected live credentials on every boot
- Native Debian repositories and `apt`
- Rust-based OkemoDOS system utilities
- Disposable live sessions with no persistence

The installer currently discovers disks and reports that installation is disabled. It does not partition or modify any disk yet.

## Build requirements

- Docker with Compose support
- A Linux Docker engine capable of privileged containers
- At least 20 GB of free disk space

Docker Desktop must use its Linux container engine. The image build needs privileged mode because Debian `live-build` mounts filesystems while assembling the ISO.

## Build the ISO

```sh
docker compose build image
docker compose run --rm image
```

The result is written to `out/okemodos-0.1-amd64.iso`.

## Boot and use

Write the hybrid ISO directly to a USB drive or attach it to a virtual machine. At boot, OkemoDOS asks for a temporary username and password, then presents the normal terminal login. The temporary account has passwordless `sudo` for the live session.

Use `nmtui` to configure a network connection and use `apt` normally:

```sh
sudo apt update
sudo apt install neofetch
```

Preview the custom installer with:

```sh
sudo okemo-installer
```

## Development

Rust tools can be tested independently when a Rust 1.88 toolchain is installed:

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
```

GitHub Actions runs these checks and builds the ISO on every pull request and push to `main`.
