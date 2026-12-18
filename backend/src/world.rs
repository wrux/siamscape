//! Runs the game world inside the backend process, beside the account API.
//!
//! The world loop is synchronous and keeps its own threads. A tick starts it once the server
//! boots, a shutdown tick saves every character before the process exits, and a preview
//! restart exits with code 75 so the gateway can launch the rebuilt backend.
use std::io::BufRead;
use std::process::ExitCode;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::thread::{self, JoinHandle};

use laravel::task;
use world::{Control, Exit, Settings};

use crate::config::siamscape::Siamscape;

/// Tells the preview gateway to launch the rebuilt backend...
pub const RESTART_EXIT: u8 = 75;

struct Running {
    control: Control,
    thread: JoinHandle<Result<Exit, String>>,
}

static WORLD: Mutex<Option<Running>> = Mutex::new(None);
static STARTED: AtomicBool = AtomicBool::new(false);
static EXIT: AtomicU8 = AtomicU8::new(0);

/// The process exit code: the server's own, unless the world asked for a restart or failed.
pub fn exit_code(server: ExitCode) -> ExitCode {
    match EXIT.load(Ordering::Relaxed) {
        0 => server,
        code => ExitCode::from(code),
    }
}

/// Starts the world on the first tick, then watches for it to stop on its own.
pub async fn supervise() -> laravel::Result<()> {
    let settings = laravel::config().section::<Siamscape>().clone();

    task::spawn_blocking(move || check(settings)).await?;

    Ok(())
}

/// Stops the world and saves every connected character.
pub async fn stop() -> laravel::Result<()> {
    task::spawn_blocking(|| {
        let Some(running) = lock().take() else {
            return;
        };
        running.control.stopping.store(true, Ordering::Relaxed);
        report(running.thread.join());
    })
    .await?;

    Ok(())
}

fn check(settings: Siamscape) {
    let mut world = lock();

    if world.is_none() && !STARTED.swap(true, Ordering::Relaxed) {
        *world = Some(start(settings));
        return;
    }

    if world.as_ref().is_some_and(|running| running.thread.is_finished()) {
        let running = world.take().expect("a finished world");
        let code = match report(running.thread.join()) {
            Some(Exit::Restart) => RESTART_EXIT,
            _ => 1,
        };
        EXIT.store(code, Ordering::Relaxed);
        shut_down();
    }
}

fn start(settings: Siamscape) -> Running {
    let control = Control::default();
    if settings.preview_control {
        listen_for_restart(control.clone());
    }

    let world_settings = Settings { bind: settings.bind.clone(), database: Some(settings.database_path()) };
    let world_control = control.clone();
    let thread = thread::Builder::new()
        .name("world".into())
        .spawn(move || world::run(world_settings, world_control))
        .expect("spawn the world thread");

    Running { control, thread }
}

/// Only the preview gateway owns this pipe, so a game packet can never request a restart...
fn listen_for_restart(control: Control) {
    thread::Builder::new()
        .name("preview-control".into())
        .spawn(move || {
            for line in std::io::stdin().lock().lines().map_while(Result::ok) {
                if line.trim() == "restart" {
                    control.restart.store(true, Ordering::Relaxed);
                }
            }
        })
        .expect("spawn the preview control thread");
}

fn report(result: thread::Result<Result<Exit, String>>) -> Option<Exit> {
    match result {
        Ok(Ok(exit)) => Some(exit),
        Ok(Err(error)) => {
            tracing::error!(%error, "The world stopped with an error");
            None
        }
        Err(_) => {
            tracing::error!("The world thread panicked");
            None
        }
    }
}

/// Asks the server to shut down gracefully, as Ctrl+C would.
fn shut_down() {
    // SAFETY: signalling our own process has no memory-safety requirements...
    unsafe {
        libc::kill(libc::getpid(), libc::SIGTERM);
    }
}

fn lock() -> std::sync::MutexGuard<'static, Option<Running>> {
    WORLD.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}
