mod cli;
mod claude;
mod config;
mod email;
mod error;
mod perplexity;
mod pushover;
mod state;
mod ui;

use clap::Parser;
use cli::{Cli, Commands};
use error::{ExitStatus, HeadsupError};
use std::process::ExitCode;

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();

    // Set up logging based on verbosity
    setup_logging(cli.verbose, cli.quiet, cli.log_format.as_deref());

    // Set quiet mode for UI output
    ui::set_quiet_mode(cli.quiet);

    // Run command
    let result = run_command(cli).await;

    match result {
        Ok(status) => status.into(),
        Err(e) => {
            ui::print_error(&e.to_string());
            e.exit_status().into()
        }
    }
}

async fn run_command(cli: Cli) -> Result<ExitStatus, HeadsupError> {
    // Handle global dry-run flag
    let dry_run = cli.dry_run;

    match cli.command {
        Some(Commands::Check {
            subject,
            dry_run: cmd_dry_run,
            force,
            no_notify,
        }) => {
            cli::run_check(subject, dry_run || cmd_dry_run, force, no_notify).await
        }

        Some(Commands::Notify {
            dry_run: cmd_dry_run,
            digest,
        }) => {
            cli::run_notify(dry_run || cmd_dry_run, digest)
        }

        Some(Commands::Subjects { command }) => {
            cli::run_subjects(command).await?;
            Ok(ExitStatus::Success)
        }

        Some(Commands::Config { command }) => {
            cli::run_config(command)?;
            Ok(ExitStatus::Success)
        }

        Some(Commands::State { command }) => {
            cli::run_state(command)?;
            Ok(ExitStatus::Success)
        }

        Some(Commands::History {
            subject,
            limit,
            json,
        }) => {
            cli::run_history(subject, limit, json)?;
            Ok(ExitStatus::Success)
        }

        Some(Commands::Init { force, email }) => {
            cli::run_init(force, email)?;
            Ok(ExitStatus::Success)
        }

        Some(Commands::TestNotify) => {
            run_test_notification()?;
            Ok(ExitStatus::Success)
        }

        None => {
            // No command - check if config exists, run init if not
            if !config::config_exists()? {
                ui::print_info("Welcome to Headsup!");
                ui::print_info("Let's set up your configuration.");
                println!();
                cli::run_init(false, None)?;
            } else {
                // Show help
                use clap::CommandFactory;
                let mut cmd = Cli::command();
                cmd.print_help().ok();
            }
            Ok(ExitStatus::Success)
        }
    }
}

fn run_test_notification() -> Result<(), HeadsupError> {
    let cfg = config::load_config()?;

    match cfg.notification_method {
        config::NotificationMethod::Email => {
            ui::print_info("Validating email configuration...");
            email::validate_email_config(&cfg.email)?;

            ui::print_info("Sending test email...");
            email::send_test_email(&cfg.email)?;

            ui::print_success(&format!("Test email sent to {}", cfg.email.to));
        }
        config::NotificationMethod::Pushover => {
            ui::print_info("Validating Pushover configuration...");
            pushover::validate_pushover_config(&cfg.pushover)?;

            ui::print_info("Sending test Pushover notification...");
            pushover::send_test_pushover(&cfg.pushover)?;

            ui::print_success("Test Pushover notification sent");
        }
    }
    Ok(())
}

fn setup_logging(verbose: u8, quiet: bool, format: Option<&str>) {
    use tracing_subscriber::{fmt, prelude::*, EnvFilter};

    let level = if quiet {
        "error"
    } else {
        match verbose {
            0 => "warn",
            1 => "info",
            2 => "debug",
            _ => "trace",
        }
    };

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new(level));

    match format {
        Some("json") => {
            tracing_subscriber::registry()
                .with(filter)
                .with(fmt::layer().json())
                .init();
        }
        _ => {
            tracing_subscriber::registry()
                .with(filter)
                .with(fmt::layer().without_time().with_target(false))
                .init();
        }
    }
}
