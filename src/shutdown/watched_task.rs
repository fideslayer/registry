use std::future::Future;

use tracing::warn;

/// Warns when its task is dropped before it finished.
struct Unfinished(Option<&'static str>);

impl Drop for Unfinished {
    fn drop(&mut self) {
        if let Some(task) = self.0 {
            warn!(task, "background task did not finish; its work is lost");
        }
    }
}

/// Wraps a detached task so that a stop (or a panic) that cuts it is logged.
pub(crate) fn watched(
    name: &'static str,
    task: impl Future<Output = ()>,
) -> impl Future<Output = ()> {
    let unfinished = Unfinished(Some(name));
    async move {
        // Move the whole guard in; a field write alone would capture only a copy of it.
        let mut guard = unfinished;
        task.await;
        guard.0 = None;
    }
}
