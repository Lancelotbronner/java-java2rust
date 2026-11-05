use java::util::concurrent::Callable;
use java::util::concurrent::FutureTask;

/// Consists of utility methods that work with {@link FutureTask}.
/// @since 3.13.0
pub struct FutureTasks;

impl FutureTasks {
	/// Creates a {@link FutureTask} and runs the given {@link Callable}.
	/// @param <V> The result type returned by this FutureTask's {@code get} methods.
	/// @param callable the Callable task.
	/// @return a new FutureTask.
	pub fn run<V>(callable: &java::util::concurrent::Callable) -> java::util::concurrent::FutureTask {
		/* final */ let future_task: FutureTask = FutureTask::new(callable);
		future_task.run();
		return future_task;
	}

	fn new() -> crate::org::apache::commons::lang3::concurrent::future_tasks::FutureTasks {
		let mut self_ = FutureTasks;
	// No instances needed.
		self_
	}
}