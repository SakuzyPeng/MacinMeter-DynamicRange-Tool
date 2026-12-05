# Third-party notices / 第三方许可说明

MacinMeter depends on third-party Rust and JavaScript packages. Copyright and
license terms remain with their respective authors.

The 0.4.0 source tree directly uses projects including:

- Symphonia for native audio container/codec support. The locked graph now
  includes `symphonia-codec-alac` and `symphonia-format-isomp4` 0.5.5; these
  Symphonia packages declare MPL-2.0;
- MacinDecode APAC Core for the APAC demuxer, SQ decoder and CAC inverse mixing;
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

The 0.4.0 product does not include Songbird, FFmpeg bindings, an FFmpeg runtime,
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

0.4.0 产品不包含 Songbird、FFmpeg binding、FFmpeg runtime，或旧 Opus 路径引入
的网络/TLS 依赖链。FFmpeg 8.0.1 只用于可选的 `native-alac-v1` fixture 固定再生成，
不会链接进 MacinMeter、复制进发行制品，也不是普通构建或测试的前置条件；仓库只
提交合成生成的媒体，并记录生成命令和工具身份。新增的
`symphonia-codec-alac` 与 `symphonia-format-isomp4` 0.5.5 声明 MPL-2.0。

## MacinDecode APAC Core

The in-process APAC decoder uses the MIT-licensed MacinDecode core, container and CAC code.
The SQ codebooks, scalefactor bands and TNS limits include Apache-2.0 tables from
vo-aacenc. The shared DRC tables include Apache-2.0 material from libxaac,
Copyright (c) 2018, The Android Open Source Project. The upstream records identify
the table selection, conversion and derived data. [APAC source and attribution](https://github.com/SakuzyPeng/MacinDecode-APAC-Core/blob/bd3896677620edce48de2b889f263dcb294079fc/THIRD_PARTY.md)

vo-aacenc NOTICE

> Additional Codecs
> These files are Copyright 2003-2010 VisualOn, but released under
> the Apache2 License.

MIT License

Copyright (c) 2026 SakuzyPeng

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

   TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

   1. Definitions.

      "License" shall mean the terms and conditions for use, reproduction,
      and distribution as defined by Sections 1 through 9 of this document.

      "Licensor" shall mean the copyright owner or entity authorized by
      the copyright owner that is granting the License.

      "Legal Entity" shall mean the union of the acting entity and all
      other entities that control, are controlled by, or are under common
      control with that entity. For the purposes of this definition,
      "control" means (i) the power, direct or indirect, to cause the
      direction or management of such entity, whether by contract or
      otherwise, or (ii) ownership of fifty percent (50%) or more of the
      outstanding shares, or (iii) beneficial ownership of such entity.

      "You" (or "Your") shall mean an individual or Legal Entity
      exercising permissions granted by this License.

      "Source" form shall mean the preferred form for making modifications,
      including but not limited to software source code, documentation
      source, and configuration files.

      "Object" form shall mean any form resulting from mechanical
      transformation or translation of a Source form, including but
      not limited to compiled object code, generated documentation,
      and conversions to other media types.

      "Work" shall mean the work of authorship, whether in Source or
      Object form, made available under the License, as indicated by a
      copyright notice that is included in or attached to the work
      (an example is provided in the Appendix below).

      "Derivative Works" shall mean any work, whether in Source or Object
      form, that is based on (or derived from) the Work and for which the
      editorial revisions, annotations, elaborations, or other modifications
      represent, as a whole, an original work of authorship. For the purposes
      of this License, Derivative Works shall not include works that remain
      separable from, or merely link (or bind by name) to the interfaces of,
      the Work and Derivative Works thereof.

      "Contribution" shall mean any work of authorship, including
      the original version of the Work and any modifications or additions
      to that Work or Derivative Works thereof, that is intentionally
      submitted to Licensor for inclusion in the Work by the copyright owner
      or by an individual or Legal Entity authorized to submit on behalf of
      the copyright owner. For the purposes of this definition, "submitted"
      means any form of electronic, verbal, or written communication sent
      to the Licensor or its representatives, including but not limited to
      communication on electronic mailing lists, source code control systems,
      and issue tracking systems that are managed by, or on behalf of, the
      Licensor for the purpose of discussing and improving the Work, but
      excluding communication that is conspicuously marked or otherwise
      designated in writing by the copyright owner as "Not a Contribution."

      "Contributor" shall mean Licensor and any individual or Legal Entity
      on behalf of whom a Contribution has been received by Licensor and
      subsequently incorporated within the Work.

   2. Grant of Copyright License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      copyright license to reproduce, prepare Derivative Works of,
      publicly display, publicly perform, sublicense, and distribute the
      Work and such Derivative Works in Source or Object form.

   3. Grant of Patent License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      (except as stated in this section) patent license to make, have made,
      use, offer to sell, sell, import, and otherwise transfer the Work,
      where such license applies only to those patent claims licensable
      by such Contributor that are necessarily infringed by their
      Contribution(s) alone or by combination of their Contribution(s)
      with the Work to which such Contribution(s) was submitted. If You
      institute patent litigation against any entity (including a
      cross-claim or counterclaim in a lawsuit) alleging that the Work
      or a Contribution incorporated within the Work constitutes direct
      or contributory patent infringement, then any patent licenses
      granted to You under this License for that Work shall terminate
      as of the date such litigation is filed.

   4. Redistribution. You may reproduce and distribute copies of the
      Work or Derivative Works thereof in any medium, with or without
      modifications, and in Source or Object form, provided that You
      meet the following conditions:

      (a) You must give any other recipients of the Work or
          Derivative Works a copy of this License; and

      (b) You must cause any modified files to carry prominent notices
          stating that You changed the files; and

      (c) You must retain, in the Source form of any Derivative Works
          that You distribute, all copyright, patent, trademark, and
          attribution notices from the Source form of the Work,
          excluding those notices that do not pertain to any part of
          the Derivative Works; and

      (d) If the Work includes a "NOTICE" text file as part of its
          distribution, then any Derivative Works that You distribute must
          include a readable copy of the attribution notices contained
          within such NOTICE file, excluding those notices that do not
          pertain to any part of the Derivative Works, in at least one
          of the following places: within a NOTICE text file distributed
          as part of the Derivative Works; within the Source form or
          documentation, if provided along with the Derivative Works; or,
          within a display generated by the Derivative Works, if and
          wherever such third-party notices normally appear. The contents
          of the NOTICE file are for informational purposes only and
          do not modify the License. You may add Your own attribution
          notices within Derivative Works that You distribute, alongside
          or as an addendum to the NOTICE text from the Work, provided
          that such additional attribution notices cannot be construed
          as modifying the License.

      You may add Your own copyright statement to Your modifications and
      may provide additional or different license terms and conditions
      for use, reproduction, or distribution of Your modifications, or
      for any such Derivative Works as a whole, provided Your use,
      reproduction, and distribution of the Work otherwise complies with
      the conditions stated in this License.

   5. Submission of Contributions. Unless You explicitly state otherwise,
      any Contribution intentionally submitted for inclusion in the Work
      by You to the Licensor shall be under the terms and conditions of
      this License, without any additional terms or conditions.
      Notwithstanding the above, nothing herein shall supersede or modify
      the terms of any separate license agreement you may have executed
      with Licensor regarding such Contributions.

   6. Trademarks. This License does not grant permission to use the trade
      names, trademarks, service marks, or product names of the Licensor,
      except as required for reasonable and customary use in describing the
      origin of the Work and reproducing the content of the NOTICE file.

   7. Disclaimer of Warranty. Unless required by applicable law or
      agreed to in writing, Licensor provides the Work (and each
      Contributor provides its Contributions) on an "AS IS" BASIS,
      WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
      implied, including, without limitation, any warranties or conditions
      of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
      PARTICULAR PURPOSE. You are solely responsible for determining the
      appropriateness of using or redistributing the Work and assume any
      risks associated with Your exercise of permissions under this License.

   8. Limitation of Liability. In no event and under no legal theory,
      whether in tort (including negligence), contract, or otherwise,
      unless required by applicable law (such as deliberate and grossly
      negligent acts) or agreed to in writing, shall any Contributor be
      liable to You for damages, including any direct, indirect, special,
      incidental, or consequential damages of any character arising as a
      result of this License or out of the use or inability to use the
      Work (including but not limited to damages for loss of goodwill,
      work stoppage, computer failure or malfunction, or any and all
      other commercial damages or losses), even if such Contributor
      has been advised of the possibility of such damages.

   9. Accepting Warranty or Additional Liability. While redistributing
      the Work or Derivative Works thereof, You may choose to offer,
      and charge a fee for, acceptance of support, warranty, indemnity,
      or other liability obligations and/or rights consistent with this
      License. However, in accepting such obligations, You may act only
      on Your own behalf and on Your sole responsibility, not on behalf
      of any other Contributor, and only if You agree to indemnify,
      defend, and hold each Contributor harmless for any liability
      incurred by, or claims asserted against, such Contributor by reason
      of your accepting any such warranty or additional liability.

   END OF TERMS AND CONDITIONS

   APPENDIX: How to apply the Apache License to your work.

      To apply the Apache License to your work, attach the following
      boilerplate notice, with the fields enclosed by brackets "[]"
      replaced with your own identifying information. (Don't include
      the brackets!)  The text should be enclosed in the appropriate
      comment syntax for the file format. We also recommend that a
      file or class name and description of purpose be included on the
      same "printed page" as the copyright notice for easier
      identification within third-party archives.

   Copyright [yyyy] [name of copyright owner]

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.
