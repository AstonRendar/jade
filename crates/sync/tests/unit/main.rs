#![allow(clippy::expect_used)]

#[cfg(windows)]
macro_rules! abs {
    ($path:literal) => {
        concat!("C:", $path)
    };
}

#[cfg(not(windows))]
macro_rules! abs {
    ($path:literal) => {
        $path
    };
}

mod application;
mod domain;
mod infrastructure;
#[path = "../support/mod.rs"]
mod support;
