use crate::com::github::javaparser::resolution::declarations::*;

/// A declaration of a constructor.
/// @author Federico Tomassetti
pub trait ResolvedConstructorDeclaration: ResolvedMethodLikeDeclaration {
	/// A constructor can be declared in a class or an enum.
	fn declaring_type(&self) -> ResolvedReferenceTypeDeclaration;
}