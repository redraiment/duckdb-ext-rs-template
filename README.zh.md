# DuckDB 扩展 Rust 模板

一个用于开发 DuckDB 扩展的现代化 Rust 模板，相比官方模板提供了更好的开发体验。

## 特性

* **现代 Rust 支持**: 支持 Rust 2024 Edition 及更新的 Rust 版本（官方模板仅支持 Rust 2021 Edition）
* **简化的工具链**: 仅需 Rust 工具链 - 无需 Python、Python3-venv、make 或 git（官方模板需要额外工具）
* **原生的 Rust 体验**: 使用 Rust 开发的 Cargo 插件代替 Python 脚本进行打包，提供更好的性能和更原生的 Rust 开发工作流

## 快速开始

一、构建 Quack 扩展：

```bash
# 1. 安装模板生成工具
cargo install cargo-generate
# 2. 生成扩展工程：将 quack 换成你的项目名称
cargo generate --git https://github.com/redraiment/duckdb-ext-rs-template -n quack
# 3. 进入扩展目录
cd quack
# 4. 安装 DuckDB 扩展开发工具
cargo install cargo-duckdb-ext-tools
# 5. 构建 Quack 扩展
cargo duckdb-ext-build
```

二、测试 Quack 扩展

```bash
duckdb -unsigned -c "load 'target/debug/quack.duckdb_extension'; from quack('Joe')"
```

如果构建成功，你应该能看到：

```
┌───────────┐
│    🐥     │
│  varchar  │
├───────────┤
│ Hello Joe │
└───────────┘
```

## 与官方模板对比

| 特性 | 本模板 | 官方模板 |
|------|--------|----------|
| Rust 版本 | 2024+ | 仅 2021 |
| 所需工具 | 仅 Rust 工具链 | Rust + Python + Python3-venv + make + git |
| 构建过程 | Cargo 插件（原生 Rust） | Python 脚本 |
| 性能 | 构建更快 | 由于 Python 开销较慢 |
| 开发体验 | 更原生的 Rust 工作流 | 混合的 Rust/Python 工作流 |

## 致谢

* 基于 DuckDB 官方的 [extension-template-rs](https://github.com/duckdb/extension-template-rs)
* 使用 [duckdb](https://crates.io/crates/duckdb) 和 [duckdb-ext-macros](https://crates.io/crates/duckdb-ext-macros) crate
