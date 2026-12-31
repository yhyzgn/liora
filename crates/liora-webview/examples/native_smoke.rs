#[cfg(target_os = "linux")]
mod linux {
    use gpui::{
        App, AppContext, AsyncApp, Context, Entity, IntoElement, Render, Window, WindowHandle,
        WindowOptions, prelude::*,
    };
    use liora_webview::{Error, Event, WebView};
    use std::{
        cell::{Cell, RefCell},
        error::Error as StdError,
        io::{self, Read, Write},
        net::TcpListener,
        rc::Rc,
        sync::{
            Arc,
            atomic::{AtomicBool, Ordering},
        },
        time::{Duration, Instant},
    };
    use wry::raw_window_handle::{HasWindowHandle, RawWindowHandle};

    type SmokeResult<T> = Result<T, Box<dyn StdError>>;
    const PAYLOAD: &str = "quote');window.ipc.postMessage('injected')//";
    const POLL_INTERVAL: Duration = Duration::from_millis(50);
    const POLL_ATTEMPTS: usize = 100;

    #[derive(Default)]
    struct Progress {
        ready: Cell<bool>,
        echoed: Cell<bool>,
        navigated: Cell<bool>,
        failure: RefCell<Option<String>>,
        viewports: RefCell<[Option<(u32, u32)>; 2]>,
        allocations: RefCell<[Option<gpui::Bounds<gpui::Pixels>>; 2]>,
    }

    struct Children {
        child: Entity<WebView>,
        other: Entity<WebView>,
        _events: Rc<[gpui::Subscription; 2]>,
    }

    struct Smoke {
        children: Result<Children, String>,
        progress: Rc<Progress>,
    }

    impl Render for Smoke {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let root = gpui::div().size_full().flex();
            match &self.children {
                Ok(children) => root
                    .child(child_region(
                        children.child.clone(),
                        self.progress.clone(),
                        0,
                    ))
                    .child(child_region(
                        children.other.clone(),
                        self.progress.clone(),
                        1,
                    )),
                Err(error) => root.child(error.clone()),
            }
        }
    }

    fn child_region(
        child: Entity<WebView>,
        progress: Rc<Progress>,
        index: usize,
    ) -> impl IntoElement {
        gpui::div().relative().flex_1().h_full().child(child).child(
            gpui::canvas(
                |_, _, _| (),
                move |bounds, _, _, _| {
                    progress.allocations.borrow_mut()[index] = Some(bounds);
                },
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        )
    }

    fn create_children(
        window: &mut Window,
        cx: &mut App,
        progress: Rc<Progress>,
    ) -> SmokeResult<Children> {
        let child = WebView::try_new(window, cx)?;
        let other = match WebView::try_new(window, cx) {
            Ok(other) => other,
            Err(error) => {
                child.update(cx, |child, _| child.close());
                return Err(error.into());
            }
        };
        let child_progress = progress.clone();
        let events = cx.subscribe(&child, move |_, event, _| {
            record_event(event, 0, &child_progress);
        });
        let other_events = cx.subscribe(&other, move |_, event, _| {
            record_event(event, 1, &progress);
        });
        child.update(cx, |child, _| child.load_html("<body style='background:#135;color:white'><h1>GPUI + WRY CHILD</h1><script>window.addEventListener('liora-message',e=>window.ipc.postMessage('echo:'+e.data));window.ipc.postMessage('ready')</script></body>"))?;
        other.update(cx, |other, _| other.load_html("<body style='background:#940;color:white'><h1>SECOND CHILD</h1><script>const report=()=>window.ipc.postMessage('viewport:'+innerWidth+':'+innerHeight);addEventListener('resize',report);report()</script></body>"))?;
        Ok(Children {
            child,
            other,
            _events: Rc::new([events, other_events]),
        })
    }

    fn record_event(event: &Event, index: usize, progress: &Progress) {
        match event {
            Event::Message(body) if body == "injected" => {
                record_failure(progress, "host message ran as JavaScript source".into());
            }
            Event::MessageTooLarge => {
                record_failure(
                    progress,
                    format!("child {index} message exceeded the limit"),
                );
            }
            Event::EventsDropped => {
                record_failure(progress, format!("child {index} events were dropped"));
            }
            Event::NativeError(error) => {
                record_failure(
                    progress,
                    format!("child {index} native bounds update: {error}"),
                );
            }
            Event::Message(body) => {
                if index == 0 {
                    if body == "ready" {
                        progress.ready.set(true);
                    }
                    if body == &format!("echo:{PAYLOAD}") {
                        progress.echoed.set(true);
                    }
                    if body == "navigated" {
                        progress.navigated.set(true);
                    }
                }
                record_viewport(body, index, progress);
            }
            _ => {}
        }
    }

    fn record_failure(progress: &Progress, error: String) {
        let mut failure = progress.failure.borrow_mut();
        if failure.is_none() {
            *failure = Some(error);
        }
    }

    fn record_viewport(body: &str, index: usize, progress: &Progress) {
        let Some(size) = body.strip_prefix("viewport:") else {
            return;
        };
        let Some((width, height)) = size.split_once(':') else {
            record_failure(progress, format!("invalid viewport message: {body}"));
            return;
        };
        match (width.parse::<u32>(), height.parse::<u32>()) {
            (Ok(width), Ok(height)) => {
                progress.viewports.borrow_mut()[index] = Some((width, height))
            }
            _ => record_failure(progress, format!("invalid viewport dimensions: {body}")),
        }
    }

    fn serve(server: TcpListener, stop: &AtomicBool) -> io::Result<()> {
        let deadline = Instant::now() + Duration::from_secs(15);
        let mut stream = loop {
            match server.accept() {
                Ok((stream, _)) => break stream,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    if stop.load(Ordering::Acquire) {
                        return Ok(());
                    }
                    if Instant::now() >= deadline {
                        return Err(io::Error::new(
                            io::ErrorKind::TimedOut,
                            "navigation request",
                        ));
                    }
                    std::thread::park_timeout(Duration::from_millis(10));
                }
                Err(error) => return Err(error),
            }
        };
        stream.set_read_timeout(Some(POLL_INTERVAL))?;
        stream.set_write_timeout(Some(Duration::from_secs(2)))?;
        let request_deadline = Instant::now() + Duration::from_secs(2);
        let mut headers = Vec::new();
        while !headers.ends_with(b"\r\n\r\n") {
            if stop.load(Ordering::Acquire) {
                return Ok(());
            }
            if Instant::now() >= request_deadline {
                return Err(io::Error::new(io::ErrorKind::TimedOut, "request headers"));
            }
            if headers.len() >= 16 * 1024 {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "request headers exceed 16 KiB",
                ));
            }
            let mut byte = [0_u8; 1];
            match stream.read(&mut byte) {
                Ok(0) => {
                    return Err(io::Error::new(
                        io::ErrorKind::UnexpectedEof,
                        "request headers",
                    ));
                }
                Ok(_) => headers.push(byte[0]),
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                    ) => {}
                Err(error) => return Err(error),
            }
        }
        let html = "<body style='background:#047;color:white'><h1>LOCAL NAVIGATION</h1><script>window.ipc.postMessage('navigated');const report=()=>window.ipc.postMessage('viewport:'+innerWidth+':'+innerHeight);addEventListener('resize',report);report()</script></body>";
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{html}",
            html.len()
        );
        stream.write_all(response.as_bytes())
    }

    async fn wait_for(
        flag: &Cell<bool>,
        progress: &Progress,
        cx: &AsyncApp,
        stage: &str,
    ) -> SmokeResult<()> {
        for _ in 0..POLL_ATTEMPTS {
            cx.background_executor().timer(POLL_INTERVAL).await;
            if let Some(error) = progress.failure.borrow().as_ref() {
                return Err(error.clone().into());
            }
            if flag.get() {
                return Ok(());
            }
        }
        Err(format!("timed out waiting for {stage}").into())
    }

    struct CaptureProcess(std::process::Child);

    impl Drop for CaptureProcess {
        fn drop(&mut self) {
            match self.0.try_wait() {
                Ok(Some(_)) => return,
                Ok(None) => {}
                Err(error) => eprintln!("capture status during cleanup: {error}"),
            }
            if let Err(error) = self.0.kill() {
                eprintln!("capture termination during cleanup: {error}");
            }
            if let Err(error) = self.0.wait() {
                eprintln!("capture reaping during cleanup: {error}");
            }
        }
    }

    fn capture_output(path: &std::path::Path) -> io::Result<std::fs::File> {
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
    }

    async fn capture(
        handle: WindowHandle<Smoke>,
        cx: &mut AsyncApp,
        stage: &str,
    ) -> SmokeResult<()> {
        let Some(path) = std::env::var_os("LIORA_WEBVIEW_SCREENSHOT") else {
            return Ok(());
        };
        let (id, size) = handle.update(cx, |_, window, _| -> SmokeResult<_> {
            let raw = HasWindowHandle::window_handle(window)?.as_raw();
            let RawWindowHandle::Xcb(handle) = raw else {
                return Err("expected an XCB window for capture".into());
            };
            let bounds = window.bounds();
            Ok((
                handle.window.get().to_string(),
                format!(
                    "{}x{}",
                    f32::from(bounds.size.width) as u32,
                    f32::from(bounds.size.height) as u32
                ),
            ))
        })??;
        let path = std::path::PathBuf::from(path);
        let path = if stage == "initial" {
            path
        } else {
            path.with_file_name(format!("{stage}.png"))
        };
        let display = std::env::var("DISPLAY")?;
        let output = capture_output(&path)?;
        let mut child = CaptureProcess(
            std::process::Command::new("ffmpeg")
                .args([
                    "-hide_banner",
                    "-loglevel",
                    "error",
                    "-nostdin",
                    "-f",
                    "x11grab",
                    "-window_id",
                    &id,
                    "-video_size",
                    &size,
                    "-i",
                    &display,
                    "-frames:v",
                    "1",
                    "-c:v",
                    "png",
                    "-f",
                    "image2pipe",
                    "pipe:1",
                ])
                .stdout(output)
                .spawn()?,
        );
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            match child.0.try_wait() {
                Ok(Some(status)) if status.success() => return Ok(()),
                Ok(Some(status)) => return Err(format!("native capture failed: {status}").into()),
                Ok(None) if Instant::now() < deadline => {
                    cx.background_executor().timer(POLL_INTERVAL).await;
                }
                result => {
                    child.0.kill()?;
                    child.0.wait()?;
                    result?;
                    return Err("native capture timed out".into());
                }
            }
        }
    }

    async fn verify_viewports(
        handle: WindowHandle<Smoke>,
        progress: &Progress,
        size: gpui::Size<gpui::Pixels>,
        cx: &mut AsyncApp,
    ) -> SmokeResult<()> {
        let mut expected = [None, None];
        for _ in 0..POLL_ATTEMPTS {
            cx.background_executor().timer(POLL_INTERVAL).await;
            if let Some(error) = progress.failure.borrow().as_ref() {
                return Err(error.clone().into());
            }
            let actual = handle.update(cx, |_, window, _| window.viewport_size())?;
            let allocations = *progress.allocations.borrow();
            let [Some(left), Some(right)] = allocations else {
                continue;
            };
            expected = allocations.map(|bounds| {
                bounds.map(|bounds| {
                    (
                        f64::from(bounds.size.width).round() as u32,
                        f64::from(bounds.size.height).round() as u32,
                    )
                })
            });
            let regions_fit = left.origin == gpui::point(gpui::px(0.0), gpui::px(0.0))
                && left.size.height == size.height
                && right.origin.y == gpui::px(0.0)
                && right.size.height == size.height
                && left.origin.x + left.size.width == right.origin.x
                && right.origin.x + right.size.width == size.width
                && (f64::from(left.size.width) - f64::from(right.size.width)).abs() <= 1.0;
            if actual == size && regions_fit && *progress.viewports.borrow() == expected {
                println!(
                    "VIEWPORT host={size:?} pages={:?}",
                    *progress.viewports.borrow()
                );
                return Ok(());
            }
        }
        Err(format!("native page viewports do not match GPUI allocations: {:?} != {expected:?}, host target={size:?}", *progress.viewports.borrow()).into())
    }

    async fn verify(
        handle: WindowHandle<Smoke>,
        progress: Rc<Progress>,
        url: String,
        cx: &mut AsyncApp,
    ) -> SmokeResult<()> {
        handle.update(cx, |root, _, _| {
            root.children.as_ref().map(|_| ()).map_err(Clone::clone)
        })??;
        wait_for(&progress.ready, &progress, cx, "GTK page IPC").await?;
        handle.update(cx, |root, _, cx| -> SmokeResult<()> {
            let children = root.children.as_ref().map_err(Clone::clone)?;
            children.child.update(cx, |child, _| -> SmokeResult<()> {
                if !matches!(child.navigate("file:///etc/passwd"), Err(Error::InvalidUrl)) {
                    return Err("file navigation was accepted".into());
                }
                child.post_message(PAYLOAD)?;
                Ok(())
            })
        })??;
        wait_for(
            &progress.echoed,
            &progress,
            cx,
            "quoted host data round-trip",
        )
        .await?;
        handle.update(cx, |root, _, cx| -> SmokeResult<()> {
            let children = root.children.as_ref().map_err(Clone::clone)?;
            children.child.update(cx, |child, _| child.navigate(&url))?;
            Ok(())
        })??;
        wait_for(
            &progress.navigated,
            &progress,
            cx,
            "local HTTP navigation IPC",
        )
        .await?;
        let initial = handle.update(cx, |_, window, _| window.viewport_size())?;
        verify_viewports(handle, &progress, initial, cx).await?;
        capture(handle, cx, "initial").await?;
        for (stage, width, height) in [
            ("shrink", 800.0, 600.0),
            ("grow", 1200.0, 800.0),
            ("shrink-again", 802.0, 602.0),
            ("same-size", 802.0, 602.0),
            ("odd-width", 801.0, 603.0),
        ] {
            let size = gpui::size(gpui::px(width), gpui::px(height));
            handle.update(cx, |_, window, _| window.resize(size))?;
            verify_viewports(handle, &progress, size, cx).await?;
            capture(handle, cx, stage).await?;
        }
        if let Some(error) = progress.failure.borrow().as_ref() {
            return Err(error.clone().into());
        }
        let (other, _events) = handle.update(cx, |root, window, cx| -> SmokeResult<_> {
            let children = root.children.as_ref().map_err(Clone::clone)?;
            children.child.update(cx, |child, _| -> SmokeResult<()> {
                let current = child.url()?;
                if !current.starts_with(&url) {
                    return Err(format!("unexpected URL: {current}").into());
                }
                child.close();
                if !child.is_closed() || !matches!(child.reload(), Err(Error::Closed)) {
                    return Err("explicit close did not reject subsequent operations".into());
                }
                Ok(())
            })?;
            if let Some(error) = progress.failure.borrow().as_ref() {
                return Err(error.clone().into());
            }
            let other = children.other.clone();
            if other.read(cx).is_closed() {
                return Err("second native child closed before parent teardown".into());
            }
            let events = children._events.clone();
            window.remove_window();
            Ok((other, events))
        })??;
        for _ in 0..POLL_ATTEMPTS {
            if let Some(error) = progress.failure.borrow().as_ref() {
                return Err(error.clone().into());
            }
            if cx.update(|cx| other.read(cx).is_closed()) {
                return Ok(());
            }
            cx.background_executor().timer(POLL_INTERVAL).await;
        }
        Err("parent close did not destroy retained native child".into())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn capture_never_replaces_existing_files_or_symlinks() -> io::Result<()> {
            use std::os::unix::fs::symlink;
            let root = std::env::temp_dir().join(format!("liora-capture-{}", std::process::id()));
            std::fs::create_dir(&root)?;
            let result = (|| -> io::Result<()> {
                let existing = root.join("existing.png");
                std::fs::write(&existing, b"preserved")?;
                let live_link = root.join("live.png");
                symlink(&existing, &live_link)?;
                let missing = root.join("missing.png");
                let dangling = root.join("dangling.png");
                symlink(&missing, &dangling)?;
                for path in [&existing, &live_link, &dangling] {
                    let opened = capture_output(path);
                    assert!(
                        matches!(opened, Err(ref error) if error.kind() == io::ErrorKind::AlreadyExists)
                    );
                }
                assert_eq!(std::fs::read(&existing)?, b"preserved");
                assert_eq!(std::fs::read_link(&live_link)?, existing);
                assert_eq!(std::fs::read_link(&dangling)?, missing);
                assert!(
                    matches!(std::fs::symlink_metadata(&missing), Err(error) if error.kind() == io::ErrorKind::NotFound)
                );
                let fresh = root.join("fresh.png");
                capture_output(&fresh)?.write_all(b"new capture")?;
                assert_eq!(std::fs::read(&fresh)?, b"new capture");
                Ok(())
            })();
            std::fs::remove_dir_all(&root)?;
            result
        }

        #[test]
        fn queue_failures_are_terminal_for_both_children() {
            for index in 0..2 {
                for event in [Event::MessageTooLarge, Event::EventsDropped] {
                    let progress = Progress::default();
                    record_event(&event, index, &progress);
                    assert!(
                        progress.failure.borrow().is_some(),
                        "child {index}: {event:?}"
                    );
                }
            }
        }

        #[test]
        fn callbacks_preserve_the_first_failure() {
            for index in 0..2 {
                let progress = Progress::default();
                record_event(&Event::NativeError("original".into()), index, &progress);
                let first = progress.failure.borrow().clone();
                for event in [
                    Event::NativeError("later".into()),
                    Event::Message("viewport:broken".into()),
                    Event::Message("viewport:no:2".into()),
                    Event::Message("ready".into()),
                ] {
                    record_event(&event, index, &progress);
                    assert_eq!(*progress.failure.borrow(), first);
                }
            }
        }

        #[test]
        fn callbacks_keep_primary_milestones_and_both_viewports() {
            let progress = Progress::default();
            let secondary = Progress::default();
            for body in [
                "ready".to_string(),
                format!("echo:{PAYLOAD}"),
                "navigated".into(),
            ] {
                record_event(&Event::Message(body.clone()), 1, &secondary);
                assert!(
                    !secondary.ready.get() && !secondary.echoed.get() && !secondary.navigated.get()
                );
                record_event(&Event::Message(body), 0, &progress);
            }
            assert!(progress.ready.get() && progress.echoed.get() && progress.navigated.get());
            record_event(&Event::Message("viewport:400:603".into()), 0, &progress);
            record_event(&Event::Message("viewport:401:603".into()), 1, &progress);
            assert_eq!(
                *progress.viewports.borrow(),
                [Some((400, 603)), Some((401, 603))]
            );
            record_event(&Event::Message("injected".into()), 0, &progress);
            assert!(progress.failure.borrow().is_some());
        }
    }

    pub fn run() -> SmokeResult<()> {
        let server = TcpListener::bind("127.0.0.1:0")?;
        server.set_nonblocking(true)?;
        let url = format!("http://{}/", server.local_addr()?);
        let stop = Arc::new(AtomicBool::new(false));
        let server_stop = stop.clone();
        let worker = std::thread::spawn(move || serve(server, &server_stop));
        let outcome = Rc::new(RefCell::new(Some(
            "smoke exited before completion".to_string(),
        )));
        let result = outcome.clone();
        gpui_platform::application().run(move |cx| {
            let progress = Rc::new(Progress::default());
            let root_progress = progress.clone();
            // Keep the request alive until GPUI finishes creating the native parent.
            let opening = cx.open_window(WindowOptions::default(), move |window, cx| {
                let children = create_children(window, cx, root_progress.clone())
                    .map_err(|error| error.to_string());
                cx.new(|_| Smoke {
                    children,
                    progress: root_progress,
                })
            });
            cx.spawn(async move |cx| {
                let handle = match opening.await {
                    Ok(handle) => handle,
                    Err(error) => {
                        *outcome.borrow_mut() = Some(format!("GPUI window setup: {error}"));
                        cx.update(|cx| cx.quit());
                        return;
                    }
                };
                match verify(handle, progress, url, cx).await {
                    Ok(()) => *outcome.borrow_mut() = None,
                    Err(error) => *outcome.borrow_mut() = Some(error.to_string()),
                }
                cx.update(|cx| cx.quit());
            })
            .detach();
        });
        stop.store(true, Ordering::Release);
        let server_result = match worker.join() {
            Ok(result) => result,
            Err(_) => Err(io::Error::other("navigation server thread failed")),
        };
        if let Some(error) = result.borrow_mut().take() {
            return Err(error.into());
        }
        server_result?;
        println!("PASS: GTK IPC, navigation, safe message bridge, explicit and parent teardown");
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(target_os = "linux")]
    linux::run()?;
    Ok(())
}
