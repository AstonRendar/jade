/// Local wall-clock time in milliseconds since 1970, read as if it were UTC, the way
/// dates written in notes are read.
pub trait Clock {
    fn now(&self) -> i64;
}
