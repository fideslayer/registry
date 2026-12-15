use postgres::{Client, NoTls};
use std::sync::{Mutex, Once};

static REGISTER: Once = Once::new();

/// Isolated databases this test process created, with the admin URL that can drop them.
static CREATED: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

/// Remembers a database that the process-exit hook must drop.
pub(super) fn record_created(admin_url: String, database_name: String) {
    CREATED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .push((admin_url, database_name));
}

/// Installs the process-exit hook once. It runs also after a failed test.
pub(super) fn register_at_exit() {
    REGISTER.call_once(|| {
        // SAFETY: the callback is a plain `extern "C"` function that takes no arguments.
        let registered = unsafe { libc::atexit(drop_at_exit) };
        if registered != 0 {
            eprintln!("atexit registration failed; test databases of this process will leak");
        }
    });
}

/// Drops every database this process created. A panic is caught, so it never unwinds out of the
/// `extern "C"` callers below.
fn drop_created_databases() {
    let created = std::mem::take(
        &mut *CREATED
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner),
    );
    drop(std::panic::catch_unwind(|| {
        for (admin_url, name) in created {
            if let Ok(mut admin) = Client::connect(&admin_url, NoTls) {
                // WITH (FORCE) needs PostgreSQL 13 or newer; an older server gets a plain drop.
                if admin
                    .batch_execute(&format!("DROP DATABASE IF EXISTS {name} WITH (FORCE)"))
                    .is_err()
                {
                    drop(admin.batch_execute(&format!("DROP DATABASE IF EXISTS {name}")));
                }
            }
        }
    }));
}

extern "C" fn drop_on_new_thread(_: *mut libc::c_void) -> *mut libc::c_void {
    drop_created_databases();
    std::ptr::null_mut()
}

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
