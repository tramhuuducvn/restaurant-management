use std::{net::SocketAddr, path::PathBuf};

use anyhow::{Context, Result, bail, ensure};

/// Minimum accepted length for the JWT signing secret.
const MIN_JWT_SECRET_LEN: usize = 32;

/// Runtime configuration, loaded from environment variables.
#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub jwt_secret: String,
    pub bind_addr: SocketAddr,
    pub static_dir: PathBuf,
    pub db_max_connections: u32,
    pub json_logs: bool,
}

impl Config {
    /// Loads configuration from the process environment.
    pub fn from_env() -> Result<Self> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    /// Builds configuration from an arbitrary key lookup. Separated from
    /// `from_env` so it can be unit-tested without touching the process env.
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Result<Self> {
        let database_url = get("DATABASE_URL")
            .filter(|v| !v.trim().is_empty())
            .context("DATABASE_URL must be set")?;

        let jwt_secret = get("JWT_SECRET").context("JWT_SECRET must be set")?;
        ensure!(
            jwt_secret.len() >= MIN_JWT_SECRET_LEN,
            "JWT_SECRET must be at least {MIN_JWT_SECRET_LEN} characters"
        );

        // Render (and most PaaS) injects PORT; default to 8081 for local dev.
        let port: u16 = match get("PORT") {
            Some(raw) => raw
                .parse()
                .with_context(|| format!("invalid PORT: {raw}"))?,
            None => 8081,
        };
        let host = get("HOST").unwrap_or_else(|| "0.0.0.0".to_string());
        let bind_addr: SocketAddr = format!("{host}:{port}")
            .parse()
            .with_context(|| format!("invalid HOST/PORT combination: {host}:{port}"))?;

        let static_dir =
            PathBuf::from(get("STATIC_DIR").unwrap_or_else(|| "../frontend/dist".into()));

        let db_max_connections = match get("DB_MAX_CONNECTIONS") {
            Some(raw) => raw
                .parse::<u32>()
                .with_context(|| format!("invalid DB_MAX_CONNECTIONS: {raw}"))?,
            None => 10,
        };
        if db_max_connections == 0 {
            bail!("DB_MAX_CONNECTIONS must be greater than 0");
        }

        let json_logs = get("LOG_FORMAT").is_some_and(|v| v.eq_ignore_ascii_case("json"));

        Ok(Self {
            database_url,
            jwt_secret,
            bind_addr,
            static_dir,
            db_max_connections,
            json_logs,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn lookup(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect();
        move |key| map.get(key).cloned()
    }

    const SECRET: &str = "0123456789abcdef0123456789abcdef";

    #[test]
    fn loads_minimal_valid_config_with_defaults() {
        let cfg = Config::from_lookup(lookup(&[
            ("DATABASE_URL", "postgres://u:p@localhost/db"),
            ("JWT_SECRET", SECRET),
        ]))
        .unwrap();
        assert_eq!(cfg.bind_addr.port(), 8081);
        assert_eq!(cfg.db_max_connections, 10);
        assert!(!cfg.json_logs);
    }

    #[test]
    fn honours_render_port() {
        let cfg = Config::from_lookup(lookup(&[
            ("DATABASE_URL", "postgres://x"),
            ("JWT_SECRET", SECRET),
            ("PORT", "10000"),
        ]))
        .unwrap();
        assert_eq!(cfg.bind_addr.port(), 10000);
    }

    #[test]
    fn rejects_short_jwt_secret() {
        let err = Config::from_lookup(lookup(&[
            ("DATABASE_URL", "postgres://x"),
            ("JWT_SECRET", "too-short"),
        ]))
        .unwrap_err();
        assert!(err.to_string().contains("at least 32"));
    }

    #[test]
    fn requires_database_url() {
        assert!(Config::from_lookup(lookup(&[("JWT_SECRET", SECRET)])).is_err());
    }
}
