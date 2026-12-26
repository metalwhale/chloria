use std::{cell::RefCell, rc::Rc};

use anyhow::Result;
use chrono::{DateTime, Local};
use serde::Serialize;

#[derive(Serialize)]
pub(crate) struct FetchNewsArticle {
    pub(crate) source_name: String,        // Code name of the source used to fetch the news.
    pub(crate) id: String,                 // Unique ID for news from the same source.
    pub(crate) link: Option<String>,       // Link to the original content.
    pub(crate) title: Option<String>,      // Title of the content.
    pub(crate) short_text: Option<String>, // Short description or summary of the content.
    pub(crate) long_text: Option<String>,  // Full text or detailed content.
    pub(crate) image_url: Option<String>,  // Url of representative image in the original content.
    pub(crate) published_time: DateTime<Local>, // Date and time when the news was published.
}

pub(crate) type FetchNewsOutput = Result<()>;
pub(crate) type FetchNewsHandler = Rc<RefCell<dyn FnMut(FetchNewsArticle) -> FetchNewsOutput>>;

pub(crate) trait NewsFetcher {
    fn fetch_news(self: Rc<Self>, fetching_time: DateTime<Local>, handler: FetchNewsHandler) -> Vec<FetchNewsOutput>;
}
