use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use crate::manager::DownloadManager;
use crate::models::DownloadStatus;

#[tokio::test]
async fn downloads_parallel_ranges_with_custom_name() {
    let data: Vec<u8> = (0..200_000u32).map(|i| (i % 251) as u8).collect();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let payload = data.clone();
    let server = tokio::spawn(async move {
        loop {
            let Ok((mut sock, _)) = listener.accept().await else {
                break;
            };
            let payload = payload.clone();
            tokio::spawn(async move {
                let mut buf = vec![0u8; 4096];
                let n = sock.read(&mut buf).await.unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]).to_string();
                let is_head = req.starts_with("HEAD ");
                let mut status = "200 OK";
                let mut body = payload.clone();
                let mut content_range = None;
                if let Some(line) = req
                    .lines()
                    .find(|l| l.to_ascii_lowercase().starts_with("range:"))
                {
                    if let Some((s, e)) = line
                        .split('=')
                        .nth(1)
                        .and_then(|v| v.trim().split_once('-'))
                    {
                        let start: usize = s.parse().unwrap_or(0);
                        let end: usize = e
                            .parse()
                            .unwrap_or(payload.len() - 1)
                            .min(payload.len() - 1);
                        if start <= end {
                            body = payload[start..=end].to_vec();
                            status = "206 Partial Content";
                            content_range = Some(format!("bytes {start}-{end}/{}", payload.len()));
                        }
                    }
                }
                let extra = content_range
                    .map(|c| format!("Content-Range: {c}\r\n"))
                    .unwrap_or_default();
                let head = format!(
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\nContent-Disposition: attachment; filename=\"ignored.bin\"\r\n{extra}Connection: close\r\n\r\n",
                    body.len()
                );
                let _ = sock.write_all(head.as_bytes()).await;
                if !is_head {
                    let _ = sock.write_all(&body).await;
                }
                let _ = sock.shutdown().await;
            });
        }
    });

    let dir = std::env::temp_dir().join(format!("dab_dl_test_{}", uuid::Uuid::new_v4()));
    let mgr = DownloadManager::new(dir.clone());
    let item = mgr
        .start_download_named(
            &format!("http://{addr}/file.bin"),
            4,
            Some("custom.bin".into()),
        )
        .unwrap();
    assert_eq!(item.file_name, "custom.bin");

    let mut completed = false;
    for _ in 0..120 {
        tokio::time::sleep(Duration::from_millis(50)).await;
        if let Some(d) = mgr.list().first() {
            if d.status == DownloadStatus::Completed {
                completed = true;
                break;
            }
            if d.status == DownloadStatus::Failed {
                panic!("download failed: {:?}", d.error);
            }
        }
    }
    assert!(completed, "download did not complete in time");
    let saved = tokio::fs::read(dir.join("custom.bin")).await.unwrap();
    assert_eq!(saved, data);
    let _ = tokio::fs::remove_dir_all(&dir).await;
    server.abort();
}

#[tokio::test]
async fn queues_downloads_above_concurrency_limit() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let active_gets = Arc::new(AtomicUsize::new(0));
    let peak_gets = Arc::new(AtomicUsize::new(0));
    let counter = active_gets.clone();
    let peak = peak_gets.clone();
    let server = tokio::spawn(async move {
        loop {
            let Ok((mut sock, _)) = listener.accept().await else {
                break;
            };
            let counter = counter.clone();
            let peak = peak.clone();
            tokio::spawn(async move {
                let mut buf = vec![0u8; 2048];
                let n = sock.read(&mut buf).await.unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]).to_string();
                let is_head = req.starts_with("HEAD ");
                let body = b"12345678";
                let head = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                if is_head {
                    let _ = sock.write_all(head.as_bytes()).await;
                } else {
                    let now = counter.fetch_add(1, Ordering::SeqCst) + 1;
                    peak.fetch_max(now, Ordering::SeqCst);
                    tokio::time::sleep(Duration::from_millis(220)).await;
                    let _ = sock.write_all(head.as_bytes()).await;
                    let _ = sock.write_all(body).await;
                    counter.fetch_sub(1, Ordering::SeqCst);
                }
                let _ = sock.shutdown().await;
            });
        }
    });

    let dir = std::env::temp_dir().join(format!("dab_dl_queue_{}", uuid::Uuid::new_v4()));
    let mgr = DownloadManager::new(dir.clone());
    mgr.set_max_concurrent(1);
    let first = mgr
        .start_download_named(&format!("http://{addr}/a.bin"), 1, Some("a.bin".into()))
        .unwrap();
    let second = mgr
        .start_download_named(&format!("http://{addr}/b.bin"), 1, Some("b.bin".into()))
        .unwrap();

    tokio::time::sleep(Duration::from_millis(90)).await;
    let statuses: HashMap<String, DownloadStatus> =
        mgr.list().into_iter().map(|d| (d.id, d.status)).collect();
    assert_eq!(statuses.get(&first.id), Some(&DownloadStatus::Downloading));
    assert_eq!(statuses.get(&second.id), Some(&DownloadStatus::Queued));
    assert_eq!(mgr.running_count(), 1);

    let mut both_done = false;
    for _ in 0..120 {
        tokio::time::sleep(Duration::from_millis(50)).await;
        let items = mgr.list();
        if items.len() == 2 && items.iter().all(|d| d.status == DownloadStatus::Completed) {
            both_done = true;
            break;
        }
    }
    assert!(both_done, "queued downloads did not finish in time");
    assert_eq!(peak_gets.load(Ordering::SeqCst), 1, "downloads overlapped");
    assert_eq!(mgr.running_count(), 0);
    let _ = tokio::fs::remove_dir_all(&dir).await;
    server.abort();
}
