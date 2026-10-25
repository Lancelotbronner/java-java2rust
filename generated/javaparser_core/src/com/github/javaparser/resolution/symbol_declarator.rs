use crate::com::github::javaparser::resolution::declarations::ResolvedValueDeclaration;
use java::util::List;

/// @author Federico Tomassetti
pub trait SymbolDeclarator {
	fn get_symbol_declarations(&self) -> Vec<com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration>;
}