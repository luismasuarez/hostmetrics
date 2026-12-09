//! Command line interface.

use std::net::IpAddr;
use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use clap::{Args, Parser, Subcommand};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use uuid::Uuid;

use crate::admin::{self, AdminRequest, AdminResponse};
use crate::bootstrap::{self, InitOptions};
use crate::config::Config;
use crate::paths;
use crate::{app, telemetry};

/// Hostmetrics agent.
#[derive(Debug, Parser)]
#[command(
    name = "hostmetrics",
    version,
    about = "Host metrics agent for Android"
)]
pub struct Cli {
    /// Configuration file. Defaults to `$XDG_CONFIG_HOME/hostmetrics/config.toml`.
    #[arg(long, global = true, env = "HOSTMETRICS_CONFIG", value_name = "PATH")]
    pub config: Option<PathBuf>,

    /// Command to execute.
    #[command(subcommand)]
    pub command: Command,
}

/// Available commands.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Create the configuration, database and TLS certificate.
    Init(InitArgs),
    /// Run the agent in the foreground.
    Run,
    /// Create a pairing code through the running daemon.
    Pair(PairArgs),
    /// List paired devices or revoke one.
    Devices(DevicesArgs),
}

/// Arguments of `hostmetrics init`.
#[derive(Debug, Args)]
pub struct InitArgs {
    /// Override the data directory.
    #[arg(long, value_name = "PATH")]
    pub data_dir: Option<PathBuf>,
    /// Override the bind IP address.
    #[arg(long, value_name = "IP")]
    pub bind: Option<String>,
    /// Override the TCP port.
    #[arg(long, value_name = "PORT")]
    pub port: Option<u16>,
    /// Listen on all interfaces and include local IPs in the certificate.
    #[arg(long)]
    pub lan: bool,
    /// Update an existing configuration.
    #[arg(long)]
    pub force: bool,
}

/// Arguments of `hostmetrics pair`.
#[derive(Debug, Args)]
pub struct PairArgs {
    /// Device name hint recorded in the audit log.
    #[arg(long, default_value = "android")]
    pub name: String,
    /// Print the raw JSON response.
    #[arg(long)]
    pub json: bool,
}

/// Arguments of `hostmetrics devices`.
#[derive(Debug, Args)]
pub struct DevicesArgs {
    /// Revoke a device by identifier.
    #[arg(long, value_name = "UUID")]
    pub revoke: Option<Uuid>,
    /// Print the raw JSON response.
    #[arg(long)]
    pub json: bool,
}

/// Executes the parsed command.
pub async fn execute(cli: Cli) -> Result<()> {
    let config_path = paths::resolve_config_path(cli.config);

    match cli.command {
        Command::Init(args) => {
            let report = bootstrap::init(InitOptions {
                config_path,
                data_dir: args.data_dir,
                bind: args.bind,
                port: args.port,
                lan: args.lan,
                force: args.force,
            })?;
            println!("Configuration:   {}", report.config_path.display());
            println!("Data directory:  {}", report.data_dir.display());
            println!("Host ID:         {}", report.host_id);
            println!("Bind address:    {}", report.address);
            println!("TLS fingerprint: {}", report.fingerprint);
            println!();
            println!("Next step: hostmetrics run");
        }
        Command::Run => {
            let config = Config::load(&config_path)
                .with_context(|| format!("load {}", config_path.display()))?;
            telemetry::init();
            app::run(config).await?;
        }
        Command::Pair(args) => pair(&config_path, args).await?,
        Command::Devices(args) => devices(&config_path, args).await?,
    }

    Ok(())
}

async fn pair(config_path: &std::path::Path, args: PairArgs) -> Result<()> {
    let config =
        Config::load(config_path).with_context(|| format!("load {}", config_path.display()))?;
    let response = admin::request(
        &config.socket_path(),
        &AdminRequest::Pair {
            device_name: args.name.clone(),
        },
    )
    .await?;
    ensure_ok(&response)?;

    if args.json {
        println!("{}", serde_json::to_string_pretty(&response)?);
        return Ok(());
    }

    let grant = response
        .pairing
        .context("the daemon returned no pairing code")?;
    println!("Pairing code: {}", grant.code);
    println!("Expires at:   {}", format_time(grant.expires_at));
    println!("Server:       {}", server_url(&config));
    if let Some(tls) = hostmetrics_server::TlsIdentity::load_from_dir(&config.tls_dir())
        .context("read the TLS certificate")?
    {
        println!("Fingerprint:  {}", tls.fingerprint_sha256);
    }
    println!();
    println!("Enter the code in the Android app before it expires.");
    Ok(())
}

async fn devices(config_path: &std::path::Path, args: DevicesArgs) -> Result<()> {
    let config =
        Config::load(config_path).with_context(|| format!("load {}", config_path.display()))?;

    if let Some(device_id) = args.revoke {
        let response =
            admin::request(&config.socket_path(), &AdminRequest::Revoke { device_id }).await?;
        ensure_ok(&response)?;
        if args.json {
            println!("{}", serde_json::to_string_pretty(&response)?);
        } else {
            println!("Device {device_id} revoked.");
        }
        return Ok(());
    }

    let response = admin::request(&config.socket_path(), &AdminRequest::Devices).await?;
    ensure_ok(&response)?;
    if args.json {
        println!("{}", serde_json::to_string_pretty(&response)?);
        return Ok(());
    }

    let devices = response.devices.unwrap_or_default();
    if devices.is_empty() {
        println!("No paired devices.");
        return Ok(());
    }

    println!(
        "{:<36}  {:<20}  {:<8}  {:<8}  CREATED",
        "ID", "NAME", "STATUS", "SCOPES"
    );
    for device in devices {
        let status = if device.is_revoked() {
            "revoked"
        } else {
            "active"
        };
        let scopes = device
            .scopes
            .iter()
            .map(|scope| scope.as_str())
            .collect::<Vec<_>>()
            .join(",");
        println!(
            "{:<36}  {:<20}  {:<8}  {:<8}  {}",
            device.id,
            device.name,
            status,
            scopes,
            format_time(device.created_at)
        );
    }
    Ok(())
}

fn ensure_ok(response: &AdminResponse) -> Result<()> {
    if response.ok {
        return Ok(());
    }
    bail!(
        "{}",
        response
            .error
            .as_deref()
            .unwrap_or("the daemon returned an unknown error")
    )
}

fn format_time(value: OffsetDateTime) -> String {
    value
        .format(&Rfc3339)
        .unwrap_or_else(|_| value.unix_timestamp().to_string())
}

fn server_url(config: &Config) -> String {
    let host = match config.server.bind.as_str() {
        "0.0.0.0" | "::" => local_display_host(),
        other => other.to_owned(),
    };
    let is_ipv6 = host
        .parse::<IpAddr>()
        .map(|address| address.is_ipv6())
        .unwrap_or(false);
    if is_ipv6 {
        format!("https://[{host}]:{}", config.server.port)
    } else {
        format!("https://{host}:{}", config.server.port)
    }
}

fn local_display_host() -> String {
    let addresses = hostmetrics_collectors::local_ip_addresses();
    addresses
        .iter()
        .find(|address| address.is_ipv4() && !address.is_loopback())
        .or_else(|| addresses.iter().find(|address| !address.is_loopback()))
        .map(ToString::to_string)
        .unwrap_or_else(|| hostmetrics_collectors::detect_host_info().hostname)
}
