use std::{path::PathBuf, process::exit};
use crate::show::SizeFormat;

const PATH_SHORT: &str = "-p";
const PATH_LONG: &str = "--path";

const SF_SHORT: &str = "-f";
const SF_LONG: &str = "--format";

const HEIGHT_SHORT: &str = "-d";
const HEIGHT_LONG: &str = "--max-depth";

const SUM_SHORT: &str = "-s";
const SUM_LONG: &str = "--sum";

const TREE_SHORT: &str = "-t";
const TREE_LONG: &str = "--tree";

const HELP_MSG: &str = "
mydu — disk usage analyzer

USAGE:
    mydu [MODE] [OPTIONS]

DESCRIPTION:
    A lightweight disk usage (du) style utility that analyzes directory sizes
    and either prints a formatted tree view or the total size.

MODES:
    -s, --sum
            Show only the total size of the specified path.

    -t, --tree
            Print directory sizes recursively in a pretty tree format.
            This is the default mode if none is specified.

OPTIONS:
    -p, --path <PATH>
            Path to analyze.
            Defaults to the current working directory.

    -d, --max-depth <DEPTH>
            Maximum directory depth to traverse.
            0 means only the specified path.
            Only valid in tree mode.
            If not provided, traverses all subdirectories.

    -f, --format <FORMAT>
            Size output format.
            Possible values:
                B  (Bytes)
                K  (Kilobytes)
                M  (Megabytes)
                G  (Gigabytes)
                A  (Auto, default)

    -h, --help
            Print this help message and exit.

EXAMPLES:
    mydu
    mydu --sum
    mydu --tree -d 2
    mydu -p /var/log --sum
    mydu --tree -p /home/user -f M
";

pub enum Mode {
    Tree { depth: Option<usize> },
    Sum,
}

pub struct Args {
    pub path: PathBuf,
    pub size_format: SizeFormat,
    pub mode: Mode,
}

impl Args {
    pub fn parse() -> Self {
        let args: Vec<String> = std::env::args().skip(1).collect();

        Self::parse_help_flag(&args);

        let path = Self::parse_path(&args)
            .unwrap_or_else(|| manage_wrong_args("Path is missing or wrong"));
        let size_format =
            Self::parse_format(&args).unwrap_or_else(|| manage_wrong_args("Invalid size format"));
        let mode = Self::parse_mode(&args);

        Self {
            path,
            size_format,
            mode,
        }
    }

    fn parse_help_flag(args: &[String]) {
        if args.iter().any(|a| a == "-h" || a == "--help") {
            println!("{HELP_MSG}");
            exit(0);
        }
    }

    fn parse_mode(args: &[String]) -> Mode {
        let sum_flag = args.iter().any(|e| e == SUM_SHORT || e == SUM_LONG);
        let tree_flag = args.iter().any(|e| e == TREE_SHORT || e == TREE_LONG);

        if sum_flag && tree_flag {
            manage_wrong_args("Cannot use --sum and --tree together");
        }

        if sum_flag {
            return Mode::Sum;
        }

        let depth = Self::parse_height(args);

        Mode::Tree { depth }
    }

    fn parse_path(args: &[String]) -> Option<PathBuf> {
        let path_flag: Option<PathBuf> = args
            .iter()
            .position(|e| *e == PATH_SHORT || *e == PATH_LONG)
            .map(|idx| args.get(idx + 1).unwrap().into());

        if path_flag.is_none() {
            let no_flag = PathBuf::from(args.first()?);
            if no_flag.exists() {
                Some(no_flag)
            } else {
                None
            }
        } else {
            path_flag
        }
    }

    fn parse_height(args: &[String]) -> Option<usize> {
        let h_flag = args
            .iter()
            .position(|e| *e == HEIGHT_SHORT || *e == HEIGHT_LONG)?;
        let h = args.get(h_flag + 1)?.parse::<usize>().ok()?;
        Some(h)
    }

    fn parse_format(args: &[String]) -> Option<SizeFormat> {
        let size_flag = args.iter().position(|e| *e == SF_SHORT || *e == SF_LONG);

        match size_flag.map(|idx| args.get(idx + 1).unwrap().as_str()) {
            Some("B") => Some(SizeFormat::Byte),
            Some("K") => Some(SizeFormat::Kilo),
            Some("M") => Some(SizeFormat::Mega),
            Some("G") => Some(SizeFormat::Giga),
            Some("A") | None => Some(SizeFormat::Auto),
            Some(_) => None,
        }
    }
}

fn manage_wrong_args(msg: &str) -> ! {
    println!("{HELP_MSG}\n");
    println!("{msg}");
    exit(-1)
}
