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

## Audio analysis / 音频分析

The refreshed v0.4.0 downloads use the native APAC channel labels in the GUI and CLI, including `L`, `R` and `C`. The channel order, DR values and JSON reports match the original v0.4.0 build.

本次重发的 v0.4.0 在 GUI 和 CLI 中使用 APAC 原生声道标签，包括 `L`、`R`、`C`。声道顺序、DR 数值和 JSON 报告与首次发布的 v0.4.0 一致。

The GUI and CLI now analyze Apple Positional Audio Codec (APAC) tracks in CAF
and single-track, unfragmented M4A or MP4 files. MacinDecode APAC Core decodes the audio. Discrete layouts, including
22.2, use fast Float32 decoding with up to eight workers shared across the
batch. HOA and composite streams use the original decoder. HOA results measure
the coefficients before speaker rendering. Reports show speaker roles in stream order for recognized layouts and ACN indices for ambisonic coefficients. Cancelling a desktop batch keeps
completed tracks available for inspection and export.

GUI 和 CLI 新增 APAC 支持，可分析 CAF 及单音轨、非分片的 M4A 或 MP4 文件。
APAC 音频由 MacinDecode APAC Core 解码。包括 22.2 在内的离散声道采用 Float32 快速解码，整批文件共享最多 8 个工作线程。
HOA 和组合流沿用原解码器，HOA 的 DR 衡量扬声器渲染前的系数。报告按码流顺序显示已识别的扬声器声道，HOA 系数显示 ACN 编号。取消桌面批量分析后，
仍可查看和导出已完成的曲目。

CLI JSON output now uses schema version 5. Consumers that validate the schema
version or format identifiers should accept `5`, the `caf` container and the
`apac` codec. APAC reports carry `null` for source bit depth.

CLI JSON 输出升级到 schema 5。校验版本或格式枚举的程序需接受版本 `5`、容器
`caf` 和编码 `apac`。APAC 报告的源位深为 `null`。

## Upgrading / 升级

Close MacinMeter first. On macOS, drag the app into Applications and confirm
replacement. On Windows, run the installer for your chosen font build. It uses
the previous installation directory. You can switch editions the same way.
These packages are unsigned and may trigger a system warning on first launch.

先退出 MacinMeter。macOS 上将应用拖入“应用程序”并确认替换。Windows 上运行所选
字体版的安装程序，它会沿用原安装目录。切换字体版时操作相同。安装包未签名，
首次打开时系统可能提示确认。
