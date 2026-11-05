use crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;

/// A declaration of a method (either in an interface, a class, an enum or an annotation).
/// @author Federico Tomassetti
pub trait ResolvedMethodDeclaration: crate::com::github::javaparser::resolution::declarations::resolved_method_like_declaration::ResolvedMethodLikeDeclaration {
	/// The type of the value returned by the current method. This method can also be invoked
	/// for methods returning void.
	fn get_return_type(&self) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;

	/// Is the method abstract? All interface methods not marked as default are abstract.
	fn is_abstract(&self) -> bool;

	/// Is this a default method?
	fn is_default_method(&self) -> bool;

	/*
	     * Is this method static?
	     */
	fn is_static(&self) -> bool;

	/*
	     * Returns the method descriptor (https://docs.oracle.com/javase/specs/jvms/se8/html/jvms-4.html#jvms-4.3.3)
	     * The method descriptor for the method: {@code Object m(int i, double d, Thread t) {...}}
	     * is {@code (IDLjava/lang/Thread;)Ljava/lang/Object;}
	     * Note that the internal forms of the binary names of Thread and Object are used.
	     */
	fn to_descriptor(&self) -> java::lang::String;

	/*
	     * A method declaration d1 with return type R1 is return-type-substitutable
	     * for another method d2 with return type R2 if any of the following is true:
	     * If R1 is void then R2 is void.
	     * If R1 is a primitive type then R2 is identical to R1.
	     * If R1 is a reference type then one of the following is true:
	     * R1, adapted to the type parameters of d2 (§8.4.4), is a subtype of R2.
	     * R1 can be converted to a subtype of R2 by unchecked conversion (§5.1.9).
	     * d1 does not have the same signature as d2 (§8.4.2), and R1 = |R2|.
	     * TODO: Probably this method needs to refer to a method "isTypeSubstituable" implemented in ResolvedType
	     */
	fn is_return_type_substituable(&self, other_resolved_type: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		let return_type: ResolvedType = self.get_return_type();
		if return_type.is_void() {
			return other_resolved_type.is_void();
		}
		if return_type.is_primitive() {
			return other_resolved_type.is_primitive() && return_type.as_primitive()?.equals(&other_resolved_type.as_primitive()?);
		}
		// we can certainly simplify by saying that this is always true.
		if other_resolved_type.is_type_variable() {
			return true;
		}
		// d1 does not have the same signature as d2 (§8.4.2), and R1 = |R2|.
		if return_type.describe().equals(&other_resolved_type.erasure().describe()) {
			return true;
		}
		// then it cannot be assumed that it is return type substitutable.
		if return_type.is_type_variable() {
			return false;
		}
		return Err(UnsupportedOperationException::new("Return-Type-Substituable must be implemented on reference type."));
	}
}