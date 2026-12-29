#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]

mod desktop;
mod diagnostics;
mod dictionary;
mod failure;
mod generator;
#[cfg(target_os = "linux")]
mod linux_identity;
mod options;
mod storage;
mod syllables;
#[cfg(test)]
mod tests;

use desktop::{Desktop, Message};
use diagnostics::{Diagnostics, ReportContext};
use failure::Failure;
use rfd::MessageDialog;
use tao::{
    dpi::{LogicalSize, PhysicalPosition},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop, EventLoopProxy},
    window::{Icon, Window, WindowBuilder},
};
use wry::{WebView, WebViewBuilder};

const NAME: &str = "Stingray Generate Password";
const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");

fn main() {
    let mut diagnostics = Diagnostics::new();
    diagnostics.record("Starting application");
    if let Err(report) = run(diagnostics) {
        MessageDialog::new()
            .set_title(NAME)
            .set_description(report)
            .set_level(rfd::MessageLevel::Error)
            .show();
        std::process::exit(1);
    }
}

fn window(events: &EventLoop<Message>) -> Result<Window, Failure> {
    let image = image::load_from_memory(include_bytes!("../assets/Icon.png"))
        .map_err(|_| Failure::new("Could not decode the window icon."))?
        .into_rgba8();
    let (width, height) = image.dimensions();
    let icon = Icon::from_rgba(image.into_raw(), width, height)
        .map_err(|_| Failure::new("Could not create the window icon."))?;
    let window = WindowBuilder::new()
        .with_title(NAME)
        .with_window_icon(Some(icon))
        .with_inner_size(LogicalSize::new(960, 768))
        .with_min_inner_size(LogicalSize::new(805, 560))
        .with_visible(false)
        .build(events)
        .map_err(|_| Failure::new("Could not create the desktop window."))?;
    #[cfg(target_os = "linux")]
    {
        use gtk::prelude::*;
        use tao::platform::unix::WindowExtUnix;

        if let Some(icon) = window.gtk_window().icon() {
            gtk::Window::set_default_icon(&icon);
        }

        if let Some(screen) = WidgetExt::screen(window.gtk_window()) {
            let provider = gtk::CssProvider::new();
            provider
                .load_from_data(include_bytes!("../ui/gtk.css"))
                .map_err(|_| Failure::new("Could not load dropdown styles."))?;
            gtk::StyleContext::add_provider_for_screen(
                &screen,
                &provider,
                gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
            );
        }
    }
    if let Some(monitor) = window.current_monitor() {
        let origin = monitor.position();
        let screen = monitor.size();
        let size = window.outer_size();
        window.set_outer_position(PhysicalPosition::new(
            origin.x + (screen.width.saturating_sub(size.width) / 2) as i32,
            origin.y + (screen.height.saturating_sub(size.height) / 2) as i32,
        ));
    }
    Ok(window)
}

fn application_html(rust_rover: bool) -> String {
    use base64::{Engine, engine::general_purpose::STANDARD};

    let test_menu = if rust_rover {
        r#"<button data-action="TestErrorDialog">⚠　Test Error Dialog</button>"#
    } else {
        ""
    };
    include_str!("../ui/index.html")
        .replace("<!--RUSTROVER-->", test_menu)
        .replace("/*CSS*/", include_str!("../ui/theme.css"))
        .replace("/*JS*/", include_str!("../ui/app.js"))
        .replace(
            "{{LOGO}}",
            &STANDARD.encode(include_bytes!("../assets/Icon.png")),
        )
}

fn webview(
    window: &Window,
    proxy: EventLoopProxy<Message>,
    rust_rover: bool,
) -> wry::Result<WebView> {
    let html = application_html(rust_rover);
    // Only the initial embedded document may navigate the WebView.
    let initial_navigation = std::cell::Cell::new(true);
    let mut context = wry::WebContext::new(storage::webview_dir());
    let builder = WebViewBuilder::new_with_web_context(&mut context)
        .with_html(html)
        .with_incognito(true)
        .with_devtools(false)
        .with_navigation_handler(move |_| initial_navigation.replace(false))
        .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
        .with_drag_drop_handler(|_| true)
        .with_ipc_handler(move |request| {
            if let Ok(message) = serde_json::from_str(request.body()) {
                // A closed event loop no longer has a window to update.
                let _ = proxy.send_event(message);
            }
        });
    #[cfg(windows)]
    let builder = {
        use wry::WebViewBuilderExtWindows;
        builder.with_browser_accelerator_keys(false)
    };
    #[cfg(target_os = "linux")]
    {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;
        builder.build_gtk(
            window
                .default_vbox()
                .expect("Tao creates a default GTK container"),
        )
    }
    #[cfg(not(target_os = "linux"))]
    builder.build(window)
}

fn startup_report(diagnostics: &mut Diagnostics, error: Failure) -> String {
    let report = diagnostics.report("Starting application", &error, ReportContext::FatalStartup);
    format!(
        "{}\nThe application needs to close.\n\n{report}",
        error.message
    )
}

fn create_desktop(
    events: &EventLoop<Message>,
    mut diagnostics: Diagnostics,
) -> Result<Desktop<desktop::Native>, String> {
    let rust_rover = diagnostics.under_rust_rover();
    let mut failure = |error| startup_report(&mut diagnostics, error);
    let dictionary = dictionary::Dictionary::load().map_err(|err| {
        failure(Failure::new(format!(
            "Could not read the embedded word lists. ({})",
            err.kind()
        )))
    })?;
    let window = window(events).map_err(&mut failure)?;
    let view = webview(&window, events.create_proxy(), rust_rover)
        .map_err(|_| failure(Failure::new("Could not start the system WebView.")))?;
    window.set_visible(true);
    let platform = desktop::Native {
        view,
        window,
        proxy: events.create_proxy(),
        #[cfg(not(target_os = "linux"))]
        clipboard: None,
    };
    Ok(Desktop::new(
        dictionary.into(),
        platform,
        storage::settings_path(),
        diagnostics,
    ))
}

fn dispatch(desktop: &mut Desktop<desktop::Native>, event: Event<Message>, flow: &mut ControlFlow) {
    *flow = ControlFlow::Wait;
    let close = match event {
        Event::WindowEvent {
            event: WindowEvent::CloseRequested,
            ..
        } => desktop.close(),
        Event::UserEvent(message) => desktop.handle(message),
        Event::LoopDestroyed => {
            desktop.platform.window.set_visible(false);
            false
        }
        _ => false,
    };
    if close {
        *flow = ControlFlow::Exit;
    }
}

fn run(diagnostics: Diagnostics) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    let diagnostics = {
        let mut diagnostics = diagnostics;
        if linux_identity::prepare().is_err() {
            diagnostics.record("Could not register Linux desktop icon");
        }
        diagnostics
    };
    let events = {
        let mut builder = tao::event_loop::EventLoopBuilder::with_user_event();
        #[cfg(target_os = "linux")]
        {
            use tao::platform::unix::EventLoopBuilderExtUnix;
            let app_id = linux_identity::application_id();
            gtk::glib::set_prgname(Some(app_id));
            builder.with_app_id(app_id);
        }
        builder.build()
    };
    let mut desktop = create_desktop(&events, diagnostics)?;
    events.run(move |event, _, flow| dispatch(&mut desktop, event, flow))
}
