# release

以 [cargo-packager](https://github.com/crabnebula-dev/cargo-packager) 打包，GitHub Actions 發布到 GitHub Releases，並更新各[安裝管道](#安裝管道)。

| 檔案 | 用途 |
| --- | --- |
| `crates/pcb-app/Cargo.toml` `[package.metadata.packager]` | 打包設定，`pcb-app` 與 `pcb` 同一安裝檔 |
| `crates/pcb-app/resources/icons/` | App 圖示，見 [brand.md](brand.md) |
| `.github/workflows/release.yml` | 推送 `v*` tag 觸發：打包 → 建立 Release → 更新安裝管道 |
| `.github/homebrew/poe-currency-blocker.rb` | Cask 範本 |
| `.github/aur/PKGBUILD` | AUR 範本 |
| `.github/flatpak/io.github.xlanstar.poe-currency-blocker.yml` | Flatpak manifest 範本，打包 `.deb` 內容 |
| `.github/scripts/render-template.sh` | 代入範本中的 `@...@` |
| `.github/scripts/build-linux-repos.sh` | 產生簽章的 APT 與 Flatpak repo |

## 產物

| 平台 | 格式 |
| --- | --- |
| macOS（aarch64、x86_64） | `.dmg`（Cask 使用） |
| Windows（x86_64） | NSIS `-setup.exe` |
| Linux（x86_64、aarch64） | `.deb`、`.AppImage` |

檔名為 `poe-currency-blocker-<os>-<arch>.<ext>`（如 `poe-currency-blocker-linux-x86_64.deb`），另附 `SHA256SUMS`。

## 安裝管道

使用者指令見 [README](../README.md#安裝)。

| 管道 | 發布位置 |
| --- | --- |
| Homebrew Cask | `xlanstar/homebrew-tap` 的 `Casks/poe-currency-blocker.rb` |
| AUR | [`poe-currency-blocker-bin`](https://aur.archlinux.org/packages/poe-currency-blocker-bin) |
| APT | GitHub Pages `https://xlanstar.github.io/poe-currency-blocker/apt` |
| Flatpak | GitHub Pages `https://xlanstar.github.io/poe-currency-blocker/flatpak`，runtime 來自 Flathub |

GitHub Pages 每次發布整站重建，只保留最新版本。`github-pages` environment 需允許 `v*` tag 部署。APT 與 Flatpak repo 以同一把 GPG key 簽章，公鑰在 `https://xlanstar.github.io/poe-currency-blocker/poe-currency-blocker.gpg`；換 key 會讓既有使用者無法更新。

## macOS 簽章與公證

以 `[package.metadata.packager.macos] signing-identity` 的 Developer ID 簽章，再用 App Store Connect API key 公證並 staple `.app`（`.dmg` 只簽章）。本機打包使用 keychain 中的同名憑證，未設 `APPLE_API_*` 時略過公證。

## Secrets

| Secret | 內容 |
| --- | --- |
| `HOMEBREW_TAP_TOKEN` | 可寫入 `xlanstar/homebrew-tap` 的 personal access token |
| `APPLE_CERTIFICATE` | Developer ID Application 憑證（含私鑰）`.p12` 的 base64 |
| `APPLE_CERTIFICATE_PASSWORD` | 上述 `.p12` 的密碼 |
| `APPLE_API_KEY` | App Store Connect API Key ID |
| `APPLE_API_ISSUER` | App Store Connect API Issuer ID |
| `APPLE_API_PRIVATE_KEY` | API key 的 `.p8` 內容 |
| `AUR_SSH_PRIVATE_KEY` | 已加入 AUR 帳號的 SSH 私鑰 |
| `REPO_GPG_PRIVATE_KEY` | APT 與 Flatpak repo 簽章用的 GPG 私鑰（armored、無密碼），base64 後備份於維護者 macOS keychain 的 `xlanstar.poe-currency-blocker.repo-gpg-key` |

## 發布

1. 更新根目錄 `Cargo.toml` 的 `[workspace.package] version`。
2. 將 `CHANGELOG.md` 的 `## Unreleased` 移到 `## [<version>] - <YYYY-MM-DD>`，該段即 release notes。
3. 本機確認可打包：`cargo packager --release -p pcb-app`（產物在 `target/packager/`）。
4. Commit 後推送與 crate 版本一致的 tag：

   ```sh
   git tag v<version>
   git push origin main v<version>
   ```

Tag 含 `-`（如 `v0.2.0-rc.1`）視為預發布，不更新安裝管道。
