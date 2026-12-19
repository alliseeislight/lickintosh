mod app;
mod capture;
mod fs;

use rust_glass::prelude::*;
use std::path::PathBuf;

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut capture_path = None;
    let mut view = 0;
    let mut start = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--capture" => {
                i += 1;
                capture_path = Some(args.get(i).ok_or("--capture needs a path")?.clone());
            }
            "--view" => {
                i += 1;
                view = if args.get(i).map(String::as_str) == Some("list") { 1 } else { 0 };
            }
            other => start = Some(PathBuf::from(other)),
        }
        i += 1;
    }
    let finder = app::Finder::with_options(start, view);
    if let Some(path) = capture_path {
        return capture::capture(finder, &path, 1040, 660);
    }
    let options = Options { title: "Finder".into(), size: (1040.0, 660.0), min_size: (680.0, 420.0), ..Default::default() };
    run(options, finder)
}
