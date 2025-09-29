use std::env;
use std::fs::File;
use std::io::{Read, BufReader};

mod hash;

use hash::md5::md5_digest;

fn calculate_file_md5(file_path: &str) -> Result<String, Box<dyn std::error::Error>> {
    let file = File::open(file_path)?;
    let mut reader = BufReader::new(file);
    let mut buffer = Vec::new();
    reader.read_to_end(&mut buffer)?;
    
    let digest = md5_digest(&buffer);
    Ok(digest.iter().map(|byte| format!("{:02x}", byte)).collect())
}

#[cfg(target_os = "windows")]
fn hide_console_window() {
    use winapi::um::wincon::GetConsoleWindow;
    use winapi::um::winuser::{ShowWindow, SW_HIDE};
    
    unsafe {
        let hwnd = GetConsoleWindow();
        if !hwnd.is_null() {
            ShowWindow(hwnd, SW_HIDE);
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn hide_console_window() {
    // 在非Windows平台上不执行任何操作
}

fn main() {
    // 隐藏控制台窗口
    hide_console_window();
    
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 2 {
        // 如果没有提供参数，显示使用说明
        show_message_box("MD5计算器", "使用方法:\n右键点击文件 -> 选择\"计算MD5值\"\n\n或者在命令行中运行:\nmd5r.exe <文件路径>");
        return;
    }
    
    let file_path = &args[1];
    
    match calculate_file_md5(file_path) {
        Ok(md5) => {
            // 显示结果窗口
            show_message_box("文件MD5值", &format!("文件: {}\n\nMD5: {}\n\n提示: 请手动复制以上MD5值", file_path, md5));
        }
        Err(e) => {
            show_message_box("错误", &format!("计算文件MD5时出错:\n{}", e));
        }
    }
}

#[cfg(target_os = "windows")]
fn show_message_box(title: &str, message: &str) {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use winapi::um::winuser::{MessageBoxW, MB_OK};
    
    let to_wide = |s: &str| {
        let wide: Vec<u16> = OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        wide
    };
    
    let title_wide = to_wide(title);
    let message_wide = to_wide(message);
    
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            message_wide.as_ptr(),
            title_wide.as_ptr(),
            MB_OK,
        );
    }
}

