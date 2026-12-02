# MacinMeter 0.4.0 release draft / 发布草案

## Desktop downloads / 桌面版下载

MacinMeter measures the dynamic range of audio files on your computer. Version
0.4.0 brings the egui desktop app to both supported platforms. Choose one GUI
download for your system.

MacinMeter 在本机测量音频文件的动态范围。0.4.0 的 egui 桌面应用为每个平台提供两种
字体构建，任选其一即可。

| Platform / 平台 | Bundled fonts / 内嵌字体 | System fonts / 系统字体 |
| --- | --- | --- |
| Apple Silicon, macOS 11+ | `macinmeter-gui-0.4.0-aarch64-apple-darwin-bundled-fonts.dmg` | `macinmeter-gui-0.4.0-aarch64-apple-darwin-system-fonts.dmg` |
| Windows x64 | `macinmeter-gui-0.4.0-x86_64-pc-windows-msvc-bundled-fonts-setup.exe` | `macinmeter-gui-0.4.0-x86_64-pc-windows-msvc-system-fonts-setup.exe` |

Choose bundled fonts to use the same Noto Sans CJK SC and Source Serif 4 faces
for report images across computers. Choose system fonts for a smaller download
and the fonts installed on your machine. Both builds use the same DR calculation.
The `macinmeter-cli-0.4.0-…` archives contain the standalone `mdrmeter` command.

如需跨机器导出时使用相同的 Noto Sans CJK SC 和 Source Serif 4 字体，选择内嵌字体版。
系统字体版使用本机字体，下载体积更小。两者使用同一套 DR 算法。
`macinmeter-cli-0.4.0-…` 压缩包提供独立的 `mdrmeter` 命令。

## Upgrading / 升级

Close MacinMeter first. On macOS, drag the app into Applications and confirm
replacement. On Windows, run the installer for your chosen font build. It uses
the previous installation directory. You can switch editions the same way.
These packages are unsigned and may trigger a system warning on first launch.

先退出 MacinMeter。macOS 上将应用拖入“应用程序”并确认替换。Windows 上运行所选
字体版的安装程序，它会沿用原安装目录。切换字体版时操作相同。安装包未签名，
首次打开时系统可能提示确认。
