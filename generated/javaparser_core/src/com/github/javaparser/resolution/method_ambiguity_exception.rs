/// It is not possible to decide how to resolve a method invocation.
/// @author Federico Tomassetti
pub struct MethodAmbiguityException;

impl MethodAmbiguityException {
	pub fn new(description: String) -> com::github::javaparser::resolution::method_ambiguity_exception::MethodAmbiguityException {
		super(description);
	}
}

impl /* Java */ java::io::Serializable /**/ for MethodAmbiguityException {}