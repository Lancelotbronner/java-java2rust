use java::util::function::Predicate;

/// Factory for {@link Predicate}.
/// @since 3.18.0
pub struct Predicates;

impl Predicates {
	/// Gets the Predicate singleton that always returns false.
	/// @param <T> the type of the input to the predicate.
	/// @return the Predicate singleton.
	pub fn false_predicate<T>() -> java::util::function::Predicate {
		return self.FALSE as Predicate<T>;
	}

	/// Gets the Predicate singleton that always returns true.
	/// @param <T> the type of the input to the predicate.
	/// @return the Predicate singleton.
	pub fn true_predicate<T>() -> java::util::function::Predicate {
		return self.TRUE as Predicate<T>;
	}

	fn new() -> crate::org::apache::commons::lang3::function::predicates::Predicates {// empty
	}
}

static TRUE: java::util::function::Predicate = |t| true;

static FALSE: java::util::function::Predicate = |t| false;