use java::util::function::Predicate;

/// Factory for {@link Predicate}.
/// @since 3.18.0
pub struct Predicates;

impl Predicates {
	static TRUE: /* Java */ java::util::function::Predicate /**/ = |t| true;

	static FALSE: /* Java */ java::util::function::Predicate /**/ = |t| false;

	/// Gets the Predicate singleton that always returns false.
	/// @param <T> the type of the input to the predicate.
	/// @return the Predicate singleton.
	pub fn false_predicate<T>() -> /* Java */ java::util::function::Predicate /**/ {
		return self.FALSE as Predicate<T>;
	}

	/// Gets the Predicate singleton that always returns true.
	/// @param <T> the type of the input to the predicate.
	/// @return the Predicate singleton.
	pub fn true_predicate<T>() -> /* Java */ java::util::function::Predicate /**/ {
		return self.TRUE as Predicate<T>;
	}

	fn new() -> org::apache::commons::lang3::function::predicates::Predicates {// empty
	}
}