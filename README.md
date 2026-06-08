# minigrep

一个用于练习 Rust 基础能力的命令行项目：从文件中搜索指定字符串，并输出匹配的行。

当前实现偏好：

- 保持代码直接，不提前拆 `lib.rs`、`Config` 等结构。
- 搜索逻辑放在 `src/kmp.rs`，使用 KMP。
- `main.rs` 只做参数读取、文件读取和逐行输出。
- 测试主要覆盖 `kmp` 模块的核心行为。

## 项目结构

```text
minigrep/
├── Cargo.toml
├── README.md
└── src/
    ├── main.rs
    └── kmp.rs
```

## 命令

运行：

```bash
cargo run -- <pattern> <file_path>
```

测试：

```bash
cargo test
```

格式化：

```bash
cargo fmt
```

## 程序契约

程序只接受两个参数：

```text
<pattern> <file_path>
```

参数数量不等于两个时，程序返回错误：

```text
参数大小不符
```

程序会读取 `<file_path>` 的完整内容，按行搜索 `<pattern>`。匹配成功时，输出格式为：

```text
<line_index> line, <line_content>
```

其中 `line_index` 是从 `0` 开始的行号，`line_content` 中的匹配片段会用 ANSI 红色输出。

例如，文件内容为：

```text
Are you nobody, too?
How dreary to be somebody!
```

运行：

```bash
cargo run -- to poem.txt
```

输出：

```text
0 line, Are you nobody, \x1b[31mto\x1b[0mo?
1 line, How dreary \x1b[31mto\x1b[0m be somebody!
```

## KMP 模块契约

`src/kmp.rs` 暴露这些函数：

```rust
pub fn init(pattern: &str) -> Vec<usize>
pub fn get_by_pi(pattern: &str, text: &str, pi: &[usize]) -> Vec<usize>
pub fn get(pattern: &str, text: &str) -> Vec<usize>
pub fn contains_by_pi(pattern: &str, text: &str, pi: &[usize]) -> bool
pub fn contains(pattern: &str, text: &str) -> bool
```

约定：

- `init` 返回长度为 `pattern.len() + 1` 的前缀表。
- `get` / `get_by_pi` 返回所有匹配起点，起点是字节下标。
- 匹配允许重叠。
- 空 `pattern` 匹配所有字节边界，`get("", "abc") == vec![0, 1, 2, 3]`。
- `contains` / `contains_by_pi` 只判断是否存在匹配。
- 已经算好的 `pi` 可以传给 `get_by_pi` 或 `contains_by_pi` 复用。

## 测试契约

`kmp` 模块测试覆盖：

- 前缀表
- 普通匹配
- 未命中
- 单字符模式串
- 重叠匹配
- 部分匹配后的回退
- 空模式串
- `contains` / `contains_by_pi`
