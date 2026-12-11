use crate::tests::{TestResponse, test_server_with_responses};
use crate::{Release, ReleaseAsset, Updater, UpdaterError, lower_hex, sha256_file};
use std::{
    fs, io,
    path::PathBuf,
    thread::JoinHandle,
    time::{Duration, Instant},
};

const AGENT: &str = "liora-migration-regression/1";
const RELEASES: &str = "/repos/owner/repo/releases";
const TEXT_LIMIT: usize = 10 * 1024 * 1024;

fn response(status: u16, body: &[u8]) -> TestResponse {
    TestResponse::Raw {
        response: [
            format!("HTTP/1.1 {status} Test\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).into_bytes(),
            body.to_vec(),
        ].concat(),
        user_agent: AGENT,
        pause_after: Duration::ZERO,
    }
}

fn join(server: JoinHandle<io::Result<()>>) -> io::Result<()> {
    let result = server
        .join()
        .map_err(|_| io::Error::other("loopback server failed"))?;
    result
}

fn updater(base: &str) -> Updater {
    Updater::new("owner", "repo")
        .with_api_base(base)
        .with_user_agent(AGENT)
}

#[test]
fn releases_preserve_headers_and_lossy_utf8() -> Result<(), Box<dyn std::error::Error>> {
    let body = b"[{\"tag_name\":\"v1\",\"name\":\"bad\xffname\",\"prerelease\":false,\"draft\":false,\"assets\":[]}]";
    let (base, server) = test_server_with_responses(vec![(RELEASES, response(200, body))])?;
    let result = updater(&base).releases();
    join(server)?;
    let releases = result?;
    assert_eq!(releases.len(), 1);
    assert_eq!(releases[0].name.as_deref(), Some("bad\u{fffd}name"));
    Ok(())
}

#[test]
fn releases_preserve_ten_mebibyte_text_limit() -> Result<(), Box<dyn std::error::Error>> {
    for length in [TEXT_LIMIT, TEXT_LIMIT + 1] {
        let mut body = vec![b' '; length];
        body[..2].copy_from_slice(b"[]");
        let (base, server) = test_server_with_responses(vec![(RELEASES, response(200, &body))])?;
        let result = updater(&base).releases();
        join(server)?;
        if length == TEXT_LIMIT {
            assert!(result?.is_empty());
        } else {
            assert!(
                matches!(result, Err(UpdaterError::Io(error)) if error.kind() == io::ErrorKind::Other)
            );
        }
    }
    Ok(())
}

#[test]
fn releases_reject_http_error_status() -> io::Result<()> {
    let (base, server) = test_server_with_responses(vec![(RELEASES, response(503, b"[]"))])?;
    let result = updater(&base).releases();
    join(server)?;
    assert!(
        matches!(result, Err(UpdaterError::Http(error)) if matches!(*error, ureq::Error::StatusCode(503)))
    );
    Ok(())
}

#[test]
fn releases_deadline_covers_headers_and_body() -> io::Result<()> {
    for headers in [
        vec![],
        b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n".to_vec(),
    ] {
        let stalled_body = !headers.is_empty();
        let (base, server) = test_server_with_responses(vec![(
            RELEASES,
            TestResponse::Raw {
                response: headers,
                user_agent: AGENT,
                pause_after: Duration::from_millis(750),
            },
        )])?;
        let started = Instant::now();
        let result = updater(&base)
            .with_timeout(Duration::from_millis(200))
            .releases();
        let elapsed = started.elapsed();
        join(server)?;
        assert!(
            elapsed < Duration::from_millis(750),
            "deadline was not enforced during peer stall: {elapsed:?}"
        );
        if stalled_body {
            assert!(
                matches!(result, Err(UpdaterError::Io(error)) if error.get_ref().and_then(|source| source.downcast_ref::<ureq::Error>()).is_some_and(|source| matches!(source, ureq::Error::Timeout(_))))
            );
        } else {
            assert!(
                matches!(result, Err(UpdaterError::Http(error)) if matches!(*error, ureq::Error::Timeout(_)))
            );
        }
    }
    Ok(())
}

fn cache(name: &str) -> io::Result<PathBuf> {
    let path = std::env::temp_dir().join(format!(
        "liora-http-migration-{name}-{}",
        std::process::id()
    ));
    fs::create_dir(&path)?;
    Ok(path)
}

fn release(base: &str) -> Release {
    Release {
        tag: "v1".into(),
        name: None,
        prerelease: false,
        draft: false,
        assets: vec![
            ReleaseAsset {
                name: "SHA256SUMS.txt".into(),
                download_url: format!("{base}/checksums"),
                size: 0,
            },
            ReleaseAsset {
                name: "app.bin".into(),
                download_url: format!("{base}/asset"),
                size: 3,
            },
        ],
    }
}

#[test]
fn checksum_and_asset_http_errors_keep_destination_and_clean_staging() -> io::Result<()> {
    for fail_asset in [false, true] {
        let checksums =
            b"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad  app.bin\n";
        let mut responses = vec![(
            "/checksums",
            response(if fail_asset { 200 } else { 404 }, checksums),
        )];
        if fail_asset {
            responses.push(("/asset", response(404, b"abc")));
        }
        let (base, server) = test_server_with_responses(responses)?;
        let release = release(&base);
        let cache = cache(if fail_asset {
            "asset-status"
        } else {
            "checksum-status"
        })?;
        let destination = cache.join("app.bin");
        fs::write(&destination, b"existing")?;
        let result = updater(&base).download_verified_asset(&release, &release.assets[1], &cache);
        join(server)?;
        assert!(
            matches!(result, Err(UpdaterError::Http(error)) if matches!(*error, ureq::Error::StatusCode(404)))
        );
        assert_eq!(fs::read(&destination)?, b"existing");
        assert_eq!(fs::read_dir(&cache)?.count(), 1);
        fs::remove_dir_all(&cache)?;
    }
    Ok(())
}

#[test]
fn sha256_file_matches_independent_known_vectors() -> Result<(), Box<dyn std::error::Error>> {
    let cache = cache("sha256")?;
    let file = cache.join("vector");
    for (input, expected) in [
        (
            &b""[..],
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        ),
        (
            &b"abc"[..],
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        ),
    ] {
        fs::write(&file, input)?;
        assert_eq!(sha256_file(&file)?, expected);
    }
    fs::remove_dir_all(cache)?;
    Ok(())
}

#[test]
fn releases_keep_original_redirect_budget() -> Result<(), Box<dyn std::error::Error>> {
    for redirect_fifth in [false, true] {
        let paths = [RELEASES, "/1", "/2", "/3", "/4", "/5", "/6"];
        let responses = (0..5).map(|index| {
            let response = if index == 4 && !redirect_fifth {
                response(200, b"[]")
            } else {
                TestResponse::Raw {
                    response: format!("HTTP/1.1 302 Found\r\nLocation: {}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n", paths[index + 1]).into_bytes(),
                    user_agent: AGENT,
                    pause_after: Duration::ZERO,
                }
            };
            (paths[index], response)
        }).collect();
        let (base, server) = test_server_with_responses(responses)?;
        let result = updater(&base).releases();
        join(server)?;
        if redirect_fifth {
            assert!(
                matches!(result, Err(UpdaterError::Http(error)) if matches!(*error, ureq::Error::TooManyRedirects))
            );
        } else {
            assert!(result?.is_empty());
        }
    }
    Ok(())
}

#[test]
fn verified_download_streams_beyond_text_limit() -> Result<(), Box<dyn std::error::Error>> {
    use sha2::{Digest, Sha256};
    let body = vec![b'a'; TEXT_LIMIT + 1];
    let checksum = format!("{}  app.bin\n", lower_hex(Sha256::digest(&body)));
    let (base, server) = test_server_with_responses(vec![
        ("/checksums", response(200, checksum.as_bytes())),
        ("/asset", response(200, &body)),
    ])?;
    let mut release = release(&base);
    release.assets[1].size = body.len() as u64;
    let cache = cache("large-artifact")?;
    let result = updater(&base).download_verified_asset(&release, &release.assets[1], &cache);
    join(server)?;
    let destination = result?;
    assert_eq!(fs::read(destination)?, body);
    assert_eq!(fs::read_dir(&cache)?.count(), 1);
    fs::remove_dir_all(cache)?;
    Ok(())
}
