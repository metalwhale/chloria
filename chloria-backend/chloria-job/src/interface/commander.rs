use anyhow::Result;

use crate::execution::workshop::Workshop;

pub(crate) struct Commander<'c> {
    workshop: &'c Workshop,
}

impl<'c> Commander<'c> {
    pub(crate) fn new(workshop: &'c Workshop) -> Self {
        Self { workshop }
    }

    pub(crate) fn collect_news(&self, lookback_days: i64) -> Result<()> {
        self.workshop.execute_collect_news_case(lookback_days)?;
        Ok(())
    }
}
