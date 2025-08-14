use std::env;
use std::fs;
use std::io::{self, Result};
//use std::os::windows::fs::MetadataExt;
use std::path::Path;
use colored::*;
use chrono::{DateTime, Local};

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    let long_format = args.iter().any(|arg| arg == "-l");
    let show_hidden = args.iter().any(|arg| arg == "-a");
    let sort_by_time = args.iter().any(|arg| arg == "-s");

    let current_dir = match args.get(1) {
        Some(dir) if dir != "-l" && dir != "-a" && dir != "-s" => Path::new(dir),
        _ => Path::new("."),
    };

    if !current_dir.exists() {
        eprintln!("ls: cannot access '{}': No such file or directory", current_dir.display());
        return Ok(());
    }

    let mut entries: Vec<_> = fs::read_dir(current_dir)?
        .filter_map(std::result::Result::ok)
        .filter(|entry| {
            let filename = entry.file_name();
            let filename_str = filename.to_string_lossy();
            show_hidden || !filename_str.starts_with('.')
        })
        .collect();
    
    // 如果有 -s 參數，依據檔案修改時間排序
    if sort_by_time {
        entries.sort_by_cached_key(|entry| {
            let metadata = entry.metadata().unwrap();
            metadata.modified().unwrap()
        });
    }

    // 格式化輸出
    for entry in &entries {
        let metadata = entry.metadata()?;
        let filename = entry.file_name();
        let filename_str = filename.to_string_lossy();

        let styled_filename = style_filename(&entry.path(), &metadata);

        if long_format {
            let file_size = metadata.len();
            let modified: DateTime<Local> = metadata.modified()?.into();
            let time_str = modified.format("%b %d %H:%M").to_string();

            // 這裡可以加入更多資訊，例如檔案權限
            println!("{:>8}\t{:<12}\t{}", file_size, time_str, styled_filename);
        } else {
            println!("{}", styled_filename);
        }
    }

    Ok(())
}

// 根據檔案類型回傳帶有顏色的字串
fn style_filename(path: &Path, metadata: &fs::Metadata) -> colored::ColoredString {
    let filename = path.file_name().unwrap().to_string_lossy();
    let mut styled_filename = filename.normal();

    if metadata.is_dir() {
        styled_filename = styled_filename.blue().bold();
    } else if metadata.is_symlink() {
        styled_filename = styled_filename.cyan();
    } else if let Some(ext) = path.extension() {
        if let Some(ext_str) = ext.to_str() {
            match ext_str.to_lowercase().as_str() {
                "exe" | "bat" | "cmd" | "ps1" => styled_filename = styled_filename.green().bold(),
                "zip" | "rar" | "7z" => styled_filename = styled_filename.red(),
                _ => {}
            }
        }
    }

    styled_filename
}
