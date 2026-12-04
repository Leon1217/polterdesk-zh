<p align="center"><img src="assets/logo.png" alt="Polterdesk" width="96" /></p>

# Polterdesk 多语言版

简体中文 · [English](README.en.md)

[![Build and Release](https://github.com/Leon1217/polterdesk-zh/actions/workflows/build.yml/badge.svg)](https://github.com/Leon1217/polterdesk-zh/actions/workflows/build.yml)

双击桌面空白处，或按全局快捷键，即可显示、隐藏桌面图标，并可同时切换任务栏自动隐藏。

基于 [EternityX/polterdesk](https://github.com/EternityX/polterdesk) 开发，保留原作者署名、MIT 许可证及 Git 历史。多语言版由 [Leon1217](https://github.com/Leon1217) 维护。

## 下载与运行

前往 [Releases 下载](https://github.com/Leon1217/polterdesk-zh/releases)：

- `polterdesk-1.3.0-windows-x64.zip`：便携版，附带说明和许可证，解压后运行 `polterdesk.exe`。
- `polterdesk.exe`：单独的可执行文件，无需安装。
- `SHA256SUMS.txt`：用于验证下载文件完整性的 SHA-256 校验值。

支持 Windows 10（1903 及以上）和 Windows 11，x64 架构。需要 [Visual C++ 运行库](https://aka.ms/vs/17/release/vc_redist.x64.exe)。程序未进行商业代码签名，Windows 可能显示 SmartScreen 提示。

## 七种界面语言

| 语言 | 配置值 |
| --- | --- |
| English | `en` |
| 简体中文 | `zh-CN` |
| 繁體中文 | `zh-TW` |
| 日本語 | `ja` |
| 한국어 | `ko` |
| Deutsch | `de` |
| Français | `fr` |

默认「跟随系统」（`auto`），不支持的系统语言回退到英语。在 **语言** 中手动选择后，设置界面、托盘右键菜单和状态提示立即切换，重启后保留。

自动识别中文地区和书写系统：台湾、香港、澳门及 Hant 使用繁体中文；Hans 使用简体中文。语言文件内嵌在程序中，无需另下语言包。

## 使用方式

1. 运行程序，通知区域出现托盘图标。
2. 双击桌面空白处，或按默认快捷键 **Ctrl + Alt + H**，显示、隐藏图标。
3. 单击托盘图标打开设置，右键打开快捷菜单。
4. 在「图标」中设置快捷键；录入时按 **Esc** 清除。
5. 在「任务栏」中选择是否与图标一同切换，或设置独立的任务栏快捷键。
6. 在「语言」中选择界面语言；在「系统」中设置开机启动、启动时最小化和关闭窗口时的行为。
7. 通过「退出 Polterdesk」退出，恢复桌面与任务栏状态。

配置保存在 `%APPDATA%\Polterdesk\settings.json`，与原版共用。旧配置无需手动迁移；程序同时只允许运行一个实例。

## 从源码构建

安装 Rust stable、Visual Studio 的 MSVC C++ 编译工具，以及带有 `fxc.exe` 的 Windows 10/11 SDK。

```powershell
. ./scripts/setup-fxc.ps1
cargo clippy --locked -- -D warnings
cargo test --locked --lib --test settings_test
cargo build --locked --release
./scripts/package.ps1
```

可执行文件位于 `target/release/polterdesk.exe`，便携压缩包和校验文件位于 `dist/`。其他集成测试会操作 Windows 桌面，应在合适的桌面会话中运行。

推送至 `master` / `main` 后，GitHub Actions 自动检查、测试、构建并上传构建产物。推送 `v*` 标签后，验证通过再自动发布 GitHub Release。

## 参与翻译

编辑 `locales/` 内的 UTF-8 JSON 文件。英文原文作为翻译键，所有语言应保留相同的键和 `{icons}`、`{taskbar}` 占位符。

测试覆盖翻译完整性、占位符一致性、系统语言识别、托盘提示长度、旧配置兼容和语言设置序列化。

## 开源许可

[MIT License](LICENSE)，原始版权 © 2026 EternityX。原项目与界面依赖的署名见 [NOTICE](NOTICE)；程序「关于」页面保留原作者及依赖许可证链接。
