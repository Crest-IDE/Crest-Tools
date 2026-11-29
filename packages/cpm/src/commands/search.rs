use anyhow::Result;
use colored::*;
use comfy_table::Cell;

use crate::backend::{split_pkg_version, XbpsBackend};
use crate::ui::{create_table, print_error, print_info};

pub fn run(backend: &XbpsBackend, query: &str) -> Result<()> {
    print_info("SEARCH", &format!("Searching for '{}'...", query.bright_yellow()));

    let output = backend.execute_output("xbps-query", &["-Rs", query])?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let lines: Vec<&str> = stdout.lines().filter(|l| !l.trim().is_empty()).collect();

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        if lines.is_empty() && err.trim().is_empty() {
            println!("{}", "No packages found matching your query.".dimmed());
            return Ok(());
        }
        print_error(&format!("Search failed: {}", err.trim()));
        return Ok(());
    }

    if lines.is_empty() {
        println!("{}", "No packages found matching your query.".dimmed());
        return Ok(());
    }

    let mut table = create_table(vec!["Status", "Package", "Version", "Description"]);

    for line in lines {
        // Void xbps-query -Rs format:
        // [-] htop-3.5.3_1 Interactive process viewer
        // [*] bash-5.3_2 GNU Bourne Again Shell
        let trimmed = line.trim();
        let (status, rest) = if let Some((st, r)) = trimmed.split_once(char::is_whitespace) {
            (st, r.trim_start())
        } else {
            ("[-]", trimmed)
        };

        let (pkg_ver, desc) = if let Some((pv, d)) = rest.split_once(char::is_whitespace) {
            (pv, d.trim_start())
        } else {
            (rest, "-")
        };

        let (pkg_name, version) = split_pkg_version(pkg_ver);
        let status_cell = if status == "[*]" {
            Cell::new("installed").fg(comfy_table::Color::Cyan)
        } else {
            Cell::new("available").fg(comfy_table::Color::DarkGrey)
        };

        table.add_row(vec![
            status_cell,
            Cell::new(pkg_name).fg(comfy_table::Color::Green),
            Cell::new(version).fg(comfy_table::Color::Yellow),
            Cell::new(desc),
        ]);
    }

    println!("{table}");
    Ok(())
}
