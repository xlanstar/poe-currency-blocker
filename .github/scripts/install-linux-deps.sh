#!/usr/bin/env bash
# System libraries required by gpui-fast and monio (X11 input hook) on Linux
set -euo pipefail

sudo apt-get update
sudo apt-get install -y \
  libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libx11-xcb-dev libxcb1-dev \
  libfontconfig-dev libfreetype-dev libzstd-dev libvulkan1 libasound2-dev \
  libxi-dev libxtst-dev
