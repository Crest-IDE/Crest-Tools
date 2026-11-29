use anyhow::Result;
use colored::*;
use comfy_table::Cell;

use crate::backend::{split_pkg_version, XbpsBackend};
use crate::ui::{create_table, print_error, print_info};

pub fn run(backend: &XbpsBackend) -> Result<()> {
    print_info("LIST", "Fetching installed packages...");

    let output = backend.execute_output("xbps-query", &["-l"])?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        print_error(&format!("Failed to retrieve packages: {}", err.trim()));
        return Ok(());
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let lines: Vec<&str> = stdout.lines().filter(|l| !l.trim().is_empty()).collect();

    let mut table = create_table(vec!["Package Name", "Installed Version"]);

    for line in &lines {
        // Void xbps-query -l format:
        // ii acl-2.4.0_1                      Access Control List filesystem support
        let mut parts = line.split_whitespace();
        let _state = parts.next();
        if let Some(pkg_ver) = parts.next() {
            let (pkg, ver) = split_pkg_version(pkg_ver);
            table.add_row(vec![
                Cell::new(pkg).fg(comfy_table::Color::Green),
                Cell::new(ver).fg(comfy_table::Color::Yellow),
            ]);
        }
    }

    println!("{table}");
    println!(
        "{} {}",
        "Total installed packages:".dimmed(),
        lines.len().to_string().bright_cyan().bold()
    );
    Ok(())
}
