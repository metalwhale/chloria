use anyhow::Result;

mod collect_news;

pub(super) trait Case {
    type Output;

    fn execute(self) -> Result<Self::Output>;
}
