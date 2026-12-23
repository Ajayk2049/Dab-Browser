pub mod manager;
pub mod models;
mod mux_worker;
pub mod naming;
mod worker;

pub use manager::DownloadManager;
pub use models::{DownloadError, DownloadItem, DownloadStatus};
pub use naming::{infer_filename, split_ranges};
