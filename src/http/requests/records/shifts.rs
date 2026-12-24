use super::NamedInput;
use crate::actions::phone_records::Work;
use crate::support::Money;

#[laravel::input]
#[validate(anyone)]
pub(super) struct ShiftOpenData {
    #[validate(required, min_value(0), max_value(100_000_000))]
    opening_float_minor: i64,
}

impl ShiftOpenData {
    pub(super) fn work(self) -> Work {
        Work::ShiftOpen {
            float: Money(self.opening_float_minor),
        }
    }
}

#[laravel::input]
#[validate(anyone)]
pub(super) struct ShiftCloseData {
    shift: NamedInput,
    #[validate(required, min_value(0), max_value(100_000_000))]
    counted_minor: i64,
}

impl ShiftCloseData {
    pub(super) fn work(self) -> laravel::Result<Work> {
        Ok(Work::ShiftClose {
            shift: self.shift.reference()?,
            counted: Money(self.counted_minor),
        })
    }
}
