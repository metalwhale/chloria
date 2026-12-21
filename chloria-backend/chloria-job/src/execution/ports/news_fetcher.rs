use std::rc::Rc;

use anyhow::Result;

pub(crate) struct FetchNewsArticle {}

pub(crate) type FetchNewsOutput = Result<()>;
pub(crate) type FetchNewsHandler = Rc<dyn Fn(FetchNewsArticle) -> FetchNewsOutput>;

pub(crate) trait NewsFetcher {
    fn fetch_news(self: Rc<Self>, handler: FetchNewsHandler) -> Vec<FetchNewsOutput>;
}
