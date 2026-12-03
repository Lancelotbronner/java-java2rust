/// It is not possible to decide how to resolve a method invocation.
/// @author Federico Tomassetti
pub struct MethodAmbiguityException {
	base: java::lang::RuntimeException,
}

impl MethodAmbiguityException {
	pub fn new(description: &java::lang::String) -> crate::com::github::javaparser::resolution::method_ambiguity_exception::MethodAmbiguityException {
		let mut self_ = MethodAmbiguityException {
			base: RuntimeException::new(description),
		};
		self_
	}
}

impl java::io::Serializable for MethodAmbiguityException {}