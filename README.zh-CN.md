# ChemSema NMR

**中文** · [English](README.md) · [ChemSema](https://github.com/dreamlovesu32/chemsema) · [Apache-2.0](LICENSE)

**早期开发阶段，目前可验证接口和输入。** ChemSema NMR 研究如何从分子结构预测 ¹H 和 ¹³C 化学位移，并说明每个原子采用了哪些规则。[当前规则清单](rules/manifest.v1.json)中已核验的规则为 **0 条**，本版本尚不能给出数值位移、耦合常数或模拟谱图。

## 用甲烷试一次 ¹³C 请求

安装 Rust 和 Cargo 后，在仓库根目录运行以下命令。[甲烷样例](fixtures/requests/methane-13c.json)包含分子图、原子编号和实验条件。

```sh
cargo run -p chemsema-nmr-cli -- capabilities --pretty
cargo run -p chemsema-nmr-cli -- validate-rules rules/manifest.v1.json
cargo run -p chemsema-nmr-cli -- validate-request fixtures/requests/methane-13c.json
cargo run -p chemsema-nmr-cli -- predict fixtures/requests/methane-13c.json --pretty
```

输入校验可以通过。预测响应中的 `status` 为 `unsupported`，诊断码为 `no-verified-rule-coverage`，指向碳原子 `a1`。归属、耦合和谱峰列表均为空。显示结果时应提示缺少适用规则，切勿把空结果画成 0 ppm 的峰。

## 接入时如何处理结果

1. 先按目标核种读取能力信息，再决定是否启用预测入口。
2. 校验原子编号和实验条件。展示诊断时沿用输入结构中的编号。
3. 分开处理输入错误和规则未覆盖两种情况。后续保存预测结果时，同时记录引擎与规则集版本。

本模块从分子结构出发，实验 FID 处理和实测谱峰归属不在其范围内。

## 如何贡献规则

从[来源目录](docs/SOURCES.md)和[规则规范](docs/RULE_ENGINE_SPEC.zh-CN.md)开始，写清原子环境及可查证的依据。每个正例都配一个相近但不应命中的边界案例，再运行 `cargo test --workspace`。接口测试通过后，预测准确度仍需独立实验数据验证。

进一步阅读[架构](docs/ARCHITECTURE.md)、[接入协议](docs/INTEGRATION.md)和[验证方案](docs/VALIDATION_SPEC.zh-CN.md)。
