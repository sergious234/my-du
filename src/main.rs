mod show;
use crate::show::{show_fs, show_sum};

mod parse_args;
use crate::parse_args::{Args, Mode};

mod data_struct;
use crate::data_struct::build_tree;

fn main() {
    let app = Args::parse();
    let build_fs = |depth| build_tree(&app.path, depth);
    match app.mode {
        Mode::Tree { depth } => {
            let fs = build_fs(depth);
            show_fs(fs, app.size_format);
        }
        Mode::Sum => {
            let fs = build_fs(None);
            show_sum(fs, app.size_format);
        }
    }
}
