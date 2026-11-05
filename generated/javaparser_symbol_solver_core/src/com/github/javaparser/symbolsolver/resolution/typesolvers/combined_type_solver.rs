use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::unsolved_symbol_exception::UnsolvedSymbolException;
use javaparser_core::com::github::javaparser::resolution::cache::cache::Cache;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use crate::com::github::javaparser::symbolsolver::cache::in_memory_cache::InMemoryCache;
use java::util;
use java::util::function::Predicate;

/// A container for type solvers. All solving is done by the contained type solvers.
/// This helps you when an API asks for a single type solver, but you need several.
/// @author Federico Tomassetti
pub struct CombinedTypeSolver {
	type_cache: javaparser_core::com::github::javaparser::resolution::cache::cache::Cache,
	parent: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
	elements: java::util::List,
	exception_handler: java::util::function::Predicate,
}

impl CombinedTypeSolver {
	pub fn new(elements: &[javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver]) -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::combined_type_solver::CombinedTypeSolver {
		let mut self_ = CombinedTypeSolver::new(&Arrays::asList(elements));
		self_
	}

	pub fn new(exception_handler: &java::util::function::Predicate, elements: &[javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver]) -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::combined_type_solver::CombinedTypeSolver {
		let mut self_ = CombinedTypeSolver::new(exception_handler, &Arrays::asList(elements));
		self_
	}

	pub fn new(elements: &java::lang::Iterable) -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::combined_type_solver::CombinedTypeSolver {
		let mut self_ = CombinedTypeSolver::new(crate::com::github::javaparser::symbolsolver::resolution::typesolvers::combined_type_solver::ExceptionHandlers::IGNORE_NONE, elements);
		self_
	}

	pub fn new(exception_handler: &java::util::function::Predicate, elements: &java::lang::Iterable) -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::combined_type_solver::CombinedTypeSolver {
		let mut self_ = CombinedTypeSolver::new(exception_handler, elements, &InMemoryCache::create());
		self_
	}

	pub fn new(exception_handler: &java::util::function::Predicate, elements: &java::lang::Iterable, type_cache: &javaparser_core::com::github::javaparser::resolution::cache::cache::Cache) -> crate::com::github::javaparser::symbolsolver::resolution::typesolvers::combined_type_solver::CombinedTypeSolver {
		let mut self_ = CombinedTypeSolver {
			type_cache: null,
			parent: null,
			elements: null,
			exception_handler: null,
		};

		Objects::requireNonNull(type_cache, "The typeCache can't be null.");
		self_.set_exception_handler(exception_handler);
		self_.typeCache = type_cache;
		for el in elements {
			self_.add(el, false);
		}
		self_
	}

	/// @see #exceptionHandler
	pub fn set_exception_handler(&mut self, exception_handler: &java::util::function::Predicate) {
		self.exceptionHandler = exception_handler;
	}

	pub fn get_parent(&self) -> javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver {
		return self.parent;
	}

	pub fn set_parent(&mut self, parent: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) /* thrown(java.lang.IllegalStateException) */ {
		Objects::requireNonNull(parent);
		if self.parent != null {
			return Err(IllegalStateException::new("This TypeSolver already has a parent."));
		}
		if parent == self {
			return Err(IllegalStateException::new("The parent of this TypeSolver cannot be itself."));
		}
		self.parent = parent;
	}

	/// Append a type solver to the current solver.
	/// @param typeSolver The type solver to be appended.
	/// @param resetCache If should reset the cache when the solver is inserted.
	pub fn add(&self, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver, reset_cache: bool) {
		Objects::requireNonNull(type_solver, "The type solver can't be null");
		self.elements.add(type_solver);
		type_solver.set_parent(self);
		// Check if the cache should be reset after inserting
		if reset_cache {
			self.type_cache.remove_all();
		}
	}

	/// Append a type solver to the current solver.
	/// <br>
	/// By default the cached values will be removed.
	/// @param typeSolver The type solver to be appended.
	pub fn add(&self, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) {
		self.add(type_solver, true);
	}

	pub fn try_to_solve_type(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		let cached_symbol: Optional = self.type_cache.get(name);
		if cached_symbol.isPresent() {
			return cached_symbol.get();
		}
		// If the symbol is not cached
		for ts in self.elements {
			let r0 = 'try0: {
				let res: SymbolReference<ResolvedReferenceTypeDeclaration> = ts.try_to_solve_type(name);
				if res.is_solved() {
					self.type_cache.put(name, res);
					return res;
				}
				break 'try0 Ok(());
			};
			match r0 {
				Err(e) if java::lang::instance_of::<Exception>(e) => {
					if !self.exception_handler.test(e) {
						// we shouldn't ignore this exception
						break 'try0 Err(e);
					}
				},
				Err(_) => (),
				Ok(_) => (),
			}
		}
		// When unable to solve, cache the value with unsolved symbol
		let unsolved_symbol: SymbolReference<ResolvedReferenceTypeDeclaration> = SymbolReference::unsolved();
		self.type_cache.put(name, unsolved_symbol);
		return unsolved_symbol;
	}

	/// Create the key that should be used for module cache lookups.
	pub fn create_module_type_name(module_qualified_name: &java::lang::String, simple_type_name: &java::lang::String) -> java::lang::String {
		return String::format("<%s>.%s", module_qualified_name, simple_type_name);
	}

	pub fn try_to_solve_type_in_module(&self, module_qualified_name: &java::lang::String, simple_type_name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference {
		let cache_name: String = crate::com::github::javaparser::symbolsolver::resolution::typesolvers::combined_type_solver::CombinedTypeSolver::create_module_type_name(module_qualified_name, simple_type_name);
		let cached_type: Optional = self.type_cache.get(cache_name);
		if cached_type.isPresent() {
			return cached_type.get();
		}
		for ts in self.elements {
			let r0 = 'try0: {
				let res: SymbolReference<ResolvedReferenceTypeDeclaration> = ts.try_to_solve_type_in_module(module_qualified_name, simple_type_name);
				if res.is_solved() {
					self.type_cache.put(cache_name, res);
					return res;
				}
				break 'try0 Ok(());
			};
			match r0 {
				Err(e) if java::lang::instance_of::<Exception>(e) => {
					if !self.exception_handler.test(e) {
						// we shouldn't ignore this exception
						break 'try0 Err(e);
					}
				},
				Err(_) => (),
				Ok(_) => (),
			}
		}
		// When unable to solve, cache the value with unsolved symbol
		let unsolved_symbol: SymbolReference<ResolvedReferenceTypeDeclaration> = SymbolReference::unsolved();
		self.type_cache.put(cache_name, unsolved_symbol);
		return unsolved_symbol;
	}

	pub fn solve_type(&self, name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration {
		let res: SymbolReference<ResolvedReferenceTypeDeclaration> = self.try_to_solve_type(name)?;
		if res.is_solved() {
			return res.get_corresponding_declaration();
		}
		return Err(UnsolvedSymbolException::new(name));
	}

	pub fn solve_type_in_module(&self, module_qualified_name: &java::lang::String, simple_type_name: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration {
		let res: SymbolReference<ResolvedReferenceTypeDeclaration> = self.try_to_solve_type_in_module(module_qualified_name, simple_type_name)?;
		if res.is_solved() {
			return res.get_corresponding_declaration();
		}
		return Err(UnsolvedSymbolException::new("module=" + module_qualified_name + " type=" + simple_type_name));
	}
}

impl crate::com::github::javaparser::resolution::type_solver::TypeSolver for CombinedTypeSolver {}

/// Provides some convenience exception handler implementations
/// @see CombinedTypeSolver#setExceptionHandler(Predicate)
pub struct ExceptionHandlers;

impl ExceptionHandlers {
	/// @see CombinedTypeSolver#setExceptionHandler(Predicate)
	/// @see #getTypeBasedWhitelist(Class...)
	/// @return A filter that ignores an exception if <b>none</b> of the listed classes are
	/// {@link Class#isAssignableFrom(Class) assignable from}
	/// the thrown exception class.
	pub fn get_type_based_blacklist(blacklist: &[java::lang::Class]) -> java::util::function::Predicate {
		return |e| {
			for clazz in blacklist {
				if clazz.isAssignableFrom(&e.getClass()) {
					return false;
				}
			}
			return true;
		};
	}

	/// @see CombinedTypeSolver#setExceptionHandler(Predicate)
	/// @see #getTypeBasedBlacklist(Class...)
	/// @return A filter that ignores an exception if <b>any</b> of the listed classes are
	/// {@link Class#isAssignableFrom(Class) assignable from}
	/// the thrown exception class.
	pub fn get_type_based_whitelist(whitelist: &[java::lang::Class]) -> java::util::function::Predicate {
		return |e| {
			for clazz in whitelist {
				if clazz.isAssignableFrom(&e.getClass()) {
					return true;
				}
			}
			return false;
		};
	}
}

pub static IGNORE_NONE: java::util::function::Predicate = |e| false;

pub static IGNORE_ALL: java::util::function::Predicate = |e| true;

pub static IGNORE_UNSUPPORTED_OPERATION: java::util::function::Predicate = crate::com::github::javaparser::symbolsolver::resolution::typesolvers::combined_type_solver::ExceptionHandlers::get_type_based_whitelist(java::lang::class_of::<UnsupportedOperationException>());

pub static IGNORE_UNSOLVED_SYMBOL: java::util::function::Predicate = crate::com::github::javaparser::symbolsolver::resolution::typesolvers::combined_type_solver::ExceptionHandlers::get_type_based_whitelist(java::lang::class_of::<UnsolvedSymbolException>());

pub static IGNORE_UNSUPPORTED_AND_UNSOLVED: java::util::function::Predicate = crate::com::github::javaparser::symbolsolver::resolution::typesolvers::combined_type_solver::ExceptionHandlers::get_type_based_whitelist(java::lang::class_of::<UnsupportedOperationException>(), java::lang::class_of::<UnsolvedSymbolException>());