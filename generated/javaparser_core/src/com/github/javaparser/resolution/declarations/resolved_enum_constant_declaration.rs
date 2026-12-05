use crate::com::github::javaparser::resolution::declarations::*;
use java::lang::*;

/// @author Federico Tomassetti
pub trait ResolvedEnumConstantDeclaration: ResolvedValueDeclaration {
	fn get_name(&self) -> String;

	fn is_enum_constant(&self) -> bool {
		return true;
	}

	fn as_enum_constant(&self) -> ResolvedEnumConstantDeclaration {
		return self;
	}
}