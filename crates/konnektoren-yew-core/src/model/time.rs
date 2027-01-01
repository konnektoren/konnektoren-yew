use jiff::Timestamp;
use yew::AttrValue;

/// A point in time to show: parsed, or a stored timestamp string.
#[derive(Clone, Debug, PartialEq)]
pub enum TimeValue {
    At(Timestamp),
    /// A stored timestamp string, shown as `YYYY-MM-DD HH:MM`.
    Raw(AttrValue),
}

impl From<Timestamp> for TimeValue {
    fn from(time: Timestamp) -> Self {
        Self::At(time)
    }
}
