# MD5计算器

这是一个用Rust编写的MD5哈希计算器，它可以集成到Windows右键菜单中，方便用户计算文件的MD5值。

## 功能特点

- 使用Rust实现的MD5算法
- Windows右键菜单集成
- 计算任意文件的MD5哈希值
- 弹窗显示结果

## 安装

1. 确保你的系统已安装Rust和Cargo
2. 运行 `install.bat` 脚本
3. 脚本会自动编译程序并安装到 `C:\Program Files\md5r\`
4. 注册表项会自动添加，将"计算MD5值"选项添加到右键菜单

## 使用方法

1. 右键点击任意文件
2. 选择"计算MD5值"
3. 程序会计算文件的MD5值并在弹窗中显示结果

## 卸载

1. 运行 `uninstall.bat` 脚本
2. 脚本会自动移除注册表项和程序文件

## 创建安装包（Inno Setup）

该项目现在支持使用Inno Setup创建专业安装包：

1. 首先确保已经编译了Release版本：
   ```bash
   cargo build --release
   ```

2. 下载并安装 [Inno Setup](http://www.jrsoftware.org/isinfo.php)

3. 使用Inno Setup打开 [setup.iss](setup.iss) 文件

4. 选择 "Build" → "Compile" 来创建安装包

5. 生成的安装包将在当前目录下创建

或者使用命令行编译：
```bash
"C:\Program Files (x86)\Inno Setup 6\ISCC.exe" setup.iss
```

注意：如果您遇到 ChineseSimplified.isl 文件相关的错误，这是因为您的 Inno Setup 安装中可能没有该语言包。新的脚本只包含了英语支持以确保兼容性。

## 手动编译

如果你想手动编译程序，可以使用以下命令：

```bash
cargo build --release
```

编译后的可执行文件位于 `target/release/md5r.exe`

## 代码结构

- `src/main.rs` - 主程序文件，包含MD5算法实现和Windows集成代码
- `Cargo.toml` - Rust项目配置文件
- `install_context_menu.reg` - 安装右键菜单项的注册表文件
- `uninstall_context_menu.reg` - 卸载右键菜单项的注册表文件
- `install.bat` - 自动安装脚本
- `uninstall.bat` - 自动卸载脚本
- `setup.iss` - Inno Setup安装包脚本

## MD5算法实现

MD5算法是根据RFC 1321标准实现的，包含以下步骤：