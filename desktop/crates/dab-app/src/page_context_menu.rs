use crate::state::AppEvent;
use tao::event_loop::EventLoopProxy;
use wry::WebView;

/// Enhances WebView2's native right-click menu with Dab Browser actions
/// ("Open link in new tab", "Open link in private tab", "Search web for selection")
/// while preserving Copy, Paste, Save Image, Inspect, and Spellcheck.
#[cfg(target_os = "windows")]
pub fn install_page_context_menu(webview: &WebView, proxy: EventLoopProxy<AppEvent>) {
    use webview2_com::Microsoft::Web::WebView2::Win32::*;
    use webview2_com::{
        take_pwstr, ContextMenuRequestedEventHandler, CustomItemSelectedEventHandler,
    };
    use windows_core::{Interface, HSTRING, PWSTR};
    use wry::WebViewExtWindows;

    let controller = webview.controller();
    let Ok(core) = (unsafe { controller.CoreWebView2() }) else {
        return;
    };
    let Ok(core2) = core.cast::<ICoreWebView2_2>() else {
        return;
    };
    let Ok(core11) = core.cast::<ICoreWebView2_11>() else {
        return;
    };
    let Ok(env) = (unsafe { core2.Environment() }) else {
        return;
    };
    let Ok(env9) = env.cast::<ICoreWebView2Environment9>() else {
        return;
    };

    let handler = ContextMenuRequestedEventHandler::create(Box::new(move |_sender, args| {
        let Some(args) = args else {
            return Ok(());
        };
        let Ok(target) = (unsafe { args.ContextMenuTarget() }) else {
            return Ok(());
        };
        let Ok(items) = (unsafe { args.MenuItems() }) else {
            return Ok(());
        };

        let mut has_link = windows::core::BOOL(0);
        let mut has_sel = windows::core::BOOL(0);
        unsafe {
            let _ = target.HasLinkUri(&mut has_link);
            let _ = target.HasSelection(&mut has_sel);
        }

        if has_link.as_bool() {
            let mut ptr = PWSTR::null();
            if unsafe { target.LinkUri(&mut ptr) }.is_ok() && !ptr.0.is_null() {
                let link = take_pwstr(ptr);
                if link.starts_with("http://") || link.starts_with("https://") {
                    if let Ok(item) = unsafe {
                        env9.CreateContextMenuItem(
                            &HSTRING::from("Open link in new tab"),
                            None,
                            COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_COMMAND,
                        )
                    } {
                        let p = proxy.clone();
                        let url = link.clone();
                        let sel_h = CustomItemSelectedEventHandler::create(Box::new(move |_, _| {
                            let _ = p.send_event(AppEvent::OpenNewTab { url: url.clone() });
                            Ok(())
                        }));
                        let mut tok = 0i64;
                        unsafe {
                            let _ = item.add_CustomItemSelected(&sel_h, &mut tok);
                            let _ = items.InsertValueAtIndex(0, &item);
                        }
                    }
                    if let Ok(priv_item) = unsafe {
                        env9.CreateContextMenuItem(
                            &HSTRING::from("Open link in private tab"),
                            None,
                            COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_COMMAND,
                        )
                    } {
                        let p = proxy.clone();
                        let url = link;
                        let sel_h = CustomItemSelectedEventHandler::create(Box::new(move |_, _| {
                            let _ = p.send_event(AppEvent::OpenNewPrivateTab { url: url.clone() });
                            Ok(())
                        }));
                        let mut tok = 0i64;
                        unsafe {
                            let _ = priv_item.add_CustomItemSelected(&sel_h, &mut tok);
                            let _ = items.InsertValueAtIndex(1, &priv_item);
                        }
                    }
                }
            }
        } else if has_sel.as_bool() {
            let mut ptr = PWSTR::null();
            if unsafe { target.SelectionText(&mut ptr) }.is_ok() && !ptr.0.is_null() {
                let text = take_pwstr(ptr).trim().to_string();
                if !text.is_empty() {
                    let preview: String = text.chars().take(24).collect();
                    let label = if text.chars().count() > 24 {
                        format!("Search for \"{preview}…\"")
                    } else {
                        format!("Search for \"{preview}\"")
                    };
                    if let Ok(item) = unsafe {
                        env9.CreateContextMenuItem(
                            &HSTRING::from(label),
                            None,
                            COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_COMMAND,
                        )
                    } {
                        let p = proxy.clone();
                        let sel_h = CustomItemSelectedEventHandler::create(Box::new(move |_, _| {
                            let _ = p.send_event(AppEvent::OpenNewTab { url: text.clone() });
                            Ok(())
                        }));
                        let mut tok = 0i64;
                        unsafe {
                            let _ = item.add_CustomItemSelected(&sel_h, &mut tok);
                            let _ = items.InsertValueAtIndex(0, &item);
                        }
                    }
                }
            }
        }

        Ok(())
    }));

    let mut token = 0i64;
    unsafe {
        let _ = core11.add_ContextMenuRequested(&handler, &mut token);
    }
}

#[cfg(not(target_os = "windows"))]
pub fn install_page_context_menu(_webview: &WebView, _proxy: EventLoopProxy<AppEvent>) {}
