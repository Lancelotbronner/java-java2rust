use java::util::Objects;
use java::util::function::Predicate;

/// A functional interface like {@link Predicate} that declares a {@link Throwable}.
/// @param <T> Predicate type.
/// @param <E> The kind of thrown exception or error.
/// @since 3.11
pub trait FailablePredicate<T, E: java::lang::Throwable> {
	/// Gets the FALSE singleton.
	/// @param <T> Predicate type.
	/// @param <E> The kind of thrown exception or error.
	/// @return The NOP singleton.
	fn false_predicate<T, E: java::lang::Throwable>() -> crate::org::apache::commons::lang3::function::failable_predicate::FailablePredicate {
		return self.FALSE;
	}

	/// Gets the TRUE singleton.
	/// @param <T> Predicate type.
	/// @param <E> The kind of thrown exception or error.
	/// @return The NOP singleton.
	fn true_predicate<T, E: java::lang::Throwable>() -> crate::org::apache::commons::lang3::function::failable_predicate::FailablePredicate {
		return self.TRUE;
	}

	/// Returns a composed {@link FailablePredicate} like {@link Predicate#and(Predicate)}.
	/// @param other a predicate that will be logically-ANDed with this predicate.
	/// @return a composed {@link FailablePredicate} like {@link Predicate#and(Predicate)}.
	/// @throws NullPointerException if other is null
	fn and(&self, other: &crate::org::apache::commons::lang3::function::failable_predicate::FailablePredicate) -> crate::org::apache::commons::lang3::function::failable_predicate::FailablePredicate {
		Objects::requireNonNull(other);
		return |t| self.test(t) && other.test(t);
	}

	/// Returns a predicate that negates this predicate.
	/// @return a predicate that negates this predicate.
	fn negate(&self) -> crate::org::apache::commons::lang3::function::failable_predicate::FailablePredicate {
		return |t| !self.test(t);
	}

	/// Returns a composed {@link FailablePredicate} like {@link Predicate#and(Predicate)}.
	/// @param other a predicate that will be logically-ORed with this predicate.
	/// @return a composed {@link FailablePredicate} like {@link Predicate#and(Predicate)}.
	/// @throws NullPointerException if other is null
	fn or(&self, other: &crate::org::apache::commons::lang3::function::failable_predicate::FailablePredicate) -> crate::org::apache::commons::lang3::function::failable_predicate::FailablePredicate {
		Objects::requireNonNull(other);
		return |t| self.test(t) || other.test(t);
	}

	/// Tests the predicate.
	/// @param object the object to test the predicate on
	/// @return the predicate's evaluation
	/// @throws E if the predicate fails
	fn test(&self, object: T) -> bool;
}