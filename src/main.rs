use std::env;
use std::fs;
use std::io::{self, Result};
use std::time::SystemTime;
use chrono::{DateTime, Local}; // 使用外部套件來格式化時間
//use std::os::windows::fs::MetadataExt;
use colored::*;

const S_IFDIR: u32 = 0x4000;
const S_IFREG: u32 = 0x8000;

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    let long_format = args.iter().any(|arg| arg == "-l");
    let show_hidden = args.iter().any(|arg| arg == "-a");

    let current_dir = match args.get(1) {
        Some(dir) if dir != "-l" && dir != "-a" => dir.clone(),
        _ => ".".to_string(),
    };

    let read_dir = fs::read_dir(current_dir)?;

    for entry in read_dir {
        let entry = entry?;
        let metadata = entry.metadata()?;
        let file_type = metadata.file_type();
        let filename = entry.file_name();
        let filename_str = filename.to_string_lossy();

        if !show_hidden && filename_str.starts_with('.') {
            continue;
        }

        let mut styled_filename = filename_str.normal();

        // 判斷檔案類型並賦予顏色
        if file_type.is_dir() {
            styled_filename = styled_filename.blue().bold(); // 資料夾：藍色、粗體
        } else if let Some(ext) = entry.path().extension() {
            if ext == "exe" || ext == "bat" || ext == "cmd" {
                styled_filename = styled_filename.green().bold(); // 可執行檔：綠色、粗體
            }
        }

        if long_format {
            // 顯示詳細資訊
            let file_size = metadata.len();
            let modified: DateTime<Local> = metadata.modified()?.into();
            let time_str = modified.format("%b %d %H:%M").to_string();

            // 這裡可以加入更多檔案資訊，例如檔案大小、時間等，然後再列印
            println!("{}\t{}\t{}", file_size, time_str, styled_filename);
        } else {
            println!("{}", styled_filename);
        }
    }

    Ok(())
}
