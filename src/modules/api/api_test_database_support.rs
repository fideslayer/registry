use postgres::{Client, NoTls};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, Once};

static TEST_DATABASE_SEQUENCE: AtomicU64 = AtomicU64::new(0);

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

pub(super) fn test_database() -> Client {
    Client::connect(&test_database_url(), NoTls).expect("PostgreSQL test database")
}

pub(super) fn test_database_url() -> String {
    let base = std::env::var("TEST_DATABASE_URL").expect(
        "TEST_DATABASE_URL must point at PostgreSQL; tests create isolated databases on that server",
    );
    std::thread::spawn(move || {
        let (prefix, _) = base
            .rsplit_once('/')
            .expect("TEST_DATABASE_URL includes a database name");
        let database_name = format!(
            "registry_test_{}_{}",
            std::process::id(),
            TEST_DATABASE_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        );
        let admin_url = format!("{prefix}/postgres");
        let mut admin = Client::connect(&admin_url, NoTls).expect("PostgreSQL test server");
        admin
            .batch_execute(&format!("CREATE DATABASE {database_name}"))
            .expect("create isolated PostgreSQL test database");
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
            .push((admin_url, database_name.clone()));
        format!("{prefix}/{database_name}")
    })
    .join()
    .expect("test database worker did not panic")
}
