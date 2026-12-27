#![forbid(unsafe_code)]

mod decimal {
    pub use vilok::decimal::Decimal;
}

#[path = "../src/matrix_prototype.rs"]
mod matrix_prototype;
