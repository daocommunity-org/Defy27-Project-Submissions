//! Offline CLI to seed or rotate the singleton root `ADMIN` in `admin_login_allowlist`.
//!
//! Usage:
//! - Initial seed: `cargo run --bin bootstrap_admin -- --email admin@example.com`
//! - Audited rotation: `cargo run --bin bootstrap_admin -- --email new@example.com --rotate --reason "Handover"`

use std::env;
use std::process::ExitCode;

use project_submission::config::Config;
use project_submission::migrations::{Migrator, MigratorTrait};
use project_submission::services::common::bootstrap::{
    BootstrapAdminOptions, BootstrapAdminOutcome, bootstrap_admin,
};
use project_submission::utils::db::connect_db;

fn parse_args(args: impl IntoIterator<Item = String>) -> Result<BootstrapAdminOptions, String> {
    let mut email: Option<String> = None;
    let mut rotate = false;
    let mut reason: Option<String> = None;

    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--email" => {
                email = Some(
                    iter.next()
                        .ok_or_else(|| "Missing value for --email".to_string())?,
                );
            }
            "--rotate" => {
                rotate = true;
            }
            "--reason" => {
                reason = Some(
                    iter.next()
                        .ok_or_else(|| "Missing value for --reason".to_string())?,
                );
            }
            other => return Err(format!("Unknown argument: {other}")),
        }
    }

    let email = email.ok_or_else(|| {
        "Usage: bootstrap_admin --email <approved-email> [--rotate --reason <reason>]".to_string()
    })?;

    Ok(BootstrapAdminOptions {
        email,
        rotate,
        reason,
    })
}

#[tokio::main]
async fn main() -> ExitCode {
    let opts = match parse_args(env::args().skip(1)) {
        Ok(o) => o,
        Err(msg) => {
            eprintln!("{msg}");
            return ExitCode::from(2);
        }
    };

    let config = Config::from_env();
    let db = connect_db(&config.database_url).await;
    if let Err(err) = Migrator::up(&db, None).await {
        eprintln!("Failed to run migrations: {err}");
        return ExitCode::FAILURE;
    }

    match bootstrap_admin(&db, opts).await {
        Ok(BootstrapAdminOutcome::Created(email)) => {
            println!("Bootstrapped root ADMIN allowlist entry for {email}");
            ExitCode::SUCCESS
        }
        Ok(BootstrapAdminOutcome::AlreadyConfigured(email)) => {
            println!("Root ADMIN allowlist is already configured for {email} (no changes)");
            ExitCode::SUCCESS
        }
        Ok(BootstrapAdminOutcome::Rotated {
            old_email,
            new_email,
            revoked_sessions,
        }) => {
            println!(
                "Rotated root ADMIN from {old_email} to {new_email} (revoked {revoked_sessions} active session(s))"
            );
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("bootstrap_admin failed: {err}");
            ExitCode::FAILURE
        }
    }
}
