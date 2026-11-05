use crate::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration;
use crate::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use java::util::List;

pub trait MethodResolutionCapability {
	fn solve_method(&self, name: &java::lang::String, arguments_types: &java::util::List, static_only: bool) -> crate::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
}