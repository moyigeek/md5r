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
            show_md5_window(file_path, &md5);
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

#[cfg(target_os = "windows")]
fn show_md5_window(file_path: &str, md5: &str) {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr;
    use std::mem;
    use winapi::um::winuser::*;
    use winapi::shared::windef::*;
    use winapi::shared::minwindef::*;
    use winapi::um::libloaderapi::GetModuleHandleW;
    
    macro_rules! TEXT {
        ($text:expr) => {
            OsStr::new($text).encode_wide().chain(Some(0)).collect::<Vec<u16>>().as_ptr()
        };
    }

    unsafe extern "system" fn wndproc(
        hwnd: HWND,
        msg: UINT,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_COMMAND => {
                let command = LOWORD(wparam as u32) as i32;
                match command {
                    1 => {
                        // 关闭按钮
                        unsafe { DestroyWindow(hwnd); }
                    }
                    _ => {}
                }
            }
            WM_DESTROY => {
                unsafe { PostQuitMessage(0); }
                return 0;
            }
            _ => {}
        }
        unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
    }

    unsafe {
        let class_name = OsStr::new("MD5ResultWindow")
            .encode_wide()
            .chain(Some(0))
            .collect::<Vec<u16>>();
            
        let window_title = OsStr::new("MD5计算器")
            .encode_wide()
            .chain(Some(0))
            .collect::<Vec<u16>>();

        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wndproc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: GetModuleHandleW(ptr::null()),
            hIcon: LoadIconW(ptr::null_mut(), IDI_APPLICATION),
            hCursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
            hbrBackground: COLOR_WINDOW as HBRUSH,
            lpszMenuName: ptr::null(),
            lpszClassName: class_name.as_ptr(),
        };

        RegisterClassW(&wc);

        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            window_title.as_ptr(),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT, CW_USEDEFAULT, 400, 200,
            ptr::null_mut(),
            ptr::null_mut(),
            GetModuleHandleW(ptr::null()),
            ptr::null_mut(),
        );

        if hwnd.is_null() {
            return;
        }

        // 创建标签显示文件路径
        CreateWindowExW(
            0,
            TEXT!("STATIC"),
            TEXT!("文件路径:"),
            WS_CHILD | WS_VISIBLE,
            10, 10, 300, 20,
            hwnd,
            ptr::null_mut(),
            GetModuleHandleW(ptr::null()),
            ptr::null_mut(),
        );

        // 创建文本框显示文件路径
        let file_path_wide = OsStr::new(file_path)
            .encode_wide()
            .chain(Some(0))
            .collect::<Vec<u16>>();
            
        CreateWindowExW(
            WS_EX_CLIENTEDGE,
            TEXT!("EDIT"),
            file_path_wide.as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_BORDER | ES_AUTOHSCROLL | ES_READONLY,
            10, 30, 360, 20,
            hwnd,
            ptr::null_mut(),
            GetModuleHandleW(ptr::null()),
            ptr::null_mut(),
        );

        // 创建标签显示MD5值
        CreateWindowExW(
            0,
            TEXT!("STATIC"),
            TEXT!("MD5值:"),
            WS_CHILD | WS_VISIBLE,
            10, 60, 300, 20,
            hwnd,
            ptr::null_mut(),
            GetModuleHandleW(ptr::null()),
            ptr::null_mut(),
        );

        // 创建文本框显示MD5值
        let md5_wide = OsStr::new(md5)
            .encode_wide()
            .chain(Some(0))
            .collect::<Vec<u16>>();
            
        CreateWindowExW(
            WS_EX_CLIENTEDGE,
            TEXT!("EDIT"),
            md5_wide.as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_BORDER | ES_AUTOHSCROLL | ES_READONLY,
            10, 80, 360, 20,
            hwnd,
            ptr::null_mut(),
            GetModuleHandleW(ptr::null()),
            ptr::null_mut(),
        );

        // 创建关闭按钮
        CreateWindowExW(
            0,
            TEXT!("BUTTON"),
            TEXT!("关闭"),
            WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON,
            140, 120, 120, 30,
            hwnd,
            1 as HMENU,
            GetModuleHandleW(ptr::null()),
            ptr::null_mut(),
        );

        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);

        let mut msg: MSG = mem::zeroed();
        while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn show_message_box(title: &str, message: &str) {
    println!("{}: {}", title, message);
}