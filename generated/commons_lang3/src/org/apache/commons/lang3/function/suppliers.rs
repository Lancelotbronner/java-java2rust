use java::util::function::Supplier;

/// Helps use {@link Supplier}.
/// @since 3.13.0
pub struct Suppliers;

impl Suppliers {
	static NUL: /* Java */ java::util::function::Supplier /**/ = || null;

	/// Null-safe call to {@link Supplier#get()}.
	/// @param <T> the type of results supplied by this supplier.
	/// @param supplier the supplier or null.
	/// @return Result of {@link Supplier#get()} or null.
	pub fn get<T>(supplier: &/* Java */ java::util::function::Supplier /**/) -> T {
		return if supplier == null { null } else { supplier.get() };
	}

	/// Gets the singleton supplier that always returns null.
	/// <p>
	/// This supplier never throws an exception.
	/// </p>
	/// @param <T> Supplied type.
	/// @return The NUL singleton.
	/// @since 3.14.0
	pub fn nul<T>() -> /* Java */ java::util::function::Supplier /**/ {
		return self.NUL;
	}

	pub fn new() -> org::apache::commons::lang3::function::suppliers::Suppliers {// empty
	}
}