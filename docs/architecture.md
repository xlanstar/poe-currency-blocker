# architecture

## Workspace

```
crates/
├── pcb-core/   核心邏輯 library，不含 UI
├── pcb-cli/    CLI，執行檔 `pcb`
└── pcb-app/    gpui-fast 桌面 App，執行檔 `pcb-app`
```

依賴方向只能是 `pcb-cli` / `pcb-app` → `pcb-core`，兩個介面之間不得互相依賴。

## 職責

| Crate | 負責 | 不負責 |
| --- | --- | --- |
| `pcb-core` | Pattern 匹配、點擊保護 | 參數解析、UI |
| `pcb-cli` | 參數解析、終端輸出 | 業務邏輯 |
| `pcb-app` | 視窗、設定介面 | 業務邏輯 |

`pcb-core` 模組：

| 模組 | 負責 |
| --- | --- |
| `matcher` | Pattern 解析與匹配 |
| `guard` | 點擊保護狀態機，不含 OS 互動 |
| `item` | 模擬複製並從剪貼簿讀取物品文字（`arboard`） |
| `simulate` | 模擬複製鍵與點擊，保留使用者按住的 Shift（`monio`；macOS 用 `objc2-core-graphics`） |
| `session` | 全域輸入 hook（`monio`），判斷檢查結果並串接上述模組，對外提供 `Session` |

## 原則

- 介面層只做輸入轉換與呈現，可共用的邏輯一律放進 `pcb-core`。
- 外部輸入在邊界解析成型別（例如 `Matcher`），之後不再重複驗證。
- `pcb-core` 的流程判斷與 OS 互動分離，讓判斷邏輯可單元測試。
- 共用依賴版本、lint、profile 統一定義在根目錄 `Cargo.toml`，成員以 `workspace = true` 繼承。
