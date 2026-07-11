FROM rust:1.88-bookworm AS tools

WORKDIR /workspace
RUN rustup target add x86_64-unknown-linux-musl
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
RUN cargo test --workspace --locked
RUN cargo build --workspace --release --locked --target x86_64-unknown-linux-musl

FROM debian:trixie-slim AS image

ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update && apt-get install --yes --no-install-recommends \
    ca-certificates \
    live-build \
    xorriso \
    isolinux \
    syslinux-common \
    grub-pc-bin \
    grub-efi-amd64-bin \
    grub-efi-amd64-signed \
    shim-signed \
    dosfstools \
    mtools \
    squashfs-tools \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /workspace
COPY --from=tools /workspace/target ./target
COPY live-image ./live-image
RUN chmod +x live-image/auto/config live-image/build.sh live-image/config/hooks/live/0100-okemodos.hook.chroot

ENTRYPOINT ["sh", "live-image/build.sh"]
