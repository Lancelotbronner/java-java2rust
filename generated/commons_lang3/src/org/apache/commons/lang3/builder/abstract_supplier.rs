use crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier;

/// Abstracts supplying an instance of {@code T}. Use to implement the builder pattern.
/// @param <T> The type of results supplied by this supplier.
/// @param <B> the type of builder.
/// @param <E> The kind of thrown exception or error.
/// @since 3.14.0
pub struct AbstractSupplier<T, B, E: java::lang::Throwable>;

impl<T, B, E: java::lang::Throwable> AbstractSupplier {
	pub fn new() -> crate::org::apache::commons::lang3::builder::abstract_supplier::AbstractSupplier {
		let mut self_ = AbstractSupplier;
	// empty
		self_
	}

	/// Returns this instance typed as the subclass type {@code B}.
	/// <p>
	/// This is the same as the expression:
	/// </p>
	/// <pre>
	/// (B) this
	/// </pre>
	/// @return {@code this} instance typed as the subclass type {@code B}.
	fn as_this(&self) -> B {
		return self as B;
	}
}

impl<T, B, E: java::lang::Throwable> crate::org::apache::commons::lang3::function::failable_supplier::FailableSupplier for AbstractSupplier<T, B, E> {}