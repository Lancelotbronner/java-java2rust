use java::util::function::ObjDoubleConsumer;

/// A functional interface like {@link ObjDoubleConsumer} that declares a {@link Throwable}.
/// @param <T> the type of the object argument to the operation.
/// @param <E> The kind of thrown exception or error.
/// @since 3.11
pub trait FailableObjDoubleConsumer<T, E: /* Java */ java::lang::Throwable /**/> {
	/// Gets the NOP singleton.
	/// @param <T> the type of the object argument to the operation.
	/// @param <E> The kind of thrown exception or error.
	/// @return The NOP singleton.
	fn nop<T, E: /* Java */ java::lang::Throwable /**/>() -> org::apache::commons::lang3::function::failable_obj_double_consumer::FailableObjDoubleConsumer {
		return self.NOP;
	}

	/// Accepts the given arguments.
	/// @param object the object parameter for the consumable to accept.
	/// @param value the double parameter for the consumable to accept.
	/// @throws E Thrown when the consumer fails.
	fn accept(&self, object: T, value: f64) /* thrown(E) */;
}