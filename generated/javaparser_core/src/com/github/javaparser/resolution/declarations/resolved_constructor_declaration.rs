/// A declaration of a constructor.
/// @author Federico Tomassetti
pub trait ResolvedConstructorDeclaration: com::github::javaparser::resolution::declarations::resolved_method_like_declaration::ResolvedMethodLikeDeclaration {
	/// A constructor can be declared in a class or an enum.
	fn declaring_type(&self) -> com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
}