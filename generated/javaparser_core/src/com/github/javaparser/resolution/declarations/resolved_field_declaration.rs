/// Declaration of a field.
/// @author Federico Tomassetti
pub trait ResolvedFieldDeclaration: crate::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration, crate::com::github::javaparser::resolution::declarations::has_access_specifier::HasAccessSpecifier {
	/// Is the field static?
	fn is_static(&self) -> bool;

	/// Is the field volatile?
	fn is_volatile(&self) -> bool;

	fn is_field(&self) -> bool {
		return true;
	}

	fn as_field(&self) -> crate::com::github::javaparser::resolution::declarations::resolved_field_declaration::ResolvedFieldDeclaration {
		return self;
	}

	/// The type on which this field has been declared
	fn declaring_type(&self) -> crate::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration;
}