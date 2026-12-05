use crate::org::apache::commons::lang3::*;
use java::lang::*;
use java::time::Duration;
use java::util::Collection;
use java::util::Collections;
use java::util::Objects;
use java::util::function::Function;
use java::util::function::Predicate;
use java::util::stream::Collectors;
use java::util::stream::Stream;
use crate::org::apache::commons::lang3::function::predicates::Predicates;
use crate::org::apache::commons::lang3::time::duration_utils::DurationUtils;

/// Helpers for {@link Thread} and {@link ThreadGroup}.
/// <p>
/// #ThreadSafe#
/// </p>
/// @see Thread
/// @see ThreadGroup
/// @since 3.5
pub struct ThreadUtils;

impl ThreadUtils {
	/// Finds the active thread with the specified id.
	/// @param threadId The thread id.
	/// @return The thread with the specified id or {@code null} if no such thread exists.
	/// @throws IllegalArgumentException if the specified id is zero or negative.
	/// @throws SecurityException        if the current thread cannot access the system thread group.
	/// @throws SecurityException        if the current thread cannot modify thread groups from this thread's thread group up to the system thread group.
	pub fn find_thread_by_id(thread_id: i64) -> Thread {
		if thread_id <= 0 {
			return Err(IllegalArgumentException::new("The thread id must be greater than zero"));
		}
		/* final */ let result: Collection = ThreadUtils::find_threads(|t| t != null && t.getId() == thread_id as Predicate);
		return if result.isEmpty() { null } else { result.iterator().next() };
	}

	/// Finds the active thread with the specified id if it belongs to a thread group with the specified group name.
	/// @param threadId        The thread id.
	/// @param threadGroupName The thread group name.
	/// @return The threads which belongs to a thread group with the specified group name and the thread's id match the specified id. {@code null} is returned if
	/// no such thread exists.
	/// @throws NullPointerException     if the group name is null.
	/// @throws IllegalArgumentException if the specified id is zero or negative.
	/// @throws SecurityException        if the current thread cannot access the system thread group.
	/// @throws SecurityException        if the current thread cannot modify thread groups from this thread's thread group up to the system thread group.
	pub fn find_thread_by_id(thread_id: i64, thread_group_name: &String) -> Thread {
		Objects::requireNonNull(thread_group_name, "threadGroupName");
		/* final */ let thread: Thread = ThreadUtils::find_thread_by_id(thread_id)?;
		if thread != null && thread.getThreadGroup() != null && thread.getThreadGroup().getName().equals(thread_group_name) {
			return thread;
		}
		unimplemented!();
	}

	/// Finds the active thread with the specified id if it belongs to the specified thread group.
	/// @param threadId    The thread id.
	/// @param threadGroup The thread group.
	/// @return The thread which belongs to a specified thread group and the thread's id match the specified id. {@code null} is returned if no such thread
	/// exists.
	/// @throws NullPointerException     if {@code threadGroup == null}.
	/// @throws IllegalArgumentException if the specified id is zero or negative.
	/// @throws SecurityException        if the current thread cannot access the system thread group.
	/// @throws SecurityException        if the current thread cannot modify thread groups from this thread's thread group up to the system thread group.
	pub fn find_thread_by_id(thread_id: i64, thread_group: &ThreadGroup) -> Thread {
		Objects::requireNonNull(thread_group, "threadGroup");
		/* final */ let thread: Thread = ThreadUtils::find_thread_by_id(thread_id)?;
		if thread != null && thread_group.equals(&thread.getThreadGroup()) {
			return thread;
		}
		unimplemented!();
	}

	/// Finds all active thread groups which match the given predicate.
	/// @param predicate the predicate.
	/// @return An unmodifiable {@link Collection} of active thread groups matching the given predicate.
	/// @throws NullPointerException if the predicate is null.
	/// @throws SecurityException    if the current thread cannot access the system thread group.
	/// @throws SecurityException    if the current thread cannot modify thread groups from this thread's thread group up to the system thread group.
	/// @since 3.13.0
	pub fn find_thread_groups(predicate: &Predicate) -> Collection {
		return ThreadUtils::find_thread_groups(&ThreadUtils::get_system_thread_group(), true, predicate);
	}

	/// Finds all active thread groups which match the given predicate and which is a subgroup of the given thread group (or one of its subgroups).
	/// @param threadGroup the thread group.
	/// @param recurse     if {@code true} then evaluate the predicate recursively on all thread groups in all subgroups of the given group.
	/// @param predicate   the predicate.
	/// @return An unmodifiable {@link Collection} of active thread groups which match the given predicate and which is a subgroup of the given thread group.
	/// @throws NullPointerException if the given group or predicate is null.
	/// @throws SecurityException    if the current thread cannot modify thread groups from this thread's thread group up to the system thread group.
	/// @since 3.13.0
	pub fn find_thread_groups(thread_group: &ThreadGroup, recurse: bool, predicate: &Predicate) -> Collection {
		Objects::requireNonNull(thread_group, "threadGroup");
		Objects::requireNonNull(predicate, "predicate");
		let mut count: i32 = thread_group.activeGroupCount();
		let mut thread_groups: [ThreadGroup; _];
		loop {
			//slightly grow the array size
			thread_groups = [None; count + count / 2 + 1];
			count = thread_group.enumerate(thread_groups, recurse);
			if !(count >= thread_groups.length) {
				break;
			}
		}
		return Collections::unmodifiableCollection(&Stream::of(thread_groups).limit(count).filter(predicate).collect(&Collectors::toList()));
	}

	/// Finds all active thread groups which match the given predicate and which is a subgroup of the given thread group (or one of its subgroups).
	/// @param threadGroup the thread group.
	/// @param recurse     if {@code true} then evaluate the predicate recursively on all thread groups in all subgroups of the given group.
	/// @param predicate   the predicate.
	/// @return An unmodifiable {@link Collection} of active thread groups which match the given predicate and which is a subgroup of the given thread group.
	/// @throws NullPointerException if the given group or predicate is null.
	/// @throws SecurityException    if the current thread cannot modify thread groups from this thread's thread group up to the system thread group.
	/// @deprecated Use {@link #findThreadGroups(ThreadGroup, boolean, Predicate)}.
	pub fn find_thread_groups(thread_group: &ThreadGroup, recurse: bool, predicate: &ThreadGroupPredicate) -> Collection {
		return ThreadUtils::find_thread_groups(thread_group, recurse, predicate::test as Predicate);
	}

	/// Finds all active thread groups which match the given predicate.
	/// @param predicate the predicate.
	/// @return An unmodifiable {@link Collection} of active thread groups matching the given predicate.
	/// @throws NullPointerException if the predicate is null.
	/// @throws SecurityException    if the current thread cannot access the system thread group.
	/// @throws SecurityException    if the current thread cannot modify thread groups from this thread's thread group up to the system thread group.
	/// @deprecated Use {@link #findThreadGroups(Predicate)}.
	pub fn find_thread_groups(predicate: &ThreadGroupPredicate) -> Collection {
		return ThreadUtils::find_thread_groups(&ThreadUtils::get_system_thread_group(), true, predicate);
	}

	/// Finds active thread groups with the specified group name.
	/// @param threadGroupName The thread group name.
	/// @return the thread groups with the specified group name or an empty collection if no such thread group exists. The collection returned is always
	/// unmodifiable.
	/// @throws NullPointerException if group name is null.
	/// @throws SecurityException    if the current thread cannot access the system thread group.
	/// @throws SecurityException    if the current thread cannot modify thread groups from this thread's thread group up to the system thread group.
	pub fn find_thread_groups_by_name(thread_group_name: &String) -> Collection {
		return ThreadUtils::find_thread_groups(&ThreadUtils::predicate_thread_group(thread_group_name));
	}

	/// Finds all active threads which match the given predicate.
	/// @param predicate the predicate.
	/// @return An unmodifiable {@link Collection} of active threads matching the given predicate.
	/// @throws NullPointerException if the predicate is null.
	/// @throws SecurityException    if the current thread cannot access the system thread group.
	/// @throws SecurityException    if the current thread cannot modify thread groups from this thread's thread group up to the system thread group.
	/// @since 3.13.0
	pub fn find_threads(predicate: &Predicate) -> Collection {
		return ThreadUtils::find_threads(&ThreadUtils::get_system_thread_group(), true, predicate);
	}

	/// Finds all active threads which match the given predicate and which belongs to the given thread group (or one of its subgroups).
	/// @param threadGroup the thread group.
	/// @param recurse     if {@code true} then evaluate the predicate recursively on all threads in all subgroups of the given group.
	/// @param predicate   the predicate.
	/// @return An unmodifiable {@link Collection} of active threads which match the given predicate and which belongs to the given thread group.
	/// @throws NullPointerException if the given group or predicate is null.
	/// @throws SecurityException    if the current thread cannot modify thread groups from this thread's thread group up to the system thread group.
	/// @since 3.13.0
	pub fn find_threads(thread_group: &ThreadGroup, recurse: bool, predicate: &Predicate) -> Collection {
		Objects::requireNonNull(thread_group, "The group must not be null");
		Objects::requireNonNull(predicate, "The predicate must not be null");
		let mut count: i32 = thread_group.activeCount();
		let mut threads: [Thread; _];
		loop {
			//slightly grow the array size
			threads = [None; count + count / 2 + 1];
			count = thread_group.enumerate(threads, recurse);
			if !(count >= threads.length) {
				break;
			}
		}
		return Collections::unmodifiableCollection(&Stream::of(threads).limit(count).filter(predicate).collect(&Collectors::toList()));
	}

	/// Finds all active threads which match the given predicate and which belongs to the given thread group (or one of its subgroups).
	/// @param threadGroup the thread group.
	/// @param recurse     if {@code true} then evaluate the predicate recursively on all threads in all subgroups of the given group.
	/// @param predicate   the predicate.
	/// @return An unmodifiable {@link Collection} of active threads which match the given predicate and which belongs to the given thread group.
	/// @throws NullPointerException if the given group or predicate is null.
	/// @throws SecurityException    if the current thread cannot modify thread groups from this thread's thread group up to the system thread group.
	/// @deprecated Use {@link #findThreads(ThreadGroup, boolean, Predicate)}.
	pub fn find_threads(thread_group: &ThreadGroup, recurse: bool, predicate: &ThreadPredicate) -> Collection {
		return ThreadUtils::find_threads(thread_group, recurse, predicate::test as Predicate);
	}

	/// Finds all active threads which match the given predicate.
	/// @param predicate the predicate.
	/// @return An unmodifiable {@link Collection} of active threads matching the given predicate.
	/// @throws NullPointerException if the predicate is null.
	/// @throws SecurityException    if the current thread cannot access the system thread group.
	/// @throws SecurityException    if the current thread cannot modify thread groups from this thread's thread group up to the system thread group.
	/// @deprecated Use {@link #findThreads(Predicate)}.
	pub fn find_threads(predicate: &ThreadPredicate) -> Collection {
		return ThreadUtils::find_threads(&ThreadUtils::get_system_thread_group(), true, predicate);
	}

	/// Finds active threads with the specified name.
	/// @param threadName The thread name.
	/// @return The threads with the specified name or an empty collection if no such thread exists. The collection returned is always unmodifiable.
	/// @throws NullPointerException if the specified name is null.
	/// @throws SecurityException    if the current thread cannot access the system thread group.
	/// @throws SecurityException    if the current thread cannot modify thread groups from this thread's thread group up to the system thread group.
	pub fn find_threads_by_name(thread_name: &String) -> Collection {
		return ThreadUtils::find_threads(&ThreadUtils::predicate_thread(thread_name));
	}

	/// Finds active threads with the specified name if they belong to a thread group with the specified group name.
	/// @param threadName      The thread name.
	/// @param threadGroupName The thread group name.
	/// @return The threads which belongs to a thread group with the specified group name and the thread's name match the specified name, An empty collection is
	/// returned if no such thread exists. The collection returned is always unmodifiable.
	/// @throws NullPointerException if the specified thread name or group name is null.
	/// @throws SecurityException    if the current thread cannot access the system thread group.
	/// @throws SecurityException    if the current thread cannot modify thread groups from this thread's thread group up to the system thread group.
	pub fn find_threads_by_name(thread_name: &String, thread_group_name: &String) -> Collection {
		Objects::requireNonNull(thread_name, "threadName");
		Objects::requireNonNull(thread_group_name, "threadGroupName");
		return Collections::unmodifiableCollection(&ThreadUtils::find_thread_groups(&ThreadUtils::predicate_thread_group(thread_group_name)).stream().flatMap(|group| ThreadUtils::find_threads(group, false, &ThreadUtils::predicate_thread(thread_name)).stream()).collect(&Collectors::toList()));
	}

	/// Finds active threads with the specified name if they belong to a specified thread group.
	/// @param threadName  The thread name.
	/// @param threadGroup The thread group.
	/// @return The threads which belongs to a thread group and the thread's name match the specified name, An empty collection is returned if no such thread
	/// exists. The collection returned is always unmodifiable.
	/// @throws NullPointerException if the specified thread name or group is null.
	/// @throws SecurityException    if the current thread cannot access the system thread group.
	/// @throws SecurityException    if the current thread cannot modify thread groups from this thread's thread group up to the system thread group.
	pub fn find_threads_by_name(thread_name: &String, thread_group: &ThreadGroup) -> Collection {
		return ThreadUtils::find_threads(thread_group, false, &ThreadUtils::predicate_thread(thread_name));
	}

	/// Gets all active thread groups excluding the system thread group (A thread group is active if it has been not destroyed).
	/// @return all thread groups excluding the system thread group. The collection returned is always unmodifiable.
	/// @throws SecurityException if the current thread cannot access the system thread group.
	/// @throws SecurityException if the current thread cannot modify thread groups from this thread's thread group up to the system thread group.
	pub fn get_all_thread_groups() -> Collection {
		return ThreadUtils::find_thread_groups(&Predicates::true_predicate());
	}

	/// Gets all active threads (A thread is active if it has been started and has not yet died).
	/// @return all active threads. The collection returned is always unmodifiable.
	/// @throws SecurityException if the current thread cannot access the system thread group.
	/// @throws SecurityException if the current thread cannot modify thread groups from this thread's thread group up to the system thread group.
	pub fn get_all_threads() -> Collection {
		return ThreadUtils::find_threads(&Predicates::true_predicate());
	}

	/// Gets the system thread group (sometimes also referred as "root thread group").
	/// <p>
	/// This method returns null if this thread has died (been stopped).
	/// </p>
	/// @return the system thread group.
	/// @throws SecurityException if the current thread cannot modify thread groups from this thread's thread group up to the system thread group.
	pub fn get_system_thread_group() -> ThreadGroup {
		let mut thread_group: ThreadGroup = Thread::currentThread().getThreadGroup();
		while thread_group != null && thread_group.getParent() != null {
			thread_group = thread_group.getParent();
		}
		return thread_group;
	}

	/// Waits for the given thread to die for the given duration. Implemented using {@link Thread#join(long, int)}.
	/// @param thread The thread to join.
	/// @param duration How long to wait.
	/// @throws InterruptedException if any thread has interrupted the current thread.
	/// @see Thread#join(long, int)
	/// @since 3.12.0
	pub fn join(thread: &Thread, duration: &Duration) /* thrown(java.lang.InterruptedException) */ {
		DurationUtils::accept(thread::join, duration);
	}

	fn name_predicate<T>(name: &String, name_getter: &Function) -> Predicate {
		return |t| t != null && Objects::equals(&name_getter.apply(t), &Objects::requireNonNull(name)) as Predicate;
	}

	fn predicate_thread(thread_name: &String) -> Predicate {
		return ThreadUtils::name_predicate(thread_name, Thread::getName);
	}

	fn predicate_thread_group(thread_group_name: &String) -> Predicate {
		return ThreadUtils::name_predicate(thread_group_name, ThreadGroup::getName);
	}

	/// Sleeps the current thread for the given duration. Implemented using {@link Thread#sleep(long, int)}.
	/// @param duration How long to sleep.
	/// @throws InterruptedException if any thread has interrupted the current thread.
	/// @see Thread#sleep(long, int)
	/// @since 3.12.0
	pub fn sleep(duration: &Duration) /* thrown(java.lang.InterruptedException) */ {
		DurationUtils::accept(Thread::sleep, duration);
	}

	/// Sleeps for the given duration while ignoring {@link InterruptedException}.
	/// <p>
	/// The sleep duration may be shorter than duration if we catch a {@link InterruptedException}.
	/// </p>
	/// @param duration the length of time to sleep.
	/// @since 3.13.0
	pub fn sleep_quietly(duration: &Duration) /* thrown(java.lang.InterruptedException) */ {
		let r0 = 'try0: {
			if let Err(e) = ThreadUtils::sleep(duration) {
				return Err(e);
			};
			break 'try0 Ok(());
		};
		match r0 {
			Err(ignore) if java::lang::instance_of::<InterruptedException>(ignore) => {// Ignore & be quiet.
			},
			Err(_) => (),
			Ok(_) => (),
		}
	}

	pub fn new() -> ThreadUtils {
	// empty
		ThreadUtils
	}
}

pub static ALWAYS_TRUE_PREDICATE: AlwaysTruePredicate = AlwaysTruePredicate::new();

/// A predicate implementation which always returns true.
/// @deprecated Use a {@link Predicate}.
struct AlwaysTruePredicate;

impl AlwaysTruePredicate {
	fn new() -> AlwaysTruePredicate {
		AlwaysTruePredicate
	}

	pub fn test(&self, thread: &Thread) -> bool {
		return true;
	}

	pub fn test(&self, thread_group: &ThreadGroup) -> bool {
		return true;
	}
}

impl ThreadPredicate for AlwaysTruePredicate {}

impl ThreadGroupPredicate for AlwaysTruePredicate {}

/// Used internally, consider private.
/// <p>
/// A predicate implementation which matches a thread or thread group name.
/// </p>
/// @deprecated Use a {@link Predicate}.
pub struct NamePredicate {
	name: String,
}

impl NamePredicate {
	pub fn new(name: &String) -> NamePredicate {
		let mut self_ = NamePredicate {
			name: null,
		};

		Objects::requireNonNull(name, "name");
		self_.name = name;
		self_
	}

	pub fn test(&self, thread: &Thread) -> bool {
		return thread != null && thread.getName().equals(self.name);
	}

	pub fn test(&self, thread_group: &ThreadGroup) -> bool {
		return thread_group != null && thread_group.getName().equals(self.name);
	}
}

impl ThreadPredicate for NamePredicate {}

impl ThreadGroupPredicate for NamePredicate {}

/// A predicate for selecting thread groups.
/// @deprecated Use a {@link Predicate}.
pub trait ThreadGroupPredicate {
	/// Evaluates this predicate on the given thread group.
	/// @param threadGroup the thread group
	/// @return {@code true} if the threadGroup matches the predicate, otherwise {@code false}
	fn test(&self, thread_group: &ThreadGroup) -> bool;
}

/// A predicate implementation which matches a thread id.
/// @deprecated Use a {@link Predicate}.
pub struct ThreadIdPredicate {
	thread_id: i64,
}

impl ThreadIdPredicate {
	pub fn new(thread_id: i64) /* thrown(java.lang.IllegalArgumentException) */ -> ThreadIdPredicate {
		let mut self_ = ThreadIdPredicate {
			thread_id: 0,
		};

		if thread_id <= 0 {
			return Err(IllegalArgumentException::new("The thread id must be greater than zero"));
		}
		self_.threadId = thread_id;
		self_
	}

	pub fn test(&self, thread: &Thread) -> bool {
		return thread != null && thread.getId() == self.thread_id;
	}
}

impl ThreadPredicate for ThreadIdPredicate {}

/// A predicate for selecting threads.
/// @deprecated Use a {@link Predicate}.
pub trait ThreadPredicate {
	/// Evaluates this predicate on the given thread.
	/// @param thread the thread
	/// @return {@code true} if the thread matches the predicate, otherwise {@code false}
	fn test(&self, thread: &Thread) -> bool;
}