use super::fetch_remote_render_image;
use std::{
    io::{self, BufRead, Read, Write},
    net::TcpListener,
    sync::mpsc::{self, Sender, TryRecvError},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

pub(super) const QOI: &[u8] =
    b"qoif\0\0\0\x01\0\0\0\x01\x04\0\xff\x01\x02\x03\xff\0\0\0\0\0\0\0\x01";

// Share the loopback success response with the mounted image test.
pub(super) fn serve(
    status: u16,
    body: Vec<u8>,
    extra: usize,
) -> io::Result<(String, JoinHandle<io::Result<()>>)> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    listener.set_nonblocking(true)?;
    let url = format!("http://{}/image", listener.local_addr()?);
    let server = thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(5);
        let (mut stream, _) = loop {
            match listener.accept() {
                Ok(connection) => break connection,
                Err(error)
                    if error.kind() == io::ErrorKind::WouldBlock && Instant::now() < deadline =>
                {
                    thread::sleep(Duration::from_millis(5))
                }
                Err(error) => return Err(error),
            }
        };
        stream.set_read_timeout(Some(Duration::from_secs(2)))?;
        stream.set_write_timeout(Some(Duration::from_secs(2)))?;
        let mut request = Vec::new();
        let mut buffer = [0; 1024];
        while request.len() < 16 * 1024 {
            let count = stream.read(&mut buffer)?;
            request.extend_from_slice(&buffer[..count]);
            if count == 0 || request.windows(4).any(|window| window == b"\r\n\r\n") {
                break;
            }
        }
        assert!(request.starts_with(b"GET /image HTTP/1.1\r\n"));
        write!(
            stream,
            "HTTP/1.1 {status} Test\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len() + extra
        )?;
        stream.write_all(&body)
    });
    Ok((url, server))
}

fn serve_redirect_chain(
    redirects: usize,
    final_image: bool,
) -> io::Result<(String, Sender<()>, JoinHandle<io::Result<Vec<String>>>)> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    listener.set_nonblocking(true)?;
    let url = format!("http://{}/redirect/0", listener.local_addr()?);
    let expected_requests = redirects + usize::from(final_image);
    let (finished, client_finished) = mpsc::channel();
    let server = thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(5);
        let paths = (0..expected_requests)
            .map(|index| {
                let (mut stream, _) = loop {
                    match listener.accept() {
                        Ok(connection) => break connection,
                        Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                            if Instant::now() >= deadline {
                                return Err(error);
                            }
                            thread::sleep(Duration::from_millis(5));
                        }
                        Err(error) => return Err(error),
                    }
                };
                stream.set_read_timeout(Some(Duration::from_secs(2)))?;
                stream.set_write_timeout(Some(Duration::from_secs(2)))?;
                let mut request = String::new();
                io::BufReader::new(&mut stream)
                    .take(16 * 1024)
                    .read_line(&mut request)?;
                let path = request
                    .strip_prefix("GET ")
                    .and_then(|line| line.split_whitespace().next())
                    .ok_or_else(|| io::Error::other("invalid HTTP request line"))?
                    .to_owned();
                let expected_path = format!("/redirect/{index}");
                if path != expected_path {
                    return Err(io::Error::other(format!(
                        "expected {expected_path}, received {path}"
                    )));
                }
                let response = if index < redirects {
                    format!(
                        "HTTP/1.1 302 Found\r\nLocation: /redirect/{}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                        index + 1
                    )
                } else {
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        QOI.len()
                    )
                };
                stream.write_all(response.as_bytes())?;
                if index >= redirects {
                    stream.write_all(QOI)?;
                }
                Ok(path)
            })
            .collect::<io::Result<Vec<_>>>()?;
        loop {
            match listener.accept() {
                Ok(_) => {
                    return Err(io::Error::other(
                        "unexpected request beyond redirect budget",
                    ));
                }
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
                Err(error) => return Err(error),
            }
            match client_finished.try_recv() {
                Ok(()) => return Ok(paths),
                Err(TryRecvError::Disconnected) => {
                    return Err(io::Error::other(
                        "image client completion channel disconnected",
                    ));
                }
                Err(TryRecvError::Empty) => {}
            }
            if Instant::now() >= deadline {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "image client did not finish",
                ));
            }
            thread::sleep(Duration::from_millis(5));
        }
    });
    Ok((url, finished, server))
}

#[test]
fn remote_image_fetch_preserves_redirect_budget() -> io::Result<()> {
    for (redirects, final_image) in [(4, true), (5, false)] {
        let (url, finished, server) = serve_redirect_chain(redirects, final_image)?;
        let result = fetch_remote_render_image(&url);
        let completion = finished.send(());
        let paths = server
            .join()
            .map_err(|_| io::Error::other("image redirect server failed"))??;
        completion.map_err(|_| io::Error::other("image server ended before client completion"))?;
        assert_eq!(
            paths,
            (0..redirects + usize::from(final_image))
                .map(|index| format!("/redirect/{index}"))
                .collect::<Vec<_>>()
        );
        let pixels = result.and_then(|image| image.as_bytes(0).map(ToOwned::to_owned));
        assert_eq!(pixels, final_image.then(|| vec![3, 2, 1, 255]));
    }
    Ok(())
}

#[test]
fn remote_image_fetch_preserves_status_body_and_decode_failures() -> io::Result<()> {
    for (status, body, extra, expected) in [
        (200, QOI, 0, true),
        (404, QOI, 0, false),
        (200, QOI, 1, false),
        (200, &b"invalid image"[..], 0, false),
    ] {
        let (url, server) = serve(status, body.to_vec(), extra)?;
        let result = fetch_remote_render_image(&url);
        server
            .join()
            .map_err(|_| io::Error::other("image loopback server failed"))??;
        assert_eq!(result.is_some(), expected, "status={status}, extra={extra}");
        if let Some(image) = result {
            assert_eq!(image.as_bytes(0), Some([3, 2, 1, 255].as_ref()));
        }
    }
    Ok(())
}

#[test]
fn remote_image_fetch_does_not_add_ten_mebibyte_body_cap() -> Result<(), Box<dyn std::error::Error>>
{
    let pixels = image::RgbaImage::from_pixel(2048, 2048, image::Rgba([1, 2, 3, 255]));
    let mut encoded = io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(pixels).write_to(&mut encoded, image::ImageFormat::Bmp)?;
    let body = encoded.into_inner();
    assert!(body.len() > 10 * 1024 * 1024);
    let (url, server) = serve(200, body, 0)?;
    let result = fetch_remote_render_image(&url);
    server
        .join()
        .map_err(|_| io::Error::other("image loopback server failed"))??;
    assert_eq!(
        result.and_then(|image| image.as_bytes(0).map(|bytes| bytes.len())),
        Some(2048 * 2048 * 4)
    );
    Ok(())
}
