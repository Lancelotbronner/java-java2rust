use crate::com::github::javaparser::resolution::*;
use java::lang::*;

/// It is not possible to decide how to resolve a method invocation.
/// @author Federico Tomassetti
pub struct MethodAmbiguityException {
	base: RuntimeException,
}

impl MethodAmbiguityException {
	pub fn new(description: &String) -> MethodAmbiguityException {
		MethodAmbiguityException {
			base: RuntimeException::new(description),
		}
	}
}

impl java::io::Serializable for MethodAmbiguityException {}