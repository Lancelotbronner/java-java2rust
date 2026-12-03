pub trait Visitable {
	/// Accept method for visitor support.
	/// @param <R> the type of the return value of the visitor
	/// @param <A> the type the user argument passed to the visitor
	/// @param v the visitor implementation
	/// @param arg the argument passed to the visitor (of type A)
	/// @return the result of the visit (of type R)
	fn accept<R, A>(&self, v: &crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor, arg: A) -> R;

	/// Accept method for visitor support.
	/// @param <A> the type the argument passed for the visitor
	/// @param v the visitor implementation
	/// @param arg any value relevant for the visitor (of type A)
	fn accept<A>(&self, v: &crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor, arg: A);
}