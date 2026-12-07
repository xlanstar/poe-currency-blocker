# pattern

比對複製出的物品文字，語法同遊戲內搜尋框，可直接貼上遊戲或 [poe.re](https://poe.re) 產生的字串。

| 寫法 | 意思 |
| --- | --- |
| `a b` | 空白分隔的每段都要匹配 |
| `"a b"` | 引號內的空白不分段 |
| `a\|b` | 段內為 Regex，語法見 [regex crate](https://docs.rs/regex/latest/regex/#syntax) |
| `!a`、`"!a\|b"` | 開頭 `!` 表示該段不可匹配 |

不分大小寫。無效或空白的 pattern 會在啟動時報錯。

```text
"放大的|野蠻人的" "放大的|著迷的" "野蠻人的|著迷的"
```
