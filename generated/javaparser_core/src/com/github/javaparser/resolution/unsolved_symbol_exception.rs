use crate::com::github::javaparser::resolution::*;
use java::lang::*;

/// This exception is thrown when a symbol cannot be resolved.
/// @author Federico Tomassetti
pub struct UnsolvedSymbolException {
	base: RuntimeException,
	name: String,
	context: String,
	cause: Throwable,
}

impl UnsolvedSymbolException {
	pub fn new(name: &String) -> UnsolvedSymbolException {
		UnsolvedSymbolException::new(name, null, null)
	}

	pub fn new(name: &String, context: &String) -> UnsolvedSymbolException {
		UnsolvedSymbolException::new(name, context, null)
	}

	pub fn new(name: &String, cause: &Throwable) -> UnsolvedSymbolException {
		UnsolvedSymbolException::new(name, null, cause)
	}

	pub fn new(name: &String, context: &String, cause: &Throwable) -> UnsolvedSymbolException {
		let mut self_ = UnsolvedSymbolException {
			base: RuntimeException::new("Unsolved symbol" + (if context != null { " in " + context } else { "" }) + " : " + name, cause),
			name: null,
			context: null,
			cause: null,
		};

		self_.name = name;
		self_.context = context;
		self_.cause = cause;
		self_
	}

	pub fn get_name(&self) -> String {
		return self.name;
	}

	pub fn to_string(&self) -> String {
		return "UnsolvedSymbolException{" + "context='" + self.context + "'" + ", name='" + self.name + "'" + ", cause='" + self.cause + "'" + "}";
	}
}

impl java::io::Serializable for UnsolvedSymbolException {}