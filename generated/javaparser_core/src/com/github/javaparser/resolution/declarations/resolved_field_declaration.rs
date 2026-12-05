use crate::com::github::javaparser::resolution::declarations::*;

/// Declaration of a field.
/// @author Federico Tomassetti
pub trait ResolvedFieldDeclaration: ResolvedValueDeclaration, HasAccessSpecifier {
	/// Is the field static?
	fn is_static(&self) -> bool;

	/// Is the field volatile?
	fn is_volatile(&self) -> bool;

	fn is_field(&self) -> bool {
		return true;
	}

	fn as_field(&self) -> ResolvedFieldDeclaration {
		return self;
	}

	/// The type on which this field has been declared
	fn declaring_type(&self) -> ResolvedTypeDeclaration;
}