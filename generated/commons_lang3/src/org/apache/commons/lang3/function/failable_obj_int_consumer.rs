use java::util::function::ObjIntConsumer;

/// A functional interface like {@link ObjIntConsumer} that declares a {@link Throwable}.
/// @param <T> the type of the object argument to the operation.
/// @param <E> The kind of thrown exception or error.
/// @since 3.11
pub trait FailableObjIntConsumer<T, E: /* Java */ java::lang::Throwable /**/> {
	/// Gets the NOP singleton.
	/// @param <T> the type of the object argument to the operation.
	/// @param <E> The kind of thrown exception or error.
	/// @return The NOP singleton.
	fn nop<T, E: /* Java */ java::lang::Throwable /**/>() -> org::apache::commons::lang3::function::failable_obj_int_consumer::FailableObjIntConsumer {
		return self.NOP;
	}

	/// Accepts the given arguments.
	/// @param object the object parameter for the consumable to accept.
	/// @param value the int parameter for the consumable to accept.
	/// @throws E Thrown when the consumer fails.
	fn accept(&self, object: T, value: i32) /* thrown(E) */;
}