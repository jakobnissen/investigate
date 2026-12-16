use chrono::Local;
use clap::Parser;
use git2::Repository;

use std::ffi::OsString;
use std::fs::create_dir;
use std::path::Path;

const DIRECTORIES: [&str; 7] = ["src", "raw", "results", "paper", "tmp", "cache", "choices"];

fn write(path: &Path, string: &str) {
    std::fs::write(path, string.as_bytes())
        .unwrap_or_else(|_| panic!("Error when creating file {:?}", path))
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => "".to_owned(),
        Some(char) => {
            let mut result: String = char.to_uppercase().collect();
            result.extend(chars);
            result
        }
    }
}

fn make_readme(path: &Path, project_name: &str, author: &Option<String>) {
    let date = Local::now().format("%Y-%m-%d").to_string();

    // Add top of Readme
    let mut content = format!(
        include_str!("../templates/readme"),
        project_name = project_name,
        author = match author {
            None => "".to_owned(),
            Some(name) => format!("Author: {}\n", name),
        },
        date = date
    );

    // Add directory content, taken from main README.md...
    let readme = include_str!("../README.md");
    let mut lines = readme.lines();
    // ... From first "# Directory structure" ...
    for line in lines.by_ref() {
        if line.trim() == "## Directory structure" {
            content.push_str(line);
            content.push('\n');
            break;
        }
    }
    // ... to next header.
    for line in lines {
        if line.starts_with("## ") {
            break;
        }
        content.push_str(line);
        content.push('\n');
    }
    write(path, &content)
}

fn make_dirs(path: &Path) {
    create_dir(path)
        .unwrap_or_else(|_| panic!("Error when creating main project directory: {:?}", path));
    for subdir in DIRECTORIES {
        create_dir(path.join(subdir))
            .unwrap_or_else(|_| panic!("Error when creating sub-directory: {:?}", path));
    }
}

fn get_author() -> Option<String> {
    git2::Config::open_default()
        .ok()?
        .get_string("user.name")
        .ok()
}

#[derive(Parser)]
#[command(version, author, about)]
struct Options {
    /// Path to project dir to create
    dirname: OsString, // if None, try to init current dir

    /// Project name (default: same as <DIRNAME>)
    #[arg(short, long)]
    name: Option<String>,
}

fn main() {
    let args = Options::parse();
    let path = Path::new(&args.dirname);
    let project_name = if let Some(name) = args.name {
        name
    } else {
        args.dirname
            .to_str()
            .unwrap_or_else(|| {
                eprint!(
                    "Error: Project name {:?} is not a normal UTF-8 string",
                    args.dirname
                );
                std::process::exit(1)
            })
            .to_owned()
    };
    if project_name.is_empty() {
        eprint!("Error: Project name cannot be empty");
        std::process::exit(1)
    }
    let capitalized_project = capitalize(&project_name);
    make_dirs(path);
    Repository::init(path).expect("Error when initializing git repo:");
    let author = get_author();
    if author.is_none() {
        eprintln!(
            "Warning: Could not extract author name from global git config.\n\
            Set it with git config --global user.name \"FIRST_NAME LAST_NAME\""
        )
    }

    write(
        &path.join(".gitignore"),
        include_str!("../templates/gitignore"),
    );
    make_readme(&path.join("README.md"), &capitalized_project, &author);
}
