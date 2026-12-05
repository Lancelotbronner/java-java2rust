use crate::org::apache::commons::lang3::function::*;
use java::lang::*;
use java::util::Objects;
use java::util::function::DoublePredicate;

/// A functional interface like {@link DoublePredicate} that declares a {@link Throwable}.
/// @param <E> The kind of thrown exception or error.
/// @since 3.11
pub trait FailableDoublePredicate<E: Throwable> {
	/// Gets the FALSE singleton.
	/// @param <E> The kind of thrown exception or error.
	/// @return The NOP singleton.
	fn false_predicate<E: Throwable>() -> FailableDoublePredicate {
		return self.FALSE;
	}

	/// Gets the TRUE singleton.
	/// @param <E> The kind of thrown exception or error.
	/// @return The NOP singleton.
	fn true_predicate<E: Throwable>() -> FailableDoublePredicate {
		return self.TRUE;
	}

	/// Returns a composed {@link FailableDoublePredicate} like {@link DoublePredicate#and(DoublePredicate)}.
	/// @param other a predicate that will be logically-ANDed with this predicate.
	/// @return a composed {@link FailableDoublePredicate} like {@link DoublePredicate#and(DoublePredicate)}.
	/// @throws NullPointerException if other is null
	fn and(&self, other: &FailableDoublePredicate) -> FailableDoublePredicate {
		Objects::requireNonNull(other);
		return |t| self.test(t) && other.test(t);
	}

	/// Returns a predicate that negates this predicate.
	/// @return a predicate that negates this predicate.
	fn negate(&self) -> FailableDoublePredicate {
		return |t| !self.test(t);
	}

	/// Returns a composed {@link FailableDoublePredicate} like {@link DoublePredicate#and(DoublePredicate)}.
	/// @param other a predicate that will be logically-ORed with this predicate.
	/// @return a composed {@link FailableDoublePredicate} like {@link DoublePredicate#and(DoublePredicate)}.
	/// @throws NullPointerException if other is null
	fn or(&self, other: &FailableDoublePredicate) -> FailableDoublePredicate {
		Objects::requireNonNull(other);
		return |t| self.test(t) || other.test(t);
	}

	/// Tests the predicate.
	/// @param value the parameter for the predicate to accept.
	/// @return {@code true} if the input argument matches the predicate, {@code false} otherwise.
	/// @throws E Thrown when the consumer fails.
	fn test(&self, value: f64) -> bool;
}