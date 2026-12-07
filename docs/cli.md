# cli

## 用法

```sh
pcb <PATTERN>...
```

多個參數以空白接起後視為一個 pattern，語法見 [pattern.md](pattern.md)。

```sh
pcb "放大的|野蠻人的" "放大的|著迷的" "野蠻人的|著迷的"
pcb '"放大的|野蠻人的" "!著迷的"'   # 從遊戲貼上：整串用單引號包住
```

shell 會吃掉引號，pattern 含 `"` 或 `!` 時請用單引號包住。

持續保護直到 `Ctrl+C`，每次檢查結果輸出到終端機。流程與權限見 [guard.md](guard.md)，完整參數見 `pcb --help`。
