# 用 Rust實作一個自己常用的 ls指令,

## 功能：
列出 當前目錄下檔案以及資料夾, 由於太常在 windows中終端機也在打 ls實際要用 dir..., 所以來自幹一個 ls.

### 可下參數：
```bash
-a 列出隱藏檔
-l 帶有資訊的長列表
-s 依據時間作升冪排列, 最新的會在最後（終端機螢幕最接近目前畫面方便回捲尋找）

或是組合參數：
-als
-al
-ls
```
### 自帶顏色區別檔案與資料夾
```rust
/// 根據檔案類型回傳帶有顏色的字串
  1 fn style_filename(path: &Path, metadata: &fs::Metadata) -> colored::ColoredString {
  2     let filename = path.file_name().unwrap().to_string_lossy();
  3     let mut styled_filename = filename.normal();
  4
  5     if metadata.is_dir() {
  6         styled_filename = styled_filename.blue().bold();
  7     } else if metadata.is_symlink() {
  8         styled_filename = styled_filename.cyan();
  9     } else if let Some(ext) = path.extension() {
 10         if let Some(ext_str) = ext.to_str() {
 11             match ext_str.to_lowercase().as_str() {
 12                 "exe" | "bat" | "cmd" | "ps1" => styled_filename = styled_filename.green().bold(),
 13                 "zip" | "rar" | "7z" => styled_filename = styled_filename.red(),
 14                 "log" | "txt" | "md" => styled_filename = styled_filename.yellow(),
 15                 _ => {}
 16             }
 17         }
 18     }
 19     styled_filename
 20 }
```


## 開發環境：
### Rust rustc 1.89.0 (29483883e 2025-08-04)

### 需要套件相依：
```toml
[dependencies]
chrono = "^0.4"
colored = "^2.1.0"
```


## 編譯與安裝：
```bash
carge build --release
```

會產生一個 target目錄
而其中會產生一個 release目錄, 程式執行檔就躺在那裡！
然後就 copy到自己的環境去, 記得路徑要設定給系統就能使用了！ peace

