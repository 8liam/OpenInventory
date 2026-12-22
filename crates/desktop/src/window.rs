//! The app's one window.

use tauri::utils::config::WebviewUrl;
use tauri::webview::{NewWindowResponse, PageLoadEvent, PermissionResponse, WebviewWindowBuilder};
use tauri::{AppHandle, Manager, Url};

use crate::Desktop;
use crate::config::{APP_NAME, window as config};
use crate::downloads::Downloads;
use crate::navigation::{is_app_url, open_externally};

/// Shows the app. The page is asked for right away and arrives once the server answers.
pub fn open(app: &AppHandle) -> tauri::Result<()> {
    let desktop = app.state::<Desktop>();
    let url = desktop.url.clone();
    let (width, height) = config::SIZE;
    let (min_width, min_height) = config::MIN_SIZE;

    let mut window =
        WebviewWindowBuilder::new(app, config::LABEL, WebviewUrl::External(url.clone()))
            .title(APP_NAME)
            .inner_size(width, height)
            .min_inner_size(min_width, min_height)
            .center()
            .background_color(config::BACKGROUND)
            .zoom_hotkeys_enabled(true)
            // A file dropped on the window is a navigation, and refused as one.
            .disable_drag_drop_handler()
            // Camera, geolocation, notifications and the rest are never needed.
            .on_permission_request(|_, _| PermissionResponse::Deny);

    // Anything that isn't the local app opens in the user's browser.
    window = window
        .on_navigation({
            let url = url.clone();
            move |target| {
                let stays = is_app_url(target, &url);
                if !stays {
                    open_externally(target.as_str());
                }
                stays
            }
        })
        .on_new_window(|target, _| {
            open_externally(target.as_str());
            NewWindowResponse::Deny
        });

    let downloads = Downloads::default();
    window = window
        .on_download(move |webview, event| downloads.handle(webview.app_handle(), &url, event));

    if let Some(script) = desktop.import_script() {
        window = window
            .initialization_script(script)
            .on_page_load(|window, page| {
                if page.event() == PageLoadEvent::Finished {
                    window.state::<Desktop>().finish_import();
                }
            });
    }

    #[cfg(target_os = "macos")]
    {
        use crate::config::mac_window;
        let (x, y) = mac_window::TRAFFIC_LIGHTS;
        window = window
            .title_bar_style(tauri::TitleBarStyle::Overlay)
            .hidden_title(true)
            .traffic_light_position(tauri::LogicalPosition::new(x, y))
            .user_agent(mac_window::USER_AGENT)
            .initialization_script(mac_window::DRAG_REGIONS);
    }

    window.build()?;
    Ok(())
}

/// Brings the window forward, for someone who started the app again.
pub fn focus(app: &AppHandle) {
    let Some(window) = app.get_webview_window(config::LABEL) else {
        return;
    };
    let focused = window.unminimize().and_then(|()| window.set_focus());
    if let Err(error) = focused {
        tracing::warn!(%error, "[desktop] could not bring the window forward");
    }
}

/// What the page may ask of the app: moving its window, and zooming it. Only the page at `origin`,
/// so not another program's on another port.
pub fn allow_page_commands(app: &AppHandle, origin: &Url) -> tauri::Result<()> {
    use tauri::ipc::CapabilityBuilder;

    let mut allowed = CapabilityBuilder::new("page")
        .local(false)
        .remote(origin.to_string())
        .window(config::LABEL);
    for command in PAGE_COMMANDS {
        allowed = allowed.permission(*command);
    }
    app.add_capability(allowed)
}

/// Windows zooms by itself, and only macOS has no title bar to move the window by.
const PAGE_COMMANDS: &[&str] = &[
    #[cfg(not(windows))]
    "core:webview:allow-set-webview-zoom",
    #[cfg(target_os = "macos")]
    "core:window:allow-start-dragging",
    #[cfg(target_os = "macos")]
    "core:window:allow-internal-toggle-maximize",
];
