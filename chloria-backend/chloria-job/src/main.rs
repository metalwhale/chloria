use std::rc::Rc;

use anyhow::Result;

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
    // Initialize infrastructure.
    let news_fetcher = Rc::new(YahooClient::new());

    // Initialize execution.
    let workshop = Workshop::new(news_fetcher, Config {});

    // Initialize interface.
    let commander = Commander::new(&workshop);
    commander.collect_news()?;
    Ok(())
}
