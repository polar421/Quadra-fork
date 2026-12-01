use super::manifest::{Event, ExtensionManifest, Permission};
use super::protocol::{self, ApiContext, ApiError, Incoming, MAX_LINE_BYTES, RequestOutcome};
use super::store::{self, ExtensionsPaths, Grant};
use crate::main_loop::spawn_local;
use crate::state::AppState;
use crate::utils::create_parent_directory;
use anyhow::Context;
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::fs::OpenOptions;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};

const WRITE_QUEUE: usize = 256;
const READ_QUEUE: usize = 512;
const MAX_DROPPED_EVENTS: u32 = 20;
const MAX_PROTOCOL_VIOLATIONS: u32 = 5;

pub struct Process {
    pub writer: async_channel::Sender<String>,
    pub child: Arc<Mutex<Child>>,
    pub incoming: async_channel::Receiver<Option<String>>,
}

struct Handle {
    writer: async_channel::Sender<String>,
    child: Arc<Mutex<Child>>,
    subscriptions: Vec<Event>,
    permissions: Vec<Permission>,
    drops: Cell<u32>,
}

thread_local! {
    static HOSTS: RefCell<BTreeMap<String, Handle>> = const { RefCell::new(BTreeMap::new()) };
}

pub fn start(
    state: &AppState,
    paths: &ExtensionsPaths,
    manifest: &ExtensionManifest,
    grant: &Grant,
    settings: BTreeMap<String, String>,
) -> Result<(), String> {
    if is_running(&manifest.id) {
        return Ok(());
    }
    let log = paths.log_of(&manifest.id);
    let process = spawn_process(&manifest.entry, &paths.directory_of(&manifest.id), &log)
        .map_err(|error| format!("{error:#}"))?;

    let hello = protocol::hello_message(
        &manifest.id,
        env!("CARGO_PKG_VERSION"),
        &grant.granted,
        &settings,
    );
    let _ = process.writer.try_send(hello.to_string());

    HOSTS.with(|hosts| {
        hosts.borrow_mut().insert(
            manifest.id.clone(),
            Handle {
                writer: process.writer.clone(),
                child: process.child.clone(),
                subscriptions: manifest.subscriptions.clone(),
                permissions: grant.granted.clone(),
                drops: Cell::new(0),
            },
        );
    });

    let declared = manifest
        .settings
        .iter()
        .map(|setting| setting.key.clone())
        .collect::<Vec<_>>();
    run_controller(
        state.clone(),
        paths.clone(),
        manifest.id.clone(),
        declared,
        settings,
        grant.granted.clone(),
        process,
    );
    Ok(())
}

pub fn spawn_process(entry: &[String], directory: &Path, log: &Path) -> anyhow::Result<Process> {
    create_parent_directory(log)?;
    let stderr = OpenOptions::new().create(true).append(true).open(log)?;
    let mut command = Command::new(&entry[0]);
    command
        .args(&entry[1..])
        .current_dir(directory)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(stderr);
    let mut child = command
        .spawn()
        .with_context(|| format!("Couldn't start {:?}", entry[0]))?;
    let mut stdin = child.stdin.take().context("The extension has no input")?;
    let stdout = child.stdout.take().context("The extension has no output")?;

    let (writer, writer_receiver) = async_channel::bounded::<String>(WRITE_QUEUE);
    std::thread::spawn(move || {
        while let Ok(line) = writer_receiver.recv_blocking() {
            if writeln!(stdin, "{line}").is_err() {
                break;
            }
            let _ = stdin.flush();
        }
    });

    let (incoming_sender, incoming) = async_channel::bounded::<Option<String>>(READ_QUEUE);
    std::thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        loop {
            line.clear();
            match reader.read_line(&mut line) {
                Ok(0) => break,
                Ok(_) => {
                    let trimmed = line.trim_end();
                    let too_long = trimmed.len() > MAX_LINE_BYTES;
                    let payload = Some(match too_long {
                        true => "\u{1}too-long".to_owned(),
                        false => trimmed.to_owned(),
                    });
                    if incoming_sender.send_blocking(payload).is_err() || too_long {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
        let _ = incoming_sender.send_blocking(None);
    });

    Ok(Process {
        writer,
        child: Arc::new(Mutex::new(child)),
        incoming,
    })
}

pub fn stop(id: &str) {
    let handle = HOSTS.with(|hosts| hosts.borrow_mut().remove(id));
    if let Some(handle) = handle {
        let _ = handle
            .writer
            .try_send(protocol::shutdown_message().to_string());
        if let Ok(mut child) = handle.child.lock() {
            let _ = child.kill();
        }
    }
}

pub fn stop_all() {
    let hosts = HOSTS.with(|hosts| std::mem::take(&mut *hosts.borrow_mut()));
    for (_, handle) in hosts {
        let _ = handle
            .writer
            .try_send(protocol::shutdown_message().to_string());
        if let Ok(mut child) = handle.child.lock() {
            let _ = child.kill();
        }
    }
}

pub fn is_running(id: &str) -> bool {
    HOSTS.with(|hosts| hosts.borrow().contains_key(id))
}

pub fn running_count() -> usize {
    HOSTS.with(|hosts| hosts.borrow().len())
}

pub fn fire(state: &AppState, event: Event, payload: Value) {
    let mut unresponsive = Vec::new();
    HOSTS.with(|hosts| {
        for (id, handle) in hosts.borrow_mut().iter_mut() {
            if !handle.subscriptions.contains(&event) {
                continue;
            }
            if !handle.permissions.contains(&event.permission()) {
                continue;
            }
            let message = protocol::event_message(event, payload.clone()).to_string();
            if handle.writer.try_send(message).is_err() {
                let drops = handle.drops.get() + 1;
                handle.drops.set(drops);
                if drops >= MAX_DROPPED_EVENTS {
                    unresponsive.push(id.clone());
                }
            }
        }
    });
    for id in unresponsive {
        stop(&id);
        super::host_exited(
            state,
            &id,
            "stopped reading its events and was stopped".to_owned(),
        );
    }
}

fn run_controller(
    state: AppState,
    paths: ExtensionsPaths,
    id: String,
    declared: Vec<String>,
    mut settings: BTreeMap<String, String>,
    permissions: Vec<Permission>,
    process: Process,
) {
    spawn_local(async move {
        let mut violations = 0u32;
        let mut reason = String::new();
        while let Ok(line) = process.incoming.recv().await {
            let Some(line) = line else {
                break;
            };
            if line == "\u{1}too-long" {
                reason = "sent a message that was too long".to_owned();
                break;
            }
            violations += handle_line(
                &state,
                &paths,
                &id,
                &declared,
                &mut settings,
                &permissions,
                &process.writer,
                &line,
            );
            if violations > MAX_PROTOCOL_VIOLATIONS {
                reason = "sent messages Quadra couldn't understand".to_owned();
                break;
            }
        }

        let was_running = HOSTS.with(|hosts| hosts.borrow_mut().remove(&id).is_some());
        if was_running {
            let reason = match reason.is_empty() {
                true => "exited unexpectedly".to_owned(),
                false => reason,
            };
            super::host_exited(&state, &id, reason);
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn handle_line(
    state: &AppState,
    paths: &ExtensionsPaths,
    id: &str,
    declared: &[String],
    settings: &mut BTreeMap<String, String>,
    permissions: &[Permission],
    writer: &async_channel::Sender<String>,
    line: &str,
) -> u32 {
    match Incoming::parse(line) {
        Ok(Incoming::Request {
            id: request_id,
            method,
            params,
        }) => {
            let facts = super::facts(state);
            let context = ApiContext {
                permissions,
                declared_settings: declared,
                settings,
                facts: &facts,
            };
            let response = match protocol::dispatch(&context, &method, &params) {
                Ok(outcome) => {
                    let value = apply_outcome(state, paths, id, settings, outcome);
                    protocol::response_message(request_id, value)
                }
                Err(error) => protocol::response_message(request_id, Err(error)),
            };
            let _ = writer.try_send(response.to_string());
            0
        }
        Ok(Incoming::Log { level, message }) => {
            if permissions.contains(&Permission::LogsWrite) {
                append_log(
                    &paths.log_of(id),
                    level.as_deref().unwrap_or("info"),
                    &message,
                );
                0
            } else {
                1
            }
        }
        Ok(Incoming::Notify { title, body }) => {
            if permissions.contains(&Permission::NotificationsCreate) {
                super::push_notification(state, id, title, body);
                0
            } else {
                1
            }
        }
        Ok(Incoming::Ui { rows }) => {
            if permissions.contains(&Permission::UiContribute) {
                super::set_ui_rows(state, id, rows);
                0
            } else {
                1
            }
        }
        Ok(Incoming::Ready) => 0,
        Err(error) => {
            append_log(
                &paths.log_of(id),
                "error",
                &format!("Quadra couldn't read a message: {error}"),
            );
            1
        }
    }
}

fn apply_outcome(
    state: &AppState,
    paths: &ExtensionsPaths,
    id: &str,
    settings: &mut BTreeMap<String, String>,
    outcome: RequestOutcome,
) -> Result<Value, ApiError> {
    match outcome {
        RequestOutcome::Value(value) => Ok(value),
        RequestOutcome::SetSetting { key, value } => {
            settings.insert(key, value);
            store::save_settings(paths, id, settings).map_err(|error| ApiError {
                code: "internal_error",
                message: format!("Quadra couldn't save the setting: {error:#}"),
            })?;
            Ok(json!({"saved": true}))
        }
        RequestOutcome::Notify { title, body } => {
            super::push_notification(state, id, title, body);
            Ok(json!({"delivered": true}))
        }
        RequestOutcome::Log { level, message } => {
            append_log(&paths.log_of(id), &level, &message);
            Ok(json!({"written": true}))
        }
        RequestOutcome::Ui { rows } => {
            super::set_ui_rows(state, id, rows);
            Ok(json!({"shown": true}))
        }
        RequestOutcome::LaunchClient => match state.running() {
            true => Err(ApiError {
                code: "busy",
                message: "Roblox is already running.".to_owned(),
            }),
            false => {
                super::super::play(state);
                Ok(json!({"requested": true}))
            }
        },
        RequestOutcome::StopClient => {
            super::super::stop(state);
            Ok(json!({"requested": true}))
        }
    }
}

pub fn append_log(path: &Path, level: &str, message: &str) {
    if create_parent_directory(path).is_err() {
        return;
    }
    let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) else {
        return;
    };
    let message = message.replace(['\n', '\r'], " ");
    let _ = writeln!(file, "[{level}] {message}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{Duration, Instant};

    struct Sandbox(PathBuf);

    impl Sandbox {
        fn new(name: &str) -> Self {
            let root = std::env::temp_dir().join(format!(
                "quadra-extension-host-{name}-{}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(&root).unwrap();
            Self(root)
        }
    }

    impl Drop for Sandbox {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    use std::path::PathBuf;

    fn script(sandbox: &Sandbox, body: &str) -> PathBuf {
        let path = sandbox.0.join("main.sh");
        fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        path
    }

    #[test]
    fn a_spawned_extension_receives_lines_on_its_input() {
        let sandbox = Sandbox::new("echo");
        let output = sandbox.0.join("received.txt");
        let script = script(
            &sandbox,
            "out=\"$1\"\nwhile IFS= read -r line; do printf '%s\\n' \"$line\" >> \"$out\"; done",
        );
        let process = spawn_process(
            &[
                "sh".to_owned(),
                script.display().to_string(),
                output.display().to_string(),
            ],
            &sandbox.0,
            &sandbox.0.join("extension.log"),
        )
        .unwrap();

        process
            .writer
            .try_send("{\"type\":\"event\",\"name\":\"app.ready\"}".to_owned())
            .unwrap();

        let deadline = Instant::now() + Duration::from_secs(15);
        while Instant::now() < deadline {
            if fs::read_to_string(&output)
                .map(|text| text.contains("app.ready"))
                .unwrap_or(false)
            {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(fs::read_to_string(&output).unwrap().contains("app.ready"));

        if let Ok(mut child) = process.child.lock() {
            let _ = child.kill();
        }
    }

    #[test]
    fn events_are_delivered_in_the_order_they_were_sent() {
        let sandbox = Sandbox::new("order");
        let output = sandbox.0.join("order.txt");
        let script = script(
            &sandbox,
            "out=\"$1\"\nwhile IFS= read -r line; do printf '%s\\n' \"$line\" >> \"$out\"; done",
        );
        let process = spawn_process(
            &[
                "sh".to_owned(),
                script.display().to_string(),
                output.display().to_string(),
            ],
            &sandbox.0,
            &sandbox.0.join("extension.log"),
        )
        .unwrap();

        for name in ["app.ready", "roblox.running", "roblox.closed"] {
            process
                .writer
                .try_send(format!("{{\"type\":\"event\",\"name\":\"{name}\"}}"))
                .unwrap();
        }

        let deadline = Instant::now() + Duration::from_secs(15);
        let mut text = String::new();
        while Instant::now() < deadline {
            text = fs::read_to_string(&output).unwrap_or_default();
            if text.lines().count() >= 3 {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let order: Vec<&str> = text.lines().collect();
        assert_eq!(
            order,
            vec![
                "{\"type\":\"event\",\"name\":\"app.ready\"}",
                "{\"type\":\"event\",\"name\":\"roblox.running\"}",
                "{\"type\":\"event\",\"name\":\"roblox.closed\"}",
            ]
        );

        if let Ok(mut child) = process.child.lock() {
            let _ = child.kill();
        }
    }

    #[test]
    fn a_crashed_extension_closes_its_output_instead_of_hanging() {
        let sandbox = Sandbox::new("crash");
        let script = script(&sandbox, "exit 3");
        let process = spawn_process(
            &["sh".to_owned(), script.display().to_string()],
            &sandbox.0,
            &sandbox.0.join("extension.log"),
        )
        .unwrap();

        assert!(output_closes_within(&process, Duration::from_secs(15)));
    }

    #[test]
    fn killing_an_extension_releases_its_process() {
        let sandbox = Sandbox::new("unload");
        let process = spawn_process(
            &["sleep".to_owned(), "30".to_owned()],
            &sandbox.0,
            &sandbox.0.join("extension.log"),
        )
        .unwrap();

        if let Ok(mut child) = process.child.lock() {
            let _ = child.kill();
            let _ = child.wait();
        }

        assert!(output_closes_within(&process, Duration::from_secs(15)));
    }

    fn output_closes_within(process: &Process, timeout: Duration) -> bool {
        let deadline = Instant::now() + timeout;
        while Instant::now() < deadline {
            match process.incoming.try_recv() {
                Ok(Some(_)) => continue,
                Ok(None) | Err(async_channel::TryRecvError::Closed) => return true,
                Err(async_channel::TryRecvError::Empty) => {
                    std::thread::sleep(Duration::from_millis(20));
                }
            }
        }
        false
    }

    #[test]
    fn an_extension_that_never_reads_its_input_fills_the_queue_instead_of_blocking() {
        let sandbox = Sandbox::new("stuck");
        let script = script(&sandbox, "sleep 30");
        let process = spawn_process(
            &["sh".to_owned(), script.display().to_string()],
            &sandbox.0,
            &sandbox.0.join("extension.log"),
        )
        .unwrap();

        let payload = "x".repeat(60_000);
        let mut refused = 0;
        for index in 0..(WRITE_QUEUE + 64) {
            if process
                .writer
                .try_send(format!(
                    "{{\"type\":\"event\",\"name\":\"e{index}\",\"payload\":\"{payload}\"}}"
                ))
                .is_err()
            {
                refused += 1;
            }
        }
        assert!(refused > 0);

        if let Ok(mut child) = process.child.lock() {
            let _ = child.kill();
        }
    }

    #[test]
    fn the_log_file_is_scoped_to_the_extension() {
        let sandbox = Sandbox::new("log");
        let path = sandbox.0.join("logs/org.quadra.example.log");

        append_log(&path, "warn", "line one\nline two");

        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("[warn] line one line two"));
    }
}
