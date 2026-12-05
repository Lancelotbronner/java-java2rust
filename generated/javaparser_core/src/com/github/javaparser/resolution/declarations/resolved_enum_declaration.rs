use crate::com::github::javaparser::resolution::declarations::*;
use java::lang::*;
use java::util::List;

/// Declaration of an Enum.
/// @author Federico Tomassetti
pub trait ResolvedEnumDeclaration: ResolvedReferenceTypeDeclaration, HasAccessSpecifier {
	fn is_enum(&self) -> bool {
		return true;
	}

	fn as_enum(&self) -> ResolvedEnumDeclaration {
		return self;
	}

	fn get_enum_constants(&self) -> List;

	fn has_enum_constant(&self, name: &String) -> bool {
		return self.get_enum_constants().stream().anyMatch(|c| c.get_name().equals(name));
	}

	fn get_enum_constant(&self, name: &String) -> ResolvedEnumConstantDeclaration {
		return self.get_enum_constants().stream().filter(|c| c.get_name().equals(name)).findFirst().orElseThrow(|| IllegalArgumentException::new("No constant named " + name));
	}
}