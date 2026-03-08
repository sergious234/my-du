use std::{
    os::fd::AsRawFd, path::{Path, PathBuf}
};


use crate::show::{clear_screen, show_progress};

static mut SCANNED_FILES: usize = 0;

fn update_scanned_files() {
    unsafe {
        SCANNED_FILES += 1;
        show_progress(SCANNED_FILES);
    };
}

#[derive(Debug)]
pub enum FileEntry {
    File {
        name: PathBuf,
        size: u64,
    },
    Dir {
        name: PathBuf,
        size: u64,
        files: Vec<FileEntry>,
        height: usize,
    },
}

impl FileEntry {
    pub fn height(&self) -> Option<usize> {
        if let Self::Dir { height, .. } = self {
            Some(*height)
        } else {
            None
        }
    }

    #[allow(unused)]
    pub fn is_dir(&self) -> bool {
        matches!(self, Self::Dir { .. })
    }

    pub fn get_size(&self) -> u64 {
        match self {
            Self::File { size, .. } | Self::Dir { size, .. } => *size,
        }
    }

    pub fn get_name(&self) -> &Path {
        match self {
            Self::File { name, .. } | Self::Dir { name, .. } => name,
        }
    }
}

fn get_data(entry: &Path) -> Option<(u64, i32)> {
    entry
        .metadata()
        .map(|metadata| {
            (
                metadata.len(),
                std::fs::File::open(entry).expect("Can not open file").as_raw_fd(),
            )
        })
        .ok()
}

fn build_file(path: &Path) -> FileEntry {
    let f = std::fs::File::open(path).expect("Can not open file");
    let fd = path.to_path_buf();
    let size = f.metadata().expect("Can not fetch size").len();

    FileEntry::File { name: fd, size }
}

fn build_dir_rec(path: &Path, limit: usize) -> FileEntry {
    if limit == 0 {
        return FileEntry::Dir {
            name: path.to_path_buf(),
            size: 4 * 1024 * 1024,
            files: vec![],
            height: 0,
        };
    }

    let data = get_data(path).expect("");
    let mut files = vec![];

    for file in path.read_dir().expect("File is not a dir") {
        update_scanned_files();
        let entry = file.expect("Can not open file");
        let file_type = entry.file_type().expect("File is gender fluid");
        if file_type.is_dir() {
            files.push(build_dir_rec(&entry.path(), limit - 1));
        } else if file_type.is_file() {
            files.push(build_file(&entry.path()));
        }
    }

    files.sort_by(|a, b| a.get_name().cmp(b.get_name()));
    let h = files
        .iter()
        .filter_map(FileEntry::height)
        .max()
        .unwrap_or_default();

    FileEntry::Dir {
        name: path.to_path_buf(),
        size: data.0,
        files,
        height: h + 1,
    }
}

pub fn build_tree(path: &Path, levels: Option<usize>) -> FileEntry {
    let levels = levels.unwrap_or(usize::MAX);
    let fs = build_dir_rec(path, levels - 1);
    clear_screen();
    fs
}
