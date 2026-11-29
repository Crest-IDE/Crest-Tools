use anyhow::Result;
use colored::*;

use crate::backend::{parse_xbps_dry_run, XbpsBackend};
use crate::ui::{confirm_prompt, human_bytes, print_error, print_info, print_success};

pub fn run(backend: &XbpsBackend, simulate: bool, auto_yes: bool) -> Result<()> {
    print_info("UPGRADE", "Checking for system package updates...");

    // Step 1: Run dry-run upgrade simulation (-nu)
    let sim_output = backend.execute_output("xbps-install", &["-nu"])?;

    if !sim_output.status.success() {
        let err = String::from_utf8_lossy(&sim_output.stderr);
        let out = String::from_utf8_lossy(&sim_output.stdout);
        let msg = if err.trim().is_empty() { out } else { err };
        print_error(&format!("Upgrade check failed: {}", msg.trim()));
        return Ok(());
    }

    // Step 2: Parse packages to upgrade
    let stdout = String::from_utf8_lossy(&sim_output.stdout);
    let planned = parse_xbps_dry_run(&stdout);

    if planned.is_empty() {
        println!("{}", "All packages are up to date.".bright_green().bold());
        return Ok(());
    }

    let total_download: u64 = planned.iter().map(|p| p.download_size).sum();
    let total_installed: u64 = planned.iter().map(|p| p.installed_size).sum();

    // Step 3: Display pretty preview
    println!();
    println!("{}", "The following packages will be UPGRADED:".bold());
    println!();

    let max_len = planned.iter().map(|p| p.name.len()).max().unwrap_or(12);

    for pkg in &planned {
        println!(
            "  {} {:<width$}  {}",
            "^".cyan().bold(),
            pkg.name.bright_white().bold(),
            pkg.version.yellow(),
            width = max_len + 2
        );
    }

    println!();
    println!(
        "{} {} {} {}",
        "Download:".dimmed(),
        human_bytes(total_download).bright_cyan().bold(),
        "|".dimmed(),
        format!("Disk: +{}", human_bytes(total_installed)).bright_magenta().bold()
    );

    if simulate {
        println!();
        print_info("DRY-RUN", "Simulation complete. No changes were made.");
        return Ok(());
    }

    // Step 4: User confirmation
    if !auto_yes {
        let confirmed = confirm_prompt("Do you want to continue?")?;
        if !confirmed {
            println!("{}", "Operation aborted.".yellow());
            return Ok(());
        }
    }

    println!();
    print_info("UPGRADE", "Applying system updates...");

    let status = backend.execute_interactive("xbps-install", &["-uy"])?;
    if status.success() {
        println!();
        print_success("System packages upgraded successfully!");
    } else {
        print_error(&format!("Upgrade failed with status: {}", status));
    }

    Ok(())
}
