mod adblock_cosmetic;
mod adblock_hook;
mod backup;
mod chrome;
mod download_probe;
mod filter_update;
mod ipc;
mod n_solver;
mod page_context_menu;
mod po_token;
mod site_controls;
mod state;
mod webview_ops;
mod webview_tab_events;

use chrome::build_chrome_html;
use dab_adblock::AdBlockEngine;
use dab_core::{BrowserSettings, DabStore, ThemeMode};
use dab_downloader::DownloadManager;
use dab_torrent::TorrentManager;
use state::{AppEvent, AppState};
use std::time::{Duration, Instant};
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::{Icon, Theme, WindowBuilder};
use wry::{Rect, WebViewBuilder};

fn load_brand_icon() -> Option<Icon> {
    let bytes = include_bytes!("../../../icons/dab_desktop_icon.png");
    let decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    let raw = &buf[..info.buffer_size()];
    let rgba: Vec<u8> = match info.color_type {
        png::ColorType::Rgba => raw.to_vec(),
        png::ColorType::Rgb => raw
            .chunks_exact(3)
            .flat_map(|p| [p[0], p[1], p[2], 255])
            .collect(),
        png::ColorType::GrayscaleAlpha => raw
            .chunks_exact(2)
            .flat_map(|p| [p[0], p[0], p[0], p[1]])
            .collect(),
        png::ColorType::Grayscale => raw.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        _ => return None,
    };
    Icon::from_rgba(rgba, info.width, info.height).ok()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    let _rt_guard = runtime.enter();

    let store = DabStore::open_default().unwrap_or_else(|_| {
        DabStore::open_in_memory().expect("failed to initialize in-memory DabStore")
    });
    let mut settings: BrowserSettings = store.load_settings().unwrap_or_default();
    if ipc::dedupe_quick_links(&mut settings.quick_links) {
        let _ = store.save_settings(&settings);
    }
    let adblock = AdBlockEngine::new(settings.adblock_enabled);
    adblock.set_allowlist(settings.adblock_allowlist.iter().cloned());
    filter_update::preload_cached_engine(&adblock);
    let downloader = DownloadManager::new_default();
    let torrents = TorrentManager::new_default();
    torrents.restore_if_needed();

    let event_loop = EventLoopBuilder::<AppEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    tokio::spawn(filter_update::refresh_in_background(
        adblock.clone(),
        proxy.clone(),
    ));

    let window = WindowBuilder::new()
        .with_title("Dab Browser")
        .with_window_icon(load_brand_icon())
        .with_inner_size(LogicalSize::new(1320.0, 860.0))
        .with_min_inner_size(LogicalSize::new(880.0, 580.0))
        .with_decorations(false)
        .with_resizable(true)
        .build(&event_loop)?;

    let system_dark = window.theme() == Theme::Dark;
    let initial_size = window.inner_size().to_logical::<f64>(window.scale_factor());
    let ipc_proxy = proxy.clone();
    let chrome = WebViewBuilder::new()
        .with_html(build_chrome_html())
        .with_transparent(true)
        .with_bounds(Rect {
            position: LogicalPosition::new(0.0, 0.0).into(),
            size: LogicalSize::new(initial_size.width, initial_size.height).into(),
        })
        .with_ipc_handler(move |req| {
            let _ = ipc_proxy.send_event(AppEvent::Ipc(req.body().to_string()));
        })
        .build_as_child(&window)?;

    let mut app_state = AppState::new(store, settings, downloader, torrents, adblock, system_dark);
    webview_ops::set_window_bg_color(&window, app_state.effective_dark());
    app_state.window_maximized = window.is_maximized();
    app_state.initial_url = std::env::args().skip(1).find(|arg| {
        !arg.starts_with('-')
            && (arg.starts_with("http://")
                || arg.starts_with("https://")
                || arg.starts_with("localhost")
                || (arg.contains('.') && !arg.contains(char::is_whitespace)))
    });

    let mut next_tick = Instant::now() + Duration::from_millis(500);
    let mut next_cleanup = Instant::now() + Duration::from_secs(30);
    let mut was_active = false;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::WaitUntil(next_tick);
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                app_state.save_session();
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(_),
                ..
            } => {
                let maximized = window.is_maximized();
                if maximized != app_state.window_maximized {
                    app_state.window_maximized = maximized;
                    app_state.push_state(&chrome);
                }
                app_state.sync_layout(&window, &chrome);
            }
            Event::WindowEvent {
                event: WindowEvent::DroppedFile(path),
                ..
            } => {
                if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                    let ext = ext.to_ascii_lowercase();
                    if matches!(
                        ext.as_str(),
                        "html" | "htm" | "pdf" | "svg" | "png" | "jpg" | "jpeg" | "webp" | "txt"
                    ) {
                        if let Ok(file_url) = url::Url::from_file_path(&path) {
                            ipc::handle_app_event(
                                &mut app_state,
                                &window,
                                &chrome,
                                AppEvent::OpenNewTab {
                                    url: file_url.to_string(),
                                },
                                &proxy,
                            );
                        }
                    }
                }
            }
            Event::WindowEvent {
                event: WindowEvent::ThemeChanged(theme),
                ..
            } => {
                app_state.system_theme_dark = theme == Theme::Dark;
                if app_state.settings.theme_mode == ThemeMode::System {
                    webview_ops::set_window_bg_color(&window, app_state.effective_dark());
                    app_state.push_state(&chrome);
                }
            }
            Event::UserEvent(ev) => match ev {
                AppEvent::CloseWindow => {
                    app_state.save_session();
                    *control_flow = ControlFlow::Exit;
                }
                other => {
                    ipc::handle_app_event(&mut app_state, &window, &chrome, other, &proxy);
                }
            },
            Event::MainEventsCleared => {
                let now = Instant::now();
                if now >= next_tick {
                    let active =
                        app_state.downloader.has_active() || app_state.torrents.has_active();
                    if active || was_active {
                        app_state.push_state(&chrome);
                        was_active = active;
                    }
                    next_tick = now + Duration::from_millis(500);
                    *control_flow = ControlFlow::WaitUntil(next_tick);
                }
                if now >= next_cleanup {
                    let closed = app_state.auto_close_inactive_tabs();
                    let _slept = app_state.sleep_idle_tabs(20 * 60);
                    if closed > 0 {
                        app_state.sync_layout(&window, &chrome);
                        app_state.push_state(&chrome);
                        app_state.save_session();
                    }
                    next_cleanup = now + Duration::from_secs(30);
                }
            }
            _ => {}
        }
    });
}
