mod autopair;
mod check;
mod color;
mod fetch;
mod fixers;
mod gen;
mod gen_android;
mod gen_desktop;
mod gen_ios;
mod package;
mod pairs;
mod ramps;
mod spec;

use std::path::{Path, PathBuf};
use std::process;

fn locate_generator_dir() -> Result<PathBuf, String> {
    if let Ok(cwd) = std::env::current_dir() {
        if cwd.join("ios_template.tgios-theme").is_file() {
            return Ok(cwd);
        }
        if cwd.join("generator/ios_template.tgios-theme").is_file() {
            return Ok(cwd.join("generator"));
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        let mut cur = exe.parent();
        while let Some(dir) = cur {
            if dir.join("ios_template.tgios-theme").is_file() {
                return Ok(dir.to_path_buf());
            }
            cur = dir.parent();
        }
    }
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    if manifest_dir.join("ios_template.tgios-theme").is_file() {
        return Ok(manifest_dir.to_path_buf());
    }
    Err("unable to locate generator directory containing ios_template.tgios-theme".to_string())
}

fn usage() {
    eprintln!(
        "Usage:\n  tg-theme fetch [--latest]\n  tg-theme gen [out_dir]\n  tg-theme check [theme_dir] [--same-as other_dir]\n  tg-theme package [themes_dir] [zip_path]\n  tg-theme preview-data [out_dir]"
    );
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || matches!(args[0].as_str(), "-h" | "--help") {
        usage();
        return;
    }
    if matches!(args[0].as_str(), "-V" | "--version") {
        println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        return;
    }

    let gen_dir = match locate_generator_dir() {
        Ok(d) => d,
        Err(err) => {
            eprintln!("Error: {err}");
            process::exit(1);
        }
    };
    let repo_dir = gen_dir.parent().unwrap_or(&gen_dir).to_path_buf();
    let upstream_dir = gen_dir.join("upstream");

    let res = match args[0].as_str() {
        "fetch" => {
            let latest = args[1..].iter().any(|a| a == "--latest");
            fetch::run_fetch(&upstream_dir, latest)
        }
        "gen" => {
            let out_dir = args
                .get(1)
                .map(PathBuf::from)
                .unwrap_or_else(|| gen_dir.join("out"));
            gen::run_gen(&gen_dir, &upstream_dir, &out_dir)
        }
        "preview-data" => {
            let out_dir = args
                .get(1)
                .map(PathBuf::from)
                .unwrap_or_else(|| gen_dir.join("out"));
            gen::write_preview_data(&out_dir)
        }
        "check" => {
            let mut pos = Vec::new();
            let mut same_as: Option<PathBuf> = None;
            let mut i = 1;
            while i < args.len() {
                if args[i] == "--same-as" {
                    if let Some(next) = args.get(i + 1) {
                        same_as = Some(PathBuf::from(next));
                        i += 2;
                        continue;
                    }
                    eprintln!("Error: --same-as requires a path");
                    process::exit(2);
                }
                pos.push(args[i].clone());
                i += 1;
            }
            let theme_dir = pos
                .first()
                .map(PathBuf::from)
                .unwrap_or_else(|| repo_dir.join("themes"));
            check::run_check(&gen_dir, &upstream_dir, &theme_dir, same_as.as_deref())
        }
        "package" => {
            let themes_dir = args
                .get(1)
                .map(PathBuf::from)
                .unwrap_or_else(|| repo_dir.join("themes"));
            let zip_path = args
                .get(2)
                .map(PathBuf::from)
                .unwrap_or_else(|| gen_dir.join("out").join("Discord-Telegram-Themes.zip"));
            package::run_package(&repo_dir, &themes_dir, &zip_path)
        }
        other => {
            eprintln!("Unknown subcommand: {other}");
            usage();
            process::exit(2);
        }
    };

    if let Err(err) = res {
        if err != "theme check failed" {
            eprintln!("Error: {err}");
        }
        process::exit(1);
    }
}
