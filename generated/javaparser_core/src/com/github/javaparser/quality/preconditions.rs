pub struct Preconditions;

impl Preconditions {
	fn new() -> crate::com::github::javaparser::quality::preconditions::Preconditions {
		let mut self_ = Preconditions;
	// This constructor hide the public one.
		self_
	}

	/// Ensures the truth of an expression involving one or more parameters to the calling method.
	/// @param expression 	a boolean expression.
	/// @param message		the exception message to use if the check fails;
	/// will be converted to a string using String.valueOf(Object)
	/// @throws IllegalArgumentException if expression is false.
	pub fn check_argument(expression: bool, message: &java::lang::Object) /* thrown(java.lang.IllegalArgumentException) */ {
		if !expression {
			return Err(IllegalArgumentException::new(&String::valueOf(message)));
		}
	}

	/// Ensures the truth of an expression involving one or more parameters to the calling method.
	/// @param expression 	a boolean expression.
	/// @throws IllegalArgumentException if expression is false.
	pub fn check_argument(expression: bool) /* thrown(java.lang.IllegalArgumentException) */ {
		crate::com::github::javaparser::quality::preconditions::Preconditions::check_argument(expression, "Invalid argument provided.")?;
	}

	/// Ensures that an object reference passed as a parameter to the calling method is not null.
	/// @param reference 	an object reference.
	/// @param message		the exception message to use if the check fails;
	/// will be converted to a string using String.valueOf(Object)
	/// @throws IllegalArgumentException if reference is {@code null}.
	pub fn check_not_null(reference: &java::lang::Object, message: &java::lang::Object) /* thrown(java.lang.IllegalArgumentException) */ {
		crate::com::github::javaparser::quality::preconditions::Preconditions::check_argument(reference != null, message)?;
	}

	/// Ensures that an object reference passed as a parameter to the calling method is not null.
	/// @param reference 	an object reference.
	/// @throws IllegalArgumentException if reference is {@code null}.
	pub fn check_not_null(reference: &java::lang::Object) /* thrown(java.lang.IllegalArgumentException) */ {
		crate::com::github::javaparser::quality::preconditions::Preconditions::check_not_null(reference, "A null value is not allowed here.")?;
	}
}