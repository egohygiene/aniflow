//! Bounded tool capture; provider children inherit the outer runtime's process group.
use std::ffi::OsString;
use std::fs::{File, OpenOptions};
use std::io::Read;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};

use super::types::{
    AudioInspectionConfiguration, AudioInspectionDiagnostic, AudioInspectionDiagnosticCode as Code,
    AudioToolPin,
};
use crate::CancellationToken;

pub(crate) enum GroupPolicy {
    Own,
    Inherit,
}
pub(crate) struct ToolCapture {
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}
/// Only the selected OTS profile uses a normal exit-one observation. All
/// legacy callers retain strict success; signals and owner failures never pass.
#[derive(Clone, Copy)]
pub(crate) enum NormalExitPolicy { SuccessOnly, SuccessOrOne }
pub(crate) struct NormalToolCapture {
    pub capture: ToolCapture,
    pub exit_code: i32,
}
pub(crate) type ToolResult<T> = std::result::Result<T, AudioInspectionDiagnostic>;

#[derive(Debug)]
pub(crate) enum GuardedToolFailure {
    Tool(AudioInspectionDiagnostic),
    Guard(crate::Error),
}
pub(crate) type GuardedToolResult<T> = std::result::Result<T, GuardedToolFailure>;
impl From<AudioInspectionDiagnostic> for GuardedToolFailure {
    fn from(value: AudioInspectionDiagnostic) -> Self { Self::Tool(value) }
}
impl GuardedToolFailure {
    /// Preserve each legacy owner's tool mapping while retaining the original
    /// operation-guard category/message. This enum is never serialized.
    pub(crate) fn map_tool(
        self, mapper: impl FnOnce(AudioInspectionDiagnostic) -> crate::Error,
    ) -> crate::Error {
        match self { Self::Tool(diagnostic) => mapper(diagnostic), Self::Guard(error) => error }
    }
}

pub(crate) fn failure(code: Code, tool: &str, message: &str) -> AudioInspectionDiagnostic {
    AudioInspectionDiagnostic {
        code,
        tool: tool.to_owned(),
        message: message.to_owned(),
    }
}

pub(crate) fn hash_regular(path: &Path, maximum: u64) -> std::io::Result<(String, u64)> {
    hash_regular_controlled(path, maximum, &|| false)
}

/// The callback is checked between bounded reads; it cannot preempt blocked
/// kernel I/O. Existing callers retain the original uncontrolled behavior.
pub(crate) fn hash_regular_controlled(
    path: &Path,
    maximum: u64,
    stop: &dyn Fn() -> bool,
) -> std::io::Result<(String, u64)> {
    if stop() {
        return Err(std::io::Error::new(std::io::ErrorKind::Interrupted, "controlled input observation stopped"));
    }
    let file = open_regular(path)?;
    let metadata = file.metadata()?;
    if !metadata.file_type().is_file() || metadata.len() > maximum {
        return Err(std::io::Error::other(
            "expected a bounded nonsymlink regular file",
        ));
    }
    let mut input = file.take(maximum + 1);
    let mut digest = Sha256::new();
    let mut count = 0;
    let mut buffer = [0_u8; 65536];
    loop {
        if stop() {
            return Err(std::io::Error::new(std::io::ErrorKind::Interrupted, "controlled input observation stopped"));
        }
        let size = input.read(&mut buffer)?;
        if stop() {
            return Err(std::io::Error::new(std::io::ErrorKind::Interrupted, "controlled input observation stopped"));
        }
        if size == 0 {
            break;
        }
        count += size as u64;
        if count > maximum {
            return Err(std::io::Error::other("file exceeds its bound"));
        }
        digest.update(&buffer[..size]);
    }
    if count != metadata.len() {
        return Err(std::io::Error::other("file changed while hashing"));
    }
    Ok((format!("{:x}", digest.finalize()), count))
}

/// Open a regular input without following a replaced leaf symlink or blocking on a FIFO.
pub(crate) fn open_regular(path: &Path) -> std::io::Result<File> {
    let before = std::fs::symlink_metadata(path)?;
    if !before.file_type().is_file() {
        return Err(std::io::Error::other("expected a nonsymlink regular file"));
    }
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.custom_flags(nix::libc::O_NOFOLLOW | nix::libc::O_NONBLOCK);
    }
    let file = options.open(path)?;
    let opened = file.metadata()?;
    if !opened.is_file() {
        return Err(std::io::Error::other("opened input is not a regular file"));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt as _;
        if before.dev() != opened.dev() || before.ino() != opened.ino() {
            return Err(std::io::Error::other(
                "input identity changed while opening",
            ));
        }
    }
    Ok(file)
}

pub(crate) fn verify_pin(pin: &AudioToolPin, id: &str) -> ToolResult<()> {
    verify_pin_with_control(pin, id, None)
}

fn verify_pin_with_control(
    pin: &AudioToolPin,
    id: &str,
    stop: Option<&dyn Fn() -> bool>,
) -> ToolResult<()> {
    let observed = match stop {
        Some(control) => hash_regular_controlled(&pin.executable, 512 * 1024 * 1024, control),
        None => hash_regular(&pin.executable, 512 * 1024 * 1024),
    };
    let (digest, _) = observed.map_err(|error| {
        let code = if stop.is_some() && error.kind() == std::io::ErrorKind::Interrupted {
            Code::Cancelled
        } else if error.kind() == std::io::ErrorKind::NotFound {
            Code::MissingTool
        } else {
            Code::InvalidTool
        };
        failure(
            code,
            id,
            "configured executable is missing, unreadable, not a regular file, or exceeds 512 MiB",
        )
    })?;
    if digest != pin.sha256 {
        return Err(failure(
            Code::ToolDigestMismatch,
            id,
            "configured executable SHA-256 changed",
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if std::fs::metadata(&pin.executable)
            .map_err(|_| {
                failure(
                    Code::InvalidTool,
                    id,
                    "cannot inspect executable permissions",
                )
            })?
            .permissions()
            .mode()
            & 0o111
            == 0
        {
            return Err(failure(
                Code::InvalidTool,
                id,
                "configured tool is not executable",
            ));
        }
    }
    Ok(())
}

fn capture(
    mut input: impl Read + Send + 'static,
    maximum: u64,
) -> Receiver<std::io::Result<Vec<u8>>> {
    let (sender, receiver) = mpsc::sync_channel(1);
    thread::spawn(move || {
        let mut output = Vec::new();
        let result = input
            .by_ref()
            .take(maximum + 1)
            .read_to_end(&mut output)
            .map(|_| output);
        let _ = sender.send(result);
    });
    receiver
}

#[cfg(unix)]
fn stop(child: &mut Child, policy: &GroupPolicy) {
    if matches!(policy, GroupPolicy::Own) {
        use nix::sys::signal::{Signal, killpg};
        use nix::unistd::Pid;
        let _ = killpg(Pid::from_raw(child.id() as i32), Signal::SIGKILL);
    }
    let _ = child.kill();
    let _ = child.wait();
}

#[cfg(not(unix))]
fn stop(child: &mut Child, _policy: &GroupPolicy) {
    let _ = child.kill();
    let _ = child.wait();
}

pub(crate) fn run_tool(
    pin: &AudioToolPin,
    id: &str,
    arguments: &[OsString],
    config: &AudioInspectionConfiguration,
    cancellation: &CancellationToken,
    policy: GroupPolicy,
    directory: Option<&Path>,
) -> ToolResult<ToolCapture> {
    run_tool_configured(
        pin,
        id,
        arguments,
        cancellation,
        policy,
        directory,
        false,
        config.tool_timeout_milliseconds,
        config.maximum_tool_output_bytes,
        None,
        None,
        None,
        false,
    )
}

/// Piped, clean-environment observation without scratch or output files.
/// The trusted executable is not an OS sandbox; stop/wait inherits this owner.
pub(crate) fn run_tool_read_only(
    pin: &AudioToolPin,
    id: &str,
    arguments: &[OsString],
    cancellation: &CancellationToken,
    timeout_milliseconds: u64,
    maximum_output_bytes_per_stream: u64,
    overall_stop: &dyn Fn() -> bool,
) -> ToolResult<ToolCapture> {
    if !(1..=21_600_000).contains(&timeout_milliseconds)
        || !(1024..=67_108_864).contains(&maximum_output_bytes_per_stream)
    {
        return Err(failure(Code::InvalidTool, id, "read-only observation requires finite deadline and capture limits"));
    }
    run_tool_configured(
        pin, id, arguments, cancellation, GroupPolicy::Own, None, true,
        timeout_milliseconds, maximum_output_bytes_per_stream, Some(overall_stop), None, None, false,
    )
}

/// Execute a copied local tool without inheriting user runtime/plugin settings.
/// This reduces ambient discovery; the selected executable remains trusted code.
pub(crate) fn run_tool_isolated(
    pin: &AudioToolPin,
    id: &str,
    arguments: &[OsString],
    config: &AudioInspectionConfiguration,
    cancellation: &CancellationToken,
    policy: GroupPolicy,
    directory: Option<&Path>,
) -> ToolResult<ToolCapture> {
    if directory.is_none() {
        return Err(failure(
            Code::InvalidTool,
            id,
            "isolated execution requires a private directory",
        ));
    }
    run_tool_configured(
        pin,
        id,
        arguments,
        cancellation,
        policy,
        directory,
        true,
        config.tool_timeout_milliseconds,
        config.maximum_tool_output_bytes,
        None,
        None,
        None,
        false,
    )
}

/// Reuse isolated capture with explicit bounded native-operation limits.
/// The decoder configuration keeps its original limits; this invocation's
/// deadline and capture bound change only after their explicit limits validate.
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_tool_isolated_with_limits(
    pin: &AudioToolPin,
    id: &str,
    arguments: &[OsString],
    config: &AudioInspectionConfiguration,
    cancellation: &CancellationToken,
    policy: GroupPolicy,
    directory: Option<&Path>,
    timeout_milliseconds: u64,
    maximum_tool_output_bytes: u64,
) -> ToolResult<ToolCapture> {
    config.validate().map_err(|_| {
        failure(
            Code::InvalidTool,
            id,
            "isolated execution requires a valid capture configuration",
        )
    })?;
    if directory.is_none()
        || !(1..=21_600_000).contains(&timeout_milliseconds)
        || !(1024..=67_108_864).contains(&maximum_tool_output_bytes)
    {
        return Err(failure(
            Code::InvalidTool,
            id,
            "native execution requires a private directory, a 1 ms to six hour deadline and 1 KiB to 64 MiB capture bounds",
        ));
    }
    run_tool_configured(
        pin,
        id,
        arguments,
        cancellation,
        policy,
        directory,
        true,
        timeout_milliseconds,
        maximum_tool_output_bytes,
        None,
        None,
        None,
        false,
    )
}


/// Existing isolated execution with an explicit fallible operation guard.
/// Guard refusal requests the same stop/wait scope as cancellation; no broader
/// descendant or filesystem containment is implied.
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_tool_isolated_guarded(
    pin: &AudioToolPin,
    id: &str,
    arguments: &[OsString],
    config: &AudioInspectionConfiguration,
    cancellation: &CancellationToken,
    policy: GroupPolicy,
    directory: Option<&Path>,
    guard: &dyn Fn() -> crate::Result<()>,
) -> GuardedToolResult<ToolCapture> {
    if directory.is_none() {
        return Err(failure(Code::InvalidTool, id, "isolated execution requires a private directory").into());
    }
    run_tool_with_guard(
        pin, id, arguments, cancellation, policy, directory,
        config.tool_timeout_milliseconds, config.maximum_tool_output_bytes, guard,
    )
}

/// Bounded native execution with an explicit operation guard. Legacy entry
/// points retain their existing ToolResult and serialized diagnostics.
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_tool_isolated_with_limits_guarded(
    pin: &AudioToolPin,
    id: &str,
    arguments: &[OsString],
    config: &AudioInspectionConfiguration,
    cancellation: &CancellationToken,
    policy: GroupPolicy,
    directory: Option<&Path>,
    timeout_milliseconds: u64,
    maximum_tool_output_bytes: u64,
    guard: &dyn Fn() -> crate::Result<()>,
) -> GuardedToolResult<ToolCapture> {
    config.validate().map_err(|_| {
        failure(Code::InvalidTool, id, "isolated execution requires a valid capture configuration")
    })?;
    if directory.is_none()
        || !(1..=21_600_000).contains(&timeout_milliseconds)
        || !(1024..=67_108_864).contains(&maximum_tool_output_bytes)
    {
        return Err(failure(
            Code::InvalidTool, id,
            "native execution requires a private directory, a 1 ms to six hour deadline and 1 KiB to 64 MiB capture bounds",
        ).into());
    }
    run_tool_with_guard(
        pin, id, arguments, cancellation, policy, directory,
        timeout_milliseconds, maximum_tool_output_bytes, guard,
    )
}

/// Additive finite normal-exit observation for a typed native adapter. The
/// same isolated process owner retains pin, timeout, capture, guard and stop
/// behavior; a selected exit one is not successful proof verification.
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_tool_isolated_observing_normal_exit(
    pin: &AudioToolPin,
    id: &str,
    arguments: &[OsString],
    config: &AudioInspectionConfiguration,
    cancellation: &CancellationToken,
    directory: &Path,
    timeout_milliseconds: u64,
    maximum_tool_output_bytes: u64,
    policy: NormalExitPolicy,
    guard: &dyn Fn() -> crate::Result<()>,
) -> GuardedToolResult<NormalToolCapture> {
    config.validate().map_err(|_| failure(Code::InvalidTool, id, "invalid isolated capture configuration"))?;
    if !(1..=21_600_000).contains(&timeout_milliseconds)
        || !(1024..=67_108_864).contains(&maximum_tool_output_bytes)
    {
        return Err(failure(Code::InvalidTool, id, "normal-exit observation requires finite deadline/capture bounds").into());
    }
    let refused = std::cell::RefCell::new(None);
    let adapter = || guard().map_err(|error| {
        *refused.borrow_mut() = Some(error);
        failure(Code::ToolFailed, id, "operation guard refused; partial work remains unaccepted")
    });
    let exit = std::cell::Cell::new(None);
    let result = run_tool_configured(
        pin, id, arguments, cancellation, GroupPolicy::Inherit, Some(directory), true,
        timeout_milliseconds, maximum_tool_output_bytes, None, Some(&adapter), Some((policy, &exit)), false,
    );
    if let Some(error) = refused.borrow_mut().take() { return Err(GuardedToolFailure::Guard(error)); }
    let capture = result.map_err(GuardedToolFailure::Tool)?;
    let exit_code = exit.get().ok_or_else(|| failure(Code::ToolFailed, id, "normal process exit was not observed"))?;
    Ok(NormalToolCapture { capture, exit_code })
}

/// Fixed OpenSSL verification profile over the strict existing isolated owner.
/// No custom environment map or module path is accepted. The typed caller
/// reserves and guards a fresh empty .openssl-modules child before entry.
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_openssl_isolated_guarded(
    pin: &AudioToolPin,
    id: &str,
    arguments: &[OsString],
    config: &AudioInspectionConfiguration,
    cancellation: &CancellationToken,
    policy: GroupPolicy,
    directory: &Path,
    timeout_milliseconds: u64,
    maximum_tool_output_bytes: u64,
    guard: &dyn Fn() -> crate::Result<()>,
    stop: &dyn Fn() -> bool,
) -> GuardedToolResult<ToolCapture> {
    config.validate().map_err(|_| failure(Code::InvalidTool, id, "invalid isolated OpenSSL capture configuration"))?;
    if !(1..=21_600_000).contains(&timeout_milliseconds)
        || !(1024..=67_108_864).contains(&maximum_tool_output_bytes)
    { return Err(failure(Code::InvalidTool, id, "OpenSSL verification requires finite deadline/capture bounds").into()); }
    let modules = directory.join(".openssl-modules");
    let refused = std::cell::RefCell::new(None);
    let adapter = || {
        if modules.canonicalize().ok().as_deref() != Some(modules.as_path())
            || !std::fs::symlink_metadata(&modules).is_ok_and(|m| m.is_dir() && !m.file_type().is_symlink())
            || !std::fs::read_dir(&modules).is_ok_and(|mut entries| entries.next().is_none())
        { return Err(failure(Code::InvalidTool, id, "OpenSSL module directory must remain empty, canonical and nonsymlink")); }
        guard().map_err(|error| {
            *refused.borrow_mut() = Some(error);
            failure(Code::ToolFailed, id, "OpenSSL operation guard refused; partial work remains unaccepted")
        })
    };
    let result = run_tool_configured(
        pin, id, arguments, cancellation, policy, Some(directory), true,
        timeout_milliseconds, maximum_tool_output_bytes, Some(stop), Some(&adapter), None, true,
    );
    if let Some(error) = refused.borrow_mut().take() { return Err(GuardedToolFailure::Guard(error)); }
    result.map_err(GuardedToolFailure::Tool)
}

#[allow(clippy::too_many_arguments)]
fn run_tool_with_guard(
    pin: &AudioToolPin,
    id: &str,
    arguments: &[OsString],
    cancellation: &CancellationToken,
    policy: GroupPolicy,
    directory: Option<&Path>,
    timeout_milliseconds: u64,
    maximum_tool_output_bytes: u64,
    guard: &dyn Fn() -> crate::Result<()>,
) -> GuardedToolResult<ToolCapture> {
    // A local adapter keeps the original typed failure without changing any
    // legacy diagnostic vocabulary or giving the process owner storage policy.
    let guard_failure = std::cell::RefCell::new(None);
    let adapter = || {
        guard().map_err(|error| {
            *guard_failure.borrow_mut() = Some(error);
            failure(Code::ToolFailed, id, "operation guard refused; partial work remains unaccepted")
        })
    };
    let result = run_tool_configured(
        pin, id, arguments, cancellation, policy, directory, true,
        timeout_milliseconds, maximum_tool_output_bytes, None, Some(&adapter), None, false,
    );
    let refused = guard_failure.borrow_mut().take();
    match refused {
        Some(error) => Err(GuardedToolFailure::Guard(error)),
        None => result.map_err(GuardedToolFailure::Tool),
    }
}

#[allow(clippy::too_many_arguments)]
fn run_tool_configured(
    pin: &AudioToolPin,
    id: &str,
    arguments: &[OsString],
    cancellation: &CancellationToken,
    policy: GroupPolicy,
    directory: Option<&Path>,
    clean_environment: bool,
    timeout_milliseconds: u64,
    maximum_tool_output_bytes: u64,
    overall_stop: Option<&dyn Fn() -> bool>,
    guard: Option<&dyn Fn() -> ToolResult<()>>,
    normal_exit: Option<(NormalExitPolicy, &std::cell::Cell<Option<i32>>)>,
    fixed_openssl: bool,
) -> ToolResult<ToolCapture> {
    if !cfg!(unix) {
        return Err(failure(
            Code::UnsupportedPlatform,
            id,
            "this adapter requires Unix process-group cancellation",
        ));
    }
    if cancellation.is_cancelled() || overall_stop.is_some_and(|control| control()) {
        return Err(failure(
            Code::Cancelled,
            id,
            "inspection was cancelled before tool launch",
        ));
    }
    if let Some(guard) = guard { guard()?; }
    verify_pin_with_control(pin, id, overall_stop)?;
    if let Some(guard) = guard { guard()?; }
    let mut command = Command::new(&pin.executable);
    if clean_environment {
        command.env_clear().env("PATH", "/usr/bin:/bin");
        if let Some(directory) = directory {
            command.env("TMPDIR", directory);
            if fixed_openssl {
                command.env("OPENSSL_CONF", "/dev/null")
                    .env("OPENSSL_MODULES", directory.join(".openssl-modules"));
            }
            if normal_exit.is_some() {
                command.env("HOME", directory).env("XDG_CACHE_HOME", directory)
                    .env("XDG_CONFIG_HOME", directory).env("XDG_DATA_HOME", directory);
            }
        }
    }
    command
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env_remove("FFREPORT")
        .env_remove("AV_LOG_FORCE_COLOR")
        .env_remove("AV_LOG_FORCE_NOCOLOR");
    if let Some(directory) = directory {
        command.current_dir(directory);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        if matches!(policy, GroupPolicy::Own) {
            command.process_group(0);
        }
    }
    let mut child = command.spawn().map_err(|error| {
        failure(
            Code::InvalidTool,
            id,
            &format!(
                "configured tool could not be launched ({:?}, OS code {:?})",
                error.kind(),
                error.raw_os_error()
            ),
        )
    })?;
    let stdout = capture(
        child.stdout.take().expect("piped stdout"),
        maximum_tool_output_bytes,
    );
    let stderr = capture(
        child.stderr.take().expect("piped stderr"),
        maximum_tool_output_bytes,
    );
    let deadline = Instant::now() + Duration::from_millis(timeout_milliseconds);
    let mut captured_stdout = None;
    let mut captured_stderr = None;
    let mut status = None;
    loop {
        let reason = if cancellation.is_cancelled() || overall_stop.is_some_and(|control| control()) {
            Some((Code::Cancelled, "inspection cancelled"))
        } else if Instant::now() >= deadline {
            Some((Code::ToolTimeout, "tool exceeded the configured deadline"))
        } else {
            None
        };
        if let Some((code, message)) = reason {
            stop(&mut child, &policy);
            return Err(failure(code, id, message));
        }
        if let Some(guard) = guard {
            if let Err(error) = guard() {
                stop(&mut child, &policy);
                return Err(error);
            }
        }
        for (receiver, captured) in [
            (&stdout, &mut captured_stdout),
            (&stderr, &mut captured_stderr),
        ] {
            if captured.is_none() {
                match receiver.try_recv() {
                    Ok(Ok(bytes)) if bytes.len() as u64 <= maximum_tool_output_bytes => {
                        *captured = Some(bytes)
                    }
                    Ok(Ok(_)) => {
                        stop(&mut child, &policy);
                        return Err(failure(
                            Code::ToolOutputLimit,
                            id,
                            "tool exceeded a configured output capture bound",
                        ));
                    }
                    Ok(Err(_)) | Err(mpsc::TryRecvError::Disconnected) => {
                        stop(&mut child, &policy);
                        return Err(failure(Code::ToolFailed, id, "tool output capture failed"));
                    }
                    Err(mpsc::TryRecvError::Empty) => (),
                }
            }
        }
        if status.is_none() {
            match child.try_wait() {
                Ok(value) => status = value,
                Err(_) => {
                    stop(&mut child, &policy);
                    return Err(failure(
                        Code::ToolFailed,
                        id,
                        "tool status observation failed",
                    ));
                }
            }
        }
        if let Some(exit) = status {
            let selected_normal_exit = exit.success()
                || normal_exit.is_some_and(|(policy, _)| {
                    matches!(policy, NormalExitPolicy::SuccessOrOne) && exit.code() == Some(1)
                });
            if !selected_normal_exit {
                stop(&mut child, &policy);
                return Err(failure(Code::ToolFailed, id, "tool exited unsuccessfully"));
            }
            if let (Some(stdout), Some(stderr)) = (&captured_stdout, &captured_stderr) {
                if matches!(policy, GroupPolicy::Own) {
                    stop(&mut child, &policy);
                }
                verify_pin_with_control(pin, id, overall_stop)?;
                if let Some(guard) = guard { guard()?; }
                if let Some((_, observed)) = normal_exit { observed.set(exit.code()); }
                return Ok(ToolCapture {
                    stdout: stdout.clone(),
                    stderr: stderr.clone(),
                });
            }
        }
        thread::sleep(Duration::from_millis(5));
    }
}

#[cfg(all(test, unix))]
mod guarded_tests;
