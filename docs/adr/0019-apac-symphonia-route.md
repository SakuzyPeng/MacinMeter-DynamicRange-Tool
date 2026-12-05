# ADR-0019　通过 Symphonia 接入 APAC

已采用，2026-12-05。

## 解码与测量

在现有 Symphonia codec registry 中注册 MacinDecode APAC 包解码器。CAF v1 通过首个
`desc` 的格式标识识别，单音轨、非分片 MP4 通过 `stsd` 的唯一音频条目识别。
两者由 `apac-container` 校验配置、布局、时间线和包位置。每个文件使用一个有状态
解码器，顺序验证所有包。只向现有 `PcmSource` 提交容器声明的有效帧，沿用其
几何校验、严格 EOF、错误终态和单个 `AnalyzerSession`。文件内使用串行解码与分析。

解码器输出 Float32，逐样本精确扩展到交错 f64。声道顺序跟随码流，纯 HOA 报告标注
系数测量。Symphonia 0.5.5 的音频缓冲区最多表达 26 路，可容纳标准 22.2 布局及
四阶 HOA。构建启用 CAC。活动 BWE2 依赖额外的外部输入，当前构建对此返回错误。
LRVQ 遵循上游的拒绝行为。

上游依赖固定到公开 Git 提交，Cargo 负责获取，构建脚本无需额外下载。
从本仓库构建的 CLI 和 GUI 直接包含解码器。将新版 MacinMeter 库发布到
crates.io 还需要上游先发布相应的 APAC crates。[上游源码](https://github.com/SakuzyPeng/MacinDecode-APAC-Core/tree/bd3896677620edce48de2b889f263dcb294079fc)

## 对外契约与证据

能力目录增加 `caf/apac` 与 `mp4/apac`，目录扫描和文件选择器增加 `.caf`。
报告容器和编码枚举增加 `caf` 与 `apac`，wire schema 按 ADR-0013 的先例升至 5。
压缩源位深为 `null`。历史参考比较器继续读取 v3 与 v4。

两种封装均通过 ADR-0003 的 PCM 源契约。独立导出的 WAV 固定立体声逐样本数值与完整
分析结果。空间声源验证输出顺序、声道上限和帧数。错误回归包含非法配置，以及有效帧
已全部交付后才遇到的损坏填充包。CLI、桌面和 Tauri 测试通过同一应用入口。
[样本与来源](../../tests/fixtures/native-apac-v1/README.md)
