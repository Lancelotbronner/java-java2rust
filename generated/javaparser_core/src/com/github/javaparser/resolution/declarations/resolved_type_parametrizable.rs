use java::util::List;
use java::util::Optional;

/// An entity which has type parameter.
/// @author Federico Tomassetti
pub trait ResolvedTypeParametrizable {
	/// The list of type parameters defined on this element.
	fn get_type_parameters(&self) -> Vec<com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration>;

	/// Find the closest TypeParameterDeclaration with the given name.
	/// It first look on this element itself and then on the containers.
	fn find_type_parameter(&self, name: String) -> /* Java */ java::util::Optional /**/;

	fn is_generic(&self) -> bool {
		return !self.get_type_parameters().isEmpty();
	}
}