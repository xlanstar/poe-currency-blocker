<p align="center"><img src="docs/brand/mark.svg" width="96" alt=""></p>

# poe-currency-blocker

Path of Exile 製作點擊保護。按住 Shift 連續點擊通貨製作時，自動複製物品文字比對 [pattern](docs/pattern.md)，一旦匹配就阻擋點擊，避免多點一次洗掉目標詞綴。運作方式見 [docs/guard.md](docs/guard.md)。

## 安裝

安裝檔同時包含 App 與 CLI。

### macOS

```sh
brew install --cask xlanstar/tap/poe-currency-blocker
```

### Windows

Windows（`-setup.exe`）請從 [GitHub Releases](https://github.com/xlanstar/poe-currency-blocker/releases) 下載。

### Linux

僅支援 X11，見 [docs/guard.md](docs/guard.md#平台需求)。安裝後隨套件管理員更新（`apt upgrade`、`yay -Syu`、`flatpak update`）。

Debian / Ubuntu：

```sh
curl -fsSL https://xlanstar.github.io/poe-currency-blocker/poe-currency-blocker.gpg | sudo tee /usr/share/keyrings/poe-currency-blocker.gpg > /dev/null
echo "deb [signed-by=/usr/share/keyrings/poe-currency-blocker.gpg] https://xlanstar.github.io/poe-currency-blocker/apt stable main" | sudo tee /etc/apt/sources.list.d/poe-currency-blocker.list
sudo apt update && sudo apt install poe-currency-blocker
```

Arch Linux（AUR）：

```sh
yay -S poe-currency-blocker-bin
```

Flatpak（CLI 為 `flatpak run --command=pcb io.github.xlanstar.poe-currency-blocker`）：

```sh
flatpak install --user https://xlanstar.github.io/poe-currency-blocker/poe-currency-blocker.flatpakref
```

`.AppImage` 請從 [GitHub Releases](https://github.com/xlanstar/poe-currency-blocker/releases) 下載。

## 開發

見 [docs/development.md](docs/development.md)。

## License

[MIT](LICENSE)
