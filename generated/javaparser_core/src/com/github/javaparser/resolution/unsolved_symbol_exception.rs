/// This exception is thrown when a symbol cannot be resolved.
/// @author Federico Tomassetti
pub struct UnsolvedSymbolException {
	base: java::lang::RuntimeException,
	name: java::lang::String,
	context: java::lang::String,
	cause: java::lang::Throwable,
}

impl UnsolvedSymbolException {
	pub fn new(name: &java::lang::String) -> crate::com::github::javaparser::resolution::unsolved_symbol_exception::UnsolvedSymbolException {
		let mut self_ = UnsolvedSymbolException::new(name, null, null);
		self_
	}

	pub fn new(name: &java::lang::String, context: &java::lang::String) -> crate::com::github::javaparser::resolution::unsolved_symbol_exception::UnsolvedSymbolException {
		let mut self_ = UnsolvedSymbolException::new(name, context, null);
		self_
	}

	pub fn new(name: &java::lang::String, cause: &java::lang::Throwable) -> crate::com::github::javaparser::resolution::unsolved_symbol_exception::UnsolvedSymbolException {
		let mut self_ = UnsolvedSymbolException::new(name, null, cause);
		self_
	}

	pub fn new(name: &java::lang::String, context: &java::lang::String, cause: &java::lang::Throwable) -> crate::com::github::javaparser::resolution::unsolved_symbol_exception::UnsolvedSymbolException {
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

	pub fn get_name(&self) -> java::lang::String {
		return self.name;
	}

	pub fn to_string(&self) -> java::lang::String {
		return "UnsolvedSymbolException{" + "context='" + self.context + "'" + ", name='" + self.name + "'" + ", cause='" + self.cause + "'" + "}";
	}
}

impl java::io::Serializable for UnsolvedSymbolException {}