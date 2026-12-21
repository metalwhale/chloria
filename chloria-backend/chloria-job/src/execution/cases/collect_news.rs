use std::rc::Rc;

use anyhow::Result;

use crate::execution::{cases::Case, ports::news_fetcher::NewsFetcher, workshop::Workshop};

type CollectNewsCaseOutput = ();

struct CollectNewsCase {
    news_fetcher: Rc<dyn NewsFetcher>,
}

impl Case for CollectNewsCase {
    type Output = CollectNewsCaseOutput;

    fn execute(self) -> Result<Self::Output> {
        self.news_fetcher.fetch_news(Rc::new(move |article| Ok(())));
        Ok(())
    }
}

impl Workshop {
    pub(crate) fn execute_collect_news_case(&self) -> Result<CollectNewsCaseOutput> {
        let case = CollectNewsCase {
            news_fetcher: self.news_fetcher.clone(),
        };
        self.run_case(case)
    }
}
