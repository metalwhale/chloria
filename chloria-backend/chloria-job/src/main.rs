use std::{env, path::PathBuf, rc::Rc};

use anyhow::Result;
use env_logger::Env;

use crate::{
    execution::workshop::{Config, Workshop},
    infrastructure::news_fetcher::yahoo::YahooClient,
    interface::commander::Commander,
};

mod domain;
mod execution;
mod infrastructure;
mod interface;

fn main() -> Result<()> {
    // Read env vars.
    env_logger::init_from_env(Env::new().filter("CHLORIA_LOG_LEVEL"));
    let chloria_job_lookback_days = env::var("CHLORIA_JOB_LOOKBACK_DAYS")
        .unwrap_or("1".to_owned())
        .parse()?;

    // Initialize infrastructure.
    let news_fetcher = Rc::new(YahooClient::new(
        env::var("CHLORIA_JOB_YAHOO_PROVIDER_NUM")
            .ok()
            .and_then(|n| n.trim().parse().ok()),
    ));

    // Initialize execution.
    let workshop = Workshop::new(
        news_fetcher,
        Config {
            local_storage_path: PathBuf::from(
                env::var("CHLORIA_LOCAL_STORAGE_PATH").unwrap_or("/tmp/storage".to_owned()),
            ),
        },
    )?;

    // Initialize interface.
    let commander = Commander::new(&workshop);
    commander.collect_news(chloria_job_lookback_days)?;
    Ok(())
}
