use crate::actions::phone_records::Work;
use crate::actions::stock::{NewStock, Submission};
use crate::http::requests::stock_entries::StockLineInput;

#[laravel::input]
#[validate(anyone)]
pub(super) struct StockData {
    #[serde(rename = "type")]
    #[validate(required)]
    kind: Submission,
    #[validate(required.message("Add at least one product."), max_items(100))]
    lines: Vec<StockLineInput>,
}

impl StockData {
    pub(super) fn work(self, key: &str) -> Work {
        Work::Stock(NewStock {
            submit_key: key.to_owned(),
            kind: self.kind,
            lines: self.lines.into_iter().map(Into::into).collect(),
        })
    }
}
