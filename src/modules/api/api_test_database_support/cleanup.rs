use postgres::error::SqlState;
use postgres::{Client, Config, NoTls};
use std::io::Write;
use std::sync::{Mutex, Once};
use std::time::Duration;

/// An unreachable server must not hang the exit hook for longer than this.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

static REGISTER: Once = Once::new();

/// Isolated databases this test process created, with the admin URL that can drop them.
static CREATED: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

/// Drops every database this process created. A panic is caught, so it never unwinds out of the
/// `extern "C"` callers below.
fn drop_created_databases() {
    let created = std::mem::take(
        &mut *CREATED
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner),
    );
    let outcome = std::panic::catch_unwind(|| {
        for (admin_url, name) in created {
            if let Err(reason) = drop_database(&admin_url, &name) {
                eprintln!("test database {name} was not dropped and leaks: {reason}");
            }
        }
    });
    if let Err(panic) = outcome {
        let reason = panic
            .downcast_ref::<&str>()
            .copied()
            .or_else(|| panic.downcast_ref::<String>().map(String::as_str))
            .unwrap_or("non-string panic payload");
        // The report is best effort: a failed stderr write must not panic in the exit hook.
        match writeln!(
            std::io::stderr(),
            "test database cleanup panicked, remaining databases leak: {reason}"
        ) {
            Ok(()) | Err(_) => {}
        }
    }
}

/// Connects with a timeout and drops one database. `WITH (FORCE)` needs PostgreSQL 13 or newer:
/// only a syntax error means the server is older and gets a plain drop; any other error is reported.
fn drop_database(admin_url: &str, name: &str) -> Result<(), String> {
    let mut config: Config = admin_url
        .parse()
        .map_err(|reason| format!("bad admin URL: {reason}"))?;
    config.connect_timeout(CONNECT_TIMEOUT);
    let mut admin: Client = config
        .connect(NoTls)
        .map_err(|reason| format!("connect: {reason}"))?;
    match admin.batch_execute(&format!("DROP DATABASE IF EXISTS {name} WITH (FORCE)")) {
        Err(error) if error.code() == Some(&SqlState::SYNTAX_ERROR) => admin
            .batch_execute(&format!("DROP DATABASE IF EXISTS {name}"))
            .map_err(|reason| format!("plain drop: {reason}")),
        other => other.map_err(|reason| format!("drop with force: {reason}")),
    }
}

extern "C" fn drop_on_new_thread(_: *mut libc::c_void) -> *mut libc::c_void {
    drop_created_databases();
    std::ptr::null_mut()
}

/// Runs at process exit, also after a failed test.
/// shortcut: tests are not drop-guarded one by one; cargo nextest runs one test per process, so
/// process exit is the teardown. A killed process still leaks its database.
/// The work runs on a raw pthread: on macOS the exiting thread's Rust thread data is already
/// destroyed, so any `std::thread` call on it (spawn, connect) would abort the process.
extern "C" fn drop_at_exit() {
    let mut thread = std::mem::MaybeUninit::<libc::pthread_t>::uninit();
    // SAFETY: the thread entry is a plain `extern "C"` function that takes no data.
    let created = unsafe {
        libc::pthread_create(
            thread.as_mut_ptr(),
            std::ptr::null(),
            drop_on_new_thread,
            std::ptr::null_mut(),
        )
    };
    if created == 0 {
        // SAFETY: `pthread_create` succeeded, so `thread` holds the new thread.
        let thread = unsafe { thread.assume_init() };
        // SAFETY: the thread is joined once, here.
        unsafe {
            libc::pthread_join(thread, std::ptr::null_mut());
        }
    }
}

/// Remembers an isolated database for the exit hook, registering the hook on first use.
pub(super) fn drop_at_process_exit(admin_url: String, database_name: String) {
    REGISTER.call_once(|| {
        // SAFETY: the callback is a plain `extern "C"` function that takes no arguments.
        let registered = unsafe { libc::atexit(drop_at_exit) };
        if registered != 0 {
            eprintln!("atexit registration failed; test databases of this process will leak");
        }
    });
    CREATED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .push((admin_url, database_name));
}
