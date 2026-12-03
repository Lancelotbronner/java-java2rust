/// @author Federico Tomassetti
pub trait ResolvedEnumConstantDeclaration: crate::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration {
	fn get_name(&self) -> java::lang::String;

	fn is_enum_constant(&self) -> bool {
		return true;
	}

	fn as_enum_constant(&self) -> crate::com::github::javaparser::resolution::declarations::resolved_enum_constant_declaration::ResolvedEnumConstantDeclaration {
		return self;
	}
}