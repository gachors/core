use anyhow::Result;
use dotenvy::dotenv;
use envconfig::Envconfig;

#[derive(Envconfig)]
pub struct Env {
    #[envconfig(from = "CARGO_PKG_NAME")]
    pub service_name: String,

    #[envconfig(from = "CARGO_PKG_VERSION")]
    pub service_version: String,
}

pub fn init_env() -> Result<Env> {
    // Load environment variables from `.env` file if it exists
    dotenv().ok();

    // Initialize the logger with a default log level of `info`
    // Can be adjusted via `RUST_LOG` environment variable
    let log_level = env_logger::Env::default().default_filter_or("info");
    env_logger::Builder::from_env(log_level).init();

    let env = Env::init_from_env()?;

    Ok(env)
}
