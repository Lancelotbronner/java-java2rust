use java::io::PrintStream;
use java::io::PrintWriter;
use java::io::StringWriter;
use java::lang::reflect::Method;
use java::lang::reflect::UndeclaredThrowableException;
use java::util::ArrayList;
use java::util::Collections;
use java::util::List;
use java::util::Objects;
use java::util::StringTokenizer;
use java::util::function::Consumer;
use java::util::stream::Stream;
use crate::org::apache::commons::lang3::array_utils::ArrayUtils;
use crate::org::apache::commons::lang3::class_utils::ClassUtils;
use crate::org::apache::commons::lang3::string_utils::StringUtils;
use crate::org::apache::commons::lang3::reflect::method_utils::MethodUtils;
use crate::org::apache::commons::lang3::util::iterable_string_tokenizer::IterableStringTokenizer;

/// Provides utilities for manipulating and examining
/// {@link Throwable} objects.
/// @since 1.0
pub struct ExceptionUtils;

impl ExceptionUtils {
	const NOT_FOUND: i32 = -1;

	const WRAPPED_MARKER: java::lang::String = " [wrapped] ";

	/// The names of methods commonly used to access a wrapped exception.
	/// Throws the given (usually checked) exception without adding the exception to the throws
	/// clause of the calling method. This method prevents throws clause
	/// inflation and reduces the clutter of "Caused by" exceptions in the
	/// stack trace.
	/// <p>
	/// The use of this technique may be controversial, but useful.
	/// </p>
	/// <pre>
	/// // There is no throws clause in the method signature.
	/// public int propagateExample {
	/// try {
	/// // Throws IOException
	/// invocation();
	/// } catch (Exception e) {
	/// // Propagates a checked exception.
	/// throw ExceptionUtils.asRuntimeException(e);
	/// }
	/// // more processing
	/// ...
	/// return value;
	/// }
	/// </pre>
	/// <p>
	/// This is an alternative to the more conservative approach of wrapping the
	/// checked exception in a RuntimeException:
	/// </p>
	/// <pre>
	/// // There is no throws clause in the method signature.
	/// public int wrapExample() {
	/// try {
	/// // throws IOException.
	/// invocation();
	/// } catch (Error e) {
	/// throw e;
	/// } catch (RuntimeException e) {
	/// // Throws an unchecked exception.
	/// throw e;
	/// } catch (Exception e) {
	/// // Wraps a checked exception.
	/// throw new UndeclaredThrowableException(e);
	/// }
	/// // more processing
	/// ...
	/// return value;
	/// }
	/// </pre>
	/// <p>
	/// One downside to using this approach is that the Java compiler will not
	/// allow invoking code to specify a checked exception in a catch clause
	/// unless there is some code path within the try block that has invoked a
	/// method declared with that checked exception. If the invoking site wishes
	/// to catch the shaded checked exception, it must either invoke the shaded
	/// code through a method re-declaring the desired checked exception, or
	/// catch Exception and use the {@code instanceof} operator. Either of these
	/// techniques are required when interacting with non-Java JVM code such as
	/// Jython, Scala, or Groovy, since these languages do not consider any
	/// exceptions as checked.
	/// </p>
	/// @param throwable
	/// The throwable to rethrow.
	/// @param <T> The type of the returned value.
	/// @return Never actually returned, this generic type matches any type
	/// which the calling site requires. "Returning" the results of this
	/// method, as done in the propagateExample above, will satisfy the
	/// Java compiler requirement that all code paths return a value.
	/// @since 3.14.0
	/// @see #wrapAndThrow(Throwable)
	pub fn as_runtime_exception<T: java::lang::RuntimeException>(throwable: &java::lang::Throwable) -> T {
		// claim that the typeErasure invocation throws a RuntimeException
		return ExceptionUtils<T, RuntimeException>::erase_type(throwable)?;
	}

	/// Claims a Throwable is another Throwable type using type erasure. This
	/// hides a checked exception from the Java compiler, allowing a checked
	/// exception to be thrown without having the exception in the method's throw
	/// clause.
	fn erase_type<R, T: java::lang::Throwable>(throwable: &java::lang::Throwable) -> R {
		return Err(throwable as T);
	}

	/// Performs an action for each Throwable causes of the given Throwable.
	/// <p>
	/// A throwable without cause will return a stream containing one element - the input throwable. A throwable with one cause
	/// will return a stream containing two elements. - the input throwable and the cause throwable. A {@code null} throwable
	/// will return a stream of count zero.
	/// </p>
	/// <p>
	/// This method handles recursive cause structures that might otherwise cause infinite loops. The cause chain is
	/// processed until the end is reached, or until the next item in the chain is already in the result set.
	/// </p>
	/// @param throwable The Throwable to traverse.
	/// @param consumer a non-interfering action to perform on the elements.
	/// @since 3.13.0
	pub fn for_each(throwable: &java::lang::Throwable, consumer: &java::util::function::Consumer) {
		crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::stream(throwable).forEach(consumer);
	}

	/// Introspects the {@link Throwable} to obtain the cause.
	/// <p>
	/// The method searches for methods with specific names that return a {@link Throwable} object. This will pick up most wrapping exceptions, including those
	/// from JDK 1.4.
	/// </p>
	/// <p>
	/// The default list searched for are:
	/// </p>
	/// <ul>
	/// <li>{@code getCause()}</li>
	/// <li>{@code getNextException()}</li>
	/// <li>{@code getTargetException()}</li>
	/// <li>{@code getException()}</li>
	/// <li>{@code getSourceException()}</li>
	/// <li>{@code getRootCause()}</li>
	/// <li>{@code getCausedByException()}</li>
	/// <li>{@code getNested()}</li>
	/// </ul>
	/// <p>
	/// If none of the above is found, returns {@code null}.
	/// </p>
	/// @param throwable the throwable to introspect for a cause, may be null.
	/// @return the cause of the {@link Throwable}, {@code null} if none found or null throwable input.
	/// @since 1.0
	/// @deprecated This feature will be removed in Lang 4, use {@link Throwable#getCause} instead.
	pub fn get_cause(throwable: &java::lang::Throwable) -> java::lang::Throwable {
		return crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::get_cause(throwable, null);
	}

	/// Introspects the {@link Throwable} to obtain the cause.
	/// <p>
	/// A {@code null} set of method names means use the default set. A {@code null} in the set of method names will be ignored.
	/// </p>
	/// @param throwable   the throwable to introspect for a cause, may be null.
	/// @param methodNames the method names, null treated as default set.
	/// @return the cause of the {@link Throwable}, {@code null} if none found or null throwable input.
	/// @since 1.0
	/// @deprecated This feature will be removed in Lang 4, use {@link Throwable#getCause} instead.
	pub fn get_cause(throwable: &java::lang::Throwable, method_names: &mut [java::lang::String]) -> java::lang::Throwable {
		if throwable == null {
			unimplemented!();
		}
		if method_names == null {
			/* final */ let cause: Throwable = throwable.getCause();
			if cause != null {
				return cause;
			}
			method_names = crate::org::apache::commons::lang3::exception::exception_utils::CAUSE_METHOD_NAMES;
		}
		return Stream::of(method_names).map(|m| crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::get_cause_using_method_name(throwable, m)).filter(Objects::nonNull).findFirst().orElse(null);
	}

	/// Gets a {@link Throwable} by method name.
	/// @param throwable  the exception to examine.
	/// @param methodName  the name of the method to find and invoke.
	/// @return the wrapped exception, or {@code null} if not found.
	// TODO: Remove in Lang 4
	fn get_cause_using_method_name(throwable: &java::lang::Throwable, method_name: &java::lang::String) -> java::lang::Throwable {
		if method_name != null {
			/* final */ let method: Method = MethodUtils::get_method_object(&throwable.getClass(), method_name);
			if method != null && java::lang::class_of::<Throwable>().isAssignableFrom(&method.getReturnType()) {
				let r0 = 'try0: {
					return method.invoke(throwable) as Throwable;
					break 'try0 Ok(());
				};
				match r0 {
					Err(ignored) if java::lang::instance_of::<ReflectiveOperationException>(ignored) => {// exception ignored
					},
					Err(_) => (),
					Ok(_) => {
						return method.invoke(throwable) as Throwable;
					}
				}
			}
		}
		unimplemented!();
	}

	/// Gets the default names used when searching for the cause of an exception.
	/// <p>This may be modified and used in the overloaded getCause(Throwable, String[]) method.</p>
	/// @return cloned array of the default method names.
	/// @since 3.0
	/// @deprecated This feature will be removed in Lang 4.
	pub fn get_default_cause_method_names() -> &[java::lang::String] {
		return ArrayUtils::clone(crate::org::apache::commons::lang3::exception::exception_utils::CAUSE_METHOD_NAMES);
	}

	/// Gets a short message summarizing the exception.
	/// <p>
	/// The message returned is of the form
	/// {ClassNameWithoutPackage}: {ThrowableMessage}
	/// </p>
	/// @param th  the throwable to get a message for, null returns empty string.
	/// @return the message, non-null.
	/// @since 2.2
	pub fn get_message(th: &java::lang::Throwable) -> java::lang::String {
		if th == null {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		/* final */ let cls_name: String = ClassUtils::get_short_class_name(th, null);
		return cls_name + ": " + StringUtils::default_string(&th.getMessage());
	}

	/// Walks the {@link Throwable} to obtain its root cause.
	/// <p>This method walks through the exception chain until the last element,
	/// the root cause of the chain, using {@link Throwable#getCause()}, and
	/// returns that exception.</p>
	/// <p>This method handles recursive cause chains that might
	/// otherwise cause infinite loops. The cause chain is processed until
	/// the end, or until the next item in the chain is already
	/// processed. If we detect a loop, then return the element before the loop.</p>
	/// @param throwable  the throwable to get the root cause for, may be null.
	/// @return the root cause of the {@link Throwable},
	/// {@code null} if null throwable input.
	pub fn get_root_cause(throwable: &java::lang::Throwable) -> java::lang::Throwable {
		/* final */ let list: List = crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::get_throwable_list(throwable);
		return if list.isEmpty() { null } else { list.get(list.size() - 1) };
	}

	/// Gets a short message summarizing the root cause exception.
	/// <p>
	/// The message returned is of the form
	/// {ClassNameWithoutPackage}: {ThrowableMessage}
	/// </p>
	/// @param throwable  the throwable to get a message for, null returns empty string.
	/// @return the message, non-null.
	/// @since 2.2
	pub fn get_root_cause_message(throwable: &java::lang::Throwable) -> java::lang::String {
		/* final */ let root: Throwable = crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::get_root_cause(throwable);
		return crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::get_message(if root == null { throwable } else { root });
	}

	/// Gets a compact stack trace for the root cause of the supplied
	/// {@link Throwable}.
	/// <p>The output of this method is consistent across JDK versions.
	/// It consists of the root exception followed by each of its wrapping
	/// exceptions separated by '[wrapped]'. Note that this is the opposite
	/// order to the JDK1.4 display.</p>
	/// @param throwable  the throwable to examine, may be null.
	/// @return an array of stack trace frames, never null.
	/// @since 2.0
	pub fn get_root_cause_stack_trace(throwable: &java::lang::Throwable) -> &[java::lang::String] {
		return crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::get_root_cause_stack_trace_list(throwable).toArray(crate::org::apache::commons::lang3::array_utils::EMPTY_STRING_ARRAY);
	}

	/// Gets a compact stack trace for the root cause of the supplied {@link Throwable}.
	/// <p>
	/// The output of this method is consistent across JDK versions. It consists of the root exception followed by each of
	/// its wrapping exceptions separated by '[wrapped]'. Note that this is the opposite order to the JDK1.4 display.
	/// </p>
	/// @param throwable the throwable to examine, may be null.
	/// @return a list of stack trace frames, never null.
	/// @since 3.13.0
	pub fn get_root_cause_stack_trace_list(throwable: &java::lang::Throwable) -> java::util::List {
		if throwable == null {
			return Collections::emptyList();
		}
		/* final */ let throwables: [Throwable; _] = crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::get_throwables(throwable);
		/* final */ let count: i32 = throwables.length;
		/* final */ let frames: List = ArrayList::new();
		let mut next_trace: List = crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::get_stack_frame_list(throwables[count - 1]);
		{
			let mut i: i32 = count;
			while { i -= 1; i } >= 0 {
				/* final */ let trace: List = next_trace;
				if i != 0 {
					next_trace = crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::get_stack_frame_list(throwables[i - 1]);
					crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::remove_common_frames(trace, next_trace);
				}
				if i == count - 1 {
					frames.add(&throwables[i].toString());
				} else {
					frames.add(crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::WRAPPED_MARKER + throwables[i].toString());
				}
				frames.addAll(trace);
			}
		}
		return frames;
	}

	/// Gets a {@link List} of stack frames, the message
	/// is not included. Only the trace of the specified exception is
	/// returned, any caused by trace is stripped.
	/// <p>This works in most cases and will only fail if the exception
	/// message contains a line that starts with: {@code "<whitespace>at"}.</p>
	/// @param throwable is any throwable.
	/// @return List of stack frames.
	fn get_stack_frame_list(throwable: &java::lang::Throwable) -> java::util::List {
		/* final */ let stack_trace: String = crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::get_stack_trace(throwable);
		/* final */ let linebreak: String = System::lineSeparator();
		/* final */ let frames: StringTokenizer = StringTokenizer::new(stack_trace, linebreak);
		/* final */ let list: List = ArrayList::new();
		let mut trace_started: bool = false;
		while frames.hasMoreTokens() {
			/* final */ let token: String = frames.nextToken();
			// Determine if the line starts with "<whitespace>at"
			/* final */ let at: i32 = token.indexOf("at");
			if at != crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::NOT_FOUND && token.substring(0, at).trim().isEmpty() {
				trace_started = true;
				list.add(token);
			} else if trace_started {
				break;
			}
		}
		return list;
	}

	/// Gets an array where each element is a line from the argument.
	/// <p>The end of line is determined by the value of {@link System#lineSeparator()}.</p>
	/// @param stackTrace  a stack trace String.
	/// @return an array where each element is a line from the argument.
	fn get_stack_frames(stack_trace: &java::lang::String) -> &[java::lang::String] {
		return IterableStringTokenizer::new(stack_trace, &System::lineSeparator()).to_array();
	}

	/// Gets the stack trace associated with the specified
	/// {@link Throwable} object, decomposing it into a list of
	/// stack frames.
	/// <p>
	/// The result of this method vary by JDK version as this method
	/// uses {@link Throwable#printStackTrace(java.io.PrintWriter)}.
	/// </p>
	/// @param throwable  the {@link Throwable} to examine, may be null.
	/// @return an array of strings describing each stack frame, never null.
	pub fn get_stack_frames(throwable: &java::lang::Throwable) -> &[java::lang::String] {
		if throwable == null {
			return crate::org::apache::commons::lang3::array_utils::EMPTY_STRING_ARRAY;
		}
		return crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::get_stack_frames(&crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::get_stack_trace(throwable));
	}

	/// Gets the stack trace from a Throwable as a String, including suppressed and cause exceptions.
	/// <p>
	/// The result of this method vary by JDK version as this method
	/// uses {@link Throwable#printStackTrace(java.io.PrintWriter)}.
	/// </p>
	/// @param throwable  the {@link Throwable} to be examined, may be null.
	/// @return the stack trace as generated by the exception's
	/// {@code printStackTrace(PrintWriter)} method, or an empty String if {@code null} input.
	pub fn get_stack_trace(throwable: &java::lang::Throwable) -> java::lang::String {
		if throwable == null {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		/* final */ let sw: StringWriter = StringWriter::new();
		throwable.printStackTrace(PrintWriter::new(sw, true));
		return sw.toString();
	}

	/// Gets a count of the number of {@link Throwable} objects in the
	/// exception chain.
	/// <p>A throwable without cause will return {@code 1}.
	/// A throwable with one cause will return {@code 2} and so on.
	/// A {@code null} throwable will return {@code 0}.</p>
	/// <p>This method handles recursive cause chains
	/// that might otherwise cause infinite loops. The cause chain is
	/// processed until the end, or until the next item in the
	/// chain is already in the result.</p>
	/// @param throwable  the throwable to inspect, may be null.
	/// @return the count of throwables, zero on null input.
	pub fn get_throwable_count(throwable: &java::lang::Throwable) -> i32 {
		return crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::get_throwable_list(throwable).size();
	}

	/// Gets the list of {@link Throwable} objects in the
	/// exception chain.
	/// <p>A throwable without cause will return a list containing
	/// one element - the input throwable.
	/// A throwable with one cause will return a list containing
	/// two elements. - the input throwable and the cause throwable.
	/// A {@code null} throwable will return a list of size zero.</p>
	/// <p>This method handles recursive cause chains that might
	/// otherwise cause infinite loops. The cause chain is processed until
	/// the end, or until the next item in the chain is already
	/// in the result list.</p>
	/// @param throwable  the throwable to inspect, may be null.
	/// @return the list of throwables, never null.
	/// @since 2.2
	pub fn get_throwable_list(throwable: &mut java::lang::Throwable) -> java::util::List {
		/* final */ let list: List = ArrayList::new();
		while throwable != null && !list.contains(throwable) {
			list.add(throwable);
			throwable = throwable.getCause();
		}
		return list;
	}

	/// Gets the list of {@link Throwable} objects in the
	/// exception chain.
	/// <p>A throwable without cause will return an array containing
	/// one element - the input throwable.
	/// A throwable with one cause will return an array containing
	/// two elements. - the input throwable and the cause throwable.
	/// A {@code null} throwable will return an array of size zero.</p>
	/// <p>This method handles recursive cause chains
	/// that might otherwise cause infinite loops. The cause chain is
	/// processed until the end, or until the next item in the
	/// chain is already in the result array.</p>
	/// @param throwable  the throwable to inspect, may be null.
	/// @return the array of throwables, never null.
	/// @see #getThrowableList(Throwable)
	pub fn get_throwables(throwable: &java::lang::Throwable) -> &[java::lang::Throwable] {
		return crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::get_throwable_list(throwable).toArray(crate::org::apache::commons::lang3::array_utils::EMPTY_THROWABLE_ARRAY);
	}

	/// Tests if the throwable's causal chain have an immediate or wrapped exception
	/// of the given type?
	/// @param chain
	/// The root of a Throwable causal chain.
	/// @param type
	/// The exception type to test.
	/// @return true, if chain is an instance of type or is an
	/// UndeclaredThrowableException wrapping a cause.
	/// @since 3.5
	/// @see #wrapAndThrow(Throwable)
	pub fn has_cause(chain: &mut java::lang::Throwable, r#type: &java::lang::Class) -> bool {
		if java::lang::instance_of::<UndeclaredThrowableException>(chain) {
			chain = chain.getCause();
		}
		return r#type.isInstance(chain);
	}

	/// Worker method for the {@code indexOfType} methods.
	/// @param throwable the throwable to inspect, may be null.
	/// @param type      the type to search for, subclasses match, null returns -1.
	/// @param fromIndex the (zero-based) index of the starting position, negative treated as zero, larger than chain size returns -1.
	/// @param subclass  if {@code true}, compares with {@link Class#isAssignableFrom(Class)}, otherwise compares using references.
	/// @return index of the {@code type} within throwables nested within the specified {@code throwable}.
	fn index_of(throwable: &java::lang::Throwable, r#type: &java::lang::Class, mut from_index: i32, subclass: bool) -> i32 {
		if throwable == null || r#type == null {
			return crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::NOT_FOUND;
		}
		if from_index < 0 {
			from_index = 0;
		}
		/* final */ let throwables: [Throwable; _] = crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::get_throwables(throwable);
		if from_index >= throwables.length {
			return crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::NOT_FOUND;
		}
		if subclass {
			for i in from_index..throwables.length {
				if r#type.isAssignableFrom(&throwables[i].getClass()) {
					return i;
				}
			}
		} else {
			for i in from_index..throwables.length {
				if r#type.equals(&throwables[i].getClass()) {
					return i;
				}
			}
		}
		return crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::NOT_FOUND;
	}

	/// Returns the (zero-based) index of the first {@link Throwable}
	/// that matches the specified class (exactly) in the exception chain.
	/// Subclasses of the specified class do not match - see
	/// {@link #indexOfType(Throwable, Class)} for the opposite.
	/// <p>A {@code null} throwable returns {@code -1}.
	/// A {@code null} type returns {@code -1}.
	/// No match in the chain returns {@code -1}.</p>
	/// @param throwable  the throwable to inspect, may be null.
	/// @param clazz  the class to search for, subclasses do not match, null returns -1.
	/// @return the index into the throwable chain, -1 if no match or null input.
	pub fn index_of_throwable(throwable: &java::lang::Throwable, clazz: &java::lang::Class) -> i32 {
		return crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::index_of(throwable, clazz, 0, false);
	}

	/// Returns the (zero-based) index of the first {@link Throwable} that matches the specified type in the exception chain from a specified index. Subclasses
	/// of the specified class do not match - see {@link #indexOfType(Throwable, Class, int)} for the opposite.
	/// <p>
	/// A {@code null} throwable returns {@code -1}. A {@code null} type returns {@code -1}. No match in the chain returns {@code -1}. A negative start index is
	/// treated as zero. A start index greater than the number of throwables returns {@code -1}.
	/// </p>
	/// @param throwable the throwable to inspect, may be null.
	/// @param clazz     the class to search for, subclasses do not match, null returns -1.
	/// @param fromIndex the (zero-based) index of the starting position, negative treated as zero, larger than chain size returns -1.
	/// @return the index into the throwable chain, -1 if no match or null input.
	pub fn index_of_throwable(throwable: &java::lang::Throwable, clazz: &java::lang::Class, from_index: i32) -> i32 {
		return crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::index_of(throwable, clazz, from_index, false);
	}

	/// Returns the (zero-based) index of the first {@link Throwable}
	/// that matches the specified class or subclass in the exception chain.
	/// Subclasses of the specified class do match - see
	/// {@link #indexOfThrowable(Throwable, Class)} for the opposite.
	/// <p>A {@code null} throwable returns {@code -1}.
	/// A {@code null} type returns {@code -1}.
	/// No match in the chain returns {@code -1}.</p>
	/// @param throwable  the throwable to inspect, may be null.
	/// @param type  the type to search for, subclasses match, null returns -1.
	/// @return the index into the throwable chain, -1 if no match or null input.
	/// @since 2.1
	pub fn index_of_type(throwable: &java::lang::Throwable, r#type: &java::lang::Class) -> i32 {
		return crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::index_of(throwable, r#type, 0, true);
	}

	/// Returns the (zero-based) index of the first {@link Throwable} that matches the specified type in the exception chain from a specified index. Subclasses
	/// of the specified class do match - see {@link #indexOfThrowable(Throwable, Class)} for the opposite.
	/// <p>
	/// A {@code null} throwable returns {@code -1}. A {@code null} type returns {@code -1}. No match in the chain returns {@code -1}. A negative start index is
	/// treated as zero. A start index greater than the number of throwables returns {@code -1}.
	/// </p>
	/// @param throwable the throwable to inspect, may be null.
	/// @param type      the type to search for, subclasses match, null returns -1.
	/// @param fromIndex the (zero-based) index of the starting position, negative treated as zero, larger than chain size returns -1.
	/// @return the index into the throwable chain, -1 if no match or null input.
	/// @since 2.1
	pub fn index_of_type(throwable: &java::lang::Throwable, r#type: &java::lang::Class, from_index: i32) -> i32 {
		return crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::index_of(throwable, r#type, from_index, true);
	}

	/// Checks if a throwable represents a checked exception
	/// @param throwable
	/// The throwable to check.
	/// @return True if the given Throwable is a checked exception.
	/// @since 3.13.0
	pub fn is_checked(throwable: &java::lang::Throwable) -> bool {
		return throwable != null && !(java::lang::instance_of::<Error>(throwable)) && !(java::lang::instance_of::<RuntimeException>(throwable));
	}

	/// Checks if a throwable represents an unchecked exception
	/// @param throwable
	/// The throwable to check.
	/// @return True if the given Throwable is an unchecked exception.
	/// @since 3.13.0
	pub fn is_unchecked(throwable: &java::lang::Throwable) -> bool {
		return throwable != null && (java::lang::instance_of::<Error>(throwable) || java::lang::instance_of::<RuntimeException>(throwable));
	}

	/// Prints a compact stack trace for the root cause of a throwable
	/// to {@code System.err}.
	/// <p>
	/// The compact stack trace starts with the root cause and prints
	/// stack frames up to the place where it was caught and wrapped.
	/// Then it prints the wrapped exception and continues with stack frames
	/// until the wrapper exception is caught and wrapped again, etc.
	/// </p>
	/// <p>
	/// The output of this method is consistent across JDK versions.
	/// </p>
	/// <p>
	/// The method is equivalent to {@code printStackTrace} for throwables
	/// that don't have nested causes.
	/// </p>
	/// @param throwable  the throwable to output.
	/// @since 2.0
	pub fn print_root_cause_stack_trace(throwable: &java::lang::Throwable) {
		crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::print_root_cause_stack_trace(throwable, System::err);
	}

	/// Prints a compact stack trace for the root cause of a throwable.
	/// <p>The compact stack trace starts with the root cause and prints
	/// stack frames up to the place where it was caught and wrapped.
	/// Then it prints the wrapped exception and continues with stack frames
	/// until the wrapper exception is caught and wrapped again, etc.</p>
	/// <p>The output of this method is consistent across JDK versions.
	/// Note that this is the opposite order to the JDK1.4 display.</p>
	/// <p>The method is equivalent to {@code printStackTrace} for throwables
	/// that don't have nested causes.</p>
	/// @param throwable  the throwable to output, may be null.
	/// @param printStream  the stream to output to, may not be null.
	/// @throws NullPointerException if the printStream is {@code null}.
	/// @since 2.0
	pub fn print_root_cause_stack_trace(throwable: &java::lang::Throwable, print_stream: &java::io::PrintStream) {
		if throwable == null {
			return;
		}
		Objects::requireNonNull(print_stream, "printStream");
		crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::get_root_cause_stack_trace_list(throwable).forEach(printStream::println);
		print_stream.flush();
	}

	/// Prints a compact stack trace for the root cause of a throwable.
	/// <p>The compact stack trace starts with the root cause and prints
	/// stack frames up to the place where it was caught and wrapped.
	/// Then it prints the wrapped exception and continues with stack frames
	/// until the wrapper exception is caught and wrapped again, etc.</p>
	/// <p>The output of this method is consistent across JDK versions.
	/// Note that this is the opposite order to the JDK1.4 display.</p>
	/// <p>The method is equivalent to {@code printStackTrace} for throwables
	/// that don't have nested causes.</p>
	/// @param throwable  the throwable to output, may be null.
	/// @param printWriter  the writer to output to, may not be null.
	/// @throws NullPointerException if the printWriter is {@code null}.
	/// @since 2.0
	pub fn print_root_cause_stack_trace(throwable: &java::lang::Throwable, print_writer: &java::io::PrintWriter) {
		if throwable == null {
			return;
		}
		Objects::requireNonNull(print_writer, "printWriter");
		crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::get_root_cause_stack_trace_list(throwable).forEach(printWriter::println);
		print_writer.flush();
	}

	/// Removes common frames from the cause trace given the two stack traces.
	/// @param causeFrames  stack trace of a cause throwable.
	/// @param wrapperFrames  stack trace of a wrapper throwable.
	/// @throws NullPointerException if either argument is null.
	/// @since 2.0
	pub fn remove_common_frames(cause_frames: &java::util::List, wrapper_frames: &java::util::List) {
		Objects::requireNonNull(cause_frames, "causeFrames");
		Objects::requireNonNull(wrapper_frames, "wrapperFrames");
		let mut cause_frame_index: i32 = cause_frames.size() - 1;
		let mut wrapper_frame_index: i32 = wrapper_frames.size() - 1;
		while cause_frame_index >= 0 && wrapper_frame_index >= 0 {
			// Remove the frame from the cause trace if it is the same
			// as in the wrapper trace
			/* final */ let cause_frame: String = cause_frames.get(cause_frame_index);
			/* final */ let wrapper_frame: String = wrapper_frames.get(wrapper_frame_index);
			if cause_frame.equals(wrapper_frame) {
				cause_frames.remove(cause_frame_index);
			}
			cause_frame_index -= 1;
			wrapper_frame_index -= 1;
		}
	}

	/// Throws the given (usually checked) exception without adding the exception to the throws
	/// clause of the calling method. This method prevents throws clause
	/// inflation and reduces the clutter of "Caused by" exceptions in the
	/// stack trace.
	/// <p>
	/// The use of this technique may be controversial, but useful.
	/// </p>
	/// <pre>
	/// // There is no throws clause in the method signature.
	/// public int propagateExample() {
	/// try {
	/// // throws SomeCheckedException.
	/// return invocation();
	/// } catch (SomeCheckedException e) {
	/// // Propagates a checked exception and compiles to return an int.
	/// return ExceptionUtils.rethrow(e);
	/// }
	/// }
	/// </pre>
	/// <p>
	/// This is an alternative to the more conservative approach of wrapping the
	/// checked exception in a RuntimeException:
	/// </p>
	/// <pre>
	/// // There is no throws clause in the method signature.
	/// public int wrapExample() {
	/// try {
	/// // throws IOException.
	/// return invocation();
	/// } catch (Error e) {
	/// throw e;
	/// } catch (RuntimeException e) {
	/// // Throws an unchecked exception.
	/// throw e;
	/// } catch (Exception e) {
	/// // wraps a checked exception.
	/// throw new UndeclaredThrowableException(e);
	/// }
	/// }
	/// </pre>
	/// <p>
	/// One downside to using this approach is that the Java compiler will not
	/// allow invoking code to specify a checked exception in a catch clause
	/// unless there is some code path within the try block that has invoked a
	/// method declared with that checked exception. If the invoking site wishes
	/// to catch the shaded checked exception, it must either invoke the shaded
	/// code through a method re-declaring the desired checked exception, or
	/// catch Exception and use the {@code instanceof} operator. Either of these
	/// techniques are required when interacting with non-Java JVM code such as
	/// Jython, Scala, or Groovy, since these languages do not consider any
	/// exceptions as checked.
	/// </p>
	/// @param throwable
	/// The throwable to rethrow.
	/// @param <T> The type of the return value.
	/// @return Never actually returns, this generic type matches any type
	/// which the calling site requires. "Returning" the results of this
	/// method, as done in the propagateExample above, will satisfy the
	/// Java compiler requirement that all code paths return a value.
	/// @since 3.5
	/// @see #wrapAndThrow(Throwable)
	pub fn rethrow<T>(throwable: &java::lang::Throwable) -> T {
		// claim that the typeErasure invocation throws a RuntimeException
		return ExceptionUtils<T, RuntimeException>::erase_type(throwable)?;
	}

	/// Streams causes of a Throwable.
	/// <p>
	/// A throwable without cause will return a stream containing one element - the input throwable. A throwable with one cause
	/// will return a stream containing two elements. - the input throwable and the cause throwable. A {@code null} throwable
	/// will return a stream of count zero.
	/// </p>
	/// <p>
	/// This method handles recursive cause chains that might otherwise cause infinite loops. The cause chain is
	/// processed until the end, or until the next item in the chain is already in the result.
	/// </p>
	/// @param throwable The Throwable to traverse.
	/// @return A new Stream of Throwable causes.
	/// @since 3.13.0
	pub fn stream(throwable: &java::lang::Throwable) -> java::util::stream::Stream {
		// No point building a custom Iterable as it would keep track of visited elements to avoid infinite loops
		return crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::get_throwable_list(throwable).stream();
	}

	/// Worker method for the {@code throwableOfType} methods.
	/// @param <T> the type of Throwable you are searching.
	/// @param throwable  the throwable to inspect, may be null.
	/// @param type  the type to search, subclasses match, null returns null.
	/// @param fromIndex  the (zero-based) index of the starting position,
	/// negative treated as zero, larger than chain size returns null.
	/// @param subclass if {@code true}, compares with {@link Class#isAssignableFrom(Class)}, otherwise compares
	/// using references.
	/// @return throwable of the {@code type} within throwables nested within the specified {@code throwable}.
	fn throwable_of<T: java::lang::Throwable>(throwable: &java::lang::Throwable, r#type: &java::lang::Class, mut from_index: i32, subclass: bool) -> T {
		if throwable == null || r#type == null {
			unimplemented!();
		}
		if from_index < 0 {
			from_index = 0;
		}
		/* final */ let throwables: [Throwable; _] = crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::get_throwables(throwable);
		if from_index >= throwables.length {
			unimplemented!();
		}
		if subclass {
			for i in from_index..throwables.length {
				if r#type.isAssignableFrom(&throwables[i].getClass()) {
					return r#type.cast(throwables[i]);
				}
			}
		} else {
			for i in from_index..throwables.length {
				if r#type.equals(&throwables[i].getClass()) {
					return r#type.cast(throwables[i]);
				}
			}
		}
		unimplemented!();
	}

	/// Returns the first {@link Throwable}
	/// that matches the specified class (exactly) in the exception chain.
	/// Subclasses of the specified class do not match - see
	/// {@link #throwableOfType(Throwable, Class)} for the opposite.
	/// <p>A {@code null} throwable returns {@code null}.
	/// A {@code null} type returns {@code null}.
	/// No match in the chain returns {@code null}.</p>
	/// @param <T> the type of Throwable you are searching.
	/// @param throwable  the throwable to inspect, may be null.
	/// @param clazz  the class to search for, subclasses do not match, null returns null.
	/// @return the first matching throwable from the throwable chain, null if no match or null input.
	/// @since 3.10
	pub fn throwable_of_throwable<T: java::lang::Throwable>(throwable: &java::lang::Throwable, clazz: &java::lang::Class) -> T {
		return crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::throwable_of(throwable, clazz, 0, false);
	}

	/// Returns the first {@link Throwable} that matches the specified type in the exception chain from a specified index. Subclasses of the specified class do
	/// not match - see {@link #throwableOfType(Throwable, Class, int)} for the opposite.
	/// <p>
	/// A {@code null} throwable returns {@code null}. A {@code null} type returns {@code null}. No match in the chain returns {@code null}. A negative start
	/// index is treated as zero. A start index greater than the number of throwables returns {@code null}.
	/// </p>
	/// @param <T>       the type of Throwable you are searching.
	/// @param throwable the throwable to inspect, may be null.
	/// @param clazz     the class to search for, subclasses do not match, null returns null.
	/// @param fromIndex the (zero-based) index of the starting position, negative treated as zero, larger than chain size returns null.
	/// @return the first matching throwable from the throwable chain, null if no match or null input.
	/// @since 3.10
	pub fn throwable_of_throwable<T: java::lang::Throwable>(throwable: &java::lang::Throwable, clazz: &java::lang::Class, from_index: i32) -> T {
		return crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::throwable_of(throwable, clazz, from_index, false);
	}

	/// Returns the throwable of the first {@link Throwable}
	/// that matches the specified class or subclass in the exception chain.
	/// Subclasses of the specified class do match - see
	/// {@link #throwableOfThrowable(Throwable, Class)} for the opposite.
	/// <p>A {@code null} throwable returns {@code null}.
	/// A {@code null} type returns {@code null}.
	/// No match in the chain returns {@code null}.</p>
	/// @param <T> the type of Throwable you are searching.
	/// @param throwable  the throwable to inspect, may be null.
	/// @param type  the type to search for, subclasses match, null returns null.
	/// @return the first matching throwable from the throwable chain, null if no match or null input.
	/// @since 3.10
	pub fn throwable_of_type<T: java::lang::Throwable>(throwable: &java::lang::Throwable, r#type: &java::lang::Class) -> T {
		return crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::throwable_of(throwable, r#type, 0, true);
	}

	/// Returns the first {@link Throwable} that matches the specified type in the exception chain from a specified index. Subclasses of the specified class do
	/// match - see {@link #throwableOfThrowable(Throwable, Class)} for the opposite.
	/// <p>
	/// A {@code null} throwable returns {@code null}. A {@code null} type returns {@code null}. No match in the chain returns {@code null}. A negative start
	/// index is treated as zero. A start index greater than the number of throwables returns {@code null}.
	/// </p>
	/// @param <T>       the type of Throwable you are searching.
	/// @param throwable the throwable to inspect, may be null.
	/// @param type      the type to search for, subclasses match, null returns null.
	/// @param fromIndex the (zero-based) index of the starting position, negative treated as zero, larger than chain size returns null.
	/// @return the first matching throwable from the throwable chain, null if no match or null input.
	/// @since 3.10
	pub fn throwable_of_type<T: java::lang::Throwable>(throwable: &java::lang::Throwable, r#type: &java::lang::Class, from_index: i32) -> T {
		return crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::throwable_of(throwable, r#type, from_index, true);
	}

	/// Tests whether the specified {@link Throwable} is unchecked and throws it if so.
	/// @param <T> The Throwable type.
	/// @param throwable the throwable to test and throw or return.
	/// @return the given throwable.
	/// @since 3.13.0
	/// @deprecated Use {@link #throwUnchecked(Throwable)}.
	pub fn throw_unchecked<T>(throwable: T) -> T {
		if java::lang::instance_of::<RuntimeException>(throwable) {
			return Err(throwable as RuntimeException);
		}
		if java::lang::instance_of::<Error>(throwable) {
			return Err(throwable as Error);
		}
		return throwable;
	}

	/// Tests whether the specified {@link Throwable} is unchecked and throws it if so.
	/// @param <T> The Throwable type.
	/// @param throwable the throwable to test and throw or return.
	/// @return the given throwable.
	/// @since 3.14.0
	pub fn throw_unchecked<T: java::lang::Throwable>(throwable: T) -> T {
		if crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::is_unchecked(throwable) {
			return Err(crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::as_runtime_exception(throwable)?);
		}
		return throwable;
	}

	/// Throws a checked exception without adding the exception to the throws
	/// clause of the calling method. For checked exceptions, this method throws
	/// an UndeclaredThrowableException wrapping the checked exception. For
	/// Errors and RuntimeExceptions, the original exception is rethrown.
	/// <p>
	/// The downside to using this approach is that invoking code which needs to
	/// handle specific checked exceptions must sniff up the exception chain to
	/// determine if the caught exception was caused by the checked exception.
	/// </p>
	/// @param throwable
	/// The throwable to rethrow.
	/// @param <R> The type of the returned value.
	/// @return Never actually returned, this generic type matches any type
	/// which the calling site requires. "Returning" the results of this
	/// method will satisfy the Java compiler requirement that all code
	/// paths return a value.
	/// @since 3.5
	/// @see #asRuntimeException(Throwable)
	/// @see #hasCause(Throwable, Class)
	pub fn wrap_and_throw<R>(throwable: &java::lang::Throwable) -> R {
		return Err(UndeclaredThrowableException::new(&crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils::throw_unchecked(throwable)?));
	}

	pub fn new() -> crate::org::apache::commons::lang3::exception::exception_utils::ExceptionUtils {
		let mut self_ = ExceptionUtils;
	// empty
		self_
	}
}

static CAUSE_METHOD_NAMES: &[java::lang::String] = &["getCause", "getNextException", "getTargetException", "getException", "getSourceException", "getRootCause", "getCausedByException", "getNested", "getLinkedException", "getNestedException", "getLinkedCause", "getThrowable"];