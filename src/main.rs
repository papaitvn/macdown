//! Macdown — a fast, minimal Markdown reader for macOS.

mod render;

use muda::accelerator::Accelerator;
use muda::{AboutMetadata, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use percent_encoding::{percent_decode_str, utf8_percent_encode, AsciiSet, CONTROLS};
use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::platform::macos::WindowBuilderExtMacOS;
use tao::window::WindowBuilder;
use wry::http::{header::CONTENT_TYPE, Request, Response};
use wry::{DragDropEvent, WebViewBuilder};

const SHELL_HTML: &str = include_str!("../assets/shell.html");
const SHELL_URL: &str = "macdown://localhost/__macdown__/index.html";
const SHELL_PATH: &str = "/__macdown__/index.html";
const MD_EXTS: &[&str] = &["md", "markdown", "mdown", "mkd", "mkdn", "mdx", "txt"];

/// Characters escaped when turning a filesystem path into a URL path.
const PATH_SET: &AsciiSet = &CONTROLS
    .add(b' ').add(b'"').add(b'#').add(b'%').add(b'<').add(b'>')
    .add(b'?').add(b'`').add(b'{').add(b'}');

#[derive(Debug)]
enum UserEvent {
    Ready,
    ShowWindow,
    DragWindow,
    ToggleMaximize,
    OpenDialog,
    OpenPath(PathBuf),
    FileChanged,
    Link(String),
    Menu(muda::MenuId),
}

struct Doc {
    path: PathBuf,
    source: String,
    _watcher: Option<RecommendedWatcher>,
}

fn main() {
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    // ---------- menu ----------
    let menu = Menu::new();
    let accel = |s: &str| s.parse::<Accelerator>().ok();
    let open_item = MenuItem::new("Open…", true, accel("CmdOrCtrl+O"));
    let reload_item = MenuItem::new("Reload", true, accel("CmdOrCtrl+R"));
    let reveal_item = MenuItem::new("Reveal in Finder", true, accel("CmdOrCtrl+Shift+R"));
    let edit_item = MenuItem::new("Open in Editor", true, accel("CmdOrCtrl+E"));
    let find_item = MenuItem::new("Find…", true, accel("CmdOrCtrl+F"));
    let find_next_item = MenuItem::new("Find Next", true, accel("CmdOrCtrl+G"));
    let outline_item = MenuItem::new("Toggle Outline", true, accel("CmdOrCtrl+Backslash"));
    let width_item = MenuItem::new("Toggle Wide Layout", true, accel("CmdOrCtrl+Shift+W"));
    let zoom_in_item = MenuItem::new("Zoom In", true, accel("CmdOrCtrl+Equal"));
    let zoom_out_item = MenuItem::new("Zoom Out", true, accel("CmdOrCtrl+Minus"));
    let zoom_reset_item = MenuItem::new("Actual Size", true, accel("CmdOrCtrl+0"));
    let theme_auto = MenuItem::new("Theme: Follow System", true, None);
    let theme_light = MenuItem::new("Theme: Light", true, None);
    let theme_dark = MenuItem::new("Theme: Dark", true, None);

    let about = AboutMetadata {
        name: Some("Macdown".into()),
        version: Some(env!("CARGO_PKG_VERSION").into()),
        comments: Some("A fast, minimal Markdown reader.".into()),
        ..Default::default()
    };
    let app_menu = Submenu::with_items(
        "Macdown",
        true,
        &[
            &PredefinedMenuItem::about(None, Some(about)),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::services(None),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::hide(None),
            &PredefinedMenuItem::hide_others(None),
            &PredefinedMenuItem::show_all(None),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::quit(None),
        ],
    )
    .unwrap();
    let file_menu = Submenu::with_items(
        "File",
        true,
        &[
            &open_item,
            &PredefinedMenuItem::separator(),
            &reload_item,
            &reveal_item,
            &edit_item,
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::close_window(None),
        ],
    )
    .unwrap();
    let edit_menu = Submenu::with_items(
        "Edit",
        true,
        &[
            &PredefinedMenuItem::copy(None),
            &PredefinedMenuItem::select_all(None),
            &PredefinedMenuItem::separator(),
            &find_item,
            &find_next_item,
        ],
    )
    .unwrap();
    let view_menu = Submenu::with_items(
        "View",
        true,
        &[
            &outline_item,
            &width_item,
            &PredefinedMenuItem::separator(),
            &zoom_in_item,
            &zoom_out_item,
            &zoom_reset_item,
            &PredefinedMenuItem::separator(),
            &theme_auto,
            &theme_light,
            &theme_dark,
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::fullscreen(None),
        ],
    )
    .unwrap();
    let window_menu = Submenu::with_items(
        "Window",
        true,
        &[
            &PredefinedMenuItem::minimize(None),
            &PredefinedMenuItem::bring_all_to_front(None),
        ],
    )
    .unwrap();
    menu.append_items(&[&app_menu, &file_menu, &edit_menu, &view_menu, &window_menu])
        .unwrap();
    menu.init_for_nsapp();
    window_menu.set_as_windows_menu_for_nsapp();

    {
        let p = proxy.clone();
        MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |e: MenuEvent| {
            let _ = p.send_event(UserEvent::Menu(e.id));
        })));
    }

    // ---------- window ----------
    let window = WindowBuilder::new()
        .with_title("Macdown")
        .with_inner_size(tao::dpi::LogicalSize::new(920.0, 1040.0))
        .with_min_inner_size(tao::dpi::LogicalSize::new(420.0, 320.0))
        .with_titlebar_transparent(true)
        .with_fullsize_content_view(true)
        .with_title_hidden(true)
        .with_visible(false)
        .build(&event_loop)
        .expect("failed to create window");

    // ---------- webview ----------
    let ipc_proxy = proxy.clone();
    let drop_proxy = proxy.clone();
    let webview = WebViewBuilder::new()
        .with_url(SHELL_URL)
        .with_custom_protocol("macdown".into(), |_id, req| serve(req))
        .with_navigation_handler(|url| url.starts_with(SHELL_URL) || url == "about:blank")
        .with_ipc_handler(move |req: Request<String>| handle_ipc(req.body(), &ipc_proxy))
        .with_drag_drop_handler(move |e| {
            if let DragDropEvent::Drop { paths, .. } = e {
                if let Some(p) = paths.into_iter().next() {
                    let _ = drop_proxy.send_event(UserEvent::OpenPath(p));
                }
                return true;
            }
            false
        })
        .with_devtools(cfg!(debug_assertions))
        .build(&window)
        .expect("failed to create webview");

    // Never leave the window invisible if the page is slow to report in.
    {
        let p = proxy.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(1200));
            let _ = p.send_event(UserEvent::ShowWindow);
        });
    }

    // File passed on the command line (Finder launches arrive as `Opened` events).
    let mut pending: Option<PathBuf> = std::env::args()
        .skip(1)
        .find(|a| !a.starts_with('-'))
        .map(PathBuf::from);

    let mut ready = false;
    let mut shown = false;
    let mut doc: Option<Doc> = None;
    let mut zoom: f64 = 1.0;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        let js = |code: &str| {
            let _ = webview.evaluate_script(code);
        };

        let open_path = |path: PathBuf, doc: &mut Option<Doc>| {
            let path = path.canonicalize().unwrap_or(path);
            match std::fs::read(&path) {
                Ok(bytes) => {
                    let source = String::from_utf8_lossy(&bytes).into_owned();
                    let watcher = watch(&path, proxy.clone());
                    push_doc(&webview, &window, &path, &source, false);
                    *doc = Some(Doc { path, source, _watcher: watcher });
                }
                Err(e) => {
                    let msg = format!("Could not open {}: {e}", path.display());
                    js(&format!("macdown.toast({})", json(&msg)));
                }
            }
        };

        match event {
            Event::Opened { urls } => {
                if let Some(path) = urls.into_iter().find_map(|u| u.to_file_path().ok()) {
                    if ready {
                        open_path(path, &mut doc);
                    } else {
                        pending = Some(path);
                    }
                }
            }
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                *control_flow = ControlFlow::Exit;
            }
            Event::UserEvent(ue) => match ue {
                UserEvent::Ready => {
                    ready = true;
                    if let Some(p) = pending.take() {
                        open_path(p, &mut doc);
                    }
                    if !shown {
                        window.set_visible(true);
                        window.set_focus();
                        shown = true;
                    }
                }
                UserEvent::ShowWindow => {
                    if !shown {
                        window.set_visible(true);
                        shown = true;
                    }
                }
                UserEvent::DragWindow => {
                    let _ = window.drag_window();
                }
                UserEvent::ToggleMaximize => window.set_maximized(!window.is_maximized()),
                UserEvent::OpenDialog => {
                    let mut dialog = rfd::FileDialog::new()
                        .add_filter("Markdown", MD_EXTS)
                        .add_filter("All files", &["*"]);
                    if let Some(d) = doc.as_ref().and_then(|d| d.path.parent()) {
                        dialog = dialog.set_directory(d);
                    }
                    if let Some(p) = dialog.pick_file() {
                        open_path(p, &mut doc);
                    }
                }
                UserEvent::OpenPath(p) => {
                    if p.is_dir() {
                        js("macdown.toast('Drop a Markdown file, not a folder')");
                    } else {
                        open_path(p, &mut doc);
                    }
                }
                UserEvent::FileChanged => {
                    if let Some(d) = doc.as_mut() {
                        if let Ok(bytes) = std::fs::read(&d.path) {
                            let source = String::from_utf8_lossy(&bytes).into_owned();
                            if source != d.source {
                                push_doc(&webview, &window, &d.path, &source, true);
                                d.source = source;
                            }
                        }
                    }
                }
                UserEvent::Link(href) => handle_link(&href, &proxy),
                UserEvent::Menu(id) => {
                    let run = |cmd: &str, flag: &str| {
                        if let Some(d) = &doc {
                            let _ = std::process::Command::new(cmd).arg(flag).arg(&d.path).spawn();
                        }
                    };
                    if id == open_item.id() {
                        let _ = proxy.send_event(UserEvent::OpenDialog);
                    } else if id == reload_item.id() {
                        if let Some(d) = doc.as_mut() {
                            d.source.clear();
                        }
                        let _ = proxy.send_event(UserEvent::FileChanged);
                    } else if id == reveal_item.id() {
                        run("open", "-R");
                    } else if id == edit_item.id() {
                        run("open", "-t");
                    } else if id == find_item.id() {
                        js("macdown.find()");
                    } else if id == find_next_item.id() {
                        js("macdown.findNext()");
                    } else if id == outline_item.id() {
                        js("macdown.toggleOutline()");
                    } else if id == width_item.id() {
                        js("macdown.toggleWide()");
                    } else if id == zoom_in_item.id() {
                        zoom = (zoom + 0.1).min(3.0);
                        let _ = webview.zoom(zoom);
                    } else if id == zoom_out_item.id() {
                        zoom = (zoom - 0.1).max(0.5);
                        let _ = webview.zoom(zoom);
                    } else if id == zoom_reset_item.id() {
                        zoom = 1.0;
                        let _ = webview.zoom(zoom);
                    } else if id == theme_auto.id() {
                        js("macdown.setTheme('auto')");
                    } else if id == theme_light.id() {
                        js("macdown.setTheme('light')");
                    } else if id == theme_dark.id() {
                        js("macdown.setTheme('dark')");
                    }
                }
            },
            _ => {}
        }
    });
}

/// Render `source` and hand it to the page.
fn push_doc(webview: &wry::WebView, window: &tao::window::Window, path: &Path, source: &str, keep_scroll: bool) {
    let rendered = render::render(source);
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let dir = path.parent().unwrap_or(Path::new("/"));
    let mut dir_url = utf8_percent_encode(&dir.to_string_lossy(), PATH_SET).to_string();
    if !dir_url.ends_with('/') {
        dir_url.push('/');
    }
    let base = format!("macdown://localhost{dir_url}");
    let css = if rendered.has_code { render::SYNTAX_CSS.as_str() } else { "" };
    let words = source.split_whitespace().count();
    window.set_title(&name);
    let script = format!(
        "macdown.setDoc({{html:{},name:{},path:{},base:{},css:{},words:{},keepScroll:{}}})",
        json(&rendered.html),
        json(&name),
        json(&path.to_string_lossy()),
        json(&base),
        json(css),
        words,
        keep_scroll
    );
    let _ = webview.evaluate_script(&script);
}

fn json(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| "\"\"".into())
}

/// Watch the file's directory (editors often save by atomic rename).
fn watch(path: &Path, proxy: EventLoopProxy<UserEvent>) -> Option<RecommendedWatcher> {
    let name = path.file_name()?.to_os_string();
    let mut watcher = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
        if let Ok(ev) = res {
            if ev.kind.is_access() {
                return;
            }
            if ev.paths.iter().any(|p| p.file_name() == Some(name.as_os_str())) {
                let _ = proxy.send_event(UserEvent::FileChanged);
            }
        }
    })
    .ok()?;
    watcher.watch(path.parent()?, RecursiveMode::NonRecursive).ok()?;
    Some(watcher)
}

fn handle_ipc(body: &str, proxy: &EventLoopProxy<UserEvent>) {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(body) else { return };
    let ev = match v["t"].as_str().unwrap_or("") {
        "ready" => UserEvent::Ready,
        "drag" => UserEvent::DragWindow,
        "maximize" => UserEvent::ToggleMaximize,
        "open" => UserEvent::OpenDialog,
        "link" => UserEvent::Link(v["href"].as_str().unwrap_or("").to_string()),
        _ => return,
    };
    let _ = proxy.send_event(ev);
}

fn handle_link(href: &str, proxy: &EventLoopProxy<UserEvent>) {
    if let Some(rest) = href.strip_prefix("macdown://localhost") {
        let path_part = rest.split(['#', '?']).next().unwrap_or("");
        let path = PathBuf::from(percent_decode_str(path_part).decode_utf8_lossy().into_owned());
        let is_md = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| MD_EXTS.contains(&e.to_ascii_lowercase().as_str()))
            .unwrap_or(false);
        if is_md && path.is_file() {
            let _ = proxy.send_event(UserEvent::OpenPath(path));
        } else if path.exists() {
            let _ = std::process::Command::new("open").arg(&path).spawn();
        }
    } else if href.starts_with("http://") || href.starts_with("https://") || href.starts_with("mailto:") {
        let _ = std::process::Command::new("open").arg(href).spawn();
    }
}

/// Serve the app shell and, for everything else, files from disk (images etc.).
fn serve(req: Request<Vec<u8>>) -> Response<Cow<'static, [u8]>> {
    let path = req.uri().path();
    if path == SHELL_PATH {
        return Response::builder()
            .header(CONTENT_TYPE, "text/html; charset=utf-8")
            .body(Cow::Borrowed(SHELL_HTML.as_bytes()))
            .unwrap();
    }
    let fs_path = PathBuf::from(percent_decode_str(path).decode_utf8_lossy().into_owned());
    match std::fs::read(&fs_path) {
        Ok(bytes) => Response::builder()
            .header(CONTENT_TYPE, mime_for(&fs_path))
            .body(Cow::Owned(bytes))
            .unwrap(),
        Err(_) => Response::builder().status(404).body(Cow::Borrowed(&b""[..])).unwrap(),
    }
}

fn mime_for(p: &Path) -> &'static str {
    match p.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).as_deref() {
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("svg") => "image/svg+xml",
        Some("avif") => "image/avif",
        Some("ico") => "image/x-icon",
        Some("bmp") => "image/bmp",
        Some("mp4") => "video/mp4",
        Some("webm") => "video/webm",
        Some("css") => "text/css",
        Some("pdf") => "application/pdf",
        _ => "application/octet-stream",
    }
}
