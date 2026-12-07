#!/usr/bin/env bash
# Usage: GPG_PRIVATE_KEY=... build-linux-repos.sh <dist> <site>
# Builds the signed APT and Flatpak repositories from dist/*.deb and dist/*.flatpak into <site>.
set -euo pipefail

dist=$(realpath "$1") site=$2
url=https://xlanstar.github.io/poe-currency-blocker

GNUPGHOME=$(mktemp -d)
export GNUPGHOME
gpg --batch --import <<<"$GPG_PRIVATE_KEY"
key=$(gpg --list-secret-keys --with-colons | awk -F: '$1 == "fpr" { print $10; exit }')

mkdir -p "$site/apt/pool"
site=$(realpath "$site")
gpg --export "$key" >"$site/poe-currency-blocker.gpg"

cd "$site/apt"
for deb in "$dist"/*.deb; do
  cp "$deb" "pool/$(dpkg-deb -f "$deb" Package)_$(dpkg-deb -f "$deb" Version)_$(dpkg-deb -f "$deb" Architecture).deb"
done
for arch in amd64 arm64; do
  mkdir -p "dists/stable/main/binary-$arch"
  apt-ftparchive --arch "$arch" packages pool >"dists/stable/main/binary-$arch/Packages"
  gzip -9k "dists/stable/main/binary-$arch/Packages"
done
apt-ftparchive \
  -o APT::FTPArchive::Release::Origin=poe-currency-blocker \
  -o APT::FTPArchive::Release::Suite=stable \
  -o APT::FTPArchive::Release::Codename=stable \
  -o APT::FTPArchive::Release::Architectures="amd64 arm64" \
  -o APT::FTPArchive::Release::Components=main \
  release dists/stable >dists/stable/Release
gpg --batch --yes -u "$key" --clearsign -o dists/stable/InRelease dists/stable/Release
gpg --batch --yes -u "$key" -abs -o dists/stable/Release.gpg dists/stable/Release

cd "$site"
ostree init --mode=archive-z2 --repo=flatpak
for bundle in "$dist"/*.flatpak; do
  flatpak build-import-bundle --gpg-sign="$key" --gpg-homedir="$GNUPGHOME" flatpak "$bundle"
done
flatpak build-update-repo --gpg-sign="$key" --gpg-homedir="$GNUPGHOME" --generate-static-deltas --prune flatpak
cat >poe-currency-blocker.flatpakref <<EOF
[Flatpak Ref]
Name=io.github.xlanstar.poe-currency-blocker
Branch=stable
Title=POE Currency Blocker
Url=$url/flatpak
RuntimeRepo=https://dl.flathub.org/repo/flathub.flatpakrepo
IsRuntime=false
GPGKey=$(base64 -w0 poe-currency-blocker.gpg)
EOF
