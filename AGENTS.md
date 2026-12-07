# poe-currency-blocker

POE 製作點擊保護的程式，提供以 gpui-fast UI 框架開發的桌面 App 以及 CLI 工具用戶。可以自訂 pattern（同遊戲內搜尋語法），並在 Shift 連續點擊製作時，自動複製並檢查是否匹配，若匹配則阻擋用戶繼續點擊製作，直到放開 Shift。

## Rules

- 先讀相關[文件](#documentations)跟[技能](.agents/skills/)，並遵循他們
- 盡可能重複用程式碼
- 文件跟註解必須簡潔，並且優先引用，不要重複寫，避免飄移問題
- 必須可讀性高，能不寫註解就不寫
- 必須高可擴展性與可維護性，但不要多做功能
- 所有改動後必須要同步更新文件

## Documentations

- `README.md`: 使用者入口（簡介、安裝）
- `docs/architecture.md`: Workspace 分層與 crate 職責
- `docs/development.md`: 開發環境、指令、慣例
- `docs/pattern.md`: Pattern 語法
- `docs/guard.md`: 點擊保護流程與平台需求
- `docs/cli.md`: CLI 用法
- `docs/app.md`: 桌面 App 用法
- `docs/brand.md`: Logo、App Icon 與品牌規範
- `docs/release.md`: 打包與發布流程（cargo-packager、GitHub Releases、Homebrew Cask）
- `CHANGELOG.md`: 版本變更紀錄
