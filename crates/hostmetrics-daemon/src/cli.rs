//! Command line interface.

use std::io::IsTerminal;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use clap::{Args, Parser, Subcommand};
use hostmetrics_auth::PairingGrant;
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
    /// Configure LAN, start the service and pair a device with a QR code.
    Onboard(OnboardArgs),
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

/// Arguments of `hostmetrics onboard`.
#[derive(Debug, Args)]
pub struct OnboardArgs {
    /// Override the bind IP address.
    #[arg(long, value_name = "IP")]
    pub bind: Option<String>,
    /// Override the TCP port.
    #[arg(long, value_name = "PORT")]
    pub port: Option<u16>,
    /// URL to embed in the QR code (defaults to the first LAN address).
    #[arg(long, value_name = "URL")]
    pub url: Option<String>,
    /// Device name hint recorded in the audit log.
    #[arg(long, default_value = "android")]
    pub name: String,
    /// Configure only; do not start the systemd service.
    #[arg(long)]
    pub no_start: bool,
    /// Do not render the QR code.
    #[arg(long)]
    pub no_qr: bool,
    /// Print the QR payload as JSON instead of the QR itself.
    #[arg(long)]
    pub json: bool,
}

/// Arguments of `hostmetrics pair`.
#[derive(Debug, Args)]
pub struct PairArgs {
    /// Device name hint recorded in the audit log.
    #[arg(long, default_value = "android")]
    pub name: String,
    /// URL to embed in the QR code (defaults to the first LAN address).
    #[arg(long, value_name = "URL")]
    pub url: Option<String>,
    /// Do not render the QR code.
    #[arg(long)]
    pub no_qr: bool,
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
        Command::Onboard(args) => onboard(&config_path, args).await?,
        Command::Devices(args) => devices(&config_path, args).await?,
    }

    Ok(())
}

async fn pair(config_path: &Path, args: PairArgs) -> Result<()> {
    let config =
        Config::load(config_path).with_context(|| format!("load {}", config_path.display()))?;
    let response = admin::request(
        &config.socket_path(),
        &AdminRequest::Pair {
            device_name: args.name.clone(),
        },
    )
    .await
    .with_context(|| daemon_hint(&config))?;
    ensure_ok(&response)?;

    if args.json {
        println!("{}", serde_json::to_string_pretty(&response)?);
        return Ok(());
    }

    let grant = response
        .pairing
        .context("the daemon returned no pairing code")?;
    print_pairing(&config, &grant, args.url.as_deref(), args.no_qr, false)
}

/// One-command setup: enable LAN, initialize state, start the service and
/// print a pairing QR that the Android app can scan.
async fn onboard(config_path: &Path, args: OnboardArgs) -> Result<()> {
    let report = bootstrap::init(InitOptions {
        config_path: config_path.to_path_buf(),
        data_dir: None,
        bind: args.bind.clone(),
        port: args.port,
        lan: true,
        force: true,
    })?;
    let config =
        Config::load(config_path).with_context(|| format!("load {}", config_path.display()))?;

    println!("Configuration:   {}", report.config_path.display());
    println!("Data directory:  {}", report.data_dir.display());
    println!("Bind address:    {}", report.address);
    println!("TLS fingerprint: {}", report.fingerprint);

    if !adopt_system_user(config_path, &config) {
        println!();
        println!("warning: could not hand ownership to the hostmetrics user;");
        println!(
            "run as root or: sudo chown -R hostmetrics:hostmetrics {}",
            config.storage.data_dir.display()
        );
    }

    if args.no_start {
        println!();
        println!("Next steps:");
        println!("  sudo systemctl enable --now hostmetrics");
        println!(
            "  {} pair --name {}",
            command_prefix(config_path),
            args.name
        );
        return Ok(());
    }

    if let Err(error) = start_systemd_service() {
        println!();
        println!("warning: could not start hostmetrics.service: {error}");
        println!("Start it manually with:");
        println!("  sudo systemctl enable --now hostmetrics");
        println!("Then create the QR with:");
        println!(
            "  {} pair --name {}",
            command_prefix(config_path),
            args.name
        );
        return Ok(());
    }
    let grant = wait_for_pairing(&config, &args.name).await?;
    print_pairing(&config, &grant, args.url.as_deref(), args.no_qr, args.json)
}

async fn request_pairing(config: &Config, name: &str) -> Result<PairingGrant> {
    let response = admin::request(
        &config.socket_path(),
        &AdminRequest::Pair {
            device_name: name.to_owned(),
        },
    )
    .await
    .with_context(|| daemon_hint(config))?;
    ensure_ok(&response)?;
    response
        .pairing
        .context("the daemon returned no pairing code")
}

fn daemon_hint(config: &Config) -> String {
    format!(
        "connect to the daemon at {}; is it running? for a system install, run as the service user (sudo -u hostmetrics)",
        config.socket_path().display()
    )
}

async fn wait_for_pairing(config: &Config, name: &str) -> Result<PairingGrant> {
    let mut last_error = None;
    for _ in 0..100 {
        match request_pairing(config, name).await {
            Ok(grant) => return Ok(grant),
            Err(error) => {
                last_error = Some(error);
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        }
    }
    Err(last_error.unwrap_or_else(|| anyhow!("the daemon did not become ready")))
}

fn print_pairing(
    config: &Config,
    grant: &PairingGrant,
    url_override: Option<&str>,
    no_qr: bool,
    json: bool,
) -> Result<()> {
    let url = match url_override {
        Some(url) => url.trim_end_matches('/').to_owned(),
        None => server_url(config),
    };
    let fingerprint = read_fingerprint(config)?;

    if json {
        let payload = serde_json::json!({
            "v": 1,
            "url": url,
            "fingerprint_sha256": fingerprint,
            "code": grant.code,
            "expires_at": grant.expires_at,
        });
        println!("{}", serde_json::to_string_pretty(&payload)?);
        return Ok(());
    }

    println!("Pairing code: {}", grant.code);
    println!("Expires at:   {}", format_time(grant.expires_at));
    println!("Server:       {url}");
    if let Some(fingerprint) = fingerprint.as_deref() {
        println!("Fingerprint:  {fingerprint}");
    }

    if no_qr {
        println!();
        println!("Enter the code in the Android app before it expires.");
        return Ok(());
    }

    if url_override.is_none() && is_loopback_url(&url) {
        println!();
        println!("warning: the QR points to loopback; the phone cannot reach it.");
        println!("Use `hostmetrics onboard` or `hostmetrics pair --url https://<lan-ip>:<port>`.");
    }

    match fingerprint {
        Some(fingerprint) => {
            let payload = pairing_payload(&url, &fingerprint, &grant.code);
            println!();
            println!("Scan this QR with the app:");
            println!();
            println!("{}", render_qr(&payload)?);
            println!();
            println!("Or type the code {}. It expires in 5 minutes.", grant.code);
        }
        None => {
            println!();
            println!("No TLS certificate found; cannot build the pairing QR.");
            println!("Enter the code in the Android app before it expires.");
        }
    }
    Ok(())
}

fn is_loopback_url(url: &str) -> bool {
    url.starts_with("https://127.")
        || url.starts_with("https://[::1]")
        || url.starts_with("https://localhost")
}

fn read_fingerprint(config: &Config) -> Result<Option<String>> {
    Ok(
        hostmetrics_server::TlsIdentity::load_from_dir(&config.tls_dir())
            .context("read the TLS certificate")?
            .map(|identity| identity.fingerprint_sha256),
    )
}

fn pairing_payload(url: &str, fingerprint: &str, code: &str) -> String {
    serde_json::json!({
        "v": 1,
        "url": url,
        "fingerprint_sha256": fingerprint,
        "code": code,
    })
    .to_string()
}

/// Renders the QR with block characters. On a terminal it forces black on
/// white so the code stays scannable on dark themes.
fn render_qr(payload: &str) -> Result<String> {
    let code = qrcode::QrCode::new(payload.as_bytes())
        .map_err(|error| anyhow!("encode the pairing QR: {error}"))?;
    let rendered = code
        .render::<qrcode::render::unicode::Dense1x2>()
        .dark_color(qrcode::render::unicode::Dense1x2::Dark)
        .light_color(qrcode::render::unicode::Dense1x2::Light)
        .build();
    if std::io::stdout().is_terminal() {
        Ok(rendered
            .lines()
            .map(|line| format!("\u{1b}[30;47m{line}\u{1b}[0m"))
            .collect::<Vec<_>>()
            .join("\n"))
    } else {
        Ok(rendered)
    }
}

/// Gives the system service account access to the files created as root.
fn adopt_system_user(config_path: &Path, config: &Config) -> bool {
    let user_exists = std::process::Command::new("id")
        .args(["-u", "hostmetrics"])
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false);
    if !user_exists {
        return true;
    }
    let data = std::process::Command::new("chown")
        .arg("-R")
        .arg("hostmetrics:hostmetrics")
        .arg(&config.storage.data_dir)
        .status()
        .map(|status| status.success())
        .unwrap_or(false);
    let config_owner = std::process::Command::new("chown")
        .arg("root:hostmetrics")
        .arg(config_path)
        .status()
        .map(|status| status.success())
        .unwrap_or(false);
    let config_mode = std::process::Command::new("chmod")
        .arg("0640")
        .arg(config_path)
        .status()
        .map(|status| status.success())
        .unwrap_or(false);
    data && config_owner && config_mode
}

fn start_systemd_service() -> Result<()> {
    for args in [
        ["enable", "--no-ask-password", "hostmetrics"],
        ["restart", "--no-ask-password", "hostmetrics"],
    ] {
        let status = std::process::Command::new("systemctl")
            .args(args)
            .status()
            .context("run systemctl")?;
        if !status.success() {
            bail!("systemctl {} exited with {status}", args[0]);
        }
    }
    Ok(())
}

async fn devices(config_path: &std::path::Path, args: DevicesArgs) -> Result<()> {
    let config =
        Config::load(config_path).with_context(|| format!("load {}", config_path.display()))?;

    if let Some(device_id) = args.revoke {
        let response = admin::request(&config.socket_path(), &AdminRequest::Revoke { device_id })
            .await
            .with_context(|| daemon_hint(&config))?;
        ensure_ok(&response)?;
        if args.json {
            println!("{}", serde_json::to_string_pretty(&response)?);
        } else {
            println!("Device {device_id} revoked.");
        }
        return Ok(());
    }

    let response = admin::request(&config.socket_path(), &AdminRequest::Devices)
        .await
        .with_context(|| daemon_hint(&config))?;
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

fn command_prefix(config_path: &Path) -> String {
    if config_path == paths::default_config_path() {
        "hostmetrics".to_owned()
    } else {
        format!("hostmetrics --config {}", config_path.display())
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairing_payload_matches_the_android_contract() -> Result<()> {
        let payload = pairing_payload("https://192.168.1.10:7878", "AA:BB:CC", "ABCD-EF01-2345");
        let value: serde_json::Value = serde_json::from_str(&payload)?;
        assert_eq!(value["v"].as_u64(), Some(1));
        assert_eq!(value["url"], "https://192.168.1.10:7878");
        assert_eq!(value["fingerprint_sha256"], "AA:BB:CC");
        assert_eq!(value["code"], "ABCD-EF01-2345");
        Ok(())
    }

    #[test]
    fn qr_renders_block_graphics() -> Result<()> {
        let qr = render_qr(&pairing_payload(
            "https://host:7878",
            "AA:BB",
            "ABCD-EF01-2345",
        ))?;
        assert!(qr.lines().count() > 10);
        assert!(qr.contains('█') || qr.contains('▀') || qr.contains('▄'));
        Ok(())
    }

    #[test]
    fn onboard_is_parsed_as_a_command() -> Result<()> {
        let cli = Cli::try_parse_from(["hostmetrics", "onboard", "--no-start"])?;
        assert!(matches!(cli.command, Command::Onboard(_)));
        Ok(())
    }

    #[test]
    fn detects_loopback_urls() {
        assert!(is_loopback_url("https://127.0.0.1:7878"));
        assert!(is_loopback_url("https://[::1]:7878"));
        assert!(is_loopback_url("https://localhost:7878"));
        assert!(!is_loopback_url("https://192.168.1.10:7878"));
    }
}
