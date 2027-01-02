pub mod manager;
mod manager_mux;
#[cfg(test)]
mod manager_tests;
pub mod models;
mod mux_worker;
pub mod naming;
mod worker;
mod worker_range;

pub use manager::DownloadManager;
pub use models::{DownloadError, DownloadItem, DownloadStatus};
pub use naming::{infer_filename, split_ranges};
