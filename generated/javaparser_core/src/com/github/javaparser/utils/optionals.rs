use java::util::Optional;
use java::util::function::Supplier;

/// Utility methods for {@link Optional}, backporting Java 9+ operations to Java 8.
/// <p>This class emulates {@code Optional.or()} chaining from Java 9+, allowing
/// lazy evaluation of alternative Optional values.
/// <p><b>Migration notice:</b> Remove this class when upgrading to Java 11+.
/// Replace {@code Optionals.or()} calls with native {@code Optional.or()} chaining.
/// @since 3.28.0
pub struct Optionals;

impl Optionals {
	fn new() /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::utils::optionals::Optionals {
		let mut self_ = Optionals;

		return Err(AssertionError::new("Optionals is a utility class and should not be instantiated"));
		self_
	}

	/// Returns the first present Optional from the given suppliers.
	/// <p>Emulates Java 9+ {@code Optional.or()} chaining with varargs support:
	/// <pre>{@code
	/// // Java 9+
	/// Optional<T> result = opt1.or(() -> opt2).or(() -> opt3);
	/// // Java 8 with Optionals
	/// Optional<T> result = Optionals.or(() -> opt1, () -> opt2, () -> opt3);
	/// }</pre>
	/// <p>Suppliers are evaluated lazily with short-circuit evaluation.
	/// @param <T> the type of the value
	/// @param suppliers suppliers of Optionals to evaluate in order
	/// @return the first present Optional, or empty if all are empty
	pub fn or<T>(suppliers: &[java::util::function::Supplier]) -> java::util::Optional {
		for supplier in suppliers {
			let result: Optional = supplier.get();
			if result.isPresent() {
				return result;
			}
		}
		return Optional::empty();
	}
}