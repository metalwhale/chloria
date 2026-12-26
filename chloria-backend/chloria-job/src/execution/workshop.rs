use std::{fs, path::PathBuf, rc::Rc};

use anyhow::Result;

use crate::execution::{cases::Case, ports::news_fetcher::NewsFetcher};

pub(crate) struct Config {
    pub(crate) local_storage_path: PathBuf,
}

pub(crate) struct Workshop {
    pub(super) news_fetcher: Rc<dyn NewsFetcher>,
    pub(super) config: Config,
}

impl Workshop {
    pub(crate) fn new(news_fetcher: Rc<dyn NewsFetcher>, config: Config) -> Result<Self> {
        fs::create_dir_all(&config.local_storage_path)?;
        Ok(Self { news_fetcher, config })
    }

    pub(super) fn run_case<C: Case>(&self, case: C) -> Result<C::Output> {
        case.execute()
    }
}
