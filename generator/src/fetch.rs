//! 下载固定 commit（或 `--latest` 最新分支）的 Telegram 官方源文件至 `generator/upstream/`。
use std::fs;
use std::io::{Cursor, Read};
use std::path::Path;
use std::thread;
use std::time::Duration;

use ureq::tls::{RootCerts, TlsConfig};
use ureq::Agent;
use zip::ZipArchive;

struct SourceFile {
    repo: &'static str,
    commit: &'static str,
    branch: &'static str,
    path: &'static str,
    local: &'static str,
}

const FILES: &[SourceFile] = &[
    SourceFile {
        repo: "DrKLO/Telegram",
        commit: "378037ad3c81fe838d8e16fbf3af0b4b58e9f0df",
        branch: "master",
        path: "TMessagesProj/src/main/java/org/telegram/ui/ActionBar/ThemeColors.java",
        local: "ThemeColors.java",
    },
    SourceFile {
        repo: "DrKLO/Telegram",
        commit: "378037ad3c81fe838d8e16fbf3af0b4b58e9f0df",
        branch: "master",
        path: "TMessagesProj/src/main/assets/night.attheme",
        local: "night.attheme",
    },
    SourceFile {
        repo: "desktop-app/lib_ui",
        commit: "ed2c3c7d055c8cd4f4f87d7a0e652aae3115dd14",
        branch: "master",
        path: "ui/colors.palette",
        local: "colors.palette",
    },
    SourceFile {
        repo: "telegramdesktop/tdesktop",
        commit: "763d966fadc94d49dca1f847190595669f4dadff",
        branch: "dev",
        path: "Telegram/Resources/night.tdesktop-theme",
        local: "night.tdesktop-theme",
    },
];

fn download_with_fallback(repo: &str, git_ref: &str, path: &str) -> Result<Vec<u8>, String> {
    let agent = Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(60)))
        .tls_config(
            TlsConfig::builder()
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .build()
        .new_agent();
    let urls = [
        format!("https://raw.githubusercontent.com/{repo}/{git_ref}/{path}"),
        format!("https://fastly.jsdelivr.net/gh/{repo}@{git_ref}/{path}"),
        format!("https://cdn.jsdelivr.net/gh/{repo}@{git_ref}/{path}"),
    ];
    let mut errors = Vec::new();
    for url in &urls {
        for attempt in 0..3 {
            match agent
                .get(url)
                .header("User-Agent", "tg-theme-generator/1.0")
                .call()
            {
                Ok(resp) => {
                    let mut buf = Vec::new();
                    if let Err(err) = resp.into_body().into_reader().read_to_end(&mut buf) {
                        errors.push(format!("{url}: {err}"));
                    } else {
                        return Ok(buf);
                    }
                }
                Err(err) => {
                    errors.push(format!("{url}: {err}"));
                }
            }
            if attempt < 2 {
                thread::sleep(Duration::from_secs(1u64 << attempt));
            }
        }
    }
    Err(errors.join("; "))
}

pub fn run_fetch(upstream_dir: &Path, latest: bool) -> Result<(), String> {
    fs::create_dir_all(upstream_dir).map_err(|e| format!("failed to create upstream dir: {e}"))?;
    for f in FILES {
        let git_ref = if latest { f.branch } else { f.commit };
        let short_ref = &git_ref[..git_ref.len().min(12)];
        println!("{:<24} <- {}@{}", f.local, f.repo, short_ref);
        let data = download_with_fallback(f.repo, git_ref, f.path)?;
        fs::write(upstream_dir.join(f.local), &data)
            .map_err(|e| format!("failed to write {}: {e}", f.local))?;

        if f.local.ends_with(".tdesktop-theme") {
            let mut archive = ZipArchive::new(Cursor::new(&data))
                .map_err(|e| format!("failed to open {}: {e}", f.local))?;
            let mut entry = archive
                .by_name("colors.tdesktop-theme")
                .map_err(|e| format!("missing colors.tdesktop-theme: {e}"))?;
            let mut colors_bytes = Vec::new();
            entry
                .read_to_end(&mut colors_bytes)
                .map_err(|e| format!("failed to read colors.tdesktop-theme: {e}"))?;
            let nightdt_dir = upstream_dir.join("nightdt");
            fs::create_dir_all(&nightdt_dir).map_err(|e| e.to_string())?;
            fs::write(nightdt_dir.join("colors.tdesktop-theme"), &colors_bytes)
                .map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}
