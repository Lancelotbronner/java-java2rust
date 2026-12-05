use crate::com::github::javaparser::ast::observer::*;

/// Observable element.
pub trait Observable {
	/// Register an observer.
	fn register(&self, observer: &AstObserver);

	/// Unregister an observer. If the given observer was not registered there are no effects.
	fn unregister(&self, observer: &AstObserver);

	/// Was this observer registered?
	/// Note that equals is used to determine if the given observer was registered.
	fn is_registered(&self, observer: &AstObserver) -> bool;
}