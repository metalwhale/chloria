use std::{cell::RefCell, fs, path::PathBuf, rc::Rc};

use anyhow::Result;
use chrono::{DateTime, Datelike, Duration, Local, TimeZone, Timelike, offset::LocalResult};
use reqwest::blocking::Client;

use crate::execution::{
    cases::Case,
    ports::news_fetcher::{FetchNewsArticle, NewsFetcher},
    workshop::Workshop,
};

type CollectNewsCaseOutput = ();

struct CollectNewsCase {
    news_fetcher: Rc<dyn NewsFetcher>,
    fetching_time: DateTime<Local>,
    news_dir_path: PathBuf,
}

impl Case for CollectNewsCase {
    type Output = CollectNewsCaseOutput;

    fn execute(self) -> Result<Self::Output> {
        let fetching_dir_path = self
            .news_dir_path
            .join(self.news_fetcher.get_name())
            .join(self.fetching_time.format("%Y/%m/%d").to_string());
        fs::create_dir_all(&fetching_dir_path)?;
        let writer = Rc::new(RefCell::new(csv::Writer::from_path(
            fetching_dir_path.join("news.csv"),
        )?));
        self.news_fetcher.fetch_news(
            self.fetching_time,
            Rc::new(RefCell::new(move |article: FetchNewsArticle| {
                if let Some(image_url) = &article.image_url
                    && let Ok(image_bytes) = Client::new().get(image_url).send()?.bytes()
                {
                    fs::write(fetching_dir_path.join(format!("{}.jpg", &article.id)), image_bytes)?;
                };
                let mut writer = writer.borrow_mut();
                writer.serialize(&article)?;
                writer.flush()?;
                Ok(())
            })),
        );
        Ok(())
    }
}

impl Workshop {
    pub(crate) fn execute_collect_news_case(&self, lookback_days: i64) -> Result<CollectNewsCaseOutput> {
        let now = Local::now();
        let fetching_time = match now
            .timezone()
            .with_ymd_and_hms(now.year(), now.month(), now.day(), now.hour(), 0, 0)
        {
            LocalResult::Single(rounded_now) => rounded_now,
            _ => now, // Fallback in case of an error when rounding down.
        } - Duration::days(lookback_days);
        let news_dir_path = self.config.local_storage_path.join("news");
        let case = CollectNewsCase {
            news_fetcher: self.news_fetcher.clone(),
            fetching_time,
            news_dir_path,
        };
        self.run_case(case)
    }
}
