# Third-party notices / 第三方许可说明

MacinMeter depends on third-party Rust and JavaScript packages. Copyright and
license terms remain with their respective authors.

The 0.3.1 source tree directly uses projects including:

- Symphonia for native audio container/codec support. The locked graph now
  includes `symphonia-codec-alac` and `symphonia-format-isomp4` 0.5.5; these
  Symphonia packages declare MPL-2.0;
- Serde and serde_json for data serialization;
- Clap for CLI argument parsing;
- Walkdir for deterministic filesystem discovery;
- Tauri and its dialog plugin for the desktop adapter;
- Vite and TypeScript for the frontend build;
- eframe/egui, wgpu, rfd, arboard, resvg and skrifa for the egui desktop GUI
  (`apps/macinmeter-desktop`).

The application icon sets the letters "DR" in Source Serif 4 at weight 700,
converted to outlines so the source SVG renders without the font installed.
Source Serif 4 is Copyright 2014 The Source Serif 4 Project Authors and is
licensed under the SIL Open Font License 1.1; the licence text is kept beside
the source at `tauri-app/icons-src/OFL-SourceSerif4.txt`. The CLI and the
Tauri GUI redistribute no font file.
应用图标以 Source Serif 4 Bold 排出 "DR" 并转为轮廓，源 SVG 因此不依赖字体安装。
Source Serif 4 采用 SIL Open Font License 1.1，许可全文随源文件保存在
`tauri-app/icons-src/OFL-SourceSerif4.txt`；CLI 与 Tauri GUI 不随附任何字体文件。

Both egui desktop builds embed the default faces from `epaint_default_fonts`
0.36.1. The installers include the copyrights and licence texts for Hack
Regular, Noto Emoji Regular, Ubuntu Light and emoji-icon-font in
`licenses/LICENSE-egui-fonts.txt`.
两种 egui 桌面构建均内嵌以上四款默认字体，其版权声明和许可全文随安装包保存在
`licenses/LICENSE-egui-fonts.txt`。

The bundled-fonts desktop GUI also embeds two unmodified
fonts under the SIL Open Font License 1.1, which also lay out and rasterise its
exported images: Noto Sans CJK SC 2.004, © 2014-2021 Adobe, and Source Serif 4
Semibold 4.005, © 2014-2023 Adobe, with Reserved Font Name 'Source'. Their
licence texts are kept at `apps/macinmeter-desktop/OFL-NotoSansCJK.txt` and
`apps/macinmeter-desktop/OFL-SourceSerif4.txt` and must accompany any build of
that binary that is distributed. A desktop build without its default
`bundled-fonts` feature embeds neither font and draws with the host's own.
Releases ship both builds; the bundled build's installers carry both licence
texts in their `licenses` directory.
egui 桌面 GUI 例外：其二进制原样内嵌两款 SIL Open Font License 1.1 字体，图片导出
也用它们排版和栅格化：Noto Sans CJK SC 2.004（© 2014-2021 Adobe）与 Source Serif 4
Semibold 4.005（© 2014-2023 Adobe，保留字体名称 'Source'）。许可全文保存在
`apps/macinmeter-desktop/OFL-NotoSansCJK.txt` 与
`apps/macinmeter-desktop/OFL-SourceSerif4.txt`，分发该二进制时必须随附。关闭默认
`bundled-fonts` 功能构建的桌面版不内嵌这两款字体，改用系统字体。两种构建都随发行版发布；
bundled 构建的安装包在 `licenses` 目录中随附两份许可全文。

The authoritative package versions are recorded in `Cargo.lock` and
`tauri-app/package-lock.json`. Transitive dependencies change independently,
so this short notice is not a substitute for a release license inventory.
Before distributing binaries or bundled frontend assets, generate a complete
license/SBOM report from the exact locked graph and include all notices required
by those licenses.

The 0.3.1 product does not include Songbird, FFmpeg bindings, an FFmpeg runtime,
or the former networking/TLS dependency chain used by the Opus route. FFmpeg
8.0.1 is used only as the pinned, opt-in `native-alac-v1` fixture regeneration
tool. It is not linked into MacinMeter, copied into artifacts, or required by
ordinary builds and tests; the repository commits only synthetic generated
media and records the generator command and identity.

---

MacinMeter 使用第三方 Rust 与 JavaScript 软件包，各组件的著作权和许可证条款归其
各自作者所有。

准确版本记录在 `Cargo.lock` 与 `tauri-app/package-lock.json`。传递依赖可能独立
变化，因此本简表不能替代正式发行的许可证清单。分发二进制或前端 bundle 前，应针对
准确的 locked graph 生成完整 license/SBOM 报告，并附带各许可证要求的声明。

0.3.1 产品不包含 Songbird、FFmpeg binding、FFmpeg runtime，或旧 Opus 路径引入
的网络/TLS 依赖链。FFmpeg 8.0.1 只用于可选的 `native-alac-v1` fixture 固定再生成，
不会链接进 MacinMeter、复制进发行制品，也不是普通构建或测试的前置条件；仓库只
提交合成生成的媒体，并记录生成命令和工具身份。新增的
`symphonia-codec-alac` 与 `symphonia-format-isomp4` 0.5.5 声明 MPL-2.0。
