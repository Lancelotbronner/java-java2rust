use java::util::List;

/// Declaration of an Enum.
/// @author Federico Tomassetti
pub trait ResolvedEnumDeclaration: com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration, com::github::javaparser::resolution::declarations::has_access_specifier::HasAccessSpecifier {
	fn is_enum(&self) -> bool {
		return true;
	}

	fn as_enum(&self) -> com::github::javaparser::resolution::declarations::resolved_enum_declaration::ResolvedEnumDeclaration {
		return self;
	}

	fn get_enum_constants(&self) -> java::util::List;

	fn has_enum_constant(&self, name: &java::lang::String) -> bool {
		return self.get_enum_constants().stream().anyMatch(|c| c.get_name().equals(name));
	}

	fn get_enum_constant(&self, name: &java::lang::String) -> com::github::javaparser::resolution::declarations::resolved_enum_constant_declaration::ResolvedEnumConstantDeclaration {
		return self.get_enum_constants().stream().filter(|c| c.get_name().equals(name)).findFirst().orElseThrow(|| IllegalArgumentException::new(format!("No constant named {name}")));
	}
}