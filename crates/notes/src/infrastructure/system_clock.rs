use chrono::Local;

use crate::domain::port::Clock;

#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> i64 {
        Local::now().naive_local().and_utc().timestamp_millis()
    }
}
