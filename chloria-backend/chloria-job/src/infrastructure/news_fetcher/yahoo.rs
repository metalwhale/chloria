use std::rc::Rc;

use anyhow::Result;
use chrono::{DateTime, Datelike, Duration, Local, TimeZone, Timelike, offset::LocalResult};
use html2text::render::RichDecorator;
use log::{error, info};
use regex::Regex;
use reqwest::blocking::Client;
use scraper::{Html, Selector};
use serde::Deserialize;

use crate::execution::ports::news_fetcher::{FetchNewsArticle, FetchNewsHandler, FetchNewsOutput, NewsFetcher};

// @doc: https://news.yahoo.co.jp/rss.
#[derive(Deserialize)]
struct NewsResponse {
    channel: NewsResponseChannel,
}

#[derive(Deserialize)]
struct NewsResponseChannel {
    // The `item` tag appears multiple times and is parsed into an array.
    #[serde(rename = "item")]
    items: Vec<NewsResponseChannelItem>,
}

#[derive(Deserialize)]
struct NewsResponseChannelItem {
    title: Option<String>,
    link: Option<String>,
    #[serde(rename = "pubDate")]
    pub_date: Option<String>,
    image: Option<String>,
    description: Option<String>,
}

pub(crate) struct YahooClient {
    provider_paths: Vec<String>,
    lookback_days: i64,
}

impl YahooClient {
    pub(crate) fn new(lookback_days: i64, provider_num: Option<usize>) -> Self {
        let selector = Selector::parse("div#contentsWrap ul.sc-578f727a-0.dCyiKg:nth-of-type(3) li a").unwrap(); // ニュース提供社.
        let provider_paths = Self::extract_contents("https://news.yahoo.co.jp/rss", &selector, Some("href"))
            .iter()
            .take(provider_num.unwrap_or(usize::MAX))
            // The href attributes follow the format: "/rss/media/${PROVIDER}/all.xml".
            .map(|href| href.to_owned())
            .collect();
        Self {
            provider_paths,
            lookback_days,
        }
    }

    fn fetch_provider_news(self: Rc<Self>, path: &str) -> Result<Vec<FetchNewsArticle>> {
        let mut articles = vec![];
        let url = format!("https://news.yahoo.co.jp{}", path);
        let response_text = Client::new().get(url).send()?.text()?;
        let response: NewsResponse = serde_xml_rs::from_str(&response_text)?;
        // Links follow the format: "https://news.yahoo.co.jp/articles/${ID}?source=rss"
        // or "https://news.yahoo.co.jp/articles/${ID}/images/${IMAGE_INDEX}?source=rss".
        let link_regex = Regex::new(r"https://news.yahoo.co.jp/articles/(?<id>[^/?]+)")?;
        let selector = Selector::parse("article#uamods .article_body").unwrap();
        let now = Local::now();
        let fetching_time = match now
            .timezone()
            .with_ymd_and_hms(now.year(), now.month(), now.day(), now.hour(), 0, 0)
        {
            LocalResult::Single(rounded_now) => rounded_now,
            _ => now, // Fallback in case of an error when rounding down.
        } - Duration::days(self.lookback_days);
        for item in response.channel.items.into_iter() {
            let published_time = match item.pub_date {
                Some(pub_date) => match DateTime::parse_from_rfc2822(&pub_date) {
                    Ok(published_time) => {
                        let published_time: DateTime<Local> = published_time.into();
                        // Only fetch news published on the specific date.
                        if fetching_time.date_naive() != published_time.date_naive() {
                            continue;
                        }
                        published_time
                    }
                    Err(_) => continue,
                },
                None => continue,
            };
            let (id, content, link) = match item.link {
                Some(link) => match link_regex.captures(&link) {
                    Some(captures) => (
                        captures["id"].to_owned(),
                        // TODO: Extract all content if there are multiple pages.
                        Self::extract_contents(&link, &selector, None).first().cloned(),
                        Some(link),
                    ),
                    None => continue,
                },
                None => continue,
            };
            articles.push(FetchNewsArticle {
                source_name: "Yahoo".to_owned(),
                id,
                link,
                title: item.title,
                short_text: item.description,
                long_text: content,
                image_url: item.image.filter(|u| !u.contains("default.jpg")),
                published_time,
            });
        }
        Ok(articles)
    }

    fn extract_contents(link: &str, selector: &Selector, attribute_name: Option<&str>) -> Vec<String> {
        match (|| -> Result<Html> { Ok(Html::parse_document(&Client::new().get(link).send()?.text()?)) })() {
            Ok(html) => html,
            Err(_) => return vec![],
        }
        .select(selector)
        .filter_map(|element| {
            Some(match attribute_name {
                Some(attribute_name) => element.attr(attribute_name).unwrap_or("").to_owned(),
                None => {
                    // Extract all HTML from the element by default.
                    html2text::from_read_with_decorator(element.html().as_bytes(), usize::MAX, RichDecorator::new())
                        .ok()?
                }
            })
        })
        .collect()
    }
}

impl NewsFetcher for YahooClient {
    fn fetch_news(self: Rc<Self>, handler: FetchNewsHandler) -> Vec<FetchNewsOutput> {
        let mut outputs = vec![];
        for path in &self.provider_paths {
            let path = path.to_owned();
            match self.clone().fetch_provider_news(&path) {
                Ok(articles) => {
                    info!("path=\"{}\", articles.len={}", path, articles.len());
                    for article in articles {
                        outputs.push(handler(article));
                    }
                }
                Err(error) => error!("path=\"{}\", error=\"{}\"", path, error),
            }
        }
        outputs
    }
}
