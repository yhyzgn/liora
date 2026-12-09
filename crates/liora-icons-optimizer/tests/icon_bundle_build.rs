#[path = "../../../scripts/icon_bundle_build.rs"]
mod icon_bundle_build;

use std::{
    env,
    error::Error,
    fs::{self, File, OpenOptions, TryLockError},
    io::{self, BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Command, ExitStatus, Stdio},
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc::{self, Receiver},
    },
    thread,
    time::{Duration, Instant},
};

#[cfg(unix)]
use std::os::unix::fs::DirBuilderExt;

type TestResult = Result<(), Box<dyn Error>>;
const LIMIT: Duration = Duration::from_secs(30);
const FIRST: &[u8] = "<svg data-version='first 雪'/>".as_bytes();
const SECOND: &[u8] = b"<svg data-version='second &amp; final'/>";
static NEXT: AtomicU64 = AtomicU64::new(0);

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Result<Self, Box<dyn Error>> {
        let path = env::temp_dir().join(format!(
            "liora-icon-build-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        builder.mode(0o700);
        builder.create(&path)?;
        let fixture = Self(path);
        fixture.write(
            "Cargo.toml",
            "[workspace]\nmembers = ['apps/fixture-app', 'lucide']\nresolver = '2'\n",
        )?;
        fixture.write(
            "apps/fixture-app/Cargo.toml",
            "[package]\nname = 'fixture-app'\nversion = '0.1.0'\nedition = '2024'\n\
             [dependencies]\nliora-icons-lucide = { path = '../../lucide' }\n",
        )?;
        fixture.write(
            "apps/fixture-app/src/lib.rs",
            "fn icons() { let _ = liora_icons_lucide::IconName::Search; }",
        )?;
        fixture.write(
            "apps/fixture-app/content/snippets/icons.rs",
            "fn icons() { let _ = liora_icons_lucide::IconName::ArrowLeft; }",
        )?;
        fixture.write(
            "lucide/Cargo.toml",
            "[package]\nname = 'liora-icons-lucide'\nversion = '0.1.0'\nedition = '2024'\n",
        )?;
        fixture.write("lucide/src/lib.rs", "")?;
        fixture.write("lucide/assets/svgs/search.svg", FIRST)?;
        fixture.write("lucide/assets/svgs/arrow-left.svg", b"<svg id='arrow'/>")?;
        fixture.write(
            "Cargo.lock",
            "version = 4\n[[package]]\nname = 'fixture-app'\nversion = '0.1.0'\n\
             dependencies = ['liora-icons-lucide']\n\
             [[package]]\nname = 'liora-icons-lucide'\nversion = '0.1.0'\n",
        )?;
        Ok(fixture)
    }

    fn write(&self, relative: &str, bytes: impl AsRef<[u8]>) -> io::Result<()> {
        let path = self.0.join(relative);
        fs::create_dir_all(
            path.parent()
                .ok_or_else(|| io::Error::other("missing parent"))?,
        )?;
        fs::write(path, bytes)
    }

    fn worker(&self, name: &str, pause: bool) -> Result<Process, Box<dyn Error>> {
        let out = self.0.join(name);
        fs::create_dir(&out)?;
        let mut command = Command::new(env::current_exe()?);
        command
            .args(["--exact", "fixture_child", "--nocapture"])
            .env("ICON_BUILD_FIXTURE", &self.0)
            .env("ICON_BUILD_PAUSE", if pause { "1" } else { "0" })
            .env("CARGO_MANIFEST_DIR", self.0.join("apps/fixture-app"))
            .env("CARGO_PKG_NAME", "fixture-app")
            .env("CARGO_TARGET_DIR", self.0.join(format!("cargo-{name}")))
            .env("CARGO_NET_OFFLINE", "true")
            .env("RUSTUP_TOOLCHAIN", "1.100.1")
            .env("OUT_DIR", out)
            .env_remove("RUSTFLAGS")
            .env_remove("CARGO_ENCODED_RUSTFLAGS");
        Process::spawn(&mut command)
    }

    fn lock(&self) -> io::Result<File> {
        OpenOptions::new()
            .read(true)
            .write(true)
            .open(self.0.join("target/liora/icons/locks/fixture-app.lock"))
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.0) {
            eprintln!("fixture cleanup failed at {}: {error}", self.0.display());
        }
    }
}

struct Process {
    child: Child,
    input: Option<ChildStdin>,
    events: Receiver<String>,
    deadline: Instant,
}

impl Process {
    fn spawn(command: &mut Command) -> Result<Self, Box<dyn Error>> {
        eprintln!("spawn {command:?}");
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let input = child.stdin.take();
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| io::Error::other("missing stdout"))?;
        let (sender, events) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                match line {
                    Ok(line) => {
                        eprintln!("child: {line}");
                        if let Some(event) = line.strip_prefix("ICON_BUILD:") {
                            if sender.send(event.to_owned()).is_err() {
                                break;
                            }
                        }
                    }
                    Err(error) => {
                        eprintln!("child stdout failed: {error}");
                        break;
                    }
                }
            }
        });
        Ok(Self {
            child,
            input,
            events,
            deadline: Instant::now() + LIMIT,
        })
    }

    fn event(&self) -> Result<String, Box<dyn Error>> {
        Ok(self
            .events
            .recv_timeout(self.deadline.saturating_duration_since(Instant::now()))?)
    }

    fn resume(&mut self) -> TestResult {
        writeln!(
            self.input
                .as_mut()
                .ok_or_else(|| io::Error::other("missing stdin"))?,
            "continue"
        )?;
        Ok(())
    }

    fn finish(&mut self) -> TestResult {
        let status = self.wait()?;
        if !status.success() {
            return Err(io::Error::other(format!("subprocess failed: {status}")).into());
        }
        Ok(())
    }

    fn wait(&mut self) -> Result<ExitStatus, Box<dyn Error>> {
        loop {
            if let Some(status) = self.child.try_wait()? {
                eprintln!("child exit: {status}");
                return Ok(status);
            }
            if Instant::now() >= self.deadline {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "subprocess deadline exceeded",
                )
                .into());
            }
            thread::yield_now();
        }
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        match self.child.try_wait() {
            Ok(Some(_)) => return,
            Ok(None) => {}
            Err(error) => eprintln!("child status failed: {error}"),
        }
        if let Err(error) = self.child.kill() {
            eprintln!("child kill failed: {error}");
        }
        if let Err(error) = self.child.wait() {
            eprintln!("child reap failed: {error}");
        }
    }
}

#[test]
fn fixture_child() -> TestResult {
    if env::var_os("ICON_BUILD_FIXTURE").is_none() {
        return Ok(());
    }
    let (sender, input) = mpsc::channel();
    thread::spawn(move || {
        for line in io::stdin().lock().lines() {
            if sender.send(line).is_err() {
                break;
            }
        }
    });
    let pause = env::var("ICON_BUILD_PAUSE")? == "1";
    icon_bundle_build::run(|stage| {
        if pause {
            let event = match stage {
                icon_bundle_build::Stage::Contended => "contended",
                icon_bundle_build::Stage::Optimized => "optimized",
            };
            println!("ICON_BUILD:{event}");
            io::stdout().flush()?;
            let line = input.recv_timeout(LIMIT).map_err(io::Error::other)??;
            assert_eq!(line, "continue");
        }
        Ok(())
    })?;
    println!("ICON_BUILD:done");
    Ok(())
}

fn check_loader(root: &Path, output: &str, expected: &[u8]) -> TestResult {
    let out = root.join(output);
    let mut expected_bundle = b"<svg id='arrow'/>".to_vec();
    expected_bundle.extend_from_slice(expected);
    assert_eq!(
        fs::read(out.join("embedded_icon_bundle.bin"))?,
        expected_bundle
    );
    check_generated_loader(
        &out,
        &format!(
            "assert_eq!(INDEX.len(), 2);\n\
         assert_eq!(INDEX[0], (\"lucide/arrow-left.svg\", 0, 17));\n\
         assert_eq!(INDEX[1], (\"lucide/search.svg\", 17, {}));\n\
         assert_eq!(load(\"lucide/search.svg\"), Some({expected:?}.as_slice()));\n\
         assert_eq!(load(\"lucide/arrow-left.svg\"), Some(b\"<svg id='arrow'/>\".as_slice()));\n\
         assert_eq!(load(\"\"), None);\n\
         assert_eq!(load(\"lucide/missing.svg\"), None);\n",
            expected.len()
        ),
    )
}

fn check_generated_loader(out: &Path, assertions: &str) -> TestResult {
    let source = out.join("loader.rs");
    fs::write(
        &source,
        format!(
            "include!({:?});\n#[test]\nfn generated_loader() {{\n{assertions}\n}}\n",
            out.join("embedded_icon_bundle.rs")
        ),
    )?;
    let binary = out.join("loader");
    Process::spawn(
        Command::new("rustc")
            .env("RUSTUP_TOOLCHAIN", "1.100.1")
            .args(["--edition=2024", "--test"])
            .arg(source)
            .arg("-o")
            .arg(&binary),
    )?
    .finish()?;
    Process::spawn(Command::new(binary).arg("--nocapture"))?.finish()
}

#[test]
fn serializes_real_optimizer_through_embedding_across_distinct_cargo_targets() -> TestResult {
    let fixture = Fixture::new()?;
    // A sentinel proves later opens neither truncate nor unlink the persistent lock
    fixture.write("target/liora/icons/locks/fixture-app.lock", b"persistent")?;
    let mut first = fixture.worker("out-first", true)?;
    assert_eq!(first.event()?, "optimized");
    let lock = fixture.lock()?;
    fixture.write("lucide/assets/svgs/search.svg", SECOND)?;
    let mut second = fixture.worker("out-second", true)?;
    let event = second.event()?;
    if event == "contended" {
        assert!(matches!(lock.try_lock(), Err(TryLockError::WouldBlock)));
    }
    first.resume()?;
    assert_eq!(first.event()?, "done");
    first.finish()?;
    if event == "contended" {
        second.resume()?;
        assert_eq!(second.event()?, "optimized");
    }
    second.resume()?;
    assert_eq!(second.event()?, "done");
    second.finish()?;

    check_loader(&fixture.0, "out-first", FIRST)?;
    check_loader(&fixture.0, "out-second", SECOND)?;
    assert_eq!(
        event, "contended",
        "second build must attempt the actual held lock"
    );
    assert_eq!(
        fs::read(fixture.0.join("target/liora/icons/locks/fixture-app.lock"))?,
        b"persistent"
    );
    lock.try_lock()?;
    lock.unlock()?;
    assert_eq!(
        fs::read(
            fixture
                .0
                .join("target/liora/icons/apps/fixture-app/assets/liora-icons/lucide/search.svg")
        )?,
        SECOND
    );
    Ok(())
}

#[test]
fn empty_scan_emits_a_loadable_empty_bundle() -> TestResult {
    let fixture = Fixture::new()?;
    fixture.write("apps/fixture-app/src/lib.rs", "")?;
    fixture.write("apps/fixture-app/content/snippets/icons.rs", "")?;
    fixture.worker("out-empty", false)?.finish()?;
    assert!(fs::read(fixture.0.join("out-empty/embedded_icon_bundle.bin"))?.is_empty());
    check_generated_loader(
        &fixture.0.join("out-empty"),
        "assert!(INDEX.is_empty());\nassert_eq!(load(\"\"), None);\n\
         assert_eq!(load(\"lucide/search.svg\"), None);",
    )
}

#[test]
fn optimizer_error_releases_lock_for_a_subsequent_build() -> TestResult {
    let fixture = Fixture::new()?;
    let manifest = fs::read(fixture.0.join("apps/fixture-app/Cargo.toml"))?;
    fixture.write("apps/fixture-app/Cargo.toml", "not valid toml [")?;
    assert_eq!(
        fixture.worker("out-invalid", false)?.wait()?.code(),
        Some(101)
    );
    let lock = fixture.lock()?;
    lock.try_lock()?;
    lock.unlock()?;
    fixture.write("apps/fixture-app/Cargo.toml", manifest)?;
    fixture.worker("out-retry", false)?.finish()?;
    check_loader(&fixture.0, "out-retry", FIRST)
}

#[test]
fn embedding_error_releases_lock_for_a_subsequent_build() -> TestResult {
    let fixture = Fixture::new()?;
    let mut worker = fixture.worker("out-invalid", true)?;
    assert_eq!(worker.event()?, "optimized");
    fs::create_dir(fixture.0.join("out-invalid/embedded_icon_bundle.rs"))?;
    worker.resume()?;
    assert_eq!(worker.wait()?.code(), Some(101));
    let lock = fixture.lock()?;
    lock.try_lock()?;
    lock.unlock()?;
    fixture.worker("out-retry", false)?.finish()?;
    check_loader(&fixture.0, "out-retry", FIRST)
}

#[test]
fn lock_open_error_fails_before_optimizer_deletes_existing_assets() -> TestResult {
    let fixture = Fixture::new()?;
    fixture.write("target/liora/icons/locks/fixture-app.lock/keep", b"blocked")?;
    fixture.write(
        "target/liora/icons/apps/fixture-app/assets/liora-icons/keep",
        b"untouched",
    )?;
    let mut worker = fixture.worker("out-error", false)?;
    assert_eq!(worker.wait()?.code(), Some(101));
    assert_eq!(
        fs::read(
            fixture
                .0
                .join("target/liora/icons/apps/fixture-app/assets/liora-icons/keep")
        )?,
        b"untouched"
    );
    assert!(
        !fixture
            .0
            .join("out-error/embedded_icon_bundle.bin")
            .exists()
    );
    Ok(())
}
