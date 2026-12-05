use crate::com::github::javaparser::resolution::declarations::*;
use crate::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use java::util::List;
use java::util::Optional;

/// Declaration of a Record (not an interface or an enum).
/// Note that it can be associated to a Node AST because anonymous class declarations return an incompatible
/// node type, compared to classic class declarations.
/// @author Federico Tomassetti
/// @author Johannes Coetzee
pub trait ResolvedRecordDeclaration: ResolvedReferenceTypeDeclaration, ResolvedTypeParametrizable, HasAccessSpecifier {
	fn is_record(&self) -> bool {
		return true;
	}

	fn as_record(&self) -> ResolvedRecordDeclaration {
		return self;
	}

	/// This is a ReferenceTypeUsage because it could contain type typeParametersValues.
	/// For example: {@code class A extends B<Integer, String>}.
	/// <p>
	/// Note that only the Object class should not have a superclass and therefore
	/// return empty.
	fn get_super_class(&self) -> Optional;

	/// Return all the interfaces implemented directly by this class.
	/// It does not include the interfaces implemented by superclasses or extended
	/// by the interfaces implemented.
	fn get_interfaces(&self) -> List;

	/// Get all superclasses, with all the type typeParametersValues expressed as functions of the type
	/// typeParametersValues of this declaration.
	fn get_all_super_classes(&self) -> List;

	/// Return all the interfaces implemented by this class, either directly or indirectly, including the interfaces
	/// extended by interfaces it implements.
	/// <p>
	/// Get all interfaces, with all the type typeParametersValues expressed as functions of the type
	/// typeParametersValues of this declaration.
	fn get_all_interfaces(&self) -> List;

	// /
	// / Constructors
	// /
	/// List of constructors available for the class.
	/// This list should also include the default constructor.
	fn get_constructors(&self) -> List;
}