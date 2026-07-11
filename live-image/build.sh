#!/bin/sh
set -eu

cd "$(dirname "$0")"
rm -rf .build
mkdir -p .build/config/includes.chroot/usr/local/sbin
cp -R config/package-lists .build/config/
cp -R config/includes.chroot/. .build/config/includes.chroot/
cp -R config/hooks .build/config/
cp ../target/x86_64-unknown-linux-musl/release/okemo-account-setup .build/config/includes.chroot/usr/local/sbin/
cp ../target/x86_64-unknown-linux-musl/release/okemo-installer .build/config/includes.chroot/usr/local/sbin/
cp auto/config .build/configure

cd .build
sh ./configure
lb build
mkdir -p ../../out
cp live-image-amd64.hybrid.iso ../../out/okemodos-0.1-amd64.iso
