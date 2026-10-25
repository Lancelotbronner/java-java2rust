use crate::com::github::javaparser::resolution::types::ResolvedReferenceType;
use java::util::List;
use java::util::Optional;

/// Declaration of a Record (not an interface or an enum).
/// Note that it can be associated to a Node AST because anonymous class declarations return an incompatible
/// node type, compared to classic class declarations.
/// @author Federico Tomassetti
/// @author Johannes Coetzee
pub trait ResolvedRecordDeclaration: com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration, com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable, com::github::javaparser::resolution::declarations::has_access_specifier::HasAccessSpecifier {
	fn is_record(&self) -> bool {
		return true;
	}

	fn as_record(&self) -> com::github::javaparser::resolution::declarations::resolved_record_declaration::ResolvedRecordDeclaration {
		return self;
	}

	/// This is a ReferenceTypeUsage because it could contain type typeParametersValues.
	/// For example: {@code class A extends B<Integer, String>}.
	/// <p>
	/// Note that only the Object class should not have a superclass and therefore
	/// return empty.
	fn get_super_class(&self) -> /* Java */ java::util::Optional /**/;

	/// Return all the interfaces implemented directly by this class.
	/// It does not include the interfaces implemented by superclasses or extended
	/// by the interfaces implemented.
	fn get_interfaces(&self) -> Vec<com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType>;

	/// Get all superclasses, with all the type typeParametersValues expressed as functions of the type
	/// typeParametersValues of this declaration.
	fn get_all_super_classes(&self) -> Vec<com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType>;

	/// Return all the interfaces implemented by this class, either directly or indirectly, including the interfaces
	/// extended by interfaces it implements.
	/// <p>
	/// Get all interfaces, with all the type typeParametersValues expressed as functions of the type
	/// typeParametersValues of this declaration.
	fn get_all_interfaces(&self) -> Vec<com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType>;

	// /
	// / Constructors
	// /
	/// List of constructors available for the class.
	/// This list should also include the default constructor.
	fn get_constructors(&self) -> Vec<com::github::javaparser::resolution::declarations::resolved_constructor_declaration::ResolvedConstructorDeclaration>;
}