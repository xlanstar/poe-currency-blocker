# app

桌面 App，執行檔 `pcb-app`，以 [gpui-fast](https://github.com/longbridge/gpui-fast) 與 [gpui-component](https://github.com/longbridge/gpui-kit) 開發。外觀跟隨系統淺色／深色模式，主題見 [brand.md](brand.md#app-主題)。

| 區塊 | 用途 |
| --- | --- |
| Pattern | 輸入 [pattern](pattern.md)，右側開關啟動保護；保護中編輯會自動關閉 |
| Recent | 最近 10 個啟動過保護的 pattern，點擊套用（保護中直接切換）；滑鼠移上去可加入 Favorite（置頂）或移除 |
| Footer | 檢查結果或錯誤；語言選單（同遊戲客戶端支援的語言），未選擇前跟隨系統語系，不支援時用英文 |

保護流程與權限見 [guard.md](guard.md)。

## 設定檔

位於系統設定目錄（macOS `~/Library/Application Support`、Linux `~/.config`、Windows `%APPDATA%`）下的 `poe-currency-blocker/`：

| 檔案 | 內容 |
| --- | --- |
| `recent.txt`、`favorites.txt` | 一行一個 pattern |
| `language.txt` | 選擇的語系 |
