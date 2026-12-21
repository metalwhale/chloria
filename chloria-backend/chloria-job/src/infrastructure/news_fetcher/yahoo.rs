use std::rc::Rc;

use crate::execution::ports::news_fetcher::{FetchNewsHandler, FetchNewsOutput, NewsFetcher};

pub(crate) struct YahooClient {}

impl YahooClient {
    pub(crate) fn new() -> Self {
        Self {}
    }
}

impl NewsFetcher for YahooClient {
    fn fetch_news(self: Rc<Self>, handler: FetchNewsHandler) -> Vec<FetchNewsOutput> {
        vec![]
    }
}
