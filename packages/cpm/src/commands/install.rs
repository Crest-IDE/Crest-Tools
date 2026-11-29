use anyhow::Result;
use colored::*;

use crate::backend::{parse_xbps_dry_run, XbpsBackend};
use crate::ui::{confirm_prompt, human_bytes, print_error, print_info, print_success};

pub fn run(backend: &XbpsBackend, packages: &[String], simulate: bool, auto_yes: bool) -> Result<()> {
    if packages.is_empty() {
        print_error("No packages specified to install.");
        return Ok(());
    }

    // Step 1: Run dry-run (-n)
    let mut sim_args = vec!["-n"];
    for p in packages {
        sim_args.push(p.as_str());
    }

    let sim_output = backend.execute_output("xbps-install", &sim_args)?;

    if !sim_output.status.success() {
        let err = String::from_utf8_lossy(&sim_output.stderr);
        let out = String::from_utf8_lossy(&sim_output.stdout);
        print_error("Unable to resolve package dependencies:");
        if !err.is_empty() {
            eprintln!("{}", err.trim().red());
        } else {
            eprintln!("{}", out.trim().red());
        }
        return Ok(());
    }

    // Step 2: Parse planned operations and sizes from xbps-install -n output
    let stdout = String::from_utf8_lossy(&sim_output.stdout);
    let planned = parse_xbps_dry_run(&stdout);

    if planned.is_empty() {
        print_info("INFO", "All requested packages are already installed and up to date.");
        return Ok(());
    }

    let total_download: u64 = planned.iter().map(|p| p.download_size).sum();
    let total_installed: u64 = planned.iter().map(|p| p.installed_size).sum();

    // Step 3: Display pretty interactive preview
    println!();
    println!("{}", "The following packages will be INSTALLED / UPGRADED:".bold());
    println!();

    let max_len = planned.iter().map(|p| p.name.len()).max().unwrap_or(12);

    for pkg in &planned {
        let symbol = if pkg.action == "update" {
            "^".cyan().bold()
        } else {
            "+".green().bold()
        };

        println!(
            "  {} {:<width$}  {}",
            symbol,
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

    // Step 4: User confirmation prompt
    if !auto_yes {
        let confirmed = confirm_prompt("Do you want to continue?")?;
        if !confirmed {
            println!("{}", "Operation aborted.".yellow());
            return Ok(());
        }
    }

    println!();
    print_info("INSTALL", "Applying changes...");

    // Step 5: Execute actual installation (-y since user already confirmed)
    let mut real_args = vec!["-y"];
    for p in packages {
        real_args.push(p.as_str());
    }

    let status = backend.execute_interactive("xbps-install", &real_args)?;
    if status.success() {
        println!();
        print_success("Package(s) installed/upgraded successfully!");
    } else {
        print_error(&format!("Installation exited with status: {}", status));
    }

    Ok(())
}
