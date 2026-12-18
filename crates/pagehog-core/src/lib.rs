pub mod engine;
pub mod error;
pub mod history;
pub mod jobs;
pub mod logging;
pub mod model;
pub mod modules;
pub mod paths;
pub mod safe_output;
pub mod session;
pub mod settings;
pub mod storage;

pub use error::{AppError, ErrorDto, Result};

pub const APP_NAME: &str = "Pagehog";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
