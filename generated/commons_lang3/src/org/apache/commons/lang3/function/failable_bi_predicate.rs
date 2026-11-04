use java::util::Objects;
use java::util::function::BiPredicate;

/// A functional interface like {@link BiPredicate} that declares a {@link Throwable}.
/// @param <T> Predicate type 1.
/// @param <U> Predicate type 2.
/// @param <E> The kind of thrown exception or error.
/// @since 3.11
pub trait FailableBiPredicate<T, U, E: java::lang::Throwable> {
	/// Gets the FALSE singleton.
	/// @param <T> Consumed type 1.
	/// @param <U> Consumed type 2.
	/// @param <E> The kind of thrown exception or error.
	/// @return The NOP singleton.
	fn false_predicate<T, U, E: java::lang::Throwable>() -> crate::org::apache::commons::lang3::function::failable_bi_predicate::FailableBiPredicate {
		return self.FALSE;
	}

	/// Gets the TRUE singleton.
	/// @param <T> Consumed type 1.
	/// @param <U> Consumed type 2.
	/// @param <E> The kind of thrown exception or error.
	/// @return The NOP singleton.
	fn true_predicate<T, U, E: java::lang::Throwable>() -> crate::org::apache::commons::lang3::function::failable_bi_predicate::FailableBiPredicate {
		return self.TRUE;
	}

	/// Returns a composed {@link FailableBiPredicate} like {@link BiPredicate#and(BiPredicate)}.
	/// @param other a predicate that will be logically-ANDed with this predicate.
	/// @return a composed {@link FailableBiPredicate} like {@link BiPredicate#and(BiPredicate)}.
	/// @throws NullPointerException if other is null
	fn and(&self, other: &crate::org::apache::commons::lang3::function::failable_bi_predicate::FailableBiPredicate) -> crate::org::apache::commons::lang3::function::failable_bi_predicate::FailableBiPredicate {
		Objects::requireNonNull(other);
		return |/* final */ t: &T, /* final */ u: &U| self.test(t, u) && other.test(t, u);
	}

	/// Returns a predicate that negates this predicate.
	/// @return a predicate that negates this predicate.
	fn negate(&self) -> crate::org::apache::commons::lang3::function::failable_bi_predicate::FailableBiPredicate {
		return |/* final */ t: &T, /* final */ u: &U| !self.test(t, u);
	}

	/// Returns a composed {@link FailableBiPredicate} like {@link BiPredicate#and(BiPredicate)}.
	/// @param other a predicate that will be logically-ORed with this predicate.
	/// @return a composed {@link FailableBiPredicate} like {@link BiPredicate#and(BiPredicate)}.
	/// @throws NullPointerException if other is null
	fn or(&self, other: &crate::org::apache::commons::lang3::function::failable_bi_predicate::FailableBiPredicate) -> crate::org::apache::commons::lang3::function::failable_bi_predicate::FailableBiPredicate {
		Objects::requireNonNull(other);
		return |/* final */ t: &T, /* final */ u: &U| self.test(t, u) || other.test(t, u);
	}

	/// Tests the predicate.
	/// @param object1 the first object to test the predicate on
	/// @param object2 the second object to test the predicate on
	/// @return the predicate's evaluation
	/// @throws E Thrown when this predicate fails.
	fn test(&self, object1: T, object2: U) -> bool;
}