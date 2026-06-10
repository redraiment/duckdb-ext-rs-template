# DuckDB 扩展 Rust 模板

> [!WARNING]
> 本项目已废弃。
>
> 随着 [`cargo-duckdb-ext-tools` v0.5.0](https://github.com/redraiment/cargo-duckdb-ext-tools/releases/tag/v0.5.0) 于 2026 年 2 月 28 日发布，`cargo-duckdb-ext-tools` 已经可以直接创建、构建和打包 DuckDB Rust 扩展。新项目请使用最新版 [`cargo-duckdb-ext-tools`](https://github.com/redraiment/cargo-duckdb-ext-tools)，不要再使用本模板。

## 请改用 `cargo-duckdb-ext-tools`

安装或更新到最新版：

```bash
cargo install --force cargo-duckdb-ext-tools
```

创建并构建新的 DuckDB 扩展项目：

```bash
# 1. 创建新的扩展项目
cargo duckdb-ext new quack

# 2. 进入项目目录
cd quack

# 3. 构建并打包扩展
cargo duckdb-ext build -- --release
```

测试扩展：

```bash
duckdb -unsigned -c "load 'target/release/quack.duckdb_extension'; from quack('Joe')"
```

更多信息请参考 [`cargo-duckdb-ext-tools` README](cargo-duckdb-ext-tools/README.zh.md)。
