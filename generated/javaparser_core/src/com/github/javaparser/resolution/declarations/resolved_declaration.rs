/// A generic declaration.
/// @author Federico Tomassetti
pub trait ResolvedDeclaration: crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST {
	/// Anonymous classes do not have a name, for example.
	fn has_name(&self) -> bool {
		return true;
	}

	/// Should return the name or return null if the name is not available.
	fn get_name(&self) -> java::lang::String;

	/// Does this declaration represents a class field?
	fn is_field(&self) -> bool {
		return false;
	}

	/// Does this declaration represents a variable?
	fn is_variable(&self) -> bool {
		return false;
	}

	/// Does this declaration represents an enum constant?
	fn is_enum_constant(&self) -> bool {
		return false;
	}

	/// Does this declaration represents a pattern declaration?
	fn is_type_pattern(&self) -> bool {
		return false;
	}

	/// Does this declaration represents a method parameter?
	fn is_parameter(&self) -> bool {
		return false;
	}

	/// Does this declaration represents a type?
	fn is_type(&self) -> bool {
		return false;
	}

	/// Does this declaration represents a method?
	/// // FIXME: This is never overridden.
	fn is_method(&self) -> bool {
		return false;
	}

	/// Does this declaration represent the array length pseudo-field?
	/// array.length is the only synthetic pseudo-field defined by the JLS (§10.7).
	/// It is a singleton with a fixed name and a fixed type (int), so a dedicated interface would carry no meaningful contract beyond the flag itself.
	/// The existing codebase already follows this lighter approach: isVariable() in ResolvedDeclaration has no companion ResolvedVariableDeclaration interface.
	/// Introducing an empty marker interface just to be symmetric with isField() / isEnumConstant() would be over-engineering for a one-off case.
	/// The fix is therefore:
	/// Add default boolean isArrayLength() { return false; } to ResolvedDeclaration
	/// Override it to return true inside ArrayLengthValueDeclaration
	/// If more extensibility were needed in the future — for instance, to expose getArrayType() to retrieve the component type of the backing array — the right move would be to introduce a ResolvedArrayLengthDeclaration interface at that point.
	/// Because all new methods on ResolvedDeclaration are default, and because ArrayLengthValueDeclaration already implements ResolvedValueDeclaration, that refactor could be done without any breaking change.
	fn is_array_length(&self) -> bool {
		return false;
	}

	/// Return this as a FieldDeclaration or throw an UnsupportedOperationException
	fn as_field(&self) -> crate::com::github::javaparser::resolution::declarations::resolved_field_declaration::ResolvedFieldDeclaration {
		return Err(UnsupportedOperationException::new(&String::format("%s is not a FieldDeclaration", self)));
	}

	/// Return this as a ParameterDeclaration or throw an UnsupportedOperationException
	fn as_parameter(&self) -> crate::com::github::javaparser::resolution::declarations::resolved_parameter_declaration::ResolvedParameterDeclaration {
		return Err(UnsupportedOperationException::new(&String::format("%s is not a ParameterDeclaration", self)));
	}

	/// Return this as a TypeDeclaration or throw an UnsupportedOperationException
	fn as_type(&self) -> crate::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration {
		return Err(UnsupportedOperationException::new(&String::format("%s is not a TypeDeclaration", self)));
	}

	/// Return this as a MethodDeclaration or throw an UnsupportedOperationException
	/// // FIXME: This is never overridden.
	fn as_method(&self) -> crate::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration {
		return Err(UnsupportedOperationException::new(&String::format("%s is not a MethodDeclaration", self)));
	}

	/// Return this as a EnumConstantDeclaration or throw an UnsupportedOperationException
	fn as_enum_constant(&self) -> crate::com::github::javaparser::resolution::declarations::resolved_enum_constant_declaration::ResolvedEnumConstantDeclaration {
		return Err(UnsupportedOperationException::new(&String::format("%s is not an EnumConstantDeclaration", self)));
	}

	/// Return this as a PatternDeclaration or throw an UnsupportedOperationException
	fn as_type_pattern(&self) -> crate::com::github::javaparser::resolution::declarations::resolved_type_pattern_declaration::ResolvedTypePatternDeclaration {
		return Err(UnsupportedOperationException::new(&String::format("%s is not a Pattern", self)));
	}
}