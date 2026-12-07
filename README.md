<p align="center"><img src="docs/brand/mark.svg" width="96" alt=""></p>

# poe-currency-blocker

Path of Exile 製作點擊保護。按住 Shift 連續點擊通貨製作時，自動複製物品文字比對 [pattern](docs/pattern.md)，一旦匹配就阻擋點擊，避免多點一次洗掉目標詞綴。運作方式見 [docs/guard.md](docs/guard.md)。

| 介面 | 執行檔 | 文件 |
| --- | --- | --- |
| CLI | `pcb` | [docs/cli.md](docs/cli.md) |
| 桌面 App | `pcb-app` | [docs/app.md](docs/app.md) |

## 安裝

安裝檔同時包含 App 與 CLI。

```sh
# macOS
brew install --cask xlanstar/tap/poe-currency-blocker
```

Windows（`-setup.exe`）與 Linux（`.deb`、`.AppImage`）請從 [GitHub Releases](https://github.com/xlanstar/poe-currency-blocker/releases) 下載。

## 開發

見 [docs/development.md](docs/development.md)。

## License

[MIT](LICENSE)
