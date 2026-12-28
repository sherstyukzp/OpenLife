use crate::config::Config;
use mdns_sd::{ServiceDaemon, ServiceInfo};
use openlife_core::{MDNS_TYPE, SERVICE_NAME, VERSION};

pub fn announce(cfg: &Config) {
    let port = cfg.port();
    match try_announce(port) {
        Ok(()) => tracing::info!(port, "mDNS _openlife._tcp announced"),
        Err(err) => tracing::warn!(error = %err, "mDNS announce skipped"),
    }
}

fn try_announce(port: u16) -> Result<(), String> {
    let mdns = ServiceDaemon::new().map_err(|e| e.to_string())?;
    let hostname = hostname();
    let props = [("version", VERSION), ("lan", "true")];
    let service = ServiceInfo::new(
        MDNS_TYPE,
        SERVICE_NAME,
        &format!("{hostname}.local."),
        "",
        port,
        &props[..],
    )
    .map_err(|e| e.to_string())?
    .enable_addr_auto();
    mdns.register(service).map_err(|e| e.to_string())?;
    std::mem::forget(mdns);
    Ok(())
}

fn hostname() -> String {
    std::env::var("HOSTNAME").unwrap_or_else(|_| "openlife".into())
}
