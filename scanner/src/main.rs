use anyhow::Result;
use serde::Serialize;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

const VIDEO_ROOT: &str = "/mnt/d/chrome";
const DEFAULT_POSTER: &str = "https://images.unsplash.com/photo-1489599849927-2ee91cede3ba?q=80&w=1000&auto=format&fit=crop";

#[derive(Serialize, Debug)]
#[serde(tag = "type")]
#[serde(rename_all = "lowercase")]
enum FileNode {
    Movie {
        title: String,
        file: String,
        poster: String,
    },
    Folder {
        name: String,
        children: Vec<FileNode>,
    },
}

fn main() -> Result<()> {
    println!("🚀 开始扫描本地目录: {}", VIDEO_ROOT);

    let root_path = Path::new(VIDEO_ROOT);
    if !root_path.exists() {
        eprintln!("❌ 错误: 目录不存在 {}", VIDEO_ROOT);
        return Ok(());
    }

    // Recursively scan the directory
    let nodes = scan_directory(root_path, root_path)?;

    // Serialize to JSON
    let json_output = serde_json::to_string_pretty(&nodes)?;
    let mut file = File::create("movies.json")?;
    file.write_all(json_output.as_bytes())?;

    println!("✅ 扫描完成! 已生成 movies.json");
    Ok(())
}

fn scan_directory(dir: &Path, root: &Path) -> Result<Vec<FileNode>> {
    let mut nodes = Vec::new();
    let valid_exts = ["mp4", "mkv", "avi", "mov"];

    if dir.is_dir() {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            let file_name = entry.file_name().to_string_lossy().to_string();

            if path.is_dir() {
                // Recursively scan subdirectories
                let children = scan_directory(&path, root)?;
                if !children.is_empty() {
                    nodes.push(FileNode::Folder {
                        name: file_name,
                        children,
                    });
                }
            } else {
                // Check for video files
                if let Some(ext) = path.extension() {
                    if let Some(ext_str) = ext.to_str() {
                        if valid_exts.contains(&ext_str.to_lowercase().as_str()) {
                            // Calculate relative path for the "file" field
                            // If root is /a/b and file is /a/b/c/d.mp4, relative is c/d.mp4
                            let relative_path = path.strip_prefix(root)?.to_string_lossy().replace('\\', "/");
                            
                            let title = path.file_stem()
                                .unwrap_or_else(|| std::ffi::OsStr::new(&file_name))
                                .to_string_lossy()
                                .to_string();

                            nodes.push(FileNode::Movie {
                                title,
                                file: relative_path, // Path relative to the server root
                                poster: DEFAULT_POSTER.to_string(),
                            });
                        }
                    }
                }
            }
        }
    }

    // Sort nodes: folders first, then files, alphabetically
    nodes.sort_by(|a, b| {
        match (a, b) {
            (FileNode::Folder { .. }, FileNode::Movie { .. }) => std::cmp::Ordering::Less,
            (FileNode::Movie { .. }, FileNode::Folder { .. }) => std::cmp::Ordering::Greater,
            (FileNode::Folder { name: n1, .. }, FileNode::Folder { name: n2, .. }) => n1.cmp(n2),
            (FileNode::Movie { title: t1, .. }, FileNode::Movie { title: t2, .. }) => t1.cmp(t2),
        }
    });

    Ok(nodes)
}
