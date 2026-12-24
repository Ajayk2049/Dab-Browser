use dab_core::{BrowserSettings, ThemeMode};
use std::path::Path;
use wry::WebView;

pub fn set_zoom(webview: &WebView, percent: u16) {
    let scale = percent.clamp(50, 200) as f64 / 100.0;
    let _ = webview.zoom(scale);
}

pub fn print_page(webview: &WebView) -> bool {
    webview.print().is_ok()
}

/// Applies WebView2's preferred color scheme so sites like YouTube honor
/// Dab Browser's Light / Dark / System theme instead of always inheriting OS dark mode.
#[cfg(target_os = "windows")]
pub fn apply_color_scheme(webview: &WebView, mode: ThemeMode) {
    use webview2_com::Microsoft::Web::WebView2::Win32::*;
    use windows_core::Interface;
    use wry::WebViewExtWindows;

    let controller = webview.controller();
    let Ok(core) = (unsafe { controller.CoreWebView2() }) else {
        return;
    };
    let Ok(core13) = core.cast::<ICoreWebView2_13>() else {
        return;
    };
    let Ok(profile) = (unsafe { core13.Profile() }) else {
        return;
    };
    let scheme = match mode {
        ThemeMode::Light => COREWEBVIEW2_PREFERRED_COLOR_SCHEME_LIGHT,
        ThemeMode::Dark => COREWEBVIEW2_PREFERRED_COLOR_SCHEME_DARK,
        ThemeMode::System => COREWEBVIEW2_PREFERRED_COLOR_SCHEME_AUTO,
    };
    unsafe {
        let _ = profile.SetPreferredColorScheme(scheme);
    }
}

#[cfg(not(target_os = "windows"))]
pub fn apply_color_scheme(_webview: &WebView, _mode: ThemeMode) {}

/// Applies WebView2 profile-level preferences (form autofill + password
/// autosave) to a page webview. Silently no-ops on older runtimes.
#[cfg(target_os = "windows")]
pub fn apply_profile_prefs(webview: &WebView, settings: &BrowserSettings) {
    use webview2_com::Microsoft::Web::WebView2::Win32::*;
    use windows_core::Interface;
    use wry::WebViewExtWindows;

    let controller = webview.controller();
    let Ok(core) = (unsafe { controller.CoreWebView2() }) else {
        return;
    };
    let Ok(core13) = core.cast::<ICoreWebView2_13>() else {
        return;
    };
    let Ok(profile) = (unsafe { core13.Profile() }) else {
        return;
    };
    if let Ok(profile6) = profile.cast::<ICoreWebView2Profile6>() {
        unsafe {
            let _ = profile6.SetIsPasswordAutosaveEnabled(settings.save_passwords);
            let _ = profile6.SetIsGeneralAutofillEnabled(settings.autofill_enabled);
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn apply_profile_prefs(_webview: &WebView, _settings: &BrowserSettings) {}

/// Clears WebView2 cookies and/or cache for the shared browser profile.
#[cfg(target_os = "windows")]
pub fn clear_webview_data(webview: &WebView, cookies: bool, cache: bool) -> bool {
    use webview2_com::ClearBrowsingDataCompletedHandler;
    use webview2_com::Microsoft::Web::WebView2::Win32::*;
    use windows_core::Interface;
    use wry::WebViewExtWindows;

    let mut mask = 0i32;
    if cookies {
        mask |= COREWEBVIEW2_BROWSING_DATA_KINDS_COOKIES.0;
    }
    if cache {
        mask |= COREWEBVIEW2_BROWSING_DATA_KINDS_DISK_CACHE.0;
        mask |= COREWEBVIEW2_BROWSING_DATA_KINDS_CACHE_STORAGE.0;
    }
    if mask == 0 {
        return false;
    }
    let controller = webview.controller();
    let Ok(core) = (unsafe { controller.CoreWebView2() }) else {
        return false;
    };
    let Ok(core13) = core.cast::<ICoreWebView2_13>() else {
        return false;
    };
    let Ok(profile) = (unsafe { core13.Profile() }) else {
        return false;
    };
    let Ok(profile2) = profile.cast::<ICoreWebView2Profile2>() else {
        return false;
    };
    let handler = ClearBrowsingDataCompletedHandler::create(Box::new(|_| Ok(())));
    unsafe {
        profile2
            .ClearBrowsingData(COREWEBVIEW2_BROWSING_DATA_KINDS(mask), &handler)
            .is_ok()
    }
}

#[cfg(not(target_os = "windows"))]
pub fn clear_webview_data(_webview: &WebView, _cookies: bool, _cache: bool) -> bool {
    false
}

/// Saves the current page as a PDF via WebView2's native print pipeline.
#[cfg(target_os = "windows")]
pub fn save_pdf(webview: &WebView, path: &Path) -> Result<(), String> {
    use webview2_com::Microsoft::Web::WebView2::Win32::*;
    use webview2_com::PrintToPdfCompletedHandler;
    use windows_core::{Interface, HSTRING};
    use wry::WebViewExtWindows;

    let controller = webview.controller();
    let core = unsafe { controller.CoreWebView2() }.map_err(|e| e.to_string())?;
    let core2 = core.cast::<ICoreWebView2_2>().map_err(|e| e.to_string())?;
    let core7 = core.cast::<ICoreWebView2_7>().map_err(|e| e.to_string())?;
    let env = unsafe { core2.Environment() }.map_err(|e| e.to_string())?;
    let env6 = env
        .cast::<ICoreWebView2Environment6>()
        .map_err(|e| e.to_string())?;
    let print_settings = unsafe { env6.CreatePrintSettings() }.map_err(|e| e.to_string())?;
    let path = HSTRING::from(path.to_string_lossy().as_ref());
    let handler = PrintToPdfCompletedHandler::create(Box::new(|_, _| Ok(())));
    unsafe { core7.PrintToPdf(&path, &print_settings, &handler) }.map_err(|e| e.to_string())
}

#[cfg(not(target_os = "windows"))]
pub fn save_pdf(_webview: &WebView, _path: &Path) -> Result<(), String> {
    Err("PDF export requires WebView2 on Windows".into())
}

/// Tracks SPA/history navigations (`history.pushState`, e.g. YouTube video
/// switches) that do not fire `NavigationStarting`.
#[cfg(target_os = "windows")]
pub fn install_source_changed_hook(
    webview: &WebView,
    tab_id: String,
    proxy: tao::event_loop::EventLoopProxy<crate::state::AppEvent>,
) {
    use webview2_com::{take_pwstr, SourceChangedEventHandler};
    use windows_core::PWSTR;
    use wry::WebViewExtWindows;

    let controller = webview.controller();
    let Ok(core) = (unsafe { controller.CoreWebView2() }) else {
        return;
    };
    let source_view = core.clone();
    let handler = SourceChangedEventHandler::create(Box::new(move |_sender, _args| unsafe {
        let mut ptr = PWSTR::null();
        if source_view.Source(&mut ptr).is_ok() && !ptr.0.is_null() {
            let url = take_pwstr(ptr);
            if url.starts_with("http://") || url.starts_with("https://") {
                let _ = proxy.send_event(crate::state::AppEvent::TabNavigation {
                    tab_id: tab_id.clone(),
                    url,
                });
            }
        }
        Ok(())
    }));
    let mut token = 0i64;
    unsafe {
        let _ = core.add_SourceChanged(&handler, &mut token);
    }
}

#[cfg(not(target_os = "windows"))]
pub fn install_source_changed_hook(
    _webview: &WebView,
    _tab_id: String,
    _proxy: tao::event_loop::EventLoopProxy<crate::state::AppEvent>,
) {
}

/// Raises the chrome child WebView HWND above all tab content WebViews so
/// popup modals and menus always render and receive clicks on top of live pages.
/// Filters out hidden 1x1 utility WebViews (`n_solver`, `po_token`) that also sit at y=0.
#[cfg(target_os = "windows")]
pub fn raise_chrome_above_tabs(window: &tao::window::Window) {
    use tao::platform::windows::WindowExtWindows;
    use windows::Win32::Foundation::{HWND, RECT};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindow, GetWindowRect, IsWindowVisible, SetWindowPos, GW_CHILD, GW_HWNDNEXT, HWND_TOP,
        SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    };

    let parent = HWND(window.hwnd() as *mut core::ffi::c_void);
    let mut best: Option<(HWND, i32, i32)> = None;
    unsafe {
        let mut child = GetWindow(parent, GW_CHILD).unwrap_or_default();
        while !child.0.is_null() {
            if IsWindowVisible(child).as_bool() {
                let mut rect = RECT::default();
                if GetWindowRect(child, &mut rect).is_ok() {
                    let w = rect.right - rect.left;
                    let h = rect.bottom - rect.top;
                    if w > 10 && h > 10 {
                        // Chrome is always the topmost (smallest `rect.top`) and tallest
                        // visible child when an overlay is open.
                        let take = match best {
                            None => true,
                            Some((_, best_top, best_h)) => {
                                rect.top < best_top || (rect.top == best_top && h > best_h)
                            }
                        };
                        if take {
                            best = Some((child, rect.top, h));
                        }
                    }
                }
            }
            child = GetWindow(child, GW_HWNDNEXT).unwrap_or_default();
        }
    }
    if let Some((chrome_hwnd, _, _)) = best {
        unsafe {
            let _ = SetWindowPos(
                chrome_hwnd,
                Some(HWND_TOP),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn raise_chrome_above_tabs(_window: &tao::window::Window) {}

/// Opens an external protocol handler (mailto:, tel:, etc.) through Windows ShellExecute.
#[cfg(target_os = "windows")]
pub fn open_external(url: &str) {
    use windows::core::HSTRING;
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    let verb = HSTRING::from("open");
    let target = HSTRING::from(url);
    unsafe {
        let _ = ShellExecuteW(None, &verb, &target, None, None, SW_SHOWNORMAL);
    }
}

#[cfg(not(target_os = "windows"))]
pub fn open_external(url: &str) {
    let _ = url;
}

/// Sets the Win32 main window background brush to match the active Dab theme
/// so creating, resizing, hiding, or closing child WebViews never flashes white.
#[cfg(target_os = "windows")]
pub fn set_window_bg_color(window: &tao::window::Window, dark: bool) {
    use tao::platform::windows::WindowExtWindows;
    use windows::Win32::Foundation::{COLORREF, HWND};
    use windows::Win32::Graphics::Gdi::{CreateSolidBrush, DeleteObject, InvalidateRect, HGDIOBJ};
    use windows::Win32::UI::WindowsAndMessaging::{SetClassLongPtrW, GCLP_HBRBACKGROUND};

    // COLORREF is 0x00BBGGRR: dark = #0C0E14, light = #F8FAFC.
    let color = if dark {
        COLORREF(0x0014_0E0C)
    } else {
        COLORREF(0x00FC_FAF8)
    };
    let hwnd = HWND(window.hwnd() as *mut core::ffi::c_void);
    unsafe {
        let brush = CreateSolidBrush(color);
        let prev = SetClassLongPtrW(hwnd, GCLP_HBRBACKGROUND, brush.0 as isize);
        if prev != 0 {
            let _ = DeleteObject(HGDIOBJ(prev as *mut core::ffi::c_void));
        }
        let _ = InvalidateRect(Some(hwnd), None, true);
    }
}

#[cfg(not(target_os = "windows"))]
pub fn set_window_bg_color(_window: &tao::window::Window, _dark: bool) {}

/// Sets WebView2's `DefaultBackgroundColor` so newly opened/navigating tabs
/// never paint an opaque white frame before the webpage renders.
#[cfg(target_os = "windows")]
pub fn set_webview_bg_color(webview: &WebView, dark: bool) {
    use webview2_com::Microsoft::Web::WebView2::Win32::*;
    use windows_core::Interface;
    use wry::WebViewExtWindows;

    let Ok(ctrl2) = webview.controller().cast::<ICoreWebView2Controller2>() else {
        return;
    };
    let color = if dark {
        COREWEBVIEW2_COLOR {
            A: 255,
            R: 12,
            G: 14,
            B: 20,
        }
    } else {
        COREWEBVIEW2_COLOR {
            A: 255,
            R: 248,
            G: 250,
            B: 252,
        }
    };
    unsafe {
        let _ = ctrl2.SetDefaultBackgroundColor(color);
    }
}

#[cfg(not(target_os = "windows"))]
pub fn set_webview_bg_color(_webview: &WebView, _dark: bool) {}
