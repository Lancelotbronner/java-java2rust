use crate::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration;
use java::util::List;

/// @author Federico Tomassetti
pub trait SymbolDeclarator {
	fn get_symbol_declarations(&self) -> java::util::List;
}