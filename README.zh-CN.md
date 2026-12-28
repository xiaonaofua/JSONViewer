# JSON 预览器

Windows 上的轻量 JSON 查看工具，用 Rust 编写，与 MD 预览器同一套架构。双击 `.json` / `.jsonl` / `.ndjson` 文件，以树形结构显示。只读，不会修改文件。

- 单个 `jsonview.exe`，用 Chrome（或 Edge）的应用窗口显示
- 大整数、`19.90` 这样的数字、键的顺序、重复键都按原文显示
- 可以打开带注释和末尾逗号的 JSON（如 `tsconfig.json`）；格式有误时指出行和列
- 文件被其它程序修改后自动刷新，并保留展开状态
- 界面默认日文，可在右上角切换为英文或中文，下次打开时沿用
- 支持 UTF-8 和带 BOM 的 UTF-16

## 编译与安装

需要 [Rust](https://rustup.rs/)。安装只写当前用户的注册表，不需要管理员权限。先关闭所有 JSON 预览器窗口，再运行：

```powershell
powershell -ExecutionPolicy Bypass -File release.ps1
```

exe 会复制到 `%LOCALAPPDATA%\Programs\jsonview\`。然后右键任意 `.json` → 打开方式 → 选择其他应用 → “JSON ビューア”（名称跟随安装时的界面语言）→ “始终”。

只编译不安装：加 `-BuildOnly`。卸载注册：`uninstall.bat`。

## 操作

| 操作 | 方法 |
|------|------|
| 展开 / 折叠 | 点三角、双击行、Enter、← → |
| 连同所有下级一起展开 / 折叠 | Alt + 点三角 |
| 展开到第 N 层 | 数字键 1～9 |
| 移动 | ↑ ↓ PageUp PageDown Home End |
| 搜索键和值 | Ctrl+F；Enter / Shift+Enter 或 F3 / Shift+F3 跳转；Esc 清除 |
| 复制选中的值（对象和数组会排版） | Ctrl+C |

## 说明

- 本地服务只监听 127.0.0.1，读取内容需要随机令牌
- 装有 MD 预览器时会共用它的浏览器配置（`%LOCALAPPDATA%\mdview\chrome-profile`），借用已预热的浏览器进程；否则使用自己的配置
- 设置环境变量 `JSONVIEW_NO_BROWSER=1` 时不打开浏览器，只输出地址，便于测试
- `python tools/make_icon.py` 重新生成图标
