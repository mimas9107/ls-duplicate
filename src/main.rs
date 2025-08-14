use std::env;
use std::fs;
use std::io::{self, Result};
//use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use colored::*;
use chrono::{DateTime, Local};

fn main() -> Result<()> {
    let mut long_format = false;
    let mut show_hidden = false;
    let mut sort_by_time = false;
    let mut paths = Vec::new();

    // 跳過第一個參數（程式名稱），遍歷所有命令列參數
    for arg in env::args().skip(1) {
        if arg.starts_with('-') && arg.len() > 1 {
            // 處理合併的參數，例如 "-als"
            if arg.len() > 2 {
                for c in arg.chars().skip(1) {
                    match c {
                        'l' => long_format = true,
                        'a' => show_hidden = true,
                        's' => sort_by_time = true,
                        _ => {
                            eprintln!("ls: unrecognized option -- '{}'", c);
                            return Ok(());
                        }
                    }
                }
            } else {
                // 處理單一參數，例如 "-a"
                match arg.as_str() {
                    "-l" => long_format = true,
                    "-a" => show_hidden = true,
                    "-s" => sort_by_time = true,
                    _ => {
                        eprintln!("ls: unrecognized option -- '{}'", arg);
                        return Ok(());
                    }
                }
            }
        } else {
            // 處理路徑
            paths.push(PathBuf::from(arg));
        }
    }

    // 如果沒有提供路徑，則預設為當前目錄
    if paths.is_empty() {
        paths.push(PathBuf::from("."));
    }

    for path in &paths {
        if !path.exists() {
            eprintln!("ls: cannot access '{}': No such file or directory", path.display());
            continue;
        }

        let mut entries: Vec<_> = fs::read_dir(path)?
            .filter_map(std::result::Result::ok)
            .filter(|entry| {
                let filename = entry.file_name();
                let filename_str = filename.to_string_lossy();
                show_hidden || !filename_str.starts_with('.')
            })
            .collect();
        
        if sort_by_time {
            entries.sort_by_cached_key(|entry| {
                let metadata = entry.metadata().unwrap();
                metadata.modified().unwrap()
            });
        } else {
            entries.sort_by_cached_key(|entry| entry.file_name());
        }

        if paths.len() > 1 {
            println!("\n{}:", path.display());
        }

        for entry in &entries {
            let metadata = entry.metadata()?;
            let styled_filename = style_filename(&entry.path(), &metadata);

            if long_format {
                let file_size = metadata.len();
                let modified: DateTime<Local> = metadata.modified()?.into();
                let time_str = modified.format("%b %d %H:%M").to_string();

                println!("{:>8}\t{:<12}\t{}", file_size, time_str, styled_filename);
            } else {
                println!("{}", styled_filename);
            }
        }
    }

    Ok(())
}

/// 根據檔案類型回傳帶有顏色的字串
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
                "log" | "txt" | "md" => styled_filename = styled_filename.yellow(),
                _ => {}
            }
        }
    }
    styled_filename
}
