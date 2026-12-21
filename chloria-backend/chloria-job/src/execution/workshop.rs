use std::rc::Rc;

use anyhow::Result;

use crate::execution::{cases::Case, ports::news_fetcher::NewsFetcher};

pub(crate) struct Config {}

pub(crate) struct Workshop {
    pub(super) news_fetcher: Rc<dyn NewsFetcher>,
}

impl Workshop {
    pub(crate) fn new(news_fetcher: Rc<dyn NewsFetcher>, config: Config) -> Self {
        Self { news_fetcher }
    }

    pub(super) fn run_case<C: Case>(&self, case: C) -> Result<C::Output> {
        case.execute()
    }
}
