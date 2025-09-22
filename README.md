# Rust Tree Command Line Tool

A tree-style directory structure display tool written in Rust, optimized for Windows Git Bash environment with full support for Chinese filenames and directory names.

<div style="display: flex;align-items: center;gap:10px;">
  <img src=".imgs/image-20250922193902442.png" alt="image-20250922194012912" style="width:50%;" />
   <img src=".imgs/image-20250922194012912.png" alt="image-20250922194012912" style="width:50%;" />
</div>


[中文说明](./README.zh-CN.md)



## Features

- ✅ Perfect support for Chinese and other Unicode characters
- ✅ Compatible with Windows Git Bash environment
- ✅ Uses classic tree structure symbols (│, ├──, └──)
- ✅ Supports common command line parameters
- ✅ Handles permission-denied directories gracefully (skips and reports errors)

##  📖Command Options

| Option       | Long              | Description                                   |
| ------------ | ----------------- | --------------------------------------------- |
| `-a`         | `--all`           | List all files, including hidden ones         |
| `-d`         | `--dirs-only`     | List directories only                         |
| `-f`         | `--full-path`     | Print the full path prefix for each file      |
| `-L <depth>` | `--level <depth>` | Limit the display depth of the directory tree |
| `-o <file>`  | `--output <file>` | Write output to a file instead of stdout      |
|              | `--nocolor`       | Disable colorized output                      |
|              | `--help`          | Show help message                             |
|              | `--version`       | Show version information                      |

## Installation Guide

### Install to Git Bash
1. Locate the generated `tree.exe`:
   ```
   target/release/tree.exe
   ```
2. Copy to Git Bash's bin directory:
   ```
   C:\Program Files\Git\usr\bin
   ```
3. Restart Git Bash

---



### Build Steps
1. Clone the repository:
   ```bash
   git clone https://github.com/sweetwisdom/rust-tree.git
   cd rust-tree
   ```
2. Compile the project:
   ```bash
   cargo build --release --target x86_64-pc-windows-gnu
   ```



## Usage Examples

### Basic Usage
```bash
tree
```

### Show All Files (Including Hidden Files)
```bash
tree -a
```

### Show Directories Only
```bash
tree -d
```

### Limit Traversal Depth
```bash
tree -L 2
```

### Show Full Paths
```bash
tree -f
```

### Output to File
```bash
tree -o output.txt
```

### Help Information
```bash
tree --help
```

### Version Information
```bash
tree --version
```

## Command Line Parameters

| Parameter | Description |
|-----------|-------------|
| `-a` | Show all files (including hidden files) |
| `-d` | Show directories only |
| `-f` | Show full paths of files |
| `-L depth` | Limit traversal depth |
| `-o filename` | Redirect output to file |
| `--help` | Show help information |
| `--version` | Show version information |

## Technical Details

- **Encoding Support**: Full UTF-8 support, correctly handles Chinese and other non-ASCII characters
- **Error Handling**: Skips permission-denied directories and outputs error messages to stderr
- **Exit Codes**: 0 for success, non-zero for parameter errors

## Testing

Create a directory structure with Chinese names:
```bash
mkdir 测试目录
touch 测试目录/中文文件.txt
mkdir 测试目录/子目录
tree
```

## Frequently Asked Questions

### Chinese Characters Display as Garbage
Ensure Git Bash character encoding is set to UTF-8:
1. Right-click Git Bash title bar
2. Select Options -> Text
3. Set Locale to `zh_CN` or `en_US.UTF-8`
4. Set Character set to `UTF-8`

### Permission Issues
When encountering permission-denied directories, the tool will skip them and display error messages, which is normal behavior.

## Contributing

Welcome to submit issues and pull requests:
1. Fork the project
2. Create a feature branch (`git checkout -b feature/your-feature`)
3. Commit your changes (`git commit -am 'Add some feature'`)
4. Push to the branch (`git push origin feature/your-feature`)
5. Create a Pull Request

