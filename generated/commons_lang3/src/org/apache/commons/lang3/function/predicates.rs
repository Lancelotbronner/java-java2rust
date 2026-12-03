use java::util::function::Predicate;

/// Factory for {@link Predicate}.
/// @since 3.18.0
pub struct Predicates;

impl Predicates {
	/// Gets the Predicate singleton that always returns false.
	/// @param <T> the type of the input to the predicate.
	/// @return the Predicate singleton.
	pub fn false_predicate<T>() -> java::util::function::Predicate {
		return crate::org::apache::commons::lang3::function::predicates::FALSE as Predicate;
	}

	/// Gets the Predicate singleton that always returns true.
	/// @param <T> the type of the input to the predicate.
	/// @return the Predicate singleton.
	pub fn true_predicate<T>() -> java::util::function::Predicate {
		return crate::org::apache::commons::lang3::function::predicates::TRUE as Predicate;
	}

	fn new() -> crate::org::apache::commons::lang3::function::predicates::Predicates {
		let mut self_ = Predicates;
	// empty
		self_
	}
}

static TRUE: java::util::function::Predicate = |t| true;

static FALSE: java::util::function::Predicate = |t| false;