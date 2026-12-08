# Changelog

格式遵循 [Keep a Changelog](https://keepachangelog.com/zh-TW/1.1.0/)，版本遵循 [Semantic Versioning](https://semver.org/lang/zh-TW/)。

## Unreleased

## [0.1.2] - 2026-12-08

### Changed

- README 頂部改為含 App 截圖的品牌橫幅，見 `docs/brand.md`。

## [0.1.1] - 2026-12-08

### Added

- Linux 可用 APT、Flatpak 指令安裝並隨套件管理員更新，見 `README.md`。

### Changed

- App 名稱改為 POE Currency Blocker（macOS `POE Currency Blocker.app`）。
- 安裝檔改名為 `poe-currency-blocker-<os>-<arch>.<ext>`，見 `docs/release.md`。

### Fixed

- `.deb` 套件名稱由 `po-e-currency-blocker` 改為 `poe-currency-blocker`，並補齊系統依賴；已安裝 0.1.0 `.deb` 者請先 `sudo apt remove po-e-currency-blocker`。

## [0.1.0] - 2026-12-07

### Added

- 點擊保護：Shift 點擊製作時比對 pattern，匹配則阻擋直到放開 Shift，見 `docs/guard.md`。
- Pattern 支援遊戲內搜尋語法，見 `docs/pattern.md`。
- CLI `pcb`，見 `docs/cli.md`。
- 桌面 App `pcb-app`：保護開關、Recent / Favorite、語言選單，見 `docs/app.md`。
- App 介面翻譯：繁體中文、简体中文、日本語、한국어、Deutsch、Français、Español、Português (Brasil)、Русский、ไทย。
- Logo、App Icon 與 App 主題，見 `docs/brand.md`。
