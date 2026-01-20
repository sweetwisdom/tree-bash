# Rust Tree 命令行工具

这是一个用 Rust 编写的树状目录结构显示工具，专为 Windows Git Bash 环境优化，完美支持中文文件名和目录名显示。

<div style="display: flex;align-items: center;gap:10px;">
  <img src=".imgs/image-20250922193902442.png" alt="image-20250922194012912" style="width:50%;" />
   <img src=".imgs/image-20250922194012912.png" alt="image-20250922194012912" style="width:50%;" />
</div>

## 功能特点

- ✅ 完美支持中文及其他 Unicode 字符显示
- ✅ 兼容 Windows Git Bash 环境
- ✅ 使用经典树状结构符号（│, ├──, └──）
- ✅ 支持常用命令行参数
- ✅ 处理无权限访问目录，跳过并输出错误信息

## 📖 命令行参数

| 参数         | 全称              | 说明                         |
| ------------ | ----------------- | ---------------------------- |
| `-a`         | `--all`           | 显示所有文件（包括隐藏文件） |
| `-d`         | `--dirs-only`     | 仅显示目录                   |
| `-f`         | `--full-path`     | 显示文件完整路径             |
| `-L <depth>` | `--level <depth>` | 限制目录树的最大显示深度     |
| `-o <file>`  | `--output <file>` | 将输出重定向到指定文件       |
|              | `--nocolor`       | 禁用彩色输出                 |
|              | `--help`          | 显示帮助信息                 |
|              | `--version`       | 显示版本信息                 |

## 安装指南

### 安装到 Git Bash

1. 找到生成的 `tree.exe`：

   ```
   target/release/tree.exe
   ```

2. 复制到 Git Bash 的 bin 目录：

   ```
   C:\Program Files\Git\usr\bin
   ```

3. 重新启动 Git Bash

---

### 构建步骤
1. 克隆仓库：
   ```bash
   git clone https://github.com/sweetwisdom/rust-tree.git
   cd rust-tree
   cargo check
   ```
2. 编译项目：
   ```bash
   cargo build --release
   ```



## 使用示例

### 基本使用
```bash
tree
```

### 显示所有文件（包括隐藏文件）
```bash
tree -a
```

### 只显示目录
```bash
tree -d
```

### 限制遍历深度
```bash
tree -L 2
```

### 显示完整路径
```bash
tree -f
```

### 输出到文件
```bash
tree -o output.txt
```

### 帮助信息
```bash
tree --help
```

### 版本信息
```bash
tree --version
```

## 命令行参数

| 参数 | 描述 |
|------|------|
| `-a` | 显示所有文件（包括隐藏文件） |
| `-d` | 只显示目录 |
| `-f` | 显示文件的完整路径 |
| `-L depth` | 限制遍历深度 |
| `-o filename` | 将输出重定向到文件 |
| `--help` | 显示帮助信息 |
| `--version` | 显示版本信息 |

## 技术细节

- **编码支持**：完全支持 UTF-8 编码，正确处理中文及其他非 ASCII 字符
- **错误处理**：跳过无权限访问的目录，输出错误信息到 stderr
- **退出代码**：成功为 `0`，参数错误为非 `0`

## 测试方法

创建包含中文名称的文件和目录结构：
```bash
mkdir 测试目录
touch 测试目录/中文文件.txt
mkdir 测试目录/子目录
tree
```

## 常见问题

### 中文显示乱码
确保 Git Bash 的字符编码设置为 UTF-8：
1. 右键 Git Bash 标题栏
2. 选择 Options -> Text
3. 设置 Locale 为 `zh_CN` 或 `en_US.UTF-8`
4. 设置 Character set 为 `UTF-8`

### 权限问题
当遇到无权限访问的目录时，工具会跳过并显示错误信息，这属于正常行为。

## 贡献指南

欢迎提交 issue 和 pull request：
1. Fork 项目
2. 创建特性分支 (`git checkout -b feature/your-feature`)
3. 提交更改 (`git commit -am 'Add some feature'`)
4. 推送分支 (`git push origin feature/your-feature`)
5. 创建 Pull Request

