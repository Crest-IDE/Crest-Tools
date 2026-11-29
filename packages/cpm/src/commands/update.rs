use anyhow::Result;
use comfy_table::Cell;
use indicatif::{ProgressBar, ProgressStyle};
use std::time::Duration;

use crate::backend::XbpsBackend;
use crate::ui::{create_table, print_error, print_success};

pub fn run(backend: &XbpsBackend) -> Result<()> {
    let pb = ProgressBar::new_spinner();
    pb.set_style(
        ProgressStyle::default_spinner()
            .tick_chars("⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏ ")
            .template("{spinner:.green} {msg}")
            .expect("Invalid spinner template"),
    );
    pb.enable_steady_tick(Duration::from_millis(80));
    pb.set_message("Synchronizing XBPS package repositories...".to_string());

    let output = backend.execute_output("xbps-install", &["-S"])?;
    pb.finish_and_clear();

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        let out = String::from_utf8_lossy(&output.stdout);
        let msg = if err.trim().is_empty() { out } else { err };
        print_error(&format!("Update failed: {}", msg.trim()));
        return Ok(());
    }

    // Query configured repositories for a clean summary table
    if let Ok(repo_out) = backend.execute_output("xbps-query", &["-L"]) {
        if repo_out.status.success() {
            let stdout = String::from_utf8_lossy(&repo_out.stdout);
            let mut table = create_table(vec!["Packages", "Repository"]);

            for line in stdout.lines() {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                if let Some((count, repo)) = trimmed.split_once(char::is_whitespace) {
                    table.add_row(vec![
                        Cell::new(count.trim()).fg(comfy_table::Color::Green),
                        Cell::new(repo.trim()),
                    ]);
                }
            }

            if table.row_iter().len() > 0 {
                println!("{table}");
            }
        }
    }

    print_success("Package database is up to date!");
    Ok(())
}
