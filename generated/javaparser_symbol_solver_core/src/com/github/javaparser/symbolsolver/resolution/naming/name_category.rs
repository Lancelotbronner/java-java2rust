use crate::com::github::javaparser::symbolsolver::resolution::naming::*;
use java::lang::*;

/// Context causes a name syntactically to fall into one of seven categories: ModuleName, PackageName, TypeName,
/// ExpressionName, MethodName, PackageOrTypeName, or AmbiguousName.
/// TypeName is less expressive than the other six categories, because it is denoted with TypeIdentifier, which excludes
/// the character sequence var (§3.8).
/// See JLS 6.5 (https://docs.oracle.com/javase/specs/jls/se10/html/jls-6.html#jls-6.5)
pub enum NameCategory {
	ModuleName,
	PackageName,
	TypeName,
	ExpressionName,
	MethodName,
	PackageOrTypeName,
	AmbiguousName,
	CompilationError
}

impl NameCategory {
	pub fn need_disambiguation(self) -> bool {
		match self {
			NameCategory::ModuleName => false,
			NameCategory::PackageName => false,
			NameCategory::TypeName => false,
			NameCategory::ExpressionName => false,
			NameCategory::MethodName => false,
			NameCategory::PackageOrTypeName => true,
			NameCategory::AmbiguousName => true,
			NameCategory::CompilationError => false,
		}
	}

	/// Certain category include two or more unambiguous categories.
	/// These ambiguous categories are recognized solely through a syntactic process. In order to disambiguate them
	/// a semantic process (i.e., consider the symbols which are actually visible in a given context) is needed.
	pub fn is_needing_disambiguation(&self) -> bool {
		return self.need_disambiguation;
	}

	/// Is the given name acceptable for the given category?
	pub fn is_name_acceptable(&self, name: &String) -> bool {
		return self != NameCategory::TypeName || !name.equals("var");
	}

	pub fn is_valid(&self) -> bool {
		return self != NameCategory::CompilationError;
	}
}