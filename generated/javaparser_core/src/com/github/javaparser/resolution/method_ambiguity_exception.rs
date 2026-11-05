/// It is not possible to decide how to resolve a method invocation.
/// @author Federico Tomassetti
pub struct MethodAmbiguityException;

impl MethodAmbiguityException {
	pub fn new(description: &java::lang::String) -> crate::com::github::javaparser::resolution::method_ambiguity_exception::MethodAmbiguityException {
		RuntimeException::new(description);
	}
}

impl java::io::Serializable for MethodAmbiguityException {}