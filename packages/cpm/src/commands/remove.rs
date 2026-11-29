use anyhow::Result;
use colored::*;

use crate::backend::{parse_xbps_dry_run, XbpsBackend};
use crate::ui::{confirm_prompt, human_bytes, print_error, print_info, print_success};

pub fn run(backend: &XbpsBackend, packages: &[String], simulate: bool, auto_yes: bool) -> Result<()> {
    if packages.is_empty() {
        print_error("No packages specified to remove.");
        return Ok(());
    }

    // Step 1: Run dry-run (-n)
    let mut sim_args = vec!["-n"];
    for p in packages {
        sim_args.push(p.as_str());
    }

    let sim_output = backend.execute_output("xbps-remove", &sim_args)?;

    if !sim_output.status.success() {
        let err = String::from_utf8_lossy(&sim_output.stderr);
        let out = String::from_utf8_lossy(&sim_output.stdout);
        print_error("Unable to resolve removal dependencies:");
        if !err.is_empty() {
            eprintln!("{}", err.trim().red());
        } else {
            eprintln!("{}", out.trim().red());
        }
        return Ok(());
    }

    // Step 2: Parse packages to remove
    let stdout = String::from_utf8_lossy(&sim_output.stdout);
    let planned = parse_xbps_dry_run(&stdout);

    if planned.is_empty() {
        print_info("INFO", "None of the specified packages are currently installed.");
        return Ok(());
    }

    let total_freed: u64 = planned.iter().map(|p| p.installed_size).sum();

    // Step 3: Display pretty preview
    println!();
    println!("{}", "The following packages will be REMOVED:".bold());
    println!();

    let max_len = planned.iter().map(|p| p.name.len()).max().unwrap_or(12);

    for pkg in &planned {
        println!(
            "  {} {:<width$}  {}",
            "-".red().bold(),
            pkg.name.bright_white().bold(),
            pkg.version.yellow(),
            width = max_len + 2
        );
    }

    println!();
    println!(
        "{} {}",
        "Disk space to be freed:".dimmed(),
        human_bytes(total_freed).bright_red().bold()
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
    print_info("REMOVE", "Removing packages...");

    // Step 5: Execute actual removal (-y since user already confirmed)
    let mut real_args = vec!["-y"];
    for p in packages {
        real_args.push(p.as_str());
    }

    let status = backend.execute_interactive("xbps-remove", &real_args)?;
    if status.success() {
        println!();
        print_success("Package(s) removed successfully!");
    } else {
        print_error(&format!("Removal exited with status: {}", status));
    }

    Ok(())
}
