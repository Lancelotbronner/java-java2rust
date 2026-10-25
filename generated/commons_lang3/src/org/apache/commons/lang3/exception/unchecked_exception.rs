/// Abstracts the concept of wrapping a checked exception as unchecked.
/// <p>
/// Subclasses should only be used to wrap checked exception.
/// </p>
/// @since 3.13.0
pub struct UncheckedException;

impl UncheckedException {
	static serialVersionUID: i64 = 1;

	pub fn new(cause: &/* Java */ java::lang::Throwable /**/) -> org::apache::commons::lang3::exception::unchecked_exception::UncheckedException {
		super(cause);
	}
}

impl /* Java */ java::io::Serializable /**/ for UncheckedException {}