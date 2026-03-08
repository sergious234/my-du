use std::{
    cell::OnceCell,
    collections::VecDeque,
    io::{Write, stdout},
    path::Path,
};

use crate::data_struct::FileEntry;

const GIGA: u64 = 1024 * 1024 * 1024;
const MEGA: u64 = 1024 * 1024;
const KILO: u64 = 1024;

thread_local! {static FORMAT: OnceCell<SizeFormat> = const { OnceCell::new() }}

#[derive(Debug, Clone)]
pub enum SizeFormat {
    Byte,
    Kilo,
    Mega,
    Giga,
    Auto,
}

fn format_float(n: f64) -> String {
    format!("{n:.2}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_string()
}

#[allow(clippy::cast_precision_loss)]
fn format_size(size: u64) -> String {
    match FORMAT.with(|f| f.get().cloned().expect("")) {
        SizeFormat::Byte => format!("{size}  "),
        SizeFormat::Kilo => format!("{:>8}KB ", format_float(size as f64 / 1024f64)),
        SizeFormat::Mega => format!("{:>8}MB ", format_float(size as f64 / 1024f64 / 1024f64)),
        SizeFormat::Giga => format!(
            "{:>8}GB ",
            format_float(size as f64 / 1024f64 / 1024f64 / 1024f64)
        ),
        SizeFormat::Auto => {
            let (suff, div) = if size >= GIGA {
                ("GB", GIGA)
            } else if size >= MEGA {
                ("MB", MEGA)
            } else if size >= KILO {
                ("KB", KILO)
            } else {
                ("B ", 1)
            };
            format!("{:>8}{suff} ", format_float(size as f64 / div as f64))
        }
    }
}

fn format_name(name: &Path) -> String {
    name.file_name()
        .map_or(".".to_string(), |n| n.to_string_lossy().to_string())
}

fn find_longest_name(files: &[FileEntry]) -> usize {
    files
        .iter()
        .map(|k| {
            k.get_name()
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .chars()
                .count()
        })
        .max()
        .unwrap_or_default()
}

fn format_decor(file: &FileEntry, is_last: bool) -> &'static str {
    if let FileEntry::Dir { files: subs, .. } = &file {
        if subs.is_empty() && is_last {
            "└──"
        } else if subs.is_empty() {
            "├──"
        } else if is_last {
            "└─┬"
        } else {
            "├─┬"
        }
    } else if is_last {
        "└──"
    } else {
        "├──"
    }
}

fn format_padding(old_padding: &str, im_last: bool) -> String {
    let mut new_padding = old_padding.to_string();
    if im_last {
        new_padding.push_str("  ");
    } else {
        new_padding.push_str("│ ");
    }

    new_padding
}

fn show_rec(fs: FileEntry, name_padding: usize, prefix: &str, pad: &str, im_last: bool) {
    println!(
        "{}{pad}{}{:<name_padding$}",
        format_size(fs.get_size()),
        prefix,
        format_name(fs.get_name()),
    );

    match fs {
        FileEntry::Dir { files, .. } => {
            let longes_name = find_longest_name(&files);
            let files_len = files.len();
            let next_is_last = |idx| idx == files_len - 1;

            for (idx, file) in files.into_iter().enumerate() {
                let last = next_is_last(idx);
                let decor = format_decor(&file, next_is_last(idx));
                let new_padding = format_padding(pad, im_last);

                show_rec(file, longes_name, decor, &new_padding, last);
            }
        }
        FileEntry::File { .. } => {}
    }
}

pub fn show_fs(fs: FileEntry, size_format: SizeFormat) {
    let _ = FORMAT.with(|f| f.set(size_format));
    show_rec(fs, 0, "──┬", "", true);
}

pub fn add_sizes(entry: FileEntry) -> u64 {
    let mut total = 0;
    let mut opens = VecDeque::new();
    opens.push_back(entry);

    while !opens.is_empty() {
        if let Some(current) = opens.pop_front() {
            total += current.get_size();
            if let FileEntry::Dir { files, .. } = current {
                opens.extend(files);
            }
        }
    }

    total
}

pub fn show_sum(fs: FileEntry, size_format: SizeFormat) {
    let _ = FORMAT.with(|f| f.set(size_format));
    let total = format_size(add_sizes(fs));
    println!("{total}");
}

pub fn clear_screen() {
    //print!("\x1B[2J\x1B[H");
    print!("\n\n");
    let _ = stdout().flush();
}

pub fn show_progress(current: usize) {
    print!("\r{current} files scanned");
    let _ = stdout().flush();
}
