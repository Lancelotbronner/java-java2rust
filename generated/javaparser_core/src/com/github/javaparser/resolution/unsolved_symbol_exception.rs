/// This exception is thrown when a symbol cannot be resolved.
/// @author Federico Tomassetti
pub struct UnsolvedSymbolException {
	name: java::lang::String,
	context: java::lang::String,
	cause: java::lang::Throwable,
}

impl UnsolvedSymbolException {
	pub fn new(name: &java::lang::String) -> com::github::javaparser::resolution::unsolved_symbol_exception::UnsolvedSymbolException {
		this(name, null, null);
	}

	pub fn new(name: &java::lang::String, context: &java::lang::String) -> com::github::javaparser::resolution::unsolved_symbol_exception::UnsolvedSymbolException {
		this(name, context, null);
	}

	pub fn new(name: &java::lang::String, cause: &java::lang::Throwable) -> com::github::javaparser::resolution::unsolved_symbol_exception::UnsolvedSymbolException {
		this(name, null, cause);
	}

	pub fn new(name: &java::lang::String, context: &java::lang::String, cause: &java::lang::Throwable) -> com::github::javaparser::resolution::unsolved_symbol_exception::UnsolvedSymbolException {
		super(format!("Unsolved symbol{a0 = (if context != null { format!(" in {context}") } else { "" })} : {name}"), cause);
		self.name = name;
		self.context = context;
		self.cause = cause;
	}

	pub fn get_name(&self) -> java::lang::String {
		return self.name;
	}

	pub fn to_string(&self) -> java::lang::String {
		return format!("UnsolvedSymbolException{context='{a0 = self.context}', name='{a1 = self.name}', cause='{a2 = self.cause}'}");
	}
}

impl java::io::Serializable for UnsolvedSymbolException {}