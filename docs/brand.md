# brand

![brand overview](brand/overview.webp)

## 概念

標語：**Keep the roll.** — 按住 Shift 連續製作，洗到目標就停下。

標誌由停止標誌的八角形與切割寶石（通貨）組成，寶石冠部與亭部之間的縫是「停止線」。所有斜邊皆為 45°。

## 色彩

| 名稱 | 色碼 | 用途 |
| --- | --- | --- |
| Obsidian | `#0E0D0C` | 底色 |
| Ember | `#E8A33A` | 主色：標誌、開關、匹配狀態 |
| Seal | `#C4472F` | 僅用於錯誤 |
| Ash | `#26221E` | 次要底色 |
| Bone | `#EFE7D8` | 文字、淺色底 |

## 字體

Inter Display（Wordmark、標題）、Menlo（pattern、標籤、CLI）。App 不內嵌字型，改用系統字型與 gpui-component 的等寬字型。

## App 主題

`crates/pcb-app/themes/ember.json` 以上述色彩定義淺色（Bone 底）與深色（Obsidian 底）主題。

## 檔案

| 檔案 | 內容 |
| --- | --- |
| `docs/brand/mark.svg` | 標誌，幾何的唯一來源；App 標題列直接引用 |
| `docs/brand/logo.svg` | 標誌 + Wordmark（深色底，文字需安裝 Inter Display） |
| `crates/pcb-app/resources/icons/icon.svg` | App Icon 原稿（macOS 1024 格線） |
| `crates/pcb-app/resources/icons/*.png` `icon.icns` `icon.ico` | 打包用圖示，由原稿產生 |
| `docs/brand/overview.svg` `overview.webp` | 品牌總覽，由 `scripts/brand-overview.py` 產生 |
| `docs/brand/hero.svg` `hero.webp` | README 橫幅，由 `scripts/brand-hero.py` 產生 |
| `docs/brand/app.png` | 橫幅用的 App 截圖，由 `scripts/app-screenshot.sh` 產生 |

`scripts/brand.py` 為各圖共用的色彩、字體與元件。

修改 `mark.svg` 後需同步 `logo.svg` 與 `icon.svg` 的路徑，再重新產生點陣檔：

```sh
scripts/render-brand.sh   # 需要 python3、rsvg-convert、ImageMagick、iconutil（macOS）
```

App 介面改變後重拍截圖再執行上面的指令。需在 macOS 深色模式下執行，終端機需有「螢幕錄製」與「輔助使用」權限：

```sh
scripts/app-screenshot.sh
```
