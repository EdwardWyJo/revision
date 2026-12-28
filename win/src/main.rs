//! Revision for Windows. The screens are the same ones the phone uses, built
//! into the program; this part gives them a window, a folder to keep things in
//! and a way to fetch papers.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod files;
#[allow(dead_code)]
#[path = "../../src/books.rs"]
mod books;
#[allow(dead_code)]
#[path = "../../src/papers.rs"]
mod papers;
#[allow(dead_code)]
#[path = "../../src/syllabus.rs"]
mod syllabus;

use std::borrow::Cow;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop};
use tao::window::WindowBuilder;
use wry::http::{Method, Request, Response};
use wry::{WebContext, WebViewBuilder, WebViewBuilderExtWindows};

macro_rules! site {
    ($($name:literal $kind:literal),* $(,)?) => {
        fn built_in(name: &str) -> Option<(&'static [u8], &'static str)> {
            match name {
                $($name => Some((include_bytes!(concat!("../../site/", $name)), $kind)),)*
                _ => None,
            }
        }
    };
}
site! {
    "index.html" "text/html; charset=utf-8",
    "app.js" "text/javascript; charset=utf-8",
    "app.css" "text/css; charset=utf-8",
    "engine.wasm" "application/wasm",
    "pdf.wasm" "application/wasm",
    "manifest.webmanifest" "application/manifest+json",
    "icon-180.png" "image/png",
    "icon-512.png" "image/png",
}

fn reply(code: u16, kind: &str, body: impl Into<Cow<'static, [u8]>>) -> Response<Cow<'static, [u8]>> {
    Response::builder().status(code).header("Content-Type", kind).header("Cache-Control", "no-store").body(body.into()).unwrap()
}

fn answer(r: Request<Vec<u8>>) -> Response<Cow<'static, [u8]>> {
    let path = r.uri().path().trim_start_matches('/').to_string();
    let failed = |e: String| reply(500, "text/plain; charset=utf-8", e.into_bytes());
    match (r.method(), path.as_str()) {
        (&Method::GET, "local/progress") => reply(200, "application/json", files::progress(&files::data()).unwrap_or_default().into_bytes()),
        (&Method::POST, "local/progress") => match files::save(&files::data(), &String::from_utf8_lossy(r.body())) {
            Ok(()) => reply(200, "text/plain", Vec::new()),
            Err(e) => failed(e.to_string()),
        },
        (&Method::POST, p) if p.starts_with("local/by-hand/") => match files::by_hand(&p["local/by-hand/".len()..]) {
            Ok(()) => reply(200, "text/plain", Vec::new()),
            Err(e) => failed(e.to_string()),
        },
        (&Method::POST, p) if p.starts_with("local/delete/") => match files::delete(&p["local/delete/".len()..]) {
            Ok(()) => reply(200, "text/plain", Vec::new()),
            Err(e) => failed(e.to_string()),
        },
        (&Method::POST, "local/delete-all") => match files::delete_all() {
            Ok(()) => reply(200, "text/plain", Vec::new()),
            Err(e) => failed(e.to_string()),
        },
        (&Method::POST, "local/alfie/on" | "local/alfie/off") => match files::set_alfie(path.ends_with("on")) {
            Ok(()) => reply(200, "text/plain", Vec::new()),
            Err(e) => failed(e.to_string()),
        },
        (&Method::POST, "local/collect") => match files::collect_again() {
            Ok(()) => reply(200, "text/plain", Vec::new()),
            Err(e) => failed(e.to_string()),
        },
        (&Method::GET, "local/papers") => reply(200, "application/json", serde_json::to_vec(&files::have()).unwrap_or_default()),
        (&Method::GET, p) if p.starts_with("local/paper/") => match files::read_paper(&p["local/paper/".len()..]) {
            Ok(b) => reply(200, "application/pdf", b),
            Err(e) => failed(e.to_string()),
        },
        (&Method::GET, p) => match built_in(if p.is_empty() { "index.html" } else { p }) {
            Some((b, kind)) => reply(200, kind, b),
            None => reply(404, "text/plain", Vec::new()),
        },
        _ => reply(405, "text/plain", Vec::new()),
    }
}

fn main() {
    let dir = files::data();
    let _ = std::fs::create_dir_all(&dir);
    // two windows would overwrite each other's progress
    let lock = std::fs::File::create(dir.join(".lock"));
    if let Ok(f) = &lock
        && matches!(f.try_lock(), Err(std::fs::TryLockError::WouldBlock))
    {
        return;
    }
    std::thread::spawn(files::collect);

    let events = EventLoop::new();
    let window = WindowBuilder::new().with_title("Revision").with_inner_size(LogicalSize::new(1280.0, 820.0)).with_min_inner_size(LogicalSize::new(380.0, 480.0)).build(&events).expect("a window");
    // just after closing, Windows can still be putting the last window away
    let mut tries = 0;
    let (view, _context) = loop {
        let mut context = WebContext::new(Some(dir.join("window")));
        let made = WebViewBuilder::new_with_web_context(&mut context)
            .with_https_scheme(true)
            .with_asynchronous_custom_protocol("revision".into(), |_, request, responder| {
                std::thread::spawn(move || responder.respond(answer(request)));
            })
            .with_new_window_req_handler(|url, _| {
                files::browse(&url);
                wry::NewWindowResponse::Deny
            })
            .with_url("revision://localhost/")
            .build(&window);
        match made {
            Ok(v) => break (v, context),
            Err(_) if tries < 40 => {
                tries += 1;
                std::thread::sleep(std::time::Duration::from_millis(250));
            }
            Err(e) => return files::say(&format!("Revision couldn’t open its window. It needs Microsoft Edge WebView2, which comes with Windows 11.\n\n{e}")),
        }
    };
    events.run(move |event, _, flow| {
        let _ = (&view, &lock);
        *flow = ControlFlow::Wait;
        if let Event::WindowEvent { event: WindowEvent::CloseRequested, .. } = event {
            *flow = ControlFlow::Exit;
        }
    });
}
