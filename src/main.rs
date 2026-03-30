use clap::{Arg, Command};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use ansi_term::Colour::{Blue, Green, White, Fixed};
use ignore::gitignore::{Gitignore, GitignoreBuilder};

fn default_ignores() -> Vec<&'static str> {
    vec![".git", "node_modules", "dist", "target", ".idea", ".vscode", ".ignore"]
}

fn build_gitignore(root: &Path, ignores: Vec<&'static str>) -> Gitignore {
    let mut builder = GitignoreBuilder::new(root);
    for pattern in ignores {
        let _ = builder.add_line(None, pattern);
    }
    builder.build().expect("Failed to build gitignore")
}

fn print_tree(
    path: &Path,
    prefix: String,
    depth: usize,
    max_depth: Option<usize>,
    show_all: bool,
    only_dirs: bool,
    full_path: bool,
    writer: &mut dyn Write,
    color: bool,
    gitignore: &Gitignore,
    root: &Path,
) {
    if let Some(max) = max_depth {
        if depth > max {
            return;
        }
    }

    let entries = match fs::read_dir(path) {
        Ok(entries) => entries,
        Err(_) => return,
    };

    let mut entries: Vec<_> = entries.filter_map(Result::ok).collect();

    // 使用 ignore 库过滤
    entries.retain(|e| {
        let entry_path = e.path();
        let is_dir = entry_path.is_dir();
        let relative_path = entry_path.strip_prefix(root).ok();
        
        // 检查是否被忽略
        if let Some(rel_path) = relative_path {
            let matched = gitignore.matched_path_or_any_parents(rel_path, is_dir);
            if matched.is_ignore() {
                return false;
            }
        }

        // 仅列出目录（如果使用 -d 选项）
        if only_dirs && !is_dir {
            return false;
        }
        
        // 过滤隐藏文件（如果未使用 -a 选项）
        if !show_all {
            if let Some(name) = e.file_name().to_str() {
                if name.starts_with('.') {
                    return false;
                }
            }
        }
        
        true
    });

    // 排序：目录优先，其次按名字
    entries.sort_by(|a, b| {
        let a_is_dir = a.path().is_dir();
        let b_is_dir = b.path().is_dir();
        match (a_is_dir, b_is_dir) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a.file_name().cmp(&b.file_name()),
        }
    });

    let count = entries.len();
    for (i, entry) in entries.into_iter().enumerate() {
        let file_name = entry.file_name();
        let file_name = file_name.to_string_lossy();

        let is_last = i == count - 1;
        let branch = if is_last { "└── " } else { "├── " };

        let display_name = if full_path {
            entry.path().display().to_string()
        } else {
            file_name.to_string()
        };

        // 彩色输出
        let styled_name = if color {
            if entry.path().is_dir() {
                Blue.bold().paint(display_name).to_string()
            } else if cfg!(unix) && is_executable(&entry.path()) {
                Green.paint(display_name).to_string()
            } else if display_name.starts_with('.') {
                Fixed(8).paint(display_name).to_string() // 灰色
            } else {
                White.paint(display_name).to_string()
            }
        } else {
            display_name
        };

        writeln!(writer, "{}{}{}", prefix, branch, styled_name).unwrap();

        if entry.path().is_dir() {
            let new_prefix = if is_last {
                format!("{}    ", prefix)
            } else {
                format!("{}│   ", prefix)
            };

            print_tree(
                &entry.path(),
                new_prefix,
                depth + 1,
                max_depth,
                show_all,
                only_dirs,
                full_path,
                writer,
                color,
                gitignore,
                root,
            );
        }
    }
}

#[cfg(unix)]
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    if let Ok(meta) = fs::metadata(path) {
        let perm = meta.permissions();
        perm.mode() & 0o111 != 0
    } else {
        false
    }
}

#[cfg(not(unix))]
fn is_executable(_path: &Path) -> bool {
    false
}

fn main() {
    let matches = Command::new("tree-rs")
        .version("1.0.0")
        .about("A tree command implemented in Rust with UTF-8 + color support")
        .arg(
            Arg::new("all")
                .short('a')
                .long("all")
                .help("All files are listed, include hidden ones")
                .action(clap::ArgAction::SetTrue),
        )
        .arg(
            Arg::new("dirs-only")
                .short('d')
                .long("dirs-only")
                .help("List directories only")
                .action(clap::ArgAction::SetTrue),
        )
        .arg(
            Arg::new("full-path")
                .short('f')
                .long("full-path")
                .help("Print the full path prefix for each file")
                .action(clap::ArgAction::SetTrue),
        )
        .arg(
            Arg::new("level")
                .short('L')
                .long("level")
                .value_name("depth")
                .help("Max display depth of the directory tree"),
        )
        .arg(
            Arg::new("output")
                .short('o')
                .long("output")
                .value_name("filename")
                .help("Send output to filename"),
        )
        .arg(
            Arg::new("nocolor")
                .long("nocolor")
                .help("Disable colorized output")
                .action(clap::ArgAction::SetTrue),
        )
        .arg(
            Arg::new("path")
                .default_value(".")
                .help("Root directory of the tree"),
        )
        .get_matches();

    let show_all = matches.get_flag("all");
    let only_dirs = matches.get_flag("dirs-only");
    let full_path = matches.get_flag("full-path");
    let no_color = matches.get_flag("nocolor");
    let max_depth = matches
        .get_one::<String>("level")
        .and_then(|v| v.parse::<usize>().ok());
    let output = matches.get_one::<String>("output");
    let path = PathBuf::from(matches.get_one::<String>("path").unwrap());

    // 构建忽略规则
    let ignores = default_ignores();
    let gitignore = build_gitignore(&path, ignores);

    if let Some(file) = output {
        let mut f = fs::File::create(file).expect("Unable to create file");
        writeln!(f, "{}", path.display()).unwrap();
        print_tree(
            &path,
            String::new(),
            1,
            max_depth,
            show_all,
            only_dirs,
            full_path,
            &mut f,
            false, // 文件输出不用彩色
            &gitignore,
            &path,
        );
    } else {
        let stdout = io::stdout();
        let mut handle = stdout.lock();
        writeln!(handle, "{}", path.display()).unwrap();
        print_tree(
            &path,
            String::new(),
            1,
            max_depth,
            show_all,
            only_dirs,
            full_path,
            &mut handle,
            !no_color, // 默认启用彩色
            &gitignore,
            &path,
        );
    }
}
