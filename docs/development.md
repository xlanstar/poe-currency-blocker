# development

## 環境

- Rust：版本由 `rust-toolchain.toml` 固定，安裝 rustup 即可。
- Linux：需安裝 gpui-fast 的系統依賴，見 `.github/scripts/install-linux-deps.sh`。

## 指令

```sh
cargo run -p pcb -- <pattern>   # CLI
cargo run -p pcb-app            # 桌面 App
cargo test --workspace
cargo clippy --workspace --all-targets
cargo fmt --all
```

CI（`.github/workflows/ci.yml`）會以 warnings 視為錯誤執行上述檢查。打包與發布見 [release.md](release.md)。

## 慣例

- 架構與分層見 [architecture.md](architecture.md)。
- Lint 規則見根目錄 `Cargo.toml` 的 `[workspace.lints]`；個別例外用 `#[expect(lint, reason = "...")]`。
- 程式碼（識別字、註解、錯誤訊息）用英文；文件用繁體中文。
- 新增依賴先加到根目錄 `[workspace.dependencies]`，成員再以 `workspace = true` 引用。

## i18n

App 介面文字以 [rust-i18n](https://github.com/longbridge/rust-i18n) 管理，語系檔為 `crates/pcb-app/locales/<locale>.yml`（`en.yml` 為 fallback），程式只經由 `crates/pcb-app/src/i18n.rs` 取用。支援的語言同遊戲客戶端，檔名用語言代碼（中文用地區 `zh-TW`、`zh-CN`）。

新增語言：複製 `en.yml` 並翻譯，`language.name` 填該語言的自稱。缺少的 key 會用 `en.yml`；`pattern.placeholder` 是遊戲內的詞綴名稱，不確定該語言客戶端的譯名時就省略。
