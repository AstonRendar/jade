use jade_notes::domain::port::Clock;

pub const NOW: i64 = 1_796_571_000_000;

pub struct FixedClock(pub i64);

impl Clock for FixedClock {
    fn now(&self) -> i64 {
        self.0
    }
}
