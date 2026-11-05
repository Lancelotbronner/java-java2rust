use javaparser_core::com::github::javaparser::resolution::unsolved_symbol_exception::UnsolvedSymbolException;
use java::util::HashMap;
use java::util::Map;
use java::util::function::Function;

/*
 * This class allows exceptions to be handled either by casting particular exceptions
 * or by throwing new runtime exceptions.
 */
pub struct FailureHandler;

impl FailureHandler {
	// init {  // Rust has no static initializer
	// 	crate::com::github::javaparser::symbolsolver::javaparsermodel::failure_handler::FAILURE_CONVERTER.put(java::lang::class_of::<UnsolvedSymbolException>(), |th: &Throwable| th as RuntimeException);
	// }

	pub fn handle(&self, th: &java::lang::Throwable) -> java::lang::RuntimeException {
		return self.handle(th, null);
	}

	pub fn handle(&self, th: &java::lang::Throwable, message: &java::lang::String) -> java::lang::RuntimeException {
		// searching for exact mapping
		let converter: Function = crate::com::github::javaparser::symbolsolver::javaparsermodel::failure_handler::FAILURE_CONVERTER.get(&self.find_root_cause(th).getClass());
		if converter != null {
			return converter.apply(th);
		}
		// handle runtime exceptions
		if java::lang::class_of::<RuntimeException>().isAssignableFrom(&th.getClass()) {
			return th as RuntimeException;
		}
		return self.get_runtime_exception_from(&self.find_root_cause(th), message);
	}

	fn find_root_cause<E: java::lang::Throwable>(&self, failure: &mut java::lang::Throwable) -> E {
		while failure != null {
			if self.is_root_cause(failure) {
				return failure as E;
			}
			failure = failure.getCause();
		}
		unimplemented!();
	}

	fn is_root_cause(&self, th: &java::lang::Throwable) -> bool {
		return th.getCause() == null;
	}

	fn get_runtime_exception_from(&self, th: &java::lang::Throwable, message: &java::lang::String) -> java::lang::RuntimeException {
		if message == null || message.isEmpty() {
			return RuntimeException::new(&self.find_root_cause(th));
		}
		return RuntimeException::new(message, &self.find_root_cause(th));
	}
}

static FAILURE_CONVERTER: java::util::Map = HashMap::new();