# JSON 预览器

[日本語](README.md) | [English](README.en.md) | **简体中文**

Windows 上的轻量 JSON 查看工具。双击 `.json` / `.jsonl` / `.ndjson` 文件，就能以清晰的树形结构查看。只读，不用担心误改文件。

**[⬇ 下载 jsonview.exe](https://github.com/xiaonaofua/JSONViewer/releases/latest/download/jsonview.exe)**（Windows 10 / 11，约 0.5 MB，免费）

![截图](docs/screenshot.png)

## 特色

- **简单**：只需下载一个 exe 并双击
- **免费、没有广告**：源码公开（MIT 许可证）
- **轻量**：exe 约 0.5 MB
- **打开快**：从启动到显示约 0.3 秒；浏览器没有在后台运行时约 0.7 秒（在 Core i5-8365U、8 GB 内存的笔记本上打开小文件的实测值）
- **不上传文件**：内容只在本机处理
- 大整数、`19.90` 这样的数字、键的顺序、重复键都按原文显示
- 可以打开带注释和末尾逗号的 JSON（如 `tsconfig.json`）；格式有误时指出行和列
- 文件被其它程序修改后自动刷新，并保留展开状态
- 支持 UTF-8 和带 BOM 的 UTF-16
- 界面支持日文（默认）、英文和中文

## 安装

不需要会编程，也不需要管理员权限。

1. [下载 jsonview.exe](https://github.com/xiaonaofua/JSONViewer/releases/latest/download/jsonview.exe)
2. 双击下载的 exe，在提示中点“是”
3. 右键任意 `.json` 文件 → 打开方式 → 选择其他应用 → 选“JSON ビューア” → 点“始终”

之后双击 `.json` 文件就能打开，下载的 exe 可以删除。界面默认日文，可在右上角切换为中文。

> **如果出现 Windows 警告**
> exe 没有代码签名，可能会显示“Windows 已保护你的电脑”。确认是从本页面下载的，就可以点“更多信息”→“仍要运行”。不放心的话，可以用 [Releases](https://github.com/xiaonaofua/JSONViewer/releases) 里的 `jsonview.exe.sha256` 核对文件，或自行从源码编译。

**更新**：关闭所有窗口，下载新的 exe 并双击。

**卸载**：再次双击与已安装版本相同的 exe，点“是”。手边没有 exe 时，双击 `%LOCALAPPDATA%\Programs\jsonview\jsonview.exe`。

## 系统要求

- Windows 10 / 11
- Chrome 或 Edge，用来显示窗口（Windows 通常自带 Edge）

## 使用

| 操作 | 方法 |
|------|------|
| 展开 / 折叠 | 点三角、双击行、Enter、← → |
| 连同所有下级一起展开 / 折叠 | Alt + 点三角 |
| 展开到第 N 层 | 数字键 1～9 |
| 移动 | ↑ ↓ PageUp PageDown Home End |
| 搜索键和值 | Ctrl+F；Enter / Shift+Enter 或 F3 / Shift+F3 跳转；Esc 清除 |
| 复制选中的值（对象和数组会排版） | Ctrl+C |

## 说明

- 关闭窗口后程序自动退出，浏览器进程会留在后台，让下次打开更快
- 本地服务只监听 127.0.0.1，读取内容需要随机令牌
- 设置和浏览器数据保存在 `%LOCALAPPDATA%\jsonview`；装有 [MD 预览器](https://github.com/xiaonaofua/markdownViewer) 时会共用它的浏览器数据（`%LOCALAPPDATA%\mdview\chrome-profile`）
- Markdown 文件可以用 [MD 预览器](https://github.com/xiaonaofua/markdownViewer)

## 开发者

需要 [Rust](https://rustup.rs/)。

```powershell
powershell -ExecutionPolicy Bypass -File release.ps1
```

依次编译、嵌入图标、复制到 `%LOCALAPPDATA%\Programs\jsonview\` 并注册。运行前先关闭所有窗口。加 `-BuildOnly` 则只编译（只用 `cargo build --release` 生成的 exe 没有图标）。

- `jsonview.exe --install` / `--uninstall`：不复制 exe，就地注册 / 取消注册
- 环境变量 `JSONVIEW_NO_BROWSER=1`：不打开浏览器，只输出带令牌的地址（测试用）
- `python tools/make_icon.py`：重新生成图标（需要 Pillow）

## 许可证

[MIT](LICENSE)。第三方组件见 [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt)。
