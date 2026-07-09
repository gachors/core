use dotenvy::dotenv;
use env_logger::Env;

pub fn init_env() {
    dotenv().ok();
    env_logger::Builder::from_env(Env::default().default_filter_or("info")).init();
}
