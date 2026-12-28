use anyhow::{Context, Result};
use bluecrafting_server::Server;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use tauri::{
    AppHandle, Manager, RunEvent, Url, Webview, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
    WindowEvent,
    menu::{Menu, MenuItem, PredefinedMenuItem},
    webview::NewWindowResponse,
};

use crate::dialogs;

const MAIN: &str = "main";
const IMPORT: &str = "import-library";
const GUARD: &str = r#"
    !window.dispatchEvent(new Event('beforeunload', {cancelable: true}))
        || document.querySelector('.name-field, [data-draft]') !== null
"#;
const IMPORT_ACTION: &str = r#"
    !window.dispatchEvent(new Event('bluecrafting-import', {cancelable: true}))
"#;

struct Navigation {
    start: Url,
    opened: AtomicBool,
}

impl Navigation {
    // only a native confirmation after losing the page can authorize a replacement
    fn reopen(&self) -> Url {
        self.opened.store(false, Ordering::Relaxed);
        self.start.clone()
    }

    // one document, including its exact port. no reload can bypass the unsaved work check
    fn allow(&self, destination: &Url) -> bool {
        destination == &self.start && !self.opened.swap(true, Ordering::Relaxed)
    }
}

fn menu(handle: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let menu = Menu::default(handle)?;
    let import = MenuItem::with_id(
        handle,
        IMPORT,
        "Import Library…",
        true,
        Some("CmdOrCtrl+Shift+I"),
    )?;
    for entry in menu.items()? {
        if let Some(submenu) = entry.as_submenu()
            && submenu.text()? == "File"
        {
            submenu.prepend_items(&[&import, &PredefinedMenuItem::separator(handle)?])?;
            break;
        }
    }
    Ok(menu)
}

fn report(event: &str, error: impl std::fmt::Display) {
    eprintln!(
        "{}",
        serde_json::json!({"event":event,"error":error.to_string()})
    );
}

fn start(app: &tauri::App) -> Result<()> {
    let dir = app.path().data_dir()?.join("Bluecrafting");
    let assets = app.path().resource_dir()?.join("web");
    let server = tauri::async_runtime::block_on(Server::desktop(&dir, &assets, dialogs::pick))?;
    app.manage(server.world_session());
    let url: Url = server.origin().parse()?;
    let agent = server
        .user_agent()
        .context("Missing window identity")?
        .to_owned();
    let handle = app.handle().clone();
    tauri::async_runtime::spawn(async move {
        if let Err(error) = server.serve().await {
            report("server_failed", error);
            let app = handle.clone();
            if let Err(e) = handle.run_on_main_thread(move || {
                dialogs::alert(
                    "Bluecrafting stopped",
                    "Reopen the app to return to your library.",
                );
                app.exit(1);
            }) {
                report("shutdown_failed", e);
            }
        }
    });
    let navigation = Arc::new(Navigation {
        start: url.clone(),
        opened: AtomicBool::new(false),
    });
    app.manage(navigation.clone());
    let window = WebviewWindowBuilder::new(app, MAIN, WebviewUrl::External(url))
        .title("Bluecrafting")
        .inner_size(1280., 872.)
        .min_inner_size(820., 642.)
        .center()
        .incognito(true)
        .user_agent(&agent)
        .on_navigation(move |next| navigation.allow(next))
        .on_new_window(|_, _| NewWindowResponse::Deny)
        .on_download(|_, _| false)
        .initialization_script(include_str!("window.js"))
        .build()?;
    window.set_focus()?;
    dialogs::guard_quit(&window, GUARD)?;
    Ok(())
}

fn recover_page(view: &Webview) {
    let page = view.clone();
    if let Err(error) = view.run_on_main_thread(move || {
        page.state::<bluecrafting_server::WorldSession>()
            .cancel_all();
        if !dialogs::reopen() {
            page.app_handle().exit(0);
            return;
        }
        let navigation = page.state::<Arc<Navigation>>();
        let start = navigation.reopen();
        if let Err(error) = page.navigate(start) {
            report("reopen_failed", error);
            dialogs::alert(
                "Cannot reopen Bluecrafting",
                "Quit and start the app again to return to your library.",
            );
            page.app_handle().exit(1);
        }
    }) {
        report("recovery_dialog_failed", error);
        view.app_handle().exit(1);
    }
}

fn import_library(window: WebviewWindow) {
    let app = window.app_handle().clone();
    if let Err(error) = window.eval_with_callback(IMPORT_ACTION, move |answer| {
        if answer == "true" {
            return;
        }
        if let Err(error) = app.run_on_main_thread(|| {
            dialogs::alert(
                "Return to the library first",
                "Close any open dialog and go back to the library, then choose Import Library again.",
            );
        }) {
            report("import_dialog_failed", error);
        }
    }) {
        report("import_action_failed", error);
    }
}

pub fn run() -> Result<()> {
    let app = tauri::Builder::default()
        .on_web_content_process_terminate(recover_page)
        .menu(menu)
        .on_menu_event(|app, event| {
            if event.id() == IMPORT
                && let Some(window) = app.get_webview_window(MAIN)
            {
                import_library(window);
            }
        })
        .setup(|app| {
            if let Err(error) = start(app) {
                let detail = format!("{error:#}");
                report("startup_failed", &detail);
                dialogs::alert("Cannot open Bluecrafting", &detail);
                app.handle().exit(1);
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .context("Cannot initialize Bluecrafting")?;
    app.run(|handle, event| match event {
        RunEvent::WindowEvent {
            event: WindowEvent::CloseRequested { api, .. },
            ..
        } if handle.get_webview_window(MAIN).is_some() => {
            api.prevent_close();
            dialogs::request_quit();
        }
        RunEvent::ExitRequested {
            code: None, api, ..
        } if handle.get_webview_window(MAIN).is_some() => {
            api.prevent_exit();
            dialogs::request_quit();
        }
        _ => {}
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_the_first_exact_document_can_load() {
        let start = Url::parse("http://127.0.0.1:40217/").unwrap();
        let policy = Navigation {
            start: start.clone(),
            opened: AtomicBool::new(false),
        };
        for other in [
            "http://localhost:40217/",
            "http://127.0.0.1:40218/",
            "https://127.0.0.1:40217/",
            "http://127.0.0.1:40217/other",
            "https://outside.invalid/",
            "file:///dropped.zip",
            "data:text/plain,example",
            "about:blank",
        ] {
            assert!(!policy.allow(&Url::parse(other).unwrap()));
        }
        assert!(policy.allow(&start));
        assert!(!policy.allow(&start));
        assert_eq!(policy.reopen(), start);
        assert!(!policy.allow(&start.join("/other").unwrap()));
        assert!(policy.allow(&start));
        assert!(!policy.allow(&start));
    }
}
